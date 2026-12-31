//! The sizes and the places of the floating windows.

use super::super::{Layout, NewWindow, Own, SurfaceRequest, Wm, tests::wm};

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

/// The floating layout put all windows on one spot, and only the last
/// one was to be seen. A new window moves none of the others.
#[test]
fn floating_windows_without_a_place_stand_in_steps() {
    for new in [NewWindow::Master, NewWindow::Stack] {
        let mut wm = wm(&[]);
        wm.config.new_window = new;
        wm.set_output("A", [0, 0, 400, 300], [0, 0, 400, 300]);
        wm.set_layout(Layout::Floating);
        let mut before = Vec::new();
        for id in ["a", "b", "c"] {
            wm.add_window(id);
            wm.set_size(id, [100, 100]);
            let mut placed: Vec<_> = (wm.arrange().into_iter())
                .map(|p| (p.id, p.at.unwrap()))
                .collect();
            placed.sort();
            assert_eq!(placed[..before.len()], before);
            before = placed;
        }
        let at: Vec<[i32; 2]> = before.iter().map(|(_, at)| *at).collect();
        assert_eq!(at, [[150, 100], [182, 132], [214, 164]]);
    }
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

/// Writer that a person took out of the tiles chose nearly the whole
/// screen, and the windows behind it were gone from sight.
#[test]
fn a_window_that_starts_to_float_leaves_the_desk_visible() {
    for layout in [Layout::Tile, Layout::Floating] {
        let mut wm = wm(&["a", "b"]);
        wm.set_layout(layout);
        if layout == Layout::Tile {
            wm.set_size("b", [50, 60]);
            wm.act(&Own::ToggleFloating);
            assert_eq!(placed(&wm).1, None, "it may choose");
        }
        wm.set_size("b", [96, 58]);
        assert_eq!(placed(&wm).1, Some([80, 48]), "asked for less");
        wm.set_size("b", [96, 57]);
        assert_eq!(placed(&wm).1, Some([80, 48]), "not yet done");
        for size in [[80, 48], [79, 47], [96, 58], [30, 20]] {
            wm.set_size("b", size);
            let still = "it would go back to its own size, and a person decides";
            assert_eq!(placed(&wm).1, Some(size), "{still}");
        }
    }
}

/// A tile that fills the screen alone was asked to stay as it was.
#[test]
fn a_lone_tile_that_starts_to_float_may_choose_its_size() {
    let mut wm = wm(&["b"]);
    for _ in 0..2 {
        wm.set_size("b", [100, 60]);
        wm.act(&Own::ToggleFloating);
        assert_eq!(placed(&wm).1, None);
        wm.set_size("b", FLOATING);
        assert_eq!(placed(&wm), (Some([30, 20]), None));
        wm.act(&Own::ToggleFloating);
    }
}
