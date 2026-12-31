//! When a program started: a window that comes long after that, to a person
//! who went on typing, leaves them the keyboard and the page.

use std::time::Instant;

use chora_kit::{runtime, wm::Created, words::Language};
use chora_scene::ipc::RpcError;
use serde_json::Value;

use crate::{Mc, agent::Push};

/// The parameters of `starts_here`.
#[derive(serde::Deserialize)]
struct StartsHere {
    /// The activation token of the start.
    token: String,
}

impl Mc {
    /// The program list starts a program with this activation token.
    pub(crate) fn starts_here(&mut self, params: Value) -> Result<Value, RpcError> {
        let StartsHere { token } = runtime::params(params)?;
        self.starts.note(&token, Instant::now(), ());
        Ok(Value::Null)
    }

    /// Whether a new window comes late ([`Created::late`]) while the person
    /// has the keyboard in a window: it gets its page, but neither the
    /// keyboard nor the screen.
    pub(crate) fn comes_late(&mut self, new: &Created) -> bool {
        let start = self.starts.comes(new);
        let types = self.core_focus.is_some() && self.keys_node.is_none();
        types && start.is_some_and(|(late, ())| late)
    }

    /// Says on which page the window that came late waits.
    pub(crate) fn tell_late(&mut self, page: &str) {
        let Some(window) = self.windows.get(page).cloned() else {
            return;
        };
        let scene = self.scenes.get(page);
        let title = scene.and_then(|scene| scene.chapter.title.clone());
        let number = self.number(page);
        let body = match Language::of_session() {
            Language::En => format!("It is open on page {number}."),
            Language::De => format!("Ist auf Seite {number} geöffnet."),
        };
        let title = title.unwrap_or_else(|| crate::title_of(page));
        let push = Push::plain(title, body);
        match self.push(&push) {
            Ok(id) => drop(self.waits.insert(id, window)),
            Err(err) => crate::log::log_warn!("{page}: {}", err.message),
        }
    }
}

#[cfg(test)]
mod tests;
