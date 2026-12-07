//! Unit tests of the key list that the camera leaves a pane for (sh-77),
//! on the fake core of `tests_construct`.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use chora_kit::{
    actions::System,
    testing::{FakeCore, focus_changed},
};
use serde_json::json;

use super::close_tests::in_a_face_beside_a_pane;
use crate::Construct;

/// The core that the real one is: a node that takes the keyboard (the walk
/// takes it at the step out of a pane) ends the focus of the surface.
fn keyboard_leaves_with_the_node(core: &FakeCore) {
    let taken = Arc::new(AtomicBool::new(false));
    let seen = taken.clone();
    let _ = core.record(move |method, params| {
        if method == "scene.apply" && params.to_string().contains("focus_node") {
            seen.store(true, Ordering::SeqCst);
        }
        None
    });
    core.respond(move |method, params| {
        let asked = method == "scene.query" && params["filter"]["focused"].as_bool() == Some(true);
        (asked && taken.load(Ordering::SeqCst)).then(|| json!([]))
    });
}

/// In a pane with the keyboard, the camera of a cube in use mode.
fn in_the_pane(tag: &str) -> (Construct, FakeCore) {
    let (mut construct, core, _lines) = in_a_face_beside_a_pane(tag, false);
    keyboard_leaves_with_the_node(&core);
    construct.fly_in(0).unwrap();
    construct.flown = crate::camera::take_flight(&mut construct.glide);
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s1"))).unwrap();
    (construct, core)
}

/// sh-77b: the key list steps out of a pane, which takes the keyboard from
/// its window to the walk; the window gets it back when the list closes, so
/// that the cube stood back names the way into a face for it (rpc2-2).
#[test]
fn the_window_of_a_pane_gets_the_keyboard_back_when_the_key_list_closes() {
    let (mut construct, core) = in_the_pane("help-pane-back");
    construct.grabbed_key(&System::Keys).unwrap();
    assert!(construct.help, "the key list shows");
    construct.glide = None;
    construct.pose = crate::space::Pose::default();
    construct.toggle_help().unwrap();
    assert!(!construct.help);
    let last = core.model().lock().unwrap().focuses.last().cloned();
    assert_eq!(
        last,
        Some(Some("s1".into())),
        "the window of the pane has the keyboard again"
    );
}
