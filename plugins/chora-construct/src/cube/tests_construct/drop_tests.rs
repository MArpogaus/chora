//! Unit tests of where the keyboard goes when the window of a pane goes
//! to the face manager while the cube stands back (co-drop r1, rcr5-1,
//! rcr5-2), on the fake core of `tests_construct`: a drop onto the face at
//! the front ends as the give key does (`put_in_face`), the person steps
//! in and the window has the keyboard; a drop onto another face, or a
//! window that the face manager could not place, leaves the keyboard with
//! the construct, so no key goes into a window the person cannot see.

use super::{cube_core, host_of, on_core, stepped_back, stepped_in, with_cube, with_hint_bar};
use crate::faces::Health;
use crate::view::Mode;
use crate::{Construct, LOOK, Moving, PANES};
use chora_kit::{
    runtime::Plugin,
    testing::{FakeCore, Log},
};
use chora_scene::{Command, Event, NodeKind, PropsUpdate, ROOT};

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
        assert!(host.act(crate::view::Act::StepBack, std::time::Instant::now()));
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

/// Drops the pane in the hand at `point` of `output` and lets its window
/// land on the face; answers whether the face took the drop.
fn dropped(construct: &mut Construct, output: &str, point: [f64; 2]) -> bool {
    chora_kit::clock::set(Some(0.0));
    let went = construct.drop_on_a_face(output, point).unwrap();
    chora_kit::clock::set(Some(crate::LIFT_MS + 1.0));
    land(construct);
    chora_kit::clock::set(None);
    went
}

/// One turn of the loop of the construct for the drops that land.
fn land(construct: &mut Construct) {
    construct.lifted().unwrap();
    land_dropped(construct);
}

/// The look of the loop at the drops, without the frame of the lifts.
fn land_dropped(construct: &mut Construct) {
    if let Some(host) = construct.cube.as_mut() {
        for late in &mut host.drops_later {
            late.wait.at = std::time::Instant::now();
        }
    }
    construct.check_cube().unwrap();
}

/// The methods that the construct called on other clients, by
/// `methods.call`, with their parameters.
pub(super) fn called(lines: &Log) -> Vec<(String, Value)> {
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
    let went = dropped(&mut construct, "VIRTUAL-1", [640.0, 400.0]);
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

/// A click on a face while the camera still flew back from it, and any step
/// into a face without a window, left the keyboard with the walk: what the
/// person typed was lost. The look of the face takes it once the flight
/// ended and the look is up, and the walk has it back when that fails.
#[test]
fn a_click_on_a_face_gives_its_look_the_keyboard_after_the_flight() {
    let (mut construct, core, lines) = on_core("face-keys", cube_core(json!([])));
    with_cube(&mut construct);
    stepped_back(&mut construct);
    construct.take_the_keyboard().unwrap();
    let node = |node: &str| Event::FocusNode {
        node: Some(node.into()),
        owner: Some(crate::NAME.into()),
    };
    construct.event(node(LOOK)).unwrap();
    let asked = |lines: &Log| {
        let mut to_xp = called(lines).into_iter();
        to_xp.any(|(m, p)| m == "activate" && p["params"] == json!({}))
    };
    construct.step_into(0).unwrap();
    construct.keys_to_the_face().unwrap();
    assert!(!asked(&lines), "the camera flies");
    stepped_in(&mut construct);
    construct.glide = None;
    construct
        .cube
        .as_mut()
        .unwrap()
        .health
        .fill(Health::Starting);
    construct.keys_to_the_face().unwrap();
    assert!(!asked(&lines), "the look of the face starts");
    construct.cube.as_mut().unwrap().health.fill(Health::Up);
    core.refuse_next("methods.call");
    construct.keys_to_the_face().unwrap();
    assert!(asked(&lines), "{:?}", called(&lines));
    let last = lines.lock().unwrap().last().cloned().unwrap();
    assert!(last.contains(LOOK), "xp refused: {last}");
    let before = called(&lines).len();
    construct.keys_to_the_face().unwrap();
    assert_eq!(called(&lines).len(), before, "it asks once");
}

/// rcr5-2 (another face): stood back, a drop onto a face that is not at
/// the front gives the window to xp there, and the keyboard stays with
/// the construct: the cube stands back, no window that the person does
/// not see gets a key, and the window is not noted for the step in.
#[test]
fn a_drop_onto_another_face_stood_back_keeps_the_keyboard() {
    let (mut construct, core, lines) = dragging_stood_back("drop-side");
    let went = dropped(&mut construct, "VIRTUAL-2", [640.0, 400.0]);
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
    let went = dropped(&mut construct, "VIRTUAL-1", [640.0, 400.0]);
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

/// The window of a pane goes into the face through a cube that stands
/// back, where the step back has no key: a key that the person pressed as
/// the window landed reached nobody. It is held before the window goes, so
/// that the step back follows the step in.
#[test]
fn the_step_back_is_held_before_a_put_moves_the_window() {
    let (mut construct, _core, lines) = dragging_stood_back("put-holds-key");
    construct.moving = None;
    lines.lock().unwrap().clear();
    construct.put_in_face("s1", "xp").unwrap();
    let lines = lines.lock().unwrap();
    let at = |what: &str, of: &str| {
        (lines.iter()).position(|line| line.starts_with(what) && line.contains(of))
    };
    let held = at("input.grab ", "Alt+Escape").expect("the key is held");
    assert!(held < at("scene.apply ", "\"to\":\"xp\"").unwrap());
    assert_eq!(at("input.ungrab ", "Alt+Escape"), None, "and stays held");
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
    let went = dropped(&mut construct, "VIRTUAL-3", [640.0, 400.0]);
    assert!(went, "the window goes to xp");
    construct.turn_cube(-1, Some(0), false).unwrap();
    construct.step_cube().unwrap();
    assert_eq!(construct.cube.as_ref().unwrap().front_face(), (0, 3));
    lines.lock().unwrap().clear();
    construct
        .mode_act(crate::view::Act::StepIn, crate::modes::By::Person)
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
        assert!(dropped(&mut construct, "VIRTUAL-1", point));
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
    assert!(dropped(&mut construct, "VIRTUAL-1", [640.0, 400.0]));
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
    chora_kit::clock::set(Some(0.0));
    let handled = construct
        .drop_on_a_face("VIRTUAL-1", [640.0, 400.0])
        .unwrap();
    chora_kit::clock::set(Some(crate::LIFT_MS + 1.0));
    construct.lifted().unwrap();
    core.refuse_next("scene.apply");
    land_dropped(&mut construct);
    chora_kit::clock::set(None);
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

/// Draws the nodes of the space, of the cube and of the one pane, which
/// the fixture leaves out.
fn draw_the_pane(construct: &mut Construct) {
    let pane = &construct.panes[0];
    let node = |id: String, kind| Command::Create {
        id,
        kind,
        parent: PANES.into(),
        props: PropsUpdate {
            shader: (kind == NodeKind::Shader).then(|| "/s".into()),
            ..PropsUpdate::default()
        },
    };
    let cube = construct.cube.as_ref().unwrap();
    let mut nodes = vec![crate::cube::construct::cube_group()];
    nodes.extend(construct.face_nodes(&cube.outputs, &cube.shape));
    nodes.extend(construct.edge_nodes());
    let drawn = [crate::SKY, crate::FOG];
    nodes.extend(
        (crate::panes::space_nodes("/fog", "root").into_iter()).filter(
            |node| matches!(node, Command::Create { id, .. } if drawn.contains(&id.as_str())),
        ),
    );
    nodes.extend([
        node(crate::POSE.into(), NodeKind::Group),
        node(crate::FOCUS.into(), NodeKind::Shader),
        node(pane.node(), NodeKind::Group),
        node(pane.mirror(), NodeKind::Shader),
    ]);
    nodes.extend(construct.placed(pane));
    construct.rt.conn.apply(nodes).unwrap();
}

/// The corners of the pane `node` in the world, if it shows.
fn corners_of(core: &FakeCore, node: &str) -> Option<[[f64; 3]; 4]> {
    let model = core.model();
    let model = model.lock().unwrap();
    let m = *model.scene.node(node)?.props.transform.matrix();
    let [w, h] = super::PANE;
    let at = |[u, v]: [f64; 2]| [0, 1, 2].map(|r| m[r] * u + m[4 + r] * v + m[12 + r]);
    Some([[0.0, 0.0], [w, 0.0], [0.0, h], [w, h]].map(at))
}

/// The film of 12-22 at 62.9 s: a window dropped on a face left its pane at
/// once, was nowhere until xp had answered, and stood on the face smaller
/// than it was in the hand. The pane goes from the hand to the place of the
/// window on the face, with no jump, and it is a pane until it lies there
/// and xp answers.
#[test]
fn a_dropped_window_goes_to_its_place_on_the_face_before_xp_gets_it() {
    let (mut construct, core, lines) = dragging_stood_back("drop-lands");
    draw_the_pane(&mut construct);
    let node = construct.panes[0].node();
    let corners = |core: &FakeCore| corners_of(core, &node);
    let mut last = corners(&core).expect("the pane in the hand");
    chora_kit::clock::set(Some(0.0));
    let point = [640.0, 300.0];
    assert!(construct.drop_on_a_face("VIRTUAL-1", point).unwrap());
    let [w, h] = super::PANE;
    let [x, y] = crate::pull::whole_on_face(point, [w, h], [1280.0, 800.0]);
    let top = f64::from(y) + crate::stand::MIDDLE_ABOVE_CLIENT;
    let corner = [f64::from(x) - w / 2.0, top];
    let mut place = [0.0; 16];
    let (mut ms, mut steps) = (0.0, Vec::new());
    while !called(&lines).iter().any(|(m, _)| m == "window.move") {
        place = construct.cube.as_ref().unwrap().landing_place(0, corner);
        let now = corners(&core).unwrap_or_else(|| panic!("no window at {ms} ms"));
        let far = |a: &[f64; 3], b: &[f64; 3]| a.iter().zip(b).map(|(a, b)| (a - b).abs()).sum();
        let step: f64 = (last.iter().zip(&now))
            .map(|(a, b)| far(a, b))
            .fold(0.0, f64::max);
        steps.push(step);
        last = now;
        land_dropped(&mut construct);
        assert!(ms < 2.0 * crate::LIFT_MS, "xp never got the window");
        ms += 1000.0 / 30.0;
        chora_kit::clock::set(Some(ms));
        construct.lifted().unwrap();
    }
    chora_kit::clock::set(None);
    assert!(steps.len() > 5, "the window went at once: {steps:?}");
    let whole: f64 = steps.iter().sum();
    let most = steps.iter().copied().fold(0.0, f64::max);
    assert!(whole > 50.0 && most < 0.25 * whole, "a jump: {steps:?}");
    for (corner, shown) in [[0.0, 0.0], [w, 0.0], [0.0, h], [w, h]].iter().zip(&last) {
        for r in 0..3 {
            let on_face = place[r] * corner[0] + place[4 + r] * corner[1] + place[12 + r];
            assert!(
                (on_face - shown[r]).abs() < 1.0,
                "{shown:?} is not on {place:?}"
            );
        }
    }
}

/// Where the lower right corner of a pane of `size` at `node` is.
fn far_corner(core: &FakeCore, node: &str) -> ([f64; 2], [f64; 3]) {
    let model = core.model();
    let model = model.lock().unwrap();
    let props = &model.scene.node(node).unwrap().props;
    let (m, size) = (*props.transform.matrix(), props.size.unwrap());
    let corner = [0, 1, 2].map(|r| m[r] * size[0] + m[4 + r] * size[1] + m[12 + r]);
    (size, corner)
}

/// The sizes that the construct asked of the window `s1` as no maximized
/// one, and whether a pane got its size in the same transaction.
fn asked_sizes(lines: &Log) -> Vec<(Value, bool)> {
    let mut asked = Vec::new();
    for line in lines.lock().unwrap().iter() {
        let params = line.strip_prefix("scene.apply ").unwrap_or_default();
        let Ok(value) = serde_json::from_str::<Value>(params) else {
            continue;
        };
        let commands = value["commands"].as_array().cloned();
        let commands = commands.unwrap_or_default();
        let sizes = |c: &&Value| c["update"]["props"]["size"].is_array();
        let with_pane = commands.iter().any(|c| sizes(&c));
        let own = (commands.iter()).filter(|c| c["configure"]["surface"] == "s1");
        let own = own.filter(|c| !c["configure"]["states"].to_string().contains("maximized"));
        asked.extend(own.map(|c| (c["configure"]["size"].clone(), with_pane)));
    }
    asked
}

/// The film of 12-23: a terminal fills its pane while it is one and takes
/// its own size on the way to the face. The core showed the small window in
/// the frame of the large one until the construct had heard of it. The drop
/// asks for the size that the window had before it was a pane, in the
/// transaction that gives the pane that size, so both change in one frame;
/// the frame of the pane stays where it is in that moment.
#[test]
fn a_dropped_window_takes_its_own_size_in_the_frame_of_its_pane() {
    let (mut construct, core, lines) = dragging_stood_back("drop-own-size");
    draw_the_pane(&mut construct);
    let node = construct.panes[0].node();
    construct.own_sizes.insert("s1".into(), [240.0, 160.0]);
    chora_kit::clock::set(Some(0.0));
    let before = far_corner(&core, &node).1;
    let point = [640.0, 300.0];
    assert!(construct.drop_on_a_face("VIRTUAL-1", point).unwrap());
    assert_eq!(asked_sizes(&lines), [(json!([240, 160]), true)]);
    let (size, after) = far_corner(&core, &node);
    assert!((size[0] - 240.0).abs() < 0.5 && (size[1] - 160.0).abs() < 0.5);
    let jump = before.iter().zip(after).map(|(a, b)| (a - b).abs());
    let jump = jump.fold(0.0, f64::max);
    assert!(jump < 1.0, "the frame of the pane jumps by {jump}");
    chora_kit::clock::set(Some(crate::LIFT_MS + 1.0));
    land(&mut construct);
    chora_kit::clock::set(None);
    let want = crate::pull::whole_on_face(point, [240.0, 160.0], [1280.0, 800.0]);
    let got = crate::pull::point_on_face(placed_at(&lines, "s1"));
    assert_eq!(got, want, "at the place of a window of its own size");
}

/// A window that never had a size of its own leaves most of the face free.
#[test]
fn a_dropped_window_without_a_size_of_its_own_leaves_room_on_the_face() {
    let (mut construct, _core, lines) = dragging_stood_back("drop-no-size");
    construct.panes[0].size = [1280.0, 720.0];
    draw_the_pane(&mut construct);
    let point = [640.0, 300.0];
    assert!(construct.drop_on_a_face("VIRTUAL-1", point).unwrap());
    assert_eq!(asked_sizes(&lines), [(json!([768, 432]), true)]);
}

/// A window may take another size than the one it was asked for: the pane
/// keeps its frame in that moment and lands at the size that shows.
#[test]
fn a_window_that_resizes_on_its_way_lands_at_the_size_it_has() {
    let (mut construct, core, lines) = dragging_stood_back("drop-shrinks");
    draw_the_pane(&mut construct);
    let node = construct.panes[0].node();
    chora_kit::clock::set(Some(0.0));
    let point = [640.0, 300.0];
    assert!(construct.drop_on_a_face("VIRTUAL-1", point).unwrap());
    chora_kit::clock::set(Some(50.0));
    construct.lifted().unwrap();
    let before = far_corner(&core, &node).1;
    let own = [220.0, 150.0];
    construct.resize("s1", own).unwrap();
    let (size, after) = far_corner(&core, &node);
    assert!((size[0] - own[0]).abs() < 0.5 && (size[1] - own[1]).abs() < 0.5);
    let jump = before.iter().zip(after).map(|(a, b)| (a - b).abs());
    let jump = jump.fold(0.0, f64::max);
    assert!(jump < 1.0, "the frame of the pane jumps by {jump}");
    chora_kit::clock::set(Some(crate::LIFT_MS + 51.0));
    land(&mut construct);
    chora_kit::clock::set(None);
    let want = crate::pull::whole_on_face(point, own, [1280.0, 800.0]);
    let got = crate::pull::point_on_face(placed_at(&lines, "s1"));
    assert_eq!(got, want, "at the place of a window of its own size");
}

/// A person who steps in while the dropped window still lands has it with
/// the keyboard once it is on the face, as after a drop that landed first.
#[test]
fn a_step_in_during_the_landing_still_ends_with_the_window() {
    let (mut construct, _core, lines) = dragging_stood_back("drop-step-in");
    chora_kit::clock::set(Some(0.0));
    let point = [640.0, 400.0];
    assert!(construct.drop_on_a_face("VIRTUAL-1", point).unwrap());
    let step_in = crate::view::Act::StepIn;
    construct
        .mode_act(step_in, crate::modes::By::Person)
        .unwrap();
    assert_eq!(mode(&construct), Mode::Use);
    assert!(!activated(&lines, "s1"), "the window still lands");
    chora_kit::clock::set(Some(crate::LIFT_MS + 1.0));
    land(&mut construct);
    chora_kit::clock::set(None);
    assert!(
        activated(&lines, "s1"),
        "it has the keyboard: {:?}",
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
    let went = dropped(&mut construct, "VIRTUAL-1", [640.0, 400.0]);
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
        construct.lifted().unwrap();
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

/// Escape closes a cube that stands back, also while a drop waits for its
/// face: the pane goes home at its size and the person is told. It hung
/// where the face had been, no drag moved it, and its lift drew a frame
/// every 16 ms for good.
#[test]
fn a_drop_that_waits_ends_with_the_cube() {
    let (mut construct, _core, lines) = dragging_stood_back("drop-closed");
    let size = construct.panes[0].size;
    chora_kit::clock::set(Some(0.0));
    let took = construct.drop_on_a_face("VIRTUAL-1", [640.0, 400.0]);
    assert!(took.unwrap(), "the face takes the drop");
    chora_kit::clock::set(Some(100.0));
    lines.lock().unwrap().clear();
    construct.close_cube().unwrap();
    let told = "XP did not take the window: the cube closed.";
    assert!(lines.lock().unwrap().join("\n").contains(told));
    chora_kit::clock::set(Some(200.0 + 2.0 * crate::LIFT_MS));
    construct.lifted().unwrap();
    chora_kit::clock::set(None);
    assert!(construct.lifts.is_empty(), "nothing moves any more");
    let pane = &construct.panes[0];
    assert_eq!((pane.at, pane.size), ([-200.0, 700.0], size), "home");
}
