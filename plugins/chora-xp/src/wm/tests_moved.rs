//! Unit tests of the modules of xp that came after the RC: the event loop
//! (`dispatch`), the keys and the switcher (`keys`), the pointer, the
//! presses, the panels, the choices, the windows, the surfaces and the
//! outputs. They run on the fake core of `wm.rs`, which answers every call
//! with null and records the methods, so that a test sees what xp sent.

use super::tests::{wm_on_fake_core, wm_on_fake_core_logging, wm_on_kit_core};
use super::*;
use chora_kit::{
    give::Windows as _,
    volume::{Reading, Volume},
};

use serde_json::{Value, json};

/// An event as the core sends it.
pub(super) fn wire(event: Value) -> Event {
    serde_json::from_value(event).expect("an event of the core")
}

/// A window of xp on the desktop that shows, as a client that mapped it.
fn own_window(wm: &mut Wm, surface: &str) {
    let mut win = crate::window::Window::new(surface, Some("probe".into()), Some(surface));
    win.shown = true;
    win.desktop = wm.desktop;
    wm.windows.push(win);
}

/// The Turn Off binding, as xp spells it when it holds it.
fn power_key() -> String {
    "Super+Shift+e".parse::<Binding>().unwrap().to_string()
}

/// The methods that the fake core saw since `from`.
fn sent(methods: &chora_kit::testing::Log, from: usize) -> Vec<String> {
    methods.lock().unwrap()[from..].to_vec()
}

/// The output that `wm_on_fake_core` lists, as a change of it.
pub(super) fn fake_output() -> chora_scene::OutputInfo {
    chora_scene::OutputInfo {
        name: "X".into(),
        position: [0, 0],
        size: [1280, 800],
        scale: 1.0,
        camera: chora_scene::Transform::default(),
        work_area: [0, 0, 1280, 800],
        default_work_area: [0, 0, 1280, 800],
        is_virtual: None,
        owner: None,
    }
}

mod dispatch {
    use super::*;

    /// A call that names no window of xp is refused, and it changes none.
    #[test]
    fn a_call_for_a_window_of_another_is_refused() {
        let (mut wm, _methods) = wm_on_fake_core("calls-unknown");
        own_window(&mut wm, "s1");
        for method in ["minimize", "restore", "activate"] {
            let err = wm
                .method(method, json!({"surface": "nope"}))
                .expect_err(method);
            assert_eq!(err.code, RpcError::REJECTED, "{method}");
        }
        assert!(!wm.windows[0].minimized, "s1 stays");
    }

    /// The active window goes to the taskbar, and the topmost of the others
    /// has the keyboard, as in Windows; with none left, nothing has it.
    #[test]
    fn the_window_below_is_active_after_a_minimize() {
        let (mut wm, _methods) = wm_on_fake_core("minimize-focus");
        for id in ["s1", "s2", "s3"] {
            own_window(&mut wm, id);
        }
        for id in ["s1", "s2", "s3"] {
            wm.method("activate", json!({"surface": id})).unwrap();
        }
        for (gone, next) in [("s3", Some("s2")), ("s2", Some("s1")), ("s1", None)] {
            wm.method("minimize", json!({"surface": gone})).unwrap();
            assert_eq!(wm.focused.as_deref(), next, "after {gone} is minimized");
        }
    }

    /// Minimize pours a window into its task, and restore or activate
    /// brings it back and focuses it.
    #[test]
    fn minimize_restore_and_activate_act_on_the_window_named() {
        let (mut wm, _methods) = wm_on_fake_core("calls-windows");
        own_window(&mut wm, "s1");
        own_window(&mut wm, "s2");
        assert_eq!(
            wm.method("minimize", json!({"surface": "s1"})),
            Ok(Value::Null)
        );
        assert!(wm.windows[0].minimized, "s1 is minimized");
        assert!(!wm.windows[1].minimized, "s2 is not");
        wm.method("restore", json!({"surface": "s1"})).unwrap();
        assert!(!wm.windows[0].minimized, "s1 is back");
        wm.method("activate", json!({"surface": "s2"})).unwrap();
        assert_eq!(wm.focused.as_deref(), Some("s2"), "s2 has the focus");
    }

    /// `activate` without a window gives xp the keyboard, for its topmost
    /// window, and for the desktop when it has none: the host of a face
    /// asks for it when the person steps in.
    #[test]
    fn activate_without_a_window_takes_the_keyboard() {
        let core = chora_kit::testing::FakeCore::start();
        let calls = core.record(|method, params| Some(format!("{method} {params}")));
        let mut wm = wm_on_kit_core(&core, "calls-activate");
        wm.method("activate", json!({})).unwrap();
        assert!(calls.lock().unwrap().join(" ").contains(super::super::KEYS));
        for id in ["s1", "s2"] {
            own_window(&mut wm, id);
        }
        wm.method("activate", json!({"surface": "s1"})).unwrap();
        wm.focused = None;
        wm.method("activate", json!({})).unwrap();
        assert_eq!(wm.focused.as_deref(), Some("s1"), "the topmost one");
    }

    /// Turn to a desktop of the four, and a desktop that is not one of
    /// them, which is refused as bad parameters.
    #[test]
    fn turn_to_takes_a_desktop_of_the_four() {
        let (mut wm, _methods) = wm_on_fake_core("calls-turn");
        assert_eq!(wm.method("turn_to", json!({"desktop": 2})), Ok(Value::Null));
        assert_eq!(wm.desktop, 2, "desktop 2 shows, flat");
        let err = wm.method("turn_to", json!({"desktop": 4})).unwrap_err();
        assert_eq!(err.code, RpcError::INVALID_PARAMS);
    }

    /// The start menu opens for a call that asks it to, and closes for one
    /// that asks it to close, and a call that repeats the state changes
    /// nothing. Under the shade of Turn Off it is refused.
    #[test]
    fn start_menu_opens_and_closes_as_it_is_asked() {
        let (mut wm, _methods) = wm_on_fake_core("calls-start");
        assert!(wm.panel.menu.is_none());
        wm.method("start_menu", json!({"open": true})).unwrap();
        assert!(wm.panel.menu.is_some(), "opened");
        wm.method("start_menu", json!({"open": true})).unwrap();
        assert!(wm.panel.menu.is_some(), "still open");
        wm.method("start_menu", json!({"open": false})).unwrap();
        assert!(wm.panel.menu.is_none(), "closed");
        wm.key(&power_key());
        assert!(wm.dialog.is_some(), "Turn Off is open");
        let err = wm
            .method("start_menu", json!({"open": true}))
            .expect_err("under the shade");
        assert_eq!(err.code, RpcError::REJECTED);
    }

    /// The key of the settings opens the window of the Control Panel and
    /// closes it; when the start menu shows it as a menu, the key opens the
    /// start menu and tells the panel to open that menu there.
    #[test]
    fn the_key_of_the_settings_opens_the_control_panel() {
        let (mut wm, sent) =
            wm_on_fake_core_logging("settings-key", super::super::panel::tests::told);
        let window = |wm: &Wm| wm.panels.iter().any(|p| matches!(p, Panel::Control(_)));
        let _ = wm.toggle_control();
        assert!(window(&wm) && wm.panel.menu.is_none());
        let _ = wm.toggle_control();
        assert!(!window(&wm), "the key closes it");
        wm.settings.value.start_menu.control_panel = chora_panel::settings::Shape::Menu;
        let _ = wm.toggle_control();
        assert!(wm.panel.menu.is_some() && !window(&wm));
        let _ = wm.toggle_control();
        assert!(wm.panel.menu.is_some(), "the panel shuts it");
        assert_eq!(*sent.lock().unwrap(), ["\"control\"", "\"control\""]);
        let place = chora_panel::settings::Place::ControlPanel;
        wm.settings.value.start_menu.hidden.insert(place);
        let _ = wm.toggle_control();
        assert!(wm.panel.menu.is_none() && window(&wm));
    }

    /// Restart keeps the windows for the next start and ends the plugin
    /// to start it again.
    #[test]
    fn restart_ends_the_plugin_to_start_it_again() {
        let (mut wm, _methods) = wm_on_fake_core("calls-restart");
        assert!(!wm.done && !wm.restart);
        wm.method("restart", Value::Null).unwrap();
        assert!(wm.done, "the plugin ends");
        assert!(wm.restart, "and starts again");
    }

    /// A changed title and size reach the window; an empty size is
    /// not a size.
    #[test]
    fn a_changed_surface_retitles_and_resizes_its_window() {
        let (mut wm, _methods) = wm_on_fake_core("surface-changed");
        own_window(&mut wm, "s1");
        wm.event(wire(json!({
            "event": "surface.changed", "surface": "s1", "app_id": "probe",
            "title": "Renamed", "size": [300, 200]
        })))
        .unwrap();
        assert_eq!(wm.windows[0].title, "Renamed");
        assert_eq!(wm.windows[0].size, Some([300, 200]));
        wm.event(wire(json!({
            "event": "surface.changed", "surface": "s1", "app_id": "probe",
            "title": "Renamed", "size": [0, 0]
        })))
        .unwrap();
        assert_eq!(wm.windows[0].size, Some([300, 200]), "no empty size");
    }

    /// The keyboard focus that the core moves to a window of xp makes that
    /// window the focus and takes Alt+Space; the focus that moves away, or
    /// goes, gives Alt+Space back to the clients.
    #[test]
    fn the_focus_moves_between_xp_and_the_others() {
        let (mut wm, methods) = wm_on_fake_core("focus-moves");
        own_window(&mut wm, "s1");
        wm.event(wire(json!({"event": "focus.changed", "surface": "s1"})))
            .unwrap();
        assert_eq!(wm.focused.as_deref(), Some("s1"));
        assert_eq!(wm.focus.core(), Some("s1"));
        assert!(wm.system_key.is_some(), "Alt+Space is ours");
        let before = methods.lock().unwrap().len();
        wm.event(wire(json!({"event": "focus.changed", "surface": "s1"})))
            .unwrap();
        assert!(sent(&methods, before).iter().all(|m| m != "input.grab"));
        wm.event(wire(json!({"event": "focus.changed", "surface": "other"})))
            .unwrap();
        assert_eq!(wm.focused, None, "the other client has the focus");
        assert!(wm.system_key.is_none(), "Alt+Space goes back");
        assert!(sent(&methods, before).iter().any(|m| m == "input.ungrab"));
        wm.event(wire(json!({"event": "focus.changed", "surface": null})))
            .unwrap();
        assert_eq!(wm.focus.core(), None, "no focus at all");
    }

    /// The pointer that enters and leaves a node of xp, the effects that
    /// xp drops, and the clients that come and go reach their arms of the
    /// event loop, and none of them fails.
    #[test]
    fn the_pointer_leaves_and_the_clients_go() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-leaves");
        wm.event(wire(
            json!({"event": "pointer.entered", "node": "xp-start", "moved": true}),
        ))
        .unwrap();
        assert_eq!(wm.hover.as_deref(), Some("xp-start"));
        wm.event(wire(json!({"event": "pointer.left", "node": "xp-start"})))
            .unwrap();
        assert_eq!(wm.hover, None, "the pointer left");
        wm.event(wire(json!({"event": "effects.dropped", "client": "xp"})))
            .unwrap();
        wm.event(wire(
            json!({"event": "client.disconnected", "name": "other"}),
        ))
        .unwrap();
        wm.event(wire(json!({"event": "client.connected", "name": "other"})))
            .unwrap();
        assert!(wm.due().is_none(), "nothing is due");
        wm.rest(Instant::now());
    }

    /// A node of another client asks xp to update a look; the request is
    /// answered without a failure whatever its arguments.
    #[test]
    fn a_node_asks_xp_for_an_update() {
        let (mut wm, _methods) = wm_on_fake_core("node-request");
        wm.event(wire(json!({
            "event": "node.requested", "node": "xp-look", "client": "other",
            "action": "update", "args": {}
        })))
        .unwrap();
        let update = wm.requested_look("xp-look", &json!({}));
        assert!(
            update.is_empty(),
            "an update of no window of xp changes nothing"
        );
    }

    /// Another client asks xp to close a window of xp (`node.requested`
    /// close, D31), as the construct does for the focused window of a face
    /// on `Super+x` (co-75): xp closes it, as its own close key does, and a
    /// request for a window that is not xp's closes nothing.
    #[test]
    fn a_close_that_another_client_asks_for_closes_the_window_of_xp() {
        let (mut wm, methods) = wm_on_fake_core("node-close");
        wm.windows
            .push(crate::window::Window::new("s1", None, Some("s1")));
        let applies = || {
            (methods.lock().unwrap().iter())
                .filter(|m| *m == "scene.apply")
                .count()
        };
        let asked = |node: &str| {
            wire(json!({
                "event": "node.requested", "node": node, "client": "construct",
                "action": "close", "args": {}
            }))
        };
        let before = applies();
        wm.event(asked("s9")).unwrap();
        assert_eq!(applies(), before, "no window of xp: nothing closes");
        wm.event(asked("s1")).unwrap();
        assert_eq!(applies(), before + 1, "the close of s1 went out");
    }

    /// Output changes: a new output, and then one removed, keep xp's bars
    /// on the output that remains.
    #[test]
    fn an_output_that_comes_and_goes_moves_the_bars() {
        let (mut wm, _methods) = wm_on_fake_core("outputs");
        assert!(!wm.bars().is_empty(), "xp has its bar");
        wm.event(Event::OutputChanged {
            output: fake_output(),
        })
        .unwrap();
        assert!(
            wm.bars().iter().any(|b| b.output == "X"),
            "the bar stays on X"
        );
        wm.event(Event::OutputRemoved {
            name: "gone".into(),
        })
        .unwrap();
        assert!(
            wm.bars().iter().any(|b| b.output == "X"),
            "a gone output leaves X"
        );
    }

    /// The speaker shows the level of the default output, and says what is
    /// wrong when there is no reading.
    #[test]
    fn the_speaker_tells_the_level_or_what_is_wrong() {
        let (mut wm, _methods) = wm_on_fake_core("speaker");
        assert_eq!(wm.speaker(), taskbar::Speaker::Off, "no reading yet");
        assert_eq!(wm.speaker_tip(), "", "nothing to say yet");
        wm.volume = Some(Reading::Level(Volume {
            percent: 40,
            muted: false,
        }));
        assert_eq!(wm.speaker(), taskbar::Speaker::On(40));
        assert_eq!(wm.speaker_tip(), "Volume 40%");
        wm.volume = Some(Reading::Level(Volume {
            percent: 40,
            muted: true,
        }));
        assert_eq!(wm.speaker(), taskbar::Speaker::Off, "muted");
        assert_eq!(wm.speaker_tip(), wm.volume_words());
        wm.volume = Some(Reading::NoWpctl);
        assert_eq!(wm.speaker(), taskbar::Speaker::Off);
        assert!(!wm.speaker_tip().is_empty(), "what is wrong");
        let _ = wm.icons();
        let _ = wm.helper_tip();
        let _ = wm.now();
    }

    /// The volume keys read the change at the next tick, and the reading
    /// of the mixer is taken from the mixer when it comes.
    #[test]
    fn a_volume_change_waits_for_the_reading() {
        let (mut wm, _methods) = wm_on_fake_core("volume-change");
        let commands = wm.change_volume(chora_kit::volume::Change::Mute, true);
        assert!(commands.is_empty(), "the reading comes later");
    }

    /// A call of xp that is not a method of the plugin is refused with the
    /// method not found.
    #[test]
    fn a_call_xp_does_not_export_is_not_found() {
        let (mut wm, _methods) = wm_on_fake_core("calls-missing");
        let err = wm.method("log_off", Value::Null).unwrap_err();
        assert_eq!(err.code, RpcError::METHOD_NOT_FOUND);
    }
}

mod keys {
    use super::*;

    /// Super alone, pressed and released, opens the Start Menu; another key
    /// in between means a combination, and the menu stays shut.
    #[test]
    fn super_alone_opens_the_start_menu_and_a_combination_does_not() {
        let (mut wm, _methods) = wm_on_fake_core("keys-tap");
        wm.key("Super+Super_L");
        assert!(wm.tap == Some(false), "Super is down alone");
        let _ = wm.key_released("Super+Super_L");
        assert!(wm.panel.menu.is_some(), "the tap opens Start");
        wm.key("Super+Super_L");
        let _ = wm.key_released("Super+Super_L");
        assert!(wm.panel.menu.is_none(), "the second tap closes it");
        wm.key("Super+Super_R");
        wm.key("Super+d");
        assert_eq!(wm.tap, Some(true), "a key went with Super");
        let _ = wm.key_released("Super+Super_R");
        assert!(wm.panel.menu.is_none(), "no tap after a combination");
    }

    /// Round 2 of the simulated users (12-25): Super+Space opened Run over
    /// the open Start menu, and both stayed.
    #[test]
    fn a_key_that_opens_something_else_closes_the_start_menu() {
        for key in ["Super+space", "Super+F1", "Super+a"] {
            let (mut wm, _methods) = wm_on_fake_core("keys-one-menu");
            wm.settings.value.launcher = "true".into();
            wm.toggle_start();
            assert!(wm.panel.menu.is_some(), "{key}: the menu is open");
            wm.key(key);
            assert!(wm.panel.menu.is_none(), "{key} closes the menu");
        }
    }

    /// CO-P2-FIX r1: on a face of a cube, xp swallows the Super chords it
    /// binds nothing for, and the swallowed chord is a combination: the
    /// release of Super after it opens no Start menu.
    #[test]
    fn a_swallowed_chord_on_a_face_opens_no_start_menu() {
        let (mut wm, _methods) = wm_on_fake_core("keys-tap-swallowed");
        let bindings = crate::config::defaults().common.bindings;
        super::super::change_keys(&mut wm.rt, &bindings, CubeKeys::Hosted).unwrap();
        assert_eq!(
            wm.rt.action("Super+q"),
            Some(&KeyAction::Look(Look::Swallow)),
            "the unbound chord is swallowed on a face"
        );
        wm.key("Super+Super_L");
        wm.key("Super+q");
        assert_eq!(wm.tap, Some(true), "the swallowed chord went with Super");
        let _ = wm.key_released("Super+Super_L");
        assert!(wm.panel.menu.is_none(), "no tap after a swallowed chord");
    }

    /// xp-46 (rpx1-1): on a screen of its own xp swallows the Super chords
    /// it binds nothing for, as on a face; the chord is a combination, so
    /// the release of Super after it opens no Start menu, and Super alone
    /// still does.
    #[test]
    fn a_swallowed_chord_on_a_screen_of_xp_opens_no_start_menu() {
        let (mut wm, _methods) = wm_on_fake_core("keys-tap-own-swallowed");
        let bindings = crate::config::defaults().common.bindings;
        super::super::change_keys(&mut wm.rt, &bindings, CubeKeys::Own).unwrap();
        assert!(
            wm.rt.action("Super+q").is_some(),
            "xp-46: the unbound chord is free on a screen of xp"
        );
        wm.key("Super+Super_L");
        wm.key("Super+q");
        assert_eq!(wm.tap, Some(true), "the swallowed chord went with Super");
        let _ = wm.key_released("Super+Super_L");
        assert!(wm.panel.menu.is_none(), "no tap after a swallowed chord");
        wm.key("Super+Super_L");
        let _ = wm.key_released("Super+Super_L");
        assert!(wm.panel.menu.is_some(), "Super alone still opens Start");
    }

    /// ca-4: Super held and a drag with the left button on the desktop
    /// turns the cube; the release of Super after it opens no Start menu.
    #[test]
    fn a_super_drag_opens_no_start_menu() {
        let (mut wm, _methods) = wm_on_fake_core("keys-tap-drag");
        wm.key("Super+Super_L");
        let _ = wm.button("Super+BTN_LEFT", PressState::Pressed, [900.0, 250.0]);
        let _ = wm.button("Super+BTN_LEFT", PressState::Released, [500.0, 250.0]);
        assert_eq!(wm.tap, Some(true), "a button went with Super");
        let _ = wm.key_released("Super+Super_L");
        assert!(wm.panel.menu.is_none(), "no tap after a drag");
    }

    /// Super+d puts the windows of the desktop away, and brings the same
    /// ones back.
    #[test]
    fn super_d_puts_the_windows_away_and_back() {
        let (mut wm, _methods) = wm_on_fake_core("keys-desktop");
        own_window(&mut wm, "s1");
        own_window(&mut wm, "s2");
        wm.key("Super+d");
        assert!(wm.windows.iter().all(|w| w.minimized), "all away");
        wm.key("Super+d");
        assert!(wm.windows.iter().all(|w| !w.minimized), "and back");
    }

    /// Super+d on a second desktop shows that one, and each desktop brings
    /// its own windows back.
    #[test]
    fn super_d_works_on_the_desktop_that_shows() {
        let (mut wm, _methods) = wm_on_fake_core("keys-desktops");
        own_window(&mut wm, "s1");
        wm.key("Super+d");
        wm.show_desktop(1);
        own_window(&mut wm, "s2");
        let away = |wm: &Wm| ["s1", "s2"].map(|s| wm.windows[wm.index(s).unwrap()].minimized);
        wm.key("Super+d");
        assert_eq!((wm.desktop, away(&wm)), (1, [true, true]));
        wm.show_desktop(0);
        wm.key("Super+d");
        assert_eq!((wm.desktop, away(&wm)), (0, [false, true]));
        wm.show_desktop(1);
        wm.key("Super+d");
        assert_eq!((wm.desktop, away(&wm)), (1, [false, false]));
    }

    /// Alt+Tab opens the switcher with the windows of the desktop, moves
    /// its choice on each further press, and its release activates the
    /// choice.
    #[test]
    fn alt_tab_opens_moves_and_chooses_in_the_switcher() {
        let (mut wm, methods) = wm_on_fake_core("alt-tab");
        own_window(&mut wm, "s1");
        own_window(&mut wm, "s2");
        let before = methods.lock().unwrap().len();
        let opened = wm.key("Alt+Tab");
        assert!(wm.switcher.is_some(), "the switcher opened");
        assert!(
            opened.iter().any(|c| matches!(c, Command::Create { .. })),
            "the switcher is drawn"
        );
        assert!(
            sent(&methods, before).iter().any(|m| m == "events.emit"),
            "the others hear of it"
        );
        let moved = wm.key("Alt+Tab");
        assert!(
            moved.iter().any(|c| matches!(c, Command::Update { .. })),
            "the choice moves"
        );
        let chosen = wm.switcher.as_ref().map(|s| s.chosen().to_string());
        let released = wm.key_released("Alt+Tab");
        assert!(wm.switcher.is_none(), "the switcher closed");
        assert!(
            released.iter().any(|c| matches!(c, Command::Remove { .. })),
            "the switcher is removed"
        );
        assert!(chosen.is_some(), "a window was chosen");
    }

    /// Letters typed right after Alt+Tab belong to the chosen window: once
    /// Alt goes up, the keyboard is the first thing that xp sends, before
    /// it gives a key back, tells the others or draws.
    #[test]
    fn the_keyboard_moves_before_the_switcher_closes() {
        let core = chora_kit::testing::FakeCore::start();
        let calls = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let log = calls.clone();
        core.respond(move |method, params| {
            log.lock().unwrap().push(format!("{method} {params}"));
            None
        });
        let mut wm = wm_on_kit_core(&core, "alt-tab-first");
        own_window(&mut wm, "s1");
        own_window(&mut wm, "s2");
        wm.key("Alt+Tab");
        let chosen = wm.switcher.as_ref().unwrap().chosen().to_owned();
        calls.lock().unwrap().clear();
        wm.key_released("Alt+Tab");
        let first = calls.lock().unwrap().first().cloned().unwrap_or_default();
        let given = first.starts_with("scene.apply") && first.contains("focus");
        assert!(given && first.contains(&chosen), "{first}");
    }

    /// The construct holds Alt+Tab over a face of its cube and asks for the
    /// same switcher with `xp.switch`.
    #[test]
    fn the_method_switch_does_what_the_key_does() {
        let (mut wm, _methods) = wm_on_fake_core("switch-method");
        own_window(&mut wm, "s1");
        own_window(&mut wm, "s2");
        let step = |step: &str| serde_json::json!({"step": step});
        wm.call(super::parse_call("switch", step("next")).unwrap())
            .unwrap();
        assert!(wm.switcher.is_some(), "the switcher opened");
        wm.call(super::parse_call("switch", step("choose")).unwrap())
            .unwrap();
        assert!(wm.switcher.is_none(), "a window was chosen");
    }

    /// Alt+Shift+Tab goes back, and a switch with no window opens nothing.
    #[test]
    fn switching_back_and_with_no_window() {
        let (mut wm, _methods) = wm_on_fake_core("alt-back");
        let _ = wm.key("Alt+Shift+Tab");
        assert!(wm.switcher.is_none(), "no window, no switcher");
        own_window(&mut wm, "s1");
        own_window(&mut wm, "s2");
        let _ = wm.key("Alt+Shift+Tab");
        assert!(wm.switcher.is_some(), "the switcher opened back");
        let _ = wm.key("Alt+Shift+Tab");
        let _ = wm.key_released("Alt+Shift+Tab");
        assert!(wm.switcher.is_none());
    }

    /// A client that holds Alt+Escape refuses the grab until it has given
    /// the key up. xp does not sleep and ask again: the loop stays free,
    /// and the grab is made again on the core event `input.ungrabbed`, for
    /// any holder, not only one that xp knows (W7, D117). Another key
    /// given up is no reason to ask again.
    #[test]
    fn alt_escape_is_grabbed_when_the_holder_gives_it_up() {
        let core = chora_kit::testing::FakeCore::start();
        let mut wm = wm_on_kit_core(&core, "alt-escape-held");
        own_window(&mut wm, "s1");
        own_window(&mut wm, "s2");
        core.refuse_next("input.grab");
        wm.key("Alt+Tab");
        assert!(wm.switcher.is_some(), "the switcher shows");
        assert!(
            wm.switch_escape.is_none(),
            "the holder has the key, and xp does not wait for it by sleeping"
        );
        let other = json!({"event": "input.ungrabbed", "binding": "Super+a"});
        wm.event(serde_json::from_value(other).unwrap()).unwrap();
        assert!(wm.switch_escape.is_none(), "Super+a is not the key of xp");
        let free = json!({"event": "input.ungrabbed", "binding": "Alt+Escape"});
        wm.event(serde_json::from_value(free).unwrap()).unwrap();
        assert!(wm.switch_escape.is_some(), "the event made the grab");
        wm.key("Alt+Escape");
        assert!(wm.switch_escape.is_none(), "and Alt+Escape is given back");
    }

    /// The refusal of the Alt+Escape grab by a holder is expected and not
    /// reported on every Alt+Tab (rd-2); a failed socket still is.
    #[test]
    fn only_a_refusal_by_a_holder_is_expected() {
        use chora_scene::ipc::{ClientError, RpcError};
        let held = ClientError::Rpc(RpcError::rejected("Alt+Escape is grabbed already"));
        assert!(super::super::keys::held_by_a_client(&held));
        assert!(!super::super::keys::held_by_a_client(&ClientError::Closed));
        let limit = ClientError::Rpc(RpcError::limit_reached("too many"));
        assert!(!super::super::keys::held_by_a_client(&limit));
    }

    /// Alt+Escape cancels the switch: its key is grabbed while the
    /// switcher shows, and the window stays where it was.
    #[test]
    fn alt_escape_cancels_the_switch() {
        let (mut wm, _methods) = wm_on_fake_core("alt-escape");
        own_window(&mut wm, "s1");
        own_window(&mut wm, "s2");
        wm.key("Alt+Tab");
        assert!(wm.switch_escape.is_some(), "Alt+Escape is grabbed");
        let cancelled = wm.key("Alt+Escape");
        assert!(wm.switcher.is_none(), "the switch is cancelled");
        assert!(wm.switch_escape.is_none(), "and Alt+Escape given back");
        assert!(
            cancelled
                .iter()
                .any(|c| matches!(c, Command::Remove { .. })),
            "the switcher is removed"
        );
        assert!(wm.cancel_switch().is_empty(), "nothing left to cancel");
    }

    /// A window that closes leaves the switcher; the last one closes it.
    #[test]
    fn a_closed_window_leaves_the_switcher() {
        let (mut wm, _methods) = wm_on_fake_core("switcher-drop");
        own_window(&mut wm, "s1");
        own_window(&mut wm, "s2");
        wm.key("Alt+Tab");
        let kept = wm.drop_from_switcher("s1");
        assert!(wm.switcher.is_some(), "s2 is still there");
        assert!(kept.iter().any(|c| matches!(c, Command::Update { .. })));
        wm.drop_from_switcher("s2");
        assert!(wm.switcher.is_none(), "the last one closes it");
        assert!(
            wm.drop_from_switcher("s9").is_empty(),
            "no switcher, no change"
        );
    }

    /// Nothing switches under the shade of Turn Off, and Alt+Space opens
    /// the system menu of the focused window.
    #[test]
    fn the_shade_of_turn_off_stops_the_switch_and_the_system_key() {
        let (mut wm, _methods) = wm_on_fake_core("shade");
        own_window(&mut wm, "s1");
        wm.key(&power_key());
        assert!(wm.dialog.is_some());
        assert!(wm.switch(1).is_empty(), "no switch");
        assert!(wm.toggle_start().is_empty(), "no Start");
        assert!(wm.system_key_pressed().is_empty(), "no system menu");
        assert!(wm.switcher.is_none());
    }

    /// Alt+Space on a focused window opens its system menu, and with no
    /// focus it only closes the open menus.
    #[test]
    fn alt_space_opens_the_system_menu_of_the_focused_window() {
        let (mut wm, _methods) = wm_on_fake_core("system-key");
        own_window(&mut wm, "s1");
        wm.event(wire(json!({"event": "focus.changed", "surface": "s1"})))
            .unwrap();
        let commands = wm.system_key_pressed();
        assert!(!commands.is_empty(), "the system menu of s1 opens");
        assert_eq!(wm.sys_window.as_deref(), Some("s1"), "for s1");
        wm.focused = None;
        let _ = wm.system_key_pressed();
    }

    /// The keys that the core sends arrive as events, and the released
    /// half of a key or a button ends what the press began.
    #[test]
    fn the_key_and_button_events_reach_their_actions() {
        let (mut wm, _methods) = wm_on_fake_core("key-events");
        wm.event(wire(
            json!({"event": "input.key", "binding": "Super+Super_L", "state": "pressed"}),
        ))
        .unwrap();
        wm.event(wire(
            json!({"event": "input.key", "binding": "Super+Super_L", "state": "released"}),
        ))
        .unwrap();
        assert!(wm.panel.menu.is_some(), "the tap opened Start");
        wm.event(wire(
            json!({"event": "node.key", "node": "xp-look", "key": "Menu",
            "code": 127, "state": "pressed", "modifiers": []}),
        ))
        .unwrap();
        wm.event(wire(
            json!({"event": "node.key", "node": "xp-look", "key": "F10",
            "code": 68, "state": "pressed", "modifiers": ["Shift"]}),
        ))
        .unwrap();
        wm.event(wire(
            json!({"event": "input.button", "binding": "Super+BTN_LEFT",
            "state": "pressed", "position": [100.0, 100.0], "output": "X",
            "local": [100.0, 100.0]}),
        ))
        .unwrap();
        assert_eq!(wm.cube_grab, Some((100.0, 100.0)), "the drag began");
        wm.event(wire(
            json!({"event": "input.moved", "binding": "Super+BTN_LEFT",
            "position": [150.0, 100.0], "output": "X", "local": [150.0, 100.0]}),
        ))
        .unwrap();
        wm.event(wire(
            json!({"event": "input.button", "binding": "Super+BTN_LEFT",
            "state": "released", "position": [150.0, 100.0], "output": "X",
            "local": [150.0, 100.0]}),
        ))
        .unwrap();
        assert_eq!(wm.cube_grab, None, "the release ends the drag");
        assert_eq!(wm.desktop, 0, "a drag of 50 px shows no other desktop");
    }

    /// The bindings of the look and the cube are as the defaults say.
    #[test]
    fn the_defaults_bind_the_keys_of_the_looks() {
        let bound = crate::config::defaults().common.bindings;
        assert_eq!(bound["Super+e"], KeyAction::Look(Look::Files));
        assert_eq!(bound["Super+Super_L"], KeyAction::Look(Look::Tap));
        assert_eq!(bound["Super+space"], KeyAction::System(System::Launcher));
    }

    /// Without a dialog the desktop does not fade, and no fade frame
    /// is drawn.
    #[test]
    fn without_a_dialog_the_desktop_does_not_fade() {
        let (wm, _methods) = wm_on_fake_core("no-fade");
        assert!(!wm.fading(), "no fade");
        assert_eq!(wm.fade_frame(Instant::now()), Vec::new());
    }
}

mod fake_core_with_scene {
    use super::*;

    /// On the fake core of the scene, the window of a surface that the
    /// core created is claimed and listed with its origin.
    #[test]
    fn a_created_surface_is_claimed_and_listed() {
        let core = chora_kit::testing::FakeCore::start();
        let mut wm = wm_on_kit_core(&core, "claimed");
        chora_kit::testing::surface(&core.model(), "s1");
        wm.event(chora_kit::testing::created("s1", None)).unwrap();
        assert!(wm.has("s1"), "xp has the window");
        let state = wm.state().unwrap();
        assert!(state.to_string().contains("s1"), "{state}");
    }
}

/// The dialogs that a program opens over its window.
mod family {
    use super::*;
    use chora_kit::testing::{FakeCore, created, created_by, created_child, surface};

    /// An editor with its question, and another program over both.
    fn editor_and_question(core: &FakeCore, tag: &str) -> Wm {
        let mut wm = wm_on_kit_core(core, tag);
        for (id, event) in [
            ("s1", created("s1", None)),
            ("s2", created_child("s2", "s1")),
            ("s3", created("s3", None)),
        ] {
            surface(&core.model(), id);
            wm.event(event).unwrap();
            let commands = wm.resized(id, [400, 300]);
            wm.apply(commands).unwrap();
        }
        wm
    }

    /// The groups of the windows in the scene, the lowest first.
    fn stack(core: &FakeCore) -> Vec<String> {
        let model = core.model();
        let model = model.lock().unwrap();
        let desk = model.scene.node("xp-desk-0").expect("the desktop");
        desk.children.clone()
    }

    /// A maximized editor asks "Save changes?" in a dialog, and the person
    /// clicks the editor beside it: the dialog stays above. The editor has
    /// the keyboard, as a dialog to find a word leaves it there too.
    #[test]
    fn a_window_that_is_raised_takes_its_dialogs_above_it() {
        let core = FakeCore::start().selecting();
        let mut wm = editor_and_question(&core, "family-raise");
        let mut commands = wm.request("s1", SurfaceRequest::Maximize);
        commands.extend(wm.activate("s1"));
        wm.apply(commands).unwrap();
        assert_eq!(stack(&core), ["xp-win-s3", "xp-win-s1", "xp-win-s2"]);
        assert_eq!(wm.focused.as_deref(), Some("s1"));
    }

    /// The desktop portal names the window that asks a moment after its
    /// dialog came, when the person has clicked that window already: the
    /// dialog goes above it then, and no other window or dialog changes
    /// its place. A parent that goes frees the dialog again.
    #[test]
    fn a_dialog_that_names_its_window_late_goes_above_it() {
        let core = FakeCore::start().selecting();
        let mut wm = wm_on_kit_core(&core, "family-late");
        for id in ["s2", "s1", "s3", "s4"] {
            surface(&core.model(), id);
            wm.event(created(id, None)).unwrap();
            let commands = wm.resized(id, [400, 300]);
            wm.apply(commands).unwrap();
        }
        let commands = wm.open_help(0, None);
        wm.apply(commands).unwrap();
        let commands = wm.activate("s4");
        wm.apply(commands).unwrap();
        let order = |ids: [&str; 5]| ids.map(String::from);
        let help = "xp-dlg-help";
        let apart = order(["xp-win-s2", "xp-win-s1", "xp-win-s3", help, "xp-win-s4"]);
        assert_eq!(stack(&core), apart);
        let changed = |parent: Option<&str>| {
            let mut event = json!({"event": "surface.changed", "surface": "s2",
                "size": [400, 300]});
            if let Some(parent) = parent {
                event["parent"] = json!(parent);
            }
            wire(event)
        };
        wm.event(changed(Some("s1"))).unwrap();
        let above = order(["xp-win-s1", "xp-win-s2", "xp-win-s3", help, "xp-win-s4"]);
        assert_eq!(stack(&core), above);
        assert_eq!(wm.focused.as_deref(), Some("s4"), "the keys stay");
        wm.event(changed(None)).unwrap();
        assert_eq!(stack(&core), apart);
    }

    /// xp with the window `s1` in use, and `s2` of a start that is `ago`
    /// old, which the person asked for with their last press or not.
    /// `first` comes between its creation and its first picture.
    fn a_window_after(name: &str, ago: Duration, asked: bool, first: Value) -> (FakeCore, Wm) {
        use chora_kit::launch::{Answer, Launches};
        let core = FakeCore::start().selecting();
        core.outputs(json!([fake_output()]));
        let mut wm = wm_on_kit_core(&core, name);
        for id in ["s1", "s2"] {
            surface(&core.model(), id);
        }
        wm.event(created_by("s1", "probe", None, None)).unwrap();
        let commands = wm.resized("s1", [400, 300]);
        wm.apply(commands).unwrap();
        wm.event(chora_kit::testing::focus_changed(Some("s1")))
            .unwrap();
        let answer = Answer {
            token: "t1".into(),
            pid: None,
            unit: None,
        };
        wm.launches = Launches::with_starter(std::sync::Arc::new(move |_, _| Some(answer.clone())));
        let start = Instant::now().checked_sub(ago).unwrap();
        wm.launches.run("true", ("slow".into(), None), start);
        while wm.launches.check(start + Duration::from_secs(3)).is_empty() {
            assert_eq!(wm.launches.collect(), []);
        }
        let second = json!({"event": "surface.created", "surface": "s2", "app_id": "probe",
            "pid": 2, "token": "t1", "asked": asked});
        wm.event(wire(second)).unwrap();
        if first != Value::Null {
            wm.event(wire(first)).unwrap();
        }
        let commands = wm.resized("s2", [400, 300]);
        wm.apply(commands).unwrap();
        (core, wm)
    }

    /// A window that comes 12 s after its start to a person who went on
    /// typing opens behind the window in use and lights its task button.
    #[test]
    fn a_late_window_opens_behind_the_one_in_use() {
        let (core, wm) = a_window_after("late", Duration::from_secs(12), false, Value::Null);
        assert_eq!(wm.focused.as_deref(), Some("s1"));
        assert_eq!(wm.focus.core(), Some("s1"));
        assert_eq!(stack(&core), ["xp-win-s2", "xp-win-s1"]);
        let late = &wm.windows[wm.index("s2").unwrap()];
        assert!(late.wants && late.shown);
    }

    /// A late window that asks for the whole screen, before or after its
    /// first picture, or names its parent then, stays behind too. The
    /// person comes to it with its task button.
    #[test]
    fn a_late_window_stays_behind_whatever_it_asks_for() {
        let full = json!({"event": "surface.requested", "surface": "s2", "request": "fullscreen"});
        let parent = json!({"event": "surface.changed", "surface": "s2", "size": [400, 300],
            "parent": "s3", "fixed": true});
        for (name, first) in [("late-full", full.clone()), ("late-parent", parent)] {
            let (core, mut wm) = a_window_after(name, Duration::from_secs(12), false, first);
            for asks_again in [false, true] {
                if asks_again {
                    wm.event(wire(full.clone())).unwrap();
                }
                assert_eq!(wm.focused.as_deref(), Some("s1"), "{name} {asks_again}");
                assert_eq!(
                    stack(&core),
                    ["xp-win-s2", "xp-win-s1"],
                    "{name} {asks_again}"
                );
            }
            let at = wm.index("s2").unwrap();
            assert!(wm.windows[at].fullscreen.is_some() && wm.windows[at].wants);
            wm.pressed("xp-task-s2-X", LEFT_BUTTON, [0.0, 0.0]);
            assert_eq!(wm.focused.as_deref(), Some("s2"), "{name}");
        }
    }

    /// The late program opens a second window, plain, a dialog of the first
    /// or one that names its parent afterwards: it brings no token, and
    /// stays behind too, until the person has gone to that program.
    #[test]
    fn a_second_window_of_a_late_program_stays_behind_too() {
        for (name, parent, afterwards) in [
            ("late-second", None, None),
            ("late-dialog", Some("s2"), None),
            ("late-named", None, Some("s2")),
        ] {
            let (core, mut wm) = a_window_after(name, Duration::from_secs(12), false, Value::Null);
            let comes = |wm: &mut Wm, id: &str| {
                surface(&core.model(), id);
                wm.event(wire(
                    json!({"event": "surface.created", "surface": id, "app_id": "slow",
                    "pid": 2, "parent": parent}),
                ))
                .unwrap();
                wm.event(wire(
                    json!({"event": "surface.changed", "surface": id, "app_id": "slow",
                    "size": [400, 300], "parent": afterwards.or(parent)}),
                ))
                .unwrap();
            };
            comes(&mut wm, "s3");
            assert_eq!(wm.focused.as_deref(), Some("s1"), "{name}");
            assert_eq!(stack(&core).last().unwrap(), "xp-win-s1", "{name}");
            assert!(wm.windows[wm.index("s3").unwrap()].wants, "{name}");
            for id in ["s2", "s1"] {
                wm.event(chora_kit::testing::focus_changed(Some(id)))
                    .unwrap();
            }
            comes(&mut wm, "s4");
            assert_eq!(wm.focused.as_deref(), Some("s4"), "{name}: they were there");
        }
    }

    /// `LibreOffice` closes its picture, and its document comes before the
    /// window in use has the keyboard again: it opens behind that one when
    /// the person pressed a key since the picture came.
    #[test]
    fn a_document_right_after_its_picture_stays_behind_a_person_who_types() {
        for (name, pressed, front) in [("gap", 0, "s3"), ("gap-waits", 60_000, "s4")] {
            let (core, mut wm) = a_window_after(name, Duration::ZERO, true, Value::Null);
            for id in ["s3", "s4"] {
                surface(&core.model(), id);
            }
            let created = |id: &str, pid: u32| json!({"event": "surface.created", "surface": id, "app_id": "probe", "pid": pid});
            wm.event(wire(created("s3", 1))).unwrap();
            let commands = wm.resized("s3", [400, 300]);
            wm.apply(commands).unwrap();
            let commands = wm.focus(Some("s2"));
            wm.apply(commands).unwrap();
            for id in ["s3", "s2"] {
                let focus = json!({"event": "focus.changed", "surface": id});
                wm.event(wire(focus)).unwrap();
            }
            let none = json!({"event": "focus.changed", "surface": null});
            wm.event(wire(none)).unwrap();
            let gone = json!({"event": "surface.destroyed", "surface": "s2"});
            wm.event(wire(gone)).unwrap();
            let mut document = created("s4", 3);
            document["pressed_ms"] = pressed.into();
            wm.event(wire(document)).unwrap();
            assert_eq!(wm.focused.as_deref(), Some(front), "{name}");
        }
    }

    /// The person went to the dialog of a late program and closed it: the
    /// keyboard went to the window that they had typed in before.
    #[test]
    fn the_dialog_of_a_late_program_brings_its_window_along() {
        let ago = Duration::from_secs(12);
        let (core, mut wm) = a_window_after("late-along", ago, false, Value::Null);
        surface(&core.model(), "s3");
        let parent = json!({"event": "surface.created", "surface": "s3", "app_id": "slow",
            "pid": 2, "parent": "s2"});
        wm.event(wire(parent)).unwrap();
        let commands = wm.resized("s3", [200, 100]);
        wm.apply(commands).unwrap();
        assert_eq!(wm.focused.as_deref(), Some("s1"));
        let commands = wm.pressed("xp-task-s3-X", LEFT_BUTTON, [0.0, 0.0]);
        wm.apply(commands).unwrap();
        assert_eq!(wm.focused.as_deref(), Some("s3"));
        assert_eq!(stack(&core), ["xp-win-s1", "xp-win-s2", "xp-win-s3"]);
        let gone = json!({"event": "surface.destroyed", "surface": "s3"});
        wm.event(wire(gone)).unwrap();
        assert_eq!(wm.focused.as_deref(), Some("s2"));
    }

    /// xp with `s1` in use and a menu that the person opened before the
    /// window `s3` of a start comes.
    fn a_window_under(
        name: &str,
        menu: &str,
        secs: u64,
        known: bool,
        asked: bool,
    ) -> (FakeCore, Wm) {
        let ago = Duration::from_secs(secs);
        let (core, mut wm) = a_window_after(name, ago, false, Value::Null);
        wm.event(chora_kit::testing::focus_changed(Some("s1")))
            .unwrap();
        let commands = match menu {
            "start" => wm.press_start("X"),
            _ => wm.show_menu(context::desktop(), [600, 300]),
        };
        wm.apply(commands).unwrap();
        surface(&core.model(), "s3");
        let token = if known { "t1" } else { "other" };
        let new = json!({"event": "surface.created", "surface": "s3", "pid": 3,
            "token": token, "asked": asked});
        wm.event(wire(new)).unwrap();
        let commands = wm.resized("s3", [400, 300]);
        wm.apply(commands).unwrap();
        (core, wm)
    }

    /// The node and the window that have the keyboard in the core.
    fn holders(core: &FakeCore) -> [Option<String>; 2] {
        let model = core.model();
        let model = model.lock().unwrap();
        let scene = &model.scene;
        [scene.focused_node(), scene.focused_surface()].map(|id| id.map(String::from))
    }

    /// The person starts a program and looks for the next one in the Start
    /// menu, or opens another menu, before its window comes: the menu stays
    /// and has the keys, and the window opens below it as the one in use.
    /// Escape gives it the keyboard. A late one stays behind `s1`.
    #[test]
    fn a_window_of_a_start_leaves_a_menu_that_was_opened_after_it() {
        for menu in ["start", "context"] {
            for (secs, used) in [(0, "s3"), (2, "s1")] {
                let name = format!("menu-{menu}-{secs}");
                let (core, mut wm) = a_window_under(&name, menu, secs, true, false);
                let open = |wm: &Wm| [wm.panel.menu.is_some(), wm.context.is_some()];
                assert_eq!(open(&wm), [menu == "start", menu != "start"], "{name}");
                let node = if menu == "start" {
                    KEYS
                } else {
                    context::FOCUS
                };
                assert_eq!(holders(&core)[0].as_deref(), Some(node), "{name}");
                assert_eq!(wm.focused.as_deref(), Some(used), "{name}");
                let top = format!("xp-win-{used}");
                assert_eq!(stack(&core).last(), Some(&top), "{name}");
                let commands = [wm.close_context(), wm.close_menu()].concat();
                wm.apply(commands).unwrap();
                assert_eq!(holders(&core), [None, Some(used.to_owned())], "{name}");
            }
        }
    }

    /// The window below the Start menu asks for the whole screen: the menu
    /// keeps the keys.
    #[test]
    fn a_window_that_fills_the_screen_leaves_the_menu_its_keys() {
        let (core, mut wm) = a_window_under("menu-full", "start", 0, true, false);
        let full = json!({"event": "surface.requested", "surface": "s3", "request": "fullscreen"});
        wm.event(wire(full)).unwrap();
        assert_eq!(holders(&core), [Some(KEYS.into()), Some("s3".into())]);
        assert!(wm.panel.menu.is_some());
    }

    /// A window that the person asked for with their last press, as the
    /// next program that they start from the menu, or one of an unknown
    /// start, shuts the menu, which would cover it.
    #[test]
    fn a_window_that_the_person_asks_for_shuts_the_menus() {
        for menu in ["start", "context"] {
            for (known, asked) in [(true, true), (false, false)] {
                let name = format!("shuts-{menu}-{known}");
                let (core, wm) = a_window_under(&name, menu, 2, known, asked);
                assert!(wm.panel.menu.is_none() && wm.context.is_none(), "{name}");
                assert_eq!(holders(&core), [None, Some("s3".into())], "{name}");
                assert_eq!(stack(&core).last().unwrap(), "xp-win-s3", "{name}");
            }
        }
    }

    /// The program list is a process of its own and tells xp of its start,
    /// so that its window can come late too.
    #[test]
    fn a_start_of_the_program_list_is_known() {
        let mut wm = wm_on_kit_core(&FakeCore::start().selecting(), "told");
        let told = wm.method("starts_here", json!({"token": "t3"}));
        assert_eq!(told, Ok(Value::Null));
        let new = chora_kit::wm::Created::of(&created_by("s3", "slow", None, Some("t3"))).unwrap();
        assert_eq!(wm.launches.late(&new), Some(false), "known, and soon");
    }

    /// One that comes soon, or that the person waited for, takes the keys.
    #[test]
    fn a_window_that_the_person_waits_for_takes_the_keys() {
        for (name, secs, asked) in [("soon", 0, false), ("waited", 12, true)] {
            let (core, wm) = a_window_after(name, Duration::from_secs(secs), asked, Value::Null);
            assert_eq!(wm.focused.as_deref(), Some("s2"), "{name}");
            assert_eq!(stack(&core), ["xp-win-s1", "xp-win-s2"], "{name}");
        }
    }

    /// What `state.get` tells of the stack, and what a restart finds.
    #[test]
    fn the_state_and_a_restart_know_the_dialog_above_its_window() {
        let core = FakeCore::start().selecting();
        core.outputs(json!([fake_output()]));
        let mut wm = editor_and_question(&core, "family-state");
        wm.activate("s1");
        let state = wm.state_value();
        let windows = state["windows"].as_array().unwrap().iter();
        let ids: Vec<&Value> = windows.map(|w| &w["surface"]).collect();
        assert_eq!(ids, ["s3", "s1", "s2"]);
        let commands = wm.keep_for_restart();
        wm.apply(commands).unwrap();
        drop(wm);
        let mut again = wm_on_kit_core(&core, "family-again");
        let commands = again.activate("s1");
        again.apply(commands).unwrap();
        assert_eq!(stack(&core), ["xp-win-s3", "xp-win-s1", "xp-win-s2"]);
    }

    /// The dialog that lies above its window does not take the place of the
    /// window in Alt+Tab, nor its keyboard when another window goes or the
    /// person comes back from another desktop.
    #[test]
    fn a_window_under_its_dialog_stays_the_one_in_use() {
        let core = FakeCore::start().selecting();
        let mut wm = editor_and_question(&core, "family-use");
        wm.activate("s1");
        wm.switch(1);
        let chosen = wm.switcher.as_ref().map(|s| s.chosen().to_owned());
        assert_eq!(chosen.as_deref(), Some("s3"), "the other program");
        wm.choose_switched();
        wm.minimize("s3");
        assert_eq!(wm.focused.as_deref(), Some("s1"), "after a minimize");
        wm.show_desktop(1);
        wm.show_desktop(0);
        assert_eq!(wm.focused.as_deref(), Some("s1"), "after a turn");
    }
}

mod output {
    use super::*;

    /// An output of the fake core with another name, place and size.
    fn output_named(name: &str, position: [i32; 2], size: [i32; 2]) -> chora_scene::OutputInfo {
        let mut out = fake_output();
        out.name = name.into();
        out.position = position;
        out.size = size;
        out.work_area = [position[0], position[1], size[0], size[1]];
        out.default_work_area = out.work_area;
        out
    }

    /// A window of xp at a place of its output, with a size.
    fn placed(wm: &mut Wm, surface: &str, pos: [i32; 2], size: [i32; 2]) {
        own_window(wm, surface);
        let win = wm.windows.last_mut().unwrap();
        win.pos = pos;
        win.size = Some(size);
    }

    /// Another scale of the left screen moves the right one in the layout.
    /// Each window stays at its place on its screen, whichever screen the
    /// core tells of first.
    #[test]
    fn the_windows_of_a_screen_that_moves_in_the_layout_go_along() {
        let layout = |scale: i32| {
            let left = output_named("X", [0, 0], [1920 / scale, 1200 / scale]);
            let right = output_named("Y", [1920 / scale, 0], [1920, 1080]);
            [left, right]
        };
        for order in [[0, 1], [1, 0]] {
            let core = chora_kit::testing::FakeCore::start().selecting();
            let now = std::sync::Arc::new(std::sync::Mutex::new(layout(2)));
            let list = std::sync::Arc::clone(&now);
            core.outputs_by(move || serde_json::json!(*list.lock().unwrap()));
            let mut wm = wm_on_kit_core(&core, &format!("layout-{}", order[0]));
            placed(&mut wm, "left", [100, 100], [400, 300]);
            placed(&mut wm, "right", [960 + 40, 100], [400, 300]);
            for (scale, x) in [(1, 1960), (2, 1000)] {
                let screens = layout(scale);
                now.lock().unwrap().clone_from(&screens);
                for i in order {
                    let output = screens[i].clone();
                    wm.event(Event::OutputChanged { output }).unwrap();
                }
                let places: Vec<_> = wm.windows.iter().map(|w| w.pos).collect();
                assert_eq!(places, [[100, 100], [x, 100]], "{order:?} at {scale}");
            }
        }
    }

    /// A screen comes; the core keeps the room of the bar that it had.
    fn comes(wm: &mut Wm, name: &str, position: [i32; 2], size: [i32; 2]) {
        let mut output = output_named(name, position, size);
        let bar = wm.reserved.get(name).copied().unwrap_or(0);
        output.work_area[3] -= bar;
        output.default_work_area[3] -= bar;
        wm.event(Event::OutputChanged { output }).unwrap();
    }

    fn goes(wm: &mut Wm, name: &str) {
        wm.event(Event::OutputRemoved { name: name.into() })
            .unwrap();
    }

    /// The cable is pulled and comes back: each window is where it was, a
    /// large one as large, one that filled the screen fills it.
    #[test]
    fn the_windows_go_back_to_their_screen_when_it_returns() {
        let (mut wm, _methods) = wm_on_fake_core("output-back");
        comes(&mut wm, "Y", [1280, 0], [2560, 1440]);
        placed(&mut wm, "here", [50, 60], [300, 200]);
        placed(&mut wm, "plain", [3000, 900], [600, 400]);
        placed(&mut wm, "large", [1300, 20], [2000, 1200]);
        placed(&mut wm, "over", [3700, 1300], [600, 400]);
        placed(&mut wm, "max", [1400, 100], [500, 300]);
        placed(&mut wm, "full", [1500, 200], [500, 300]);
        wm.toggle_maximize("max");
        wm.fullscreen("full", None);
        let seats = |wm: &Wm| -> Vec<_> {
            (wm.windows.iter())
                .map(|w| (w.rect(), w.spot(), w.restore))
                .collect()
        };
        let before = seats(&wm);
        goes(&mut wm, "Y");
        assert!(wm.windows.iter().all(|w| w.pos[0] < 1280), "all on X");
        comes(&mut wm, "Y", [1280, 0], [2560, 1440]);
        assert_eq!(seats(&wm), before);
        assert!(wm.windows.iter().all(|w| w.away.is_none()));
    }

    /// The screen comes back at the other side of the laptop.
    #[test]
    fn the_windows_go_back_to_the_new_place_of_their_screen() {
        let (mut wm, _methods) = wm_on_fake_core("output-side");
        comes(&mut wm, "Y", [1280, 0], [2560, 1440]);
        placed(&mut wm, "plain", [1380, 100], [600, 400]);
        goes(&mut wm, "Y");
        wm.start_resize(
            "plain",
            chora_kit::wm::resize::Edges::default(),
            [0; 4],
            [0.0, 0.0],
        );
        wm.resize = None;
        comes(&mut wm, "Y", [-2560, 0], [2560, 1440]);
        assert_eq!(wm.windows[0].pos, [-2460, 100]);
    }

    /// What the person moved, resized or closed meanwhile is theirs.
    #[test]
    fn a_window_that_the_person_took_meanwhile_stays() {
        let (mut wm, _methods) = wm_on_fake_core("output-taken");
        comes(&mut wm, "Y", [1280, 0], [2560, 1440]);
        placed(&mut wm, "moved", [1380, 100], [300, 200]);
        placed(&mut wm, "sized", [1480, 200], [300, 200]);
        placed(&mut wm, "closed", [1580, 300], [300, 200]);
        placed(&mut wm, "maxed", [1680, 400], [300, 200]);
        goes(&mut wm, "Y");
        wm.windows[0].pos = [10, 10];
        let from = wm.windows[1].rect();
        let right = chora_kit::wm::resize::Edges {
            right: true,
            ..Default::default()
        };
        wm.start_resize("sized", right, from, [0.0, 0.0]);
        wm.pull_resize([50.0, 0.0]);
        wm.resize = None;
        wm.forget("closed");
        wm.toggle_maximize("maxed");
        comes(&mut wm, "Y", [1280, 0], [2560, 1440]);
        assert!(wm.windows.iter().all(|w| w.pos[0] < 1280), "all stay on X");
    }

    /// The lid is closed: the monitor is the only screen, and the laptop
    /// comes for it, elsewhere in the layout, until it is back.
    #[test]
    fn the_windows_follow_when_the_only_screen_changes() {
        let (mut wm, _methods) = wm_on_fake_core("output-only");
        comes(&mut wm, "Y", [1280, 0], [2560, 1440]);
        goes(&mut wm, "X");
        placed(&mut wm, "plain", [3000, 900], [600, 400]);
        let before = wm.windows[0].rect();
        goes(&mut wm, "Y");
        comes(&mut wm, "X", [0, 0], [1280, 800]);
        let [x, y, w, h] = wm.windows[0].rect();
        assert!(
            x >= 0 && y >= 0 && x + w <= 1280 && y + h <= 800,
            "{x} {y} {w} {h}"
        );
        comes(&mut wm, "Y", [1280, 0], [2560, 1440]);
        assert_eq!(wm.windows[0].rect(), before);
    }

    /// The laptop gets another scale while the windows of the monitor lie
    /// on it, and the monitor comes back on another connector of the dock.
    #[test]
    fn the_windows_know_their_monitor_on_another_connector() {
        let core = chora_kit::testing::FakeCore::start().selecting();
        let x = |w, h| (output_named("X", [0, 0], [w, h]), None);
        let y = |name, monitor: &str| {
            let output = output_named(name, [1280, 0], [2560, 1440]);
            (output, Some(monitor.to_owned()))
        };
        let now = std::sync::Arc::new(std::sync::Mutex::new(vec![x(1280, 800)]));
        let list = std::sync::Arc::clone(&now);
        core.outputs_by(move || {
            let listed = |(info, monitor): &(chora_scene::OutputInfo, Option<String>)| {
                chora_scene::ListedOutput {
                    info: info.clone(),
                    in_use: false,
                    monitor: monitor.clone(),
                }
            };
            serde_json::json!(list.lock().unwrap().iter().map(listed).collect::<Vec<_>>())
        });
        let mut wm = wm_on_kit_core(&core, "monitor-connector");
        let plugged = |wm: &mut Wm, there: Vec<_>, gone: Option<&str>| {
            now.lock().unwrap().clone_from(&there);
            if let Some(name) = gone {
                goes(wm, name);
            }
            for (output, _) in there {
                wm.event(Event::OutputChanged { output }).unwrap();
            }
        };
        plugged(&mut wm, vec![x(1280, 800), y("DP-1", "Dell 7")], None);
        placed(&mut wm, "plain", [2380, 700], [300, 200]);
        plugged(&mut wm, vec![x(1280, 800)], Some("DP-1"));
        plugged(&mut wm, vec![x(960, 600)], None);
        assert!(wm.windows[0].pos[0] < 960);
        plugged(&mut wm, vec![x(1280, 800), y("DP-1", "LG 1")], None);
        assert!(wm.windows[0].pos[0] < 1280, "another monitor");
        plugged(&mut wm, vec![x(1280, 800)], Some("DP-1"));
        plugged(&mut wm, vec![x(1280, 800), y("DP-3", "Dell 7")], None);
        assert_eq!(wm.windows[0].pos, [2380, 700]);
    }

    /// A smaller output keeps its windows: one that does not fit shrinks,
    /// one that sticks out moves in, and one that is inside stays.
    #[test]
    fn a_smaller_output_keeps_its_windows_on_it() {
        let (mut wm, _methods) = wm_on_fake_core("output-shrink");
        placed(&mut wm, "big", [100, 100], [900, 600]);
        placed(&mut wm, "moved", [600, 300], [200, 100]);
        placed(&mut wm, "inside", [10, 10], [100, 100]);
        wm.event(Event::OutputChanged {
            output: output_named("X", [0, 0], [640, 400]),
        })
        .unwrap();
        let [x, y, w, h] = wm.windows[0].rect();
        assert!(
            x >= 0 && y >= 0 && x + w <= 640 && y + h <= 400,
            "big fits: {:?}",
            wm.windows[0].rect()
        );
        assert_ne!(wm.windows[1].pos, [600, 300], "moved in");
        assert_eq!(wm.windows[2].pos, [10, 10], "untouched");
    }

    /// A maximized window fills the area of its output when the output
    /// changes size.
    #[test]
    fn a_maximized_window_fills_the_smaller_output() {
        let (mut wm, _methods) = wm_on_fake_core("output-maximized");
        placed(&mut wm, "max", [100, 100], [900, 600]);
        wm.windows[0].restore = Some([100, 100, 300, 200]);
        wm.event(Event::OutputChanged {
            output: output_named("X", [0, 0], [640, 400]),
        })
        .unwrap();
        assert_eq!(wm.windows[0].pos, [0, 0], "fills from the corner");
        assert_eq!(
            wm.windows[0].size.map(|s| s[0]),
            Some(640),
            "the width of the output"
        );
    }

    /// Restore after the output became smaller: the window comes back on
    /// the screen, not at its old place beyond the edge.
    #[test]
    fn a_maximized_window_is_restored_onto_the_smaller_output() {
        let (mut wm, _methods) = wm_on_fake_core("output-restore");
        placed(&mut wm, "s1", [1000, 500], [300, 200]);
        placed(&mut wm, "s2", [10, 10], [300, 200]);
        for id in ["s1", "s2"] {
            wm.toggle_maximize(id);
        }
        let output = output_named("X", [0, 0], [640, 400]);
        wm.event(Event::OutputChanged { output }).unwrap();
        for id in ["s1", "s2"] {
            wm.toggle_maximize(id);
        }
        let frame = wm.windows[0].rect();
        assert_eq!(window::inside(frame, wm.work_area()), frame);
        assert_eq!(wm.windows[0].size, Some([300, 200]));
        assert_eq!(wm.windows[1].pos, [10, 10], "it was inside");
    }

    /// The taskbar that hides itself slides in and out, and the core tells
    /// the other work area each time: the room for windows is the same for
    /// xp, so a window or a dialog over the edge of the screen stays there.
    #[test]
    fn a_window_over_the_edge_stays_there_as_the_taskbar_comes_and_goes() {
        let with = |reserved: i32| {
            let mut output = output_named("X", [0, 0], [1280, 800]);
            output.work_area[3] -= reserved;
            output.default_work_area = output.work_area;
            output
        };
        let core = chora_kit::testing::FakeCore::start().selecting();
        let list = std::sync::Arc::new(std::sync::Mutex::new([with(0)]));
        let now = std::sync::Arc::clone(&list);
        core.outputs_by(move || serde_json::json!(*now.lock().unwrap()));
        let mut wm = wm_on_kit_core(&core, "output-auto-hide");
        let told = |wm: &mut Wm, reserved: i32| {
            wm.reserved.insert("X".into(), reserved);
            let output = with(reserved);
            *list.lock().unwrap() = [output.clone()];
            wm.event(Event::OutputChanged { output }).unwrap();
        };
        told(&mut wm, 30);
        placed(&mut wm, "s1", [1100, 100], [400, 300]);
        wm.open_help(0, None);
        let dialog = wm.panels[0].window();
        dialog.press(&mut wm.theme, "xp-dlg-help-title", [0.0, 0.0]);
        dialog.drag([600.0, 300.0], [0, 0, 1280, 770]);
        let before = (wm.windows[0].rect(), wm.panels[0].window_ref().frame());
        for reserved in [2, 30] {
            told(&mut wm, reserved);
            let now = (wm.windows[0].rect(), wm.panels[0].window_ref().frame());
            assert_eq!(now, before, "with {reserved} pixels reserved");
        }
    }

    /// The windows of a large monitor that goes show whole on the screen of
    /// the laptop, also one that is minimized; one larger than the screen
    /// takes its size.
    #[test]
    fn the_windows_of_a_monitor_that_goes_show_whole() {
        let (mut wm, _methods) = wm_on_fake_core("output-whole");
        wm.event(Event::OutputChanged {
            output: output_named("Y", [1280, 0], [2560, 1440]),
        })
        .unwrap();
        placed(&mut wm, "far", [3316, 1088], [368, 268]);
        placed(&mut wm, "minimized", [3316, 1088], [368, 268]);
        wm.windows[1].shown = false;
        placed(&mut wm, "large", [1300, 20], [2000, 1200]);
        wm.event(Event::OutputRemoved { name: "Y".into() }).unwrap();
        let [ax, ay, aw, ah] = wm.work_area();
        for window in &wm.windows {
            let [x, y, w, h] = window.rect();
            assert!(x >= ax && y >= ay, "{}: {x} {y}", window.surface);
            assert!(
                x + w <= ax + aw && y + h <= ay + ah,
                "{}: {:?}",
                window.surface,
                window.rect()
            );
        }
    }

    /// The frames of the dialogs of every desktop.
    fn dialogs(wm: &mut Wm) -> Vec<Rect> {
        let mut frames = Vec::new();
        for desktop in 0..DESKTOPS {
            wm.show_desktop(desktop);
            frames.extend(wm.panels.iter().map(|p| p.window_ref().frame()));
        }
        frames
    }

    /// The Control Panel on the monitor that goes, and Help there on another
    /// desktop, show on the screen that is left; the core hears it.
    #[test]
    fn the_dialogs_of_a_monitor_that_goes_show_whole() {
        let (mut wm, _methods) = wm_on_fake_core("output-dialogs");
        let far = output_named("Y", [1280, 0], [1280, 800]);
        wm.event(Event::OutputChanged { output: far }).unwrap();
        wm.open_date_dialog([1280, 0, 1280, 770]);
        wm.show_desktop(1);
        wm.open_control_panel([1280, 0, 1280, 770]);
        let commands = wm.output_removed("Y");
        for dialog in ["xp-dlg-datetime", "xp-dlg-control"] {
            let told = |c: &Command| {
                matches!(c, Command::Update { id, props } if id == dialog
                    && props.transform.is_some())
            };
            assert!(commands.iter().any(told), "{dialog}: {commands:?}");
        }
        let area = wm.work_area();
        for frame in dialogs(&mut wm) {
            assert_eq!(window::inside(frame, area), frame, "in {area:?}");
        }
    }

    /// A menu or the Turn Off dialog on a monitor that goes shuts with it,
    /// so that the next click is not lost on it; those of the screen that is
    /// left stay.
    #[test]
    fn what_is_open_on_a_monitor_that_goes_shuts() {
        for (output, stays) in [("Y", false), ("X", true)] {
            let (mut wm, _methods) = wm_on_fake_core("output-open");
            let far = output_named("Y", [1280, 0], [1280, 800]);
            wm.event(Event::OutputChanged { output: far }).unwrap();
            let left = if output == "Y" { 1280 } else { 0 };
            wm.show_menu(context::speaker(), [left + 600, 300]);
            wm.output_removed("Y");
            assert_eq!(wm.context.is_some(), stays, "the menu on {output}");
        }
        for (output, stays) in [("Y", false), ("X", true)] {
            let (mut wm, _methods) = wm_on_fake_core("output-turn-off");
            let far = output_named("Y", [1280, 0], [1280, 800]);
            wm.event(Event::OutputChanged { output: far }).unwrap();
            wm.open_dialog(Mode::TurnOff, Some(output));
            wm.output_removed("Y");
            assert_eq!(wm.dialog.is_some(), stays, "Turn Off on {output}");
        }
    }

    /// Help opens on the screen whose Start menu asks for it.
    #[test]
    fn help_opens_where_it_is_asked_for() {
        let (mut wm, _methods) = wm_on_fake_core("output-help");
        let far = output_named("Y", [1280, 0], [1280, 800]);
        wm.event(Event::OutputChanged { output: far }).unwrap();
        wm.press_start("Y");
        wm.close_and_run(&Action::Help, None, None);
        let [x, ..] = wm.panels[0].window_ref().frame();
        assert!(x >= 1280, "{x}");
    }

    /// Apply of a larger scale in Display Properties: its buttons are still
    /// on the screen. A dialog that is inside stays where it is.
    #[test]
    fn a_dialog_stays_on_an_output_that_becomes_smaller() {
        let (mut wm, _methods) = wm_on_fake_core("output-dialog-scale");
        wm.open_display_dialog([0, 0, 1280, 770]);
        let before = wm.panels[0].window_ref().frame();
        let output = output_named("X", [0, 0], [1200, 760]);
        wm.event(Event::OutputChanged { output }).unwrap();
        assert_eq!(wm.panels[0].window_ref().frame(), before);
        let output = output_named("X", [0, 0], [640, 500]);
        wm.event(Event::OutputChanged { output }).unwrap();
        let frame = wm.panels[0].window_ref().frame();
        assert_eq!(window::inside(frame, wm.work_area()), frame);
    }

    /// The windows of a removed output go to the output that remains, to
    /// the same place as far as it fits; a maximized one fills it. The
    /// menu of the removed output closes.
    #[test]
    fn the_windows_of_a_removed_output_go_to_the_other_one() {
        let (mut wm, _methods) = wm_on_fake_core("output-remove");
        wm.event(Event::OutputChanged {
            output: output_named("Y", [1280, 0], [1280, 800]),
        })
        .unwrap();
        placed(&mut wm, "plain", [100, 100], [300, 200]);
        wm.windows[0].restore = Some([100, 100, 300, 200]);
        placed(&mut wm, "max", [200, 200], [300, 200]);
        wm.windows[1].restore = Some([200, 200, 300, 200]);
        wm.press_taskbar(taskbar::Part::Start("X".into()));
        assert!(wm.panel.menu.is_some(), "the menu of X is open");
        wm.event(Event::OutputRemoved { name: "X".into() }).unwrap();
        assert!(wm.panel.menu.is_none(), "the menu of X closed");
        assert!(
            wm.windows[0].pos[0] >= 1280,
            "plain moved to Y: {:?}",
            wm.windows[0].pos
        );
        assert!(wm.windows[1].pos[0] >= 1280, "max moved to Y");
        assert!(
            wm.bars().iter().all(|b| b.output == "Y"),
            "only Y has a bar"
        );
    }
}

mod choices {

    use super::*;

    /// The settings of the Control Panel change what they say: the scale
    /// goes to the core, and Keyboard Shortcuts opens the help on the keys.
    #[test]
    fn the_control_panel_settings_change_what_they_say() {
        let (mut wm, methods) = wm_on_fake_core("settings");
        let before = methods.lock().unwrap().len();
        wm.set(&Setting::Scale(150), Some("X"));
        assert!(
            sent(&methods, before)
                .iter()
                .any(|m| m == "output.configure"),
            "the scale goes to the core"
        );
        let saved = chora_kit::system::load_beside(wm.settings.file());
        assert_eq!(
            saved.display.scales["X"], 150,
            "and stays for the next login"
        );
        wm.set(&Setting::Keys, None);
        let help = |p: &Panel| matches!(p, Panel::Help(_));
        assert!(wm.panels.iter().any(help), "the table of the keys");
    }

    /// The Control Panel opens its dialogs on the taskbar, the date and the
    /// display, and a second open of one raises it instead of a new one.
    #[test]
    fn the_control_panel_opens_its_dialogs_once() {
        let (mut wm, _methods) = wm_on_fake_core("panel-dialogs");
        wm.set(&Setting::Taskbar, None);
        wm.set(&Setting::DateTime, None);
        wm.set(&Setting::Display, None);
        let open = wm.panels.len();
        wm.set(&Setting::Sounds, None);
        let open = open + 1;
        assert_eq!((open, wm.panels.len()), (4, 4));
        wm.set(&Setting::Taskbar, None);
        assert_eq!(
            wm.panels.len(),
            open,
            "the taskbar dialog is raised, not new"
        );
    }

    /// Turn Off opens the dialog, and a press outside it closes it, with
    /// the fade that goes with it.
    #[test]
    fn a_press_outside_the_dialog_closes_it() {
        let (mut wm, _methods) = wm_on_fake_core("dialog-outside");
        wm.key(&power_key());
        assert!(wm.dialog.is_some(), "the dialog opened");
        let closed = wm.press_dialog("nowhere");
        assert!(wm.dialog.is_none(), "closed");
        assert!(!closed.is_empty(), "the dialog is removed");
        assert!(
            wm.press_dialog("nowhere").is_empty(),
            "nothing left to close"
        );
    }

    /// A press on an enabled button of the dialog shows it pressed and
    /// keeps the dialog open, and so does a press on a disabled part of it;
    /// a press on a node outside the dialog closes it.
    #[test]
    fn a_press_on_a_button_keeps_the_dialog_open() {
        let (mut wm, _methods) = wm_on_fake_core("dialog-button");
        wm.key(&power_key());
        let pressed = wm.press_dialog("xp-session-button-1");
        assert!(!pressed.is_empty(), "the button looks pressed");
        assert!(wm.dialog.is_some(), "still open");
        wm.press_dialog("xp-session-button-99");
        assert!(wm.dialog.is_some(), "a part of the dialog keeps it open");
        wm.press_dialog("xp-desktop");
        assert!(wm.dialog.is_none(), "a node outside the dialog closes it");
    }

    /// Cancel closes the dialog and changes nothing.
    #[test]
    fn cancel_changes_nothing() {
        let (mut wm, _methods) = wm_on_fake_core("choose-cancel");
        wm.key(&power_key());
        assert!(
            !wm.choose(Choice::Cancel).is_empty(),
            "the dialog is removed"
        );
        assert!(wm.dialog.is_none());
    }

    /// Each choice of the dialog runs the command of the settings when one
    /// is set. The commands here are `true`, so nothing changes.
    #[test]
    fn each_choice_runs_the_command_of_the_settings() {
        let (mut wm, _methods) = wm_on_fake_core("choose-settings");
        wm.settings.value.session.log_off = Some("true".into());
        wm.settings.value.session.turn_off = Some("true".into());
        wm.settings.value.session.restart = Some("true".into());
        wm.settings.value.session.stand_by = Some("true".into());
        wm.effects.toggles.sounds = false;
        for choice in [
            Choice::LogOff,
            Choice::TurnOff,
            Choice::Restart,
            Choice::StandBy,
        ] {
            wm.key(&power_key());
            assert!(wm.dialog.is_some());
            let _ = wm.choose(choice);
            assert!(wm.dialog.is_none(), "the choice closes the dialog");
        }
    }

    /// A shared script that is not installed says so in a balloon, and the
    /// choice that needs it does nothing else.
    #[test]
    fn a_missing_shared_script_is_told_in_a_balloon() {
        let (mut wm, methods) = wm_on_fake_core("shared-missing");
        let before = methods.lock().unwrap().len();
        wm.run_shared("no-such-script", &["arg"]);
        let sent = methods.lock().unwrap().len() - before;
        assert_eq!(sent, 1, "one balloon goes to the notification server");
    }

    /// A dialog fades the desktop while it is open, and the fade ends with
    /// the dialog.
    #[test]
    fn the_desktop_fades_while_a_dialog_is_open() {
        let (mut wm, _methods) = wm_on_fake_core("fade-dialog");
        wm.key(&power_key());
        assert!(wm.fade.on(), "the dialog starts the fade");
        assert!(wm.fading(), "the desktop fades");
        assert!(
            !wm.fade_frame(Instant::now()).is_empty(),
            "a frame of the fade"
        );
        wm.choose(Choice::Cancel);
        assert!(!wm.fade.on(), "the fade ends with the dialog");
        assert!(!wm.fading());
        assert_eq!(
            wm.fade_frame(Instant::now()),
            Vec::new(),
            "no frame after it"
        );
    }
}

mod press {
    use super::*;
    use crate::decoration::Button;
    use context::Act;

    /// A window of xp at a place and a size, framed as a client draws it.
    fn placed(wm: &mut Wm, surface: &str, pos: [i32; 2], size: [i32; 2]) {
        own_window(wm, surface);
        let win = wm.windows.last_mut().unwrap();
        win.pos = pos;
        win.size = Some(size);
        win.framed = true;
    }

    /// A press on a task button activates the window, and a second press on
    /// the active one minimizes it; a third press brings it back.
    #[test]
    fn a_task_button_activates_then_minimizes_then_restores() {
        let (mut wm, _methods) = wm_on_fake_core("task-button");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.pressed("xp-task-s1-X", LEFT_BUTTON, [0.0, 0.0]);
        assert_eq!(wm.focused.as_deref(), Some("s1"), "activated");
        wm.pressed("xp-task-s1-X", LEFT_BUTTON, [0.0, 0.0]);
        assert!(wm.windows[0].minimized, "the active window minimizes");
        wm.pressed("xp-task-s1-X", LEFT_BUTTON, [0.0, 0.0]);
        assert!(!wm.windows[0].minimized, "and comes back");
    }

    /// A program activates its minimized window on its own while the person
    /// types in another one: its task button is lit, and nothing moves.
    /// The person comes to it with the button, and it goes dark. A window
    /// that they asked for, as with a start of a program that runs
    /// already, comes at once.
    #[test]
    fn a_window_that_asks_on_its_own_lights_its_button_and_takes_no_focus() {
        let (mut wm, _methods) = wm_on_fake_core("wants");
        for surface in ["s1", "s2"] {
            placed(&mut wm, surface, [100, 100], [300, 200]);
            wm.windows.last_mut().unwrap().shown = true;
            wm.opened.push(surface.into());
        }
        wm.focus(Some("s2"));
        let ask = |wm: &mut Wm, surface: &str, asked: bool| {
            let event = json!({"event": "surface.requested", "surface": surface,
                "request": "activate", "asked": asked});
            wm.handle(serde_json::from_value(event).unwrap()).unwrap();
        };
        let lit = |wm: &mut Wm| -> Vec<String> {
            let tasks = wm.bars().remove(0).tasks.into_iter();
            tasks.filter(|t| t.wants).map(|t| t.surface).collect()
        };
        let at = wm.index("s1").unwrap();
        wm.windows[at].minimized = true;
        ask(&mut wm, "s1", false);
        ask(&mut wm, "s2", false);
        assert_eq!(wm.focused.as_deref(), Some("s2"));
        let at = wm.index("s1").unwrap();
        assert!(wm.windows[at].minimized, "it stays in its button");
        assert_eq!(lit(&mut wm), ["s1"], "the focused window needs no light");
        wm.pressed("xp-task-s1-X", LEFT_BUTTON, [0.0, 0.0]);
        assert_eq!(wm.focused.as_deref(), Some("s1"));
        assert!(lit(&mut wm).is_empty(), "the person came");
        ask(&mut wm, "s2", true);
        assert_eq!(wm.focused.as_deref(), Some("s2"), "asked for");
    }

    /// A window of another desktop asks on its own: the desktop stays, and
    /// its lit button shows here and turns to it.
    #[test]
    fn a_window_of_another_desktop_that_asks_shows_its_lit_button_here() {
        let (mut wm, _methods) = wm_on_fake_core("wants-away");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.windows[0].shown = true;
        wm.windows[0].desktop = 1;
        wm.opened.push("s1".into());
        assert_eq!(wm.bars()[0].tasks.len(), 0, "it is away");
        let _ = wm.wants("s1");
        assert_eq!(wm.desktop, 0);
        assert!(wm.bars()[0].tasks[0].wants);
        wm.pressed("xp-task-s1-X", LEFT_BUTTON, [0.0, 0.0]);
        assert_eq!((wm.desktop, wm.focused.as_deref()), (1, Some("s1")));
    }

    /// A press on the title bar starts a drag that moves the window with the
    /// pointer; a release outside every taskbar leaves the window on its
    /// output.
    #[test]
    fn a_title_bar_drag_moves_the_window_and_stays_on_its_output() {
        let (mut wm, _methods) = wm_on_fake_core("title-drag");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.press_node("xp-title-s1", LEFT_BUTTON, [150.0, 110.0]);
        assert!(wm.drag.is_some(), "the drag began");
        wm.dragged([200.0, 160.0]);
        assert_eq!(wm.windows[0].pos, [150, 150], "moved with the pointer");
        wm.released("xp-title-s1", [200.0, 160.0]);
        assert!(wm.drag.is_none(), "the drag ended");
        let [x, y, ..] = wm.windows[0].rect();
        assert!(
            x >= 0 && y >= 0,
            "kept on the output: {:?}",
            wm.windows[0].rect()
        );
    }

    /// A title bar dragged onto the taskbar stays above it (xp-50), and the
    /// task button of a window that lies out of reach brings it back there.
    #[test]
    fn a_title_bar_dropped_on_the_taskbar_stays_above_it() {
        let (mut wm, _methods) = wm_on_fake_core("drop-taskbar");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        let above = wm.work_area()[3] - decoration::Frame::Window.title();
        wm.press_node("xp-title-s1", LEFT_BUTTON, [150.0, 110.0]);
        wm.dragged([150.0, 790.0]);
        assert_eq!(wm.windows[0].pos[1], above, "held on the taskbar");
        wm.released("xp-title-s1", [150.0, 790.0]);
        assert_eq!(wm.windows[0].pos[1], above, "dropped on the taskbar");
        wm.windows[0].pos = [100, 5000];
        wm.pressed("xp-task-s1-X", LEFT_BUTTON, [0.0, 0.0]);
        assert!(wm.windows[0].minimized, "the active window minimizes");
        wm.pressed("xp-task-s1-X", LEFT_BUTTON, [0.0, 0.0]);
        assert_eq!(wm.windows[0].pos[1], above, "brought back by its button");
    }

    /// The second press of a double click on a title bar maximizes the
    /// window, and the third restores nothing that was not maximized.
    #[test]
    fn a_double_click_on_a_title_bar_maximizes_the_window() {
        let (mut wm, _methods) = wm_on_fake_core("title-double");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.press_title("s1", [150.0, 110.0]);
        wm.press_title("s1", [150.0, 110.0]);
        assert!(wm.windows[0].maximized(), "the double click maximizes");
    }

    /// A right press on a title bar opens the system menu of its window, and
    /// the Escape key closes it again.
    #[test]
    fn a_right_press_on_a_title_bar_opens_the_system_menu() {
        let (mut wm, _methods) = wm_on_fake_core("title-right");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.press_node("xp-title-s1", RIGHT_BUTTON, [150.0, 110.0]);
        assert_eq!(wm.sys_window.as_deref(), Some("s1"), "the menu of s1");
        assert!(wm.context.is_some(), "the system menu shows");
        wm.node_key("Escape");
        assert!(wm.context.is_none(), "Escape closes the menu");
    }

    /// The system menu acts on its window by the key of its row: Close
    /// closes the window, and Minimize minimizes it.
    #[test]
    fn the_system_menu_acts_on_its_window_by_key() {
        let (mut wm, _methods) = wm_on_fake_core("system-keys");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.open_system("s1", [150, 110]);
        let closed = wm.node_key("c");
        assert!(wm.context.is_none(), "the menu closed");
        assert!(
            closed
                .iter()
                .any(|c| matches!(c, Command::Close { surface } if surface == "s1")),
            "Close closes s1: {closed:?}"
        );
        wm.open_system("s1", [150, 110]);
        wm.node_key("n");
        assert!(wm.windows[0].minimized, "Minimize minimizes s1");
    }

    /// The right button on a taskbar or its clock opens the
    /// menu of that part; a press on a node of none of them opens nothing.
    #[test]
    fn a_right_press_opens_the_menu_of_its_part() {
        let (mut wm, _methods) = wm_on_fake_core("right-parts");
        wm.press_right("xp-tray-X", [1200.0, 790.0]);
        assert!(wm.context.is_some(), "the clock menu");
        wm.node_key("Escape");
        wm.press_right("xp-panel-X", [600.0, 790.0]);
        assert!(wm.context.is_some(), "the taskbar menu");
        wm.node_key("Escape");
        wm.press_right("xp-start-X", [40.0, 790.0]);
        assert!(wm.context.is_some(), "the menu of the start button");
        wm.node_key("Escape");
        assert_eq!(wm.press_right("nothing-here", [1.0, 1.0]).len(), 0);
        assert!(wm.context.is_none());
    }

    /// Shift+F10 or the Menu key on the desktop opens its menu, and the same
    /// key again shuts nothing that is not open.
    #[test]
    fn the_menu_key_opens_the_desktop_menu() {
        let (mut wm, _methods) = wm_on_fake_core("menu-key");
        wm.node_key(MENU_KEY);
        assert!(wm.context.is_some(), "the desktop menu opens");
        wm.node_key("Escape");
        assert!(wm.context.is_none());
        assert!(wm.node_key("x").is_empty(), "an unknown key with no menu");
    }

    /// Tile Windows Vertically left out a window that hung over the edge of
    /// the screen (round 1 of the simulated users, 12-24).
    #[test]
    fn a_window_that_hangs_over_the_edge_is_tiled_too() {
        let (mut wm, _methods) = wm_on_fake_core("tile-edge");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        placed(&mut wm, "s2", [1200, 200], [300, 200]);
        let area = screen::area(wm.screens.first());
        wm.act(Act::TileColumns, area);
        let (left, right) = (wm.windows[0].rect(), wm.windows[1].rect());
        assert_eq!([left[0], right[0]], [area[0], area[0] + area[2] / 2]);
        assert_eq!(left[2], right[2], "side by side: {left:?} {right:?}");
    }

    /// The rows of the desktop and window menus act on their output: cascade
    /// and tile the windows of the desktop, and open the properties dialogs.
    #[test]
    fn the_rows_of_the_menus_act() {
        let (mut wm, _methods) = wm_on_fake_core("rows");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        placed(&mut wm, "s2", [200, 200], [300, 200]);
        let area = screen::area(wm.screens.first());
        assert!(!wm.act(Act::Cascade, area).is_empty(), "cascade");
        assert!(!wm.act(Act::TileRows, area).is_empty(), "tile rows");
        assert!(!wm.act(Act::TileColumns, area).is_empty(), "tile columns");
        wm.act(Act::DesktopProperties, area);
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Display(_))),
            "Display Properties"
        );
        wm.act(Act::Position(1), area);
        wm.act(Act::Color([0, 0, 0]), area);
        wm.act(Act::TaskbarProperties, area);
        wm.act(Act::DateTime, area);
        wm.act(Act::Refresh, area);
        wm.act(Act::ArrangeByName, area);
        wm.act(Act::ArrangeByType, area);
        wm.act(Act::ShowDesktop, area);
    }

    /// Clicking a window's close, minimize and maximize buttons acts only when
    /// the button went up on the same button it went down on.
    #[test]
    fn a_window_button_acts_when_the_press_and_release_match() {
        let (mut wm, _methods) = wm_on_fake_core("buttons");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        let at = |wm: &Wm, button: Button| {
            let [bx, by, bw, bh] = wm.windows[0]
                .frame()
                .button(wm.windows[0].outer()[0], button);
            [f64::from(100 + bx + bw / 2), f64::from(100 + by + bh / 2)]
        };
        let minimize = at(&wm, Button::Minimize);
        wm.press_decoration(
            &Part::Button("s1".into(), Button::Minimize),
            LEFT_BUTTON,
            minimize,
        );
        assert!(
            wm.release_button("s1", Button::Maximize, minimize)
                .is_empty(),
            "another button"
        );
        assert!(!wm.windows[0].minimized, "not minimized");
        wm.press_decoration(
            &Part::Button("s1".into(), Button::Minimize),
            LEFT_BUTTON,
            minimize,
        );
        wm.release_button("s1", Button::Minimize, minimize);
        assert!(wm.windows[0].minimized, "minimized on the release");
        wm.windows[0].minimized = false;
        let close = at(&wm, Button::Close);
        wm.press_decoration(
            &Part::Button("s1".into(), Button::Close),
            LEFT_BUTTON,
            close,
        );
        let closed = wm.release_button("s1", Button::Close, [0.0, 0.0]);
        assert!(
            !closed.iter().any(|c| matches!(c, Command::Close { .. })),
            "released outside"
        );
        wm.press_decoration(
            &Part::Button("s1".into(), Button::Close),
            LEFT_BUTTON,
            close,
        );
        let closed = wm.release_button("s1", Button::Close, close);
        assert!(
            closed
                .iter()
                .any(|c| matches!(c, Command::Close { surface } if surface == "s1"))
        );
    }

    /// A window that is given away is not xp's anymore: a give of a window xp
    /// does not manage is refused, one to xp itself is refused as bad
    /// parameters, and the method of a give of a window of xp is answered.
    #[test]
    fn a_give_is_refused_when_it_cannot_be_made() {
        let (mut wm, _methods) = wm_on_fake_core("give-refused");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        let err = wm
            .method(give::METHOD, json!({"surface": "nope", "to": "mc"}))
            .unwrap_err();
        assert_eq!(err.code, RpcError::REJECTED, "no such window");
        let err = wm.give_dragged("s1", NAME, None).expect_err("to xp itself");
        assert_eq!(err.code, RpcError::INVALID_PARAMS);
        let err = wm.give("s1", "mc").expect_err("the book does not know s1");
        assert_eq!(err.code, RpcError::REJECTED);
        assert_eq!(wm.windows.len(), 1, "s1 stays");
    }

    /// The task button of the help window is pressed without a help client,
    /// and a press on a node that is no window of xp opens nothing.
    #[test]
    fn a_press_on_the_help_task_and_an_unknown_surface() {
        let (mut wm, _methods) = wm_on_fake_core("help-task");
        let _ = wm.press_taskbar(taskbar::Part::Task(HELP_TASK.into()));
        assert_eq!(
            wm.press_node("unknown-surface", LEFT_BUTTON, [0.0, 0.0])
                .len(),
            0
        );
    }

    /// xp-17: Display Properties has a task button as Help has, and the
    /// button goes with the dialog; a press on it takes the dialog to the top.
    #[test]
    fn display_properties_has_a_task_button_that_raises_it() {
        let (mut wm, _methods) = wm_on_fake_core("display-task");
        let listed = |wm: &mut Wm| wm.bars()[0].tasks.iter().any(|t| t.surface == DISPLAY_TASK);
        wm.open_display_dialog([0, 0, 1280, 770]);
        assert!(listed(&mut wm), "no task button for Display");
        wm.open_help(0, None);
        assert!(
            !matches!(wm.panels.last(), Some(Panel::Display(_))),
            "Help is on top"
        );
        let _ = wm.press_taskbar(taskbar::Part::Task(DISPLAY_TASK.into()));
        assert!(
            matches!(wm.panels.last(), Some(Panel::Display(_))),
            "the button raised Display"
        );
        wm.close_panel(wm.panels.len() - 1);
        assert!(!listed(&mut wm), "the button goes with the dialog");
    }

    /// xp-10: one click on the clock of the tray opens Date and Time, and a
    /// second one in quick succession raises the same dialog.
    #[test]
    fn one_click_on_the_tray_clock_opens_date_and_time_xp_10() {
        let (mut wm, _methods) = wm_on_fake_core("clock-click");
        let clock = wm.bars().first().and_then(Bar::clock_rect);
        let [x, y, w, h] = clock.expect("the taskbar shows its clock");
        let at = [f64::from(x + w / 2), f64::from(y + h / 2)];
        let _ = wm.press_tray(at);
        let opened = |wm: &Wm| {
            wm.panels
                .iter()
                .filter(|p| matches!(p, Panel::Clock(_)))
                .count()
        };
        assert_eq!(opened(&wm), 1, "one click opens Date and Time");
        let _ = wm.press_tray(at);
        assert_eq!(opened(&wm), 1, "a double click raises the open dialog");
    }

    /// rxm2-4: a click on the clock, on the open and on the raise path, takes
    /// the keys from the window behind and gives them to the dialog.
    #[test]
    fn a_click_on_the_clock_takes_the_focus_from_the_window_behind_rxm2_4() {
        let (mut wm, _methods) = wm_on_fake_core("clock-focus");
        let [x, y, w, h] = wm.bars()[0].clock_rect().expect("clock");
        let at = [f64::from(x + w / 2), f64::from(y + h / 2)];
        for path in ["open", "raise"] {
            wm.focused = Some("s0".into());
            let commands = wm.press_tray(at);
            assert!(wm.focused.is_none(), "{path}: the window keeps the focus");
            assert!(
                commands
                    .iter()
                    .any(|c| matches!(c, Command::FocusNode { node: Some(_) })),
                "{path}: the dialog does not take the keys"
            );
        }
    }

    /// xp-10: Date and Time has a task button as Display Properties has, and
    /// the button goes with the dialog; a press on it takes the dialog to the
    /// top.
    #[test]
    fn date_and_time_has_a_task_button_that_raises_it_xp_10() {
        let (mut wm, _methods) = wm_on_fake_core("clock-task");
        let listed = |wm: &mut Wm| {
            wm.bars()[0]
                .tasks
                .iter()
                .any(|t| t.surface == "datetimepanel")
        };
        wm.open_date_dialog([0, 0, 1280, 770]);
        assert!(listed(&mut wm), "no task button for Date and Time");
        wm.open_help(0, None);
        assert!(
            !matches!(wm.panels.last(), Some(Panel::Clock(_))),
            "Help is on top"
        );
        let _ = wm.press_taskbar(taskbar::Part::Task("datetimepanel".into()));
        assert!(
            matches!(wm.panels.last(), Some(Panel::Clock(_))),
            "the button raised Date and Time"
        );
        wm.close_panel(wm.panels.len() - 1);
        assert!(!listed(&mut wm), "the button goes with the dialog");
    }

    /// A pager button of the taskbar shows its desktop, flat: xp has no
    /// cube of its own (DB12).
    #[test]
    fn the_pager_shows_its_desktop() {
        let (mut wm, _methods) = wm_on_fake_core("pager");
        wm.press_taskbar(taskbar::Part::Pager(2));
        assert_eq!(wm.desktop, 2, "desktop 2 shows");
    }

    /// A Super drag over a quarter of the screen to the left shows the
    /// next desktop on a screen; one to the right the previous one.
    #[test]
    fn a_super_drag_on_a_screen_steps_one_desktop() {
        let (mut wm, _methods) = wm_on_fake_core("super-drag");
        let button = |state: &str, x: f64| {
            wire(json!({"event": "input.button", "binding": "Super+BTN_LEFT",
                "state": state, "position": [x, 100.0], "output": "X",
                "local": [x, 100.0]}))
        };
        let moved = |x: f64| {
            wire(json!({"event": "input.moved", "binding": "Super+BTN_LEFT",
                "position": [x, 100.0], "output": "X", "local": [x, 100.0]}))
        };
        let width = f64::from(screen::area(wm.screens.first())[2]);
        wm.event(button("pressed", width * 0.9)).unwrap();
        wm.event(moved(width * 0.5)).unwrap();
        wm.event(button("released", width * 0.5)).unwrap();
        assert_eq!(wm.desktop, 1, "a drag to the left shows the next desktop");
        wm.event(button("pressed", width * 0.1)).unwrap();
        wm.event(moved(width * 0.6)).unwrap();
        wm.event(button("released", width * 0.6)).unwrap();
        assert_eq!(wm.desktop, 0, "a drag to the right shows the previous one");
    }
}

/// xp-tidy pr1-1: the window menu opens from a cache of the looks that
/// run; the core is asked at a start and at a client event, not at the
/// press (a slow core must not hold the menu).
#[test]
fn the_window_menu_opens_without_asking_the_core_for_the_clients() {
    let core = chora_kit::testing::FakeCore::start();
    core.outputs(json!([fake_output()]));
    core.respond(|method, _| match method {
        "scene.apply" => Some(Value::Null),
        "clients.list" => Some(json!([{"name": "mc", "methods": ["window.give"]}])),
        _ => None,
    });
    let methods = core.record(|method, _| Some(method.to_owned()));
    let mut wm = wm_on_kit_core(&core, "menu-cache");
    own_window(&mut wm, "s1");
    let from = methods.lock().unwrap().len();
    wm.open_system("s1", [150, 110]);
    assert!(
        !sent(&methods, from).iter().any(|m| m == "clients.list"),
        "the press asked for the clients: {:?}",
        sent(&methods, from)
    );
    wm.node_key("Escape");
    let from = methods.lock().unwrap().len();
    let connected = chora_scene::Event::ClientConnected { name: "mc".into() };
    wm.event(connected).unwrap();
    assert_eq!(
        sent(&methods, from)
            .iter()
            .filter(|m| *m == "clients.list")
            .count(),
        1,
        "a client event refreshes the cache once"
    );
    let from = methods.lock().unwrap().len();
    wm.open_system("s1", [150, 110]);
    assert!(
        !sent(&methods, from).iter().any(|m| m == "clients.list"),
        "the press asked for the clients after the refresh"
    );
}

/// xp-tidy pr1-2: a failed `clients.list` leaves one warn line, and the
/// Send To rows stay gray.
#[test]
fn a_failed_clients_list_warns_once() {
    if chora_kit::testing::in_child() {
        chora_kit::log::init();
        let core = chora_kit::testing::FakeCore::start();
        core.outputs(json!([fake_output()]));
        core.respond(|method, _| match method {
            "scene.apply" => Some(Value::Null),
            "clients.list" => Some(json!([])),
            _ => None,
        });
        let mut wm = wm_on_kit_core(&core, "list-failed");
        for _ in 0..2 {
            core.refuse_next("clients.list");
            let connected = chora_scene::Event::ClientConnected { name: "mc".into() };
            wm.event(connected).unwrap();
        }
        return;
    }
    let log = chora_kit::testing::stderr_of("wm::tests_moved::a_failed_clients_list_warns_once");
    let lines: Vec<&str> = log.lines().filter(|l| l.contains("clients.list")).collect();
    assert_eq!(lines.len(), 1, "one warn line: {log:?}");
    assert!(lines[0].contains(" WARN chora_xp: "), "{lines:?}");
    assert!(lines[0].contains(": clients.list"), "{lines:?}");
}

/// xp-tidy pr3-1: a look that exports `window.give` after its connected
/// event is listed when the system menu opens.
#[test]
fn a_look_that_exports_give_late_is_listed_at_menu_open() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let ready = std::sync::Arc::new(AtomicBool::new(false));
    let core = chora_kit::testing::FakeCore::start();
    core.outputs(json!([fake_output()]));
    let flag = ready.clone();
    core.respond(move |method, _| match method {
        "scene.apply" => Some(Value::Null),
        "clients.list" => {
            let methods: &[&str] = if flag.load(Ordering::SeqCst) {
                &["window.give"]
            } else {
                &[]
            };
            Some(json!([{"name": "mc", "methods": methods}]))
        }
        _ => None,
    });
    let mut wm = wm_on_kit_core(&core, "late-give");
    own_window(&mut wm, "s1");
    let connected = chora_scene::Event::ClientConnected { name: "mc".into() };
    wm.event(connected).unwrap();
    ready.store(true, Ordering::SeqCst);
    wm.open_system("s1", [150, 110]);
    assert_eq!(wm.looks, ["mc"], "the look is listed at the open");
}

/// A window that was tiled or pulled at its edge jumped back to its size
/// of before with the next change of the focus.
#[test]
fn a_window_keeps_the_size_that_it_was_given() {
    let asked = |w: &Window| match w.configure(true) {
        Command::Configure { size, .. } => size,
        _ => None,
    };
    let mut w = Window::new("s1", None, None);
    w.commit([600, 400]);
    assert_eq!(asked(&w), None, "its own choice");
    let _ = w.resize_to([0, 0, 508, 334], true);
    assert_eq!(asked(&w), Some([500, 300]));
    w.commit([600, 400]);
    assert_eq!(asked(&w), Some([500, 300]), "a title before the size");
    w.commit([497, 290]);
    assert_eq!(asked(&w), Some([497, 290]), "whole cells");
    w.commit([700, 500]);
    assert_eq!(asked(&w), Some([700, 500]), "it grew by itself");
    let _ = w.fit([0, 0, 640, 770], true);
    assert_eq!(asked(&w), Some([632, 736]), "tiled");
    w.maximize([0, 0, 1280, 770]);
    w.commit([1280, 744]);
    assert!(w.unmaximize(true).is_some());
    assert_eq!(asked(&w), Some([632, 736]), "restored");
}

/// At scale 1.5 a dialog at an odd place, and its parts, stood on half
/// pixels and were soft. A window stays where it is.
#[test]
fn a_dialog_stands_on_whole_pixels() {
    let core = chora_kit::testing::FakeCore::start().selecting();
    let mut output = fake_output();
    output.scale = 1.5;
    core.outputs(json!([output]));
    let mut wm = wm_on_kit_core(&core, "whole-pixels");
    let commands = wm.open_display_dialog([0, 0, 1279, 771]);
    wm.apply(commands).unwrap();
    let model = core.model();
    let model = model.lock().unwrap();
    let mut at = Vec::new();
    for node in model.scene.nodes().filter(|n| n.id.starts_with("xp-dlg-")) {
        let place = node.props.transform.matrix();
        at.extend([place[12], place[13]].map(|side| (node.id.clone(), side * 1.5)));
    }
    assert!(at.len() > 20, "{at:?}");
    at.retain(|(_, side)| (side - side.round()).abs() > 1e-6);
    assert_eq!(at, []);
}

/// Firefox had the icon of no program: its windows are of
/// `org.mozilla.firefox`, and its icon is `firefox`.
#[test]
fn a_window_has_the_icon_that_its_menu_entry_names() {
    let (mut wm, _methods) = wm_on_fake_core("entry-icon");
    let dir = chora_kit::testing::TempDir::new("chora-xp-entry-icon");
    std::fs::create_dir_all(dir.join("applications")).unwrap();
    let entry = "[Desktop Entry]\nName=Pages\nIcon=help-browser\n";
    std::fs::write(dir.join("applications/org.example.pages.desktop"), entry).unwrap();
    let dirs = [dir.to_path_buf()];
    let mut icon = |id| app_icon(&mut wm.icons, &dirs, id, 16);
    let named = icon("help-browser");
    assert!(named.is_some());
    assert_eq!(icon("org.example.pages"), named);
    assert_eq!(icon("org.example.none"), None);
}
