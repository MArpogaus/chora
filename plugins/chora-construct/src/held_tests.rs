//! Tests of a window in full view on a screen that is not in use.

use chora_kit::{
    runtime::Plugin,
    testing::{FakeCore, has},
};
use chora_scene::Event;
use serde_json::json;

use crate::{
    Construct, FRONT, LOOK, NAME,
    config::Own,
    rest::tests::{Screens, add_window, node, on, screen, started, unplug, with_window},
    screens::tests::{click, settle, used},
};

const REST_FRONT: &str = "construct-rest-one-construct-front";
const PICTURE: &str = "construct-pane-s1-held";

/// `s1` in full view on the screen `one` and `s2` on `two`, which is the
/// one in use.
fn both(tag: &str) -> (Construct, FakeCore, Screens) {
    let (mut construct, core, screens, _) = started(tag, true);
    with_window(&mut construct, &core);
    add_window(&mut construct, &core, "s2", [900.0, 2000.0]);
    fly(&mut construct, 0);
    key(&mut construct, Own::NextScreen);
    assert_eq!(used(&construct), "two");
    fly(&mut construct, 1);
    (construct, core, screens)
}

fn fly(construct: &mut Construct, i: usize) {
    construct.fly_in(i).unwrap();
    settle(construct);
    assert!(construct.flown.is_some());
}

fn key(construct: &mut Construct, own: Own) {
    construct.screen_key(own).unwrap();
    settle(construct);
}

fn parent(core: &FakeCore, id: &str) -> String {
    node(core, id).unwrap().parent.unwrap_or_default()
}

#[test]
fn a_window_in_full_view_stays_itself_on_the_screen_that_the_person_leaves() {
    let (_construct, core, _) = both("held-both");
    assert_eq!(parent(&core, "s1"), REST_FRONT);
    assert_eq!(parent(&core, "s2"), FRONT);
    assert_eq!(parent(&core, NAME), "screen:two");
    assert!(
        has(&core.model(), PICTURE),
        "the room shows it as a picture"
    );
    let floor = "construct-rest-one-construct-look";
    assert!(!node(&core, floor).unwrap().props.visible);
    let place = node(&core, "s1").unwrap().props.transform.translation_2d();
    assert_eq!(
        place,
        (80.0, 100.0),
        "640 by 400 in the middle of 800 by 600"
    );
}

#[test]
fn the_window_comes_with_the_space_as_the_person_goes_back() {
    let (mut construct, core, _) = both("held-back");
    key(&mut construct, Own::NextScreen);
    assert_eq!(used(&construct), "one");
    assert_eq!(construct.inside().as_deref(), Some("s1"));
    assert_eq!(parent(&core, "s1"), FRONT);
    assert_eq!(parent(&core, "s2"), "construct-rest-two-construct-front");
    assert!(!has(&core.model(), PICTURE));
    assert!(!node(&core, LOOK).unwrap().props.visible);
    assert_eq!(
        construct.core_focus.as_deref(),
        Some("s1"),
        "it has the keys"
    );
}

/// The core tells of no release over a window.
#[test]
fn a_press_on_the_window_itself_makes_its_screen_the_one_in_use() {
    let (mut construct, core, _) = both("held-press");
    let place = |core: &FakeCore| node(core, "s1").unwrap().props.transform;
    let before = place(&core);
    let press = json!({"event": "pointer.pressed", "node": "s1", "button": 272,
        "position": [99, 99], "local": [9, 9], "modifiers": [], "time": 0});
    construct
        .event(serde_json::from_value(press).unwrap())
        .unwrap();
    assert_eq!(used(&construct), "one");
    assert_eq!(construct.inside().as_deref(), Some("s1"));
    assert_eq!(construct.core_focus.as_deref(), Some("s1"));
    assert_eq!(place(&core), before, "it stays under the pointer");
}

#[test]
fn a_click_on_the_picture_takes_the_window_to_this_screen() {
    let (mut construct, core, _) = both("held-take");
    let stood = construct.rests.list[0].flown.as_ref().unwrap().back;
    construct.fly_out().unwrap();
    settle(&mut construct);
    click(&mut construct, PICTURE, 0.0);
    settle(&mut construct);
    assert_eq!(used(&construct), "two");
    assert_eq!(construct.inside().as_deref(), Some("s1"));
    assert_eq!(parent(&core, "s1"), FRONT);
    assert!(!has(&core.model(), PICTURE));
    assert_eq!(
        construct.rests.pose_of("one"),
        Some(stood),
        "it stepped back"
    );
}

#[test]
fn the_last_window_on_another_screen_changes_the_screen() {
    let (mut construct, core, _) = both("held-last");
    assert!(construct.goes_to_its_screen("s1").unwrap());
    settle(&mut construct);
    assert_eq!(used(&construct), "one");
    assert_eq!(parent(&core, "s2"), "construct-rest-two-construct-front");
    assert!(!construct.goes_to_its_screen("s1").unwrap());
}

/// A link that the person clicks opens in the browser that another screen
/// has in full view: they go there, and no window leaves its screen.
#[test]
fn a_clicked_link_goes_to_the_screen_of_the_browser() {
    let (mut construct, core, _) = both("held-link");
    construct.asked_for("s1").unwrap();
    settle(&mut construct);
    assert_eq!(used(&construct), "one");
    assert_eq!(construct.inside().as_deref(), Some("s1"));
    assert_eq!(parent(&core, "s2"), "construct-rest-two-construct-front");
}

#[test]
fn a_screen_that_goes_leaves_its_window_in_the_room() {
    let (mut construct, core, screens) = both("held-unplug");
    unplug(&mut construct, &screens, "one");
    assert_eq!(parent(&core, "s1"), "construct-pane-s1");
    assert_eq!(construct.inside().as_deref(), Some("s2"));

    let (mut construct, core, screens) = both("held-unplug-used");
    unplug(&mut construct, &screens, "two");
    assert_eq!(used(&construct), "one");
    assert_eq!(parent(&core, "s1"), "construct-pane-s1");
    assert_eq!(
        construct.inside().as_deref(),
        Some("s2"),
        "the work goes on"
    );
    for id in ["s1", "s2"] {
        assert_eq!(node(&core, id).unwrap().owner.as_deref(), Some(NAME));
    }
}

#[test]
fn a_window_that_closes_on_the_other_screen_sends_its_camera_back() {
    let (mut construct, core, _) = both("held-close");
    let stood = construct.rests.list[0].flown.as_ref().unwrap().back;
    core.model().lock().unwrap().scene.remove_surface("s1");
    let surface = "s1".to_owned();
    construct
        .event(Event::SurfaceDestroyed { surface })
        .unwrap();
    assert_eq!(construct.rests.pose_of("one"), Some(stood));
    assert!(
        node(&core, "construct-rest-one-construct-look")
            .unwrap()
            .props
            .visible
    );
    assert_eq!(construct.inside().as_deref(), Some("s2"));
}

fn names_a_screen(construct: &mut Construct, output: &str) {
    let film = Event::SurfaceRequested {
        surface: "s2".into(),
        request: chora_scene::SurfaceRequest::Fullscreen,
        output: Some(output.into()),
        asked: false,
    };
    construct.event(film).unwrap();
    settle(construct);
}

/// A presentation opens a window in full screen for the other screen: it
/// goes there with the person, and the window that they were in stays in
/// full view on its own screen, with their notes.
#[test]
fn a_window_that_names_the_other_screen_for_its_full_screen_goes_there() {
    for (inside, shown) in [(true, Some("s1")), (false, None)] {
        let (mut construct, core, _, _) = started(&format!("held-film-{inside}"), true);
        with_window(&mut construct, &core);
        fly(&mut construct, 0);
        construct.recent.noted("s1");
        if !inside {
            construct.fly_out().unwrap();
            settle(&mut construct);
        }
        add_window(&mut construct, &core, "s2", [900.0, 2000.0]);
        construct.fly_in(1).unwrap();
        names_a_screen(&mut construct, "two");
        assert_eq!(used(&construct), "two");
        assert_eq!(construct.inside().as_deref(), Some("s2"));
        assert_eq!(parent(&core, "s2"), FRONT);
        assert!(construct.full.contains_key("s2"));
        let rest = construct.rests.on("one").unwrap().window();
        assert_eq!(rest, shown, "in a window before: {inside}");
    }
}

/// A window that the person is not in, or one that names the screen it is
/// on or one that is gone, moves nobody.
#[test]
fn a_full_screen_for_another_screen_moves_nobody_else() {
    for (i, output) in [(0, "two"), (1, "one"), (1, "gone")] {
        let (mut construct, core, _, _) = started(&format!("held-film-{i}-{output}"), true);
        with_window(&mut construct, &core);
        add_window(&mut construct, &core, "s2", [900.0, 2000.0]);
        fly(&mut construct, i);
        let window = construct.inside();
        names_a_screen(&mut construct, output);
        assert_eq!(used(&construct), "one");
        assert_eq!(construct.inside(), window);
    }
}

/// The windows that a crash leaves in a resting room are taken again.
#[test]
fn a_new_construct_takes_the_window_of_a_room_that_was_left() {
    let (construct, core, _) = both("held-crash");
    drop(construct);
    let mut again = on(&core, "held-again");
    again.start().unwrap();
    for id in ["s1", "s2"] {
        assert_eq!(
            node(&core, id).unwrap().owner.as_deref(),
            Some(NAME),
            "{id}"
        );
        assert!(again.panes.iter().any(|p| p.source == id), "{id}");
    }
}

#[test]
fn a_window_that_filled_its_screen_fits_the_next_one() {
    let (mut construct, core, screens, _) = started("held-fit", true);
    let mut wide = screen("two", 800);
    wide.size = [1600, 900];
    screens.lock().unwrap()[1] = wide.clone();
    construct
        .event(Event::OutputChanged { output: wide })
        .unwrap();
    with_window(&mut construct, &core);
    construct.panes[0].size = [800.0, 600.0];
    fly(&mut construct, 0);
    key(&mut construct, Own::ToNextScreen);
    assert_eq!(used(&construct), "two");
    assert!((construct.panes[0].size[0] - 1600.0).abs() < 1e-9);
    key(&mut construct, Own::ToNextScreen);
    assert!((construct.panes[0].size[0] - 800.0).abs() < 1e-9);
    construct.panes[0].size = [1000.0, 700.0];
    key(&mut construct, Own::PreviousScreen);
    key(&mut construct, Own::PreviousScreen);
    assert!((construct.panes[0].size[0] - 1000.0).abs() < 1e-9);
    construct.fly_out().unwrap();
    settle(&mut construct);
    fly(&mut construct, 0);
    assert!(
        (construct.panes[0].size[0] - 1000.0).abs() < 1e-9,
        "made large"
    );
    construct.panes[0].size = [500.0, 300.0];
    key(&mut construct, Own::ToNextScreen);
    assert!(
        (construct.panes[0].size[0] - 500.0).abs() < 1e-9,
        "its own size"
    );
}

#[test]
fn the_state_names_the_screen_of_each_window() {
    let (construct, _core, _) = both("held-state");
    let state = construct.state_value();
    let on = |i: usize| {
        (
            state["windows"][i]["output"].clone(),
            state["windows"][i]["shown"].clone(),
        )
    };
    assert_eq!(on(0), (json!("one"), json!(true)));
    assert_eq!(on(1), (json!("two"), json!(true)));
}

/// A pane that takes no keys, such as a note, on the screen `two` beside
/// `s1` in full view on `one`, which has the keyboard.
fn with_note(tag: &str) -> (Construct, FakeCore) {
    let (mut construct, core, _, _) = started(tag, true);
    with_window(&mut construct, &core);
    add_window(&mut construct, &core, "s2", [900.0, 2000.0]);
    construct.panes[1].attached = false;
    fly(&mut construct, 0);
    construct.core_focus = Some("s1".into());
    construct.walk_keys = false;
    (construct, core)
}

#[test]
fn a_clicked_picture_that_takes_no_keys_leaves_none_on_the_other_screen() {
    let (mut construct, _core) = with_note("held-note");
    click(
        &mut construct,
        "construct-rest-two-construct-pane-s2-source",
        0.0,
    );
    settle(&mut construct);
    assert_eq!(used(&construct), "two");
    assert!(construct.walk_keys && construct.core_focus.is_none());
}

#[test]
fn a_camera_that_comes_back_into_a_note_leaves_no_keys_on_the_other_screen() {
    let (mut construct, _core) = with_note("held-into-note");
    construct.panes[1].content = crate::Content::Manager {
        manager: "xp".into(),
    };
    key(&mut construct, Own::NextScreen);
    fly(&mut construct, 1);
    key(&mut construct, Own::NextScreen);
    construct.core_focus = Some("s1".into());
    construct.walk_keys = false;
    key(&mut construct, Own::NextScreen);
    assert_eq!(construct.inside().as_deref(), Some("s2"));
    assert!(construct.walk_keys && construct.core_focus.is_none());
}

/// The keyboard goes where the camera is.
#[test]
fn a_click_on_a_picture_beside_a_window_in_full_view_flies_into_that_pane() {
    let (mut construct, _core, _) = both("held-beside");
    construct.fly_out().unwrap();
    settle(&mut construct);
    click(
        &mut construct,
        "construct-rest-one-construct-pane-s2-source",
        0.0,
    );
    settle(&mut construct);
    assert_eq!(used(&construct), "one");
    assert_eq!(construct.inside().as_deref(), Some("s2"));
}

/// A program on the screen that is not in use fills its own one.
#[test]
fn a_window_that_asks_for_full_screen_fills_the_screen_that_has_it() {
    let (mut construct, core, screens) = both("held-full");
    let mut wide = screen("one", 0);
    wide.size = [1600, 900];
    screens.lock().unwrap()[0] = wide.clone();
    construct
        .event(Event::OutputChanged { output: wide })
        .unwrap();
    construct.full_screen("s1", true).unwrap();
    assert!((construct.panes[0].size[0] - 1600.0).abs() < 1e-9);
    let place = node(&core, "s1").unwrap().props.transform.translation_2d();
    assert_eq!(place, (0.0, 0.0));
    fly(&mut construct, 0);
    assert!((construct.panes[0].size[0] - 800.0).abs() < 1e-9);
    assert!(construct.full.contains_key("s1"), "still in full screen");
}

#[test]
fn a_window_that_fills_the_other_screen_follows_its_size() {
    let (mut construct, core, screens) = both("held-resized");
    construct.size_pane(0, [800.0, 600.0]).unwrap();
    let mut wide = screen("one", 0);
    wide.size = [1600, 900];
    screens.lock().unwrap()[0] = wide.clone();
    construct
        .event(Event::OutputChanged { output: wide })
        .unwrap();
    assert!((construct.panes[0].size[0] - 1600.0).abs() < 1e-9);
    let place = node(&core, "s1").unwrap().props.transform.translation_2d();
    assert_eq!(place, (0.0, 0.0));
}

#[test]
fn a_dialog_keeps_its_own_size_on_every_screen() {
    let (mut construct, core, screens, _) = started("held-dialog", true);
    let mut wide = screen("two", 800);
    wide.size = [640, 400];
    screens.lock().unwrap()[1] = wide.clone();
    construct
        .event(Event::OutputChanged { output: wide })
        .unwrap();
    with_window(&mut construct, &core);
    construct.loose.insert("s1".into());
    fly(&mut construct, 0);
    assert!((construct.panes[0].size[0] - 640.0).abs() < 1e-9);
    assert!((construct.panes[0].size[1] - 400.0).abs() < 1e-9);
}

/// The view of all windows ends first, so that no camera is left in it.
#[test]
fn a_change_of_the_screen_ends_the_view_of_all_windows() {
    let (mut construct, core, _) = both("held-overview");
    construct.toggle_overview().unwrap();
    settle(&mut construct);
    assert!(construct.overview.is_some());
    key(&mut construct, Own::NextScreen);
    assert_eq!(used(&construct), "one");
    assert!(construct.overview.is_none());
    assert_eq!(parent(&core, "s2"), "construct-rest-two-construct-front");
    assert_eq!(construct.inside().as_deref(), Some("s1"));
}

#[test]
fn a_window_in_use_is_in_the_middle_of_the_screen_that_is_left() {
    let (mut construct, core, screens, _) = started("held-middle", true);
    let mut wide = screen("one", 0);
    wide.size = [1600, 900];
    screens.lock().unwrap()[0] = wide.clone();
    construct
        .event(Event::OutputChanged { output: wide })
        .unwrap();
    with_window(&mut construct, &core);
    fly(&mut construct, 0);
    unplug(&mut construct, &screens, "one");
    let place = node(&core, "s1").unwrap().props.transform.translation_2d();
    assert_eq!(place, (80.0, 100.0));
}

fn flown_note(core: &FakeCore, id: &str) -> bool {
    let meta = node(core, id).unwrap().props.meta;
    meta.contains_key(crate::scene::FLOWN)
}

fn resized(construct: &mut Construct, screens: &Screens, at: usize, size: [i32; 2]) {
    let mut output = screens.lock().unwrap()[at].clone();
    output.size = size;
    screens.lock().unwrap()[at] = output.clone();
    construct.event(Event::OutputChanged { output }).unwrap();
}

/// A dialog of `s1`, which `one` has in full view, as the person is on `two`.
fn dialog_opens(construct: &mut Construct, core: &FakeCore) {
    chora_kit::testing::surface(&core.model(), "s3");
    construct
        .event(chora_kit::testing::created_child("s3", "s1"))
        .unwrap();
    settle(construct);
}

#[test]
fn a_restart_brings_the_person_to_the_screen_and_the_window_of_before() {
    let (construct, core, _) = both("held-restart");
    assert!(!flown_note(&core, "s1") && flown_note(&core, "s2"));
    drop(construct);
    let mut again = on(&core, "held-restarted");
    again.start().unwrap();
    settle(&mut again);
    assert_eq!(used(&again), "two");
    assert_eq!(again.inside().as_deref(), Some("s2"));
}

#[test]
fn a_window_of_a_screen_that_went_is_none_to_come_back_into() {
    let (mut construct, core, screens) = both("held-note");
    key(&mut construct, Own::NextScreen);
    assert!(flown_note(&core, "s1") && !flown_note(&core, "s2"));
    unplug(&mut construct, &screens, "two");
    assert!(!flown_note(&core, "s2"));
}

#[test]
fn a_dialog_that_closes_leaves_its_window_on_the_other_screen() {
    let (mut construct, core, _) = both("held-dialog-close");
    construct.fly_out().unwrap();
    settle(&mut construct);
    dialog_opens(&mut construct, &core);
    construct.fly_into_window("s3").unwrap();
    settle(&mut construct);
    assert_eq!(construct.inside().as_deref(), Some("s3"));
    core.model().lock().unwrap().scene.remove_surface("s3");
    let surface = "s3".to_owned();
    construct
        .event(Event::SurfaceDestroyed { surface })
        .unwrap();
    settle(&mut construct);
    assert_eq!(parent(&core, "s1"), REST_FRONT);
    assert!(construct.inside().is_none());
}

/// A window waits for its dialog, which opened where nobody saw it.
#[test]
fn a_window_whose_dialog_opened_meanwhile_brings_the_person_to_the_dialog() {
    let (mut construct, core, _) = both("held-dialog-waits");
    dialog_opens(&mut construct, &core);
    assert_eq!(construct.inside().as_deref(), Some("s2"));
    key(&mut construct, Own::NextScreen);
    assert_eq!(used(&construct), "one");
    assert_eq!(construct.inside().as_deref(), Some("s3"));
    construct.goes_to_its_screen("s2").unwrap();
    settle(&mut construct);
    construct.fly_into_window("s1").unwrap();
    settle(&mut construct);
    assert_eq!(construct.inside().as_deref(), Some("s1"), "only once");
}

#[test]
fn the_size_of_the_used_screen_leaves_the_window_on_the_other_one_alone() {
    let (mut construct, _core, screens) = both("held-other-size");
    construct.size_pane(0, [800.0, 600.0]).unwrap();
    resized(&mut construct, &screens, 1, [1600, 900]);
    assert!((construct.panes[0].size[0] - 800.0).abs() < 1e-9);
}

#[test]
fn the_end_of_full_screen_gives_the_size_of_the_screen_that_shows_the_window() {
    let (mut construct, _core, screens) = both("held-full-ends");
    resized(&mut construct, &screens, 0, [1600, 900]);
    construct.size_pane(0, [1600.0, 900.0]).unwrap();
    construct.full_screen("s1", true).unwrap();
    fly(&mut construct, 0);
    construct.full_screen("s1", false).unwrap();
    assert!((construct.panes[0].size[0] - 800.0).abs() < 1e-9);
}

#[test]
fn a_dialog_on_a_larger_screen_grows_to_that_screen() {
    let (mut construct, _core, screens) = both("held-dialog-grows");
    resized(&mut construct, &screens, 0, [1600, 900]);
    construct.loose.insert("s1".into());
    construct.resize("s1", [1200.0, 700.0]).unwrap();
    assert!(construct.loose.contains("s1"));
    assert!((construct.panes[0].size[0] - 1200.0).abs() < 1e-9);
}
