//! The event loop methods: reading events, handling them, answering calls and the periodic tick.

use chora_kit::{
    clock,
    switch::Step,
    wm::{Created, focus},
};

use super::{
    Call, ClientError, Command, Duration, Event, Instant, Language, Panel, Reading, RpcError,
    SurfaceRequest, VOLUME_AGAIN, Value, Wm, is_own, known, taskbar, volume, without_reserve,
};

use crate::popup::Popup;

impl Wm {
    /// The next event, or `None` after a timeout.
    pub fn conn_event(&mut self, timeout: Duration) -> Result<Option<Event>, ClientError> {
        self.rt.conn.next_event_timeout(timeout)
    }

    /// The last of the moves of the pointer that queued up, and the event
    /// after them.
    pub fn last_move(&mut self, event: Event) -> Result<(Event, Option<Event>), ClientError> {
        chora_kit::runtime::last_move(&mut self.rt.conn, event)
    }

    /// Handles one event of the core, with one arm per event. Another
    /// client may ask to close a window of xp (`node.requested` close, D31),
    /// as the construct does on Super+x in a face (co-75).
    ///
    #[expect(
        clippy::too_many_lines,
        reason = "one match over every event kind, in dispatch order"
    )]
    pub(super) fn handle(&mut self, event: Event) -> Result<(), ClientError> {
        if self.helper.hear_asking(&event, &mut self.rt.conn) {
            let commands = self.show_microphone();
            self.apply(commands)?;
        }
        if let Some(note) = self.launches.hear(&event) {
            self.dismiss_notice(note);
        }
        if let Some(created) = Created::of(&event) {
            return self.window_created(&created);
        }
        if let Some(surface) = focus::changed(&event) {
            let commands = self.focus_moved(surface);
            return self.apply(commands);
        }
        self.focus.hear(&event);
        if let Event::FocusNode { node, owner } = &event {
            let commands = self.node_focused(node.as_deref(), owner.as_deref());
            return self.apply(commands);
        }
        let commands = match event {
            Event::SurfaceDetached { .. } | Event::SurfaceDestroyed { .. } => {
                return self.window_left(&event);
            }
            Event::SurfaceChanged {
                surface,
                app_id,
                title,
                size,
                decoration,
                parent,
                ..
            } => {
                let mut commands = self.reparent(&surface, parent);
                commands.extend(self.redecorate(&surface, decoration));
                commands.extend(self.retitle(&surface, app_id, title.as_deref()));
                if let Some(size) = size.filter(|[w, h]| *w > 0 && *h > 0) {
                    commands.extend(self.resized(&surface, size));
                }
                commands
            }
            Event::SurfaceRequested {
                surface,
                request: SurfaceRequest::Activate,
                asked: false,
                ..
            } => self.wants(&surface),
            Event::SurfaceRequested {
                surface,
                request: SurfaceRequest::Fullscreen,
                output,
                ..
            } => self.fullscreen(&surface, output.as_deref()),
            Event::SurfaceRequested {
                surface, request, ..
            } => self.request(&surface, request),
            Event::NodeRequested {
                node, action, args, ..
            } if action == "update" => self.requested_look(&node, &args),
            Event::NodeRequested { node, action, .. }
                if action == "close" && self.index(&node).is_some() =>
            {
                self.request(&node, SurfaceRequest::Close)
            }
            Event::OutputPressed { .. } => self.pressed_before_the_desktop(), // injected: hears drops an injected press unless xp accepts them
            Event::PointerPressed {
                node,
                button,
                position,
                .. // injected: hears drops an injected press unless xp accepts them
            } => self.pressed(&node, button, position),
            Event::PointerMoved { position, .. } => self.dragged(position), // injected: hears drops an injected move unless xp accepts them
            Event::PointerReleased { node, position, .. } => self.released(&node, position), // injected: hears drops an injected release unless xp accepts them
            Event::PointerScroll { node, dy, .. } => self.scrolled(&node, dy), // injected: an injected wheel scrolls Help like a hand does
            Event::OutputChanged { output } => {
                let output = without_reserve(&self.reserved, output);
                let free = self.book.output_back(&output.name, &mut self.rt.conn)?;
                let commands = [self.rescale()?, self.output_changed(&output)].concat();
                self.apply(commands)?;
                return free.iter().try_for_each(|event| self.window_left(event));
            }
            Event::OutputRemoved { name } => [self.rescale()?, self.output_removed(&name)].concat(),
            Event::InputUngrabbed { binding } => self.ungrabbed(&binding),
            Event::ClientConnected { name } => {
                self.look_ended.take_if(|ended| *ended == name);
                self.refresh_looks();
                Vec::new()
            }
            Event::ClientDisconnected { name } => {
                self.floats.owner_gone(&name);
                self.refresh_looks();
                let mut commands = self.look_gone(&name);
                commands.extend(self.host_gone(&name));
                commands
            }
            Event::Emitted { event, client, .. }
                if event == "assistant.ready" && client == "assistant" =>
            {
                self.panel.covered_told = None;
                Vec::new()
            }
            Event::Emitted { event, .. } if self.left.is_some() => self.host_back(&event),
            Event::Emitted { event, data, .. } if self.is_host_event(&event) => {
                serde_json::from_value(data).map_or_else(|_| Vec::new(), |t| self.host_turned(t))
            }
            event @ (Event::InputKey { .. } // injected: hears drops an injected key unless xp accepts them
            | Event::InputButton { .. } // injected: hears drops an injected event unless xp accepts them
            | Event::InputMoved { .. } // injected: hears drops an injected event unless xp accepts them
            | Event::NodeKey { .. }) => self.input(event), // injected: hears drops an injected key unless xp accepts them
            Event::PointerEntered { node, .. } => self.hovered(&node, true), // injected: hears drops an injected event unless xp accepts them
            Event::PointerLeft { node } => self.hovered(&node, false),
            Event::EffectsDropped { client } if is_own(&client) => self.effects_dropped(),
            Event::AnimationDone {
                node: Some(node), ..
            } => self.frame_left(&node),
            _ => Vec::new(),
        };
        self.apply(commands)
    }

    /// Opens or shuts the start menu on the front output, which a repeated
    /// call leaves as it is.
    fn ask_start_menu(&mut self, open: bool) -> Result<Vec<Command>, RpcError> {
        if open && self.dialog.is_some() {
            return Err(RpcError::rejected("the Log Off or Turn Off dialog is open"));
        }
        if open == self.panel.menu.is_some() {
            return Ok(Vec::new());
        }
        if !open {
            return Ok(self.close_menu());
        }
        let output = self.front_screen().map(|screen| screen.output.clone());
        let output = output.ok_or_else(|| RpcError::rejected("no output"))?;
        Ok(self.press_start(&output))
    }

    /// Runs an exported method, as the matching click does, and answers
    /// with nothing.
    pub(super) fn call(&mut self, call: Call) -> Result<Value, RpcError> {
        let commands = match call {
            Call::StartMenu { open } => self.ask_start_menu(open)?,
            Call::Minimize { surface } => {
                known(self.index(&surface).is_some(), &surface)?;
                self.minimize(&surface)
            }
            Call::Activate { surface: None } => {
                let top = self.topmost_except("");
                self.focus(top.as_deref())
            }
            Call::Restore { surface }
            | Call::Activate {
                surface: Some(surface),
            } => {
                known(self.index(&surface).is_some(), &surface)?;
                self.activate(&surface)
            }
            Call::Desk(say) => return self.desktop_says(say),
            Call::Panel(say) => return self.panel_says(say),
            Call::Restart => {
                self.done = true;
                self.restart = true;
                self.floats.land_all();
                self.keep_for_restart()
            }
            Call::TurnTo { desktop } => self.turn_to(desktop),
            Call::StartsHere { token } => {
                self.launches.told(&token, Instant::now());
                Vec::new()
            }
            Call::Switch(Step::Next) => self.switch(1),
            Call::Switch(Step::Previous) => self.switch(-1),
            Call::Switch(Step::Choose) => self.choose_switched(),
            Call::Move {
                surface,
                output,
                at,
            } => self.move_to_output(&surface, &output, at)?,
            Call::Float(float) => return self.float(float),
            Call::Give(give) => {
                known(self.index(&give.surface).is_some(), &give.surface)?;
                let (answer, commands) = self.give_call(give)?;
                self.apply(commands).map_err(RpcError::rejected)?;
                return Ok(answer);
            }
        };
        self.apply(commands).map_err(RpcError::rejected)?;
        Ok(Value::Null)
    }

    /// A recording moved the clock of the animations: what is due shows, and
    /// the effects draw one frame.
    pub(super) fn clock_step(&mut self) -> Result<(), ClientError> {
        let now = clock::now();
        self.rest(now);
        if self.animating() {
            self.frame(now)?;
        }
        Ok(())
    }

    /// Updates the clock.
    pub fn tick(&mut self) -> Result<(), ClientError> {
        self.check_launches();
        self.watch_desktop();
        let mut commands = self.watch_panel();
        commands.extend(self.ask_the_host_again(Instant::now()));
        commands.extend(self.keys_without_the_host(Instant::now()));
        if let Some(look) = self.look_ended.clone() {
            commands.extend(self.look_gone(&look));
        }
        let clock = self.now();
        let minute = std::mem::replace(&mut self.clock, clock.clone()) != clock;
        for i in 0..self.panels.len() {
            let clock = matches!(self.panels[i], Panel::Clock(_));
            if clock || (minute && matches!(self.panels[i], Panel::Taskbar(_))) {
                commands.extend(self.redraw_panel(i));
            }
        }
        if !commands.is_empty() {
            self.apply(commands)?;
        }
        if self.volume_read.elapsed() >= VOLUME_AGAIN {
            self.volume_read = Instant::now();
            self.mixer.refresh();
        }
        let commands = self.read_mixer();
        if commands.is_empty() {
            return Ok(());
        }
        self.apply(commands)
    }

    /// The words of the speaker, in the language of the session.
    pub(super) fn volume_words(&self) -> String {
        self.volume
            .map(|r| r.words(Language::of_session()))
            .unwrap_or_default()
    }

    /// What the speaker of the taskbars shows: the icon only.
    pub(super) fn speaker(&self) -> taskbar::Speaker {
        match self.volume {
            Some(Reading::Level(level)) if !level.muted => taskbar::Speaker::On(level.percent),
            _ => taskbar::Speaker::Off,
        }
    }

    /// What the icons of the notification area show.
    pub(super) fn icons(&self) -> taskbar::Icons {
        taskbar::Icons {
            speaker: self.speaker(),
            mic_off: self.helper.mic_off(),
        }
    }

    /// The tooltip of the helper: its state word, or "Voice off" while the
    /// microphone is off.
    pub(super) fn helper_tip(&self) -> String {
        super::helper_tip(&self.helper, Language::of_session())
    }

    /// The tooltip of the speaker: the level, or what is wrong.
    pub(super) fn speaker_tip(&self) -> String {
        match self.volume {
            Some(Reading::Level(level)) if !level.muted => format!("Volume {}%", level.percent),
            _ => self.volume_words(),
        }
    }

    /// Shows a new reading in the open volume popup (xp-61) and the open
    /// dialog.
    pub(super) fn show_volume(&mut self) -> Vec<Command> {
        let mut commands = Vec::new();
        if let (Some((Popup::Volume(popup), _)), Some(reading)) =
            (self.context.as_mut(), self.volume)
        {
            commands.extend(popup.show(&mut self.theme, reading));
        }
        if let Some(reading) = self.volume {
            let mut told = false;
            for panel in self.panels.iter_mut().filter_map(Panel::sound) {
                told |= panel.told(reading);
            }
            if told {
                commands.extend(self.with_panel(Panel::sound, |_| {}));
            }
        }
        if let Some(point) = self.speaker_waits.take() {
            commands.extend(self.press_tray(point));
        }
        commands
    }

    /// The speakers show the reading after it at the next tick.
    pub(super) fn change_volume(&mut self, change: volume::Change, by_key: bool) -> Vec<Command> {
        self.mixer.change(change, by_key);
        self.volume_read = Instant::now();
        self.read_mixer()
    }

    /// Shows the reading that the mixer has, when it says something new.
    fn read_mixer(&mut self) -> Vec<Command> {
        let reading = self.mixer.take();
        if reading.is_none_or(|r| Some(r) == self.volume) {
            return Vec::new();
        }
        self.volume = reading;
        self.show_volume()
    }

    pub(super) fn now(&self) -> String {
        let settings = &self.settings.value;
        let format = settings.common.system.clock.format(&settings.clock_format);
        crate::datetime::now().format(&format).to_string()
    }
}
