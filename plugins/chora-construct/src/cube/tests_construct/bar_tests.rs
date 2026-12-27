//! Unit tests of the hint bar that stays or goes with the cube (sh-77a),
//! on the fake core of `tests_construct`.

use crate::view::Act;
use chora_kit::testing::{focus_changed, has};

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

/// Kim, 12-25: while the keys went to the chat, the bar still said
/// `Return: Step in`. It names only the keys that work then.
#[test]
fn the_bar_drops_the_keys_that_type_into_the_chat() {
    let (mut construct, core, _lines) = with_hint_bar("bar-chat-keys");
    let told = |construct: &mut crate::Construct, on: bool| {
        let event = chora_scene::Event::Emitted {
            event: "assistant.chat.keyboard".into(),
            client: "assistant".into(),
            data: serde_json::json!({"on": on}),
        };
        chora_kit::runtime::Plugin::event(construct, event).unwrap();
        let shown = construct.hints.kept.as_ref().expect("the bar of the cube");
        let items = shown.iter().filter(|item| !item.keys.is_empty());
        items
            .map(|item| item.keys.join("+"))
            .collect::<Vec<String>>()
    };
    let walking = told(&mut construct, false);
    assert!(walking.contains(&"Enter".to_owned()), "{walking:?}");
    let typing = told(&mut construct, true);
    assert_eq!(typing, ["Ctrl+Alt+←", "Ctrl+Alt+→", "Click"]);
    let words = |core: &chora_kit::testing::FakeCore| {
        let model = core.model();
        let model = model.lock().unwrap();
        let word = crate::modes::chip_node(chora_kit::words::Word::StepIn);
        let node = model.scene.node(&format!("{word}-text")).unwrap();
        node.props.visible
    };
    assert!(!words(&core), "its word went with the hint");
    assert_eq!(told(&mut construct, false), walking);
    assert!(words(&core), "and came back with it");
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

/// The walk gets the keyboard back from the chat while the cube stands in
/// the room, and in a face too when nobody has it there, for Escape and the
/// keys of the look; a window of the face, or a node of its manager as the
/// desktop icons, keeps it.
#[test]
fn the_walk_has_the_keys_again_when_the_chat_closes_at_a_cube() {
    let (mut construct, _core, lines) = with_hint_bar("chat-keys-back");
    construct.active = true;
    let node = |owner: Option<&str>| chora_scene::Event::FocusNode {
        node: owner.map(|name| format!("{name}-keys")),
        owner: owner.map(String::from),
    };
    let mut walks = |act: Act, window: Option<&str>, owner: Option<&str>| {
        let _ = construct.cube.as_mut().unwrap().view.act(act);
        for event in [focus_changed(window), node(owner)] {
            chora_kit::runtime::Plugin::event(&mut construct, event).unwrap();
        }
        lines.lock().unwrap().clear();
        let event = chora_scene::Event::Emitted {
            event: "assistant.chat".into(),
            client: "assistant".into(),
            data: serde_json::json!({"open": false, "rect": null}),
        };
        chora_kit::runtime::Plugin::event(&mut construct, event).unwrap();
        let look = |line: &String| line.contains("focus_node") && line.contains(crate::LOOK);
        lines.lock().unwrap().iter().any(look)
    };
    assert!(walks(Act::StepBack, None, None), "the cube stands back");
    assert!(walks(Act::StepIn, None, None), "nobody has it in the face");
    assert!(!walks(Act::StepIn, Some("s2"), None), "a window has it");
    assert!(!walks(Act::StepIn, None, Some("xp")), "the desktop has it");
}

/// Round 2 of the simulated users (12-25): the open chat covered the end
/// of the start card. The card stands in the middle of the free width.
#[test]
fn the_start_card_keeps_clear_of_the_open_chat() {
    let (mut construct, core, _lines) = with_hint_bar("start-chat");
    construct.cube = None;
    construct.panes.clear();
    construct.draw_hints().unwrap();
    let mut left = |rect: serde_json::Value| {
        let event = chora_scene::Event::Emitted {
            event: "assistant.chat".into(),
            client: "assistant".into(),
            data: serde_json::json!({"open": rect.is_array(), "rect": rect}),
        };
        chora_kit::runtime::Plugin::event(&mut construct, event).unwrap();
        let model = core.model();
        let model = model.lock().unwrap();
        let card = model.scene.node(crate::start::START).unwrap();
        card.props.transform.apply(0.0, 0.0).0
    };
    let free = left(serde_json::json!(null));
    let beside = left(serde_json::json!([768, 32, 480, 656]));
    assert!(
        beside >= 0.0 && beside + crate::start::WIDTH <= 768.0,
        "{beside}"
    );
    assert!((left(serde_json::json!(null)) - free).abs() < 0.5);
}
