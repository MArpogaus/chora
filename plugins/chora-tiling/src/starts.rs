//! Where a person started a program: its window opens on the tag that
//! showed then, also when they went on to another tag before it came.

use std::time::Instant;

use chora_kit::wm::Created;
use chora_scene::Event;

use crate::Tiling;

/// The parameters of `starts_here`.
#[derive(serde::Deserialize)]
pub(crate) struct StartsHere {
    /// The activation token of the start.
    pub(crate) token: String,
}

impl Tiling {
    /// The window that comes with `token` belongs to the tag that shows
    /// now.
    pub(crate) fn starts_here(&mut self, token: &str) {
        if let Some(home) = self.wm.home() {
            self.starts.note(token, Instant::now(), home);
        }
    }

    /// Starts a program for the person, whose window belongs to the tag
    /// that shows now.
    pub(crate) fn launch(&mut self, command: &str) {
        let token = self.rt.conn.activation_token();
        if let Some(token) = &token {
            self.starts_here(token);
        }
        chora_kit::launch::run(command, token.as_deref());
    }

    /// A new window goes to the tag where its program was started. Answers
    /// the window when it comes late ([`Created::late`]).
    pub(crate) fn bring_home(&mut self, event: &Event) -> Option<String> {
        let new = Created::of(event)?;
        let (took, home) = self.starts.comes(&new)?;
        if !self.wm.has(&new.surface) {
            return None;
        }
        self.wm.send_home(&new.surface, home);
        new.late(took).then_some(new.surface)
    }
}

#[cfg(test)]
#[path = "starts_tests.rs"]
mod tests;
