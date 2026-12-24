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

/// The film of 12-24, 181 s: the cube was ashes, and the bar still told
/// how to turn it, under a label that named its face. Both go as the
/// flames take the last face, and are back with the cube.
#[test]
fn a_burnt_cube_has_no_hints() {
    let (mut construct, core, _lines) = with_hint_bar("bar-burnt");
    chora_kit::clock::set(Some(0.0));
    construct.draw_hints().unwrap();
    let tells = |construct: &crate::Construct| {
        let cube = construct.hints.shown.as_ref().map(|(set, ..)| *set);
        let label = has(&core.model(), crate::hints::FACE_LABEL);
        (cube == Some(crate::hints::Set::Cube), label)
    };
    assert_eq!(tells(&construct), (true, true), "at first");
    let faces = |construct: &mut crate::Construct, opacity: f64, ms: f64| {
        for face in 0..4 {
            let to = serde_json::json!({"opacity": opacity});
            let face = crate::cube::face_id(face);
            construct.pane_requested(&face, &to).unwrap();
        }
        construct.draw_hints().unwrap();
        chora_kit::clock::set(Some(ms));
        construct.draw_hints().unwrap();
    };
    faces(&mut construct, 0.0, 2000.0);
    assert_eq!(tells(&construct), (false, false), "hints over ashes");
    faces(&mut construct, 1.0, 4000.0);
    assert_eq!(tells(&construct), (true, true), "the cube is back");
}

/// The review of 12-24: the open chat covered the end of the bar, which
/// stood in the middle of the screen. It stands in the free width.
#[test]
fn the_bar_keeps_clear_of_the_open_chat() {
    let (mut construct, core, _lines) = with_hint_bar("bar-chat");
    let mut spans = |rect: serde_json::Value| {
        let data = serde_json::json!({"open": rect.is_array(), "rect": rect});
        let event = chora_scene::Event::Emitted {
            event: "assistant.chat".into(),
            client: "assistant".into(),
            data,
        };
        chora_kit::runtime::Plugin::event(&mut construct, event).unwrap();
        let model = core.model();
        let model = model.lock().unwrap();
        let bar = model.scene.node(crate::hints::HINTS).unwrap();
        let x = bar.props.transform.apply(0.0, 0.0).0;
        let glass = format!("{}-edge", crate::hints::HINTS);
        [
            x,
            x + model.scene.node(&glass).unwrap().props.size.unwrap()[0],
        ]
    };
    let free = spans(serde_json::json!(null));
    let beside = spans(serde_json::json!([768, 32, 480, 656]));
    assert!(beside[1] < 768.0 && beside[0] > 0.0, "{beside:?}, {free:?}");
    assert_eq!(spans(serde_json::json!(null)), free);
}
