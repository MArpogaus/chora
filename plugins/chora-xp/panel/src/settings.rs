//! The settings of the start menu: the programs of its left column and
//! what Customize Start Menu changes.

use std::collections::BTreeSet;

use chora_kit::words::Language;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A program of the start menu.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Program {
    /// The name in the menu.
    pub title: String,
    /// A shell command.
    pub command: String,
    /// The name of the icon in the icon theme.
    pub icon: String,
}

/// The most programs of the left column, as on XP.
pub const MOST: u32 = 30;

/// A place of the right column.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    /// The Control Panel.
    ControlPanel,
    /// Help and Support.
    Help,
    /// My Computer, the root folder.
    Computer,
    /// My Documents.
    Documents,
    /// My Music.
    Music,
    /// My Pictures.
    Pictures,
    /// The Run box.
    Run,
    /// Search, the home folder.
    Search,
}

impl Place {
    /// Every place in the order of the list of XP, by its name.
    pub const ALL: [Self; 8] = [
        Self::ControlPanel,
        Self::Help,
        Self::Computer,
        Self::Documents,
        Self::Music,
        Self::Pictures,
        Self::Run,
        Self::Search,
    ];

    /// The name in the start menu, as XP has it in the language.
    #[must_use]
    pub const fn title(self, language: Language) -> &'static str {
        if matches!(language, Language::De) {
            return match self {
                Self::ControlPanel => "Systemsteuerung",
                Self::Help => "Hilfe und Support",
                Self::Computer => "Arbeitsplatz",
                Self::Documents => "Eigene Dateien",
                Self::Music => "Eigene Musik",
                Self::Pictures => "Eigene Bilder",
                Self::Run => "Ausführen...",
                Self::Search => "Suchen",
            };
        }
        match self {
            Self::ControlPanel => "Control Panel",
            Self::Help => "Help and Support",
            Self::Computer => "My Computer",
            Self::Documents => "My Documents",
            Self::Music => "My Music",
            Self::Pictures => "My Pictures",
            Self::Run => "Run...",
            Self::Search => "Search",
        }
    }
}

/// How large the icons of the programs are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Icons {
    /// 32 pixels.
    Large,
    /// 16 pixels.
    Small,
}

/// How the start menu shows the Control Panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Shape {
    /// A click opens its window.
    Link,
    /// Its dialogs are the rows of a menu beside the start menu.
    Menu,
}

/// The settings of the start menu.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// The icons of the programs: 32 or 16 pixels.
    pub icons: Icons,
    /// How many programs the left column lists below the terminal and the
    /// chat, at most 30, and no more than the screen has room for.
    pub count: u32,
    /// All Programs and the Control Panel open when the pointer rests on
    /// them; off, on a click.
    pub open_on_hover: bool,
    /// The Control Panel as a link to its window, or as a menu.
    pub control_panel: Shape,
    /// The places that the right column does not show.
    pub hidden: BTreeSet<Place>,
}

impl Settings {
    /// Whether the start menu shows the Control Panel as a menu.
    #[must_use]
    pub fn control_menu(&self) -> bool {
        self.control_panel == Shape::Menu && !self.hidden.contains(&Place::ControlPanel)
    }
}

/// What the start menu takes from the settings of its look.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Start {
    /// The programs of the left column.
    pub programs: Vec<Program>,
    /// The settings of Customize Start Menu.
    pub settings: Settings,
    /// The shell command of the terminal.
    pub terminal: String,
    /// The shell command of Run.
    pub launcher: String,
    /// The shell command of the file manager, which opens the places.
    pub file_manager: String,
    /// The shell command of the text editor, unless xp finds one.
    pub editor: Option<String>,
}
