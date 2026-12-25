//! The windows of a stacking window manager: their frames and buttons,
//! their place, and the box of Alt+Tab (docs/xp-split.md). A library that
//! the look of XP links: it draws and says what a point hits, and the
//! window manager decides what happens.

pub mod decoration;
mod frame;
pub mod screen;
pub mod sheets;
pub mod switcher;
pub mod window;

use chora_draw::{text, theme};
