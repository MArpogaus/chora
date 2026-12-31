//! What the window manager and its panel tell each other
//! ([`chora_kit::part`]): the panel calls the window manager with a
//! [`Say`], the window manager tells it an [`Order`].

use serde::{Deserialize, Serialize};

use crate::{
    settings::Start,
    startmenu::{Action, Item},
    taskbar::{Bar, Icons},
};

/// The topic of the panel.
pub const TOPIC: &str = "panel";

/// What the panel shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    /// The taskbars, one per output.
    pub bars: Vec<Bar>,
    /// The taskbars show; at the start they wait for the desktop.
    pub visible: bool,
    /// The windows cannot cover the taskbars.
    pub on_top: bool,
    /// The time in the notification area.
    pub clock: String,
    /// The icons of the notification area.
    pub icons: Icons,
    /// The words of its tooltips.
    pub tips: Tips,
    /// What the start menu lists.
    pub start: Start,
    /// The start menu, while it is open.
    pub menu: Option<Open>,
    /// The scale of the pictures.
    pub scale: f64,
    /// How many times its own size it shows: the text size of the person.
    pub zoom: f64,
    /// The dialog in front of it.
    pub behind: Behind,
    /// Injected input counts as the person's, in a test session.
    pub injected: bool,
}

/// Whether the panel is behind a dialog that asks for an answer, which
/// takes every press.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Behind {
    /// No such dialog is open.
    Nothing,
    /// A dialog is open.
    Dialog,
    /// A dialog is open, and the panel is gray like the windows.
    Gray,
}

/// The words of the tooltips of the notification area.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tips {
    /// The date.
    pub clock: String,
    /// The level of the volume, or what is wrong.
    pub speaker: String,
    /// The state of the helper.
    pub helper: String,
}

/// The open start menu.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Open {
    /// Counts the menus: a state that was under way when an entry of the
    /// menu acted still names it, and does not open it again.
    pub number: u64,
    /// The output whose start button opened it.
    pub output: String,
    /// The node of the entry whose context menu is open: it stays lit.
    pub held: Option<String>,
}

/// What the window manager tells its panel.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// Another state.
    Show(Box<State>),
    /// A key while the start menu is open: the window manager has the
    /// keyboard.
    Key(String),
    /// The key of the Control Panel: it opens beside the open start menu,
    /// or the menu shuts when it shows already.
    Control,
    /// The window manager ends: the panel goes with it.
    Leave,
}

/// What the panel tells the window manager.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Say {
    /// The panel runs; the answer is the [`State`].
    Ready,
    /// The person chose an entry of the start menu.
    Act {
        /// What it does.
        action: Action,
        /// The token of the click for the program that it starts; none for
        /// a key, which the window manager got.
        token: Option<String>,
        /// The name of the program that it starts, as its entry has it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
    },
    /// The right button went down on an entry of the start menu.
    Item {
        /// Its node.
        node: String,
        /// The entry.
        item: Item,
        /// The point in the scene.
        at: [f64; 2],
    },
    /// The person clicked the helper of the notification area.
    Helper {
        /// The token of the click for the chat that it starts.
        token: Option<String>,
    },
    /// The start menu shuts.
    Shut,
}
