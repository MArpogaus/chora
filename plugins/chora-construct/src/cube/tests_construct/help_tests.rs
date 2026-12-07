//! Unit tests of the key list that the camera leaves a pane for (sh-77),
//! on the fake core of `tests_construct`.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use chora_kit::{
    actions::System,
    modes::Act,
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
/// its window to the walk, and the pane is behind the face that the camera
/// stands in front of; the window cannot hold the keyboard there, but the
/// cube stood back names the way into a face for it (rpc2-2).
#[test]
fn the_window_of_a_pane_is_kept_through_the_key_list_for_the_step_back() {
    let (mut construct, _core) = in_the_pane("help-pane-back");
    construct.grabbed_key(&System::Keys).unwrap();
    assert!(construct.help, "the key list shows");
    construct.glide = None;
    construct.pose = crate::space::Pose::default();
    construct.panes[0].at = [0.0, 5000.0];
    assert!(
        !construct.in_sight(&construct.panes[0]),
        "the face covers it"
    );
    construct.toggle_help().unwrap();
    assert!(!construct.help);
    construct
        .mode_act(Act::StepBack, crate::modes::By::Person)
        .unwrap();
    assert_eq!(
        construct.put_window().as_deref(),
        Some("s1"),
        "the way into a face names the window of the pane"
    );
    assert!(construct.pane_to_face().is_some());
}
