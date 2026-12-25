//! What the keyboard does in a menu, the same for each menu of a look.

use chora_scene::Command;

/// What a key does in a menu, a context menu or the start menu.
#[derive(Debug, PartialEq)]
pub enum Key<A> {
    /// The menu changes its look.
    Commands(Vec<Command>),
    /// A row acts; the menu closes.
    Act(A),
    /// The menu closes.
    Close,
}

/// The place one step down or, with `forward` false, up from a place in
/// a list of `n`, around the ends.
#[must_use]
pub fn wrap(at: usize, forward: bool, n: usize) -> usize {
    if forward {
        (at + 1) % n
    } else {
        (at + n - 1) % n
    }
}
