//! The dialogs of a window of the construct: a window with an xdg parent
//! stands before that parent at the size that it chooses, up to that of the
//! screen, however full the view is, and takes the camera and the keyboard
//! from the program that it belongs to.

use super::{ClientError, Construct, Hold, Instant, PaneFile};
use chora_kit::wm::Created;

/// How far a dialog stands before its window.
const BEFORE: f64 = 60.0;

impl Construct {
    /// A dialog of the window `parent` becomes a pane before it. The person
    /// goes into it from that window, from another dialog of it and from the
    /// walk, but not from another program, a face, a list or the chat. When
    /// they come back to a window in full view on another screen, they go
    /// into the dialog that it opened meanwhile.
    pub(crate) fn adopt_dialog(
        &mut self,
        window: &Created,
        parent: &str,
    ) -> Result<(), ClientError> {
        let Some(pane) = self.panes.iter().find(|p| p.window() == Some(parent)) else {
            return Ok(());
        };
        let (at, yaw) = (self.seat_at_rest(&pane.name)).unwrap_or((pane.at, pane.yaw));
        let file = PaneFile {
            at: Some([at[0] - yaw.sin() * BEFORE, at[1] - yaw.cos() * BEFORE]),
            yaw: Some(yaw),
            placed: true,
            ..PaneFile::default()
        };
        let surface = window.surface.as_str();
        self.dialogs.insert(surface.into(), parent.into());
        self.loose.insert(surface.into());
        let in_use = self.window_in_use().or_else(|| self.core_focus.clone());
        let ours = in_use.is_none_or(|used| self.program(&used) == self.program(surface));
        let elsewhere = self.is_elsewhere();
        self.adopt(surface, &window.label(), Some(&file), Hold::Own, true)?;
        if ours && !elsewhere {
            return self.fly_into_window(surface);
        }
        if self.rests.screen_with(parent).is_some() {
            self.rests.dialogs.insert(parent.into(), surface.into());
        }
        if self.in_pane() || self.in_a_face() {
            self.opened_aside = Some((surface.to_owned(), Instant::now()));
        }
        Ok(())
    }

    /// The person asked for a window that is open already, as with a link
    /// that they clicked in another program: the camera flies into its pane,
    /// but not from where no window takes them, nor with a pane in the hand.
    pub(crate) fn asked_for(&mut self, surface: &str) -> Result<(), ClientError> {
        let typed = self.typed_into().and_then(|i| self.panes[i].window());
        let there = self.inside().as_deref() == Some(surface) || typed == Some(surface);
        if there || self.moving.is_some() || self.is_elsewhere() {
            return Ok(());
        }
        if self.goes_to_its_screen(surface)? {
            return Ok(());
        }
        self.fly_into_window(surface)
    }

    /// Whether the person is where no window that opens may take them from:
    /// in a face, a list, the settings, the view of all windows, the chat,
    /// the launcher or a window of another window manager.
    pub(crate) fn is_elsewhere(&self) -> bool {
        let foreign = |surface: &String| !self.own_window(surface);
        self.in_a_face()
            || self.help
            || self.list.is_some()
            || self.overview.is_some()
            || self.chat_types
            || self.launcher_window.is_some()
            || self.core_focus.as_ref().is_some_and(foreign)
    }

    /// The window that a dialog, or a dialog of a dialog, belongs to.
    fn program<'a>(&'a self, surface: &'a str) -> &'a str {
        (0..self.dialogs.len()).fold(surface, |of, _| {
            self.dialogs.get(of).map_or(of, String::as_str)
        })
    }
}

#[cfg(test)]
mod tests;
