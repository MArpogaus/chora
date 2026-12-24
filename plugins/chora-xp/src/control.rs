//! Control Panel as a menu, as XP's start menu could show it: each row
//! opens its dialog, and Keyboard Shortcuts the table of the keys.

use crate::apps::{Kind, Node};

/// What an entry of the Control Panel changes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Setting {
    /// The scale of the output of the menu, in percent.
    Scale(u32),
    /// Opens Taskbar and Start Menu Properties.
    Taskbar,
    /// Opens Date and Time Properties.
    DateTime,
    /// Opens Display Properties.
    Display,
    /// Opens Sounds and Audio Devices Properties.
    Sounds,
    /// Opens Help and Support on the table of the keys.
    Keys,
}

/// Which effects are on.
#[allow(clippy::struct_excessive_bools, reason = "independent switches")]
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize, schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub struct Toggles {
    /// Wobbly windows.
    pub wobbly: bool,
    /// The magic lamp.
    pub lamp: bool,
    /// Read and kept for settings files of before DB12: xp draws no cube
    /// of its own, the one cube is the construct's.
    #[serde(default, skip_serializing)]
    #[schemars(skip)]
    pub cube: bool,
    /// XP's sounds.
    pub sounds: bool,
}

impl Toggles {
    /// The effects of the shared driver that are on.
    pub fn kinds(self) -> Vec<chora_kit::effects::Kind> {
        use chora_kit::effects::Kind::{Lamp, Wobbly};
        [(self.wobbly, Wobbly), (self.lamp, Lamp)]
            .into_iter()
            .filter_map(|(on, kind)| on.then_some(kind))
            .collect()
    }
}

/// The cascade of the Control Panel: each row opens its dialog, and
/// Keyboard Shortcuts the table of all keys in Help and Support.
///
/// XP draws a calendar; the `WindowsXP` theme has no
/// `preferences-system-time`.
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
    use chora_kit::effects::Kind as Shared;

    use super::*;

    #[test]
    fn xp_keeps_its_wobble_and_lamp() {
        let mut toggles = crate::config::defaults().effects;
        assert_eq!(toggles.kinds(), [Shared::Wobbly, Shared::Lamp]);
        toggles.wobbly = false;
        assert_eq!(toggles.kinds(), [Shared::Lamp]);
        toggles.lamp = false;
        assert_eq!(toggles.kinds(), Vec::<Shared>::new());
    }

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
            Setting::Sounds,
            Setting::Taskbar,
        ]
        .map(Kind::Pick);
        assert_eq!(opened, want.iter().collect::<Vec<_>>());
    }
}
