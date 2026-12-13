//! Unit tests of a turn key during a morph of the cylinder (sh-78), on
//! the fake core of `tests_construct`.

use std::time::Duration;

use super::open_two;
use crate::cube::shape::Spawn;

/// sh-78 (POLS): a turn key that a person presses while the cube grows
/// into the cylinder is not lost: it waits, and the turn runs when the
/// morph ends. Another key behind it is ignored, as behind a turn.
#[test]
fn a_turn_key_during_the_spawn_morph_runs_when_the_morph_ends() {
    let (mut construct, _core, _lines) = open_two("morph-turn");
    construct.spawn_geometry(&Spawn::cylinder()).unwrap();
    assert!(construct.cube_turns(), "the morph runs");
    assert!(
        construct.turn_cube(1, None, true).unwrap(),
        "the key of a person is taken during the morph"
    );
    let host = construct.cube.as_ref().unwrap();
    assert_eq!(host.front, 0, "it waits for the end of the morph");
    assert!(
        !construct.turn_cube(1, None, true).unwrap(),
        "only one turn waits behind the morph"
    );
    construct
        .step_morph(chora_kit::clock::now() + Duration::from_secs(5))
        .unwrap();
    let host = construct.cube.as_ref().unwrap();
    assert!(host.morph.is_none(), "the morph ended");
    assert_eq!(host.front, 1, "the waiting turn runs");
    assert!(host.turning(), "the cube turns to the next slot");
    construct.close_cube().unwrap();
}

/// A turn of the API (not asked for by a person) during a morph is
/// ignored, and leaves the cube able to turn after the morph.
#[test]
fn a_turn_of_the_api_during_the_morph_is_ignored_and_leaves_no_trace() {
    let (mut construct, _core, _lines) = open_two("morph-api");
    construct.spawn_geometry(&Spawn::cylinder()).unwrap();
    assert!(!construct.turn_cube(1, None, false).unwrap());
    construct
        .step_morph(chora_kit::clock::now() + Duration::from_secs(5))
        .unwrap();
    let host = construct.cube.as_ref().unwrap();
    assert_eq!((host.front, host.turning()), (0, false), "nothing waited");
    assert!(
        construct.turn_cube(1, None, false).unwrap(),
        "the turn after the morph is taken: the ignored one left no turning mark"
    );
    construct.close_cube().unwrap();
}

/// The cube turned to another face still lays on a cylinder: the demo
/// clicks a face, hops out and presses the cylinder key (act 37).
#[test]
fn a_turned_cube_still_lays_on_the_cylinder() {
    let (mut construct, _core, _lines) = open_two("turn-then-cylinder");
    construct.turn_cube(1, None, true).unwrap();
    construct
        .step_morph(chora_kit::clock::now() + Duration::from_secs(5))
        .unwrap();
    let answer = construct.spawn_geometry(&Spawn::cylinder());
    assert!(
        answer.is_ok(),
        "the cylinder refuses after a turn: {answer:?}"
    );
    construct.close_cube().unwrap();
}
