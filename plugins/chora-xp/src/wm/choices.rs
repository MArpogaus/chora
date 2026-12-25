//! The Control Panel, the Log Off and Turn Off dialogs, the fade and sound.

use chora_kit::clock;

use super::{
    Choice, Command, Dialog, Mode, NAME, OutputConfigure, OutputInfo, Setting, Sound, Value, Wm,
    json, screen, session, shared, sound, without_reserve,
};

impl Wm {
    /// The outputs of the plugin as the core has them, but with the work
    /// areas that the taskbars reserve: xp lays them out itself.
    pub(super) fn outputs(&mut self) -> Vec<OutputInfo> {
        let outputs = self.rt.outputs().unwrap_or_else(|err| {
            chora_kit::runtime::report(crate::wm::NAME, &err);
            Vec::new()
        });
        (outputs.into_iter())
            .map(|o| without_reserve(&self.reserved, o))
            .collect()
    }

    /// Reserves the height of each taskbar of a screen at the bottom of
    /// the work area of the core, so that the chat, the notifications and
    /// other clients keep clear of it.
    pub(super) fn reserve_bars(&mut self) {
        let wanted: Vec<(String, i32)> = (self.bars.iter())
            .map(|bar| (bar.output.clone(), bar.reserve()))
            .filter(|(output, height)| self.reserved.get(output).copied().unwrap_or(0) != *height)
            .collect();
        for (output, height) in wanted {
            self.reserved.insert(output.clone(), height);
            let edges = json!({"output": output, "edges": {"bottom": height}});
            if let Err(err) = self.rt.conn.call::<_, Value>("output.reserve", edges) {
                crate::log::log_warn!("output.reserve: {err}");
            }
        }
    }

    /// Does what a row of the Control Panel says, or changes the scale of
    /// an output through the core.
    pub(super) fn set(&mut self, setting: &Setting, output: Option<&str>) -> Vec<Command> {
        match setting {
            Setting::Scale(percent) => {
                let params = OutputConfigure {
                    output: output.map(String::from),
                    scale: Some(f64::from(*percent) / 100.0),
                    transform: None,
                };
                if let Err(err) = self.rt.conn.call::<_, Value>("output.configure", params) {
                    chora_kit::runtime::report(crate::wm::NAME, &err);
                }
                Vec::new()
            }
            Setting::Keys => self.open_help(crate::help::KEYBOARD),
            Setting::Taskbar
            | Setting::DateTime
            | Setting::Display
            | Setting::Sounds
            | Setting::Defaults => {
                let area = screen::usable(self.screens.on(output));
                match setting {
                    Setting::Taskbar => {
                        self.open_taskbar_dialog(area, crate::taskbar_dialog::TASKBAR)
                    }
                    Setting::DateTime => self.open_date_dialog(area),
                    Setting::Sounds => self.open_sound_dialog(area),
                    Setting::Defaults => self.open_defaults(area),
                    _ => self.open_display_dialog(area),
                }
            }
        }
    }

    /// Shows a dialog in the middle of the output of the start menu, and
    /// lets the desktop behind it fade to gray.
    pub(super) fn open_dialog(&mut self, mode: Mode, output: Option<&str>) -> Vec<Command> {
        let bar = self.screens.on(output);
        let Some(bar) = bar else {
            return Vec::new();
        };
        let [.., w, h] = bar.area();
        let suspend = (self.settings.value.session.stand_by.as_deref())
            .and_then(|c| c.split_whitespace().next())
            .is_some_and(chora_kit::desktop_entry::on_path);
        let dialog = Dialog::new(mode, &bar.output, [w, h], suspend);
        let mut commands = dialog.create(&mut self.theme);
        self.dialog = Some(dialog);
        self.session_opened();
        commands.push(Command::FocusNode {
            node: Some(Dialog::FOCUS.into()),
        });
        if self.effects_on() {
            if let Err(err) = self.fade.start(&mut self.theme, clock::now()) {
                crate::log::log_warn!("the shader of the fade: {err}");
            }
            commands.extend(self.fade_frame(clock::now()));
        }
        commands
    }

    /// A press on a button of the dialog; a press outside it closes it,
    /// as Cancel does.
    pub(super) fn press_dialog(&mut self, node: &str) -> Vec<Command> {
        let Some(dialog) = &mut self.dialog else {
            return Vec::new();
        };
        match dialog.press(&mut self.theme, node) {
            Some(commands) => commands,
            None => self.close_dialog(),
        }
    }

    pub(super) fn close_dialog(&mut self) -> Vec<Command> {
        if self.dialog.take().is_none() {
            return Vec::new();
        }
        self.open.shut(super::surfaces::SESSION);
        let mut commands = vec![Dialog::remove(), self.desktop_keys()];
        commands.extend(self.fade.end(&[NAME]));
        commands
    }

    /// Plays one of XP's sounds, unless the Control Panel turned them off.
    pub(super) fn play(&self, sound: Sound) {
        if self.effects.toggles.sounds {
            sound::play(sound);
        }
    }

    /// Does what a button of a dialog says: runs the command of the
    /// settings, or the shared power script without one.
    pub(super) fn choose(&mut self, choice: Choice) -> Vec<Command> {
        let commands = self.close_dialog();
        let session = self.settings.value.session.clone();
        match choice {
            Choice::Lock => self.run_shared("power", &["lock"]),
            Choice::LogOff => {
                self.play(Sound::LogOff);
                self.run_session(session.log_off, "logout");
            }
            Choice::StandBy => session.stand_by.into_iter().for_each(session::run),
            Choice::TurnOff => {
                self.play(Sound::ShutDown);
                self.run_session(session.turn_off, "shutdown");
            }
            Choice::Restart => self.run_session(session.restart, "restart"),
            Choice::Cancel => {}
        }
        commands
    }

    /// Runs the command that the person set, or else the action of the
    /// shared power script.
    pub(super) fn run_session(&mut self, own: Option<String>, action: &str) {
        match own {
            Some(command) => session::run(command),
            None => self.run_shared("power", &[action]),
        }
    }

    /// Runs a shared script; a notice says so when it is not installed.
    pub(super) fn run_shared(&mut self, script: &str, args: &[&str]) {
        if let Some(command) = shared::command(script, args) {
            session::run(command);
            return;
        }
        self.cannot_do(script);
    }

    /// Says in a balloon that a shared script is not installed.
    pub(super) fn cannot_do(&mut self, script: &str) {
        let body = format!("The file {script}.sh of the shared scripts is not installed.");
        self.notice(None, "Cannot do that", &body, 10_000);
    }
}
