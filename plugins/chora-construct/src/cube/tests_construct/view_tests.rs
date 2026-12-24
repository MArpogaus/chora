//! The view that the construct tells the HUD host: a host that comes up
//! after the person stepped into a face learns it from `assistant.ready`
//! (do-4).

use super::close_tests::in_a_face_beside_a_pane;
use chora_scene::Event;

use serde_json::{Value, json};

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

/// Owner 12-23: the capsule of the space hung over the tiling desktop that
/// filled the screen, half on its bar and half on a window. In the pane of
/// a window manager the HUD wears the look of that manager, as in a face of
/// the cube, from the arrival of the camera until it leaves.
#[test]
fn a_manager_pane_that_fills_the_screen_names_its_look() {
    let (mut construct, core, _) = super::with_hint_bar("view-pane");
    construct.panes.push(crate::Pane {
        name: "tiling".into(),
        source: "VIRTUAL-9".into(),
        content: crate::Content::Manager {
            manager: "tiling".into(),
        },
        at: [0.0, 900.0],
        yaw: 0.0,
        size: [1280.0, 720.0],
        taken: false,
        attached: false,
        placed: false,
    });
    let mut told = |flown: Option<&str>| {
        construct.flown = flown.map(|surface| crate::Flown {
            surface: surface.into(),
            back: crate::space::Pose::default(),
            attached: false,
            plugin: None,
        });
        construct.draw_hints().unwrap();
        let last = views(&core).pop().expect("a view");
        (last["data"]["pane"].clone(), last["data"]["face"].clone())
    };
    assert_eq!(told(Some("VIRTUAL-9")), (json!(true), json!("tiling")));
    assert_eq!(told(None), (json!(false), json!("")), "back in the space");
    assert_eq!(told(Some("s1")), (json!(true), json!("")), "a program");
}

/// The film of 12-24, 140.0 s: the paperclip of xp hung over the space until
/// the flight out of the face was over. The HUD host hears of the step as it
/// begins, and of the face as the camera arrives in it.
#[test]
fn a_step_out_of_a_face_is_told_as_it_begins() {
    use chora_kit::modes::Act;
    let (mut construct, core, _) = in_a_face_beside_a_pane("view-step", false);
    construct.cube.as_mut().unwrap().program = crate::config::cube_manager();
    let mut told = |act: Option<Act>| {
        let host = construct.cube.as_mut().unwrap();
        match act {
            Some(act) => assert!(host.act(act, std::time::Instant::now()), "{act:?}"),
            None => host.step = None,
        }
        construct.draw_hints().unwrap();
        let last = views(&core).pop().expect("a view");
        last["data"]["face"].as_str().unwrap_or_default().to_owned()
    };
    let face = told(None);
    assert!(!face.is_empty(), "in the face");
    assert_eq!(told(Some(Act::StepBack)), "", "the flight out begins");
    assert_eq!(told(None), "", "in the space");
    assert_eq!(told(Some(Act::StepIn)), "", "the flight in begins");
    assert_eq!(told(None), face, "in the face again");
}
