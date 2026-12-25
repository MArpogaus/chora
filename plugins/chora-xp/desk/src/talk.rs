//! What the window manager and its desktop tell each other. The desktop
//! calls the method [`TOPIC`] of the window manager with a [`Say`] and
//! waits for the answer; the window manager tells an [`Order`] as an event
//! `NAME.desk` and waits for nothing, so the two never wait for each
//! other.

use chora_draw::theme::Rect;
use serde::{Deserialize, Serialize};

use crate::wallpaper::Wallpaper;

/// The client name of the desktop, the method of the window manager that
/// it calls, and the last part of the name of its event.
pub const TOPIC: &str = "desk";

/// The event of a window manager for its desktop.
#[must_use]
pub fn event(manager: &str) -> String {
    format!("{manager}.{TOPIC}")
}

/// An output with a desktop.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Output {
    /// Its name.
    pub name: String,
    /// The area of the wallpaper in the scene.
    pub area: Rect,
}

/// What the desktop shows.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct State {
    /// The outputs with a desktop.
    pub outputs: Vec<Output>,
    /// Where the icons stand: the work area of one output.
    pub icons: Option<Rect>,
    /// The scale of the pictures.
    pub scale: f64,
    /// The wallpaper.
    pub wallpaper: Wallpaper,
    /// Runs the desktop files that need a terminal.
    pub terminal: String,
    /// The desktop has the keyboard: no window has it.
    pub focused: bool,
    /// The desktop is gray behind a dialog that asks for an answer.
    pub gray: bool,
    /// Injected input counts as the person's, in a test session.
    pub injected: bool,
}

/// What the window manager tells its desktop.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Order {
    /// Another state.
    Show(Box<State>),
    /// The icons go into their columns, by type or by name.
    Arrange {
        /// By type, else by name.
        by_type: bool,
    },
    /// The icons show again.
    Refresh,
    /// The window manager ends: the desktop goes with it.
    Leave,
}

/// What the desktop tells the window manager.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Say {
    /// The desktop runs; the answer is the [`State`].
    Ready,
    /// A button went down on the desktop. The answer says whether the
    /// desktop acts on it too.
    Press {
        /// The button.
        button: u32,
        /// The point in the scene.
        at: [f64; 2],
        /// The key of the icon there.
        icon: Option<String>,
    },
    /// The person drops icons at a point. The answer says whether they may
    /// lie there: no window covers it.
    Drop {
        /// The point in the scene.
        at: [f64; 2],
    },
    /// The person opens an icon.
    Open {
        /// The key of the icon.
        icon: String,
        /// The token of the double click for the program that it starts.
        token: Option<String>,
    },
    /// The icons stand in another way.
    Icons(Layout),
}

/// How the icons stand, for the window manager.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Layout {
    /// The work area that shows them.
    pub area: Rect,
    /// How far they reach from its left edge.
    pub strip: i32,
    /// The key of the first selected icon and the middle of its cell, for
    /// a menu that the keyboard opens.
    pub selected: Option<(String, [i32; 2])>,
}

impl Layout {
    /// How far the icons reach into a work area; 0 on any other area than
    /// the one that shows them. New windows start right of it.
    #[must_use]
    pub fn strip(&self, area: Rect) -> i32 {
        if area == self.area { self.strip } else { 0 }
    }
}
