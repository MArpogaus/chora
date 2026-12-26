//! The keys that every look has: the launcher, the key list, the chat
//! with a helper, lock, the power menu, a screenshot and the volume keys.
//! A key works in the walk, and while the camera is in a pane it is a
//! grab (`Grab::Key`). The actions are done by `chora_kit::actions::perform`.

use std::time::Instant;

use crate::{ClientError, Construct};
use chora_kit::{
    actions::{
        System,
        perform::{Failure, Host, perform},
    },
    volume::Change,
    words::Language,
};

/// The notice of a key that did not start its program.
#[must_use]
pub fn not_started(language: Language) -> &'static str {
    match language {
        Language::En => "Could not start that. A program or a shared script is missing.",
        Language::De => "Konnte nicht gestartet werden. Ein Programm oder Skript fehlt.",
    }
}

impl Construct {
    /// A key of every look from a grab while the camera is in a pane, or on
    /// its way into one: the key list steps out of the pane first, since
    /// the list takes the keyboard. The step out gave the keyboard to the walk, so the list
    /// finds no window with it: with a cube open the window of the pane is
    /// noted when the list closes, for the step back to name the way into
    /// a face for it, and the walk keeps the keyboard (sh-77b, rpc2-2).
    pub(crate) fn grabbed_key(&mut self, system: &System) -> Result<(), ClientError> {
        if matches!(system, System::Keys | System::Settings) {
            let _ = chora_kit::menu::dismiss();
            let window = self.a_window_has_keys();
            let inside = self.in_pane();
            self.fly_out()?;
            let pane = (self.stepped_out.as_ref().filter(|_| inside)).map(|(pane, _)| pane.clone());
            self.toggle_sheet(*system == System::Settings, window)?;
            if self.help && self.cube.is_some() {
                self.help_left = pane.filter(|surface| self.own_window(surface));
            }
            return Ok(());
        }
        perform(self, system)
    }

    /// The notice of a key that did not start its program, a script that
    /// is missing, or a window manager that did not take a window.
    fn say_failed(&mut self, failure: Failure) {
        let language = Language::of_session();
        let words = match failure {
            Failure::NoScript(_) | Failure::NotStarted(_) => not_started(language).to_owned(),
            Failure::NotGiven { to, why } => {
                crate::log::log_warn!("chora-construct: give to {to}: {why}");
                crate::input::refusal(language, &to, &why)
            }
        };
        self.tell(&words);
    }
}

/// What the construct does for the actions of every look: the key list in
/// the space, the volume with its door, the chat, the launcher, the
/// terminal, a close and a give of its panes. A step through the desks and
/// a turn of the cube have no meaning here.
impl Host for Construct {
    type Error = ClientError;

    fn volume(&mut self, change: Change) -> Result<(), ClientError> {
        self.mixer.change(change, true);
        self.doors.changed(&self.mixer, Instant::now());
        self.paint_card()
    }

    fn keys(&mut self) -> Result<(), ClientError> {
        self.toggle_help()
    }

    fn shared_settings(&mut self) -> Result<(), ClientError> {
        self.toggle_card()
    }

    fn failed(&mut self, failure: Failure) -> Result<(), ClientError> {
        self.say_failed(failure);
        Ok(())
    }

    fn terminal(&mut self) -> Result<(), ClientError> {
        self.start_terminal();
        Ok(())
    }

    fn launcher(&mut self) -> Result<(), ClientError> {
        self.close_overlays()?;
        self.start_launcher();
        Ok(())
    }

    /// The power menu of the shared script in the colors of the theme.
    fn power(&mut self) -> Result<bool, ClientError> {
        let Some(command) = chora_kit::shared::command("power", &[]) else {
            return Ok(false);
        };
        self.close_overlays()?;
        let mint = self.rt.conn.activation_token();
        let command = self.themed_menu(&command);
        Ok(chora_kit::launch::start(&command, mint.as_deref()).is_some())
    }

    fn close(&mut self) -> Result<(), ClientError> {
        self.close_focused()
    }

    fn give(&mut self, to: &str) -> Result<(), ClientError> {
        self.give_key(to)
    }
}
