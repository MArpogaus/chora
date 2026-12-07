//! Unit tests of the hint bar that stays or goes with the cube (sh-77a),
//! on the fake core of `tests_construct`.

use chora_kit::testing::has;

use super::with_hint_bar;

/// sh-77a: the cube closes while its hint bar shows: the chips went with
/// the mode nodes, so the bar that the next draw takes away is not held up
/// by the words of chips that no longer exist, and no bar stays over a pane
/// or a face (dm-1).
#[test]
fn the_hint_bar_of_a_cube_goes_when_the_cube_closes() {
    let (mut construct, core, _lines) = with_hint_bar("bar-closes");
    construct.draw_hints().unwrap();
    assert!(
        has(&core.model(), "construct-hint-keys"),
        "the cube stood back shows its hint bar"
    );
    construct.close_cube().unwrap();
    construct.draw_hints().unwrap();
    assert!(
        !has(&core.model(), "construct-hint-keys"),
        "no hint bar stays after the cube closed"
    );
}
