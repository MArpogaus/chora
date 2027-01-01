//! Tests of the change of the screen in use: by a click on a resting room,
//! by key, and while something still moves or is held.

use chora_kit::{runtime::Plugin, testing::has};
use chora_scene::{Event, OutputInfo, SurfaceInfo};
use serde_json::json;

use crate::{
    Construct, Drag, NAME,
    config::Own,
    rest::tests::{node, plug, screen, started, with_window},
    space::Pose,
};

const ROOM_ONE: &str = "construct-rest-one-construct";
const ROOM_TWO: &str = "construct-rest-two-construct";
const PICTURE: &str = "construct-rest-two-construct-pane-s1-source";
const FLOOR: &str = "construct-rest-two-construct-look";

/// A press on `node` and its release, `by` pixels to the right.
pub(crate) fn click(construct: &mut Construct, node: &str, by: f64) {
    for (event, x) in [("pointer.pressed", 400.0), ("pointer.released", 400.0 + by)] {
        let at = [x, 300.0];
        let event = json!({"event": event, "node": node, "button": 272, "position": at,
            "local": at, "modifiers": [], "time": 0});
        let event: Event = serde_json::from_value(event).unwrap();
        construct.event(event).unwrap();
    }
}

/// Lets the glides end: each runs its frames at once.
pub(crate) fn settle(construct: &mut Construct) {
    for _ in 0..8 {
        if let Some(glide) = construct.glide.as_mut() {
            glide.ms = 0.0;
        }
        construct.moving_frame().unwrap();
        construct.follow_the_wish().unwrap();
    }
}

pub(crate) fn used(construct: &Construct) -> &str {
    construct.output.as_ref().unwrap().name.as_str()
}

#[test]
fn a_click_on_the_other_room_changes_the_two_cameras() {
    let (mut construct, core, _, _) = started("change-click", true);
    with_window(&mut construct, &core);
    let far = construct.rests.pose_of("two").unwrap();
    construct.pose.x = 50.0;
    let here = construct.pose;
    click(&mut construct, FLOOR, 0.0);
    assert_eq!(used(&construct), "two");
    assert_eq!(construct.pose, far, "it stands where the camera stood");
    assert_eq!(construct.rests.pose_of("one"), Some(here));
    let model = core.model();
    let space = node(&core, NAME).unwrap();
    assert_eq!(space.parent.as_deref(), Some("screen:two"));
    assert!(has(&model, ROOM_ONE));
    assert!(!has(&model, ROOM_TWO));
    assert!(construct.core_focus.is_none(), "the floor is no window");
    assert_eq!(
        node(&core, "s1").unwrap().parent.as_deref(),
        Some("construct-pane-s1")
    );
}

/// The screen that the person leaves belongs to mc: a room over it would
/// hide the program that has the keyboard. It is back when mc goes.
#[test]
fn the_screen_of_another_look_gets_no_room_as_the_person_leaves_it() {
    let (mut construct, core, _, _) = started("change-claimed", true);
    construct.clients.insert("mc".into());
    let claim = chora_scene::PropsUpdate {
        claim: Some(Some([0.0, 0.0, 800.0, 600.0])),
        ..chora_scene::PropsUpdate::default()
    };
    let root = crate::panes::create("mc", chora_scene::NodeKind::Group, "root", claim);
    core.connect("mc").apply(vec![root]).unwrap();
    click(&mut construct, FLOOR, 0.0);
    assert_eq!(used(&construct), "two");
    assert!(!has(&core.model(), ROOM_ONE), "the screen is mc's");
    let name = "mc".to_owned();
    (construct.event(Event::ClientDisconnected { name })).unwrap();
    assert!(has(&core.model(), ROOM_ONE), "mc went");
}

#[test]
fn a_click_on_a_picture_gives_its_window_the_keyboard() {
    let (mut construct, core, _, applied) = started("change-picture", true);
    with_window(&mut construct, &core);
    let gives = |applied: &chora_kit::testing::Log| {
        let lines = applied.lock().unwrap();
        lines
            .iter()
            .filter(|l| l.contains(r#""focus":{"surface":"s1"}"#))
            .count()
    };
    let before = gives(&applied);
    click(&mut construct, PICTURE, 0.0);
    assert_eq!(used(&construct), "two");
    assert_eq!(gives(&applied), before + 1);
}

#[test]
fn a_drag_on_the_other_room_changes_nothing() {
    let (mut construct, core, _, _) = started("change-drag", true);
    with_window(&mut construct, &core);
    click(&mut construct, FLOOR, 40.0);
    assert_eq!(used(&construct), "one");
}

#[test]
fn the_keys_go_to_the_next_screen_and_back() {
    let (mut construct, _core, _, _) = started("change-keys", true);
    construct.screen_key(Own::NextScreen).unwrap();
    assert_eq!(used(&construct), "two");
    construct.screen_key(Own::PreviousScreen).unwrap();
    assert_eq!(used(&construct), "one");
}

#[test]
fn a_window_goes_along_to_the_next_screen() {
    let (mut construct, core, _, _) = started("change-along", true);
    with_window(&mut construct, &core);
    construct.fly_in(0).unwrap();
    settle(&mut construct);
    assert!(construct.flown.is_some());
    let stood = construct.stand();
    construct.screen_key(Own::ToNextScreen).unwrap();
    assert_eq!(
        used(&construct),
        "one",
        "the camera leaves the window first"
    );
    settle(&mut construct);
    assert_eq!(used(&construct), "two");
    assert_eq!(construct.inside().as_deref(), Some("s1"));
    let left = construct.rests.pose_of("one").unwrap();
    assert!((left.x - stood.x).hypot(left.z - stood.z) < 1.0, "{left:?}");
}

#[test]
fn the_change_waits_for_a_flight_and_a_held_hand_refuses_it() {
    let (mut construct, core, _, _) = started("change-waits", true);
    with_window(&mut construct, &core);
    let to = Pose {
        x: 300.0,
        ..Pose::default()
    };
    construct.glide_to(to, 10_000.0, None);
    construct.screen_key(Own::NextScreen).unwrap();
    construct.follow_the_wish().unwrap();
    assert_eq!(used(&construct), "one", "the flight runs");
    settle(&mut construct);
    assert_eq!(used(&construct), "two");
    assert_eq!(construct.rests.pose_of("one"), Some(to), "the flight ended");

    construct.drag = Some(Drag {
        press: [0.0; 2],
        last: [0.0; 2],
        moved: true,
    });
    construct.screen_key(Own::NextScreen).unwrap();
    construct.drag = None;
    settle(&mut construct);
    assert_eq!(used(&construct), "two", "the hand held the space");
}

#[test]
fn the_key_list_closes_as_the_screen_changes() {
    let (mut construct, _core, _, _) = started("change-help", true);
    construct.toggle_help().unwrap();
    assert!(construct.help);
    construct.screen_key(Own::NextScreen).unwrap();
    assert!(!construct.help);
    assert_eq!(used(&construct), "two");
}

#[test]
fn the_keys_of_the_screens_are_there_with_a_second_screen_only() {
    for (tag, two) in [("keys-one", false), ("keys-two", true)] {
        let (construct, _core, _, _) = started(tag, two);
        let holds = |key: &str| construct.rt.action(key).is_some();
        for key in ["Super+Ctrl+j", "Super+Ctrl+k", "Super+o"] {
            let key: chora_scene::Binding = key.parse().unwrap();
            assert_eq!(holds(&key.to_string()), two, "{key}");
        }
        let now = crate::config::Now {
            screens: construct.rests.screens(),
            ..crate::config::Now::default()
        };
        let groups = construct.settings.value.help_groups(&now);
        assert_eq!(groups.iter().any(|g| g.head == "Screens"), two);
    }
}

#[test]
fn the_room_keeps_its_size_when_the_screen_changes() {
    let (mut construct, core, screens, _) = started("change-size", false);
    let mut wide = chora_kit::testing::output("two");
    (wide.position, wide.size) = ([800, 0], [2560, 1440]);
    screens.lock().unwrap().push(wide.clone());
    construct
        .event(Event::OutputChanged { output: wide })
        .unwrap();
    let before = construct.radius();
    construct.screen_key(Own::NextScreen).unwrap();
    assert_eq!(used(&construct), "two");
    assert!((construct.radius() - before).abs() < 1e-9);
    assert!(has(&core.model(), ROOM_ONE));
}

/// What starts while the change waits does not come along half.
#[test]
fn a_hand_or_a_walk_that_starts_meanwhile_stays_on_its_screen() {
    let (mut construct, _core, _, _) = started("change-meanwhile", true);
    construct.glide_to(Pose::default(), 10_000.0, None);
    construct.screen_key(Own::NextScreen).unwrap();
    construct.drag = Some(Drag {
        press: [0.0; 2],
        last: [0.0; 2],
        moved: false,
    });
    settle(&mut construct);
    assert_eq!(used(&construct), "one", "the hand holds the space");
    construct.drag = None;
    settle(&mut construct);
    assert_eq!(used(&construct), "one", "the wish is gone");

    construct.glide_to(Pose::default(), 10_000.0, None);
    construct.screen_key(Own::NextScreen).unwrap();
    construct.stride_press("w", Own::Forward);
    construct.toggle_help().unwrap();
    settle(&mut construct);
    assert_eq!(used(&construct), "two");
    assert!(construct.stride.is_none() && !construct.help);
}

#[test]
fn no_window_out_of_sight_keeps_the_keyboard_after_the_change() {
    let (mut construct, core, _, _) = started("change-unseen", true);
    with_window(&mut construct, &core);
    construct
        .event(chora_kit::testing::focus_changed(Some("s1")))
        .unwrap();
    assert!(construct.keys_with_pane());
    construct.rests.turn("two", std::f64::consts::PI);
    construct.screen_key(Own::NextScreen).unwrap();
    assert!(construct.walk_keys && construct.core_focus.is_none());
}

/// The core tells of no focus when the window had it before.
#[test]
fn a_clicked_picture_holds_the_keys_of_a_window_at_once() {
    let (mut construct, core, _, _) = started("change-grabs", true);
    with_window(&mut construct, &core);
    construct.glide_to(Pose::default(), 10_000.0, None);
    click(&mut construct, PICTURE, 0.0);
    settle(&mut construct);
    assert!(construct.keys_with_pane());
    let fly_out = construct.settings.value.fly_out.clone();
    assert!(construct.rt.action(&fly_out).is_some(), "{fly_out} is held");
}

#[test]
fn a_launcher_window_comes_to_the_middle_of_the_next_screen_with_the_keyboard() {
    let (mut construct, core, screens, applied) = started("change-launcher", false);
    let wide = OutputInfo {
        size: [1600, 900],
        ..screen("two", 800)
    };
    plug(&mut construct, &screens, wide);
    let info = SurfaceInfo {
        size: Some([400, 300]),
        ..SurfaceInfo::default()
    };
    core.model().lock().unwrap().scene.add_surface("s9", info);
    construct.show_launcher("s9").unwrap();
    construct.resize("s9", [400.0, 300.0]).unwrap();
    let place = || node(&core, "s9").unwrap().props.transform.translation_2d();
    assert_eq!(place(), (200.0, 150.0));
    applied.lock().unwrap().clear();
    construct.screen_key(Own::NextScreen).unwrap();
    assert_eq!(used(&construct), "two");
    assert_eq!(place(), (600.0, 300.0));
    let lines = applied.lock().unwrap();
    let last = lines.iter().rfind(|l| l.contains(r#""focus"#)).unwrap();
    assert!(last.contains(r#""surface":"s9""#), "{last}");
}
