//! Unit tests of a program that starts in a face while the key sheet is
//! open (co-78, rcr1-1), on the fake core of `tests_construct`.

use chora_kit::testing::focus_changed;

use super::close_tests::in_a_face_beside_a_pane;

/// rcr1-1 (co-reach r1, MINOR): Super+t in a face, with the key sheet
/// open over it (the construct holds the key then), starts the terminal
/// in the face, as it does with the sheet shut: no pane waits for it, so
/// the face manager gets the window and the demo's face is not empty.
#[test]
fn super_t_with_the_key_sheet_over_a_face_starts_no_pane() {
    let (mut construct, _core, _lines) = in_a_face_beside_a_pane("sheet-terminal", false);
    construct.toggle_help().unwrap();
    assert!(construct.help, "the key sheet is open");
    assert!(construct.waiting.is_empty(), "nothing waits to start with");
    construct.terminal_beside().unwrap();
    assert!(
        construct.waiting.is_empty(),
        "the terminal of Super+t over a face is no pane of the construct: {} waits for a pane",
        construct.waiting.len()
    );
}

/// A simulated user turned the cube and pressed Super+t at once: the
/// terminal came onto the face that they had left. It belongs to the face
/// that the cube turned to at the key, also when it turned on since.
#[test]
fn a_terminal_opens_on_the_face_that_the_person_turned_to() {
    let (mut construct, core, lines) = in_a_face_beside_a_pane("face-of-the-key", false);
    construct.turn_cube(1, None, true).unwrap();
    let face = construct.cube.as_ref().unwrap().front_output();
    construct.face_waits_for("t7".into());
    construct.turn_cube(1, None, true).unwrap();
    let info = chora_scene::SurfaceInfo::default();
    core.model().lock().unwrap().scene.add_surface("s7", info);
    let mut created = super::free_window("s7", "foot");
    created.token = Some("t7".into());
    construct.window_created(&created).unwrap();
    let place = format!(r#""output":"{face}","surface":"s7""#);
    let lines = lines.lock().unwrap().join("\n");
    assert!(lines.contains(&place), "{lines}");
}

/// While the camera still flies into the cube the core gives a new window to
/// nobody: it goes to the manager of the faces, and is no pane out of sight.
/// A face that does not work yet takes none.
#[test]
fn a_window_that_opens_on_the_way_into_the_cube_goes_onto_the_face() {
    use crate::cube::Health;
    for (health, tag, panes) in [
        (Health::Up, "flight-window", 1),
        (Health::Starting, "flight-early", 2),
    ] {
        let (mut construct, core, lines) = in_a_face_beside_a_pane(tag, false);
        construct.cube.as_mut().unwrap().health.fill(health);
        let info = chora_scene::SurfaceInfo::default();
        core.model().lock().unwrap().scene.add_surface("s7", info);
        let created = super::free_window("s7", "foot");
        construct.window_created(&created).unwrap();
        assert_eq!(construct.panes.len(), panes, "{tag}");
        let to = format!(r#""id":"s7","to":"{}""#, construct.face_manager());
        let given = lines.lock().unwrap().join("\n").contains(&to);
        assert_eq!(given, panes == 1, "{tag}");
    }
}

/// co-78 (rc 2, MINOR): a window that opens in the face while the key
/// sheet is open takes the keyboard from the sheet; the construct takes it
/// back, so that Escape reaches the sheet, and notes the window, so that
/// the close of the sheet gives it the keyboard again.
#[test]
fn a_window_that_takes_the_keyboard_from_the_key_sheet_in_a_face_is_noted() {
    let (mut construct, core, _lines) = in_a_face_beside_a_pane("sheet-new-window", false);
    construct.toggle_help().unwrap();
    core.model().lock().unwrap().focuses.clear();
    core.model().lock().unwrap().scene.set_focused(Some("s2"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s2"))).unwrap();
    assert!(
        core.model().lock().unwrap().focuses.contains(&None),
        "the keyboard goes back to the sheet: {:?}",
        core.model().lock().unwrap().focuses
    );
    assert_eq!(
        construct
            .cube
            .as_mut()
            .and_then(crate::cube::Host::take_focus),
        Some("s2".into()),
        "the window is noted for the close of the sheet"
    );
}

/// rcm1-1 (co-minor r1, MAJOR): the launcher shows over a face while the
/// key sheet is open (Super+space). Its window is no pane, yet it is the
/// construct's: the sheet does not take the keyboard back from it, and
/// Escape has no window to ask xp for, as xp does not hold it.
#[test]
fn the_launcher_over_the_key_sheet_in_a_face_keeps_the_keyboard() {
    let (mut construct, core, _lines) = in_a_face_beside_a_pane("sheet-launcher", false);
    construct.toggle_help().unwrap();
    construct.show_launcher("s9").unwrap();
    core.model().lock().unwrap().focuses.clear();
    core.model().lock().unwrap().scene.set_focused(Some("s9"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s9"))).unwrap();
    assert!(
        !core.model().lock().unwrap().focuses.contains(&None),
        "the sheet takes the keyboard back from the launcher: {:?}",
        core.model().lock().unwrap().focuses
    );
    assert_eq!(
        construct
            .cube
            .as_mut()
            .and_then(crate::cube::Host::take_focus),
        None,
        "the launcher is no window of the face for Escape to give the keys to"
    );
}

/// Round 2 of the simulated users (12-25): the program list opened behind
/// the key list, the chat opened beside the settings, and the settings
/// stayed over the desktop that a window went to. One of them shows at a
/// time.
#[test]
fn the_launcher_the_chat_and_a_give_close_the_open_sheet() {
    use chora_kit::actions::{System, perform::perform};
    let (mut construct, _core, _lines) = in_a_face_beside_a_pane("one-sheet", false);
    construct.settings.value.launcher = "true".into();
    let chat = |construct: &mut crate::Construct, rect: serde_json::Value| {
        let event = chora_scene::Event::Emitted {
            event: "assistant.chat".into(),
            client: "assistant".into(),
            data: serde_json::json!({"open": rect.is_array(), "rect": rect}),
        };
        chora_kit::runtime::Plugin::event(construct, event).unwrap();
    };
    for settings in [false, true] {
        construct.toggle_sheet(settings, false).unwrap();
        perform(&mut construct, &System::Launcher).unwrap();
        assert!(!construct.help, "the launcher closes it: {settings}");
        construct.toggle_sheet(settings, false).unwrap();
        chat(&mut construct, serde_json::json!([900, 0, 380, 800]));
        assert!(!construct.help, "the chat closes it: {settings}");
        chat(&mut construct, serde_json::Value::Null);
        construct.toggle_sheet(settings, false).unwrap();
        perform(&mut construct, &System::Give("tiling".into())).unwrap();
        assert!(!construct.help, "a give closes it: {settings}");
    }
}

/// The demo at 0:31 (12-23): the helper puts a window on a face while the
/// person stands before the cube. It took the keyboard of the walk, so the
/// keys went into a terminal on a face that nobody stepped into, and the
/// walk key moved nothing. The cube that stands back keeps the keyboard.
#[test]
fn a_window_that_comes_to_a_face_takes_no_keys_from_the_walk() {
    let (mut construct, core, lines) = in_a_face_beside_a_pane("walk-keeps", false);
    super::stepped_back(&mut construct);
    runs_the_default_manager(&mut construct);
    chora_kit::runtime::Plugin::event(&mut construct, node_focus(Some(crate::LOOK))).unwrap();
    chora_kit::runtime::Plugin::event(&mut construct, node_focus(None)).unwrap();
    core.model().lock().unwrap().focuses.clear();
    core.model().lock().unwrap().scene.set_focused(Some("s2"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s2"))).unwrap();
    let model = core.model();
    let focuses = model.lock().unwrap().focuses.clone();
    assert_eq!(focuses, vec![None], "the window lets go of the keys");
    let said = lines.lock().unwrap().join("\n");
    let walk = format!(r#""focus_node":{{"node":"{}"}}"#, crate::LOOK);
    assert!(said.contains(&walk), "the walk has them: {said}");
}

/// The faces of the cube run the manager that the settings name without a
/// file.
fn runs_the_default_manager(construct: &mut crate::Construct) {
    let program = crate::config::cube_manager();
    construct.cube.as_mut().unwrap().program = program;
}

/// A window of a face that has the keyboard while a method steps back
/// keeps it (docs/cube-modes.md). The Start menu of xp takes it from that
/// window with a node and gives it back as it closes: the walk had no keys
/// to lose, so the window has them again (gate-construct-cube.sh, 12-23).
#[test]
fn a_window_gets_the_keys_back_from_a_menu_stood_back() {
    let (mut construct, core, _lines) = in_a_face_beside_a_pane("menu-back", false);
    chora_kit::runtime::Plugin::event(&mut construct, node_focus(Some(crate::LOOK))).unwrap();
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s2"))).unwrap();
    super::stepped_back(&mut construct);
    runs_the_default_manager(&mut construct);
    core.model().lock().unwrap().focuses.clear();
    core.model().lock().unwrap().scene.set_focused(Some("s2"));
    for event in [
        focus_changed(None),
        node_focus(Some("xp-menu")),
        node_focus(None),
        focus_changed(Some("s2")),
    ] {
        chora_kit::runtime::Plugin::event(&mut construct, event).unwrap();
    }
    let model = core.model();
    assert_eq!(model.lock().unwrap().focuses, vec![]);
}

/// The surfaces that lose the focus as `gone` closes, the window that had
/// the keyboard, with the person before the cube; `s3` is a second window of
/// the same manager when `sibling`.
fn walk_keys_after_a_close(tag: &str, sibling: bool) -> (Vec<Option<String>>, bool) {
    let (mut construct, core, lines) = in_a_face_beside_a_pane(tag, false);
    super::stepped_back(&mut construct);
    core.model().lock().unwrap().selects = true;
    if sibling {
        let model = core.model();
        (model.lock().unwrap().scene).add_surface("s3", chora_scene::SurfaceInfo::default());
        let attach = chora_scene::Command::Attach {
            surface: "s3".into(),
            parent: "xp-desk-0".into(),
        };
        core.connect("xp").apply(vec![attach]).unwrap();
    }
    core.model().lock().unwrap().scene.set_focused(Some("s2"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s2"))).unwrap();
    core.model().lock().unwrap().focuses.clear();
    lines.lock().unwrap().clear();
    core.model().lock().unwrap().scene.remove_surface("s2");
    for event in [
        focus_changed(None),
        chora_scene::Event::SurfaceDestroyed {
            surface: "s2".into(),
        },
    ] {
        chora_kit::runtime::Plugin::event(&mut construct, event).unwrap();
    }
    let walk = format!(r#""focus_node":{{"node":"{}"}}"#, crate::LOOK);
    let walks = lines.lock().unwrap().join("\n").contains(&walk);
    let focuses = core.model().lock().unwrap().focuses.clone();
    (focuses, walks)
}

/// The burn of everything (12-23, gate-effects-construct-panes.sh): the
/// last window of tiling, which had the keyboard, closed in its pane. The
/// keyboard was nobody's then and no key walked any more.
#[test]
fn the_walk_gets_the_keys_of_the_last_window_of_a_manager() {
    let (focuses, walks) = walk_keys_after_a_close("last-window", false);
    assert_eq!((focuses, walks), (vec![None], true));
}

/// With another window left, the manager picks who gets the keyboard.
#[test]
fn a_manager_with_a_window_left_keeps_the_keys() {
    let (focuses, walks) = walk_keys_after_a_close("window-left", true);
    assert_eq!((focuses, walks), (vec![], false));
}

/// The `focus.node` of the core for a node of the construct or of xp, or
/// for none.
fn node_focus(node: Option<&str>) -> chora_scene::Event {
    let owner = |n: &str| if n == crate::LOOK { crate::NAME } else { "xp" };
    chora_scene::Event::FocusNode {
        node: node.map(String::from),
        owner: node.map(|n| owner(n).to_owned()),
    }
}
