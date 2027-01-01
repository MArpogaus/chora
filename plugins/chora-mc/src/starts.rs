//! When a program started: a window that comes long after that, to a person
//! who went on typing, leaves them the keyboard and the page.

use std::time::Instant;

use chora_kit::{launcher::StartsHere, runtime, wm::Created, words::Language};
use chora_scene::ipc::RpcError;
use serde_json::Value;

use crate::{Mc, agent::Push};

impl Mc {
    /// The program list starts a program with this activation token.
    pub(crate) fn starts_here(&mut self, params: Value) -> Result<Value, RpcError> {
        let StartsHere { token } = runtime::params(params)?;
        self.note_start(&token);
        Ok(Value::Null)
    }

    /// A program with this activation token starts now.
    pub(crate) fn note_start(&mut self, token: &str) {
        let now = Instant::now();
        self.starts.note(token, now, now);
    }

    /// A page heard a key. A letter or a digit leads nowhere there: the
    /// person writes, wherever they look. The keys that mc acts on type
    /// none, only Return and the space of the settings have a text at all.
    pub(crate) fn note_typed(&mut self, text: Option<&str>) {
        if text.is_some_and(|text| text.chars().any(char::is_alphanumeric)) {
            self.typed = Some(Instant::now());
        }
    }

    /// Whether a new window comes late ([`Created::late`]) while the person
    /// has the keyboard in a window, or typed on a page since its start: it
    /// gets its page, but neither the keyboard nor the screen. A word that
    /// goes on in it could answer its question unseen.
    pub(crate) fn comes_late(&mut self, new: &Created) -> bool {
        let start = self.starts.comes(new);
        let in_use = self.core_focus.is_some() || self.starts.in_use();
        let types = in_use && self.keys_node.is_none();
        start.is_some_and(|(late, at)| late && (types || self.typed.is_some_and(|t| t > at)))
    }

    /// Says on which page the window that came late waits, once for a window
    /// and its dialogs.
    pub(crate) fn tell_late(&mut self, page: &str) {
        let program = self.windows.get(self.program_of(page));
        let told = program.is_some_and(|window| self.waits.values().any(|w| w == window));
        let Some(window) = self.windows.get(page).filter(|_| !told).cloned() else {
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

    /// A window that came late ends, as the picture that a program shows
    /// while it loads: the notice of it goes too.
    pub(crate) fn late_goes(&mut self, surface: &str) {
        let told = self.waits.iter().find(|(_, window)| *window == surface);
        let Some(id) = told.map(|(id, _)| *id) else {
            return;
        };
        self.waits.remove(&id);
        if let Err(err) = chora_kit::notice::dismiss(&mut self.rt.conn, id) {
            crate::log::log_warn!("{surface}: {err}");
        }
    }
}

#[cfg(test)]
mod tests;
