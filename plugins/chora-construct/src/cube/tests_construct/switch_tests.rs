//! Unit tests of Alt+Tab and of the letters typed on the way to a window,
//! on the fake core of `tests_construct`.

use chora_kit::{runtime::Plugin, testing::focus_changed};
use chora_scene::{Event, ipc::PressState};
use serde_json::json;

use super::{close_tests::in_a_face_beside_a_pane, cube_core, on_core, terminal};
use crate::{Construct, LOOK};

/// The room with three windows before the person, who used them in the
/// order of their names.
fn room(tag: &str) -> Construct {
    let (mut construct, _core, _lines) = on_core(tag, cube_core(json!([])));
    construct.settings.value.common.test_accept_injected_keys = true;
    for (name, x) in [("a", -700.0), ("b", 0.0), ("c", 700.0)] {
        let mut pane = terminal(name, [x, 2000.0], [600.0, 400.0]);
        pane.attached = true;
        construct.panes.push(pane);
        hears(&mut construct, &format!("s-{name}"));
    }
    construct.regrab().unwrap();
    construct
}

fn hears(construct: &mut Construct, surface: &str) {
    Plugin::event(construct, focus_changed(Some(surface))).unwrap();
}

fn chord(construct: &mut Construct, state: PressState) {
    let binding = "Alt+Tab".into();
    let event = Event::InputKey {
        binding,
        state,
        injected: false,
    };
    Plugin::event(construct, event).unwrap();
}

fn letter(construct: &mut Construct, key: &str) {
    let event = json!({"event": "node.key", "node": LOOK, "key": key, "code": 17,
        "state": "pressed", "modifiers": [], "text": key, "injected": false});
    Plugin::event(construct, serde_json::from_value(event).unwrap()).unwrap();
}

fn into(construct: &Construct) -> Option<String> {
    let glide = construct.glide.as_ref()?;
    glide.into.as_ref().map(|f| f.surface.clone())
}

/// A simulated user chose a window in the list and typed at once: the
/// first letters walked, which ended the flight, and the word was lost.
#[test]
fn a_letter_typed_on_the_way_to_a_window_does_not_end_the_flight() {
    let mut construct = room("typed-ahead");
    construct.fly_in(1).unwrap();
    for key in ["a", "s", "h", "Escape"] {
        letter(&mut construct, key);
    }
    assert_eq!(into(&construct).as_deref(), Some("s-b"));
    assert!(construct.stride.is_none(), "nobody walks");
}

/// The window gets the keyboard once the chords of the construct are held,
/// so that none reaches it, and before anything is drawn, so that it gets
/// what is typed right after the key.
#[test]
fn a_window_gets_the_keyboard_after_the_chords_and_before_the_drawing() {
    let (mut construct, _core, lines) = on_core("give-first", cube_core(json!([])));
    let mut pane = terminal("a", [0.0, 2000.0], [600.0, 400.0]);
    pane.attached = true;
    construct.panes.push(pane);
    lines.lock().unwrap().clear();
    construct.fly_in(0).unwrap();
    let lines = lines.lock().unwrap();
    let at = |what: &str| lines.iter().position(|l| l.contains(what)).expect(what);
    let give = at(r#""surface":"s-a""#);
    assert!(at("Alt+Escape") < give, "{lines:?}");
    assert_eq!(at("scene.apply"), give, "{lines:?}");
}

/// Alt+Tab in a window flies to the one before it, and with Alt held
/// further back; let go, the next one comes back.
#[test]
fn alt_tab_in_a_window_flies_to_the_window_before() {
    let mut construct = room("alt-tab");
    construct.fly_in(2).unwrap();
    chord(&mut construct, PressState::Pressed);
    assert_eq!(into(&construct).as_deref(), Some("s-b"));
    chord(&mut construct, PressState::Pressed);
    assert_eq!(into(&construct).as_deref(), Some("s-a"));
    chord(&mut construct, PressState::Released);
    chord(&mut construct, PressState::Pressed);
    assert_eq!(into(&construct).as_deref(), Some("s-c"));
}

/// The person stands in the room and types into a window that they see:
/// Alt+Tab gives the keyboard to the one before, and nobody moves.
#[test]
fn alt_tab_from_the_room_gives_the_keyboard_to_a_window_in_sight() {
    let mut construct = room("alt-tab-room");
    assert_eq!(construct.window_in_use().as_deref(), Some("s-c"));
    chord(&mut construct, PressState::Pressed);
    assert!(construct.glide.is_none(), "the camera stays");
    hears(&mut construct, "s-b");
    chord(&mut construct, PressState::Released);
    chord(&mut construct, PressState::Pressed);
    hears(&mut construct, "s-c");
    assert_eq!(construct.window_in_use().as_deref(), Some("s-c"));
}

/// The list marks the window before the last one.
#[test]
fn the_list_marks_the_window_before() {
    let mut construct = room("list-before");
    construct.open_list().unwrap();
    assert_eq!(construct.list.as_ref().unwrap().sel, 1);
}

/// In a face the key is for the switcher of its window manager.
#[test]
fn alt_tab_in_a_face_asks_its_window_manager() {
    let (mut construct, _core, lines) = in_a_face_beside_a_pane("alt-tab-face", false);
    construct.regrab().unwrap();
    chord(&mut construct, PressState::Pressed);
    chord(&mut construct, PressState::Released);
    let lines = lines.lock().unwrap().join("\n");
    let asked = |step: &str| lines.contains(&format!(r#""params":{{"step":"{step}"}}"#));
    assert!(asked("next") && asked("choose"), "{lines}");
}
