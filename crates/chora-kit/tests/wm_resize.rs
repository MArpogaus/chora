//! The resize of a window by the pointer, as xp and tiling use it.

use chora_kit::wm::resize::{Edges, Resize, resized};

const FRAME: [i32; 4] = [100, 100, 400, 300];
const LEFT_TOP: Edges = Edges {
    left: true,
    top: true,
    right: false,
    bottom: false,
};

/// Left and top move; right (500) and bottom (400) stay.
#[test]
fn a_resize_keeps_the_opposite_edges_and_a_smallest_size() {
    let min = [112, 35];
    let right = Edges {
        right: true,
        ..Edges::default()
    };
    let cases = [
        (LEFT_TOP, [-20, 30], [80, 130, 420, 270]),
        (LEFT_TOP, [1000, 1000], [388, 365, 112, 35]),
        (right, [50, 99], [100, 100, 450, 300]),
        (right, [-999, 0], [100, 100, 112, 300]),
    ];
    for (edges, by, want) in cases {
        assert_eq!(resized(FRAME, edges, by, min), want, "{edges:?} {by:?}");
    }
}

#[test]
fn the_corner_next_to_the_pointer_moves() {
    let named = |point| {
        let e = Edges::nearest(FRAME, point);
        assert!(e.left != e.right && e.top != e.bottom, "one corner: {e:?}");
        (e.left, e.top)
    };
    assert_eq!(named([110.0, 390.0]), (true, false));
    assert_eq!(named([299.0, 249.0]), (true, true));
    assert_eq!(named([301.0, 251.0]), (false, false));
}

/// The client is asked once per size, however often the core tells the
/// pointer.
#[test]
fn a_pointer_that_stands_still_asks_for_nothing() {
    let mut resize = Resize::new("s1", LEFT_TOP, FRAME, [100.0, 100.0]);
    assert_eq!(resize.take(), None, "a press alone");
    resize.pull([90.0, 100.0], [1, 1]);
    assert!(resize.due());
    assert_eq!(resize.take(), Some([90, 100, 410, 300]));
    assert!(resize.ask([410, 300]));
    resize.pull([90.2, 100.0], [1, 1]);
    assert_eq!(resize.take(), None);
    assert!(!resize.ask([410, 300]));
}

/// A terminal commits the next smaller size of whole cells: the far corner
/// stays, and the resize ends once something else moved the window.
#[test]
fn a_client_that_rounds_keeps_its_far_corner_until_it_is_moved() {
    let mut resize = Resize::new("s1", LEFT_TOP, FRAME, [100.0, 100.0]);
    resize.pull([50.0, 50.0], [1, 1]);
    assert!(resize.ask([450, 350]));
    assert_eq!(resize.follow([100, 100], [445, 340]), Some([55, 60]));
    resize.release();
    assert!(!resize.ends_with(Some([445, 340])), "a commit may follow");
    assert_eq!(resize.follow([55, 60], [440, 340]), Some([60, 60]));
    assert_eq!(resize.follow([600, 400], [440, 330]), None);
}

#[test]
fn the_commit_of_the_last_size_ends_a_resize() {
    let mut resize = Resize::new("s1", LEFT_TOP, FRAME, [100.0, 100.0]);
    assert!(resize.ask([450, 350]));
    assert!(!resize.ends_with(Some([450, 350])), "the button is down");
    resize.release();
    assert!(!resize.ends_with(Some([400, 300])));
    assert!(resize.ends_with(Some([450, 350])));
}
