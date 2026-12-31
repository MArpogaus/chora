//! Where a person started a program: its window opens on the tag that
//! showed then, also when they went on to another tag before it came.

use std::{collections::VecDeque, time::Instant};

use chora_kit::wm::{Created, Late};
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

/// The last starts, and the programs whose windows came late.
#[derive(Debug, Default)]
pub(crate) struct Starts {
    last: VecDeque<Start>,
    pub(crate) late: Late,
}

impl Starts {
    fn note(&mut self, token: &str, home: Home) {
        if self.last.len() == KEPT {
            self.last.pop_front();
        }
        self.last.push_back(Start {
            token: token.to_owned(),
            home,
            at: Instant::now(),
        });
    }

    fn take(&mut self, token: &str) -> Option<Start> {
        let at = self.last.iter().position(|start| start.token == token)?;
        self.last.remove(at)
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
    /// the window when it comes late ([`Late`]).
    pub(crate) fn bring_home(&mut self, event: &Event) -> Option<String> {
        let new = Created::of(event)?;
        let start = (new.token.as_ref()).and_then(|token| self.starts.take(token));
        if !self.wm.has(&new.surface) {
            return None;
        }
        let took = start.as_ref().map(|start| start.at.elapsed());
        if let Some(start) = start {
            self.wm.send_home(&new.surface, start.home);
        }
        self.starts.late.comes(&new, took).then_some(new.surface)
    }
}

#[cfg(test)]
#[path = "starts_tests.rs"]
mod tests;
