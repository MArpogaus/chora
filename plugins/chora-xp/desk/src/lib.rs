//! The desktop of a stacking window manager: the wallpaper of each output
//! and the icons of the Desktop folder (docs/xp-split.md). The program
//! `chora-desk` shows it. The window manager starts the program and tells
//! it what to show ([`talk`]); it links this library for the pictures of
//! the wallpaper and for what an icon opens.

pub mod icons;
pub mod talk;
pub mod wallpaper;
