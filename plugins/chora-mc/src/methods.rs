//! The methods of the regions, the agents and the follow-up of events,
//! split from the root of the plugin.

use crate::notices::SERVER;
use crate::{
    ASSISTANT, AddLine, Holder, Look, Mc, NAME, Put, Query, SetContent, Show, SoloParams, Toggle,
    VOICE, agent, config, keys, mic, page_id, region,
    region::{MAX_LINES, Region},
};
use chora_kit::runtime;
use chora_scene::ipc::{ClientError, RpcError};

use serde_json::{Value, json};

impl Mc {
    /// The methods of the regions and their contents.
    /// A scene that is not shown takes no keyboard (review
    /// rc3 round 4, 2.7).
    pub(crate) fn region_method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        match method {
            "pane.focus" => {
                let Show { name } = runtime::params(params)?;
                let Some(screen) = self.screen_of(&name) else {
                    return Err(RpcError::rejected(format!(
                        "the scene {name} is not the current one"
                    )));
                };
                self.take_screen(&screen);
                self.focus_scene(&name).map_err(RpcError::rejected)?;
                Ok(Value::Null)
            }
            "region.list" => Ok(self.list()),
            "region.toggle" => {
                let Toggle { region, shown } = runtime::params(params)?;
                let shown = self
                    .toggle(region, shown, false)
                    .map_err(RpcError::rejected)?;
                Ok(json!({"shown": shown}))
            }
            "region.put" => {
                let put: Put = runtime::params(params)?;
                self.put_content(put)?;
                self.render().map_err(RpcError::rejected)?;
                Ok(Value::Null)
            }
            "content.set" => {
                let SetContent {
                    content,
                    title,
                    lines,
                } = runtime::params(params)?;
                self.set_text(&content, title, |_| lines)?;
                Ok(Value::Null)
            }
            "content.add" => {
                let AddLine { content, line } = runtime::params(params)?;
                self.set_text(&content, None, |mut lines| {
                    lines.push(line);
                    let extra = lines.len().saturating_sub(MAX_LINES);
                    lines.split_off(extra)
                })?;
                Ok(Value::Null)
            }
            "region.solo" => {
                let SoloParams {
                    content,
                    region,
                    shown,
                } = runtime::params(params)?;
                let found = (self.settings.value.contents.get(&content))
                    .ok_or_else(|| RpcError::invalid_params(format!("no content {content}")))?;
                region::put_check(found, region).map_err(RpcError::invalid_params)?;
                let shown =
                    (self.solo(&content, region, shown, false)).map_err(RpcError::rejected)?;
                Ok(json!({"shown": shown}))
            }
            _ => self.agent_method(method, params),
        }
    }

    /// An event of the voice agent (D65). The HUD host
    /// draws the state, the sentences and the questions of the agent, so
    /// mc takes from its own state only the state of the microphone;
    /// `voice.state` with a `name` sets that helper as `agent.set` does,
    /// and `voice.remove` removes it. Wrong data only logs, since the
    /// emitter gets no answer; other events do nothing.
    pub(crate) fn follow(
        &mut self,
        event: &str,
        client: &str,
        mut data: Value,
    ) -> Result<(), ClientError> {
        let kind = event.strip_prefix(client).and_then(|e| e.strip_prefix('.'));
        let helper = data.get("name").is_some();
        if kind == Some("state") && !helper && self.mic_follows(mic::Mic::of(&data)) {
            self.render()?;
        }
        let done = match kind {
            Some("state") if helper => {
                if let Some(object) = data.as_object_mut() {
                    object.retain(|key, _| agent::STATE_FIELDS.contains(&key.as_str()));
                }
                self.voiced(&data);
                runtime::params(data).and_then(|set| self.set_agent(set))
            }
            Some("remove") => runtime::params(data).and_then(|r| self.remove_agent(&r)),
            Some("confirm") => return self.question_changed(&data),
            _ => Ok(()),
        };
        if let Err(e) = done {
            crate::log::log_warn!("{event}: {e}");
        }
        Ok(())
    }

    /// The answer of the voice agent as mc starts: the column shows its
    /// helpers and the word of the microphone, as after its events.
    pub(crate) fn voice_answers(&mut self, answer: &Value) -> Result<(), ClientError> {
        let named = |agent: &&Value| agent["name"].as_str().is_some_and(|name| !name.is_empty());
        let agents = answer["agents"].as_array().into_iter().flatten();
        let own = json!({"state": answer["state"], "muted": answer["muted"]});
        for data in agents.filter(named).chain([&own]) {
            self.follow("voice.state", VOICE, data.clone())?;
        }
        Ok(())
    }

    /// `voice.confirm`: a question keeps a place in the margin column for
    /// the card of the HUD host until it ends, and a hidden column shows
    /// for it. The host waits for the place, so mc tells it also when the
    /// column has none.
    fn question_changed(&mut self, data: &Value) -> Result<(), ClientError> {
        let asked = chora_kit::ask::Question::from_event(data, None).map(|q| q.answer_id);
        let ended = chora_kit::ask::event_id(data);
        if asked.is_none() && self.asked.as_ref().map(|a| &a.id) != ended.as_ref() {
            return Ok(());
        }
        self.asked = asked.map(|id| crate::Asked { id, told: false });
        if self.asked.is_some() {
            self.rows_close()?;
        }
        self.render()
    }

    /// An event of a client (D65): of the voice agent, or `assistant.chat`
    /// and `assistant.ready` of the HUD host. `voice.*` also matches a client named `voice.evil`:
    /// only the agent itself shows its state (review 4.9).
    pub(crate) fn emitted(
        &mut self,
        event: &str,
        client: &str,
        data: Value,
    ) -> Result<(), ClientError> {
        match client {
            VOICE => self.follow(event, client, data),
            ASSISTANT if event == "assistant.chat" => self.chat_drawer(&data),
            ASSISTANT if event == "assistant.chat.keyboard" => {
                self.chat.keys = data["on"] == true;
                self.chat.waits = self.chat.open && !self.chat.keys;
                if self.chat.keys {
                    self.focus.lose();
                }
                self.sync_keys()
            }
            ASSISTANT if event == "assistant.word" => self.learn_rooms(),
            ASSISTANT if event == "assistant.ready" => {
                self.line_sent = None;
                self.send_line()?;
                self.name_theme()
            }
            SERVER if event == "notify.changed" => self.notices_changed(&data),
            SERVER if event == "notify.ready" => self.server_came(),
            _ => Ok(()),
        }
    }

    /// A client left: the voice agent, the server of the notices, or the
    /// HUD host, whose chat went with it.
    pub(crate) fn client_gone(&mut self, name: &str) -> Result<(), ClientError> {
        match name {
            VOICE => {
                self.voice_gone();
                self.voice_changed()?;
                match self.asked.take() {
                    Some(_) => self.render(),
                    None => Ok(()),
                }
            }
            SERVER => self.server_gone(),
            ASSISTANT => {
                self.chat.keys = false;
                self.chat_drawer(&json!({"open": false}))
            }
            _ => Ok(()),
        }
    }

    /// Whether input is a person's: not from `input.inject`, or mc takes
    /// that as the person's.
    pub(crate) fn by_person(&self, injected: bool) -> bool {
        !injected || self.rt.accepts_injected()
    }

    /// A press of the pointer: on a column of a helper it opens the chat,
    /// else it is a click. The columns and the hits ignore a press of
    /// `input.inject`, as the bindings do.
    pub(crate) fn press(
        &mut self,
        node: &str,
        [at, local]: [[f64; 2]; 2],
        injected: bool,
    ) -> Result<(), ClientError> {
        let person = self.by_person(injected);
        let column = self.in_column(node);
        let other = person && !column && self.follow_person()?;
        let used = self.output.as_ref().map(|o| o.name.clone());
        if person && self.level_press(node, local) {
            return Ok(());
        }
        if person && self.level.is_some() && !node.ends_with("-doors-volume-hit") {
            self.level_close();
        }
        if person && self.rows.is_some() {
            if self.rows_press_again(at) || self.rows_press_at(node, local[0], at) {
                return Ok(());
            }
            self.rows_close()?;
            if !column {
                self.take_screen(&used.unwrap_or_default());
            }
        }
        if other {
            self.keys_to_pressed()?;
        }
        if person && let Err(err) = self.keys_to_page_over_chat(node) {
            crate::log::log_warn!("keys to the page: {err}");
        }
        if (person && self.click_agent(node, at))
            || self.click_mic(node, injected)
            || (person && self.click_hit(node))
        {
            return Ok(());
        }
        self.click(node, at, injected)
    }

    /// `assistant.chat` of the HUD host: while it shows the chat on the
    /// output of mc, the margin column holds it: the notifications fold,
    /// the key list goes, and mc emits the box under the head `Chat` as
    /// `mc.chat.slot {output, rect}`; `rect` is `null` when it closes. As it
    /// closes mc reads the pill again, which may have changed its width
    /// meanwhile (rmmr2-3).
    pub(crate) fn chat_drawer(&mut self, data: &Value) -> Result<(), ClientError> {
        let Some(output) = self.main_output().map(|o| o.name.clone()) else {
            return Ok(());
        };
        let here = data.get("output").and_then(Value::as_str) == Some(output.as_str());
        let open = here && data.get("open").and_then(Value::as_bool) == Some(true);
        if open == self.chat.open {
            return Ok(());
        }
        self.chat.open = open;
        self.chat.keys &= open;
        self.chat.waits = false;
        if open {
            self.rows = None;
            self.brought = None;
            self.keys = crate::keys::List::Six;
            self.sheet_window = None;
        }
        if !open {
            self.learn_rooms()?;
        }
        self.render()?;
        let still_open = data.get("open").and_then(Value::as_bool) == Some(true);
        let mut ours = self.windows.values().chain(self.docks.values());
        let taken = (self.core_focus.as_ref()).is_some_and(|s| !ours.any(|o| o == s));
        if open || still_open || taken || self.sheet_window.is_some() {
            return Ok(());
        }
        let commands = self.keyboard_back();
        self.apply(commands)
    }

    /// Whether a node is of the column or its level control. They belong to
    /// every screen: a press there leaves the keyboard and the screen at
    /// hand, and does what the person asks for on that one. The set that
    /// fades out counts too.
    fn in_column(&self, node: &str) -> bool {
        let sides = [Region::Right, Region::Left, Region::Drawer];
        let sets = [self.main_set(), self.main_set() ^ 1];
        node.starts_with(crate::level::LEVEL)
            || (sets.iter()).any(|set| {
                sides.iter().any(|side| {
                    let id = format!("mc-r{set}-{}-", side.name());
                    node.starts_with(&id)
                })
            })
    }

    /// A press on another screen than the one before gives the keyboard to
    /// its page or the window there, so that the keys that follow work on
    /// it.
    fn keys_to_pressed(&mut self) -> Result<(), ClientError> {
        if self.chat.keys {
            return Ok(());
        }
        let commands = self.keyboard_back();
        self.apply(commands)
    }

    /// A click on the page while the chat shows takes the keyboard from the
    /// field of the chat: the page holds it, so that Escape closes the chat,
    /// as its head says (mc-67). A click on a window of mc gives the window
    /// the keyboard, and the head names no Escape then.
    fn keys_to_page_over_chat(&mut self, node: &str) -> Result<(), ClientError> {
        let ours = self.windows.values().chain(self.docks.values());
        let Some(name) = (self.current.clone())
            .filter(|_| self.chat.open && !ours.into_iter().any(|s| s == node))
        else {
            return Ok(());
        };
        self.chat.keys = false;
        let focus = self.focus.to_node(Some(self.page_node(&name)));
        self.apply(vec![focus])
    }

    /// Gives the keyboard to the page that shows, when no window and no
    /// node has it: at the start, so that the plain keys of a page work
    /// without a click. The scene knows no layer surface, so nobody asks
    /// this while the chat of the host or a launcher may have the keyboard.
    pub(crate) fn take_free_keyboard(&mut self) -> Result<(), ClientError> {
        let Some(name) = self.current.clone() else {
            return Ok(());
        };
        if self.page_keys == keys::PageKeys::Bound || self.windows.contains_key(&name) {
            return Ok(());
        }
        let query = Query {
            selector: "*".into(),
            filter: Some(chora_scene::ipc::Filter {
                focused: true,
                ..chora_scene::ipc::Filter::default()
            }),
        };
        let focused: Vec<Value> = self.rt.conn.call("scene.query", query)?;
        if !focused.is_empty() {
            return Ok(());
        }
        let focus = self.focus.to_node(Some(page_id(&name)));
        self.apply(vec![focus])
    }

    /// The voice agent came or went: the state of its microphone is
    /// unknown until its next state.
    pub(crate) fn voice_changed(&mut self) -> Result<(), ClientError> {
        if self.mic_follows(mic::Mic::Unknown) {
            self.render()?;
        }
        Ok(())
    }

    /// A key without a modifier while a page has the keyboard: Right and
    /// Left turn the page, Home and `XF86HomePage` go to the first page,
    /// Up and Down scroll a long page by a line, Page Up and Page Down
    /// (`Prior`, `Next`) by a screen, Escape goes back one step, or closes the
    /// chat that shows (mc-67).
    pub(crate) fn page_key(&mut self, key: &str, modifiers: &[String], injected: bool) {
        let look = match key {
            _ if !modifiers.is_empty() || !self.by_person(injected) => return,
            "Escape" if self.level.is_some() => return self.level_close(),
            _ if self.rows_key(key) || self.door_key(key) => return,
            "Home" | "XF86HomePage" => Look::Scene(self.settings.value.default_scene.clone()),
            "Right" => Look::NextScene,
            "Left" => Look::PreviousScene,
            "Escape" if self.chat.open => return self.chat_close(),
            "Escape" => {
                self.plain_turn = true;
                self.back();
                self.plain_turn = false;
                return;
            }
            "Return" => return self.enter_window(),
            "Down" | "Up" | "Next" | "Page_Down" | "Prior" | "Page_Up" => {
                return self.scroll_key(key);
            }
            _ => return,
        };
        self.plain_turn = true;
        self.turn(look);
        self.plain_turn = false;
    }

    /// Scrolls a page that is longer than its room with the keys of a
    /// remote and of a keyboard, as the wheel does (rv9ka-1): Down and Up
    /// by a line, Page Down and Page Up by the room less a line.
    pub(crate) fn scroll_key(&mut self, key: &str) {
        let b = self.settings.value.scale().baseline;
        let line = self.ty("body", None).line.max(b);
        let room = (self.current.as_deref())
            .and_then(|name| self.geometry(name))
            .map_or(line, |geo| (geo.text[3] - line).max(line));
        let dy = match key {
            "Down" => line,
            "Up" => -line,
            "Next" | "Page_Down" => room,
            _ => -room,
        };
        if let Err(err) = self.scroll_current(dy) {
            crate::log::log_warn!("scroll by key: {err}");
        }
    }

    /// Draws the key list anew when the plain keys of the page began or
    /// ended to work, as when the keyboard moves between a window and its
    /// page.
    pub(crate) fn sync_keys(&mut self) -> Result<(), ClientError> {
        let shows = self.built && self.current.is_some();
        if shows && self.keys_named() != self.keys_plain.get() {
            self.render()?;
        }
        Ok(())
    }

    /// Whether the column names plain keys: those of the page in the key
    /// list, or in the place of the list Escape at the head of the chat,
    /// which closes it from the page and from its field.
    pub(crate) fn keys_named(&self) -> bool {
        self.chat.open && !self.chat.waits || self.page_keys_work()
    }

    /// Whether the plain keys turn the page: the page of a window holds
    /// them only while the page has the keyboard, and not for a key list
    /// that borrows it.
    pub(crate) fn page_keys_work(&self) -> bool {
        let page = self.used_page().is_some_and(|scene| !self.is_app(scene));
        let holds_page = matches!(self.focus.holder(NAME, |_| false), Holder::Node(_));
        let borrowed = self.sheet_window.is_some();
        self.page_keys == keys::PageKeys::Plain && !borrowed && (page || holds_page)
    }

    /// Return on a page that stands over a window gives the window the
    /// keyboard: the keys of the person then belong to the program, and
    /// only the bindings with Super turn the page (mc-42).
    pub(crate) fn enter_window(&mut self) {
        let window = self
            .current
            .as_ref()
            .and_then(|c| self.windows.get(c))
            .cloned();
        if let Some(window) = window
            && !self.chat.open
        {
            let focus = self.focus.to(Some(window));
            if let Err(err) = self.apply(vec![focus]).and_then(|()| self.sync_keys()) {
                crate::log::log_warn!("enter window: {err}");
            }
        }
    }

    /// The binding `back`, `XF86Back` of a remote: a window that holds the
    /// keyboard leaves it to its page, which keeps it as after a plain turn;
    /// on a page it is one step back as Escape (mc-46). A window on the full
    /// screen leaves that first.
    pub(crate) fn step_back(&mut self) {
        let current = self.current.clone();
        let window = current.as_ref().and_then(|c| self.windows.get(c)).cloned();
        let holds = window.as_ref().is_some_and(|w| {
            matches!(self.focus.holder(NAME, |s| s == w), Holder::Window(_)) && !self.chat.open
        });
        let ended = current.as_ref().map(|name| self.end_full(name));
        match ended.unwrap_or(Ok(false)) {
            Ok(false) => {}
            Ok(true) => return,
            Err(err) => return crate::log::log_warn!("the full screen: {err}"),
        }
        self.plain_turn = true;
        match current {
            Some(name) if holds => {
                let commands = self.keyboard_to(&name, window);
                if let Err(err) = self.apply(commands).and_then(|()| self.sync_keys()) {
                    crate::log::log_warn!("leave window: {err}");
                }
            }
            _ => self.back(),
        }
        self.plain_turn = false;
    }

    /// Closes the full key list and answers whether it was open.
    pub(crate) fn fold_keys(&mut self) -> bool {
        if self.keys != keys::List::All {
            return false;
        }
        self.keys = keys::List::Six;
        self.sheet_gives_keyboard();
        if let Err(err) = self.sheet_returns_column().and_then(|()| self.render()) {
            crate::log::log_warn!("keys: {err}");
        }
        true
    }

    /// One step back: the full key list closes, or the content that shows
    /// alone in a region goes; else the page that showed before shows
    /// again, and at the end of that trail the first page.
    fn back(&mut self) {
        if self.fold_keys() {
            return;
        }
        if let Some(solo) = self.solo.clone() {
            if let Err(err) = self.solo(&solo.content, solo.region, Some(false), true) {
                crate::log::log_warn!("back: {err}");
            }
            return;
        }
        let current = self.current.clone();
        let known = |name: &String| {
            let other = Some(name) != current.as_ref() && !self.elsewhere(name);
            other && self.scenes.contains_key(name)
        };
        let mut trail = self.trail.clone();
        let back = std::iter::from_fn(|| trail.pop()).find(known);
        let first = Some(self.settings.value.default_scene.clone()).filter(known);
        if let Some(name) = back.or(first)
            && let Err(err) = self.go_to(&name)
        {
            chora_kit::runtime::report(crate::NAME, &format_args!("{}: {}", name, err.message));
        }
        self.trail = trail;
    }

    /// Hears what every event brings before its own arm: the helper, the
    /// windows and the focus. Whether nothing is left to do for the event:
    /// a pointer that mc does not hear, or the focus.
    pub(crate) fn taken(&mut self, event: &chora_scene::Event) -> Result<bool, ClientError> {
        if !chora_kit::runtime::hears_pointer(event, self.rt.accepts_injected()) {
            return Ok(true);
        }
        if self.helper.hear_asking(event, &mut self.rt.conn) {
            self.rows_hear()?;
        }
        let screens = matches!(
            event,
            chora_scene::Event::OutputChanged { .. } | chora_scene::Event::OutputRemoved { .. }
        );
        if chora_kit::wm::Book::hears(event) && !screens {
            self.lifecycle(event)?;
        }
        let focus = self.focus.hear(event);
        if let chora_scene::Event::FocusNode { node, owner } = event {
            self.note_keys(node.as_deref(), owner.as_deref())?;
        }
        if chora_kit::wm::focus::taken(event, NAME) {
            self.sheet_goes()?;
        }
        let Some(surface) = focus else {
            return Ok(false);
        };
        let before = self.core_focus.take();
        self.core_focus = surface.map(String::from);
        if let Some(used) = self
            .core_focus
            .clone()
            .filter(|_| before != self.core_focus)
        {
            self.used_before = before.clone().map(|before| [used, before]);
        }
        self.tell_used(before)?;
        if let Some(surface) = self.core_focus.clone() {
            self.follow_window(&surface)?;
        }
        self.sync_keys().map(|()| true)
    }

    /// Names the theme of mc to the HUD host, which colours its look by it.
    pub(crate) fn name_theme(&mut self) -> Result<(), ClientError> {
        let dark = self.settings.value.theme() == config::Theme::Dark;
        let emit = chora_kit::hud::look_theme_event(dark);
        self.rt.conn.call::<_, Value>("events.emit", emit).map(drop)
    }

    /// The methods of the agents and the notifications.
    fn agent_method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        match method {
            "agent.set" => self.set_agent(runtime::params(params)?),
            "agent.remove" => self.remove_agent(&runtime::params(params)?),
            "agent.list" => return Ok(self.list_agents()),
            "agent.focus" => self.focus_agent(&runtime::params(params)?),
            "notify.push" => {
                let pushed = self.push(&runtime::params(params)?);
                self.learn_card();
                pushed.map(drop)
            }
            "notify.clear" => {
                let cleared = self.clear_notices();
                self.learn_card();
                cleared
            }
            m if m.starts_with("screencast.") => return self.screencast_method(m),
            _ => Err(RpcError::method_not_found(method)),
        }
        .map(|()| Value::Null)
    }
}
