//! Control Panel as a menu, as XP's start menu could show it: each row
//! opens its dialog, and Keyboard Shortcuts the table of the keys.

use serde::{Deserialize, Serialize};

use crate::apps::{Kind, Node};

/// What an entry of the Control Panel changes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Setting {
    /// The scale of the output of the menu, in percent.
    Scale(u32),
    /// Opens Taskbar and Start Menu Properties.
    Taskbar,
    /// Opens Date and Time Properties.
    DateTime,
    /// Opens Display Properties.
    Display,
    /// Opens Set Program Access and Defaults.
    Defaults,
    /// Opens Sounds and Audio Devices Properties.
    Sounds,
    /// Opens Help and Support on the table of the keys.
    Keys,
    /// Opens the Control Panel as a window.
    Panel,
}

/// The cascade of the Control Panel: each row opens its dialog, and
/// Keyboard Shortcuts the table of all keys in Help and Support.
///
/// XP draws a calendar; the `WindowsXP` theme has no
/// `preferences-system-time`.
#[must_use]
pub fn menu() -> Vec<Node> {
    [
        ("Date and Time", "x-office-calendar", Setting::DateTime),
        ("Display", "preferences-desktop-display", Setting::Display),
        (
            "Keyboard Shortcuts",
            "preferences-desktop-keyboard",
            Setting::Keys,
        ),
        (
            "Set Program Access and Defaults",
            "system-software-install",
            Setting::Defaults,
        ),
        (
            "Sounds and Audio Devices",
            "audio-volume-medium",
            Setting::Sounds,
        ),
        (
            "Taskbar and Start Menu",
            "preferences-system-windows",
            Setting::Taskbar,
        ),
    ]
    .into_iter()
    .map(|(title, icon, setting)| Node {
        title: title.into(),
        icon: icon.into(),
        kind: Kind::Pick(setting),
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows are in the order of their names, as on XP, and each one
    /// opens a window (Keyboard Shortcuts listed five keys of its own, two
    /// of them words of chora, while the help has them all: round 1 of the
    /// simulated users, 12-24).
    #[test]
    fn each_row_opens_its_window() {
        let menu = menu();
        assert!(menu.is_sorted_by_key(|node| node.title.clone()));
        let opened: Vec<&Kind> = menu.iter().map(|node| &node.kind).collect();
        let want = [
            Setting::DateTime,
            Setting::Display,
            Setting::Keys,
            Setting::Defaults,
            Setting::Sounds,
            Setting::Taskbar,
        ]
        .map(Kind::Pick);
        assert_eq!(opened, want.iter().collect::<Vec<_>>());
    }
}
