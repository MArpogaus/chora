//! The view that the construct tells the HUD host: a host that comes up
//! after the person stepped into a face learns it from `assistant.ready`
//! (do-4).

use chora_scene::Event;
use serde_json::{Value, json};

use super::close_tests::in_a_face_beside_a_pane;

fn views(core: &chora_kit::testing::FakeCore) -> Vec<Value> {
    let model = core.model();
    let model = model.lock().unwrap();
    (model.emits.iter())
        .filter(|e| e["event"] == "construct.view")
        .cloned()
        .collect()
}

/// A HUD host that starts while the camera stands in a face is told the
/// face at once, not at the next change: its `assistant.ready` asks.
#[test]
fn a_host_that_comes_up_in_a_face_is_told_the_face() {
    let (mut construct, core, _) = in_a_face_beside_a_pane("view-face", false);
    construct.cube.as_mut().unwrap().program = crate::config::cube_manager();
    let before = views(&core).len();
    let ready = Event::Emitted {
        event: "assistant.ready".into(),
        client: "assistant".into(),
        data: json!({}),
    };
    chora_kit::runtime::Plugin::event(&mut construct, ready).unwrap();
    let told = views(&core);
    assert!(
        told.len() > before,
        "no construct.view after assistant.ready"
    );
    let last = told.last().unwrap();
    assert!(
        last["data"]["face"].as_str().is_some_and(|f| !f.is_empty()),
        "{last}"
    );
    assert_eq!(last["data"]["pane"], false, "{last}");
}
