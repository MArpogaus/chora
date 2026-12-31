//! Windows that ask for the person, and those that came late and wait for
//! them behind the window in use.

use super::{NewWindow, Window, Wm};

impl Wm {
    /// Notes the window that opened another one.
    pub fn opened_by(&mut self, id: &str, parent: &str) {
        if let Some(window) = self.window_mut(id) {
            window.parent = Some(parent.into());
        }
    }

    /// A window that came late to a person who types in another one takes
    /// its place behind the others, with the urgent mark. On a tag that does
    /// not show it disturbs nobody and needs no wait. `process`: that of its
    /// program.
    pub fn waits(&mut self, id: &str, process: Option<u32>) {
        if !self.window(id).is_some_and(|w| self.shows(w)) {
            return;
        }
        for order in [&mut self.history, &mut self.raised] {
            order.retain(|h| h != id);
            order.insert(0, id.into());
        }
        if let Some(window) = self.window_mut(id) {
            window.waits = true;
            window.process = process;
        }
        self.place_late(id);
        self.wants(id);
    }

    /// A late tile goes behind all others, as each new window with
    /// `new_window: stack`: the window in use and the others keep their
    /// places. One that floats is where a new one goes, since the floating
    /// ones stand in steps by their order.
    pub(super) fn place_late(&mut self, id: &str) {
        let Some(at) = self.windows.iter().position(|w| w.id == id) else {
            return;
        };
        let window = self.windows.remove(at);
        if self.config.new_window == NewWindow::Master && !self.tiles(&window) {
            self.windows.insert(0, window);
        } else {
            self.windows.push(window);
        }
    }

    /// The windows of the program of a late window `id` that wait as it
    /// does, the one that opened it last: who goes to it goes to the
    /// program, and the next one gets the keyboard as it closes.
    pub(super) fn waiting_kin(&self, id: &str) -> Vec<String> {
        let Some(late) = self.window(id).filter(|w| w.waits) else {
            return Vec::new();
        };
        let opened = |w: &Window| late.parent.as_ref() == Some(&w.id);
        let kin = |w: &&Window| {
            let same = w.process.is_some() && w.process == late.process;
            w.waits && w.id != id && (same || opened(w) || w.parent.as_deref() == Some(id))
        };
        let waiting = self.history.iter().filter_map(|id| self.window(id));
        let mut kin: Vec<&Window> = waiting.filter(kin).collect();
        kin.sort_by_key(|w| opened(w));
        kin.into_iter().map(|w| w.id.clone()).collect()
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
