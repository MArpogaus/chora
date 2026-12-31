//! Unit tests of the close key and of the way out of a pane (co-75,
//! co-76), on the fake core of `tests_construct`.

use std::time::Instant;

use super::with_hint_bar;
use crate::view::Act;
use crate::{Construct, PANES};
use chora_kit::testing::{FakeCore, Log, focus_changed, has};
use chora_scene::{Command, NodeKind, PropsUpdate, ROOT};

use serde_json::Value;

/// A cube stepped into with the terminal pane `s1` of `with_hint_bar` at
/// home in front of it, and the window `s2` of the face manager `xp` on
/// the front face; `s2` has the keyboard when `focused`.
pub(super) fn in_a_face_beside_a_pane(tag: &str, focused: bool) -> (Construct, FakeCore, Log) {
    let (mut construct, core, lines) = with_hint_bar(tag);
    let host = construct.cube.as_mut().unwrap();
    assert!(host.act(Act::StepIn, Instant::now()), "the cube steps in");
    host.step = None;
    host.stand = 0.0;
    {
        let model = core.model();
        let mut model = model.lock().unwrap();
        for s in ["s1", "s2"] {
            model
                .scene
                .add_surface(s, chora_scene::SurfaceInfo::default());
        }
    }
    construct
        .rt
        .conn
        .apply(vec![Command::Attach {
            surface: "s1".into(),
            parent: PANES.into(),
        }])
        .unwrap();
    let mut xp = core.connect("xp");
    xp.apply(vec![
        Command::Create {
            id: "xp-desk-0".into(),
            kind: NodeKind::Group,
            parent: ROOT.into(),
            props: PropsUpdate::default(),
        },
        Command::Attach {
            surface: "s2".into(),
            parent: "xp-desk-0".into(),
        },
    ])
    .unwrap();
    drop(xp);
    if focused {
        core.model().lock().unwrap().scene.set_focused(Some("s2"));
        chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s2"))).unwrap();
    }
    lines.lock().unwrap().clear();
    (construct, core, lines)
}

/// The surfaces that the recorded requests asked to close.
pub(super) fn closed(lines: &Log) -> Vec<String> {
    (lines.lock().unwrap().iter())
        .filter(|line| line.starts_with("scene.apply "))
        .filter_map(|line| serde_json::from_str::<Value>(&line["scene.apply ".len()..]).ok())
        .flat_map(|params| params["commands"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| serde_json::from_value::<Command>(c).ok())
        .filter_map(|c| match c {
            Command::Close { surface } => Some(surface),
            _ => None,
        })
        .collect()
}

/// co-75 (rc 1, BLOCK): stepped into a face, with a terminal pane at home
/// in front of the cube and out of view, `Super+x` closes the face window
/// that the person sees focused, never the pane: the pane, its program
/// and its work stay (rpc1-1).
#[test]
fn super_x_in_a_face_closes_the_focused_face_window_and_keeps_the_pane() {
    let (mut construct, _core, lines) = in_a_face_beside_a_pane("close-face", true);
    chora_kit::actions::perform::Host::close(&mut construct).unwrap();
    assert_eq!(
        closed(&lines),
        vec!["s2".to_owned()],
        "Super+x closes the focused face window, not the pane s1"
    );
    assert_eq!(construct.panes.len(), 1, "the pane stays");
}

/// co-75: stepped into a face with no window focused there, `Super+x`
/// closes nothing: never a window out of view.
#[test]
fn super_x_in_a_face_without_a_focused_window_closes_nothing() {
    let (mut construct, _core, lines) = in_a_face_beside_a_pane("close-none", false);
    chora_kit::actions::perform::Host::close(&mut construct).unwrap();
    assert_eq!(
        closed(&lines),
        Vec::<String>::new(),
        "nothing out of view closes"
    );
    assert_eq!(construct.panes.len(), 1, "the pane stays");
}

/// Flown into a pane in the walk, with no cube, no hint bar shows over its
/// window, timed or resting (dm-1; it was the resting bar of co-76).
#[test]
fn a_pane_flown_into_in_the_walk_shows_no_hint_bar() {
    let (mut construct, core, _lines) = with_hint_bar("pane-rest");
    construct.cube = None;
    construct.fly_in(0).unwrap();
    assert!(construct.in_pane(), "the camera flies into the pane");
    construct.flown = crate::camera::take_flight(&mut construct.glide);
    assert!(construct.flown.is_some(), "the flight lands in the pane");
    construct.draw_hints().unwrap();
    construct.hints.until = None;
    construct.draw_hints().unwrap();
    let model = core.model();
    assert!(!has(&model, "construct-hint-keys"), "no chip over the pane");
    assert!(
        !has(&model, "construct-hint-step-back"),
        "no hint bar over the pane"
    );
}

/// rcc1-1 (review r1 of co-close, MAJOR): flown into a pane from a face,
/// with the cube still in use mode, `Super+x` closes that pane's window:
/// it fills the screen with the keyboard, so it is the one the person
/// sees focused.
#[test]
fn super_x_flown_into_a_pane_from_a_face_closes_that_pane() {
    let (mut construct, core, lines) = in_a_face_beside_a_pane("close-flown", false);
    construct.fly_in(0).unwrap();
    construct.flown = crate::camera::take_flight(&mut construct.glide);
    assert!(construct.in_pane(), "the camera is in the pane");
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s1"))).unwrap();
    lines.lock().unwrap().clear();
    chora_kit::actions::perform::Host::close(&mut construct).unwrap();
    assert_eq!(
        closed(&lines),
        vec!["s1".to_owned()],
        "Super+x closes the pane flown into"
    );
}

/// tests/gate-construct-close.sh: the pane has the keyboard from the start
/// of the flight, so a quick `Super+x` on the way there closes its window
/// too, and never the one under the pointer or ahead.
#[test]
fn super_x_on_the_way_into_a_pane_closes_that_pane() {
    let (mut construct, _core, lines) = in_a_face_beside_a_pane("close-flying", false);
    let mut other = crate::cube::tests_construct::terminal("other", [0.0, 900.0], [600.0, 400.0]);
    other.attached = true;
    construct.panes.push(other);
    construct.hovered = Some("s-other".into());
    construct.fly_in(0).unwrap();
    assert!(construct.flying_into(), "the camera is on its way");
    lines.lock().unwrap().clear();
    chora_kit::actions::perform::Host::close(&mut construct).unwrap();
    assert_eq!(closed(&lines), vec!["s1".to_owned()]);
}

/// Round 1 of the simulated users (12-24): the cube closed, its shadow
/// stayed on the floor, and the camera flew into the window that came back
/// from it, which then took the next key of the walk.
#[test]
fn a_window_of_a_closed_cube_comes_back_while_the_camera_stays() {
    let (mut construct, core, log) = in_a_face_beside_a_pane("close-returns", true);
    construct.cube.as_mut().unwrap().program = "xp".into();
    core.model().lock().unwrap().selects = true;
    construct.close_cube().unwrap();
    let floor = |line: &&String| line.contains("\"s1\":[");
    let lines = log.lock().unwrap().clone();
    let last = lines.iter().rfind(floor).expect("a new floor");
    let no_shadow = "\"s1\":[0.0,0.0,0.0,0.0]";
    assert!(last.contains(no_shadow), "only the pane has one: {last}");

    let claim = crate::update(
        crate::NAME,
        PropsUpdate {
            claim: Some(Some([0.0, 0.0, 1280.0, 800.0])),
            ..PropsUpdate::default()
        },
    );
    construct.rt.conn.apply(vec![claim]).unwrap();
    let mut xp = core.connect("xp");
    xp.apply(vec![Command::Remove {
        id: "s2".into(),
        to: Some(crate::NAME.into()),
    }])
    .unwrap();
    construct.window_detached("s2").unwrap();
    let pane = |p: &crate::Pane| p.window() == Some("s2");
    assert!(construct.panes.iter().any(pane), "it is a pane");
    assert!(!construct.flying_into() && !construct.in_pane());
    assert!(construct.returning.is_empty());
    let walk = format!(r#""focus_node":{{"node":"{}"}}"#, crate::LOOK);
    let told = log.lock().unwrap().join("\n");
    assert!(told.contains(&walk), "no window has the keyboard: {told}");
}

/// The steps of the user Marek (12-30) once more: the windows that made way
/// for the cube are home again and fill the view, and the window that the
/// closed cube leaves gets a pane beside them; it was only a row of the list.
#[test]
fn a_window_of_a_closed_cube_gets_a_pane_in_a_full_view() {
    let (mut construct, core, _log) = in_a_face_beside_a_pane("close-full", true);
    construct.cube.as_mut().unwrap().program = "xp".into();
    core.model().lock().unwrap().selects = true;
    construct.close_cube().unwrap();
    construct.pose = crate::Pose::default();
    for (name, at) in [
        ("a", [0.0, 2000.0]),
        ("b", [2250.0, 4000.0]),
        ("c", [-2250.0, 4000.0]),
    ] {
        let whole = [1280.0, 800.0];
        construct.panes.push(super::terminal(name, at, whole));
    }
    let size = [construct.lens.w, construct.lens.h];
    assert_eq!(construct.in_view(size, false), None, "the view is full");
    let mut xp = core.connect("xp");
    let gone = Command::Remove {
        id: "s2".into(),
        to: None,
    };
    xp.apply(vec![gone]).unwrap();
    construct.window_detached("s2").unwrap();
    let pane = |p: &crate::Pane| p.window() == Some("s2");
    assert!(construct.panes.iter().any(pane), "it is a pane");
}
