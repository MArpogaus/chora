//! The dialogs with a button on the taskbar, as windows have one: Display Properties, Date and Time, Sounds, Help and the
//! Control Panel.

use super::{
    CONTROL_TASK, Command, DATETIME_TASK, DISPLAY_TASK, HELP_TASK, Panel, Rect, SOUND_TASK, Task,
    Wm, help,
};
use crate::control_panel;

/// A dialog with a button on the taskbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tasked {
    Display,
    Clock,
    Sound,
    Help,
    Control,
}

impl Tasked {
    /// Every one, in the order of the buttons.
    const ALL: [Self; 5] = [
        Self::Control,
        Self::Display,
        Self::Clock,
        Self::Sound,
        Self::Help,
    ];

    /// The surface that the button names, its title and its icon.
    const fn task(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Display => (
                DISPLAY_TASK,
                crate::display::WINDOW_TITLE,
                "preferences-desktop-display",
            ),
            Self::Clock => (
                DATETIME_TASK,
                crate::datetime::WINDOW_TITLE,
                "x-office-calendar",
            ),
            Self::Sound => (
                SOUND_TASK,
                crate::sound_dialog::WINDOW_TITLE,
                "audio-volume-medium",
            ),
            Self::Help => (HELP_TASK, help::TITLE, "help-browser"),
            Self::Control => (CONTROL_TASK, control_panel::TITLE, control_panel::ICON),
        }
    }

    /// The dialog of the surface of a task button.
    pub(super) fn of(surface: &str) -> Option<Self> {
        (Self::ALL.into_iter()).find(|kind| kind.task().0 == surface)
    }

    /// Whether a panel is this dialog.
    pub(super) const fn is(self, panel: &Panel) -> bool {
        matches!(
            (self, panel),
            (Self::Display, Panel::Display(_))
                | (Self::Clock, Panel::Clock(_))
                | (Self::Sound, Panel::Sound(_))
                | (Self::Help, Panel::Help(_))
                | (Self::Control, Panel::Control(_))
        )
    }

    /// Whether a panel is this dialog or stands over it, as Effects over Display Properties.
    pub(super) const fn covers(self, panel: &Panel) -> bool {
        self.is(panel) || matches!((self, panel), (Self::Display, Panel::Effects(_)))
    }
}

impl Wm {
    /// The task buttons of the open dialogs that have one, each with the
    /// frame of its dialog.
    pub(super) fn panel_tasks(&mut self) -> Vec<(Task, Rect)> {
        let open = Tasked::ALL.into_iter().filter_map(|kind| {
            let panel = self.panels.iter().find(|p| kind.is(p))?;
            Some((kind, panel.window_ref().frame()))
        });
        let open: Vec<(Tasked, Rect)> = open.collect();
        open.into_iter()
            .map(|(kind, frame)| {
                let (surface, title, icon) = kind.task();
                let task = Task {
                    surface: surface.into(),
                    title: title.into(),
                    icon: self.icons.find(icon),
                    active: self.dialog_active(kind),
                    minimized: false,
                    wants: false,
                };
                (task, frame)
            })
            .collect()
    }

    /// Whether a dialog is open.
    pub(super) fn has_dialog(&self, kind: Tasked) -> bool {
        self.panels.iter().any(|p| kind.is(p))
    }

    /// Whether a dialog has the focus: it is the topmost panel and no window has the focus.
    pub(super) fn dialog_active(&self, kind: Tasked) -> bool {
        self.focused.is_none() && self.panels.last().is_some_and(|p| kind.covers(p))
    }

    /// Takes a dialog to the top with the keyboard, Display Properties with its Effects above it.
    pub(super) fn focus_dialog(&mut self, kind: Tasked) -> Vec<Command> {
        let mut commands = self.raise_panel(|p| kind.is(p)).unwrap_or_default();
        let over = self.raise_panel(|p| kind.covers(p) && !kind.is(p));
        commands.extend(over.unwrap_or_default());
        commands.extend(self.keys_to_panel());
        commands
    }

    /// Gives the keyboard to the dialog on top, so that no window behind it hears what a person types.
    pub(super) fn keys_to_panel(&mut self) -> Vec<Command> {
        let mut commands = self.focus(None);
        if let Some(panel) = self.panels.last() {
            commands.push(Command::FocusNode {
                node: Some(panel.window_ref().group()),
            });
        }
        commands
    }

    /// Whether the dialog on top has the keyboard: no window has the focus.
    pub(super) fn panel_active(&self) -> bool {
        self.focused.is_none() && self.dialog.is_none() && !self.panels.is_empty()
    }

    /// A key for the dialog on top.
    pub(super) fn panel_key(&mut self, key: &str) -> Vec<Command> {
        let Some(i) = self.panels.len().checked_sub(1) else {
            return Vec::new();
        };
        let (mut commands, hit) = self.panels[i].window().key(&mut self.theme, key);
        if let Some(hit) = hit {
            commands.extend(self.click_panel(i, &hit));
        }
        commands
    }
}
