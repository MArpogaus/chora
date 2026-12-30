//! What a fullscreen window covers: the tiles and the floating windows
//! that were raised before it. A window that floats over it, as the one
//! that asks for a file, leaves it as it is; a tile that is raised over it
//! ends its fullscreen, so that no window lies half under the others while
//! the bar is away. A dialog lies over the window that opened it.

use super::{
    FLOATING, FULLSCREEN, FULLSCREEN_COVER, FULLSCREEN_TOP, MAXIMIZED, ON_TOP, OVER_COVER,
    Placement, TOP, Window, Wm,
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
    pub(super) fn over_parents(&self, mut placed: Vec<(u8, Placement)>) -> Vec<(u8, Placement)> {
        placed.sort_by_key(|(rank, _)| *rank);
        let parent_above = |placed: &[(u8, Placement)], at: usize| {
            let window = self.window(&placed[at].1.id)?;
            let floats = !window.fills() && !self.tiles(window);
            let parent = window.parent.as_deref().filter(|_| floats)?;
            let above = placed[at..].iter().position(|(_, p)| p.id == parent)?;
            Some((at, at + above))
        };
        while let Some((dialog, parent)) = (0..placed.len())
            .rev()
            .find_map(|at| parent_above(&placed, at))
        {
            placed[dialog].0 = placed[parent].0;
            placed[dialog..=parent].rotate_left(1);
        }
        placed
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
mod tests {
    use super::super::{Layout, Own, SurfaceRequest, Wm, tests::wm};

    fn order(wm: &mut Wm) -> Vec<String> {
        wm.end_covered();
        wm.arrange().into_iter().map(|p| p.id).collect()
    }

    fn full(wm: &Wm, id: &str) -> bool {
        wm.window(id).unwrap().fullscreen
    }

    /// Super+Return over a fullscreen window: every window lay over it,
    /// each in its tile, and the bar was away.
    #[test]
    fn a_tile_over_a_fullscreen_window_ends_the_fullscreen() {
        let mut wm = wm(&["a", "b"]);
        wm.act(&Own::ToggleFullscreen);
        order(&mut wm);
        assert!(full(&wm, "b"));
        wm.add_window("c");
        order(&mut wm);
        assert!(!full(&wm, "b"));
        assert_eq!(wm.focused(), Some("c"));
    }

    #[test]
    fn a_dialog_stands_over_a_fullscreen_window_that_covers_the_rest() {
        let mut wm = wm(&["a", "f", "b"]);
        wm.set_floating("f", true);
        wm.focus("b");
        wm.act(&Own::ToggleFullscreen);
        wm.add_window("d");
        wm.set_floating("d", true);
        assert_eq!(order(&mut wm), ["a", "f", "b", "d"]);
        assert!(full(&wm, "b"));
        wm.add_window("e");
        wm.set_floating("e", true);
        assert_eq!(order(&mut wm), ["a", "f", "b", "d", "e"]);
    }

    /// The pointer focuses without a raise: a window that fills the screen
    /// from there comes to the top, also when its program asks for it.
    #[test]
    fn a_window_that_goes_fullscreen_is_raised() {
        for by_key in [true, false] {
            let mut wm = wm(&["a", "b"]);
            wm.pointer_focus("a", false, true, false);
            if by_key {
                wm.act(&Own::ToggleFullscreen);
            } else {
                wm.request("a", SurfaceRequest::Fullscreen);
            }
            assert_eq!(order(&mut wm), ["b", "a"]);
            assert!(full(&wm, "a"));
        }
    }

    /// The keyboard was in a window behind the one that filled the screen:
    /// Super+M and a new layout went by the raise, the keys by the focus.
    #[test]
    fn the_focused_window_shows_when_it_is_maximized_or_the_layout_changes() {
        type Step = fn(&mut Wm);
        let steps: [Step; 4] = [
            |wm| assert!(wm.act(&Own::ToggleMaximized).is_some()),
            |wm| wm.request("a", SurfaceRequest::Maximize),
            |wm| wm.set_layout(Layout::Max),
            |wm| {
                while wm.current().unwrap().0 != Layout::Max {
                    wm.act(&Own::NextLayout);
                }
            },
        ];
        let tops = steps.map(|step| {
            let mut wm = wm(&["a", "b"]);
            wm.pointer_focus("a", false, true, false);
            step(&mut wm);
            assert_eq!(wm.focused(), Some("a"));
            order(&mut wm).pop().unwrap()
        });
        assert_eq!(tops, ["a"; 4]);
    }

    /// A dialog that fills the area or tiles is a window as any other:
    /// Alt+Tab to the one that opened it shows that one.
    #[test]
    fn a_dialog_that_fills_the_screen_or_tiles_leaves_the_front() {
        type Step = fn(&mut Wm);
        let steps: [Step; 2] = [
            |wm| assert!(wm.act(&Own::ToggleMaximized).is_some()),
            |wm| {
                wm.set_floating("d", false);
                wm.set_layout(Layout::Max);
            },
        ];
        let tops = steps.map(|step| {
            let mut wm = wm(&["a", "p", "d"]);
            wm.float_over("d", "p");
            step(&mut wm);
            wm.focus("p");
            order(&mut wm).pop().unwrap()
        });
        assert_eq!(tops, ["p"; 2]);
    }

    /// A program that maximizes itself late covers no window in use.
    #[test]
    fn a_window_without_the_keyboard_that_maximizes_stays_behind() {
        let mut wm = wm(&["b", "a"]);
        wm.request("b", SurfaceRequest::Maximize);
        assert_eq!(wm.focused(), Some("a"));
        assert_eq!(order(&mut wm), ["b", "a"]);
    }

    #[test]
    fn another_tag_and_a_window_on_top_leave_the_fullscreen() {
        let mut wm = wm(&["a", "b", "o"]);
        wm.act(&Own::ToggleOnTop);
        wm.focus("b");
        wm.act(&Own::ToggleFullscreen);
        wm.act(&Own::ViewTag(2));
        wm.add_window("c");
        order(&mut wm);
        wm.act(&Own::ViewTag(1));
        wm.focus("o");
        assert_eq!(order(&mut wm).last().unwrap(), "o");
        assert!(full(&wm, "b"));
    }
}
