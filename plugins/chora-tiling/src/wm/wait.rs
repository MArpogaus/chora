//! Windows that ask for the person, and those that came late and wait for
//! them behind the window in use.

use super::Wm;

impl Wm {
    /// Notes the window that opened another one.
    pub fn opened_by(&mut self, id: &str, parent: &str) {
        if let Some(window) = self.window_mut(id) {
            window.parent = Some(parent.into());
        }
    }

    /// A window that came late to a person who types in another one takes
    /// its place behind the others, with the urgent mark. On a tag that does
    /// not show it disturbs nobody and needs no wait.
    pub fn waits(&mut self, id: &str) {
        if !self.window(id).is_some_and(|w| self.shows(w)) {
            return;
        }
        for order in [&mut self.history, &mut self.raised] {
            order.retain(|h| h != id);
            order.insert(0, id.into());
        }
        if let Some(window) = self.window_mut(id) {
            window.waits = true;
        }
        self.wants(id);
    }

    /// A window that asks for the person without a press of theirs gets the
    /// urgent mark, unless it has the focus: they may type elsewhere.
    pub fn wants(&mut self, id: &str) {
        if self.focused() == Some(id) {
            return;
        }
        if let Some(window) = self.window_mut(id) {
            window.urgent = true;
        }
    }

    /// The mark of a window that asks for the person goes once they are
    /// there: on a tag that they come to, the focused window has it no
    /// more, and waits no more.
    pub fn answer_urgent(&mut self) {
        self.with_focused(|window| {
            window.urgent = false;
            window.waits = false;
        });
    }
}
