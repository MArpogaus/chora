//! The window bookkeeping that the looks share, a model without IO: events
//! in, changes out; the look turns the changes into scene commands and
//! settles them with [`book::Book::confirm`] or [`book::Book::refused`].
//! Each part has two looks that use it (`tools/cut-check`).
//!
//! The parts: [`book`] (which windows are the look's, and the give of one to
//! another window manager), [`focus`] (who holds the keyboard), [`late`] (the
//! windows of a slow start), [`lodging`] (windows whose screen went, until it
//! is back), [`open`] (the open menus, popups, dialogs, sheets and
//! launchers), [`resize`] (a window that the pointer resizes) and [`state`] (the shape of `state.get`).

pub mod book;
pub mod focus;
pub mod late;
pub mod lodging;
pub mod open;
pub mod resize;
pub mod state;

pub use book::{Book, Change, Created, LATE, Origin, Phase, Why};
pub use late::Late;
