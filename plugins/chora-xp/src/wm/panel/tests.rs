//! Tests of what xp tells its panel and does for it, on the fake core of
//! the kit.

use chora_kit::runtime::Plugin as _;

use super::super::tests::{wm_on_fake_core, wm_on_fake_core_logging};
use super::super::{Dialog, Mode};
use super::*;

fn says(wm: &mut Wm, say: &Say) -> Result<Value, RpcError> {
    wm.rt.caller = TOPIC.into();
    wm.method(TOPIC, json!(say))
}

/// What xp tells the panel.
pub(in crate::wm) fn told(method: &str, params: &Value) -> Option<String> {
    (method == "events.emit" && params["event"] == "xp.panel").then(|| params["data"].to_string())
}

fn window(wm: &mut Wm, surface: &str, desktop: usize) {
    let mut win = crate::window::Window::new(surface, Some("probe".into()), Some(surface));
    win.shown = true;
    win.framed = true;
    win.desktop = desktop;
    win.pos = [100, 100];
    win.size = Some([300, 200]);
    wm.windows.push(win);
    wm.opened.push(surface.into());
}

fn tasks(wm: &mut Wm) -> Vec<String> {
    let bars = wm.bars();
    bars[0].tasks.iter().map(|t| t.surface.clone()).collect()
}

/// The panel asks for its state; from then on xp tells it each change once,
/// and only the panel may ask.
#[test]
fn the_panel_hears_each_change_of_its_state_once() {
    let (mut wm, sent) = wm_on_fake_core_logging("panel-state", told);
    wm.tell_parts();
    assert!(sent.lock().unwrap().is_empty(), "nobody asked");
    wm.rt.caller = "someone".into();
    assert!(wm.method(TOPIC, json!(Say::Ready)).is_err());
    let state: State = serde_json::from_value(says(&mut wm, &Say::Ready).unwrap()).unwrap();
    assert_eq!(state, wm.panel_state());
    assert_eq!(state.bars[0].output, "X");
    wm.tell_parts();
    assert!(sent.lock().unwrap().is_empty(), "nothing changed");
    window(&mut wm, "s1", 0);
    wm.tell_parts();
    wm.tell_parts();
    let sent = sent.lock().unwrap();
    assert_eq!(sent.len(), 1, "{sent:?}");
    assert!(sent[0].contains("\"surface\":\"s1\""), "{sent:?}");
}

/// The taskbar lists the windows of the desktop that shows in the order in
/// which they opened, and its open dialogs after them.
#[test]
fn the_taskbar_lists_the_windows_and_the_dialogs() {
    let (mut wm, _methods) = wm_on_fake_core("panel-tasks");
    window(&mut wm, "s1", 0);
    window(&mut wm, "s2", 0);
    window(&mut wm, "s3", 1);
    wm.opened.swap(0, 1);
    let _ = wm.open_help(0, None);
    let help = super::super::HELP_TASK;
    assert_eq!(tasks(&mut wm), ["s2", "s1", help]);
    let _ = wm.turn_to(1);
    assert_eq!(tasks(&mut wm), ["s3"]);
}

/// The start menu shuts before its entry acts, and its key goes to the
/// panel.
#[test]
fn an_entry_of_the_start_menu_acts_and_shuts_the_menu() {
    let (mut wm, sent) = wm_on_fake_core_logging("panel-act", told);
    let _ = wm.press_start("X");
    let _ = wm.node_key("Down");
    assert_eq!(
        *sent.lock().unwrap(),
        [json!(Order::Key("Down".into())).to_string()]
    );
    let act = Say::Act {
        action: Action::TurnOff,
        token: None,
        name: None,
    };
    says(&mut wm, &act).unwrap();
    assert!(wm.panel.menu.is_none());
    assert!(wm.dialog.is_some(), "Turn Off is open");
    assert_ne!(wm.panel_state().behind, Behind::Nothing);
    let help = Say::Act {
        action: Action::Set(crate::wm::Setting::DateTime),
        token: None,
        name: None,
    };
    says(&mut wm, &help).unwrap();
    assert!(wm.panels.is_empty(), "nothing acts behind the dialog");
    let _ = wm.close_dialog();
    assert_eq!(wm.panel_state().behind, Behind::Nothing);
    let _ = wm.press_start("X");
    says(&mut wm, &Say::Shut).unwrap();
    assert!(wm.panel.menu.is_none());
}

/// The context menu of an entry keeps the start menu open and the entry
/// lit, until it shuts.
#[test]
fn an_entry_stays_lit_while_its_menu_is_open() {
    let (mut wm, _methods) = wm_on_fake_core("panel-item");
    let _ = wm.press_start("X");
    let item = Item {
        title: "Terminal".into(),
        action: Action::Run("foot".into()),
        icon: None,
        program: None,
    };
    let ask = Say::Item {
        node: "xp-item-0".into(),
        item,
        at: [100.0, 500.0],
    };
    says(&mut wm, &ask).unwrap();
    let held = |wm: &mut Wm| wm.panel_state().menu.expect("the menu").held;
    assert!(wm.context.is_some());
    assert_eq!(held(&mut wm).as_deref(), Some("xp-item-0"));
    let _ = wm.close_context();
    assert_eq!(held(&mut wm), None);
}

/// While the panel is gone no start menu takes the keyboard, and the open
/// one shuts: nobody would draw it or hear its keys.
#[test]
fn without_the_panel_the_start_menu_takes_no_keys() {
    let (mut wm, _methods) = wm_on_fake_core("panel-gone");
    let _ = wm.press_start("X");
    assert!(wm.panel.menu.is_some());
    wm.panel.host = Host::of(NAME, TOPIC, "no-such-program", &[]);
    assert!(!wm.watch_panel().is_empty(), "the keyboard goes back");
    assert!(wm.panel.menu.is_none());
    assert_eq!(wm.press_start("X"), []);
    assert!(wm.panel.menu.is_none());
    says(&mut wm, &Say::Ready).unwrap();
    assert!(!wm.press_start("X").is_empty(), "the panel is back");
}

/// Whoever calls xp or steps its clock knows that the panel has heard what
/// changed when the answer comes, and which clocks to step after it.
#[test]
fn the_panel_has_heard_the_change_when_xp_answers() {
    let (mut wm, sent) = wm_on_fake_core_logging("panel-order", told);
    says(&mut wm, &Say::Ready).unwrap();
    wm.rt.caller = "someone".into();
    wm.method("start_menu", json!({"open": true})).unwrap();
    assert_eq!(sent.lock().unwrap().len(), 1, "the menu is open");
    let step = wm.method(clock::METHOD, json!({"ms": null})).unwrap();
    assert_eq!(step, json!({"parts": ["desk", TOPIC]}));
}

/// Behind the dialog of Turn Off the panel is as gray as the windows, the
/// menus and the switcher.
#[test]
fn the_panel_is_gray_behind_a_dialog() {
    let (mut wm, _methods) = wm_on_fake_core("panel-gray");
    let gray = format!("{:?}", wm.open_dialog(Mode::TurnOff, Some("X")));
    assert!(gray.contains(MENUS), "{gray}");
    assert_eq!(wm.panel_state().behind, Behind::Gray);
    assert!(!Dialog::owns("xp-panel-X"));
    let _ = wm.close_dialog();
    assert_eq!(wm.panel_state().behind, Behind::Nothing);
}

/// The taskbar, its reserve, the menus and the dialogs follow the text
/// size at once; the area that the windows get ends at the taskbar.
#[test]
fn what_xp_draws_follows_the_text_size() {
    let (mut wm, _) = wm_on_fake_core("text-size");
    let area = wm.work_area();
    let _ = wm.open_date_dialog(area);
    let small = wm.panels[0].window_ref().frame();
    let file = wm.settings.file().to_owned();
    chora_kit::testing::set_system(&mut wm, &file, "appearance.text_size", 125);
    let bar = wm.bars()[0].clone();
    let [_, _, width, height] = wm.screens.first().unwrap().area();
    let units = [0, 0, width * 4 / 5, height * 4 / 5];
    assert_eq!((bar.area, wm.panel_state().zoom), (units, 1.25));
    let usable = wm.screens.first().unwrap().usable();
    let left = [0, 0, width, height - 37];
    assert_eq!(usable, left, "no gap over the taskbar, which is 37.5 high");
    assert_eq!(wm.reserved["X"], 37);
    let [x, y, w, h] = wm.panels[0].window_ref().frame();
    assert!(w > small[2] && x >= 0 && y >= 0 && x + w <= width && y + h <= usable[3]);

    let _ = wm.show_menu(context::desktop(), [500, 400]);
    let (area, at) = wm.popup_point([500.0, 400.0]).unwrap();
    assert_eq!((area, at), (usable, [400.0, 320.0]));

    chora_kit::testing::set_system(&mut wm, &file, "appearance.text_size", 100);
    assert_eq!(wm.screens.first().unwrap().usable()[3], height - 30);
    assert_eq!(wm.reserved["X"], 30);
}

/// The caption of an open window grows over its client, which keeps its
/// size; a maximized window gives its client the room that is left.
#[test]
fn the_captions_follow_the_text_size() {
    let (mut wm, _) = wm_on_fake_core("text-size-captions");
    window(&mut wm, "s1", 0);
    window(&mut wm, "s2", 0);
    let area = wm.work_area();
    wm.windows[1].maximize(area);
    let file = wm.settings.file().to_owned();
    chora_kit::testing::set_system(&mut wm, &file, "appearance.text_size", 150);
    assert_eq!(wm.windows[0].size, Some([300, 200]));
    assert_eq!(wm.windows[0].outer(), [308, 200 + 4 + 39 + 4]);
    let [_, _, width, height] = wm.work_area();
    assert_eq!(wm.windows[1].size, Some([width, height - 39]));
    chora_kit::testing::set_system(&mut wm, &file, "appearance.text_size", 100);
    assert_eq!(wm.windows[0].outer(), [308, 234]);
    assert_eq!(wm.windows[1].size, Some([area[2], area[3] - 26]));
}

/// The lamp poured into the units of the taskbar, on another place of the
/// screen, and Help opened on the screen that lies at those units.
#[test]
fn the_lamp_and_help_find_their_screen_in_a_large_text_size() {
    let (mut wm, _) = wm_on_fake_core("text-size-places");
    window(&mut wm, "s1", 0);
    let small = wm.task_button("s1");
    let file = wm.settings.file().to_owned();
    chora_kit::testing::set_system(&mut wm, &file, "appearance.text_size", 150);
    let [x, y, w, _] = wm.task_button("s1");
    let [_, _, _, height] = wm.screens.first().unwrap().area().map(f64::from);
    assert!((x - small[0] * 1.5).abs() < 2.0 && (w - small[2] * 1.5).abs() < 2.0);
    assert!(y > height - 45.0 && y < height, "in the taskbar: {y}");

    let output = |name: &str, position: [i32; 2], size: [i32; 2]| {
        let mut output = super::super::tests_moved::fake_output();
        output.name = name.into();
        (output.position, output.size) = (position, size);
        output.work_area = [position[0], 0, size[0], size[1]];
        output.default_work_area = output.work_area;
        output
    };
    let right = Screen::new(&output("R", [1920, 0], [1366, 768]), 45);
    let left = Screen::new(&output("L", [0, 0], [1920, 1200]), 45);
    wm.screens = vec![right, left].into();
    let _ = wm.open_help(0, Some("R"));
    let [x, _, w, _] = wm.panels[0].window_ref().frame();
    assert!(
        x >= 1920 && x + w <= 1920 + 1366,
        "on the first screen: {x}"
    );
}
