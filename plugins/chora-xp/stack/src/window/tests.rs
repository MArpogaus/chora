use super::*;

#[test]
fn a_frame_moves_into_the_area_and_shrinks_to_it() {
    let area = [0, 0, 853, 503];
    assert_eq!(inside([504, 244, 744, 567], area), [109, 0, 744, 503]);
    assert_eq!(inside([10, 10, 100, 100], area), [10, 10, 100, 100]);
    assert_eq!(inside([-50, 600, 900, 50], area), [0, 453, 853, 50]);
}

/// The edges as letters: `l`, `r`, `t` and `b`.
fn named(edges: Option<Edges>) -> String {
    let Some(e) = edges else {
        return "-".into();
    };
    [(e.left, 'l'), (e.right, 'r'), (e.top, 't'), (e.bottom, 'b')]
        .into_iter()
        .filter_map(|(on, c)| on.then_some(c))
        .collect()
}

/// The 4 pixel border inside, and 6 pixels of the shadow outside;
/// the corners reach 16 pixels along both edges.
/// A window that draws its own frame has only the grip outside.
#[test]
fn the_border_and_the_grip_outside_take_the_edges() {
    let frame = [100, 100, 400, 300];
    let cases = [
        (100.0, 250.0, "l"),
        (94.0, 250.0, "l"),
        (93.9, 250.0, "-"),
        (104.0, 250.0, "-"),
        (499.0, 250.0, "r"),
        (505.5, 250.0, "r"),
        (506.0, 250.0, "-"),
        (300.0, 103.0, "t"),
        (300.0, 104.0, "-"),
        (300.0, 397.0, "b"),
        (101.0, 101.0, "lt"),
        (115.0, 101.0, "lt"),
        (116.0, 101.0, "t"),
        (101.0, 115.0, "lt"),
        (498.0, 102.0, "rt"),
        (95.0, 398.0, "lb"),
        (503.0, 403.0, "rb"),
    ];
    for (x, y, want) in cases {
        assert_eq!(
            named(edges_at(frame, Frame::Window.border(), [x, y])),
            want,
            "{x} {y}"
        );
    }
    assert_eq!(named(edges_at(frame, 0, [100.0, 250.0])), "-");
    assert_eq!(named(edges_at(frame, 0, [97.0, 250.0])), "l");
}

#[test]
fn a_maximized_window_does_not_resize() {
    let mut w = Window::new("s1", None, None);
    w.size = Some([400, 300]);
    w.shown = true;
    w.pos = [10, 10];
    assert!(w.edges([12.0, 100.0]).is_some());
    w.maximize([0, 0, 1280, 770]);
    assert_eq!(w.edges([1.0, 100.0]), None);
    assert_eq!(w.min_frame(), [112, 35]);
}

#[test]
fn tiles_fill_the_area() {
    let area = [0, 0, 1280, 770];
    assert_eq!(
        tile(3, area, false),
        [[0, 0, 1280, 256], [0, 256, 1280, 256], [0, 512, 1280, 258]]
    );
    assert_eq!(tile(2, area, true), [[0, 0, 640, 770], [640, 0, 640, 770]]);
    assert_eq!(tile(0, area, true), Vec::<Rect>::new());
}

/// It restores to a size of its own choice.
#[test]
fn a_window_maximized_before_its_first_commit_stays_maximized() {
    let mut w = Window::new("s1", None, None);
    w.maximize([0, 0, 1280, 770]);
    assert!(w.maximized());
    let Some(Command::Configure { size, .. }) = w.unmaximize(false) else {
        panic!("a configure");
    };
    assert_eq!(size, None);
    assert!(!w.maximized());
}

#[test]
fn windows_cascade_and_wrap() {
    let mut places = Places::default();
    let area = [0, 0, 1280, 770];
    let mut place = |size| {
        let turn = places.turn();
        places.place(turn, size, area, [88, 30])
    };
    assert_eq!(place([600, 400]), [112, 24]);
    assert_eq!(place([600, 400]), [142, 54]);
    assert_eq!(place([600, 700]), [112, 24]);
    assert_eq!(place([600, 400]), [142, 54]);
}

/// In a large text size a window lay over half of the title bar below it.
#[test]
fn each_window_leaves_the_title_below_it_free() {
    for percent in [100, 125, 150] {
        let title = Frame::Window.sized(percent).title();
        let mut places = Places::default();
        let tops = [0; 3].map(|_| {
            let turn = places.turn();
            places.place(turn, [600, 400], [0, 0, 1280, 770], [88, title])[1]
        });
        assert_eq!(tops, [24, 24 + title, 24 + 2 * title], "{percent}");
    }
    assert_eq!(Frame::Window.sized(100).title(), 30);
}

/// A window as tall as the screen has no room for a step down, and one as
/// wide as it none to the right: the next one lies beside it all the
/// same, not on it, until no step is left.
#[test]
fn windows_that_fill_one_side_step_along_the_other() {
    let area = [0, 0, 1280, 770];
    let steps = |size| {
        let mut places = Places::default();
        [0; 3].map(|_| {
            let turn = places.turn();
            places.place(turn, size, area, [88, 30])
        })
    };
    assert_eq!(steps([600, 740]), [[112, 24], [142, 24], [172, 24]]);
    assert_eq!(steps([600, 760]), [[112, 10], [142, 10], [172, 10]]);
    assert_eq!(steps([1130, 740]), [[112, 24], [142, 24], [112, 24]]);
    assert_eq!(steps([1190, 400]), [[90, 24], [90, 54], [90, 84]]);
}

#[test]
fn windows_start_right_of_the_icons_of_their_area() {
    let area = [0, 0, 1280, 770];
    let mut places = Places::default();
    let turn = places.turn();
    assert_eq!(places.place(turn, [600, 400], area, [0, 30]), [24, 24]);
    let turn = places.turn();
    assert_eq!(places.place(turn, [600, 400], area, [168, 30]), [222, 54]);
}

#[test]
fn windows_cascade_in_the_order_in_which_they_came() {
    let mut places = Places::default();
    let area = [0, 0, 1280, 770];
    let (first, second) = (places.turn(), places.turn());
    assert_eq!(places.place(second, [600, 400], area, [88, 30]), [142, 54]);
    assert_eq!(places.place(first, [600, 400], area, [88, 30]), [112, 24]);
}

#[test]
fn a_huge_window_starts_at_the_corner() {
    let mut places = Places::default();
    let turn = places.turn();
    assert_eq!(
        places.place(turn, [2000, 1000], [10, 20, 1280, 770], [88, 30]),
        [10, 20]
    );
}

#[test]
fn maximizing_keeps_the_old_frame() {
    let mut w = Window::new("s1", Some("foot".into()), None);
    w.size = Some([600, 400]);
    w.pos = [50, 60];
    w.maximize([0, 0, 1280, 770]);
    assert_eq!((w.pos, w.size), ([0, 0], Some([1280, 744])));
    assert!(w.unmaximize(true).is_some());
    assert_eq!(
        (w.pos, w.size, w.title.as_str()),
        ([50, 60], Some([600, 400]), "foot")
    );
}
