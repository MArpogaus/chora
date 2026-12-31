//! Unit tests of the keyboard that nobody has, in a face and beside one,
//! on the fake core of `tests_construct`.

use super::{Log, close_tests::in_a_face_beside_a_pane, drop_tests::called};
use crate::{Construct, LOOK};
use chora_kit::{
    runtime::Plugin as _,
    testing::{FakeCore, focus_changed},
};
use chora_scene::{Command, Event, NodeKind, PropsUpdate, ROOT};
use serde_json::json;

/// In a face, with the core that knows who has the keyboard.
fn in_a_face(tag: &str) -> (Construct, FakeCore, Log) {
    let (mut construct, core, lines) = in_a_face_beside_a_pane(tag, false);
    let host = construct.cube.as_mut().unwrap();
    host.health.fill(crate::faces::Health::Up);
    (construct, core.selecting(), lines)
}

/// Whether the construct asked the look of the face to take the keyboard,
/// for no window by name.
fn the_look_was_asked(lines: &Log) -> bool {
    (called(lines).into_iter()).any(|(m, p)| m == "activate" && p["params"] == json!({}))
}

/// A person closed the key list, which gave a window of the space the
/// keyboard, and clicked on the face: what they typed there went into the
/// window behind it.
#[test]
fn a_step_into_a_face_takes_the_keyboard_from_a_window_of_the_space() {
    let (mut construct, core, lines) = in_a_face("keys-behind");
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    construct.event(focus_changed(Some("s1"))).unwrap();
    construct.cube.as_mut().unwrap().owes_keys = true;
    construct.keys_to_the_face().unwrap();
    assert!(the_look_was_asked(&lines), "{:?}", called(&lines));
}

/// The window that had the keyboard before the step back closed meanwhile:
/// the look of the face refuses it, and gets the keyboard itself.
#[test]
fn a_closed_window_leaves_the_keyboard_to_the_look_of_the_face() {
    let (mut construct, core, lines) = in_a_face("keys-dead");
    let gone = Some("s9".to_owned());
    construct.cube.as_mut().unwrap().note_focus(gone);
    core.refuse_next("methods.call");
    construct.give_the_keyboard_back();
    assert!(!the_look_was_asked(&lines));
    construct.keys_to_the_face().unwrap();
    assert!(the_look_was_asked(&lines), "{:?}", called(&lines));
}

/// A window of the space ended with the keyboard while the person was in a
/// face: xp had never had it and did nothing, and nobody got the keys. A
/// window of xp has a look that takes them.
#[test]
fn a_window_of_the_space_leaves_the_keyboard_to_the_face() {
    for (window, asks) in [("s1", true), ("s2", false)] {
        let (mut construct, core, lines) = in_a_face(&format!("keys-end-{window}"));
        core.model().lock().unwrap().scene.set_focused(Some(window));
        construct.event(focus_changed(Some(window))).unwrap();
        core.model().lock().unwrap().scene.set_focused(None);
        construct.event(focus_changed(None)).unwrap();
        let surface = window.to_owned();
        construct
            .event(Event::SurfaceDestroyed { surface })
            .unwrap();
        construct.keys_to_the_face().unwrap();
        assert_eq!(the_look_was_asked(&lines), asks, "{window}");
    }
}

/// The xp of a cube ended with the keyboard, or took it for its desktop as
/// the cube closed: the person stands in the space and walks.
#[test]
fn the_walk_has_the_keyboard_of_a_face_that_ended() {
    let (mut construct, core, _lines) = in_a_face("keys-face-gone");
    let holder = |core: &FakeCore| {
        let model = core.model();
        let model = model.lock().unwrap();
        model.scene.focused_node().map(str::to_owned)
    };
    let look = Command::Create {
        id: LOOK.into(),
        kind: NodeKind::Rect,
        parent: ROOT.into(),
        props: PropsUpdate::default(),
    };
    construct.rt.conn.apply(vec![look]).unwrap();
    core.model().lock().unwrap().scene.unfocus_node();
    let name = construct.face_manager();
    let other = "menu-7".to_owned();
    construct
        .event(Event::ClientDisconnected { name: other })
        .unwrap();
    assert_eq!(holder(&core), None, "another client");
    construct.event(Event::ClientDisconnected { name }).unwrap();
    assert!(construct.cube.is_none());
    assert_eq!(holder(&core).as_deref(), Some(LOOK));
}
