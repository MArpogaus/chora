//! The size of a floating window, which it has again after it filled the
//! screen: its client is asked for it until it commits a size that does
//! not fill the screen.

use super::{Window, Wm};

impl Window {
    /// Whether the window fills its output, or a side of it.
    pub(super) fn fills(&self) -> bool {
        self.fullscreen || self.maximized != (false, false)
    }
}

impl Wm {
    /// Changes the states of a window. One that floats and fills the screen
    /// from now on keeps its size for later; a tile needs none.
    pub(super) fn change(&mut self, id: &str, change: impl FnOnce(&mut Window)) {
        let floats = self.window(id).is_some_and(|w| !self.tiles(w));
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let free = window.size.filter(|_| floats && !window.fills());
        change(window);
        if window.fills() {
            window.free = window.free.or(free);
        }
        let tiles = self.window(id).is_some_and(|w| self.tiles(w));
        if let Some(window) = self.window_mut(id).filter(|_| tiles) {
            window.free = None;
        }
    }

    /// Whether a size reaches over the work area of the output of a window.
    pub(super) fn fills_area(&self, id: &str, [w, h]: [i32; 2]) -> bool {
        let name = self.window(id).map(|w| &w.output);
        let output = self.outputs.iter().find(|o| Some(&o.name) == name);
        output.is_some_and(|o| w >= o.area[2] || h >= o.area[3])
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Own, SurfaceRequest, Wm, tests::wm};

    type Place = (Option<[i32; 2]>, Option<[i32; 2]>);

    const FLOATING: [i32; 2] = [40, 20];

    /// A window that floats at 40x20 in the middle of the work area.
    fn player() -> Wm {
        let mut wm = wm(&["a", "b"]);
        wm.set_floating("b", true);
        wm.set_size("b", FLOATING);
        wm
    }

    fn placed(wm: &Wm) -> Place {
        let found = wm.arrange().into_iter().find(|p| p.id == "b");
        found.map(|p| (p.at, p.size)).unwrap()
    }

    /// The small window came back over all the tiles, for good.
    #[test]
    fn a_floating_window_has_its_size_again_after_it_filled_the_screen() {
        type Step = fn(&mut Wm);
        let states: [(Step, Step, [i32; 2]); 3] = [
            (
                |wm| assert!(wm.act(&Own::ToggleFullscreen).is_some()),
                |wm| assert!(wm.act(&Own::ToggleFullscreen).is_some()),
                [100, 80],
            ),
            (
                |wm| assert!(wm.act(&Own::ToggleMaximized).is_some()),
                |wm| assert!(wm.act(&Own::ToggleMaximized).is_some()),
                [100, 60],
            ),
            (
                |wm| wm.request("b", SurfaceRequest::Fullscreen),
                |wm| wm.request("b", SurfaceRequest::Unfullscreen),
                [100, 80],
            ),
        ];
        for (fill, leave, full) in states {
            for late in [false, true] {
                let mut wm = player();
                fill(&mut wm);
                if !late {
                    wm.set_size("b", full);
                }
                leave(&mut wm);
                if late {
                    wm.set_size("b", full);
                }
                assert_eq!(placed(&wm), (Some([30, 20]), Some(FLOATING)), "{full:?}");
                wm.set_size("b", [38, 20]);
                assert_eq!(placed(&wm), (Some([31, 20]), None), "a grid of cells");
            }
        }
    }

    /// A terminal rounds the full size down to its cells.
    #[test]
    fn a_window_that_fills_the_screen_up_to_its_grid_has_its_size_again() {
        let mut wm = player();
        wm.act(&Own::ToggleMaximized);
        wm.set_size("b", [98, 58]);
        wm.act(&Own::ToggleMaximized);
        assert_eq!(placed(&wm), (Some([30, 20]), Some(FLOATING)));
    }

    /// The next size that the window takes by itself counts.
    #[test]
    fn a_window_that_grows_after_it_filled_the_screen_keeps_the_new_size() {
        let mut wm = player();
        for size in [[100, 80], FLOATING, [60, 40]] {
            if size != [60, 40] {
                wm.act(&Own::ToggleFullscreen);
            }
            wm.set_size("b", size);
        }
        assert_eq!(placed(&wm), (Some([20, 10]), None));
    }

    /// Without a gap a window can be as high as the work area.
    #[test]
    fn a_window_as_high_as_the_area_is_asked_for_its_size_once() {
        let mut wm = player();
        for size in [[40, 60], [100, 80], [40, 60], [70, 60]] {
            if size != [70, 60] && wm.committed("b") != Some(FLOATING) {
                wm.act(&Own::ToggleFullscreen);
            }
            wm.set_size("b", size);
        }
        assert_eq!(placed(&wm), (Some([15, 0]), Some([70, 60])));
    }

    /// A tile has the size of its cell: one that fills the screen and then
    /// floats does not go back to it.
    #[test]
    fn a_tile_that_filled_the_screen_leaves_no_size_behind() {
        let mut wm = wm(&["a", "b"]);
        wm.set_size("b", [50, 60]);
        for full in [[100, 60], [50, 60]] {
            wm.act(&Own::ToggleMaximized);
            wm.set_size("b", full);
        }
        wm.act(&Own::ToggleFloating);
        wm.set_size("b", [70, 30]);
        assert_eq!(placed(&wm), (Some([15, 15]), None));
    }
}
