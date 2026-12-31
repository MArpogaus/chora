//! Unit tests of the view of all windows at once, on a fake core.

use super::*;
use crate::lifecycle::tests::flavor;
use chora_kit::{
    runtime::Plugin,
    testing::{FakeCore, created, focus_changed, output, surface},
};
use chora_scene::ipc::PressState;

/// The windows `s1`, `s2`, ... in the space, round the person.
fn room(tag: &str, windows: usize) -> (Construct, FakeCore) {
    let core = FakeCore::start();
    let mut construct = flavor(&core, tag);
    let mut large = output("test");
    large.size = [1280, 800];
    let event = Event::OutputChanged { output: large };
    construct.event(event).unwrap();
    for n in 1..=windows {
        let id = format!("s{n}");
        surface(&core.model(), &id);
        construct.event(created(&id, None)).unwrap();
        let spot = construct.beside_spot(Pose::default());
        let pane = construct.panes.last_mut().unwrap();
        pane.size = [construct.lens.w, construct.lens.h];
        if n > 1 {
            (pane.at, pane.yaw) = spot;
        }
    }
    construct.unfilled.clear();
    construct.comes.clear();
    (construct, core)
}

fn key(construct: &mut Construct, key: &str, modifiers: &[&str]) {
    let event = Event::NodeKey {
        node: LOOK.into(),
        key: key.into(),
        code: 0,
        state: PressState::Pressed,
        modifiers: modifiers.iter().map(|m| (*m).to_owned()).collect(),
        text: None,
        injected: false,
    };
    construct.event(event).unwrap();
}

/// The flight ends: the camera is where it went.
fn lands(construct: &mut Construct) {
    let into = construct.glide.take().map(|glide| {
        construct.pose = glide.to;
        glide.into
    });
    if let Some(Some(into)) = into {
        construct.snap(into).unwrap();
    }
    construct.frame().unwrap();
}

/// Whether every pane is whole on the screen and none lies behind another.
fn all_show(construct: &Construct) -> bool {
    let pose = construct.pose;
    (construct.panes.iter().enumerate()).all(|(k, pane)| {
        let [left, top, right, bottom] = construct.screen_box_of(pane);
        let whole = left >= 0.0 && right <= construct.lens.w;
        whole && top >= 0.0 && bottom <= construct.lens.h && !construct.lies_behind(&pose, k)
    })
}

/// How many panes have a name that shows.
fn named(construct: &Construct) -> usize {
    let shows = |label: &&crate::labels::Label| label.level > 0.0;
    construct.labels.values().filter(shows).count()
}

/// Every window shows whole and none lies behind another, for as many as a
/// person has open; none moves for it. Up to six show their front and their
/// name; of more that stand all round the person some show their back.
#[test]
fn every_window_is_in_view_and_none_moves() {
    for windows in [1, 3, 6, 12] {
        let (mut construct, _core) = room(&format!("overview-{windows}"), windows);
        let stands = |c: &Construct| -> Vec<_> { c.panes.iter().map(Pane::spot).collect() };
        let before = stands(&construct);
        key(&mut construct, "w", &["Super"]);
        lands(&mut construct);
        assert!(all_show(&construct), "{windows} windows");
        assert!(construct.backs.is_empty(), "a back shows too");
        let (hidden, names) = (construct.hidden_from(&construct.pose), named(&construct));
        assert!(windows > 6 || (hidden, names) == (0, windows), "{windows}");
        assert_eq!(stands(&construct), before);
    }
}

/// The names of all windows at once show in the text size of the person,
/// each in a place of its own.
#[test]
fn the_names_of_all_windows_take_the_text_size() {
    let (mut construct, _core) = room("overview-text-size", 3);
    let file = construct.settings.file().to_owned();
    chora_kit::testing::set_system(&mut construct, &file, "appearance.text_size", 150);
    key(&mut construct, "w", &["Super"]);
    lands(&mut construct);
    assert_eq!(construct.hidden_from(&construct.pose), 0);
    let line = chora_kit::glass::Type::Text.face().line * 1.5;
    let shown = construct.labels.values().filter(|label| label.level > 0.0);
    let heights: Vec<f64> = shown.map(|label| label.place[3] - label.place[1]).collect();
    assert_eq!(heights, [line; 3]);
}

/// The person at a place of their own among three windows.
fn standing(tag: &str) -> (Construct, FakeCore, Pose) {
    let (mut construct, core) = room(tag, 3);
    let stand = Pose {
        x: 120.0,
        z: 40.0,
        ..Pose::default()
    };
    construct.pose = stand;
    (construct, core, stand)
}

/// The key and Escape go back to the place in the walk; a window that opens
/// meanwhile stands as seen from there.
#[test]
fn the_key_and_escape_go_back_to_the_place_in_the_walk() {
    for (back, modifiers) in [("w", vec!["Super"]), ("Escape", vec![])] {
        let (mut construct, _core, stand) = standing(&format!("overview-walk-{back}"));
        key(&mut construct, "w", &["Super"]);
        lands(&mut construct);
        assert_eq!(construct.stand(), stand);
        key(&mut construct, back, &modifiers);
        assert!(construct.overview.is_none());
        assert_eq!(construct.target(), stand);
    }
}

/// From a window the way back leads into it again, and it has the keyboard.
#[test]
fn escape_goes_back_into_the_window_that_the_person_was_in() {
    let (mut construct, core, stand) = standing("overview-pane");
    construct.fly_in(1).unwrap();
    lands(&mut construct);
    construct.event(focus_changed(Some("s2"))).unwrap();
    construct.toggle_overview().unwrap();
    lands(&mut construct);
    assert_eq!(construct.inside(), None);
    key(&mut construct, "Escape", &[]);
    let last = core.model().lock().unwrap().focuses.last().cloned();
    assert_eq!(construct.inside().as_deref(), Some("s2"));
    assert_eq!(last, Some(Some("s2".into())), "it has the keys");
    assert_eq!(
        construct.stand(),
        stand,
        "and the step out of it is as before"
    );
}

/// Tab marks the next window from left to right, Return flies into the
/// marked one, and the step out of it goes to where the person stood. The
/// keys of the walk move nothing.
#[test]
fn tab_and_return_fly_into_a_window() {
    let (mut construct, _core) = room("overview-tab", 3);
    key(&mut construct, "w", &["Super"]);
    lands(&mut construct);
    let everything = construct.pose;
    key(&mut construct, "d", &[]);
    assert_eq!(construct.target(), everything, "no walk from here");
    let row = construct.in_a_row();
    construct.mark(Some(row[2])).unwrap();
    key(&mut construct, "Tab", &[]);
    assert_eq!(construct.focus(), Some(row[0]), "round to the left one");
    key(&mut construct, "Tab", &["Shift"]);
    assert_eq!(construct.focus(), Some(row[2]));
    key(&mut construct, "Return", &[]);
    let chosen = construct.panes[row[2]].source.clone();
    assert_eq!(construct.inside(), Some(chosen));
    lands(&mut construct);
    construct.fly_out().unwrap();
    let target = construct.target();
    assert_eq!([target.x, target.z, target.y], [0.0; 3]);
}

/// A click on a window flies into it; one on the empty space does nothing.
#[test]
fn a_click_flies_into_a_window() {
    let (mut construct, _core) = room("overview-click", 3);
    key(&mut construct, "w", &["Super"]);
    lands(&mut construct);
    let press = |node: &str, position| Event::PointerPressed {
        node: node.into(),
        button: BTN_LEFT,
        position,
        local: [0.0; 2],
        modifiers: Vec::new(),
        injected: false,
    };
    construct.event(press(LOOK, [2.0, 2.0])).unwrap();
    assert!(construct.overview.is_some() && construct.drag.is_none());
    construct.event(press("s3", [0.0; 2])).unwrap();
    assert_eq!(construct.inside().as_deref(), Some("s3"));
}

/// A window that closes leaves the view of the others, and the last one
/// ends it.
#[test]
fn the_view_follows_the_windows() {
    let (mut construct, _core) = room("overview-follows", 2);
    key(&mut construct, "w", &["Super"]);
    for (surface, stays) in [("s2", true), ("s1", false)] {
        let surface = surface.to_owned();
        let gone = Event::SurfaceDestroyed { surface };
        construct.event(gone).unwrap();
        assert_eq!(construct.overview.is_some(), stays);
    }
    assert_eq!(construct.target(), Pose::default());
}

/// Another output, and a pane that moves, are in view again.
#[test]
fn the_view_follows_the_output_and_the_room() {
    let (mut construct, _core) = room("overview-output", 3);
    key(&mut construct, "w", &["Super"]);
    lands(&mut construct);
    let mut wide = output("test");
    wide.size = [1920, 1080];
    let event = Event::OutputChanged { output: wide };
    construct.event(event).unwrap();
    construct.panes[0].at = [-4000.0, 5000.0];
    construct.after_event().unwrap();
    lands(&mut construct);
    assert!(all_show(&construct));
}

/// The wheel and the other buttons neither walk nor give a small window the
/// keyboard, and nothing opens over a pane in the hand.
#[test]
fn nothing_else_ends_the_view_by_accident() {
    let (mut construct, core) = room("overview-accident", 2);
    construct.moving = Some(crate::Moving::starting("probe", [0.0; 2], [0.0; 2], 0.0));
    key(&mut construct, "w", &["Super"]);
    assert!(construct.overview.is_none(), "a pane is in the hand");
    construct.moving = None;
    key(&mut construct, "w", &["Super"]);
    lands(&mut construct);
    let focuses = |core: &FakeCore| core.model().lock().unwrap().focuses.len();
    let (pose, before) = (construct.pose, focuses(&core));
    for event in [
        serde_json::json!({"event": "pointer.scroll", "node": LOOK, "position": [10.0, 10.0],
            "dx": 0.0, "dy": 120.0, "discrete": [0.0, 1.0], "source": "wheel", "modifiers": []}),
        serde_json::json!({"event": "pointer.pressed", "node": "s1", "button": 273,
            "position": [10.0, 10.0], "local": [1.0, 1.0], "modifiers": []}),
    ] {
        construct
            .event(serde_json::from_value(event).unwrap())
            .unwrap();
    }
    assert!(construct.overview.is_some());
    assert_eq!(construct.target(), pose);
    assert_eq!(focuses(&core), before);
}

/// The cube may close while the person looks at everything from its face:
/// the way back then leads to the place before it, with no error.
#[test]
fn the_way_back_to_a_face_that_went_is_the_place_before_it() {
    let (mut construct, _core) = room("overview-no-cube", 1);
    construct.look_at_everything(Pose::default(), From::Face);
    construct.leave_overview().unwrap();
    assert_eq!(construct.target(), Pose::default());
}

/// Each step of a pane in the hand began the flight of the camera anew, and
/// the pane drifted from the pointer.
#[test]
fn the_view_waits_for_the_end_of_a_drag() {
    let (mut construct, _core) = room("overview-drag", 3);
    key(&mut construct, "w", &["Super"]);
    lands(&mut construct);
    construct.moving = Some(crate::Moving::starting("probe", [0.0; 2], [0.0; 2], 0.0));
    construct.panes[0].at = [-4000.0, 5000.0];
    construct.after_event().unwrap();
    assert!(construct.glide.is_none(), "a pane is in the hand");
    construct.moving = None;
    construct.after_event().unwrap();
    lands(&mut construct);
    assert!(all_show(&construct));
}

/// The user Hanna (12-31): the click that chose a window also went into its
/// program, where it moved the cursor of a letter and may press a button.
/// A clear sheet lies over each window while all show, and only then.
#[test]
fn a_click_that_chooses_a_window_reaches_no_program() {
    let (mut construct, core) = room("overview-sheets", 3);
    let sheets = |core: &FakeCore| {
        let model = core.model();
        let model = model.lock().unwrap();
        let sheet = |n: &usize| {
            model
                .scene
                .node(&format!("construct-pane-s{n}-sheet"))
                .is_some()
        };
        (1..=3).filter(sheet).count()
    };
    construct.after_event().unwrap();
    assert_eq!(sheets(&core), 0, "in the walk");
    key(&mut construct, "w", &["Super"]);
    construct.after_event().unwrap();
    assert_eq!(sheets(&core), 3);
    lands(&mut construct);
    let node = format!("{}-sheet", construct.panes[2].node());
    construct
        .event(Event::PointerPressed {
            node,
            button: BTN_LEFT,
            position: [10.0; 2],
            local: [10.0; 2],
            modifiers: Vec::new(),
            injected: false,
        })
        .unwrap();
    construct.after_event().unwrap();
    assert_eq!(sheets(&core), 0, "the window is chosen");
    lands(&mut construct);
    assert_eq!(construct.inside().as_deref(), Some("s3"));
}
