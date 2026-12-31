//! Tests of what xp tells its desktop and does for it, on the fake core of
//! the kit.

use super::super::tests::{wm_on_fake_core, wm_on_fake_core_logging};
use super::super::*;
use super::*;
use chora_kit::{part, runtime::Plugin as _};

fn says(wm: &mut Wm, say: &Say) -> Result<Value, RpcError> {
    wm.rt.caller = TOPIC.into();
    wm.method(TOPIC, json!(say))
}

fn window(wm: &mut Wm, surface: &str) {
    let mut win = crate::window::Window::new(surface, Some("probe".into()), Some(surface));
    win.shown = true;
    win.framed = true;
    win.desktop = wm.desktop;
    win.pos = [100, 100];
    win.size = Some([300, 200]);
    wm.windows.push(win);
}

fn press(button: u32, icon: Option<&str>) -> Say {
    Say::Press {
        button,
        at: [600.0, 400.0],
        icon: icon.map(String::from),
    }
}

/// A desktop that xp waits for: its program is yet to start.
fn late() -> Desktop {
    let name = super::super::NAME;
    Desktop::of(part::Host::of(name, TOPIC, "no-such-program", &[]))
}

/// The key of an icon that every desktop has.
const COMPUTER: &str = "computer";

/// The desktop asks for its state; from then on xp tells it each change
/// once, and only the desktop may ask.
#[test]
fn the_desktop_hears_each_change_of_its_state_once() {
    let (mut wm, sent) = wm_on_fake_core_logging("desk-state", |method, params| {
        (method == "events.emit" && params["event"] == "xp.desk")
            .then(|| params["data"].to_string())
    });
    wm.tell_desktop();
    assert!(sent.lock().unwrap().is_empty(), "nobody asked");
    let state: State = serde_json::from_value(says(&mut wm, &Say::Ready).unwrap()).unwrap();
    assert_eq!(state, wm.desktop_state());
    assert_eq!(state.outputs[0].name, "X");
    wm.tell_desktop();
    assert!(sent.lock().unwrap().is_empty(), "nothing changed");
    wm.desk.focused = false;
    wm.tell_desktop();
    wm.tell_desktop();
    let sent = sent.lock().unwrap();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(sent[0].contains("\"focused\":false"), "{sent:?}");
}

#[test]
fn only_the_desktop_calls_its_method() {
    let (mut wm, _methods) = wm_on_fake_core("desk-caller");
    wm.rt.caller = "someone".into();
    assert!(wm.method(TOPIC, json!(Say::Ready)).is_err());
}

/// A press on the wallpaper or on an icon takes the focus from the
/// windows.
#[test]
fn a_press_on_the_desktop_takes_the_focus() {
    let (mut wm, _methods) = wm_on_fake_core("desk-press");
    window(&mut wm, "s1");
    for icon in [None, Some(COMPUTER)] {
        wm.focused = Some("s1".into());
        wm.desk.focused = false;
        assert_eq!(
            says(&mut wm, &press(LEFT_BUTTON, icon)).unwrap(),
            json!(true)
        );
        assert!(wm.focused.is_none(), "{icon:?}");
        assert!(wm.desk.focused);
    }
}

/// The right button opens the menu of the desktop or of the icon, whose
/// first row opens it.
#[test]
fn the_right_button_opens_the_menu_of_the_desktop_or_the_icon() {
    let (mut wm, _methods) = wm_on_fake_core("desk-menu");
    says(&mut wm, &press(RIGHT_BUTTON, None)).unwrap();
    assert!(
        wm.context.is_some() && wm.item.is_none(),
        "the desktop menu"
    );
    says(&mut wm, &press(RIGHT_BUTTON, Some(COMPUTER))).unwrap();
    assert!(wm.context.is_some());
    assert!(matches!(&wm.item, Some(Target::Icon(key)) if key == COMPUTER));
}

/// The Menu key opens the menu of the icon that the desktop named last.
#[test]
fn the_menu_key_opens_the_menu_of_the_selected_icon() {
    let (mut wm, _methods) = wm_on_fake_core("desk-menu-key");
    let layout = Layout {
        area: [0, 0, 1280, 770],
        strip: 88,
        selected: Some((COMPUTER.into(), [44, 40])),
    };
    says(&mut wm, &Say::Icons(layout)).unwrap();
    wm.desktop_menu_key();
    assert!(matches!(&wm.item, Some(Target::Icon(key)) if key == COMPUTER));
}

/// The battle workflow W2 on CI, 12-25: after a restart of xp its windows
/// came before the desktop had told where its icons stand, and lay over
/// them, 88 pixels to the left of their place.
#[test]
fn a_window_that_comes_before_the_desktop_keeps_clear_of_its_icons() {
    let (mut wm, _methods) = wm_on_fake_core("desk-late");
    let at = |wm: &mut Wm, surface: &str| {
        window(wm, surface);
        let i = wm.index(surface).unwrap();
        (wm.windows[i].size, wm.windows[i].shown) = (None, false);
        let _ = wm.resized(surface, [300, 200]);
        wm.windows[i].pos[0]
    };
    let bare = at(&mut wm, "s1");
    wm.desk = late();
    let before = at(&mut wm, "s2");
    let area = wm.home();
    let strip = icons::reach("foot", &mut wm.icons, area);
    assert!(strip > 0);
    assert_eq!(before, bare + strip);
    let layout = Layout {
        area,
        strip,
        selected: None,
    };
    says(&mut wm, &Say::Icons(layout)).unwrap();
    assert_eq!(at(&mut wm, "s3"), before, "the desktop says the same");
}

/// The desktop turns gray while the Turn Off dialog is open.
#[test]
fn the_desktop_is_gray_behind_a_dialog() {
    let (mut wm, _methods) = wm_on_fake_core("desk-dialog");
    let _ = wm.open_dialog(Mode::TurnOff, Some("X"));
    assert!(wm.desktop_state().gray);
    let _ = wm.close_dialog();
    assert!(!wm.desktop_state().gray);
}

/// The taskbars show when the icons of the desktop stand, or when the
/// desktop does not come.
#[test]
fn the_taskbars_wait_for_the_desktop() {
    let (mut wm, _methods) = wm_on_fake_core("desk-awaited");
    assert!(wm.panel_state().visible, "no desktop to wait for");
    wm.desk = late();
    assert!(!wm.panel_state().visible, "it waits");
    says(&mut wm, &Say::Icons(Layout::default())).unwrap();
    assert!(wm.panel_state().visible, "the icons stand");
    wm.desk = late();
    wm.watch_desktop();
    assert!(wm.panel_state().visible, "the desktop does not come");
}

/// Icons cannot be dropped where a window shows.
#[test]
fn a_drop_on_a_window_is_refused() {
    let (mut wm, _methods) = wm_on_fake_core("desk-drop");
    window(&mut wm, "s1");
    let mut drop = |at| says(&mut wm, &Say::Drop { at }).unwrap();
    assert_eq!(drop([200.0, 200.0]), json!(false));
    assert_eq!(drop([900.0, 600.0]), json!(true));
}

/// A press on a screen of xp before its desktop stands meets no node: the
/// core took the keyboard from the walk of the construct for xp, so xp takes
/// it. A desktop that stands tells its presses itself, and a node that has
/// the keyboard keeps it.
#[test]
fn a_press_before_the_desktop_stands_gives_xp_the_keyboard() {
    let core = chora_kit::testing::FakeCore::start();
    let calls = core.record(|method, params| Some(format!("{method} {params}")));
    let mut wm = super::super::tests::wm_on_kit_core(&core, "desk-early-press");
    let mut takes_keys = |awaited: bool, walk: Option<&str>| {
        let owner = walk.map(|_| "construct");
        let node = json!({"event": "focus.node", "node": walk, "owner": owner});
        let press = json!({"event": "output.pressed", "output": "X"});
        wm.desk.awaited = awaited;
        wm.event(serde_json::from_value(node).unwrap()).unwrap();
        calls.lock().unwrap().clear();
        wm.event(serde_json::from_value(press).unwrap()).unwrap();
        let sent = calls.lock().unwrap().join(" ");
        sent.contains(super::super::KEYS)
    };
    assert!(!takes_keys(false, None), "the desktop stands");
    assert!(!takes_keys(true, Some("walk")), "the walk has the keys");
    assert!(takes_keys(true, None), "nobody has the keys");
    assert!(super::super::EVENTS.contains(&"output.pressed"));
}

/// The core tells a press before it tells that the walk let the keys go,
/// so xp takes them when it hears that, whether the desktop stood at the
/// press or not. It takes nothing when nobody pressed, or when another node
/// has the keys by then.
#[test]
fn a_press_told_before_the_walk_let_go_gives_xp_the_keyboard() {
    let core = chora_kit::testing::FakeCore::start();
    let calls = core.record(|method, params| Some(format!("{method} {params}")));
    let mut wm = super::super::tests::wm_on_kit_core(&core, "desk-press-first");
    let node = |node: Option<&str>| {
        let owner = node.map(|_| "construct");
        serde_json::from_value(json!({"event": "focus.node", "node": node, "owner": owner}))
            .unwrap()
    };
    let mut takes_keys = |awaited: bool, pressed: bool, then: Option<&str>| {
        wm.desk.awaited = awaited;
        wm.event(node(Some("walk"))).unwrap();
        if pressed {
            let press = json!({"event": "output.pressed", "output": "X"});
            wm.event(serde_json::from_value(press).unwrap()).unwrap();
        }
        if pressed && !awaited {
            let (_, commands) = wm.desktop_pressed(super::LEFT_BUTTON, [9.0, 9.0], None);
            wm.apply(commands).unwrap();
        }
        calls.lock().unwrap().clear();
        wm.event(node(then)).unwrap();
        wm.event(node(None)).unwrap();
        let sent = std::mem::take(&mut *calls.lock().unwrap()).join(" ");
        sent.contains(super::super::KEYS)
    };
    assert!(takes_keys(true, true, None), "the desktop comes later");
    assert!(takes_keys(false, true, None), "the desktop stands");
    assert!(!takes_keys(true, true, Some("chat")), "the chat has them");
    assert!(!takes_keys(false, false, None), "nobody pressed");
}
