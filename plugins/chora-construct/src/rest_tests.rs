//! Tests of the resting cameras: which screens have one, what their rooms
//! show, and that a still room sends nothing.

use std::sync::{Arc, Mutex};

use chora_kit::{
    runtime::Plugin,
    settings,
    testing::{FakeCore, Log, has, output, surface},
};
use chora_scene::{Command, Event, Node, NodeKind, OutputInfo, PropsUpdate, Uniform};
use serde_json::json;

use super::{changes, twins};
use crate::{Construct, Content, NAME, Pane, config, panes::create, space::Pose, update};

/// The screens of the core, which a test plugs in and out.
pub(crate) type Screens = Arc<Mutex<Vec<OutputInfo>>>;

/// A screen of 800 by 600 at `x`.
pub(crate) fn screen(name: &str, x: i32) -> OutputInfo {
    OutputInfo {
        position: [x, 0],
        ..output(name)
    }
}

/// The construct as it starts on the screens `one` and, with `two`, `two`
/// to the right of it, and the log of its transactions.
pub(crate) fn started(tag: &str, two: bool) -> (Construct, FakeCore, Screens, Log) {
    let core = FakeCore::start().selecting();
    let mut list = vec![screen("one", 0)];
    list.extend(two.then(|| screen("two", 800)));
    let screens: Screens = Arc::new(Mutex::new(list));
    let listed = screens.clone();
    core.outputs_by(move || json!(*listed.lock().unwrap()));
    for name in ["one", "two", "three"] {
        core.model().lock().unwrap().scene.add_overlay(name);
    }
    let applied =
        core.record(|method, params| (method == "scene.apply").then(|| params.to_string()));
    let mut construct = on(&core, tag);
    construct.start().unwrap();
    (construct, core, screens, applied)
}

/// A construct on the core that did not start yet.
pub(crate) fn on(core: &FakeCore, tag: &str) -> Construct {
    let mut rt = core.runtime(NAME);
    rt.pin_accepts_injected(false);
    let dir = chora_kit::testing::TempDir::unmade(&format!("chora-construct-{tag}")).keep();
    let file = dir.join("chora-construct.yaml");
    let settings = settings::File::load(file, config::DEFAULT).unwrap();
    let shaders = |name: &str, _: &str| Ok(dir.join(name).to_string_lossy().into_owned());
    let built = Construct::new(rt, settings, false, &shaders).unwrap();
    built.metrics.keep_estimates();
    built
}

/// The window `s1` of the construct ahead of the start.
pub(crate) fn with_window(construct: &mut Construct, core: &FakeCore) {
    add_window(construct, core, "s1", [0.0, 2000.0]);
}

/// A window of the construct at `at`, turned to the start.
pub(crate) fn add_window(construct: &mut Construct, core: &FakeCore, id: &str, at: [f64; 2]) {
    surface(&core.model(), id);
    let pane = Pane {
        name: id.into(),
        source: id.into(),
        content: Content::Window { command: None },
        at,
        yaw: 0.0,
        size: [640.0, 400.0],
        taken: false,
        attached: true,
        placed: false,
    };
    let mut commands = construct.pane_nodes(&pane);
    commands.push(Command::Attach {
        surface: id.into(),
        parent: pane.node(),
    });
    construct.rt.conn.apply(commands).unwrap();
    construct.panes.push(pane);
    construct.frame().unwrap();
}

pub(crate) fn node(core: &FakeCore, id: &str) -> Option<Node> {
    core.model().lock().unwrap().scene.node(id).cloned()
}

/// How many transactions touch a resting room.
fn rests(applied: &Log) -> usize {
    let lines = applied.lock().unwrap();
    lines
        .iter()
        .filter(|l| l.contains("construct-rest-"))
        .count()
}

pub(crate) fn plug(construct: &mut Construct, screens: &Screens, output: OutputInfo) {
    screens.lock().unwrap().push(output.clone());
    construct.event(Event::OutputChanged { output }).unwrap();
}

pub(crate) fn unplug(construct: &mut Construct, screens: &Screens, name: &str) {
    screens.lock().unwrap().retain(|o| o.name != name);
    construct
        .event(Event::OutputRemoved { name: name.into() })
        .unwrap();
}

/// A window manager `xp` that claims the screen `two`.
fn xp_claims(core: &FakeCore) {
    claims(core, "xp");
}

fn claims(core: &FakeCore, name: &str) {
    let claim = PropsUpdate {
        claim: Some(Some([800.0, 0.0, 800.0, 600.0])),
        ..PropsUpdate::default()
    };
    (core.connect(name))
        .apply(vec![create(name, NodeKind::Group, "root", claim)])
        .unwrap();
}

fn gives_its_claim_up(core: &FakeCore, name: &str) {
    let none = PropsUpdate {
        claim: Some(None),
        ..PropsUpdate::default()
    };
    (core.connect(name).apply(vec![update(name, none)])).unwrap();
}

const ROOM: &str = "construct-rest-two-construct";

#[test]
fn one_screen_has_no_resting_camera() {
    let (mut construct, core, _, applied) = started("other-screen-one", false);
    with_window(&mut construct, &core);
    construct.frame().unwrap();
    assert_eq!(rests(&applied), 0);
}

#[test]
fn a_second_screen_shows_the_room_with_a_picture_of_the_window() {
    let (mut construct, core, _, _) = started("other-screen-two", true);
    with_window(&mut construct, &core);
    let room = node(&core, ROOM).expect("the room of the second screen");
    assert_eq!(room.parent.as_deref(), Some("screen:two"));
    assert_eq!(room.props.claim, Some([800.0, 0.0, 800.0, 600.0]));
    let picture = node(&core, "construct-rest-two-construct-pane-s1-source").expect("a picture");
    let Some(Uniform::Texture(read)) = picture.props.uniforms.get("win") else {
        panic!("the picture reads no node");
    };
    assert_eq!(read.node, "s1");
    let window = node(&core, "s1").unwrap();
    assert_eq!(window.parent.as_deref(), Some("construct-pane-s1"));
    assert!(!has(&core.model(), "construct-rest-two-construct-windows"));
}

#[test]
fn a_still_room_sends_nothing_and_a_moved_pane_moves_its_picture() {
    let (mut construct, core, _, applied) = started("other-screen-still", true);
    with_window(&mut construct, &core);
    let before = rests(&applied);
    for _ in 0..3 {
        construct.frame().unwrap();
    }
    construct.pose.x = 100.0;
    construct.frame().unwrap();
    assert_eq!(rests(&applied), before, "the other camera moved alone");
    let place = |core: &FakeCore| {
        let node = node(core, "construct-rest-two-construct-pane-s1").unwrap();
        *node.props.transform.matrix()
    };
    let was = place(&core);
    construct
        .move_pane_facing(0, [500.0, 2000.0], [0.0, 0.0])
        .unwrap();
    assert_ne!(place(&core), was);
}

#[test]
fn a_window_that_goes_takes_its_picture_along() {
    let (mut construct, core, _, _) = started("other-screen-gone", true);
    with_window(&mut construct, &core);
    construct.panes.clear();
    construct.frame().unwrap();
    assert!(!has(&core.model(), "construct-rest-two-construct-pane-s1"));
    assert!(has(&core.model(), ROOM));
}

#[test]
fn a_screen_of_another_look_stays_with_that_look() {
    let (mut construct, core, _, _) = started("other-screen-claimed", true);
    assert!(has(&core.model(), ROOM));
    let name = "xp".to_owned();
    construct
        .event(Event::ClientConnected { name: name.clone() })
        .unwrap();
    construct.after_event().unwrap();
    assert!(has(&core.model(), ROOM), "xp claims nothing yet");
    xp_claims(&core);
    construct.rests.looks = Some(std::time::Instant::now());
    construct.after_event().unwrap();
    assert!(!has(&core.model(), ROOM), "the screen is xp's");
    assert!(construct.rests.deadline().is_none(), "the watch ends");
    construct.event(Event::ClientDisconnected { name }).unwrap();
    assert!(has(&core.model(), "xp"), "the core keeps the nodes a while");
    assert!(has(&core.model(), ROOM), "xp went");
}

/// The construct started again while the `xp` of its cube was on the screens,
/// and the second screen stayed black: nothing told that `xp` went back to
/// the faces.
#[test]
fn a_screen_that_a_look_gives_back_has_its_room() {
    let (mut construct, core, _, _) = started("rest-back", true);
    let face = Some(NAME);
    (core.model().lock().unwrap().scene).set_output_owner("VIRTUAL-1", face);
    core.respond(|method, _| (method == "output.add").then(|| json!(screen("VIRTUAL-1", 9000))));
    construct.settings.value.cube_manager = "sleep 1".into();
    construct.open_cube(1, true).unwrap();
    let manager = construct.face_manager();
    construct.clients.insert(manager.clone());
    claims(&core, &manager);
    construct.sync_rests().unwrap();
    let look = |construct: &mut Construct| {
        construct.rests.looks = construct.rests.looks.map(|_| std::time::Instant::now());
        construct.after_event().unwrap();
    };
    look(&mut construct);
    assert!(!has(&core.model(), ROOM), "the screen is taken");
    gives_its_claim_up(&core, &manager);
    look(&mut construct);
    assert!(has(&core.model(), ROOM), "the room is back");
}

/// The person wrote in mc on the second screen when the construct on the
/// first one started again: it took the keyboard, and their words walked
/// them through the room.
#[test]
fn a_restart_leaves_the_keyboard_with_another_look() {
    for (case, inside, theirs) in [
        ("walk", false, Some("mc")),
        ("inside", true, Some("mc")),
        ("beside-xp", false, Some("xp")),
        ("own", false, None),
    ] {
        let (mut construct, core, _, _) = started(&format!("keys-{case}"), true);
        chora_kit::testing::surface(&core.model(), "s1");
        let opens = chora_kit::testing::created("s1", None);
        construct.event(opens).unwrap();
        if inside {
            construct.fly_in(0).unwrap();
            construct.land_now().unwrap();
        }
        if let Some(look) = theirs {
            claims(&core, look);
            chora_kit::testing::surface(&core.model(), "letter");
            let attach = Command::Attach {
                surface: "letter".into(),
                parent: look.into(),
            };
            let focus = vec![
                attach,
                Command::FocusNode { node: None },
                chora_kit::wm::focus::give("letter"),
            ];
            core.connect(look).apply(focus).unwrap();
        }
        drop(construct);
        let asked = core.model().lock().unwrap().focuses.len();
        let mut again = on(&core, &format!("keys-again-{case}"));
        again.start().unwrap();
        assert_eq!(again.inside().is_some(), inside, "{case}");
        let model = core.model();
        let model = model.lock().unwrap();
        let has = (model.scene.focused_surface(), model.scene.focused_node());
        let wanted = if theirs.is_some() {
            (Some("letter"), None)
        } else {
            (None, Some(crate::LOOK))
        };
        assert_eq!(has, wanted, "{case}");
        assert!(
            theirs.is_none() || model.focuses.len() == asked,
            "{case}: nor for a moment"
        );
    }
}

/// The first screen got smaller, and the other two moved. A window manager
/// that was busy right then still claimed the place where its screen had
/// been, which the third one had now: that one stayed black.
#[test]
fn a_screen_that_moves_under_an_old_claim_has_its_room() {
    let (mut construct, core, screens, _) = started("rest-moved", true);
    plug(&mut construct, &screens, screen("three", 1600));
    construct.clients.insert("own".into());
    claims(&core, "own");
    construct.sync_rests().unwrap();
    construct.rests.comers.clear();
    construct.rests.looks = None;
    let moved = |to: [i32; 2]| {
        let mut listed = screens.lock().unwrap();
        for (output, x) in listed.iter_mut().skip(1).zip(to) {
            output.position[0] = x;
        }
        listed[1].clone()
    };
    let output = moved([0, 800]);
    construct.event(Event::OutputChanged { output }).unwrap();
    let three = "construct-rest-three-construct";
    assert!(!has(&core.model(), three), "the old claim lies over it");
    let claim = PropsUpdate {
        claim: Some(Some([0.0, 0.0, 800.0, 600.0])),
        ..PropsUpdate::default()
    };
    (core.connect("own").apply(vec![update("own", claim)])).unwrap();
    construct.rests.looks = construct.rests.looks.map(|_| std::time::Instant::now());
    construct.after_event().unwrap();
    assert!(has(&core.model(), three), "its room is back");
    assert!(!has(&core.model(), ROOM), "the other one is taken");
}

/// A window manager leaves its screen free as it goes: with its claim,
/// which the core keeps for a while, with a claim that it gave up before,
/// and a known look also with one that came while another one had the
/// screen, which the construct did not see.
#[test]
fn a_window_manager_that_goes_leaves_its_screen_free() {
    for (case, goes) in [("kept", "own"), ("given-up", "own"), ("unseen", "xp")] {
        let (mut construct, core, _, _) = started(&format!("rest-free-{case}"), true);
        let name = "own".to_owned();
        (construct.event(Event::ClientConnected { name })).unwrap();
        claims(&core, "own");
        construct.rests.looks = Some(std::time::Instant::now());
        construct.after_event().unwrap();
        assert!(!has(&core.model(), ROOM), "{case}: the screen is taken");
        if case == "unseen" {
            let name = "xp".to_owned();
            construct.event(Event::ClientConnected { name }).unwrap();
            xp_claims(&core);
        }
        if case != "kept" {
            gives_its_claim_up(&core, "own");
        }
        let name = goes.to_owned();
        (construct.event(Event::ClientDisconnected { name })).unwrap();
        assert!(has(&core.model(), ROOM), "{case}: the room is back");
    }
}

/// A client that asks one thing and goes, as each `choractl` does, frees
/// no screen, so the construct does not read the whole scene for it: a few
/// such reads in a second would hold up what the person does.
#[test]
fn a_client_without_a_claim_that_goes_costs_nothing() {
    let (mut construct, core, _, _) = started("rest-asks", true);
    let asked = core.record(|method, params| Some(format!("{method} {params}")));
    for _ in 0..3 {
        let name = "agent".to_owned();
        (construct.event(Event::ClientConnected { name: name.clone() })).unwrap();
        construct.event(Event::ClientDisconnected { name }).unwrap();
    }
    let asked = asked.lock().unwrap().clone();
    let whole = |line: &&String| line.contains(r#""selector":"*""#);
    assert_eq!(asked.iter().filter(whole).count(), 0, "{asked:?}");
    assert!(construct.rests.shows("two"));
}

#[test]
fn a_screen_that_comes_back_has_its_camera_where_it_stood() {
    let (mut construct, core, screens, _) = started("other-screen-back", false);
    plug(&mut construct, &screens, screen("two", 800));
    assert!(has(&core.model(), ROOM));
    construct.rests.list[0].pose.x = 77.0;
    unplug(&mut construct, &screens, "two");
    assert!(!has(&core.model(), ROOM));
    plug(&mut construct, &screens, screen("two", 800));
    assert!((construct.rests.list[0].pose.x - 77.0).abs() < 1e-9);
}

#[test]
fn the_camera_in_use_takes_the_other_screen_when_its_own_goes() {
    let (mut construct, core, screens, _) = started("other-screen-lost", true);
    with_window(&mut construct, &core);
    unplug(&mut construct, &screens, "one");
    assert!(!has(&core.model(), ROOM));
    let space = node(&core, NAME).unwrap();
    assert_eq!(space.parent.as_deref(), Some("screen:two"));
    assert_eq!(node(&core, "s1").unwrap().owner.as_deref(), Some(NAME));
}

/// The core refuses a transaction that removes a node twice.
#[test]
fn a_node_goes_with_its_parent() {
    let group =
        |id: &str, parent: &str| create(id, NodeKind::Group, parent, PropsUpdate::default());
    let had = twins(
        "two",
        vec![group("a", "screen:two"), group("b", "a"), group("c", "a")],
    );
    let wanted = twins("two", vec![group("a", "screen:two")]);
    let gone = |commands: Vec<Command>| -> Vec<String> {
        let ids = commands.into_iter().filter_map(|c| match c {
            Command::Remove { id, .. } => Some(id),
            _ => None,
        });
        ids.collect()
    };
    let children = ["construct-rest-two-b", "construct-rest-two-c"];
    assert_eq!(gone(changes(&had, &wanted)), children);
    assert_eq!(gone(changes(&had, &[])), ["construct-rest-two-a"]);
    assert_eq!(changes(&had, &had), []);
}

#[test]
fn a_construct_that_starts_takes_away_every_room_that_one_left() {
    let (construct, core, screens, _) = started("other-screen-left", true);
    drop(construct);
    let left = create(
        "construct-rest-one-construct",
        NodeKind::Group,
        "screen:one",
        PropsUpdate::default(),
    );
    core.connect(NAME).apply(vec![left]).unwrap();
    let mut again = on(&core, "other-screen-again");
    again.start().unwrap();
    assert!(!has(&core.model(), "construct-rest-one-construct"));
    assert!(has(&core.model(), ROOM));
    drop(screens);
}

/// A look that has the screen since before claims it anew when it comes
/// back, after the construct heard of it.
#[test]
fn a_look_that_was_there_gets_its_screen_back_after_a_replug() {
    let (mut construct, core, screens, _) = started("other-screen-replug", false);
    construct.clients.insert("xp".into());
    plug(&mut construct, &screens, screen("two", 800));
    assert!(has(&core.model(), ROOM), "no claim yet");
    xp_claims(&core);
    construct.after_event().unwrap();
    assert!(!has(&core.model(), ROOM));
}

#[test]
fn the_camera_in_use_goes_to_a_free_screen_before_a_claimed_one() {
    let (mut construct, core, screens, _) = started("other-screen-free", true);
    plug(&mut construct, &screens, screen("three", 1600));
    construct.clients.insert("xp".into());
    xp_claims(&core);
    unplug(&mut construct, &screens, "one");
    assert_eq!(construct.output.as_ref().unwrap().name, "three");
    assert!(!has(&core.model(), ROOM));
}

#[test]
fn the_rooms_lose_and_regain_their_shaders_with_the_space() {
    let (mut construct, core, _, applied) = started("other-screen-plain", true);
    with_window(&mut construct, &core);
    let floor = "construct-rest-two-construct-mirrors";
    construct.shaders_gone().unwrap();
    assert!(!node(&core, floor).unwrap().props.visible);
    applied.lock().unwrap().clear();
    construct.shaders_back().unwrap();
    construct.frame().unwrap();
    assert!(node(&core, floor).unwrap().props.visible);
    let lines = applied.lock().unwrap();
    let shaded =
        |l: &String| l.contains("construct-rest-two-construct-fog") && l.contains("fog.frag");
    assert!(lines.iter().any(shaded), "the fog has its shader again");
}

#[test]
fn the_room_names_its_panes_and_none_while_the_names_are_hidden() {
    let (mut construct, core, _, applied) = started("other-screen-names", true);
    with_window(&mut construct, &core);
    let name = "construct-rest-two-construct-label-0-text";
    let shown = node(&core, name).expect("a name").props.text;
    assert_eq!(shown.as_deref(), Some(construct.pane_title(0).as_str()));
    let before = rests(&applied);
    construct.frame().unwrap();
    assert_eq!(rests(&applied), before, "a still room");
    let file = construct.settings.file().to_owned();
    chora_kit::testing::set_system(&mut construct, &file, "appearance.text_size", 125);
    construct.frame().unwrap();
    let group = node(&core, name.trim_end_matches("-text")).expect("its group");
    let scale = group.props.transform.scale_2d().map(|(scale, _)| scale);
    assert_eq!(scale, Some(1.25), "in the text size of the person");
    construct.settings.value.labels = false;
    construct.frame().unwrap();
    assert!(!has(&core.model(), name));
}

#[test]
fn the_view_of_all_windows_changes_no_other_room() {
    let (mut construct, core, _, _) = started("other-screen-overview", true);
    with_window(&mut construct, &core);
    let looks = |core: &FakeCore| {
        let pane = node(core, "construct-rest-two-construct-pane-s1").unwrap();
        let fog = node(core, "construct-rest-two-construct-fog").unwrap();
        (pane.props.effects, fog.props.uniforms)
    };
    let before = looks(&core);
    construct.pose.x = 3000.0;
    construct.toggle_overview().unwrap();
    construct.frame().unwrap();
    assert_eq!(looks(&core).1, before.1);
    let haze = |looks: &(Vec<chora_scene::ShaderEffect>, _)| looks.0[0].uniforms["fade"].clone();
    let (was, now): ((_, ()), (_, ())) = ((before.0, ()), (looks(&core).0, ()));
    assert_eq!(haze(&now), haze(&was));
}

#[test]
fn a_step_of_the_camera_in_use_computes_no_other_room() {
    let (mut construct, core, _, _) = started("other-screen-steps", true);
    with_window(&mut construct, &core);
    let name = "construct-rest-two-construct-label-0-text";
    construct.settings.value.labels = false;
    let to = Pose {
        x: 40.0,
        ..construct.pose
    };
    construct.glide_to(to, 60_000.0, None);
    construct.step_glide().unwrap();
    assert!(
        has(&core.model(), name),
        "the step looked at the other room"
    );
    construct.land_now().unwrap();
    assert!(!has(&core.model(), name), "the end of the way draws it");
}

#[test]
fn a_step_that_moves_the_focus_shows_it_in_the_other_room() {
    let (mut construct, core, _, _) = started("other-screen-focus", true);
    with_window(&mut construct, &core);
    let looks = || node(&core, "construct-rest-two-construct-pane-s1").map(|n| n.props.effects);
    let before = looks();
    construct.pose.yaw = std::f64::consts::PI;
    construct.camera_frame().unwrap();
    assert_ne!(looks(), before);
}

#[test]
fn a_new_title_of_a_window_shows_in_the_other_room() {
    let (mut construct, core, _, _) = started("other-screen-title", true);
    with_window(&mut construct, &core);
    let info = chora_scene::SurfaceInfo {
        title: Some("Letter".into()),
        ..Default::default()
    };
    core.model()
        .lock()
        .unwrap()
        .scene
        .set_surface_info("s1", info);
    let changed = Event::SurfaceChanged {
        surface: "s1".into(),
        app_id: None,
        title: Some("Letter".into()),
        size: None,
        decoration: None,
        parent: None,
        fixed: false,
    };
    construct.event(changed).unwrap();
    let name = node(&core, "construct-rest-two-construct-label-0-text").expect("a name");
    assert_eq!(name.props.text.as_deref(), Some("Letter"));
}
