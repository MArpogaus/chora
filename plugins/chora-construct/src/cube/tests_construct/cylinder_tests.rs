//! Unit tests of the cylinders in the space (D76) on the fake core of
//! `tests_construct`: they come two steps ahead, take panes on their
//! seats, turn with them, and leave them in the space when they go.

use super::{host_of, on_core};
use crate::{Construct, Moving, PANES, space, stride::PANE_STEP};
use chora_kit::{
    runtime::Plugin,
    testing::{FakeCore, Log},
};
use chora_scene::{Command, Event};

use serde_json::{Value, json};

/// A construct with a window pane `foot` left of the way ahead.
fn with_a_window(tag: &str) -> (Construct, FakeCore, Log) {
    chora_kit::clock::set(Some(0.0));
    let (mut construct, core, lines) = on_core(tag, |_, _| None);
    (core.model().lock().unwrap().scene).add_surface("s1", chora_scene::SurfaceInfo::default());
    let attach = Command::Attach {
        surface: "s1".into(),
        parent: PANES.into(),
    };
    construct.rt.conn.apply(vec![attach]).unwrap();
    construct.book.keep("s1");
    construct.panes.push(crate::Pane {
        name: "foot".into(),
        source: "s1".into(),
        content: crate::Content::Window { command: None },
        at: [-700.0, 1000.0],
        yaw: 0.0,
        size: [640.0, 400.0],
        taken: false,
        attached: true,
        placed: true,
    });
    let nodes = construct.pane_nodes(&construct.panes[0]);
    construct.rt.conn.apply(nodes).unwrap();
    construct.regrab().unwrap();
    lines.lock().unwrap().clear();
    (construct, core, lines)
}

fn call(construct: &mut Construct, method: &str, params: Value) -> Value {
    (construct.method(method, params)).unwrap_or_else(|e| panic!("{method}: {e:?}"))
}

fn spawned(construct: &mut Construct) -> Value {
    call(construct, "geometry.spawn", json!({"shape": "cylinder"}));
    rest(construct, 5000.0);
    listed(construct, 0)
}

fn listed(construct: &mut Construct, k: usize) -> Value {
    call(construct, "construct.list", json!({}))["cylinders"][k].clone()
}

/// Lets everything that moves come to rest at `ms` of the clock.
fn rest(construct: &mut Construct, ms: f64) {
    chora_kit::clock::set(Some(ms));
    construct.animation_frame().unwrap();
}

/// How far a pane lies from the seat `(k, i)`.
fn off_seat(construct: &Construct, pane: usize, seat: (usize, usize)) -> f64 {
    let (at, yaw) = construct.seat_place(seat);
    let pane = &construct.panes[pane];
    (pane.at[0] - at[0]).hypot(pane.at[1] - at[1]) + (pane.yaw - yaw).abs()
}

/// The transactions that the construct sent, one list of commands each.
fn sent(lines: &Log) -> Vec<Value> {
    (lines.lock().unwrap().iter())
        .filter_map(|line| line.strip_prefix("scene.apply "))
        .filter_map(|params| serde_json::from_str(params).ok())
        .collect()
}

/// The key adds a cylinder two steps ahead of the person, its front seat
/// square to them, and beside the cube: the cube stays as it is.
#[test]
fn the_key_adds_a_cylinder_two_steps_ahead() {
    let (mut construct, _core, _lines) = with_a_window("cylinder-key");
    let key = Event::InputKey {
        binding: "Shift+Super+y".into(),
        state: crate::PressState::Pressed,
        injected: false,
    };
    construct.event(key).unwrap();
    rest(&mut construct, 5000.0);
    let cylinder = listed(&mut construct, 0);
    assert_eq!(cylinder["name"], "cylinder");
    assert_eq!(
        cylinder["seats"],
        json!([null, null, null, null, null, null, null, null])
    );
    let front = usize::try_from(cylinder["front"].as_u64().unwrap()).unwrap();
    let (at, yaw) = construct.seat_place((0, front));
    let pose = construct.pose;
    let far = (at[0] - pose.x).hypot(at[1] - pose.z);
    assert!((far - 2.0 * PANE_STEP).abs() < 1.0, "{far}");
    let faces = space::facing([pose.x, pose.z], at);
    assert!((yaw - faces).abs() < 1e-6, "{yaw} {faces}");
    assert!(construct.cube.is_none(), "no cube comes with it");
    assert!(!construct.cylinders_move(), "it stands");
}

/// A second cylinder never stands in the first: it takes the nearest free
/// place, and the person turns to it.
#[test]
fn a_second_cylinder_stands_beside_the_first() {
    let (mut construct, _core, _lines) = with_a_window("cylinder-two");
    let small = json!({"shape": "cylinder", "slots": 3});
    call(&mut construct, "geometry.spawn", small.clone());
    call(&mut construct, "geometry.spawn", small);
    let (a, b) = (listed(&mut construct, 0), listed(&mut construct, 1));
    assert_eq!(
        (&a["name"], &b["name"]),
        (&json!("cylinder"), &json!("cylinder-2"))
    );
    let gap = |k: usize| a["at"][k].as_f64().unwrap() - b["at"][k].as_f64().unwrap();
    let apart = gap(0).hypot(gap(1));
    assert!(apart > construct.lens.w, "{apart}");
    let to = construct.target();
    let at = [b["at"][0].as_f64().unwrap(), b["at"][1].as_f64().unwrap()];
    let ahead = space::facing([to.x, to.z], at);
    assert!((ahead - to.yaw).sin().abs() < 1e-6, "{ahead} {}", to.yaw);
}

/// Walk of 12-31: the person clicked a window and added a cylinder. The
/// camera turned to it, and the window, out of sight, kept the keyboard.
#[test]
fn a_turn_to_a_new_cylinder_leaves_the_window_out_of_sight() {
    let (mut construct, core, _lines) = with_a_window("cylinder-keys");
    let model = core.model();
    let given = || model.lock().unwrap().focuses.last().cloned();
    construct.core_focus = Some("s1".into());
    construct.walk_keys = false;
    construct.cylinder_key();
    assert_eq!(given(), None, "it stands ahead, beside the window");
    construct.cylinder_key();
    assert!(construct.walk_keys, "the walk has the keys");
    assert_eq!(construct.cylinders.len(), 2);
}

/// Seats that no ring can have are refused in words.
#[test]
fn a_cylinder_has_three_to_twelve_seats() {
    let (mut construct, _core, _lines) = with_a_window("cylinder-slots");
    for slots in [2, 13] {
        let spawn = json!({"shape": "cylinder", "slots": slots});
        let refused = construct.method("geometry.spawn", spawn).unwrap_err();
        assert!(refused.message.contains("3 to 12"), "{}", refused.message);
    }
    assert!(construct.cylinders.is_empty());
}

/// A window goes to the front seat in one motion: it is asked for the size
/// of the seat in the transaction that starts the glide, and it ends on
/// the seat.
#[test]
fn a_window_takes_a_seat_in_one_motion() {
    let (mut construct, _core, lines) = with_a_window("cylinder-seat");
    let front = spawned(&mut construct)["front"].clone();
    lines.lock().unwrap().clear();
    let seated = call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    assert_eq!(seated, json!({"name": "cylinder", "seat": front}));
    let with_size: Vec<Value> = (sent(&lines).into_iter())
        .filter(|t| t.to_string().contains("\"configure\""))
        .collect();
    assert_eq!(with_size.len(), 1, "{with_size:?}");
    let text = with_size[0].to_string();
    assert!(
        text.contains("construct-pane-s1"),
        "the pane goes with it: {text}"
    );
    rest(&mut construct, 10_000.0);
    let seat = usize::try_from(front.as_u64().unwrap()).unwrap();
    assert!(off_seat(&construct, 0, (0, seat)) < 1e-6);
    let size = construct.seat_size();
    assert_eq!(construct.panes[0].size.map(f64::round), size);
    assert_eq!(listed(&mut construct, 0)["seats"][seat], "foot");
}

/// The next pane goes to the next seat, which turns to the person.
#[test]
fn the_next_pane_takes_the_next_seat_and_the_cylinder_turns() {
    let (mut construct, _core, _lines) = with_a_window("cylinder-next");
    spawned(&mut construct);
    call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    rest(&mut construct, 10_000.0);
    let note = json!({"title": "A fact", "text": "It is so.", "onto": "cylinder"});
    let seated = call(&mut construct, "pane.note", note);
    assert!(construct.cylinders_move(), "it turns");
    rest(&mut construct, 20_000.0);
    let now = listed(&mut construct, 0);
    assert_eq!(now["front"], seated["seat"], "{now}");
    let taken = now["seats"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| !s.is_null());
    assert_eq!(taken.count(), 2, "{now}");
    let seat = usize::try_from(seated["seat"].as_u64().unwrap()).unwrap();
    assert!(
        off_seat(&construct, 1, (0, seat)) < 1e-6,
        "the note rides along"
    );
}

/// A space with a cylinder comes back from its file as it was saved: the
/// cylinder where it stood and turned, the window and the note on their
/// seats, a note beside it, and the size that the window has off its seat.
#[test]
fn a_cylinder_and_its_panes_survive_a_save_and_a_load() {
    let (mut construct, core, _lines) = with_a_window("cylinder-file");
    construct.panes[0].content = crate::Content::Window {
        command: Some("true".into()),
    };
    spawned(&mut construct);
    call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    rest(&mut construct, 10_000.0);
    let note = json!({"title": "A fact", "text": "It is so.", "onto": "cylinder"});
    call(&mut construct, "pane.note", note);
    call(&mut construct, "pane.note", json!({"title": "Aside"}));
    construct.stand_up("aside");
    construct.panes[2].at = [-4000.0, 500.0];
    rest(&mut construct, 20_000.0);
    let (saved, ring) = (construct.snapshot(), listed(&mut construct, 0));
    let text = serde_saphyr::to_string(&saved).unwrap();
    let file = crate::file::parse(&text).unwrap();
    assert_eq!(file, saved, "{text}");

    (construct.panes[0].attached, construct.overlay) = (false, true);
    construct.load("desk", file).unwrap();
    assert_eq!(construct.waiting.len(), 1, "the program starts");
    let waits = construct.waiting.remove(0).pane;
    (core.model().lock().unwrap().scene).add_surface("s2", chora_scene::SurfaceInfo::default());
    (construct.adopt("s2", "foot", Some(&waits), crate::Hold::Own, true)).unwrap();
    rest(&mut construct, 30_000.0);
    let now = listed(&mut construct, 0);
    assert_eq!(now["seats"], ring["seats"], "{now}");
    assert_eq!(now["front"], ring["front"], "{now}");
    let mut again = construct.snapshot();
    again.panes.sort_by_key(|p| p.kind == crate::Kind::Note);
    assert_eq!(again, saved);
}

/// The live check of 12-23: a load keeps the windows of the flavor, and the
/// one that had a seat stood in the same place as the window that came for
/// that seat. It goes to a free place beside the cylinder.
#[test]
fn a_window_that_a_load_keeps_leaves_the_seats_free() {
    let (mut construct, _core, _lines) = with_a_window("cylinder-kept");
    spawned(&mut construct);
    call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    rest(&mut construct, 10_000.0);
    let file = construct.snapshot();
    construct.load("desk", file).unwrap();
    rest(&mut construct, 20_000.0);
    assert!(
        !construct.seated("foot"),
        "its window is no pane of the file"
    );
    let at = construct.panes[0].at;
    for (seat, ..) in construct.free_seats() {
        let far = (at[0] - seat[0]).hypot(at[1] - seat[1]);
        assert!(
            far > construct.panes[0].size[0] / 2.0,
            "{at:?} is on {seat:?}"
        );
    }
}

/// Sam and Kim, 12-24: the seats without a pane were blank dark cards that nobody
/// could read as places. A free seat says what it is for, and stops when a pane has it.
#[test]
fn a_free_seat_says_that_a_window_goes_there() {
    let (mut construct, core, lines) = with_a_window("cylinder-free");
    construct.output = Some(chora_kit::testing::output("test"));
    construct.active = true;
    spawned(&mut construct);
    let id = |i: usize| format!("construct-cylinder-cylinder-{i}-word");
    let word = (core.model().lock().unwrap().scene)
        .node(&id(0))
        .and_then(|n| n.props.text.clone());
    assert_eq!(word.as_deref(), Some("Drop a window here"));
    let shown = |i: usize| {
        (sent(&lines).iter().rev())
            .flat_map(|t| t["commands"].as_array().unwrap().iter().rev().cloned())
            .filter(|c| c["update"]["id"] == id(i))
            .find_map(|c| c["update"]["props"]["visible"].as_bool())
    };
    call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    rest(&mut construct, 10_000.0);
    let seats = listed(&mut construct, 0)["seats"].clone();
    let taken = (0..8).find(|&i| seats[i] == "foot").expect("a seat");
    assert_eq!(shown(taken), Some(false), "the pane has it");
    construct.stand_up("foot");
    construct.frame().unwrap();
    assert_eq!(shown(taken), Some(true), "it is free again");
}

/// The words of a note are text nodes that a client reads, and the pane
/// is listed as a note.
#[test]
fn a_note_shows_its_words() {
    let (mut construct, core, _lines) = with_a_window("note-words");
    let note = json!({"title": "Olympus Mons", "text": "22 km high."});
    let name = call(&mut construct, "pane.note", note)["name"].clone();
    assert_eq!(name, "olympus-mons", "a selector takes no space");
    let model = core.model();
    let texts = |role: &str| {
        let id = format!("construct-words-{}-{role}", name.as_str().unwrap());
        model
            .lock()
            .unwrap()
            .scene
            .node(&id)
            .and_then(|n| n.props.text.clone())
    };
    assert_eq!(texts("title").as_deref(), Some("Olympus Mons"));
    assert_eq!(texts("text").as_deref(), Some("22 km high."));
    let list = call(&mut construct, "construct.list", json!({}));
    assert_eq!(list["panes"][1]["kind"], "note", "{list}");
}

/// The take of 12-23: a frame of the turn updates the nodes of the note,
/// which ended its fade in the core, so the note stayed clear, no fire took
/// it and only its label showed.
#[test]
fn a_note_fades_in_while_the_cylinder_turns_to_it() {
    let (mut construct, core, _lines) = with_a_window("note-fades");
    spawned(&mut construct);
    call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    rest(&mut construct, 10_000.0);
    let note = json!({"title": "A fact", "text": "It is so.", "onto": "cylinder"});
    call(&mut construct, "pane.note", note);
    let shows = |id: &str| {
        let model = core.model();
        let scene = &model.lock().unwrap().scene;
        let mut at = scene.node(id).map(|n| n.id.clone());
        let mut opacity = 1.0;
        while let Some(node) = at.as_deref().and_then(|id| scene.node(id)) {
            opacity *= node.props.opacity;
            at.clone_from(&node.parent);
        }
        opacity
    };
    let title = "construct-words-a-fact-title";
    assert!(shows(title) < 0.1, "it starts clear");
    for step in 1..=60 {
        rest(&mut construct, 10_000.0 + 33.0 * f64::from(step));
        core.model().lock().unwrap().scene.advance(33.0);
    }
    assert!(shows(title) > 0.99, "the words show: {}", shows(title));
    assert!(shows("construct-note-a-fact") > 0.99, "the pane shows");
}

/// The turn keys turn the cylinder ahead by one seat, its panes with it,
/// also without a cube.
#[test]
fn the_turn_keys_turn_the_cylinder_ahead() {
    let (mut construct, _core, _lines) = with_a_window("cylinder-turn");
    let front = spawned(&mut construct)["front"].clone();
    call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    rest(&mut construct, 10_000.0);
    let before = construct.panes[0].at;
    let key = Event::InputKey {
        binding: "Ctrl+Alt+Right".into(),
        state: crate::PressState::Pressed,
        injected: false,
    };
    construct.event(key).unwrap();
    rest(&mut construct, 20_000.0);
    assert_ne!(listed(&mut construct, 0)["front"], front);
    let seat = usize::try_from(front.as_u64().unwrap()).unwrap();
    assert!(off_seat(&construct, 0, (0, seat)) < 1e-6);
    assert_ne!(construct.panes[0].at, before);
}

/// A person drops a window on a seat and drags it off again: it takes the
/// size of the seat there, and gets its own back.
#[test]
fn a_window_sits_down_and_stands_up_by_hand() {
    let (mut construct, _core, _lines) = with_a_window("cylinder-hand");
    spawned(&mut construct);
    let middle = [construct.lens.w / 2.0, construct.lens.h / 2.0];
    let pane = &construct.panes[0];
    let moving = Moving::starting("foot", middle, pane.at, pane.yaw);
    construct.drop_pane(&moving, middle).unwrap();
    rest(&mut construct, 10_000.0);
    assert!(construct.seated("foot"));
    assert_eq!(
        construct.panes[0].size.map(f64::round),
        construct.seat_size()
    );
    let pane = &construct.panes[0];
    let mut moving = Moving::starting("foot", middle, pane.at, pane.yaw);
    moving.rests = [-1500.0, 900.0];
    let edge = [2.0, construct.lens.h - 2.0];
    construct.drop_pane(&moving, edge).unwrap();
    rest(&mut construct, 20_000.0);
    assert!(!construct.seated("foot"));
    assert_eq!(construct.panes[0].size, [640.0, 400.0]);
    assert_eq!(construct.panes[0].at, [-1500.0, 900.0]);
}

/// A pane that is let go behind the cylinder or inside its ring, from a seat or from the
/// floor, comes to rest before it: the person sees every window they drop.
#[test]
fn a_pane_let_go_behind_a_cylinder_rests_before_it() {
    for (seated, far) in [(true, 2.0), (true, 0.95), (false, 2.0), (false, 0.95)] {
        let (mut construct, _core, _lines) = with_a_window("cylinder-drop-behind");
        let ring = spawned(&mut construct);
        if seated {
            call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
        }
        rest(&mut construct, 10_000.0);
        let [x, z] = [0, 1].map(|k| ring["at"][k].as_f64().unwrap());
        let stands = construct.pose;
        let pane = &construct.panes[0];
        let edge = [2.0, construct.lens.h - 2.0];
        let mut moving = Moving::starting("foot", edge, pane.at, pane.yaw);
        moving.rests = [
            stands.x + (x - stands.x) * far,
            stands.z + (z - stands.z) * far,
        ];
        construct.drop_pane(&moving, edge).unwrap();
        rest(&mut construct, 20_000.0);
        assert!(!construct.seated("foot"));
        let depth = crate::space::depth(&construct.pose, construct.panes[0].at);
        let (_, corner) = construct.cylinder_bounds()[0];
        assert!(
            0.0 < depth && depth < corner,
            "seated {seated}, dropped at {far}: {depth} before {corner}"
        );
    }
}

/// A pane let go off the output goes back to its seat, wherever that has
/// turned in the meantime.
#[test]
fn a_pane_let_go_off_the_screen_goes_back_to_its_seat() {
    let (mut construct, _core, _lines) = with_a_window("cylinder-back");
    spawned(&mut construct);
    call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    rest(&mut construct, 10_000.0);
    let pane = &construct.panes[0];
    let moving = Moving::starting("foot", [0.0; 2], pane.at, pane.yaw);
    call(&mut construct, "geometry.turn", json!({"by": 1}));
    rest(&mut construct, 20_000.0);
    let (at, _) = construct.seat_of("foot").expect("it sits");
    construct.drop_pane(&moving, [-50.0, 100.0]).unwrap();
    assert_eq!(construct.panes[0].at, at);
    assert!(construct.seated("foot"), "it sits on");
}

/// A cylinder that goes fades out and leaves its panes where they are.
#[test]
fn a_cylinder_that_goes_leaves_its_panes() {
    let (mut construct, core, _lines) = with_a_window("cylinder-goes");
    spawned(&mut construct);
    call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    rest(&mut construct, 10_000.0);
    let at = construct.panes[0].at;
    call(&mut construct, "geometry.despawn", json!({}));
    rest(&mut construct, 20_000.0);
    assert!(construct.cylinders.is_empty());
    assert_eq!((construct.panes.len(), construct.panes[0].at), (1, at));
    let model = core.model();
    let left = model
        .lock()
        .unwrap()
        .scene
        .node("construct-cylinder-cylinder-0")
        .is_some();
    assert!(!left, "its cards go");
}

/// The cube that stands back does not send a seated pane to its side.
#[test]
fn a_seated_pane_does_not_give_way_to_the_cube() {
    let (mut construct, _core, _lines) = with_a_window("cylinder-cube");
    spawned(&mut construct);
    call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    rest(&mut construct, 10_000.0);
    let at = construct.panes[0].at;
    let mut host = host_of(4);
    host.stand = 1.0;
    construct.cube = Some(host);
    super::laid(&mut construct);
    assert!(!construct.make_room(0, None).unwrap());
    assert_eq!(construct.panes[0].at, at);
}

/// The label of the cube names the face that the turn keys turn, so it
/// goes while they turn the cylinder that the person looks at.
#[test]
fn the_face_label_goes_while_a_cylinder_is_ahead() {
    chora_kit::clock::set(Some(0.0));
    let (mut construct, core, _lines) = super::with_hint_bar("cylinder-label");
    let model = core.model();
    construct.draw_hints().unwrap();
    assert!(super::has(&model, crate::hints::FACE_LABEL));
    spawned(&mut construct);
    assert!(construct.cylinder_ahead().is_some());
    construct.draw_hints().unwrap();
    assert!(!super::has(&model, crate::hints::FACE_LABEL));
    call(&mut construct, "geometry.despawn", json!({}));
    rest(&mut construct, 10_000.0);
    construct.draw_hints().unwrap();
    assert!(super::has(&model, crate::hints::FACE_LABEL));
}

/// The round of simulated users of 12-25: from the side the bar spoke of
/// the cube, which the cylinder hid, while the glow marked a window on a
/// seat in front of it. The glow marks what the keys act on.
#[test]
fn a_cube_behind_a_cylinder_is_not_what_the_person_looks_at() {
    let (mut construct, _core, _lines) = with_a_window("cylinder-hides");
    spawned(&mut construct);
    rest(&mut construct, 10_000.0);
    construct.pose.yaw += 0.05;
    let pose = construct.target();
    let [fx, fz] = pose.forward();
    let mut host = host_of(4);
    host.stand = 1.0;
    host.at = [pose.x + fx * 9000.0, pose.z + fz * 9000.0];
    construct.cube = Some(host);
    assert_eq!(construct.cylinder_ahead(), Some(0));
    construct.cylinders.clear();
    construct.panes[0].at = [pose.x + fx * 1500.0, pose.z + fz * 1500.0];
    construct.panes[0].yaw = pose.yaw;
    (construct.pointer, construct.hovered) = (None, None);
    assert!(construct.pane_ahead().is_some());
    assert_eq!(construct.focus(), None, "the keys go to the cube");
    construct.cube = None;
    assert!(construct.focus().is_some());
}

/// The take of 12-23: a terminal started before a cylinder opened far
/// behind the space, as the view had no free place, and the camera flew
/// after it. A window opens on the next free seat, which turns to the
/// person, who stays; with every seat taken it opens beside.
#[test]
fn a_window_that_opens_takes_a_seat_of_the_cylinder_ahead() {
    let (mut construct, core, _lines) = with_a_window("cylinder-opens");
    let params = json!({"shape": "cylinder", "slots": 3});
    call(&mut construct, "geometry.spawn", params);
    rest(&mut construct, 5000.0);
    let stands = construct.pose;
    let mut now = 5000.0;
    for (n, name) in ["s2", "s3", "s4", "s5"].into_iter().enumerate() {
        (core.model().lock().unwrap().scene).add_surface(name, chora_scene::SurfaceInfo::default());
        (construct.adopt(name, name, None, crate::Hold::Own, true)).unwrap();
        now += 5000.0;
        rest(&mut construct, now);
        let ring = listed(&mut construct, 0);
        let front = usize::try_from(ring["front"].as_u64().unwrap()).unwrap();
        let sits = ring["seats"].as_array().unwrap().contains(&json!(name));
        assert_eq!(sits, n < 3, "{name}: {ring}");
        assert!(n == 3 || ring["seats"][front] == name, "{name}: {ring}");
    }
    assert!((construct.pose.x - stands.x).abs() < 1e-9);
    let seats = (0..3).map(|i| off_seat(&construct, 1, (0, i)));
    assert!(seats.fold(f64::MAX, f64::min) < 1e-6);
}

/// The terminal of its key comes as the window `surface`.
fn terminal_comes(construct: &mut Construct, core: &FakeCore, surface: &str) {
    (core.model().lock().unwrap().scene).add_surface(surface, chora_scene::SurfaceInfo::default());
    construct.waiting.last_mut().unwrap().token = Some(surface.into());
    let window = chora_kit::wm::Created {
        token: Some(surface.into()),
        ..super::free_window(surface, surface)
    };
    construct.created(&window, true).unwrap();
}

/// A simulated user on 12-25: a terminal that they started before a
/// cylinder opened on it, and what they typed walked them away from it.
/// The person flies into it as anywhere else, to where the seat comes to
/// rest, and a terminal started there takes the next seat.
#[test]
fn a_terminal_started_before_a_cylinder_has_the_keys_on_its_seat() {
    let (mut construct, core, _lines) = with_a_window("cylinder-keys");
    construct.settings.value.terminal = "true".into();
    let _ = spawned(&mut construct);
    let mut now = 5000.0;
    for (n, name) in ["s2", "s3", "s4"].into_iter().enumerate() {
        construct.terminal_beside().unwrap();
        terminal_comes(&mut construct, &core, name);
        now += 5000.0;
        rest(&mut construct, now);
        rest(&mut construct, now + 100.0);
        let flown = construct.flown.as_ref().map(|f| f.surface.as_str());
        assert_eq!(flown, Some(name));
        let focus = core.model().lock().unwrap().focuses.last().cloned();
        assert_eq!(focus, Some(Some(name.into())));
        let ring = listed(&mut construct, 0);
        let front = usize::try_from(ring["front"].as_u64().unwrap()).unwrap();
        assert_eq!(ring["seats"][front], name, "{ring}");
        let pane = &construct.panes[n + 1];
        let before = crate::space::fly_in(&construct.lens, pane.at, pane.yaw);
        let off = (construct.pose.x - before.x).hypot(construct.pose.z - before.z);
        assert!(off < 1e-6, "{name}: {off} px off");
    }
    construct.fly_out().unwrap();
    rest(&mut construct, now + 5000.0);
    assert_eq!(construct.pane_ahead(), Some(3), "the one stepped out of");
    construct.turn_ahead(-1).unwrap();
    rest(&mut construct, now + 10_000.0);
    let ring = listed(&mut construct, 0);
    let front = usize::try_from(ring["front"].as_u64().unwrap()).unwrap();
    let ahead = construct
        .pane_ahead()
        .map(|i| construct.panes[i].source.clone());
    assert_eq!(json!(ahead), ring["seats"][front], "the front one: {ring}");
}

/// The take of 12-23: the labels of the panes behind the cylinder hung
/// over its cards and over the cube.
#[test]
fn a_pane_behind_a_cylinder_has_no_label() {
    let (mut construct, _core, _lines) = with_a_window("cylinder-covers");
    let ring = spawned(&mut construct);
    let [x, z] = [0, 1].map(|k| ring["at"][k].as_f64().unwrap());
    let stands = construct.pose;
    let far = |k: f64| [stands.x + (x - stands.x) * k, stands.z + (z - stands.z) * k];
    construct.panes[0].at = far(2.0);
    assert!(!construct.shapes_before(0).is_empty(), "behind it");
    construct.panes[0].at = far(0.2);
    assert!(construct.shapes_before(0).is_empty(), "before it");
    call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    rest(&mut construct, 10_000.0);
    assert!(construct.shapes_before(0).is_empty(), "on it");
}

/// The take of 12-23: a window that the person pulled off a face was no new
/// window, but the cylinder ahead turned a free seat to the front for it, and
/// the drop met another card than the one under the pointer.
#[test]
fn a_window_that_comes_with_a_drag_waits_for_the_drop() {
    let (mut construct, core, _lines) = with_a_window("cylinder-pulled");
    let _ = spawned(&mut construct);
    call(&mut construct, "geometry.seat", json!({"pane": "foot"}));
    rest(&mut construct, 10_000.0);
    let before = listed(&mut construct, 0);
    let model = core.model();
    (model.lock().unwrap().scene).add_surface("s2", chora_scene::SurfaceInfo::default());
    (model.lock().unwrap().scene).reserve("s2", Some(crate::NAME));
    let grab = chora_scene::GivenGrab {
        point: [100.0, 20.0],
        velocity: [0.0; 2],
        wobble: None,
    };
    construct.take_pulled("s2", [200.0, 300.0], &grab).unwrap();
    assert!(
        construct.panes.iter().any(|p| p.window() == Some("s2")),
        "the window has its pane"
    );
    rest(&mut construct, 15_000.0);
    assert_eq!(listed(&mut construct, 0), before, "the cylinder stands");
}

/// The film of 12-23, 153.2 s: the Notepad let go before the ring went through the card of its seat on
/// the way, as it was turned against it, and the card covered a strip of it. No frame of the way has a
/// part of the pane behind the card, and the pane ends on the seat.
#[test]
fn a_pane_goes_to_its_seat_before_the_card() {
    let (mut construct, core, _lines) = with_a_window("cylinder-card");
    let front = usize::try_from(spawned(&mut construct)["front"].as_u64().unwrap()).unwrap();
    let (at, yaw) = construct.seat_place((0, front));
    let half = construct.seat_size()[0] / 2.0;
    let (aside, before) = (half + 60.0, 90.0);
    let pane = &mut construct.panes[0];
    pane.at = [
        at[0] + aside * yaw.cos() - before * yaw.sin(),
        at[1] - aside * yaw.sin() - before * yaw.cos(),
    ];
    pane.yaw = yaw - 0.5;
    let node = pane.node();
    construct.take_seat(0, (0, front)).unwrap();
    let mut deepest = f64::INFINITY;
    for step in 0..40_u32 {
        chora_kit::clock::set(Some(5000.0 + f64::from(step) * 20.0));
        construct.moving_frame().unwrap();
        let model = core.model();
        let scene = &model.lock().unwrap().scene;
        let props = &scene.node(&node).unwrap().props;
        let (m, width) = (*props.transform.matrix(), props.size.unwrap()[0]);
        for part in 0..=50_u32 {
            let along = width * f64::from(part) / 50.0;
            let to = [m[0] * along + m[12] - at[0], m[2] * along + m[14] - at[1]];
            if (to[0] * yaw.cos() - to[1] * yaw.sin()).abs() < half {
                deepest = deepest.min(-(to[0] * yaw.sin() + to[1] * yaw.cos()));
            }
        }
    }
    assert!(deepest > -1.0, "a part {deepest} px behind the card");
    rest(&mut construct, 10_000.0);
    assert!(off_seat(&construct, 0, (0, front)) < 1e-6);
}

/// The review of 12-24: before a cylinder the bar named the acts of the
/// cube behind it, and `Alt+Escape` flew into its face.
#[test]
fn before_a_cylinder_the_bar_and_the_keys_are_those_of_the_cylinder() {
    chora_kit::clock::set(Some(0.0));
    let (mut construct, _core, _lines) = super::with_hint_bar("cylinder-hints");
    let shown = |construct: &mut Construct| {
        construct.draw_hints().unwrap();
        construct.hints.shown.as_ref().map(|(set, ..)| *set)
    };
    assert_eq!(shown(&mut construct), Some(crate::hints::Set::Cube));
    spawned(&mut construct);
    assert_eq!(shown(&mut construct), Some(crate::hints::Set::Cylinder));
    let front = listed(&mut construct, 0)["front"].clone();
    assert!(construct.hint_press("construct-hint-turn-right").unwrap());
    rest(&mut construct, 20_000.0);
    assert_ne!(
        listed(&mut construct, 0)["front"],
        front,
        "a click turns it"
    );
    let stands = |construct: &Construct| construct.cube.as_ref().unwrap().view().mode();
    for (key, held) in [("Escape", Some("Alt")), ("Return", None)] {
        construct.event(pressed(key, held)).unwrap();
        assert_eq!(stands(&construct), crate::view::Mode::Navigate, "{key}");
    }
}

/// A cylinder went only by voice. Escape and the hint `Close` take away
/// the one ahead, and the cube behind it stays.
#[test]
fn escape_and_the_hint_close_the_cylinder_ahead() {
    for by_hint in [false, true] {
        chora_kit::clock::set(Some(0.0));
        let (mut construct, _core, _lines) = super::with_hint_bar("cylinder-closes");
        spawned(&mut construct);
        construct.draw_hints().unwrap();
        if by_hint {
            let close = construct.hint_press("construct-hint-close-cylinder");
            assert!(close.unwrap());
        } else {
            construct.event(pressed("Escape", None)).unwrap();
        }
        rest(&mut construct, 20_000.0);
        assert!(construct.cylinders.is_empty(), "by the hint: {by_hint}");
        assert_eq!(construct.panes.len(), 1);
        assert!(construct.cube.is_some());
    }
}

/// A key of the person on the look, with one modifier held or none.
fn pressed(key: &str, held: Option<&str>) -> Event {
    Event::NodeKey {
        node: crate::LOOK.into(),
        key: key.into(),
        state: crate::PressState::Pressed,
        modifiers: held.into_iter().map(String::from).collect(),
        text: None,
        code: 0,
        injected: false,
    }
}

/// An empty space with a cylinder: the start card stood over the cards of
/// the seats, words on words.
#[test]
fn the_start_card_goes_when_a_cylinder_comes() {
    let (mut construct, _core, _lines) = super::with_hint_bar("cylinder-start-card");
    construct.close_cube().unwrap();
    construct.panes.clear();
    construct.draw_start().unwrap();
    assert!(construct.start_card.up, "an empty space shows the card");
    spawned(&mut construct);
    construct.draw_start().unwrap();
    assert!(!construct.start_card.up);
}

/// F11: a window that another window manager holds is in the list of the
/// windows, so the card does not say that nothing is open.
#[test]
fn the_start_card_stays_away_while_another_client_has_a_window() {
    let (mut construct, core, _lines) = super::with_hint_bar("foreign-start-card");
    let core = core.selecting();
    construct.close_cube().unwrap();
    construct.panes.clear();
    (core.model().lock().unwrap().scene).add_surface("s77", chora_scene::SurfaceInfo::default());
    construct.draw_start().unwrap();
    assert!(!construct.windows().unwrap().is_empty(), "the list has it");
    assert!(!construct.start_card.up, "nothing is open yet");
}

/// Two terminals on a cylinder, the camera in the second one, as a
/// simulated user on 12-26 had them.
fn two_seated(tag: &str) -> (Construct, FakeCore, Log) {
    let (mut construct, core, lines) = with_a_window(tag);
    construct.settings.value.terminal = "true".into();
    let _ = spawned(&mut construct);
    for (name, now) in [("s2", 10_000.0), ("s3", 20_000.0)] {
        construct.terminal_beside().unwrap();
        terminal_comes(&mut construct, &core, name);
        rest(&mut construct, now);
        rest(&mut construct, now + 100.0);
    }
    (construct, core, lines)
}

fn flown_into(construct: &Construct) -> Option<&str> {
    construct.flown.as_ref().map(|f| f.surface.as_str())
}

/// A turn from inside a program left it flat before the person while its
/// seat went, and the keys stayed with it. The camera is in the program
/// that comes to the front, and steps back before a free seat.
#[test]
fn a_turn_from_inside_a_program_brings_the_next_one() {
    let (mut construct, core, _lines) = two_seated("cylinder-turn-inside");
    assert_eq!(flown_into(&construct), Some("s3"));
    construct.turn_ahead(-1).unwrap();
    rest(&mut construct, 30_000.0);
    rest(&mut construct, 30_100.0);
    assert_eq!(flown_into(&construct), Some("s2"));
    let focus = core.model().lock().unwrap().focuses.last().cloned();
    assert_eq!(focus, Some(Some("s2".into())));
    construct.turn_ahead(-1).unwrap();
    rest(&mut construct, 40_000.0);
    assert_eq!(flown_into(&construct), None, "a free seat");
    assert!(construct.walk_keys);
    assert_eq!(construct.stepped_out, None, "no side seat is ahead");
}

/// A press on a free seat beside the program that the camera is in turns
/// it to the front, and the camera steps back.
#[test]
fn a_press_on_a_free_seat_from_inside_a_program_steps_back() {
    let (mut construct, _core, _lines) = two_seated("cylinder-press-inside");
    let free = construct.free_seat(0).unwrap();
    construct.event(press_on_card(free.1, [5.0, 5.0])).unwrap();
    rest(&mut construct, 30_000.0);
    assert_eq!(flown_into(&construct), None);
}

/// One program on a cylinder, no cube, and the person before it.
fn seated_alone(tag: &str) -> (Construct, FakeCore, Log) {
    chora_kit::clock::set(Some(0.0));
    let (mut construct, core, lines) = super::with_hint_bar(tag);
    construct.close_cube().unwrap();
    spawned(&mut construct);
    let seat = construct.free_seat(0).unwrap();
    construct.take_seat(0, seat).unwrap();
    rest(&mut construct, 20_000.0);
    (construct, core, lines)
}

/// A program on a seat that a person clicked has their keys, and the bar
/// said that Return flies in: it ran the line that they had typed.
#[test]
fn a_program_on_a_seat_with_the_keys_has_the_bar_of_a_window() {
    let (mut construct, _core, _lines) = seated_alone("cylinder-typed");
    construct.core_focus = Some("s1".into());
    construct.walk_keys = false;
    construct.draw_hints().unwrap();
    let shown = construct.hints.shown.as_ref().map(|(set, ..)| *set);
    assert_eq!(shown, Some(crate::hints::Set::Window));
}

/// Without its shader an image in the floor is the bright picture of what
/// stands there: the watchdog takes the images with the shaders, and a
/// change of the settings brings both back.
#[test]
fn the_floor_shows_no_image_without_shaders() {
    let (mut construct, core, _lines) = seated_alone("cylinder-plain");
    let props = |id: &str| {
        let model = core.model();
        let model = model.lock().unwrap();
        model.scene.node(id).unwrap().props.clone()
    };
    let model = core.model();
    let image = model
        .lock()
        .unwrap()
        .scene
        .node(crate::MIRRORS)
        .unwrap()
        .children[0]
        .clone();
    assert!(props(&image).shader.is_some());
    model.lock().unwrap().scene.drop_effects(crate::NAME);
    let dropped = Event::EffectsDropped {
        client: crate::NAME.into(),
    };
    construct.event(dropped).unwrap();
    assert!(!props(crate::MIRRORS).visible);
    construct.settings_changed().unwrap();
    assert!(props(crate::MIRRORS).visible);
    assert!(props(&image).shader.is_some());
}

/// With a cube in the room a press on a program on a seat went to the card
/// under it: the cylinder turned, and neither a click nor a drag reached
/// the program.
#[test]
fn stood_back_a_press_on_a_seated_program_is_for_the_program() {
    let (mut construct, _core, _lines) = super::with_hint_bar("cylinder-press-pane");
    spawned(&mut construct);
    let seat = construct.free_seat(0).unwrap();
    construct.take_seat(0, seat).unwrap();
    rest(&mut construct, 20_000.0);
    let aim = listed(&mut construct, 0)["front"].clone();
    let b = construct.screen_box_of(&construct.panes[0]);
    let at = [f64::midpoint(b[0], b[2]), f64::midpoint(b[1], b[3])];
    construct.event(press_on_card(seat.1, at)).unwrap();
    let held = construct.moving.as_ref().map(|m| m.name.clone());
    assert_eq!(held.as_deref(), Some(construct.panes[0].name.as_str()));
    construct.release(at, None).unwrap();
    assert!(construct.in_pane(), "a click flies in");
    assert_eq!(listed(&mut construct, 0)["front"], aim);
}

/// A press of the person at `at` on the card of the seat `i`.
fn press_on_card(i: usize, at: [f64; 2]) -> Event {
    Event::PointerPressed {
        node: format!("construct-cylinder-cylinder-{i}-fill"),
        button: crate::BTN_LEFT,
        position: at,
        local: at,
        modifiers: Vec::new(),
        injected: false,
    }
}

/// Three terminals had one name on their labels and in the window list.
#[test]
fn programs_of_one_name_get_numbers() {
    let (mut construct, _core, _lines) = two_seated("cylinder-names");
    let names = ["foot", "foot-2", "foot-3"];
    for (pane, name) in construct.panes.iter_mut().zip(names) {
        pane.name = name.into();
        pane.content = crate::Content::Window {
            command: Some("true".into()),
        };
    }
    let titles = [0, 1, 2].map(|k| construct.pane_title(k));
    assert_eq!(titles, ["Terminal", "Terminal 2", "Terminal 3"]);
    construct.panes.remove(0);
    let titles = [0, 1].map(|k| construct.pane_title(k));
    assert_eq!(titles, ["Terminal 2", "Terminal 3"], "a name stays");
}

/// A drag on the floor turned a simulated user away from everything, and
/// nothing on the empty screen said how to get back.
#[test]
fn an_empty_view_names_the_way_back_to_the_start() {
    let (mut construct, _core, _lines) = seated_alone("cylinder-lost");
    construct.hints.until = None;
    construct.pose.yaw += std::f64::consts::PI;
    construct.frame().unwrap();
    construct.draw_hints().unwrap();
    let shown = construct.hints.shown.as_ref().map(|(set, ..)| *set);
    assert_eq!(shown, Some(crate::hints::Set::Walk));
    assert!(construct.hint_press("construct-hint-home").unwrap());
    rest(&mut construct, 30_000.0);
    assert!(!construct.nothing_in_sight());
    assert_eq!(construct.cylinder_ahead(), Some(0), "the cylinder is ahead");
}

/// A cube that opened before a cylinder stood half behind it.
#[test]
fn a_new_cube_stands_beside_the_cylinder() {
    let (construct, _core, _lines) = seated_alone("cylinder-then-cube");
    let covered = |construct: &Construct, host: &crate::cube::Host| {
        let (at, reach) = host.round();
        construct.a_cylinder_covers(at, reach * std::f64::consts::SQRT_2)
    };
    let mut host = host_of(4);
    host.open_now();
    host.open_back(&construct.lens, &construct.pose);
    assert!(covered(&construct, &host), "straight ahead");
    let yaw = construct.beside_the_cylinders(&mut host);
    assert!(!covered(&construct, &host));
    assert!((yaw - construct.pose.yaw).abs() < std::f64::consts::PI / 2.0);
}

/// A pane ahead glowed while the pointer lit a face of the cube beside it:
/// two marks at a time.
#[test]
fn a_lit_face_of_a_cube_is_the_only_mark() {
    let (mut construct, _core, _lines) = seated_alone("cylinder-one-mark");
    (construct.pointer, construct.hovered) = (None, None);
    let pose = construct.target();
    let (rx, rz) = (pose.yaw.cos(), -pose.yaw.sin());
    let mut host = host_of(4);
    host.stand = 1.0;
    host.at = [pose.x + rx * 9000.0, pose.z + rz * 9000.0];
    construct.cube = Some(host);
    assert_eq!(construct.focus(), Some(0), "the seated pane is ahead");
    construct.cube.as_mut().unwrap().lit = Some(0);
    assert_eq!(construct.focus(), None);
}

/// The moves and the release of a drag that began on the card of the seat
/// `i`: the core names the node of the press.
fn drag_from_card(i: usize, to: [f64; 2]) -> [Event; 2] {
    let node = format!("construct-cylinder-cylinder-{i}-fill");
    let moved = Event::PointerMoved {
        node: node.clone(),
        position: to,
        local: to,
        modifiers: Vec::new(),
        injected: false,
        time: 0,
    };
    let released = Event::PointerReleased {
        node,
        button: crate::BTN_LEFT,
        position: to,
        local: to,
        modifiers: Vec::new(),
        injected: false,
        time: 0,
    };
    [moved, released]
}

/// A simulated user on 12-26 dragged a program off a cylinder: the release
/// named the card under it, and the program stuck to the pointer.
#[test]
fn stood_back_a_drag_from_a_seat_ends_with_the_release() {
    let (mut construct, _core, _lines) = super::with_hint_bar("cylinder-drag-off");
    spawned(&mut construct);
    let seat = construct.free_seat(0).unwrap();
    construct.take_seat(0, seat).unwrap();
    rest(&mut construct, 20_000.0);
    let before = construct.panes[0].at;
    let b = construct.screen_box_of(&construct.panes[0]);
    let at = [f64::midpoint(b[0], b[2]), f64::midpoint(b[1], b[3])];
    construct.event(press_on_card(seat.1, at)).unwrap();
    let [moved, released] = drag_from_card(seat.1, [at[0] + 300.0, b[3] + 40.0]);
    construct.event(moved).unwrap();
    assert_ne!(construct.panes[0].at, before, "it follows the hand");
    construct.event(released).unwrap();
    assert!(construct.moving.is_none(), "the hand let go");
}

/// The step back from a program that the window list found behind the
/// person went to an empty floor again.
#[test]
fn the_step_back_from_a_program_of_the_list_stands_before_it() {
    let (mut construct, _core, _lines) = seated_alone("cylinder-list-back");
    construct.pose.yaw += std::f64::consts::PI;
    construct.fly_in(0).unwrap();
    construct.step_back_before_it();
    rest(&mut construct, 30_000.0);
    construct.fly_out().unwrap();
    rest(&mut construct, 40_000.0);
    assert!(construct.in_sight(&construct.panes[0]));
}

/// Escape closed a cube behind the person, and the bar named the keys of
/// it: the keys go to the walk while the cube is out of sight.
#[test]
fn escape_closes_no_cube_that_is_out_of_sight() {
    let (mut construct, _core, _lines) = super::with_hint_bar("cylinder-unseen-cube");
    let escape = Event::NodeKey {
        node: crate::LOOK.into(),
        key: "Escape".into(),
        state: crate::PressState::Pressed,
        modifiers: Vec::new(),
        text: None,
        code: 1,
        injected: false,
    };
    assert!(construct.cube_ahead().is_some());
    let pose = construct.pose;
    construct.pose.yaw += std::f64::consts::PI;
    assert!(!construct.modes_input(&escape).unwrap(), "for the walk");
    assert!(construct.cube.is_some());
    construct.pose = pose;
    assert!(construct.modes_input(&escape).unwrap());
    assert!(construct.cube.is_none());
}
