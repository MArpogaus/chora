//! The panel of a stacking window manager: the taskbar, the start menu
//! with its cascades and the Control Panel, and the tooltip
//! (docs/xp-split.md). A library that the look of XP links: it draws and
//! answers clicks and keys, and the window manager decides when.

pub mod apps;
pub mod cascade;
pub mod control;
pub mod settings;
pub mod sheets;
pub mod startmenu;
pub mod taskbar;
pub mod tooltip;

use chora_draw::{text, theme};
