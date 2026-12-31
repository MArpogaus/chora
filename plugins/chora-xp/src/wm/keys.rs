//! Keys: bindings, the Alt+Tab switcher and the system key.

use std::convert::Infallible;

use super::dialogs::Tasked;
use super::{
    Binding, ClientError, Command, Event, Grab, HELP_TASK, KeyAction, Look, MENU_KEY, MENUS, Mode,
    NodeKind, PressState, PropsUpdate, RpcError, SWITCHER, Switcher, Transform, Value, Window, Wm,
    add_help, app_icon, close, give, help, switcher,
};
use chora_kit::actions::perform::{Failure, Host, perform};
use chora_kit::actions::{Step, System, Turn};
use chora_kit::launcher::HELPER_PROGRAM;

/// The key that cancels the switch, in the normal form of `input.key`.
const ALT_ESCAPE: &str = "Alt+Escape";

/// Whether the core refused a grab because another client holds the
/// binding; xp asks again when that client gives it up.
pub(super) fn held_by_a_client(err: &ClientError) -> bool {
    matches!(err, ClientError::Rpc(rpc) if rpc.code == RpcError::REJECTED)
}

/// A turn of the cube in quarter turns: left is back.
const fn quarter(turn: Turn) -> i32 {
    match turn {
        Turn::Left => -1,
        Turn::Right => 1,
    }
}

/// The window manager while it does an action of every look: the hooks
/// leave the scene commands of the action in `commands`.
struct Acting<'a> {
    wm: &'a mut Wm,
    commands: Vec<Command>,
}

impl give::Windows for Acting<'_> {
    fn conn(&mut self) -> &mut chora_kit::conn::Conn {
        give::Windows::conn(self.wm)
    }

    fn has(&self, surface: &str) -> bool {
        give::Windows::has(self.wm, surface)
    }

    fn hand(&mut self, surface: &str, to: &str) -> Result<Value, chora_scene::ipc::RpcError> {
        give::Windows::hand(self.wm, surface, to)
    }

    fn hand_kept(&mut self, surface: &str, to: &str) -> Result<Value, chora_scene::ipc::RpcError> {
        give::Windows::hand_kept(self.wm, surface, to)
    }
}

/// What xp does for the actions of every look: the key list, the Turn Off
/// dialog, the launcher, the chat, the volume, a close and a turn of the
/// cube. The scripts (lock, screenshot) are the shared ones.
impl Host for Acting<'_> {
    type Error = Infallible;

    fn volume(&mut self, change: chora_kit::volume::Change) -> Result<(), Infallible> {
        self.commands.extend(self.wm.change_volume(change, true));
        Ok(())
    }

    fn keys(&mut self) -> Result<(), Infallible> {
        self.commands
            .extend(self.wm.open_help(help::KEYBOARD, None));
        Ok(())
    }

    fn shared_settings(&mut self) -> Result<(), Infallible> {
        self.commands.extend(self.wm.toggle_control());
        Ok(())
    }

    fn chat(&mut self) -> Result<(), Infallible> {
        self.wm.start_program(HELPER_PROGRAM);
        Ok(())
    }

    fn failed(&mut self, failure: Failure) -> Result<(), Infallible> {
        let line = match failure {
            Failure::NoScript(script) => {
                self.wm.cannot_do(&script);
                return Ok(());
            }
            Failure::NotStarted(name) => format!("{name} did not start"),
            Failure::NotGiven { to, why } => format!("give to {to}: {why}"),
        };
        crate::log::log_warn!("{line}");
        Ok(())
    }

    /// The power key opens the Turn Off dialog of XP, not the shared menu.
    fn power(&mut self) -> Result<bool, Infallible> {
        self.commands
            .extend(self.wm.open_dialog(Mode::TurnOff, None));
        Ok(true)
    }

    fn launcher(&mut self) -> Result<(), Infallible> {
        let launcher = self.wm.settings.value.launcher.clone();
        self.wm.start_program(&launcher);
        Ok(())
    }

    fn close(&mut self) -> Result<(), Infallible> {
        if self.wm.panel_active() {
            let last = self.wm.panels.len() - 1;
            let closing = self.wm.close_panel(last);
            self.commands.extend(closing);
            return Ok(());
        }
        let closing = self.wm.focused.as_deref().map(close).unwrap_or_default();
        self.commands.extend(closing);
        Ok(())
    }

    fn cube(&mut self, turn: Turn) -> Result<(), Infallible> {
        self.commands.extend(self.wm.turn(quarter(turn)));
        Ok(())
    }
}

impl Wm {
    /// The events of the grabs of keys and buttons.
    ///
    pub(super) fn input(&mut self, event: Event) -> Vec<Command> {
        match event {
            Event::NodeKey {
                key,
                state: PressState::Pressed,
                modifiers,
                node: _,
                code: _,
                text: _,
                injected: _, // injected: hears drops an injected key unless xp accepts them
            } => {
                let shift = modifiers.iter().any(|m| m == "Shift");
                let menu = key == "Menu" || (key == "F10" && shift);
                self.node_key(match key.as_str() {
                    _ if menu => MENU_KEY,
                    "Tab" if shift => "ISO_Left_Tab",
                    key => key,
                })
            }
            Event::InputKey {
                binding,
                state: PressState::Pressed,
                .. // injected: the runtime drops an injected binding key unless it accepts them
            } => self.key(&binding),
            Event::InputKey {
                binding,
                state: PressState::Released,
                .. // injected: the runtime drops an injected binding key unless it accepts them
            } => self.key_released(&binding),
            Event::InputButton {
                binding,
                state,
                position,
                surface,
                grab,
                .. // injected: hears drops an injected event unless xp accepts them
            } if binding == give::MOVE => {
                self.client_drag(surface.as_deref(), state, position, grab)
            }
            Event::InputMoved { binding, position, .. } if binding == give::MOVE => { // injected: hears drops an injected event unless xp accepts them
                self.dragged(position)
            }
            Event::InputButton {
                binding,
                state,
                position,
                .. // injected: hears drops an injected event unless xp accepts them
            } => self.button(&binding, state, position),
            Event::InputMoved { position, .. } => self.drag_cube(position), // injected: hears drops an injected event unless xp accepts them
            _ => Vec::new(),
        }
    }

    /// A grabbed pointer button: the pointer drags to the next desktop
    /// for `cube`, and any other action runs at the press. A press while
    /// Super is held makes the release of Super no tap (ca-4): a Super drag
    /// on the desktop opens no Start menu.
    pub(super) fn button(
        &mut self,
        binding: &str,
        state: PressState,
        position: [f64; 2],
    ) -> Vec<Command> {
        if let (Some(used), PressState::Pressed) = (&mut self.tap, state) {
            *used = true;
        }
        match (self.rt.action(binding), state) {
            (Some(KeyAction::Look(Look::Cube)), PressState::Pressed) => self.grab_cube(position),
            (Some(KeyAction::Look(Look::Cube)), PressState::Released) => self.release_cube(),
            (Some(_), PressState::Pressed) => self.key(binding),
            (_, PressState::Released) | (None, _) => Vec::new(),
        }
    }

    pub(super) fn key(&mut self, binding: &str) -> Vec<Command> {
        if self.system_key.as_deref() == Some(binding) {
            return self.system_key_pressed();
        }
        if self.switch_escape.as_deref() == Some(binding) {
            return self.cancel_switch();
        }
        let action = self.rt.action(binding).cloned();
        let tap = matches!(action, Some(KeyAction::Look(Look::Tap)));
        match (&mut self.tap, tap) {
            (tap, true) => *tap = Some(false),
            (Some(used), _) => *used = true,
            _ => {}
        }
        match action {
            Some(KeyAction::System(system)) => {
                let mut commands = Vec::new();
                if system == System::Launcher || system.shows() && system != System::Settings {
                    commands = self.close_context();
                    commands.extend(self.close_menu());
                }
                let mut acting = Acting { wm: self, commands };
                let Ok(()) = perform(&mut acting, &system);
                acting.commands
            }
            Some(KeyAction::Look(look)) => self.look(look),
            None => Vec::new(),
        }
    }

    /// Does an action of xp: the Start menu, the switcher, the desktop and
    /// the windows that go with a turn.
    fn look(&mut self, look: Look) -> Vec<Command> {
        match look {
            Look::Files => self.open_files(),
            Look::Desktop => self.toggle_desktop(),
            Look::Carry(turn) => self.carry(quarter(turn)),
            Look::Switch(step) => self.switch(match step {
                Step::Next => 1,
                Step::Previous => -1,
            }),
            Look::Start => self.toggle_start(),
            Look::Tap | Look::Cube | Look::Swallow => Vec::new(),
        }
    }

    /// Ctrl+Escape and Super alone: opens or closes the start menu, but
    /// not under the shade of Log Off or Turn Off. On a hosted cube it
    /// opens on the face at the front (rcf-7), else on the first bar.
    pub(super) fn toggle_start(&mut self) -> Vec<Command> {
        if self.dialog.is_some() {
            return Vec::new();
        }
        let mut commands = self.close_context();
        let output = (self.front_face().map(String::from))
            .or_else(|| self.screens.first().map(|s| s.output.clone()));
        if let Some(output) = output {
            commands.extend(self.press_start(&output));
        }
        commands
    }

    /// Alt+Tab: opens XP's switcher, or moves its choice.
    pub(super) fn switch(&mut self, step: i32) -> Vec<Command> {
        if self.dialog.is_some() {
            return Vec::new();
        }
        let open = self.switcher.is_some();
        let mut commands = Vec::new();
        if let Some(switcher) = &mut self.switcher {
            switcher.step(step);
        } else {
            commands.extend(self.close_menu());
            commands.extend(self.close_context());
            let mut windows: Vec<&Window> = self
                .windows
                .iter()
                .rev()
                .filter(|w| w.shown && w.desktop == self.desktop)
                .collect();
            windows.sort_by_key(|w| w.minimized);
            let dirs = chora_kit::xdg::data_dirs();
            let mut entries = windows
                .into_iter()
                .map(|w| switcher::Entry {
                    surface: w.surface.clone(),
                    title: w.title.clone(),
                    icon: app_icon(
                        &mut self.icons,
                        &dirs,
                        w.app_id.as_deref().unwrap_or_default(),
                        32,
                    )
                    .or_else(|| self.icons.program_sized("", 32)),
                })
                .collect::<Vec<_>>();
            if self.has_dialog(Tasked::Help) {
                let help = switcher::Entry {
                    surface: HELP_TASK.into(),
                    title: help::TITLE.into(),
                    icon: self.icons.program_sized("help-browser", 32),
                };
                add_help(&mut entries, help, self.dialog_active(Tasked::Help));
            }
            let Some(switcher) = Switcher::new(entries, step) else {
                return commands;
            };
            self.switcher = Some(switcher);
            self.switcher_opened();
            self.tell_switcher(true);
            self.grab_switch_escape();
        }
        commands.extend(self.show_switcher(open));
        commands
    }

    /// The box of the switcher, new or again.
    pub(super) fn show_switcher(&mut self, again: bool) -> Vec<Command> {
        let Some(switcher) = &self.switcher else {
            return Vec::new();
        };
        let picture = switcher.picture(&self.theme);
        let [w, h] = picture.size;
        let [x, y, aw, ah] = self.units(self.work_area());
        let image = self.theme.render(&picture);
        let props = PropsUpdate {
            image: Some(image),
            transform: Some(Transform::translate(
                f64::from(x + (aw - w) / 2),
                f64::from(y + (ah - h) / 2),
                0.0,
            )),
            ..PropsUpdate::default()
        };
        vec![if again {
            Command::Update {
                id: SWITCHER.into(),
                props,
            }
        } else {
            Command::Create {
                id: SWITCHER.into(),
                kind: NodeKind::Image,
                parent: MENUS.into(),
                props,
            }
        }]
    }

    /// A window that closes leaves the switcher; the last one closes it.
    pub(super) fn drop_from_switcher(&mut self, surface: &str) -> Vec<Command> {
        match self.switcher.as_mut().map(|s| s.remove(surface)) {
            Some(true) => self.show_switcher(true),
            Some(false) => self.cancel_switch(),
            None => Vec::new(),
        }
    }

    /// Alt+Space: the system menu of the focused window, after the open
    /// menus close; nothing under the shade of Log Off or Turn Off.
    pub(super) fn system_key_pressed(&mut self) -> Vec<Command> {
        if self.dialog.is_some() {
            return Vec::new();
        }
        let mut commands = self.close_context();
        commands.extend(self.close_menu());
        if let Some(surface) = self.focused.clone() {
            commands.extend(self.system_below_icon(&surface));
        }
        commands
    }

    /// The core moved the keyboard focus to a surface: when it is no window
    /// of `chora-xp`, as one of another window manager, the window of
    /// `chora-xp` looks inactive and Alt+Space goes back to the clients.
    /// A window of `chora-xp` that gets the focus while none of them has
    /// it looks active again and takes Alt+Space. Without a focused
    /// surface, as when a node of another client takes the keyboard, no
    /// window of `chora-xp` has it either. When the focus leaves a window of
    /// another look and no node has the keys, of another client or of xp
    /// itself, as its open Start menu, the desktop icons get them again: a
    /// click on the desktop could not give them while that window still
    /// had the focus. Not while xp has had no keys since it joined beside
    /// another look: the keys stay there. On the faces of a cube only after
    /// such a click: else the host let the window go, and gives the keys to
    /// what shows. Who had the focus is read before the kit takes in who has
    /// it now.
    pub(super) fn focus_moved(&mut self, surface: Option<&str>) -> Vec<Command> {
        let left_foreign = self.focus_away();
        let clicked = self.desk.let_go.take().is_some();
        let on_a_cube = self.host.is_some() || self.left.is_some();
        let mut commands = self.window_focus_moved(surface);
        if left_foreign
            && self.focused.is_none()
            && !self.focus_away()
            && !self.node_away()
            && !self.own_node()
            && !self.joined()
            && (clicked || !on_a_cube)
        {
            commands.push(self.desktop_keys());
        }
        commands
    }

    /// The part of [`Self::focus_moved`] about the windows of `chora-xp`.
    fn window_focus_moved(&mut self, surface: Option<&str>) -> Vec<Command> {
        self.focus.moved(surface);
        if surface.is_some() {
            self.dropped = None;
        }
        if let Some(surface) = surface.filter(|s| self.index(s).is_some()) {
            if self.focused.is_some() {
                return Vec::new();
            }
            self.focused = Some(surface.into());
            self.grab_system_key(true);
            return self.restyle(surface);
        }
        let Some(previous) = self.focused.take() else {
            return Vec::new();
        };
        self.dropped = surface.is_none().then(|| previous.clone());
        self.grab_system_key(false);
        self.restyle(&previous)
    }

    /// Takes Alt+Space while a window of `chora-xp` has the focus, and
    /// gives it back to the clients without one.
    pub(super) fn grab_system_key(&mut self, on: bool) {
        if on == self.system_key.is_some() {
            return;
        }
        let parsed: Result<Binding, _> = match self.system_key.take() {
            Some(held) => held.parse(),
            None => "Alt+space".parse(),
        };
        let binding = match parsed {
            Ok(binding) => binding,
            Err(err) => {
                chora_kit::runtime::report(crate::wm::NAME, &err);
                return;
            }
        };
        if on {
            match self
                .rt
                .conn
                .call::<_, String>("input.grab", Grab::new(binding))
            {
                Ok(normal) => self.system_key = Some(normal),
                Err(err) => chora_kit::runtime::report(crate::wm::NAME, &err),
            }
        } else if let Err(err) = self
            .rt
            .conn
            .call::<_, Value>("input.ungrab", Grab::new(binding))
        {
            chora_kit::runtime::report(crate::wm::NAME, &err);
        }
    }

    /// Alt+Escape: the switcher closes without a switch.
    pub(super) fn cancel_switch(&mut self) -> Vec<Command> {
        if self.end_switch().is_none() {
            return Vec::new();
        }
        vec![Command::Remove {
            id: SWITCHER.into(),
            to: None,
        }]
    }

    /// The release of the modifier of a key: Alt up after Alt+Tab
    /// activates the chosen window.
    pub(super) fn key_released(&mut self, binding: &str) -> Vec<Command> {
        if matches!(self.rt.action(binding), Some(KeyAction::Look(Look::Tap))) {
            return match self.tap.take() {
                Some(false) => self.toggle_start(),
                _ => Vec::new(),
            };
        }
        self.choose_switched()
    }

    /// Gives the keyboard to a window that shows before anything else is
    /// sent or drawn: what a person types right after the choice of a window
    /// must not land in the window that they left.
    fn keyboard_first(&mut self, surface: &str) {
        let shows = (self.index(surface))
            .map(|i| &self.windows[i])
            .is_some_and(|w| w.shown && !w.minimized && w.desktop == self.desktop);
        if shows
            && let Err(err) = self
                .rt
                .conn
                .apply(vec![chora_kit::wm::focus::give(surface)])
        {
            chora_kit::runtime::report(crate::wm::NAME, &err);
        }
    }

    /// Activates the window that the switcher marks, and closes it.
    pub(super) fn choose_switched(&mut self) -> Vec<Command> {
        if let Some(chosen) = self.switcher.as_ref().map(|s| s.chosen().to_owned()) {
            self.keyboard_first(&chosen);
        }
        let Some(switcher) = self.end_switch() else {
            return Vec::new();
        };
        let mut commands = vec![Command::Remove {
            id: SWITCHER.into(),
            to: None,
        }];
        commands.extend(self.activate(switcher.chosen()));
        commands
    }

    /// Takes Alt+Escape from the clients only while the switcher shows,
    /// so that it cancels the switch. A client that holds the key refuses
    /// the grab until it has given the key up; xp does not wait for it but
    /// grabs again on the core event `input.ungrabbed` (`ungrabbed`). That
    /// refusal is expected and not reported, or each Alt+Tab would write
    /// a line to the log.
    pub(super) fn grab_switch_escape(&mut self) {
        let binding = match ALT_ESCAPE.parse() {
            Ok(binding) => binding,
            Err(err) => {
                chora_kit::runtime::report(crate::wm::NAME, &err);
                return;
            }
        };
        let grab = Grab::new(binding);
        match self.rt.conn.call::<_, String>("input.grab", grab) {
            Ok(normal) => self.switch_escape = Some(normal),
            Err(err) if held_by_a_client(&err) => {}
            Err(err) => chora_kit::runtime::report(crate::wm::NAME, &err),
        }
    }

    /// A client gave a grab up: if it was Alt+Escape and the switcher still
    /// shows without the key, the grab that the holder refused is made
    /// again. The holder may be any client (D117).
    pub(super) fn ungrabbed(&mut self, binding: &str) -> Vec<Command> {
        let ours = binding
            .parse::<Binding>()
            .is_ok_and(|b| b.to_string() == ALT_ESCAPE);
        if ours && self.switcher.is_some() && self.switch_escape.is_none() {
            self.grab_switch_escape();
        }
        Vec::new()
    }

    /// Tells the other clients that the switcher shows or went, with the
    /// event `xp.switcher`: one that holds Alt+Escape gives it up for
    /// that time.
    pub(super) fn tell_switcher(&mut self, shown: bool) {
        let event = serde_json::json!({"event": "xp.switcher", "data": {"shown": shown}});
        if let Err(err) = self.rt.conn.call::<_, Value>("events.emit", event) {
            chora_kit::runtime::report(crate::wm::NAME, &err);
        }
    }

    /// Closes the switcher and gives Alt+Escape back.
    pub(super) fn end_switch(&mut self) -> Option<Switcher> {
        if let Some(normal) = self.switch_escape.take() {
            let ungrab = normal
                .parse::<Binding>()
                .map_err(|e| e.to_string())
                .and_then(|binding| {
                    (self.rt.conn)
                        .call::<_, Value>("input.ungrab", Grab::new(binding))
                        .map_err(|e| e.to_string())
                });
            if let Err(err) = ungrab {
                chora_kit::runtime::report(crate::wm::NAME, &err);
            }
        }
        let switcher = self.switcher.take();
        self.open.shut(super::surfaces::SWITCHER);
        if switcher.is_some() {
            self.tell_switcher(false);
        }
        switcher
    }
}
