//! What a fullscreen window covers: the tiles and the floating windows
//! that were raised before it. A window that floats over it, as the one
//! that asks for a file, leaves it as it is; a tile that is raised over it
//! ends its fullscreen, so that no window lies half under the others while
//! the bar is away. A dialog lies over the window that opened it.

use super::{
    FLOATING, FULLSCREEN, FULLSCREEN_COVER, FULLSCREEN_TOP, MAXIMIZED, ON_TOP, OVER_COVER,
    Placement, TOP, Window, Wm, shown,
};

/// The rank of a window that floats: `top` when it is the last raised
/// window, `over` when it was raised after the fullscreen window below it.
pub(super) fn float_rank(window: &Window, top: bool, over: bool) -> u8 {
    match (window.on_top, top, over) {
        (true, ..) => ON_TOP,
        (_, true, _) => TOP,
        (_, _, true) => OVER_COVER,
        _ if window.maximized == (true, true) => MAXIMIZED,
        _ => FLOATING,
    }
}

/// The rank of a fullscreen window: `top` when it is the last raised
/// window, `covers` when only floating windows were raised after it.
pub(super) fn full_rank(window: &Window, top: bool, covers: bool) -> u8 {
    match (window.on_top, top, covers) {
        (true, ..) => ON_TOP,
        (_, true, _) => FULLSCREEN_TOP,
        (_, _, true) => FULLSCREEN_COVER,
        _ => FULLSCREEN,
    }
}

impl Wm {
    /// The fullscreen window that covers the tiles of an output.
    pub(super) fn cover_on(&self, index: usize) -> Option<&str> {
        self.base_on(index)
            .filter(|w| w.fullscreen)
            .map(|w| w.id.as_str())
    }

    /// The last raised window of an output that floats over no other: a
    /// tile or a fullscreen window.
    fn base_on(&self, index: usize) -> Option<&Window> {
        let name = &self.outputs.get(index)?.name;
        let raised = self.raised.iter().rev().filter_map(|id| self.window(id));
        raised
            .filter(|w| &w.output == name && self.shows(w) && !w.on_top)
            .find(|w| w.fullscreen || self.tiles(w))
    }

    /// Whether `id` was raised after `other`.
    pub(super) fn raised_after(&self, id: &str, other: &str) -> bool {
        let at = |id: &str| self.raised.iter().position(|r| r == id);
        at(id) > at(other)
    }

    /// Puts the placements of an output in their order and lifts each
    /// floating dialog that lies below the window that opened it right above that
    /// window: the program waits for the answer, so the dialog must show.
    /// Windows in a ring have no order, so the turns have an end.
    pub(super) fn over_parents(&self, mut placed: Vec<(u8, Placement)>) -> Vec<(u8, Placement)> {
        placed.sort_by_key(|(rank, _)| *rank);
        let parent_above = |placed: &[(u8, Placement)], at: usize| {
            let window = self.window(&placed[at].1.id)?;
            let floats = !window.fills() && !self.tiles(window);
            let parent = window.parent.as_deref().filter(|_| floats)?;
            let above = placed[at..].iter().position(|(_, p)| p.id == parent)?;
            Some((at, at + above))
        };
        for _ in 0..placed.len() * placed.len() {
            let lies_below = |at| parent_above(&placed, at);
            let Some((dialog, parent)) = (0..placed.len()).rev().find_map(lies_below) else {
                break;
            };
            placed[dialog].0 = placed[parent].0;
            placed[dialog..=parent].rotate_left(1);
        }
        placed
    }

    /// A window that came late to a person who types in another one takes
    /// its place behind the others, with the urgent mark.
    pub fn waits(&mut self, id: &str) {
        for order in [&mut self.history, &mut self.raised] {
            order.retain(|h| h != id);
            order.insert(0, id.into());
        }
        self.wants(id);
    }

    /// Puts the maximized windows of an output back into the tiles when a
    /// new tile shows its first picture there: it would lie over a part of
    /// them, and the other tiles behind them. By then a dialog floats, and
    /// a program is on the tag where it was started. One that asks for the
    /// person waits until they come ([`Wm::waits`]).
    pub fn make_room(&mut self) {
        let comes =
            |w: &&Window| w.fresh && !w.urgent && w.size.is_some_and(shown) && self.shows(w);
        let new: Vec<String> = (self.windows.iter().filter(comes))
            .map(|w| w.id.clone())
            .collect();
        for id in new {
            if let Some(window) = self.window_mut(&id) {
                window.fresh = false;
            }
            self.make_room_for(&id);
        }
    }

    fn make_room_for(&mut self, id: &str) {
        let tile = self.window(id).filter(|w| self.tiles(w));
        let Some(output) = tile.map(|w| w.output.clone()) else {
            return;
        };
        let fills = |w: &&Window| {
            w.output == output && w.maximized == (true, true) && !w.on_top && self.shows(w)
        };
        let full: Vec<String> = (self.windows.iter().filter(fills))
            .map(|w| w.id.clone())
            .collect();
        for id in &full {
            self.change(id, |window| window.maximized = (false, false));
        }
    }

    /// Ends the fullscreen of the windows that a tile was raised over.
    pub fn end_covered(&mut self) {
        for index in 0..self.outputs.len() {
            if self.base_on(index).is_none_or(|w| w.fullscreen) {
                continue;
            }
            for i in self.shown_on(index) {
                let window = &mut self.windows[i];
                window.fullscreen &= window.on_top;
            }
        }
    }
}

#[cfg(test)]
mod tests;
