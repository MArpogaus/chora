//! The panel of a stacking window manager: the taskbar, the start menu
//! with its cascades and the Control Panel, and the tooltip
//! (docs/xp-split.md). The program `chora-panel` shows it. The window
//! manager starts the program and tells it what to show ([`talk`]); it
//! links this library for where the parts of a taskbar lie and for the
//! previews of its dialogs.

pub mod apps;
pub mod cascade;
pub mod control;
pub mod settings;
pub mod sheets;
pub mod startmenu;
pub mod talk;
pub mod taskbar;
pub mod tooltip;

use chora_draw::{text, theme};
