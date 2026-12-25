//! What stands over the desktop until a click outside or Escape: a context
//! menu, or the volume control of the speaker in the tray. One is open at
//! a time, and it holds the keyboard.

mod volume;

pub use volume::Volume;

use chora_draw::menu::Key;
use chora_scene::Command;

use crate::{
    context::{Act, Menu},
    theme::Theme,
};

/// The popup that is open.
pub enum Popup {
    Menu(Menu),
    Volume(Volume),
}

impl From<Menu> for Popup {
    fn from(menu: Menu) -> Self {
        Self::Menu(menu)
    }
}

impl From<Volume> for Popup {
    fn from(volume: Volume) -> Self {
        Self::Volume(volume)
    }
}

/// What the pointer or a key did to the popup.
#[derive(Debug, Default, PartialEq)]
pub struct Done {
    /// The new look of the popup.
    pub commands: Vec<Command>,
    /// What xp does.
    pub act: Option<Act>,
    /// The popup closes.
    pub closes: bool,
}

impl Done {
    fn look(commands: Vec<Command>) -> Self {
        Self {
            commands,
            ..Self::default()
        }
    }
}

impl Popup {
    /// The nodes of the popup under a parent.
    pub fn create(&self, theme: &mut Theme, parent: &str) -> Vec<Command> {
        match self {
            Self::Menu(menu) => menu.create(theme, parent),
            Self::Volume(volume) => volume.create(theme, parent),
        }
    }

    /// Removes the popup.
    pub fn remove(&self) -> Vec<Command> {
        match self {
            Self::Menu(menu) => menu.remove(),
            Self::Volume(_) => Volume::remove(),
        }
    }

    /// The pointer came onto a node of the popup or left it.
    pub fn hover(&mut self, theme: &mut Theme, parent: &str, node: &str, on: bool) -> Vec<Command> {
        match self {
            Self::Menu(menu) => menu.hover(theme, parent, node, on),
            Self::Volume(volume) => volume.hover(theme, node, on),
        }
    }

    /// The button went down on a node of the popup.
    pub fn press(&mut self, theme: &mut Theme, node: &str, position: [f64; 2]) -> Done {
        match self {
            Self::Menu(menu) => {
                menu.press(node);
                Done::default()
            }
            Self::Volume(volume) => volume.press(theme, position),
        }
    }

    /// The pointer moves with the button down; none where nothing follows.
    pub fn drag(&mut self, theme: &mut Theme, position: [f64; 2]) -> Option<Done> {
        match self {
            Self::Volume(volume) if volume.dragging() => Some(volume.drag(theme, position)),
            _ => None,
        }
    }

    /// The button went up.
    pub fn release(&mut self, theme: &mut Theme, position: [f64; 2]) -> Done {
        match self {
            Self::Menu(menu) => {
                let act = menu.release(position);
                Done {
                    closes: act.is_some(),
                    act,
                    ..Done::default()
                }
            }
            Self::Volume(volume) => volume.release(theme, position),
        }
    }

    /// A key while the popup has the keyboard.
    pub fn key(&mut self, theme: &mut Theme, parent: &str, key: &str) -> Done {
        match self {
            Self::Menu(menu) => match menu.key(theme, parent, key) {
                Key::Commands(commands) => Done::look(commands),
                Key::Act(act) => Done {
                    act: Some(act),
                    closes: true,
                    ..Done::default()
                },
                Key::Close => Done {
                    closes: true,
                    ..Done::default()
                },
            },
            Self::Volume(volume) => volume.key(theme, key),
        }
    }

    /// The keyboard opened the menu: its access keys show.
    pub fn show_cues(&mut self, theme: &mut Theme) -> Vec<Command> {
        match self {
            Self::Menu(menu) => menu.show_cues(theme),
            Self::Volume(_) => Vec::new(),
        }
    }
}
