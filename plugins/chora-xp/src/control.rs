//! Control Panel as a menu, as XP's start menu could show it: each row
//! opens its dialog, and Keyboard Shortcuts lists the keys that every
//! window manager shares.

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
    /// Gives the focused window to the window manager of this name (D55).
    Give(&'static str),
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

/// The cascade of the Control Panel, with the shortcuts that the plugin
/// holds.
///
/// XP draws a calendar; the `WindowsXP` theme has no
/// `preferences-system-time`.
pub fn menu(held: &[&str]) -> Vec<Node> {
    let opens = |title: &str, icon: &str, setting| Node {
        title: title.into(),
        icon: icon.into(),
        kind: Kind::Pick(setting),
    };
    let keys = shortcuts(held);
    let mut nodes = vec![
        opens("Date and Time", "x-office-calendar", Setting::DateTime),
        opens("Display", "preferences-desktop-display", Setting::Display),
        opens(
            "Sounds and Audio Devices",
            "audio-volume-medium",
            Setting::Sounds,
        ),
        opens(
            "Taskbar and Start Menu",
            "preferences-system-windows",
            Setting::Taskbar,
        ),
    ];
    if !keys.is_empty() {
        let keys = Node {
            title: "Keyboard Shortcuts".into(),
            icon: KEYS_ICON.into(),
            kind: Kind::Group(keys),
        };
        nodes.insert(nodes.len() - 2, keys);
    }
    nodes
}

/// The rows of Keyboard Shortcuts: the keys that give the focused window
/// to another window manager, and the key of the chat, which also opens
/// it from here; only the keys of `held`, which the plugin holds, so that
/// no row promises a key that another client took.
fn shortcuts(held: &[&str]) -> Vec<Node> {
    let mut rows: Vec<Node> = (chora_kit::give::KEYS.into_iter())
        .filter(|(key, _)| held.contains(key))
        .map(|(key, to)| Node {
            title: format!("{key}: window to {to}"),
            icon: KEYS_ICON.into(),
            kind: Kind::Pick(Setting::Give(to)),
        })
        .collect();
    if held.contains(&CHAT_KEY) {
        rows.push(Node {
            title: format!("{CHAT_KEY}: chat"),
            icon: KEYS_ICON.into(),
            kind: Kind::Run(CHAT.into()),
        });
    }
    rows
}

/// The icon of Keyboard Shortcuts and of its rows.
const KEYS_ICON: &str = "preferences-desktop-keyboard";
/// The key that opens the chat, on every window manager.
pub const CHAT_KEY: &str = "Super+a";
/// The command that opens the chat.
pub const CHAT: &str = "chora-chat";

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

    fn group<'a>(menu: &'a [Node], title: &str) -> &'a Node {
        menu.iter().find(|n| n.title == title).expect(title)
    }

    const ALL_HELD: [&str; 5] = [
        "Super+Alt+1",
        "Super+Alt+2",
        "Super+Alt+3",
        "Super+Alt+4",
        "Super+a",
    ];

    /// The rows are in the order of their names, as on XP, and each one but
    /// the shortcuts opens a dialog.
    #[test]
    fn each_row_opens_its_dialog() {
        let menu = menu(&ALL_HELD);
        assert!(menu.is_sorted_by_key(|node| node.title.clone()));
        let opened: Vec<&Setting> = (menu.iter())
            .filter_map(|node| match &node.kind {
                Kind::Pick(setting) => Some(setting),
                _ => None,
            })
            .collect();
        let want = [
            Setting::DateTime,
            Setting::Display,
            Setting::Sounds,
            Setting::Taskbar,
        ];
        assert_eq!(opened, want.each_ref());
    }

    #[test]
    fn the_keys_of_every_window_manager_are_on_the_menu() {
        let menu = menu(&ALL_HELD);
        let Kind::Group(rows) = &group(&menu, "Keyboard Shortcuts").kind else {
            panic!("a group");
        };
        let titles: Vec<&str> = rows.iter().map(|r| r.title.as_str()).collect();
        assert_eq!(
            titles,
            [
                "Super+Alt+1: window to tiling",
                "Super+Alt+2: window to xp",
                "Super+Alt+3: window to mc",
                "Super+Alt+4: window to construct",
                "Super+a: chat",
            ]
        );
        assert_eq!(rows[0].kind, Kind::Pick(Setting::Give("tiling")));
        assert_eq!(rows[4].kind, Kind::Run("chora-chat".into()));
    }

    /// A key that another client holds is not on the menu: a row there
    /// would promise a key that does nothing.
    #[test]
    fn only_the_held_keys_are_on_the_menu() {
        let menu = menu(&["Super+Alt+2"]);
        let Kind::Group(rows) = &group(&menu, "Keyboard Shortcuts").kind else {
            panic!("a group");
        };
        let titles: Vec<&str> = rows.iter().map(|r| r.title.as_str()).collect();
        assert_eq!(titles, ["Super+Alt+2: window to xp"]);
    }
}
