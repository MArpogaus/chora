use super::*;
use crate::wm::States;

const LOOK: Look = Look {
    fill: [0.1; 3],
    line: [0.2; 3],
    cross: [0.5; 3],
    hot: [0.9, 0.2, 0.2],
    zoom: 1.0,
};

fn placed(mark: Mark) -> Placement {
    Placement {
        id: "s1".into(),
        at: Some([20, 20]),
        size: Some([300, 200]),
        states: States::default(),
        radius: 10,
        frame: [300, 200],
        border: 2,
        mark,
        room: None,
        titled: false,
    }
}

fn visible(commands: &[Command]) -> Option<bool> {
    commands.iter().find_map(|c| match c {
        Command::Update { id, props } if id == "tx-s1" => props.visible,
        _ => None,
    })
}

#[test]
fn only_the_focused_tile_shows_the_button() {
    let line = placed(Mark::Line);
    assert_eq!(visible(&updates(None, &line, &LOOK, true)), Some(false));
    assert_eq!(updates(Some(&line), &line, &LOOK, true), []);
    let focus = placed(Mark::Focus);
    assert_eq!(visible(&updates(None, &focus, &LOOK, true)), Some(true));
    assert_eq!(
        visible(&updates(Some(&focus), &line, &LOOK, true)),
        Some(false)
    );
    assert_eq!(updates(Some(&focus), &focus, &LOOK, true), []);
}

#[test]
fn the_button_sits_on_the_top_edge_near_the_right_corner() {
    let commands = updates(None, &placed(Mark::Focus), &LOOK, true);
    let Command::Update { props, .. } = &commands[0] else {
        panic!("{commands:?}")
    };
    let at = props.transform.as_ref().expect("a place").translation_2d();
    assert_eq!(at, (300.0 - 20.0 - 16.0, -10.0));
}

#[test]
fn a_window_has_a_grip_that_is_named_by_its_node_ti_60() {
    let ids: Vec<_> = nodes("s1", "g")
        .into_iter()
        .filter_map(|c| match c {
            Command::Create { id, .. } => Some(id),
            _ => None,
        })
        .collect();
    assert!(ids.contains(&"txg-s1".to_owned()), "{ids:?}");
    assert_eq!(grip_window_of("txg-s1"), Some("s1"));
    assert_eq!(grip_window_of("txd-s1"), None);
}

/// Two lines over each other read as a menu, and a person clicks them
/// (Lena, 12-27); dots in rows read as a thing to take hold of.
#[test]
fn the_grip_has_two_rows_of_three_dots_in_the_middle_of_its_pill() {
    let boxes: Vec<_> = nodes("s1", "g")
        .into_iter()
        .filter_map(|c| match c {
            Command::Create { id, props, .. } if id.starts_with("txh") => {
                let (x, y) = props.transform?.translation_2d();
                let [w, h] = props.size?;
                assert_eq!((w, props.radius), (h, Some(w / 2.0)), "a round dot");
                Some([x + w / 2.0, y + h / 2.0])
            }
            _ => None,
        })
        .collect();
    assert_eq!(boxes.len(), 6, "{boxes:?}");
    let middle = |axis: usize| boxes.iter().map(|at| at[axis]).sum::<f64>() / 6.0;
    assert_eq!([middle(0), middle(1)], [-22.0, 10.0]);
    let mut rows: Vec<_> = boxes.iter().map(|at| at[1]).collect();
    rows.dedup();
    assert_eq!(rows.len(), 2);
}

/// The button was 20 pixels wide and high for the pointer, the grip 20
/// high (12-24); a target has 24 at least and keeps to itself.
#[test]
fn the_targets_of_the_pointer_have_24_pixels() {
    let boxes: Vec<_> = nodes("s1", "g")
        .into_iter()
        .filter_map(|c| match c {
            Command::Create { id, props, .. } if props.input != Some(InputMode::Pass) => {
                let (x, y) = props.transform?.translation_2d();
                Some((id, [x, y], props.size?))
            }
            _ => None,
        })
        .collect();
    let ids: Vec<_> = boxes.iter().map(|(id, ..)| id.as_str()).collect();
    assert_eq!(ids, ["txg-s1", "txd-s1"]);
    assert!(boxes.iter().all(|(.., [w, h])| *w >= 24.0 && *h >= 24.0));
    let [grip, close] = [&boxes[0], &boxes[1]];
    assert!(grip.1[0] + grip.2[0] <= close.1[0], "{boxes:?}");
}

#[test]
fn a_tile_without_a_border_has_the_button_inside_its_corner_ti_64() {
    let mut full = placed(Mark::Focus);
    (full.border, full.radius) = (0, 0);
    let commands = updates(None, &full, &LOOK, true);
    let Command::Update { props, .. } = &commands[0] else {
        panic!("{commands:?}")
    };
    let at = props.transform.as_ref().expect("a place").translation_2d();
    assert_eq!(at, (300.0 - 20.0 - 16.0, 8.0));
    assert_eq!(props.visible, Some(true));
}

/// In the largest text size the button lay on the program's own, which makes
/// the window small again: a click there closed it.
#[test]
fn the_button_stays_off_the_buttons_of_a_program() {
    let look = Look { zoom: 1.5, ..LOOK };
    let mut tile = placed(Mark::Focus);
    tile.titled = true;
    let update = updates(None, &tile, &look, false);
    let Command::Update { props, .. } = &update[0] else {
        panic!("{update:?}")
    };
    let own = chora_kit::zoom::at([300.0 - 20.0 - 16.0, -10.0], 1.0);
    assert_eq!(props.transform, Some(own), "its own size over a title bar");

    let mut large = tile.clone();
    (large.border, large.radius, large.states.maximized) = (0, 0, true);
    let shown = |p: &Placement| visible(&updates(Some(&tile), p, &look, false));
    assert_eq!(shown(&large), Some(false), "none in a maximized window");
    assert_eq!(visible(&resize(&large, &look)), Some(false));
    large.titled = false;
    assert_eq!(shown(&large), Some(true), "a terminal has no other");
    (large.titled, large.states.fullscreen) = (true, true);
    assert_eq!(shown(&large), Some(true), "nor a program in fullscreen");
}

#[test]
fn the_focus_fades_the_button_in_only_on_a_tile_that_showed_before() {
    let line = placed(Mark::Line);
    let focus = placed(Mark::Focus);
    let fades = |sent| {
        updates(sent, &focus, &LOOK, true)
            .iter()
            .any(|c| matches!(c, Command::Animate { id, .. } if id == "tx-s1"))
    };
    assert!(fades(Some(&line)));
    assert!(!fades(None));
}

#[test]
fn a_reshaped_focused_tile_moves_the_button() {
    let focus = placed(Mark::Focus);
    let mut wide = focus.clone();
    wide.frame = [600, 200];
    assert_eq!(
        visible(&updates(Some(&focus), &wide, &LOOK, true)),
        Some(true)
    );
}

#[test]
fn the_cross_turns_urgent_under_the_pointer_and_back() {
    let colors = |over| -> Vec<Option<[f64; 4]>> {
        hover("s1", &LOOK, over)
            .iter()
            .map(|c| match c {
                Command::Update { props, .. } => props.color,
                _ => None,
            })
            .collect()
    };
    assert_eq!(colors(true), [Some(rgba(LOOK.hot)); 2]);
    assert_eq!(colors(false), [Some(rgba(LOOK.cross)); 2]);
}

#[test]
fn the_button_is_found_by_its_id() {
    assert_eq!(window_of("txd-s7"), Some("s7"));
    assert_eq!(window_of(&button_of("s7")), None);
    assert_eq!(window_of(&disc_of("s7")), None);
}

/// The button and the grip kept their size in a large text size. They grow
/// into the window, beside the close button that a program draws there, and
/// stay off the bar and the window above.
#[test]
fn the_button_grows_and_stays_in_the_gap() {
    let corner = |zoom: f64| {
        let Command::Update { props, .. } =
            &resize(&placed(Mark::Focus), &Look { zoom, ..LOOK })[0]
        else {
            unreachable!()
        };
        let place = props.transform.unwrap();
        [place.apply(0.0, 0.0), place.apply(SIZE, SIZE)]
    };
    let width = f64::from(placed(Mark::Focus).frame[0]);
    let own = [(width - 36.0, -10.0), (width - 16.0, 10.0)];
    assert_eq!(corner(1.0), own);
    assert_eq!(corner(1.5), [(width - 62.0, -12.0), (width - 32.0, 18.0)]);
}

/// The target of the button of a window as the core has it: its rect.
fn target_of(placement: &Placement, zoom: f64) -> [f64; 4] {
    let look = Look { zoom, ..LOOK };
    let transform = nodes("s1", "g").into_iter().find_map(|c| match c {
        Command::Create { id, props, .. } if id == "txd-s1" => props.transform.zip(props.size),
        _ => None,
    });
    let (own, [w, h]) = transform.expect("the target");
    let (x, y) = own.translation_2d();
    let (left, top) = place(placement, look.zoom).translation_2d();
    [left + x * zoom, top + y * zoom, w * zoom, h * zoom]
}

/// The button lay on the upper edge of Save in a dialog of GTK: a click
/// closed it, no file was there, and the person believed that it was saved.
#[test]
fn the_targets_of_a_dialog_lie_above_it() {
    for (zoom, need) in [(1.0, 24), (1.25, 30), (1.5, 36)] {
        let dialog = Placement {
            room: Some(200),
            ..placed(Mark::Focus)
        };
        let [_, y, _, h] = target_of(&dialog, zoom);
        assert!(y + h <= 0.0, "{zoom}: {y} {h}");
        assert!(y >= -h - 0.01, "{zoom}: right above the edge");
        let look = Look { zoom, ..LOOK };
        let room = |room| Placement {
            room: Some(room),
            ..dialog.clone()
        };
        assert_eq!(
            visible(&updates(None, &room(need), &look, false)),
            Some(true)
        );
        let low = room(need - 1);
        assert_eq!(visible(&updates(None, &low, &look, false)), Some(false));
        assert_eq!(
            visible(&updates(Some(&dialog), &low, &look, false)),
            Some(false),
            "{zoom}: a drag under the bar hides them"
        );
        assert_eq!(
            visible(&resize(&low, &look)),
            Some(false),
            "{zoom}: the text grew"
        );
        assert_eq!(visible(&resize(&dialog, &look)), Some(true));
    }
}
