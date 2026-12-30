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
    /// walk, but not from another program, a face, a list or the chat.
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
        let in_use = self.window_in_use();
        let ours = in_use.is_none_or(|used| self.program(&used) == self.program(surface));
        self.adopt(surface, &window.label(), Some(&file), Hold::Own, true)?;
        let elsewhere = self.in_a_face() || self.help || self.list.is_some() || self.chat_types;
        if ours && !elsewhere {
            return self.fly_into_window(surface);
        }
        if self.in_pane() || self.in_a_face() {
            self.opened_aside = Some((surface.to_owned(), Instant::now()));
        }
        Ok(())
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
