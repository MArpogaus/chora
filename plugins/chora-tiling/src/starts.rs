//! Where a person started a program: its window opens on the tag that
//! showed then, also when they went on to another tag before it came.

use std::collections::VecDeque;

use chora_kit::wm::Created;
use chora_scene::Event;

use crate::{Tiling, wm::Home};

/// How many starts are remembered: few wait for their window at once.
const KEPT: usize = 32;

/// The activation tokens of the last starts, each with its tag.
#[derive(Debug, Default)]
pub(crate) struct Starts(VecDeque<(String, Home)>);

impl Starts {
    fn note(&mut self, token: &str, home: Home) {
        if self.0.len() == KEPT {
            self.0.pop_front();
        }
        self.0.push_back((token.to_owned(), home));
    }

    fn take(&mut self, token: &str) -> Option<Home> {
        let at = self.0.iter().position(|(known, _)| known == token)?;
        self.0.remove(at).map(|(_, home)| home)
    }
}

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
            self.starts.note(token, home);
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

    /// A new window goes to the tag where its program was started.
    pub(crate) fn bring_home(&mut self, event: &Event) {
        let Some(new) = Created::of(event) else {
            return;
        };
        let home = new.token.and_then(|token| self.starts.take(&token));
        if let Some(home) = home.filter(|_| self.wm.has(&new.surface)) {
            self.wm.send_home(&new.surface, home);
        }
    }
}
