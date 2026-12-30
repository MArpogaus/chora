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
}

#[test]
fn a_group_grows_from_its_place_and_at_1_nothing_changes() {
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
    assert_eq!(props.transform.unwrap().apply(2.0, 2.0), (13.0, 23.0));
}
