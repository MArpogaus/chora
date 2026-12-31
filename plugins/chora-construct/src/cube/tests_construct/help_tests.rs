//! Unit tests of the key list that the camera leaves a pane for (sh-77),
//! on the fake core of `tests_construct`.

use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use super::close_tests::in_a_face_beside_a_pane;
use crate::Construct;
use crate::view::Act;
use chora_kit::{
    actions::System,
    testing::{FakeCore, focus_changed},
};

use serde_json::json;

/// The core that the real one is: a node that takes the keyboard (the walk
/// takes it at the step out of a pane) ends the focus of the surface.
fn keyboard_leaves_with_the_node(core: &FakeCore) {
    let taken = Arc::new(AtomicBool::new(false));
    let seen = taken.clone();
    let _ = core.record(move |method, params| {
        if method == "scene.apply" && params.to_string().contains("focus_node") {
            seen.store(true, Ordering::SeqCst);
        }
        None
    });
    core.respond(move |method, params| {
        let asked = method == "scene.query" && params["filter"]["focused"].as_bool() == Some(true);
        let look = params["selector"] == format!("id:{}", crate::LOOK);
        let holder = if look {
            json!([{"id": crate::LOOK}])
        } else {
            json!([])
        };
        (asked && taken.load(Ordering::SeqCst)).then_some(holder)
    });
}

/// In a pane with the keyboard, the camera of a cube in use mode.
fn in_the_pane(tag: &str) -> (Construct, FakeCore) {
    let (mut construct, core, _lines) = in_a_face_beside_a_pane(tag, false);
    keyboard_leaves_with_the_node(&core);
    construct.fly_in(0).unwrap();
    construct.flown = crate::camera::take_flight(&mut construct.glide);
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s1"))).unwrap();
    (construct, core)
}

/// sh-77b: the key list steps out of a pane, which takes the keyboard from
/// its window to the walk, and the pane is behind the face that the camera
/// stands in front of; the window cannot hold the keyboard there, but the
/// cube stood back names the way into a face for it (rpc2-2).
#[test]
fn the_window_of_a_pane_is_kept_through_the_key_list_for_the_step_back() {
    let (mut construct, _core) = in_the_pane("help-pane-back");
    construct.grabbed_key(&System::Keys).unwrap();
    assert!(construct.help, "the key list shows");
    construct.glide = None;
    construct.pose = crate::space::Pose::default();
    construct.panes[0].at = [0.0, 5000.0];
    assert!(
        !construct.in_sight(&construct.panes[0]),
        "the face covers it"
    );
    construct.toggle_help().unwrap();
    assert!(!construct.help);
    construct
        .mode_act(Act::StepBack, crate::modes::By::Person)
        .unwrap();
    assert_eq!(
        construct.put_window().as_deref(),
        Some("s1"),
        "the way into a face names the window of the pane"
    );
    assert!(construct.pane_to_face().is_some());
}

/// The key list opened while the camera still glides into the pane, as
/// right after a pull, keeps the window of it for the step back too.
#[test]
fn the_window_of_a_pane_is_kept_when_the_list_opens_on_the_way_into_it() {
    let (mut construct, core, _lines) = in_a_face_beside_a_pane("help-pane-glide", false);
    construct.fly_in(0).unwrap();
    assert!(
        construct.flown.is_none() && construct.in_pane(),
        "it glides"
    );
    construct.grabbed_key(&System::Keys).unwrap();
    construct.toggle_help().unwrap();
    let given = core.model().lock().unwrap().focuses.last().cloned();
    assert_eq!(given, Some(Some("s1".into())));
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s1"))).unwrap();
    construct
        .mode_act(Act::StepBack, crate::modes::By::Person)
        .unwrap();
    assert_eq!(construct.put_window().as_deref(), Some("s1"));
}

/// The desktop of xp took the keyboard, as at each pull.
fn desktop_of_xp() -> chora_scene::Event {
    chora_scene::Event::FocusNode {
        node: Some("xp-keys".into()),
        owner: Some("xp".into()),
    }
}

/// A window took the keyboard from the key list and closed at once: nobody
/// has the keyboard, and Escape reaches no list. The list goes.
#[test]
fn the_key_list_goes_when_a_window_took_its_keyboard_and_closed() {
    let (mut construct, core, _lines) = in_a_face_beside_a_pane("help-pane-gone", false);
    construct.fly_in(0).unwrap();
    construct.grabbed_key(&System::Keys).unwrap();
    assert!(construct.help);
    core.model().lock().unwrap().scene.unfocus_node();
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s1"))).unwrap();
    assert!(!construct.help, "nobody has the keyboard");
}

/// The key list opens right after a pull, before the construct hears that
/// the desktop of xp and then the window of the pane got the keyboard: each
/// word is old by then, as the list has it. The list stays, and its close gives the window the keyboard.
#[test]
fn an_old_word_of_the_focus_does_not_close_the_key_list() {
    let (mut construct, core) = in_the_pane("help-pane-old-word");
    construct.grabbed_key(&System::Keys).unwrap();
    for word in [desktop_of_xp(), focus_changed(Some("s1"))] {
        chora_kit::runtime::Plugin::event(&mut construct, word).unwrap();
        assert!(construct.help, "the key list shows");
    }
    let before = core.model().lock().unwrap().focuses.len();
    construct.close_help_by_escape().unwrap();
    let given = core.model().lock().unwrap().focuses.split_off(before);
    assert_eq!(given.last(), Some(&Some("s1".into())));
}

/// A person who steps into a face and pulls a window out of it before the
/// flight into the face has ended is in the pane: the look of the face
/// does not get the keyboard later, once the key list over the pane goes.
#[test]
fn the_face_takes_no_keyboard_from_the_pane_that_the_person_went_on_to() {
    let (mut construct, core) = in_the_pane("help-pane-owed");
    construct.cube.as_mut().unwrap().owes_keys = true;
    construct.grabbed_key(&System::Keys).unwrap();
    let walk = chora_scene::Event::FocusNode {
        node: Some(crate::LOOK.into()),
        owner: Some(crate::NAME.into()),
    };
    chora_kit::runtime::Plugin::event(&mut construct, walk).unwrap();
    construct.keys_to_the_face().unwrap();
    construct.toggle_help().unwrap();
    assert!(!construct.help && construct.in_pane());
    let asked = core.record(|_, params| params["method"].as_str().map(str::to_owned));
    construct.keys_to_the_face().unwrap();
    assert!(asked.lock().unwrap().is_empty(), "xp takes the keyboard");
}

/// A simulated user on 12-26 opened the settings from a program, closed
/// them and typed on: the settings had taken them out of the program, and
/// what they typed walked them away.
#[test]
fn a_sheet_over_a_pane_gives_it_the_keyboard_back() {
    for (tag, sheet) in [("keys", System::Keys), ("settings", System::Settings)] {
        for cube in [false, true] {
            let (mut construct, core) = in_the_pane(&format!("help-pane-{tag}-{cube}"));
            if !cube {
                construct.cube = None;
            }
            let before = core.model().lock().unwrap().focuses.len();
            construct.grabbed_key(&sheet).unwrap();
            assert!(construct.help && construct.in_pane(), "{tag}, cube {cube}");
            construct.grabbed_key(&sheet).unwrap();
            assert!(!construct.help && construct.in_pane());
            let focuses = core.model().lock().unwrap().focuses.split_off(before);
            assert_eq!(focuses.last(), Some(&Some("s1".into())), "{focuses:?}");
            assert!(!construct.walk_keys);
        }
    }
}

/// After a step out of a pane the keys walk, whatever window the core
/// still names, and in a face they do not: the list says so.
#[test]
fn the_key_list_names_the_walk_keys_only_where_they_walk() {
    let walk_rows = |construct: &Construct| {
        let window = construct.a_window_has_keys();
        let groups = (construct.settings.value).help_groups(&crate::config::Now {
            cube: construct.cube.is_some(),
            window,
            ..crate::config::Now::default()
        });
        let mut rows = groups.iter().flat_map(|group| &group.rows);
        rows.any(|row| row.what.starts_with("Walk forward"))
    };
    let (mut construct, _core) = in_the_pane("help-walk-rows");
    assert!(
        !walk_rows(&construct),
        "in the pane the program has the keys"
    );
    let _ = construct.keys_to_the_walk();
    construct.flown = None;
    construct.glide = None;
    if let Some(host) = &mut construct.cube {
        host.act(Act::StepBack, std::time::Instant::now());
    }
    assert!(walk_rows(&construct), "stepped out, the keys walk");
    let (inside, _core, _lines) =
        super::close_tests::in_a_face_beside_a_pane("help-face-rows", true);
    assert!(!walk_rows(&inside), "in a face the program has the keys");
}

/// The hints said `Super T` for the terminal and the key list `Super
/// Return`: both name the shortest key of an action (12-24).
#[test]
fn the_hints_and_the_key_list_name_the_same_key() {
    let (construct, _core) = in_the_pane("help-same-key");
    let groups = (construct.settings.value).help_groups(&crate::config::Now::default());
    let rows: Vec<_> = groups.iter().flat_map(|group| &group.rows).collect();
    for action in [System::Terminal, System::Close, System::Launcher] {
        let shown = construct.keys_of(action.clone());
        assert!(!shown.is_empty(), "{action:?} has a key");
        assert!(
            rows.iter().any(|row| row.keys == shown),
            "{action:?}: {shown:?}"
        );
    }
}

/// The key list and the window list lie over the face, so the helper of
/// the face goes while one shows: the paperclip of xp lay over `Esc Close`
/// (12-24).
#[test]
fn the_helper_of_a_face_goes_while_the_key_list_shows() {
    let (mut construct, _core, _lines) = in_a_face_beside_a_pane("help-helper", true);
    construct.cube.as_mut().unwrap().program = "xp".into();
    let face = |construct: &mut Construct| {
        construct.draw_hints().unwrap();
        construct.hints.face.clone()
    };
    let own = face(&mut construct);
    let output = construct.cube.as_ref().unwrap().front_output();
    assert_eq!(
        own,
        ["xp".to_owned(), output],
        "in the face its helper shows"
    );
    construct.toggle_help().unwrap();
    assert_eq!(face(&mut construct), ["", ""]);
    construct.toggle_help().unwrap();
    assert_eq!(face(&mut construct), own);
}

/// A window has one name: the list said `foot` where the label of the pane
/// said `Terminal`, and `mc` for the media center (12-24).
#[test]
fn the_window_list_names_a_window_as_its_label_does() {
    let (mut construct, _core, _lines) = in_a_face_beside_a_pane("list-names", true);
    let terminal = construct.settings.value.terminal.clone();
    construct.panes[0].name = "foot".into();
    construct.panes[0].content = crate::Content::Window {
        command: Some(terminal),
    };
    assert_eq!(construct.pane_title(0), "Terminal");
    let rows = construct.rows().unwrap();
    let of_the_pane = rows.iter().find(|row| row.target == "s1").unwrap();
    assert_eq!(of_the_pane.label, "Terminal");
}

/// A window that the core still names, the pane of it in sight beside the
/// cube, as after a step out of the pane.
fn stepped_out_beside_the_cube(tag: &str) -> (Construct, FakeCore) {
    let (mut construct, core, _lines) = in_a_face_beside_a_pane(tag, false);
    super::stepped_back(&mut construct);
    core.respond(|method, params| {
        let asked = method == "scene.query" && params["filter"]["focused"].as_bool() == Some(true);
        asked.then(|| json!([{"id": "s1"}]))
    });
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s1"))).unwrap();
    assert!(construct.in_sight(&construct.panes[0]));
    (construct, core)
}

/// Whether the construct gave the keyboard to the window of the pane.
fn gave_keys(core: &FakeCore) -> bool {
    let model = core.model();
    let model = model.lock().unwrap();
    model.focuses.contains(&Some("s1".into()))
}

/// A simulated user on 12-25 typed into a terminal beside the cube without
/// a sign of it: the keys walked, the settings opened and closed, and the
/// window that they had stepped out of had the keyboard.
#[test]
fn a_sheet_that_closes_leaves_the_keys_with_the_walk_beside_a_cube() {
    for settings in [false, true] {
        let (mut construct, core) = stepped_out_beside_the_cube("help-walk-cube");
        construct.walk_keys = true;
        construct.toggle_sheet(settings, false).unwrap();
        construct.toggle_sheet(settings, false).unwrap();
        assert!(!gave_keys(&core), "settings {settings}");
        assert!(construct.walk_keys);
        let noted = construct.cube.as_ref().and_then(|c| c.noted_window());
        assert_eq!(noted, Some("s1"), "the way into a face names it");
    }
}

/// The same user wrote a question to the helper that never arrived: the
/// chat closed the settings, and those gave the keyboard of the chat to
/// the window that had it before them.
#[test]
fn a_chat_over_the_settings_keeps_the_keyboard() {
    let (mut construct, core) = stepped_out_beside_the_cube("help-chat");
    construct.walk_keys = false;
    assert!(construct.keys_with_pane(), "pressed in the walk");
    construct.toggle_sheet(true, false).unwrap();
    let opened = json!({"open": true, "rect": [900, 0, 380, 800]});
    construct.chat_told(&opened).unwrap();
    assert!(!construct.help, "the settings went");
    assert!(!gave_keys(&core));
}

/// The window list asks the open chat to close, as the key list does: a
/// chat beside it could take the keyboard, and Escape would not reach the
/// list.
#[test]
fn the_window_list_closes_the_open_chat() {
    let (mut construct, core) = stepped_out_beside_the_cube("list-chat");
    core.answer_call("assistant", "chat.hide", json!(null));
    let asked = core.record(|method, params| {
        (method == "methods.call" && params["method"] == "chat.hide").then(String::new)
    });
    construct.open_list().unwrap();
    construct.close_list().unwrap();
    assert!(asked.lock().unwrap().is_empty(), "no chat shows");
    let opened = json!({"open": true, "rect": [900, 0, 380, 800]});
    construct.chat_told(&opened).unwrap();
    construct.open_list().unwrap();
    assert_eq!(asked.lock().unwrap().len(), 1);
    assert!(construct.list.is_some());
}

/// The same user read `not in view` in the window list for a program that
/// they saw on the cube before them.
#[test]
fn the_window_list_says_which_windows_are_on_the_cube() {
    let (construct, _core, _lines) = in_a_face_beside_a_pane("list-cube", false);
    let entry = |owner: &str| crate::Entry {
        name: "foot-2".into(),
        surface: "s2".into(),
        owner: Some(owner.into()),
        pane: "none",
        size: None,
    };
    let faces = construct.face_manager();
    assert_eq!(construct.bearing(&entry(&faces)), "on the cube");
    assert_eq!(construct.bearing(&entry("mc")), "not in view");
}
