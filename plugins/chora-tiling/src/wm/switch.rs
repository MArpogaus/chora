//! Alt+Tab: the shown windows in the order of their last use.

use super::Wm;

impl Wm {
    /// Alt+Tab: focuses the shown window `by` steps back in the order of
    /// the last use, from the one of the last press while Alt is held.
    pub fn switch_window(&mut self, by: isize) {
        let mut walk = std::mem::take(&mut self.walk);
        let latest = || {
            let mut shown: Vec<String> = (self.focused().map(String::from)).into_iter().collect();
            let others = (self.history.iter().rev()).chain(self.windows.iter().map(|w| &w.id));
            for id in others {
                if self.window(id).is_some_and(|w| self.shows(w)) && !shown.contains(id) {
                    shown.push(id.clone());
                }
            }
            shown
        };
        let next = walk.step(latest, self.focused().is_some(), by);
        let next = next.map(String::from);
        self.walk = walk;
        if let Some(id) = next {
            self.focus(&id);
        }
    }

    /// The end of Alt+Tab: the chosen window is the last used one, and the
    /// ones on the way keep their places.
    pub fn switched(&mut self) {
        for id in self.walk.settle().iter().rev() {
            self.focused_last(id);
        }
    }
}
