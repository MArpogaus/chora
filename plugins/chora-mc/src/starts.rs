//! When a program started: a window that comes long after that, to a person
//! who went on typing, leaves them the keyboard and the page.

use std::{collections::VecDeque, time::Instant};

use chora_kit::{runtime, wm::Created, words::Language};
use chora_scene::ipc::RpcError;
use serde_json::Value;

use crate::{Mc, agent::Push};

/// How many starts are remembered: few wait for their window at once.
const KEPT: usize = 32;

/// The parameters of `starts_here`.
#[derive(serde::Deserialize)]
struct StartsHere {
    /// The activation token of the start.
    token: String,
}

/// The activation tokens of the last starts, each with its time.
#[derive(Debug, Default)]
pub(crate) struct Starts(VecDeque<(String, Instant)>);

impl Starts {
    /// The program with this token starts now.
    pub(crate) fn note(&mut self, token: &str) {
        if self.0.len() == KEPT {
            self.0.pop_front();
        }
        self.0.push_back((token.to_owned(), Instant::now()));
    }

    fn take(&mut self, token: &str) -> Option<Instant> {
        let at = self.0.iter().position(|(known, _)| known == token)?;
        self.0.remove(at).map(|(_, since)| since)
    }
}

impl Mc {
    /// The program list starts a program with this activation token.
    pub(crate) fn starts_here(&mut self, params: Value) -> Result<Value, RpcError> {
        let StartsHere { token } = runtime::params(params)?;
        self.starts.note(&token);
        Ok(Value::Null)
    }

    /// Whether a new window comes late ([`chora_kit::wm::Late`]) while the person
    /// has the keyboard in a window: it gets its page, but neither the
    /// keyboard nor the screen.
    pub(crate) fn comes_late(&mut self, new: &Created) -> bool {
        let since = (new.token.as_ref()).and_then(|token| self.starts.take(token));
        let types = self.core_focus.is_some() && self.keys_node.is_none();
        types && (self.late_programs).comes(new, since.map(|since| since.elapsed()))
    }

    /// Says on which page the window that came late waits.
    pub(crate) fn tell_late(&mut self, page: &str) {
        let scene = self.scenes.get(page);
        let title = scene.and_then(|scene| scene.chapter.title.clone());
        let number = self.number(page);
        let body = match Language::of_session() {
            Language::En => format!("It is open on page {number}."),
            Language::De => format!("Ist auf Seite {number} geöffnet."),
        };
        let title = title.unwrap_or_else(|| crate::title_of(page));
        let push = Push::plain(title, body);
        if let Err(err) = self.push(&push) {
            crate::log::log_warn!("{page}: {}", err.message);
        }
    }
}

#[cfg(test)]
mod tests;
