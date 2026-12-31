//! The voice agent in the plugin: its events (D65) drive the figure of
//! [`crate::assistant`], the question card and the badge of a muted mic
//! of [`crate::card`]. A click on the figure mutes the mic; only a real
//! click on the badge turns it on again.

use std::time::{Duration, Instant};

use crate::{
    Agent,
    assistant::{self, Assistant},
    card::{self, Outcome, Shown},
    chat::{self, Where},
    context,
    rows::Helper,
};
use chora_kit::{
    ask::Question,
    hud::{Anchor, ChatForm},
    words::{self, Language, Word},
};
use chora_scene::{Command, NodeKind, OutputInfo, PropsUpdate, ipc::ClientError};

use serde_json::{Value, json};

/// The client name of the voice agent before its first event.
const VOICE: &str = "voice";

/// The most helpers that the context counts.
const MAX_HELPERS: usize = 64;

/// How long the card of a question waits for a client of the slot that
/// has said nothing yet and may not run.
const PLACE_WAIT: Duration = Duration::from_millis(500);
/// How long it waits for one that keeps a place on the page: it answers
/// each question, late on a busy host, unless it hangs.
const BUSY_WAIT: Duration = Duration::from_secs(3);

/// The time between two tries to ask the voice agent for its state.
const ASK_EVERY: Duration = Duration::from_millis(250);

/// How long one call to `state` of the voice agent may take.
const ASK_WAIT: Duration = Duration::from_millis(500);

/// The most tries to ask the voice agent for its state after it connected.
const ASK_TRIES: u8 = 20;

/// How long after the start the paperclip greets, when no question to the
/// voice agent is open.
pub const GREET_AFTER: Duration = Duration::from_millis(1500);

/// How long the greeting stays in the balloon.
const GREET_FOR: Duration = Duration::from_secs(12);

/// How long the greeting waits, when a window lies under its balloon, before
/// it looks again.
const GREET_RETRY: Duration = Duration::from_millis(500);

/// Whether a window of a query lies on an area (x, y, width, height): a
/// visible surface with a rectangle that meets it.
pub fn window_meets(nodes: &[Value], [x, y, w, h]: [i32; 4]) -> bool {
    nodes
        .iter()
        .filter(|node| node["visible"].as_bool().unwrap_or(true))
        .filter_map(|node| node["rects"].as_object())
        .flat_map(|rects| rects.values())
        .any(|rect| {
            let side = |at: usize| rect[at].as_f64().unwrap_or(0.0);
            let [rx, ry, rw, rh] = [side(0), side(1), side(2), side(3)];
            rw > 0.0
                && rh > 0.0
                && rx < f64::from(x + w)
                && f64::from(x) < rx + rw
                && ry < f64::from(y + h)
                && f64::from(y) < ry + rh
        })
}

/// The file whose presence says that the paperclip greeted.
fn greeted_file(home: Option<std::path::PathBuf>) -> Option<std::path::PathBuf> {
    Some(home?.join("chora").join("assistant-greeted"))
}

/// Whether the paperclip has not greeted yet in this state of the session.
pub fn greeting_pending() -> bool {
    greeting_pending_in(chora_scene::paths::state_home())
}

/// The same for a state home that the caller names.
fn greeting_pending_in(home: Option<std::path::PathBuf>) -> bool {
    greeted_file(home).is_some_and(|file| !file.exists())
}

/// How long after the figure of xp shows the first time the paperclip greets.
pub const GREET_ON_ENTRY: Duration = Duration::from_millis(600);

/// Remembers the greeting; when that fails the paperclip greets again at
/// the next start.
fn remember_greeting(home: Option<std::path::PathBuf>) {
    let Some(file) = greeted_file(home) else {
        return;
    };
    let dir = file.parent().map(chora_scene::paths::private_dir);
    if dir.is_some_and(|made| made.is_ok()) {
        let _ = std::fs::write(&file, b"1\n");
    }
}

impl Agent {
    /// When the greeting is due.
    pub fn greet_due(&self) -> Option<Instant> {
        self.greet
    }

    /// The first time that the figure of xp shows, the paperclip greets in
    /// its balloon: how to ask and how to close, or that no helper is set
    /// up. It never greets twice.
    pub fn greet_step(&mut self, now: Instant) -> Result<(), ClientError> {
        if self.greet.is_none_or(|at| at > now) {
            return Ok(());
        }
        if self.state_ask.is_some() {
            self.greet = Some(now + ASK_EVERY);
            return Ok(());
        }
        self.greet = None;
        if self.assistant.is_none()
            || self.values.chat().form != ChatForm::Xp
            || self.card.is_some()
        {
            return Ok(());
        }
        let covered = !self.greet_over && self.window_under_the_balloon();
        self.greet_with(now, covered)
    }

    /// The look of xp draws now: when the paperclip has not greeted yet, because the session began in
    /// another look and the time of its first start passed there, it greets soon, over a window, as the
    /// person stepped in on purpose (do-5). A start in xp has its time still: the look of xp that draws at the
    /// start is no entry, the greeting waits for a corner without a window (xp-30).
    pub fn greet_on_entry(&mut self, now: Instant) {
        if self.greet.is_none()
            && self.greeting.is_none()
            && self.values.chat().form == ChatForm::Xp
            && greeting_pending_in(self.state_home.clone())
        {
            self.greet = Some(now + GREET_ON_ENTRY);
            self.greet_over = true;
        }
    }

    /// The greeting itself, or a new try when a window lies under its
    /// balloon: the greeting is not spent then.
    pub fn greet_with(&mut self, now: Instant, covered: bool) -> Result<(), ClientError> {
        if covered {
            self.greet = Some(now + GREET_RETRY);
            return Ok(());
        }
        let helper = self.voice.is_some() || !self.helpers.is_empty();
        let word = if helper {
            Word::Greeting
        } else {
            Word::GreetingNoHelper
        };
        let text = word.text(self.language);
        remember_greeting(self.state_home.clone());
        self.greeting = Some(now + GREET_FOR);
        self.said = Some((text.to_owned(), now + GREET_FOR));
        let commands = self.say(text, GREET_FOR, now);
        self.apply(commands)
    }

    /// Whether a window of a client lies where the balloon of the greeting
    /// stands: the greeting never covers what a person works in.
    fn window_under_the_balloon(&mut self) -> bool {
        let Some(area) = self.assistant.as_ref().map(Assistant::reach) else {
            return false;
        };
        let nodes: Vec<Value> = self
            .rt
            .conn
            .call("scene.query", chora_scene::ipc::Query::new("kind:surface"))
            .unwrap_or_default();
        window_meets(&nodes, area)
    }

    /// Any press and a chat that opens take the greeting out of the
    /// balloon, also when its time is over: it does not come back with a
    /// helper that connects later or with a chat that closes.
    pub fn greeting_gone(&mut self) -> Vec<Command> {
        if self.greeting.take().is_none() {
            return Vec::new();
        }
        let ours = |word: Word| {
            self.said
                .as_ref()
                .is_some_and(|(t, _)| t == word.text(self.language))
        };
        if !ours(Word::Greeting) && !ours(Word::GreetingNoHelper) {
            return Vec::new();
        }
        self.said = None;
        self.assistant
            .as_mut()
            .map(Assistant::hush)
            .unwrap_or_default()
    }

    /// A window that opens under the balloon of the greeting takes it away.
    pub fn greeting_under_a_window(&mut self, now: Instant) -> Vec<Command> {
        if self.greeting.is_some_and(|until| until > now) && self.window_under_the_balloon() {
            return self.greeting_gone();
        }
        Vec::new()
    }

    /// Asks the voice agent for its state, so that the figure shows after
    /// a start or restart of chora-assistant while the agent is awake.
    pub fn ask_voice(&mut self) -> Result<(), ClientError> {
        self.claim_indicator(false);
        self.ask_state()?;
        Ok(())
    }

    /// Calls `state` of the voice agent and shows what it answers. False
    /// when the call is worth a new try: no answer in [`ASK_WAIT`], or the
    /// method is not exported yet. An answer without a state leaves the
    /// state as it is.
    fn ask_state(&mut self) -> Result<bool, ClientError> {
        let client = self.voice.as_ref().map_or(VOICE, |(c, _)| c.as_str());
        let call = json!({"client": client, "method": "state", "params": {}});
        let state: Value = match self.rt.conn.call_within("methods.call", call, ASK_WAIT) {
            Ok(state) => state,
            Err(ClientError::Io(_)) => return Ok(false),
            Err(ClientError::Rpc(error)) if error.message.ends_with("is no exported method") => {
                return Ok(false);
            }
            Err(ClientError::Rpc(_) | ClientError::Json(_)) => return Ok(true),
            Err(error) => return Err(error),
        };
        let Some(name) = state["state"].as_str() else {
            return Ok(true);
        };
        self.voice = Some((VOICE.to_owned(), assistant::context_state(name)));
        self.muted = state["muted"]["mic"].as_bool().unwrap_or(false);
        self.machine.seed(&state);
        let now = chora_kit::clock::now();
        let mut commands = self.sync_assistant(now)?;
        commands.extend(self.sync_badge()?);
        commands.extend(self.greeting_follows_helper(now));
        self.apply(commands)?;
        Ok(true)
    }

    /// When the button that took no click shows its normal state again.
    pub fn flash_due(&self) -> Option<Instant> {
        self.flash.as_ref().map(|(_, at)| *at)
    }

    /// Puts the button that took no click back.
    pub fn flash_step(&mut self, now: Instant) -> Result<(), ClientError> {
        let Some((node, _)) = self.flash.take_if(|(_, at)| *at <= now) else {
            return Ok(());
        };
        if self.card.is_none() {
            return Ok(());
        }
        self.apply(vec![card::pressed(&node, false)])
    }

    /// When the next try to ask the voice agent for its state is due.
    pub fn ask_due(&self) -> Option<Instant> {
        self.state_ask.map(|(at, _)| at)
    }

    /// Tries to ask the voice agent for its state after it connected. The
    /// agent exports its methods after its `hello`, so a try can come too
    /// early; it repeats [`ASK_TRIES`] times.
    pub fn ask_step(&mut self, now: Instant) -> Result<(), ClientError> {
        let Some((_, left)) = self.state_ask.filter(|(at, _)| *at <= now) else {
            return Ok(());
        };
        self.state_ask = if self.ask_state()? || left <= 1 {
            None
        } else {
            Some((now + ASK_EVERY, left - 1))
        };
        Ok(())
    }

    /// An event of the voice agent: `NAME.state` sets the state and the
    /// mic, `NAME.say` shows a sentence, and `NAME.confirm` shows a question
    /// with its full detail until its end. The events of sub-agents, which
    /// carry a name of their own, leave the figure alone. `voice.*` also
    /// matches a client named `voice.evil`: only the agent itself drives the
    /// figure.
    pub fn voice_event(
        &mut self,
        event: &str,
        client: &str,
        data: &Value,
    ) -> Result<Vec<Command>, ClientError> {
        if client != VOICE {
            return Ok(Vec::new());
        }
        self.claim_indicator(true);
        let kind = event.strip_prefix(client).and_then(|e| e.strip_prefix('.'));
        let now = chora_kit::clock::now();
        if let Some(helper) = helper_of(kind, data, client) {
            if kind == Some("state") {
                self.helper_state(helper, data, now);
                self.chat_voice(event, data);
            }
            if kind == Some("remove") {
                self.helper_gone(helper, now);
                self.chat_voice(event, data);
            }
            let mut commands = self.sync_assistant(now)?;
            commands.extend(self.sync_row()?);
            commands.extend(self.sync_task());
            commands.extend(self.greeting_follows_helper(now));
            return Ok(commands);
        }
        match kind {
            Some("state") => {
                let state = data.get("state").and_then(Value::as_str).unwrap_or("");
                self.voice = Some((client.to_owned(), assistant::context_state(state)));
                if let Some(mic) = data["muted"]["mic"].as_bool() {
                    self.muted = mic;
                }
                let mut commands = self.sync_assistant(now)?;
                commands.extend(self.sync_badge()?);
                commands.extend(self.greeting_follows_helper(now));
                Ok(commands)
            }
            Some("say") => {
                self.voice = Some((client.to_owned(), "speaking"));
                let mut commands = self.sync_assistant(now)?;
                let text = data.get("text").and_then(Value::as_str).unwrap_or("");
                let time = Duration::from_millis(data["duration_ms"].as_u64().unwrap_or(0));
                if !text.is_empty() && self.card.is_none() {
                    self.said = Some((text.to_owned(), now + time));
                    commands.extend(self.say(text, time, now));
                }
                Ok(commands)
            }
            Some("confirm") => {
                let commands = self.confirm(data)?;
                self.chat_voice(event, data);
                Ok(commands)
            }
            _ => Ok(Vec::new()),
        }
    }

    /// The greeting that said "no helper is set up" is said again as the
    /// plain greeting once the agent or a helper is there, for what is left
    /// of its time; it never stays to be wrong.
    fn greeting_follows_helper(&mut self, now: Instant) -> Vec<Command> {
        if self.voice.is_none() && self.helpers.is_empty() {
            return Vec::new();
        }
        let no_helper = Word::GreetingNoHelper.text(self.language);
        let until = match &self.said {
            Some((text, until)) if *until > now && text == no_helper => *until,
            _ => return Vec::new(),
        };
        let text = Word::Greeting.text(self.language);
        self.said = Some((text.to_owned(), until));
        self.say(text, until - now, now)
    }

    /// Notes the state of a helper for the context; the helpers that the
    /// agent names are at most [`MAX_HELPERS`].
    fn helper_state(&mut self, name: &str, data: &Value, now: Instant) {
        let helper = Helper {
            state: assistant::context_state(data["state"].as_str().unwrap_or("")),
            task: chora_kit::chat::sanitize(data["task"].as_str().unwrap_or("")),
            steps: data["step"].as_u64().zip(data["steps"].as_u64()),
        };
        if self.helpers.len() < MAX_HELPERS || self.helpers.contains_key(name) {
            self.helpers.insert(name.to_owned(), helper);
        }
        let agents = context::agents_of(self.helpers.values().map(|helper| helper.state));
        self.switcher.set_agents(agents, now);
    }

    /// The task of the busy helper in the island of the folder.
    fn sync_task(&mut self) -> Vec<Command> {
        let task = crate::rows::island_task(self.language, &self.helpers);
        match self.assistant.as_mut() {
            Some(a) => a.set_task(&mut self.theme, &task),
            None => Vec::new(),
        }
    }

    /// A helper ended: it no longer counts for the context.
    fn helper_gone(&mut self, name: &str, now: Instant) {
        self.helpers.remove(name);
        let agents = context::agents_of(self.helpers.values().map(|helper| helper.state));
        self.switcher.set_agents(agents, now);
    }

    /// Shows a sentence in the balloon, through the template and the length
    /// of the folder.
    fn say(&mut self, text: &str, time: Duration, now: Instant) -> Vec<Command> {
        if self.chat.is_open() {
            self.chat.agent_said(text);
            return Vec::new();
        }
        let row = self.line_box();
        let Some(a) = self.assistant.as_mut() else {
            return Vec::new();
        };
        a.set_line_box(row);
        let line = a.line();
        let mut shown = chora_kit::hud::render(&line.text, &json!({ "text": text }));
        if let Some(most) = line.max_chars {
            shown = shown.chars().take(most).collect();
        }
        a.say(&mut self.theme, &shown, time, now)
    }

    /// A question opens the balloon of the figure, so that its card shows
    /// inside: with the helper that asks, else with the list.
    fn open_balloon_for_question(&mut self) {
        if self.card.is_some() || !self.balloon_chat() || self.chat.is_open() {
            return;
        }
        if let Err(err) = self.chat_show(self.asking().as_deref(), None) {
            crate::log::log_warn!("chora-assistant: the balloon for the question: {err}");
        }
    }

    /// Whether the chat is the balloon of the figure: a `bubble` chat of a
    /// folder whose figure shows.
    pub fn balloon_chat(&self) -> bool {
        self.assistant.is_some() && self.values.chat().style == chora_kit::hud::ChatStyle::Bubble
    }

    /// The chat opened or closed. Open, it is the one surface: it takes
    /// in the sentence, the last one when it is the balloon of the figure,
    /// else the one still spoken, and the balloon of the sentence goes.
    /// A sentence whose time is over does not go in: it is not in the
    /// balloon any more. Closed, the balloon of the figure shows the last
    /// sentence again, and another look the sentence that the agent still
    /// speaks.
    pub fn chat_toggled(&mut self, open: bool, now: Instant) -> Vec<Command> {
        let balloon = self.balloon_chat();
        let gone = if open {
            self.greeting_gone()
        } else {
            Vec::new()
        };
        let last = (self.said.as_ref())
            .filter(|(_, until)| balloon || *until > now)
            .map(|(text, _)| text.clone());
        if open {
            let current = (self.said.as_ref()).filter(|(_, until)| *until > now);
            if let Some((text, _)) = current {
                self.chat.agent_said(text);
            }
            return self.assistant.as_mut().map_or(gone, Assistant::hush);
        }
        if !balloon {
            return self.say_again(now);
        }
        last.map(|text| self.say(&text, Duration::ZERO, now))
            .unwrap_or_default()
    }

    /// Shows the sentence again that the agent still speaks, on a figure
    /// that was built again.
    pub fn say_again(&mut self, now: Instant) -> Vec<Command> {
        match self.said.clone() {
            Some((text, until)) if until > now && self.card.is_none() => {
                self.say(&text, until - now, now)
            }
            _ => Vec::new(),
        }
    }

    /// The figure of the output, or where the neutral dot would stand.
    fn figure_rect(&self, output: &OutputInfo) -> [i32; 4] {
        self.assistant.as_ref().map_or_else(
            || {
                let size = [24, 24];
                let [x, y] = assistant::origin(
                    Anchor::BottomRight,
                    assistant::work_area(output),
                    size,
                    [16, 16],
                );
                [x, y, size[0], size[1]]
            },
            Assistant::rect,
        )
    }

    /// The helper that has a question: the title of a card names it when
    /// the event does not.
    fn asking(&self) -> Option<String> {
        (self.helpers.iter())
            .find(|(_, helper)| helper.state == "question")
            .map(|(name, _)| name.clone())
    }

    /// A card for a question on an output, not placed yet.
    fn new_card(&self, question: Question, (buttons, output): (bool, &str)) -> Shown {
        let (ink, face) = self.card_ink();
        Shown {
            id: question.answer_id.clone(),
            card: chora_kit::ask::Card::new(question, Instant::now()),
            buttons,
            output: output.to_owned(),
            origin: [0, 0],
            notice: false,
            too_long: false,
            max_width: None,
            glass: (self.values.chat().style == chora_kit::hud::ChatStyle::Glass)
                .then_some(self.values.dark),
            ink,
            face,
        }
    }

    /// The question of `voice.confirm`. In a look whose page keeps a place
    /// for the card, a closed chat has none yet: the card waits for the
    /// event `chat.slot` that follows the question, so that it appears once
    /// and in its place.
    pub(crate) fn confirm(&mut self, data: &Value) -> Result<Vec<Command>, ClientError> {
        let asks = Question::from_event(data, None).is_some();
        let slot = self.values.chat().slot.is_some();
        if asks && slot && self.card.is_none() && !self.chat.is_open() {
            let wait = self.line_slot.as_ref().map_or(PLACE_WAIT, |_| BUSY_WAIT);
            self.placing = Some((data.clone(), Instant::now() + wait));
            return Ok(Vec::new());
        }
        let id = chora_kit::ask::event_id(data);
        if !asks && (self.placing.as_ref()).is_some_and(|(q, _)| chora_kit::ask::event_id(q) == id)
        {
            self.placing = None;
        }
        self.ask(data)
    }

    /// When the card of a question waits no longer for its place.
    pub fn placing_due(&self) -> Option<Instant> {
        self.placing.as_ref().map(|(_, until)| *until)
    }

    /// The client of the slot said nothing: the card shows without it.
    pub fn placing_step(&mut self, now: Instant) -> Result<(), ClientError> {
        if self.placing_due().is_some_and(|until| until <= now) {
            return self.placed();
        }
        Ok(())
    }

    /// The place of a waiting question is known: its card shows.
    pub fn placed(&mut self) -> Result<(), ClientError> {
        let Some((data, _)) = self.placing.take() else {
            return Ok(());
        };
        let commands = self.ask(&data)?;
        self.apply(commands)
    }

    /// A question as a card, once and in one place until it ends; its end
    /// takes the card away. A question whose whole text does not fit has no
    /// buttons and is refused at once.
    fn ask(&mut self, data: &Value) -> Result<Vec<Command>, ClientError> {
        let Some(mut question) = Question::from_event(data, None) else {
            return Ok(self.end_card(data));
        };
        if question.agent.is_none() {
            question.agent = self.asking();
        }
        let id = question.answer_id.clone();
        if !self.settings.value.enabled || self.card.as_ref().is_some_and(|c| c.id == id) {
            return Ok(Vec::new());
        }
        self.open_balloon_for_question();
        self.chat.question_of(question.agent.as_deref());
        let Some((output, scale)) = self.output()? else {
            return Ok(Vec::new());
        };
        self.card_fonts();
        self.card_theme.set_scale(scale);
        let figure = self.figure_rect(&output);
        let top = self.ensure_top(&output.name);
        self.apply(top)?;
        let mut commands = Vec::new();
        let mut shown = self.new_card(question, (data["buttons"] == true, &output.name));
        self.place_card(&mut shown, figure, &output)?;
        if self.chat.question_asked() == Where::Chat && self.chat.is_open() {
            self.chat_draw()?;
        }
        let language = self.language;
        commands.extend(self.flush_leaving());
        let replaced = self.card.take();
        if let Some(old) = &replaced {
            commands.extend(card::hide(old));
        }
        let drawn = card::show(&mut self.card_theme, &shown, language, output.size, true);
        commands.extend(if replaced.is_none() {
            card::fade_in(drawn)
        } else {
            drawn
        });
        if self.badge {
            let rect = card::rect(&self.card_theme, &shown, language, output.size);
            commands.push(card::badge_move(
                &self.card_theme,
                language,
                (figure, assistant::work_area(&output)),
                Some(rect),
            ));
        }
        if shown.too_long {
            let refusal = json!({"id": shown.id, "yes": false});
            if let Err(err) = self.voice_call(chora_kit::ask::ANSWER_METHOD, &refusal) {
                crate::log::log_warn!("chora-assistant: voice: confirm.answer: {err}");
            }
        }
        self.card = Some(shown);
        commands.extend(self.raise_badge());
        Ok(commands)
    }

    /// The family of the card: the sans of the look where the folder names
    /// a slot, else the one of the host. The fonts stay those of the host:
    /// a family by name, never a font file of a folder.
    fn card_fonts(&mut self) {
        let want = if self.values.slot || self.values.chat().form == ChatForm::Xp {
            self.values.font.clone()
        } else {
            crate::HOST_FAMILY.to_owned()
        };
        if want == self.card_family {
            return;
        }
        match card::theme(&self.source.cache, &want) {
            Ok(theme) => {
                self.card_theme = theme;
                self.card_family = want;
            }
            Err(err) => crate::log::log_warn!("chora-assistant: card fonts: {err}"),
        }
    }

    /// What the card is drawn in: the page of the look where the folder
    /// names a slot, else the card of the host.
    fn card_ink(&self) -> (card::Ink, Option<chat::Face>) {
        let look = self.values.chat();
        if look.form == ChatForm::Xp {
            let ink = if self.values.dark {
                card::Ink::XP_DARK
            } else {
                card::Ink::XP
            };
            return (ink, chat::Face::of(&look));
        }
        if !self.values.slot {
            if look.card == chora_kit::hud::CardLook::Chat {
                return (chat_ink(&look), None);
            }
            return (card::Ink::HOST, None);
        }
        let (fill, text, muted, face) = chat::page_ink(&look);
        (card::Ink::page(fill, text, muted), face)
    }

    /// The end of a question, by `done` with its id.
    fn end_card(&mut self, data: &Value) -> Vec<Command> {
        let Some(id) = chora_kit::ask::event_id(data) else {
            return Vec::new();
        };
        if self.card.as_ref().is_some_and(|c| c.id == id) {
            return self.close_card();
        }
        Vec::new()
    }

    /// Takes the card away: its answer reached voice, which ends the
    /// question with `done` too, but an agent that does not say so leaves
    /// no card on the screen after the answer.
    fn close_card(&mut self) -> Vec<Command> {
        let old = self.card.take();
        self.chat.question_ended();
        let Some(old) = old else {
            return Vec::new();
        };
        let mut commands = self.flush_leaving();
        let (fade, away) = card::leave(&old);
        let wait = Duration::from_secs_f64(card::FADE_MS / 1000.0);
        self.leaving = Some((chora_kit::clock::now() + wait, away));
        commands.extend(fade);
        commands
    }

    /// The commands that take away a card that finished fading out.
    fn flush_leaving(&mut self) -> Vec<Command> {
        self.leaving
            .take()
            .map(|(_, away)| away)
            .unwrap_or_default()
    }

    /// When the card that leaves is gone.
    pub fn leaving_due(&self) -> Option<Instant> {
        self.leaving.as_ref().map(|(at, _)| *at)
    }

    /// Takes the card away once its fade is over.
    pub fn leaving_step(&mut self, now: Instant) -> Result<(), ClientError> {
        if self.leaving.as_ref().is_some_and(|(at, _)| *at <= now) {
            let commands = self.flush_leaving();
            self.apply(commands)?;
        }
        Ok(())
    }

    /// The width, the size and the corner of a new card; a card that
    /// replaces another keeps the place of the old one.
    fn place_card(
        &mut self,
        shown: &mut Shown,
        figure: [i32; 4],
        output: &OutputInfo,
    ) -> Result<(), ClientError> {
        let kept = self.card.as_ref().map(|old| (old.origin, old.max_width));
        let view = match kept {
            Some(_) => None,
            None => self.card_view()?,
        };
        if kept.is_none()
            && let Some(origin) = self.slot_origin(shown, output)
        {
            shown.origin = origin;
            return Ok(());
        }
        shown.max_width = kept.map_or(view.as_ref().map(|(_, width)| *width), |(_, w)| w);
        let (theme, language) = (&self.card_theme, self.language);
        shown.too_long = !card::fits(theme, shown, language, output.size);
        shown.buttons &= !shown.too_long;
        let size = card::size(theme, shown, language, output.size);
        shown.origin = match (kept, view) {
            (Some((old, _)), _) => old,
            (None, Some((frame, _))) => {
                let frame = chat::Frame {
                    lift: size[1] + chat::GAP,
                    ..frame
                };
                let hint = self.chat.hint_room(theme, &frame, language);
                let origin = chat::card_origin(&frame, size, hint);
                self.chat.card_shown(origin[1], size[1]);
                origin
            }
            (None, None) => card::place(figure, size, assistant::work_area(output)),
        };
        Ok(())
    }

    /// The corner of a card in the box that the client of the slot keeps
    /// for it while the chat is closed, as wide as the box. None where it
    /// has no box, or the whole question does not fit into it.
    fn slot_origin(&self, shown: &mut Shown, output: &OutputInfo) -> Option<[i32; 2]> {
        let slot = self
            .slot_for(&output.name)
            .filter(|_| !self.chat.is_open())?;
        let mut card = Shown {
            max_width: Some(slot[2]),
            ..shown.clone()
        };
        card.too_long = !card::fits(&self.card_theme, &card, self.language, output.size);
        let size = card::size(&self.card_theme, &card, self.language, output.size);
        if card.too_long || size[1] > slot[3] {
            return None;
        }
        *shown = card;
        Some([slot[0], slot[1]])
    }

    /// The card stands in the box of the slot when the client moves it, or
    /// when the chat that held the card closed.
    pub fn card_takes_slot(&mut self) -> Result<Vec<Command>, ClientError> {
        let Some((output, _)) = self.output()? else {
            return Ok(Vec::new());
        };
        let Some(mut shown) = self.card.take() else {
            return Ok(Vec::new());
        };
        let origin = self.slot_origin(&mut shown, &output);
        let moved = origin.is_some_and(|origin| card::follow(&mut shown, origin));
        let commands = if moved {
            self.show_again(&shown, output.size)
        } else {
            Vec::new()
        };
        self.card = Some(shown);
        Ok(commands)
    }

    /// The commands that draw a card at another place.
    fn show_again(&mut self, shown: &Shown, screen: [i32; 2]) -> Vec<Command> {
        let mut commands = card::hide(shown);
        let theme = &mut self.card_theme;
        commands.extend(card::show(theme, shown, self.language, screen, true));
        commands
    }

    /// Where a card that appears now goes, and where it stays: the frame
    /// and the width of the chat view if one is open, else the figure.
    fn card_view(&mut self) -> Result<Option<(chat::Frame, i32)>, ClientError> {
        if self.chat.question_asked() != Where::Chat {
            return Ok(None);
        }
        Ok(self.chat_frame()?.map(|frame| {
            let width = chat::card_width(&frame);
            (frame, width)
        }))
    }

    /// The group of the card and the badge, above the group of the folder,
    /// made once for an output.
    fn ensure_top(&mut self, output: &str) -> Vec<Command> {
        if self.top.as_deref() == Some(output) {
            return Vec::new();
        }
        let mut commands = Vec::new();
        if self.top.take().is_some() {
            commands.push(Command::Remove {
                id: card::TOP.into(),
                to: None,
            });
            self.badge = false;
        }
        self.top = Some(output.to_owned());
        commands.push(Command::Create {
            id: card::TOP.into(),
            kind: NodeKind::Group,
            parent: format!("screen:{output}"),
            props: PropsUpdate::default(),
        });
        commands
    }

    /// Puts the badge above the card.
    fn raise_badge(&self) -> Vec<Command> {
        if !self.badge {
            return Vec::new();
        }
        vec![Command::Move {
            id: card::BADGE.into(),
            parent: None,
            index: None,
        }]
    }

    /// Shows the badge while the mic is muted and the figure shows, and
    /// takes it away otherwise.
    pub fn sync_badge(&mut self) -> Result<Vec<Command>, ClientError> {
        let figure = self.assistant.as_ref().map(Assistant::rect);
        let want = self.muted && figure.is_some();
        if want == self.badge {
            return Ok(Vec::new());
        }
        let (Some(figure), true) = (figure, want) else {
            self.badge = false;
            return Ok(vec![Command::Remove {
                id: card::BADGE.into(),
                to: None,
            }]);
        };
        let Some((output, scale)) = self.output()? else {
            return Ok(Vec::new());
        };
        self.card_theme.set_scale(scale);
        let mut commands = self.ensure_top(&output.name);
        let ink = self.card_ink().0;
        let (theme, language) = (&self.card_theme, self.language);
        let avoid = self
            .card
            .as_ref()
            .map(|shown| card::rect(theme, shown, language, output.size));
        commands.extend(card::badge(
            (&mut self.card_theme, ink),
            language,
            (figure, assistant::work_area(&output)),
            avoid,
        ));
        self.badge = true;
        Ok(commands)
    }

    /// The badge goes with the figure when an open chat moves it.
    pub fn badge_follows(&mut self) -> Result<Vec<Command>, ClientError> {
        let figure = self.assistant.as_ref().map(Assistant::rect);
        let Some(figure) = figure.filter(|_| self.badge) else {
            return Ok(Vec::new());
        };
        let Some((output, _)) = self.output()? else {
            return Ok(Vec::new());
        };
        let (theme, language) = (&self.card_theme, self.language);
        let avoid = (self.card.as_ref()).map(|s| card::rect(theme, s, language, output.size));
        let place = (figure, assistant::work_area(&output));
        Ok(vec![card::badge_move(theme, language, place, avoid)])
    }

    /// The voice agent connected: it shows its own state indicator until
    /// a claim.
    pub fn voice_connected(&mut self, name: &str) {
        if name == VOICE {
            self.claim_due = true;
            self.claim_indicator(false);
            self.state_ask = Some((Instant::now(), ASK_TRIES));
        }
    }

    /// Asks the voice agent to hide its own state indicator, since the
    /// figure shows the state, while one is due and the assistant is
    /// enabled. An error, such as no agent or an agent without the
    /// method, only leaves it due; after an event of the agent (`last`)
    /// it is no longer due.
    pub fn claim_indicator(&mut self, last: bool) {
        if !self.claim_due || !self.settings.value.enabled {
            return;
        }
        let done = self.voice_call("indicator.claim", &json!({})).is_ok();
        self.claim_due = !done && !last;
    }

    /// The voice agent closed its connection: its question ends with it,
    /// also beside a figure that stays without an agent.
    pub fn voice_gone(&mut self, name: &str) -> Result<Vec<Command>, ClientError> {
        if name == VOICE {
            self.claim_due = true;
            self.state_ask = None;
            self.placing = None;
        }
        if self.voice.as_ref().is_none_or(|(client, _)| client != name) {
            return Ok(Vec::new());
        }
        self.voice = None;
        self.chat.voice_left();
        self.helpers.clear();
        self.switcher.set_agents("none", chora_kit::clock::now());
        let mut commands = self.sync_assistant(chora_kit::clock::now())?;
        if self.card.is_some() {
            commands.extend(self.close_card());
        }
        commands.extend(self.sync_row()?);
        Ok(commands)
    }

    /// The words of a state, in the language of the screen.
    fn state_label(&self, state: &str) -> String {
        door_label(self.language, state, self.machine.named().is_none())
    }

    /// The answer of `state.get` (KIT7): the state of the helper machine,
    /// the words of a helper door and the helper surfaces that show, the
    /// one presenter of the helper. While a chat is open on a helper, the
    /// door says the state of its header, so that the bar and the chat
    /// never say two states (rpt3-2); the `helper` word stays the one of
    /// the machine, which tells an answer from rest.
    pub fn presented(&self) -> Value {
        let mut shown = Vec::new();
        if self.assistant.is_some() {
            shown.push(assistant::CLIP);
        }
        if self.card.is_some() {
            shown.push(card::CARD);
        }
        if self.chat.is_open() {
            shown.push(chat::CHAT);
        }
        let door = match self.chat.shown_state() {
            Some((name, state)) => chora_kit::words::row(self.language, &name, state, ""),
            None => self.door(),
        };
        json!({"helper": self.machine.word(), "door": door, "shown": shown})
    }

    /// What the voice agent does, for the words of a helper at rest beside a
    /// `quiet` figure, which shows no state of its own: `listening` as long
    /// as the microphone is open, `muted` while it is off.
    fn heard(&self) -> Option<&'static str> {
        let (_, state) = self.voice.as_ref().filter(|_| self.values.quiet)?;
        if self.muted {
            return Some("muted");
        }
        Some(*state).filter(|s| !matches!(*s, "asleep" | "idle"))
    }

    /// The words of the helper door: the state of the helper, and at rest
    /// what the voice agent does ([`Self::heard`]).
    fn door(&self) -> String {
        use chora_kit::helper::State;
        let said = self.machine.door(self.language, false);
        let Some(state) = self.heard() else {
            return said;
        };
        match self.machine.named() {
            Some((name, raw, _)) if State::of(raw) == State::Idle => {
                chora_kit::words::row(self.language, name, state, "")
            }
            Some(_) => said,
            None => self.state_label(state),
        }
    }

    /// Shows the figure or hides it, as an open chat, a card, the badge of
    /// the muted mic and the sentence want it, and while the agent thinks or
    /// works on what the person asked. Over a window on the full
    /// screen every figure is quiet.
    pub fn shown_figure(&mut self) -> Option<Command> {
        let glass = self.values.chat().style == chora_kit::hud::ChatStyle::Glass;
        let glass_chat = glass && self.chat.is_open();
        let busy = matches!(self.voice, Some((_, "thinking" | "working")));
        let beside = self.card.is_some() || self.badge || busy;
        let rests = self.values.quiet || (self.switcher.full_screen() && !self.chat.is_open());
        self.assistant.as_mut()?.show((beside, rests), glass_chat)
    }

    /// Shows, moves into its state or removes the figure, as the agent,
    /// the settings and the outputs want it. With a muted mic it does not
    /// listen: it sleeps without a word, and the badge says why. Without the
    /// figure there is no card and no badge.
    pub fn sync_assistant(&mut self, now: Instant) -> Result<Vec<Command>, ClientError> {
        self.chat.voice_does(self.heard());
        let enabled = self.settings.value.enabled;
        let heard = self.voice.as_ref().map(|(_, s)| *s);
        self.switcher
            .set_state(heard.filter(|_| enabled).unwrap_or("asleep"), now);
        let door = self.values.chat().form == ChatForm::Xp;
        let deaf = self.muted && heard == Some("listening");
        let heard = if deaf { Some("asleep") } else { heard };
        let want = enabled.then(|| heard.or(door.then_some("idle"))).flatten();
        let label = want
            .filter(|_| !deaf)
            .map(|state| self.state_label(state))
            .unwrap_or_default();
        match (want, self.assistant.as_mut()) {
            (None, None) => Ok(Vec::new()),
            (None, Some(_)) => {
                self.assistant = None;
                let mut commands = vec![Assistant::remove()];
                commands.extend(self.drop_top());
                Ok(commands)
            }
            (Some(state), Some(a)) => Ok(a.set_state(&mut self.theme, (state, &label), now)),
            (Some(state), None) => {
                let Some((output, scale)) = self.output()? else {
                    return Ok(Vec::new());
                };
                self.theme.set_scale(scale);
                let anchor = self
                    .settings
                    .value
                    .position
                    .map_or(self.values.anchor, anchor_of);
                let (mut a, mut commands) = Assistant::new(
                    &mut self.theme,
                    &self.values,
                    (&output, anchor),
                    (state, &label, now),
                );
                commands.extend(a.set_over_window(&mut self.theme, self.in_pane));
                self.assistant = Some(a);
                commands.extend(self.sync_task());
                Ok(commands)
            }
        }
    }

    /// Takes the card, the badge and their group away. The question of the
    /// card ends with it: the chat then no longer waits on it.
    fn drop_top(&mut self) -> Vec<Command> {
        if self.card.take().is_some() {
            self.chat.question_ended();
        }
        self.badge = false;
        if self.top.take().is_none() {
            return Vec::new();
        }
        vec![Command::Remove {
            id: card::TOP.into(),
            to: None,
        }]
    }

    /// Builds the figure again, after a change of the outputs or of the
    /// settings. A card stays in its place on its output; on another output
    /// it appears anew, and its buttons take no click for a moment.
    pub fn replace_assistant(&mut self) -> Result<Vec<Command>, ClientError> {
        let now = chora_kit::clock::now();
        let had_figure = self.assistant.take().is_some();
        let card = self.card.take();
        if card.is_none() {
            self.percent = self.wanted_percent();
        }
        let mut commands = if had_figure {
            vec![Assistant::remove()]
        } else {
            Vec::new()
        };
        commands.extend(self.drop_top());
        commands.extend(self.sync_assistant(now)?);
        if let (Some(mut shown), Some((output, scale))) = (card, self.output()?) {
            self.card_theme.set_scale(scale);
            let figure = self.figure_rect(&output);
            commands.extend(self.ensure_top(&output.name));
            let theme = (&self.card_theme, self.language, figure);
            let area = assistant::work_area(&output);
            card::settle(
                &mut shown,
                (&output.name, output.size, area),
                theme,
                Instant::now(),
            );
            commands.extend(card::show(
                &mut self.card_theme,
                &shown,
                self.language,
                output.size,
                true,
            ));
            self.card = Some(shown);
        }
        commands.extend(self.say_again(now));
        commands.extend(self.sync_badge()?);
        commands.extend(self.sync_row()?);
        Ok(commands)
    }

    /// The card in the view of the chat follows the view when the field
    /// changes its height, so that it stands above the hint. A re-layout is
    /// no new question: the guard of its buttons does not start again.
    /// A card in the box of the slot is in the view once the chat opens in
    /// that box.
    pub fn card_follows(&mut self) -> Result<Vec<Command>, ClientError> {
        let in_slot = (self.card.as_ref()).is_some_and(|card| card.max_width.is_some())
            && self.chat.card_place() == Some(Where::Figure);
        let joins = in_slot && self.chat.is_open();
        if joins {
            self.chat.question_asked();
        }
        if !joins && self.chat.card_top().is_none() {
            return Ok(Vec::new());
        }
        let (Some(frame), Some((output, _))) = (self.chat_frame()?, self.output()?) else {
            return Ok(Vec::new());
        };
        let Some(mut shown) = self.card.take() else {
            return Ok(Vec::new());
        };
        let size = card::size(&self.card_theme, &shown, self.language, output.size);
        let hint = self.chat.hint_room(&self.card_theme, &frame, self.language);
        let origin = chat::card_origin(&frame, size, hint);
        if !card::follow(&mut shown, origin) && !joins {
            self.card = Some(shown);
            return Ok(Vec::new());
        }
        self.chat.card_shown(origin[1], size[1]);
        let commands = self.show_again(&shown, output.size);
        self.card = Some(shown);
        Ok(commands)
    }

    /// A card that stays at the figure steps aside of an open chat panel
    /// (x, y, width, height), as the figure does, and shows again at its
    /// new place. A card in the view of the chat is the view's.
    pub fn card_clears(&mut self, panel: Option<[i32; 4]>) -> Result<Vec<Command>, ClientError> {
        let (Some(panel), None) = (panel, self.chat.card_top()) else {
            return Ok(Vec::new());
        };
        let Some((output, _)) = self.output()? else {
            return Ok(Vec::new());
        };
        let Some(mut shown) = self.card.take() else {
            return Ok(Vec::new());
        };
        let size = card::size(&self.card_theme, &shown, self.language, output.size);
        if !card::clear_of(&mut shown, size, panel) {
            self.card = Some(shown);
            return Ok(Vec::new());
        }
        let commands = self.show_again(&shown, output.size);
        self.card = Some(shown);
        Ok(commands)
    }

    /// When the figure moves, blinks or fades its balloon next.
    pub fn assistant_due(&self) -> Option<Instant> {
        self.assistant.as_ref().map(Assistant::due)
    }

    /// Moves the figure on; a quiet one goes with its sentence.
    pub fn assistant_step(&mut self, now: Instant) -> Result<(), ClientError> {
        let Some(a) = self.assistant.as_mut().filter(|a| a.due() <= now) else {
            return Ok(());
        };
        let mut commands = a.step(&mut self.theme, now);
        commands.extend(self.shown_figure());
        self.apply(commands)
    }

    /// A click on the figure mutes the mic, if the folder says so. While the
    /// badge of the muted mic stands beside it, a click on either turns the
    /// mic on again.
    pub fn press_assistant(&mut self, injected: bool) -> Vec<Command> {
        if !self.assistant.as_ref().is_some_and(Assistant::mutes) {
            return Vec::new();
        }
        if self.badge {
            return self.press_badge(injected);
        }
        if injected {
            let text = Word::Injected.text(self.language);
            return self.say(text, Duration::ZERO, chora_kit::clock::now());
        }
        let muted = self.voice_call("mute", &json!({"mic": true})).map(|_| true);
        self.mic_says(muted.as_ref().ok().copied(), &muted)
    }

    /// A press on the badge turns the mic on, when a person pressed it; an
    /// injected press says that it does not count.
    pub fn press_badge(&mut self, injected: bool) -> Vec<Command> {
        if injected {
            let text = Word::Injected.text(self.language);
            return self.say(text, Duration::ZERO, chora_kit::clock::now());
        }
        let result = self
            .voice_call("mute", &json!({"mic": false}))
            .map(|_| false);
        self.mic_says(result.as_ref().ok().copied(), &result)
    }

    /// The badge and the balloon after a try to switch the mic: `now` is
    /// the state of the mic after it, `None` after an error. A sentence
    /// comes only where nothing else says it: not beside the badge, nor
    /// where the state word or an open chat says that the mic is on.
    fn mic_says(
        &mut self,
        now_muted: Option<bool>,
        result: &Result<bool, ClientError>,
    ) -> Vec<Command> {
        if let Err(err) = result {
            crate::log::log_warn!("chora-assistant: voice: {err}");
        }
        let word = match now_muted {
            Some(true) => Word::Muted,
            Some(false) => Word::MicOn,
            None => Word::MicError,
        };
        if let Some(muted) = now_muted {
            self.muted = muted;
            self.chat.voice_does(self.heard());
        }
        let mut commands = self.sync_badge().unwrap_or_default();
        let shown = match now_muted {
            Some(true) => self.badge,
            Some(false) => self.values.word.is_some() || self.chat.is_open(),
            None => false,
        };
        if !shown {
            let text = word.text(self.language);
            commands.extend(self.say(text, Duration::ZERO, chora_kit::clock::now()));
        }
        commands
    }

    /// A press on a button of the card: a person's press answers with
    /// `confirm.answer`; an injected press puts the line on the card and
    /// leaves it; a press too soon after the card appeared does nothing.
    /// True when `node` was a button.
    pub fn press_card(
        &mut self,
        node: &str,
        injected: bool,
    ) -> Result<(bool, Vec<Command>), ClientError> {
        let Some(shown) = self.card.as_mut() else {
            return Ok((false, Vec::new()));
        };
        let Some(outcome) = card::press(shown, node, injected, Instant::now()) else {
            return Ok((false, Vec::new()));
        };
        match outcome {
            Outcome::Answer(params) => {
                let answered = self.voice_call(chora_kit::ask::ANSWER_METHOD, &params);
                if let Err(err) = &answered {
                    crate::log::log_warn!("chora-assistant: voice: confirm.answer: {err}");
                    return Ok((true, Vec::new()));
                }
                Ok((true, self.close_card()))
            }
            Outcome::TooSoon => {
                crate::log::log_warn!(
                    "chora-assistant: a press on {node} came too soon after the card"
                );
                self.flash = Some((node.to_owned(), chora_kit::clock::now() + card::FLASH));
                Ok((true, vec![card::pressed(node, true)]))
            }
            Outcome::Notice => {
                shown.notice = true;
                let shown = shown.clone();
                let Some((output, _)) = self.output()? else {
                    return Ok((true, Vec::new()));
                };
                let commands = card::show(
                    &mut self.card_theme,
                    &shown,
                    self.language,
                    output.size,
                    false,
                );
                Ok((true, commands))
            }
        }
    }

    /// Calls a method of the voice agent.
    pub fn voice_call(&mut self, method: &str, params: &Value) -> Result<Value, ClientError> {
        let client = self.voice.as_ref().map_or(VOICE, |(c, _)| c.as_str());
        self.rt.conn.call_agent(client, method, params)
    }
}

/// The word of the figure for a state of the voice agent. While no helper
/// runs and the agent rests, the word says so, as the helper door of
/// every look does.
fn door_label(language: Language, state: &str, no_helper: bool) -> String {
    if no_helper && matches!(state, "asleep" | "listening" | "idle" | "muted") {
        return Word::NoHelperDoor.text(language).to_owned();
    }
    words::state(state)
        .map(|word| word.text(language).to_owned())
        .unwrap_or_default()
}

/// The anchor of a corner of the setting `position`.
/// The helper that an event of the agent is about: the `name` of a state
/// or a removal of a helper. A question names the helper that asks, for
/// the title of its card, and is the agent's own event.
fn helper_of<'a>(kind: Option<&str>, data: &'a Value, client: &str) -> Option<&'a str> {
    if kind == Some("confirm") {
        return None;
    }
    data.get("name")
        .and_then(Value::as_str)
        .filter(|name| *name != client)
}

/// What a card in the colours of the chat is drawn in: its edge has the
/// colour of the glow while the question waits.
fn chat_ink(look: &chora_kit::hud::Chat) -> card::Ink {
    let (fill, text, ..) = chat::page_ink(look);
    let border = chat::border_ink(look);
    let radius =
        (look.radius.and_then(|r| i32::try_from(r).ok())).unwrap_or(card::Ink::HOST.radius);
    card::Ink {
        edge: look.glow.unwrap_or(border),
        ..card::Ink::themed(fill, border, text, look.well.unwrap_or(fill), radius)
    }
}

fn anchor_of(corner: chora_draw::bubble::Corner) -> chora_kit::hud::Anchor {
    use chora_draw::bubble::Corner;
    use chora_kit::hud::Anchor;
    match corner {
        Corner::TopLeft => Anchor::TopLeft,
        Corner::TopRight => Anchor::TopRight,
        Corner::BottomLeft => Anchor::BottomLeft,
        Corner::BottomRight => Anchor::BottomRight,
    }
}

#[cfg(test)]
mod tests {
    use chora_draw::bubble::Corner;
    use chora_kit::hud::Anchor;

    use super::*;

    #[test]
    fn a_question_that_names_its_helper_is_a_question_of_the_agent() {
        let asked = serde_json::json!({"id": "51", "prompt": "Write notes.txt?", "name": "Atlas"});
        assert_eq!(helper_of(Some("confirm"), &asked, VOICE), None);
        let working = serde_json::json!({"name": "Atlas", "state": "working"});
        assert_eq!(helper_of(Some("state"), &working, VOICE), Some("Atlas"));
        assert_eq!(helper_of(Some("remove"), &working, VOICE), Some("Atlas"));
        let own = serde_json::json!({"name": VOICE, "state": "working"});
        assert_eq!(helper_of(Some("state"), &own, VOICE), None);
    }

    #[test]
    fn a_resting_agent_without_any_helper_says_no_helper() {
        let en = Language::En;
        assert_eq!(door_label(en, "listening", false), "Listening");
        for rests in ["asleep", "listening", "idle"] {
            assert_eq!(door_label(en, rests, true), "No helper", "{rests}");
        }
        for busy in ["thinking", "working", "speaking", "question"] {
            let word = door_label(en, busy, false);
            assert_eq!(door_label(en, busy, true), word, "{busy}");
        }
        assert_eq!(door_label(Language::De, "idle", true), "Kein Helfer");
    }

    #[test]
    fn the_setting_position_names_a_corner_anchor() {
        assert_eq!(anchor_of(Corner::TopLeft), Anchor::TopLeft);
        assert_eq!(anchor_of(Corner::BottomRight), Anchor::BottomRight);
    }

    /// A question is a box among boxes of the same fill: its edge has the
    /// accent of the look, its buttons keep the hairline.
    #[test]
    fn the_card_of_a_chat_with_a_glow_has_its_edge_in_that_colour() {
        let look = |glow: &str| {
            let text = format!("hud: 1\nchat: {{card: chat, border: [9, 9, 9]{glow}}}\n");
            chat_ink(&chora_kit::hud::parse(&text).unwrap().chat)
        };
        let plain = look("");
        assert_eq!((plain.edge, plain.border), ([9; 3], [9; 3]));
        let lit = look(", glow: [1, 2, 3]");
        assert_eq!((lit.edge, lit.border), ([1, 2, 3], [9; 3]));
    }
}
