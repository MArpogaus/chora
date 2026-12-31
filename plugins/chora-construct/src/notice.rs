//! The notices of the construct: it draws none, the notification server does.

use std::time::{Duration, Instant};

use chora_kit::{
    notice::{self, Notice, Urgency},
    words::{Language, Word, say},
};

use crate::{Construct, NAME, NOTICE_MS, config::Own};

/// How long after a window asked for the person it is not named again.
const CALLS_AGAIN: Duration = Duration::from_secs(10);

impl Construct {
    /// Tells the person `text` in a notice of the notification server, in the place
    /// of the notice of the construct that still shows. Without the
    /// server the person gets none, and the construct goes on.
    pub(crate) fn tell(&mut self, text: &str) {
        let notice = Notice {
            app: NAME,
            icon: "",
            summary: text,
            body: "",
            expire_ms: NOTICE_MS,
            urgency: Urgency::Normal,
        };
        let shown = notice::show_or_log(&mut self.rt.conn, self.notice_id, &notice);
        self.notice_id = shown.or(self.notice_id);
    }

    /// A window asks for the person on its own, as a letter that is open and
    /// is opened once more: a notice names it, unless they are in it or
    /// another screen shows it, and not twice in a row.
    pub(crate) fn calls_the_person(&mut self, surface: &str) {
        let Some(i) = self.panes.iter().position(|p| p.window() == Some(surface)) else {
            return;
        };
        let again = (self.called.as_ref())
            .is_some_and(|(window, at)| window == surface && at.elapsed() < CALLS_AGAIN);
        let seen = self.rests.screen_with(surface).is_some();
        if again || seen || self.window_in_use().as_deref() == Some(surface) {
            return;
        }
        self.called = Some((surface.to_owned(), Instant::now()));
        let title = self.pane_title(i);
        let key = self.key_of(Own::Overview);
        let language = Language::of_session();
        let mut values = vec![("window", title.as_str())];
        values.extend(key.as_ref().map(|key| ("key", key.as_str())));
        let word = if key.is_some() {
            Word::WindowCalls
        } else {
            Word::WindowCallsBare
        };
        self.tell(&say(language, word, &values));
    }
}

#[cfg(test)]
mod tests;
