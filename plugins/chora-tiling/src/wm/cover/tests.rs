//! What lies over what in tiling.

use super::super::{Layout, Own, SurfaceRequest, Wm, tests::wm};

fn order(wm: &mut Wm) -> Vec<String> {
    wm.end_covered();
    wm.make_room();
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
        |wm| {
            wm.set_size("a", [50, 60]);
            wm.request("a", SurfaceRequest::Maximize);
        },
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

/// The keys go to the tile that a stacking layout shows, whatever was
/// raised last: after a window closes, and on a tag that was away.
#[test]
fn a_stacking_layout_shows_the_tile_with_the_keyboard() {
    type Step = fn(&mut Wm);
    let steps: [Step; 2] = [
        |wm| {
            wm.add_window("c");
            wm.set_layout(Layout::Max);
            wm.remove_window("c");
        },
        |wm| {
            wm.set_layout(Layout::Max);
            wm.act(&Own::ViewTag(2));
            wm.act(&Own::ViewTag(1));
        },
    ];
    for layout in [Layout::Max, Layout::Fullscreen, Layout::Magnifier] {
        let tops = steps.map(|step| {
            let mut wm = wm(&["a", "b"]);
            wm.pointer_focus("a", false, true, false);
            step(&mut wm);
            wm.set_layout(layout);
            (order(&mut wm).pop(), wm.focused().map(String::from))
        });
        let a = Some("a".to_owned());
        assert_eq!(tops, [(a.clone(), a.clone()), (a.clone(), a)], "{layout:?}");
    }
    let mut wm = wm(&["a", "b"]);
    wm.pointer_focus("a", false, true, false);
    steps[0](&mut wm);
    assert_eq!(order(&mut wm), ["b", "a"]);
}

/// An office program asks for it at each start, and lay over every tile. What
/// the person does later counts, and so does fullscreen.
#[test]
fn a_program_that_starts_maximized_gets_its_tile() {
    let mut wm = wm(&["a", "b"]);
    wm.set_size("b", [0, 0]);
    wm.request("b", SurfaceRequest::Maximize);
    assert!(wm.arrange().iter().all(|p| p.states.tiled));
    wm.set_size("b", [50, 60]);
    wm.request("b", SurfaceRequest::Maximize);
    assert!(wm.arrange().pop().unwrap().states.maximized);
    wm.add_window("c");
    wm.request("c", SurfaceRequest::Fullscreen);
    assert!(full(&wm, "c"));
}

/// The pointer goes from a tile onto the free half of a maximized window
/// behind it, and the layout becomes one that shows a single tile.
#[test]
fn a_maximized_window_with_the_keyboard_shows_in_a_stacking_layout() {
    let mut wm = wm(&["a", "c", "b"]);
    wm.act(&Own::ToggleMaximized);
    wm.focus("a");
    wm.pointer_focus("b", false, true, false);
    wm.set_layout(Layout::Max);
    assert_eq!(wm.focused(), Some("b"));
    assert_eq!(order(&mut wm).pop().as_deref(), Some("b"));
}

/// The person went to another tag before the first picture came.
#[test]
fn a_new_tile_makes_room_on_its_tag_out_of_sight_too() {
    let mut wm = wm(&["a", "b"]);
    wm.act(&Own::ToggleMaximized);
    wm.add_window("c");
    wm.act(&Own::ViewTag(2));
    wm.set_layout(Layout::Floating);
    wm.set_size("c", [50, 60]);
    order(&mut wm);
    wm.act(&Own::ViewTag(1));
    order(&mut wm);
    assert!(wm.arrange().iter().all(|p| p.states.tiled));
}

/// A dialog may have its picture before tiling hears of it, and a program
/// may start minimized or on another tag: the window in use stays large.
#[test]
fn a_new_window_that_is_no_tile_in_sight_makes_no_room() {
    type Step = fn(&mut Wm);
    let steps: [Step; 3] = [
        |wm| wm.float_over("c", "b"),
        |wm| wm.request("c", SurfaceRequest::Minimize),
        |wm| assert!(wm.move_to_tag("c", 2)),
    ];
    let maximized = steps.map(|step| {
        let mut wm = wm(&["a", "b"]);
        wm.act(&Own::ToggleMaximized);
        wm.add_window("c");
        wm.set_size("c", [50, 60]);
        step(&mut wm);
        order(&mut wm);
        wm.window("b").unwrap().maximized
    });
    assert_eq!(maximized, [(true, true); 3]);
}

/// The pointer on a maximized window in max hides no window that floats.
#[test]
fn a_maximized_window_under_the_pointer_stays_below_the_floating_ones() {
    let mut wm = wm(&["t", "m", "p", "q"]);
    wm.set_layout(Layout::Max);
    wm.focus("m");
    wm.act(&Own::ToggleMaximized);
    for id in ["p", "q"] {
        wm.set_floating(id, true);
    }
    wm.pointer_focus("m", false, true, false);
    let ids = order(&mut wm);
    assert_eq!(ids[..2], ["t", "m"], "{ids:?}");
}

/// A client may name any window as the parent, also in a ring.
#[test]
fn windows_that_are_their_own_parents_end_no_tiling() {
    let mut wm = wm(&["a", "b", "c"]);
    for (child, parent) in [("a", "a"), ("b", "c"), ("c", "b")] {
        wm.float_over(child, parent);
    }
    assert_eq!(order(&mut wm).len(), 3);
}

/// A program that maximizes itself late covers no window in use.
#[test]
fn a_window_without_the_keyboard_that_maximizes_stays_behind() {
    let mut wm = wm(&["b", "a"]);
    wm.set_size("b", [50, 60]);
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
