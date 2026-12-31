//! Unit tests of the zoom of a sheet.

use super::*;
use chora_scene::{NodeKind, PropsUpdate};

#[test]
fn a_sheet_takes_the_largest_zoom_that_fits_and_never_shrinks() {
    let laptop = [1366.0, 768.0];
    assert_eq!(fitting(1.25, [500.0, 500.0], laptop), 1.25);
    assert_eq!(fitting(1.5, [500.0, 640.0], laptop), 1.2);
    assert_eq!(fitting(1.5, [1000.0, 900.0], laptop), 1.0);
    assert_eq!(fitting(1.0, [10.0, 10.0], laptop), 1.0);
    let found = largest(1.5, |zoom| 640.0 * zoom <= laptop[1]);
    assert!((found - 1.2).abs() < 1e-9, "{found}");
    assert_eq!(largest(1.5, |_| false), 1.0);
    assert_eq!(largest(1.0, |_| unreachable!()), 1.0);
}

#[test]
fn a_group_grows_with_its_place_and_at_1_nothing_changes() {
    let create = |id: &str| Command::Create {
        id: id.into(),
        kind: NodeKind::Group,
        parent: "screen:X".into(),
        props: PropsUpdate::at([10.0, 20.0]),
    };
    let before = [create("card"), create("other")];
    let mut commands = before.clone();
    enlarge(&mut commands, "card", 1.0);
    assert_eq!(commands, before);
    enlarge(&mut commands, "card", 1.5);
    assert_eq!(commands[1], before[1]);
    let Command::Create { props, .. } = &commands[0] else {
        unreachable!()
    };
    assert_eq!(props.transform.unwrap().apply(2.0, 2.0), (18.0, 33.0));
}

#[test]
fn an_output_has_less_room_for_what_shows_larger() {
    let output: OutputInfo = serde_json::from_value(serde_json::json!({
        "name": "X", "position": [1920, 0], "size": [1366, 768], "scale": 1.0, "camera": {},
        "work_area": [1920, 45, 1366, 723], "default_work_area": [1920, 0, 1366, 768]
    }))
    .unwrap();
    assert_eq!(within(&output, 1.0), output);
    let within = within(&output, 1.5);
    assert_eq!((within.size, within.scale), ([910, 512], 1.5));
    assert_eq!(within.position, output.position);
    assert_eq!(within.work_area, [1920, 30, 910, 482]);
}

#[test]
fn a_move_of_a_grown_group_lands_in_the_same_units() {
    let update = |props| Command::Update {
        id: "card".into(),
        props,
    };
    let clear = PropsUpdate {
        opacity: Some(0.5),
        ..PropsUpdate::default()
    };
    let mut commands = [update(PropsUpdate::at([10.0, 20.0])), update(clear.clone())];
    enlarge(&mut commands, "card", 1.5);
    let Command::Update { props, .. } = &commands[0] else {
        unreachable!()
    };
    assert_eq!(props.transform.unwrap().apply(0.0, 0.0), (15.0, 30.0));
    assert_eq!(commands[1], update(clear), "a fade moves nothing");
    assert_eq!(pixels([10, 20, 3, 5], 1.5), [15, 30, 5, 8]);
}

/// A group on a second output stood at its place times the zoom.
#[test]
fn a_group_grows_at_a_place_in_pixels() {
    assert_eq!(at([-1366.0, 10.0], 1.5).apply(1000.0, 20.0), (134.0, 40.0));
    let covered = around([1366, 0, 1366, 768], 1.25);
    assert_eq!(covered, [1092, 0, 1094, 615], "to the last pixel");
}

/// The point under the pointer stays, and the box stays on the output.
#[test]
fn a_box_grows_around_the_pointer_and_stays_on_the_output() {
    let sizes = [[400.0, 300.0], [1000.0, 700.0]];
    let grown = held([200.0, 100.0], [1.0, 1.5], [300.0, 200.0], sizes);
    assert_eq!(grown, [150.0, 50.0]);
    let back = held(grown, [1.5, 1.0], [300.0, 200.0], sizes);
    assert_eq!(back, [200.0, 100.0]);
    let low = held([500.0, 390.0], [1.0, 1.5], [510.0, 400.0], sizes);
    assert_eq!(low, [400.0, 250.0], "it ends with the output");
    let high = held([0.0, 10.0], [1.0, 1.5], [390.0, 290.0], sizes);
    assert_eq!(high, [0.0, 0.0], "it starts with the output");
}

#[test]
fn a_pointer_rests_until_it_moves() {
    assert!(!rests(None, [0.0; 2]));
    assert!(rests(Some([10.0, 10.0]), [12.0, 9.0]));
    assert!(!rests(Some([10.0, 10.0]), [15.0, 10.0]));
}
