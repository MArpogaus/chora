//! Where a person started a program: its window opens on the tag that
//! showed then, also when they went on to another tag before it came.

use std::{collections::VecDeque, time::Instant};

use chora_kit::wm::Created;
use chora_scene::Event;

use crate::{Tiling, wm::Home};

/// How many starts are remembered: few wait for their window at once.
const KEPT: usize = 32;

/// A start of a program: its activation token, the tag that showed, and
/// when it was.
#[derive(Debug)]
struct Start {
    token: String,
    home: Home,
    at: Instant,
}

/// The last starts.
#[derive(Debug, Default)]
pub(crate) struct Starts(VecDeque<Start>);

impl Starts {
    fn note(&mut self, token: &str, home: Home) {
        if self.0.len() == KEPT {
            self.0.pop_front();
        }
        self.0.push_back(Start {
            token: token.to_owned(),
            home,
            at: Instant::now(),
        });
    }

    /// The start with `token`, also for the main window after a splash.
    fn of(&self, token: &str) -> Option<&Start> {
        self.0.iter().rfind(|start| start.token == token)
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

    /// A new window goes to the tag where its program was started. Answers
    /// the window when it comes late ([`Created::late`]).
    pub(crate) fn bring_home(&mut self, event: &Event) -> Option<String> {
        let new = Created::of(event)?;
        let start = self.starts.of(new.token.as_ref()?)?;
        if !self.wm.has(&new.surface) {
            return None;
        }
        self.wm.send_home(&new.surface, start.home.clone());
        new.late(start.at.elapsed()).then_some(new.surface)
    }
}

#[cfg(test)]
#[path = "starts_tests.rs"]
mod tests;
