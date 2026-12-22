//! Unit tests of where the keyboard goes when the window of a pane goes
//! to the face manager while the cube stands back (co-drop r1, rcr5-1,
//! rcr5-2), on the fake core of `tests_construct`: a drop onto the face at
//! the front ends as the give key does (`put_in_face`), the person steps
//! in and the window has the keyboard; a drop onto another face, or a
//! window that the face manager could not place, leaves the keyboard with
//! the construct, so no key goes into a window the person cannot see.

use super::{host_of, with_hint_bar};
use crate::{Construct, LOOK, Moving, PANES};
use chora_kit::{
    modes::Mode,
    testing::{FakeCore, Log},
};
use chora_scene::{Command, NodeKind, PropsUpdate, ROOT};

use serde_json::{Value, json};

/// The cube of `with_hint_bar` stood back, its face manager `xp`, with
/// the look node of the construct, and the window `s1` of the pane
/// `foot` in the scene and in the hand of a drag: xp claims the outputs of the two faces, `VIRTUAL-1` (the front)
/// and `VIRTUAL-2`, side by side.
fn dragging_stood_back(tag: &str) -> (Construct, FakeCore, Log) {
    dragging_stood_back_on(tag, 2)
}

/// As [`dragging_stood_back`] with `faces` faces and outputs.
fn dragging_stood_back_on(tag: &str, faces: usize) -> (Construct, FakeCore, Log) {
    let (mut construct, core, lines) = with_hint_bar(tag);
    if faces != 2 {
        let mut host = host_of(faces);
        assert!(host.act(chora_kit::modes::Act::StepBack, std::time::Instant::now()));
        host.stand = 1.0;
        host.step = None;
        construct.cube = Some(host);
    }
    construct.cube.as_mut().unwrap().program = "xp".into();
    lists_window_move(&core);
    let output = |name: &str, x: i32| {
        json!({"name": name, "position": [x, 0], "size": [1280, 800], "scale": 1.0,
            "camera": chora_scene::Transform::IDENTITY, "work_area": [0, 0, 1280, 800],
            "default_work_area": [0, 0, 0, 0], "virtual": true, "owner": crate::NAME})
    };
    let outputs: Vec<Value> = (0..faces)
        .map(|i| {
            output(
                &format!("VIRTUAL-{}", i + 1),
                2000 * i32::try_from(i).unwrap(),
            )
        })
        .collect();
    core.outputs(Value::Array(outputs));
    (core.model().lock().unwrap().scene).add_surface("s1", chora_scene::SurfaceInfo::default());
    let look = Command::Create {
        id: LOOK.into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate::default(),
    };
    let attach = Command::Attach {
        surface: "s1".into(),
        parent: PANES.into(),
    };
    construct.rt.conn.apply(vec![look, attach]).unwrap();
    construct.book.keep("s1");
    let mut xp = core.connect("xp");
    let desk = |i: usize, x: f64| Command::Create {
        id: format!("xp-desk-{i}"),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            claim: Some(Some([x, 0.0, 1280.0, 800.0])),
            ..PropsUpdate::default()
        },
    };
    let desks = (0..faces)
        .map(|i| desk(i, 2000.0 * f64::from(u16::try_from(i).unwrap())))
        .collect();
    xp.apply(desks).unwrap();
    drop(xp);
    construct.moving = Some(Moving::starting("foot", [0.0; 2], [-200.0, 700.0], 0.0));
    lines.lock().unwrap().clear();
    (construct, core, lines)
}

/// xp lists `window.move` among its methods, as the core does for a
/// manager that runs.
fn lists_window_move(core: &FakeCore) {
    core.model().lock().unwrap().selects = true;
    core.respond(|method, _| {
        (method == "methods.list").then(|| json!([{"name": "window.move", "client": "xp"}]))
    });
}

/// The methods that the construct called on other clients, by
/// `methods.call`, with their parameters.
fn called(lines: &Log) -> Vec<(String, Value)> {
    (lines.lock().unwrap().iter())
        .filter_map(|line| line.strip_prefix("methods.call "))
        .filter_map(|params| serde_json::from_str::<Value>(params).ok())
        .map(|p| (p["method"].as_str().unwrap_or_default().to_owned(), p))
        .collect()
}

/// Whether the construct asked the face manager to give `surface` the
/// keyboard.
fn activated(lines: &Log, surface: &str) -> bool {
    called(lines)
        .iter()
        .any(|(m, p)| m == "activate" && p["params"]["surface"] == surface)
}

fn mode(construct: &Construct) -> Mode {
    construct.cube.as_ref().unwrap().view().mode()
}

/// The construct's own node has the keyboard, and no surface: a key goes
/// to the cube stood back.
fn keys_with_the_construct(core: &FakeCore) -> bool {
    let model = core.model();
    let model = model.lock().unwrap();
    model.scene.focused_node() == Some(LOOK) && model.scene.focused_surface().is_none()
}

/// rcr5-2 (front): stood back, a drop of the pane onto the face at the
/// front puts the window there as the give key does: the person steps in
/// and the face manager gives the window the keyboard, so the bar's keys
/// work and the told `Return Step in` types into no window stood back.
#[test]
fn a_drop_onto_the_front_face_stood_back_steps_in_with_the_window() {
    let (mut construct, _core, lines) = dragging_stood_back("drop-front");
    assert_eq!(mode(&construct), Mode::Navigate, "the cube stands back");
    let went = construct
        .drop_on_a_face("VIRTUAL-1", [640.0, 400.0])
        .unwrap();
    assert!(went, "the window goes to xp");
    let moved = called(&lines);
    assert!(
        moved.iter().any(|(m, p)| m == "window.move"
            && p["client"] == "xp"
            && p["params"]["output"] == "VIRTUAL-1"),
        "xp is asked to place it on the front face: {moved:?}"
    );
    assert_eq!(
        mode(&construct),
        Mode::Use,
        "the person steps into the face"
    );
    assert!(
        activated(&lines, "s1"),
        "the window has the keyboard in the face: {:?}",
        called(&lines)
    );
}

/// rcr5-2 (another face): stood back, a drop onto a face that is not at
/// the front gives the window to xp there, and the keyboard stays with
/// the construct: the cube stands back, no window that the person does
/// not see gets a key, and the window is not noted for the step in.
#[test]
fn a_drop_onto_another_face_stood_back_keeps_the_keyboard() {
    let (mut construct, core, lines) = dragging_stood_back("drop-side");
    let went = construct
        .drop_on_a_face("VIRTUAL-2", [640.0, 400.0])
        .unwrap();
    assert!(went, "the window goes to xp");
    assert_eq!(
        mode(&construct),
        Mode::Navigate,
        "the cube stays stood back"
    );
    assert!(
        !activated(&lines, "s1"),
        "the window on the side gets no keys"
    );
    assert!(
        keys_with_the_construct(&core),
        "the construct takes the keyboard back"
    );
    let noted = construct.cube.as_ref().unwrap().noted_focus();
    assert_ne!(noted.as_deref(), Some("s1"), "the step in gives it no keys");
}

/// The notices that the construct showed, by their summary.
fn told(lines: &Log) -> Vec<String> {
    called(lines)
        .into_iter()
        .filter(|(m, _)| m == chora_kit::notice::SHOW)
        .filter_map(|(_, p)| p["params"]["summary"].as_str().map(String::from))
        .collect()
}

/// rcr5-1 (drop): when xp cannot place the window on the face of the
/// drop, it is on an output that xp chose, maybe one the person does not
/// see: the construct tells it, stays stood back and keeps the keyboard.
#[test]
fn a_drop_that_xp_cannot_place_is_told_and_stays_stood_back() {
    let (mut construct, core, lines) = dragging_stood_back("drop-unplaced");
    core.refuse_next("methods.call");
    let went = construct
        .drop_on_a_face("VIRTUAL-1", [640.0, 400.0])
        .unwrap();
    assert!(went, "the window went to xp all the same");
    assert_eq!(
        called(&lines).first().map(|(m, _)| m.clone()).as_deref(),
        Some("window.move"),
        "the refused call is the place"
    );
    assert_eq!(
        mode(&construct),
        Mode::Navigate,
        "the cube stays stood back"
    );
    assert!(!activated(&lines, "s1"), "the window gets no keys");
    assert!(
        keys_with_the_construct(&core),
        "the construct keeps the keyboard"
    );
    assert_eq!(
        told(&lines).len(),
        1,
        "the person is told: {:?}",
        told(&lines)
    );
}

/// rcr5-1 (give key): the same for the give key of the face manager
/// stood back (`put_in_face`, co-79).
#[test]
fn a_put_that_xp_cannot_place_is_told_and_stays_stood_back() {
    let (mut construct, core, lines) = dragging_stood_back("put-unplaced");
    construct.moving = None;
    core.refuse_next("methods.call");
    construct.put_in_face("s1", "xp").unwrap();
    assert_eq!(
        called(&lines).first().map(|(m, _)| m.clone()).as_deref(),
        Some("window.move"),
        "the refused call is the place"
    );
    assert_eq!(
        mode(&construct),
        Mode::Navigate,
        "the cube stays stood back"
    );
    assert!(!activated(&lines, "s1"), "the window gets no keys");
    assert!(
        keys_with_the_construct(&core),
        "the construct keeps the keyboard"
    );
    assert_eq!(
        told(&lines).len(),
        1,
        "the person is told: {:?}",
        told(&lines)
    );
}

/// co-79 stays: a put that xp places steps in, and the window has the
/// keyboard there.
#[test]
fn a_put_that_xp_places_steps_in_with_the_window() {
    let (mut construct, _core, lines) = dragging_stood_back("put-placed");
    construct.moving = None;
    construct.put_in_face("s1", "xp").unwrap();
    assert_eq!(
        mode(&construct),
        Mode::Use,
        "the person steps into the face"
    );
    assert!(activated(&lines, "s1"), "the window has the keyboard");
    assert!(
        told(&lines).is_empty(),
        "nothing to tell: {:?}",
        told(&lines)
    );
}

/// rcdr1-1: with three faces, the window noted at the step back on face 0
/// is dropped onto face 2 from face 1 and the cube turns back to face 0:
/// `Return` (the step in) gives the keyboard to no window, for the dropped
/// one is on a face that the person does not see.
#[test]
fn a_drop_on_a_third_face_leaves_no_key_for_the_step_in_after_a_turn_back() {
    let (mut construct, _core, lines) = dragging_stood_back_on("drop-three", 3);
    construct
        .cube
        .as_mut()
        .unwrap()
        .note_focus(Some("s1".into()));
    construct.turn_cube(1, Some(0), false).unwrap();
    construct.step_cube().unwrap();
    assert_eq!(construct.cube.as_ref().unwrap().front_face(), (1, 3));
    let went = construct
        .drop_on_a_face("VIRTUAL-3", [640.0, 400.0])
        .unwrap();
    assert!(went, "the window goes to xp");
    construct.turn_cube(-1, Some(0), false).unwrap();
    construct.step_cube().unwrap();
    assert_eq!(construct.cube.as_ref().unwrap().front_face(), (0, 3));
    lines.lock().unwrap().clear();
    construct
        .mode_act(chora_kit::modes::Act::StepIn, crate::modes::By::Person)
        .unwrap();
    assert!(
        !activated(&lines, "s1"),
        "the window on face 2 gets no keys: {:?}",
        called(&lines)
    );
}

/// The `at` of the `window.move` that placed `surface`: the middle of its
/// title bar on the face.
fn placed_at(lines: &Log, surface: &str) -> [f64; 2] {
    let moved = called(lines);
    let (_, p) = (moved.iter())
        .find(|(m, p)| m == "window.move" && p["params"]["surface"] == surface)
        .unwrap_or_else(|| panic!("no window.move of {surface}: {moved:?}"));
    let at = &p["params"]["at"];
    [at[0].as_f64().unwrap(), at[1].as_f64().unwrap()]
}

/// co-80a (rc 2, Max C2): a pane dropped onto a face lands whole on that
/// face, never hanging over its edge or under its taskbar: what the drag
/// shows is where it ends. Max dropped the Terminal near the bottom of
/// the front face; xp put the middle of its title bar at the drop point,
/// and the window hung 120 px out of the face, floating in front of the
/// cube stood back and cut off at its edge after a turn.
#[test]
fn a_drop_near_an_edge_lands_whole_on_the_face() {
    let [w, h] = super::PANE;
    for (tag, point) in [
        ("drop-low", [640.0, 780.0]),
        ("drop-right", [1275.0, 400.0]),
        ("drop-left", [5.0, 10.0]),
    ] {
        let (mut construct, _core, lines) = dragging_stood_back(tag);
        assert!(construct.drop_on_a_face("VIRTUAL-1", point).unwrap());
        let [x, y] = placed_at(&lines, "s1");
        let (title, bar) = (32.0, 40.0);
        assert!(
            x - w / 2.0 >= 0.0 && x + w / 2.0 <= 1280.0,
            "{tag}: the window reaches out of the face sideways: middle of the title at {x}"
        );
        assert!(
            y - title / 2.0 >= 0.0 && y + title / 2.0 + h <= 800.0 - bar,
            "{tag}: the window reaches out of the face or under its taskbar: title at {y}"
        );
    }
}

/// co-80b (rc 2, Max C2): right after a pane went into the face at the
/// front by a drop, the hint of the pull key is the word `Put back`; it
/// shows on the cube stood back only (dm-1), not over the face.
#[test]
fn after_a_drop_into_the_front_face_the_bar_tells_put_back() {
    let (mut construct, core, _lines) = dragging_stood_back("drop-back");
    assert!(
        construct
            .drop_on_a_face("VIRTUAL-1", [640.0, 400.0])
            .unwrap()
    );
    construct.book.forget("s1");
    construct.panes.retain(|p| p.window() != Some("s1"));
    construct.core_focus = Some("s1".into());
    construct.cube.as_mut().unwrap().step = None;
    construct.hints.until = Some(std::time::Instant::now() + crate::hints::FLOWN);
    construct.draw_hints().unwrap();
    let words = word_of(&core, "construct-hints-pull-out-word");
    let stood_back = !construct.cube.as_ref().unwrap().view().forwards();
    if stood_back {
        assert_eq!(words.as_deref(), Some("Put back"), "the bar after the drop");
    } else {
        assert_eq!(words, None, "no hint bar over the face");
    }
    let language = chora_kit::words::Language::of_session();
    assert_eq!(crate::hints::back_word(language), "Put back");
}

/// The text of the node `id` or of its first child with a text.
pub(super) fn word_of(core: &FakeCore, id: &str) -> Option<String> {
    let model = core.model();
    let model = model.lock().unwrap();
    (model.scene.nodes())
        .filter(|n| n.id == id || n.id.starts_with(&format!("{id}-")))
        .find_map(|n| n.props.text.clone())
}

/// co-80a: a drop over a face that the core refuses to give leaves no
/// window loose in front of the cube: the pane snaps back to where the
/// drag took it, the drag ends, and the refusal is told.
#[test]
fn a_refused_drop_snaps_the_pane_back() {
    let (mut construct, core, lines) = dragging_stood_back("drop-refused");
    let home = construct.moving.as_ref().unwrap().at;
    construct.panes[0].at = [300.0, 900.0];
    core.refuse_next("scene.apply");
    let handled = construct
        .drop_on_a_face("VIRTUAL-1", [640.0, 400.0])
        .unwrap();
    assert!(
        handled,
        "the drop over the face is taken, not left to the space"
    );
    assert!(construct.moving.is_none(), "the drag ended");
    assert_eq!(construct.panes[0].at, home, "the pane snapped back");
    assert!(
        !told(&lines).is_empty(),
        "the refusal is told: {:?}",
        called(&lines)
    );
}

/// rcrr11-1 (co-drop r1): a drop onto a face whose manager is still
/// starting (it lists `window.move` but answers no call for 2.5 s) is
/// queued like the put of the give key: the drop returns at once, the
/// window is placed at the drop point as soon as the manager answers, and
/// nothing is told, as the window is where the hand let it go.
#[test]
fn a_drop_while_the_face_manager_starts_waits_and_lands_at_the_drop_point() {
    let (mut construct, core, lines) = dragging_stood_back("drop-late");
    construct.socket = Some(core.socket().to_owned());
    let ready = std::time::Instant::now() + std::time::Duration::from_millis(2500);
    core.respond(move |method, params| {
        let asks = params["method"] == "state.get" || params["method"] == "window.move";
        if method == "methods.call" && asks {
            std::thread::sleep(ready.saturating_duration_since(std::time::Instant::now()));
        }
        None
    });
    let began = std::time::Instant::now();
    let went = construct
        .drop_on_a_face("VIRTUAL-1", [640.0, 400.0])
        .unwrap();
    let took = began.elapsed();
    assert!(went, "the window goes to xp");
    assert!(
        took < std::time::Duration::from_millis(500),
        "the drop waited {took:?} on a manager that starts"
    );
    let until = began + std::time::Duration::from_secs(10);
    while std::time::Instant::now() < until
        && !called(&lines).iter().any(|(m, _)| m == "window.move")
    {
        std::thread::sleep(std::time::Duration::from_millis(50));
        construct.check_cube().unwrap();
    }
    let ok = called(&lines)
        .iter()
        .any(|(m, p)| m == "window.move" && p["params"]["surface"] == "s1");
    assert!(ok, "the drop was never placed: {:?}", called(&lines));
    let [w, h] = super::PANE;
    let expected = crate::pull::whole_on_face([640.0, 400.0], [w, h], [1280.0, 800.0]);
    let at = placed_at(&lines, "s1");
    assert_eq!(
        crate::pull::point_on_face(at),
        expected,
        "placed at the drop point"
    );
    assert!(
        told(&lines).is_empty(),
        "a window that lands at the drop point is told nothing: {:?}",
        told(&lines)
    );
}

/// A stood-back cube with no pane, and the window `s7` of 560 by 375 on
/// its plane before the front face, in the frame that xp draws round it.
fn with_a_plane(tag: &str) -> (Construct, FakeCore, Log) {
    let (mut construct, core, lines) = dragging_stood_back(tag);
    construct.moving = None;
    construct.panes.clear();
    let group = Command::Create {
        id: crate::cube::CUBE.into(),
        kind: NodeKind::Group,
        parent: PANES.into(),
        props: PropsUpdate::default(),
    };
    construct.rt.conn.apply(vec![group]).unwrap();
    let frame = [96.0, 64.0, 588.0, 424.0];
    let window = chora_kit::float::Floating {
        node: "xp-win-s7".into(),
        surface: "s7".into(),
        rect: frame,
    };
    let info = chora_scene::SurfaceInfo {
        size: Some([560, 375]),
        ..Default::default()
    };
    core.model().lock().unwrap().scene.add_surface("s7", info);
    construct.set_planes(0, vec![window]).unwrap();
    construct.output = Some(chora_kit::testing::output("test"));
    construct.active = true;
    construct.frame().unwrap();
    (construct, core, lines)
}

/// The transactions of the scene that went to the core, in order.
fn transactions(lines: &Log) -> Vec<Vec<Command>> {
    (lines.lock().unwrap().iter())
        .filter_map(|line| line.strip_prefix("scene.apply "))
        .filter_map(|params| serde_json::from_str::<Value>(params).ok())
        .filter_map(|params| serde_json::from_value(params["commands"].clone()).ok())
        .collect()
}

/// Owner 12-14, 0:59: a window pulled off the face of a stood-back cube
/// is one window in every frame. Its plane, drawn in the frame of xp,
/// hands over to the pane in one transaction, and the pane starts where
/// the window was in that frame, so that nothing tears, doubles or jumps.
#[test]
fn a_pull_hands_the_plane_over_to_the_pane_in_one_frame() {
    let (mut construct, core, lines) = with_a_plane("pull-swap");
    let plane = crate::float::plane_id(0, "s7");
    let of_plane = construct.cube.as_ref().unwrap().plane_world(0, "s7");
    let corner = |m: &crate::cube::Matrix, x: f64, y: f64| {
        [0, 1, 2].map(|row| m[row] * x + m[4 + row] * y + m[12 + row])
    };
    let was = corner(&of_plane.unwrap(), 14.0, 35.0);
    lines.lock().unwrap().clear();

    construct.pull_plane("s7", [500.0, 400.0]).unwrap();

    let sent = transactions(&lines);
    let node = "construct-pane-s7";
    let props_of = |commands: &[Command]| -> Vec<PropsUpdate> {
        (commands.iter())
            .filter_map(|c| match c {
                Command::Create { id, props, .. } | Command::Update { id, props } if id == node => {
                    Some(props.clone())
                }
                _ => None,
            })
            .collect()
    };
    let shows = (sent.iter())
        .position(|c| props_of(c).iter().any(|p| p.opacity == Some(1.0)))
        .expect("the pane shows");
    let created = (sent.iter())
        .position(|c| !props_of(c).is_empty())
        .expect("the pane is made");
    assert_eq!(
        props_of(&sent[created])[0].opacity,
        Some(0.0),
        "the pane shows before it is at its place"
    );
    let goes = |commands: &[Command]| {
        (commands.iter()).any(|c| matches!(c, Command::Remove { id, .. } if *id == plane))
    };
    let removed = sent.iter().rposition(|c| goes(c));
    assert_eq!(
        removed,
        Some(shows),
        "the window shows twice, or not at all"
    );
    let start = props_of(&sent[shows])
        .iter()
        .find_map(|p| p.transform)
        .expect("the pane has a place as it shows");
    let is = corner(start.matrix(), 0.0, 0.0);
    let off = (0..3).map(|k| (is[k] - was[k]).powi(2)).sum::<f64>().sqrt();
    assert!(off < 2.0, "the pane starts {off} px off its window");
    let model = core.model();
    let model = model.lock().unwrap();
    assert!(model.scene.node(&plane).is_none(), "the plane stays");
}
