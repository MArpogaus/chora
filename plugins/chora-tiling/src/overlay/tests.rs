//! Unit tests of the bar, the theme, the layout chip and the key list of
//! tiling, on the fake core of its tests: what it asks the core and when.

use std::time::{Duration, Instant};

use crate::{CHIP_TIME, NAME, Tiling, tests::on_fake_core, theme};
use chora_kit::hud;

use serde_json::{Value, json};

/// The number of requests of the method `method` that the fake core saw.
fn calls(methods: &chora_kit::testing::Log, method: &str) -> usize {
    let prefix = format!("{method} ");
    let seen = methods.lock().unwrap();
    seen.iter()
        .filter(|line| *line == method || line.starts_with(&prefix))
        .count()
}

/// Gives the current output and one window to the tiling.
fn one_window(tiling: &mut Tiling) {
    let area = [0, 0, 400, 300];
    tiling.wm.set_output("X", area, area);
    tiling.wm.add_window("s1");
}

/// The loop wakes at the earliest of its timers, and at none while
/// nothing runs.
#[test]
fn the_loop_wakes_at_the_earliest_timer_and_not_before() {
    let (mut tiling, _) = on_fake_core("overlay-wake");
    let now = Instant::now();
    assert_eq!(tiling.wake(now), None, "nothing runs on a fresh tiling");
    let chip = now + Duration::from_millis(700);
    let check = now + Duration::from_millis(300);
    tiling.chip_until = Some(chip);
    assert_eq!(tiling.wake(now), Some(chip));
    tiling.theme_check = Some(check);
    assert_eq!(tiling.wake(now), Some(check), "the earlier timer wins");
}

/// The bar is taken as told when the layout or the tags change, and not
/// otherwise.
#[test]
fn the_bar_state_changes_only_with_the_tags_or_the_layout() {
    let (mut tiling, _) = on_fake_core("overlay-bar");
    one_window(&mut tiling);
    assert!(tiling.bar_changed(), "the first state is new");
    assert!(!tiling.bar_changed(), "an unchanged state is not");
    tiling.wm.view_tag(2);
    assert!(tiling.bar_changed(), "a shown tag is a change");
    assert!(!tiling.bar_changed());
    tiling.wm.view_tag(1);
    assert!(tiling.bar_changed());
    tiling.wm.act(&crate::config::Own::Minimize);
    assert!(tiling.bar_changed(), "a window that hides is a change");
}

/// The bar of each output shows its own layout and its own hidden windows,
/// also while another output is the current one.
#[test]
fn the_bar_state_changes_with_a_hidden_window_of_another_output() {
    let (mut tiling, _) = on_fake_core("overlay-other");
    one_window(&mut tiling);
    tiling.wm.add_window("s2");
    let area = [400, 0, 400, 300];
    tiling.wm.set_output("Y", area, area);
    tiling.wm.press_output("Y");
    assert!(tiling.bar_changed());
    tiling
        .wm
        .request("s2", chora_scene::SurfaceRequest::Minimize);
    assert!(tiling.bar_changed(), "a window that hides on X");
}

/// `--output` leaves an output to another look, whose bar must not be
/// there: the panel hears of it although tiling does not.
#[test]
fn the_panel_hears_of_an_output_of_another_look() {
    let (mut tiling, _) = on_fake_core("overlay-foreign");
    tiling.rt.set_outputs(vec!["X".into()]);
    let output = json!({"name": "Y", "size": [800, 600], "position": [0, 0], "scale": 1.0,
        "camera": chora_scene::Transform::default(),
        "work_area": [0, 0, 800, 600], "default_work_area": [0, 0, 800, 600]});
    let output = serde_json::from_value(output).unwrap();
    tiling
        .hear(chora_scene::Event::OutputChanged { output })
        .unwrap();
    assert!(tiling.panel.screens.contains("Y"));
}

/// Pushing the bar records the state once; nothing is fullscreen, so
/// the bar is not hidden.
#[test]
fn pushing_the_bar_takes_the_state_once() {
    let (mut tiling, _) = on_fake_core("overlay-push");
    one_window(&mut tiling);
    tiling.push_bar();
    assert!(tiling.panel.bar.is_some(), "the state is taken");
    assert!(
        !tiling.bar_changed(),
        "the panel was told the state just pushed"
    );
    tiling.push_bar();
    assert!(!tiling.bar_changed(), "an unchanged state stays taken");
}

/// The host is named the theme of the scheme: once with the theme of the
/// flavor, once with the look.
#[test]
fn the_host_is_named_the_theme_of_the_scheme_twice() {
    let (mut tiling, methods) = on_fake_core("overlay-theme");
    tiling.name_theme().unwrap();
    let sent: Vec<Value> = methods
        .lock()
        .unwrap()
        .iter()
        .filter_map(|line| line.strip_prefix("events.emit "))
        .map(|params| serde_json::from_str(params).expect("the parameters"))
        .collect();
    assert_eq!(sent.len(), 1, "one event for the look");
    assert_eq!(
        sent[0],
        hud::look_theme_event(true),
        "the scheme Ink is dark"
    );
    tiling.scheme = theme::Scheme::Paper;
    tiling.name_theme().unwrap();
    let last: Value = {
        let seen = methods.lock().unwrap();
        let line = seen.last().expect("the emit of the paper scheme");
        serde_json::from_str(line.strip_prefix("events.emit ").expect("an emit")).unwrap()
    };
    assert_eq!(
        last,
        hud::look_theme_event(false),
        "the paper scheme is light"
    );
}

/// The layout chip shows only with an output and a layout, for its time,
/// and goes when its time is up.
#[test]
fn the_layout_chip_shows_for_its_time_and_then_goes() {
    let (mut tiling, methods) = on_fake_core("overlay-chip");
    tiling.show_chip().unwrap();
    assert_eq!(tiling.chip_until, None, "no output, no chip");
    assert_eq!(calls(&methods, "scene.apply"), 0, "nothing is sent");
    one_window(&mut tiling);
    let before = Instant::now();
    tiling.show_chip().unwrap();
    let until = tiling.chip_until.expect("the chip shows");
    assert!(until >= before + CHIP_TIME, "the chip keeps its time");
    let shown = calls(&methods, "scene.apply");
    assert!(shown >= 1, "the chip is sent to the core");
    tiling.end_chip(before).unwrap();
    assert!(
        tiling.chip_until.is_some(),
        "the chip stays before its time"
    );
    assert_eq!(
        calls(&methods, "scene.apply"),
        shown,
        "nothing is removed early"
    );
    tiling.end_chip(until).unwrap();
    assert_eq!(tiling.chip_until, None, "the chip is gone at its time");
    assert_eq!(
        calls(&methods, "scene.apply"),
        shown + 1,
        "its removal is sent"
    );
}

/// A renderer that answers nothing leaves the chip at its guessed size,
/// and the key list without a fitted panel.
#[test]
fn without_a_renderer_the_key_list_is_not_fitted_and_no_text_is_measured() {
    let (mut tiling, _) = on_fake_core("overlay-fit");
    assert_eq!(
        format!("{:?}", tiling.key_list_fit([1280.0, 800.0], 1.0)),
        "[]"
    );
    assert_eq!(tiling.measured("chip-word", 1.0), None);
}

/// The key list opens on a screen, holds the keyboard, and closes again
/// on the second toggle.
#[test]
fn the_key_list_opens_on_a_screen_and_closes_on_the_next_toggle() {
    let (mut tiling, methods) = on_fake_core("overlay-keys");
    tiling.toggle_keys().unwrap();
    assert!(!tiling.keys_open(), "no screen, no key list");
    assert_eq!(calls(&methods, "scene.apply"), 0);
    one_window(&mut tiling);
    tiling.toggle_keys().unwrap();
    assert!(tiling.keys_open(), "the key list shows");
    let shown = calls(&methods, "scene.apply");
    assert!(shown >= 1, "the list is sent to the core");
    tiling.toggle_keys().unwrap();
    assert!(!tiling.keys_open(), "a second toggle hides it");
    assert_eq!(
        calls(&methods, "scene.apply"),
        shown + 1,
        "its removal is sent"
    );
}

/// The system is asked for its colour scheme only when the check is due,
/// and the answer is then awaited, not asked again.
#[test]
fn the_system_is_asked_only_when_the_check_is_due() {
    let (mut tiling, _) = on_fake_core("overlay-system");
    let now = Instant::now();
    tiling.follow_system(now).unwrap();
    assert!(tiling.theme_query.is_none(), "no check, no question");
    tiling.theme_check = Some(now + Duration::from_secs(10));
    tiling.follow_system(now).unwrap();
    assert!(
        tiling.theme_query.is_none(),
        "a check that is not due waits"
    );
    tiling.theme_check = Some(now);
    tiling.follow_system(now).unwrap();
    assert!(tiling.theme_query.is_some(), "a due check asks the system");
    assert_eq!(tiling.theme_check, Some(now + crate::ANSWER_CHECK));
}

/// The host is told of a scheme once: tiling sent `look.theme` every 5
/// seconds.
#[test]
fn an_unchanged_theme_is_told_once() {
    let (mut tiling, methods) = on_fake_core("overlay-rest");
    tiling.system = Some(theme::Scheme::Paper);
    for _ in 0..3 {
        tiling.apply_theme(true);
    }
    assert_eq!(calls(&methods, "events.emit"), 1, "one scheme, told once");
    tiling.system = Some(theme::Scheme::Ink);
    tiling.apply_theme(true);
    assert_eq!(calls(&methods, "events.emit"), 2, "the new scheme is told");
}

/// The system is asked rarely, and at the next look after the desktop told
/// of a change: tiling started busctl and gsettings every 5 seconds.
#[test]
fn the_system_is_asked_after_a_change_and_else_rarely() {
    let (mut tiling, _) = on_fake_core("overlay-asks");
    let changed = std::sync::Arc::clone(&tiling.scheme_news.changed);
    let start = Instant::now();
    let mut asks = |seconds: u64| {
        let now = start + Duration::from_secs(seconds);
        tiling.theme_query = None;
        tiling.theme_check = Some(now);
        tiling.follow_system(now).unwrap();
        tiling.theme_query.is_some()
    };
    assert!(asks(0), "the first question");
    assert!(!asks(5) && !asks(25), "nothing changed");
    assert!(asks(30), "the desktop may tell of no change");
    assert!(!asks(35));
    changed.store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(asks(40), "the desktop told of a change");
    assert!(!asks(45), "once");
}

/// Dark mode that follows the system again asks at the next turn, also
/// right after another question.
#[test]
fn dark_mode_that_follows_the_system_again_asks_at_once() {
    use chora_kit::runtime::Plugin as _;
    let (mut tiling, _) = on_fake_core("overlay-unset");
    tiling.theme_check = Some(Instant::now());
    tiling.follow_system(Instant::now()).unwrap();
    assert!(tiling.theme_query.is_some());
    tiling.system_changed().unwrap();
    tiling.follow_system(Instant::now()).unwrap();
    assert!(tiling.theme_query.is_some(), "it asks again");
}

/// A change of dark mode takes effect at the next turn of the loop, and
/// drops the answer of a question that is still on its way.
#[test]
fn dark_mode_of_the_system_is_taken_at_the_next_turn() {
    let (mut tiling, _) = on_fake_core("overlay-dark");
    tiling.theme_check = Some(Instant::now());
    tiling.follow_system(Instant::now()).unwrap();
    let file = tiling.settings.file().to_owned();
    let [night, day] = [true, false].map(|dark| {
        chora_kit::testing::set_system(&mut tiling, &file, "appearance.dark", dark);
        assert!(tiling.theme_query.is_none(), "the old question is dropped");
        tiling.follow_system(Instant::now()).unwrap();
        assert!(tiling.theme_check.is_none(), "no more questions");
        tiling.colors.clone()
    });
    assert_ne!(night, day, "each has its colours");
}

/// Without motion no window wobbles, glides or fades, at once after the
/// change of the system settings, and with it they do again.
#[test]
fn no_window_moves_without_motion() {
    use chora_kit::testing::{set_system, wobbles};
    let (mut tiling, _) = on_fake_core("overlay-motion");
    let file = tiling.settings.file().to_owned();
    tiling.settings.value.effects = vec![chora_kit::effects::Kind::Wobbly];
    tiling.wm.config.look.animations = true;
    for motion in [true, false, true] {
        set_system(&mut tiling, &file, "effects.motion", motion);
        assert_eq!(wobbles(&mut tiling.effects), motion);
        assert_eq!(tiling.wm.config.animates(), motion);
    }
}

/// A tiling on a fake core that answers each scene query with what
/// `answer` gives for its selector; the other requests get null.
fn on_scene(tag: &str, answer: fn(&str) -> Value) -> Tiling {
    let dir = chora_kit::testing::TempDir::new(&format!("chora-tiling-moved-{tag}")).keep();
    std::fs::create_dir_all(&dir).unwrap();
    let core = chora_kit::testing::FakeCore::start();
    core.respond(move |method, params| {
        (method == "scene.query").then(|| answer(params["selector"].as_str().unwrap_or_default()))
    });
    crate::tests::tiling_on(core.runtime(NAME), &dir, &[])
}

/// The renderer's answer to the scene queries of the key list and of the
/// layout chip: a panel 200 wide, two words of which only one sizes the
/// panel, and the chip word of 64 by 24.
fn drawn(selector: &str) -> Value {
    match selector {
        "id:tiling-keys-panel" => json!([{
            "id": "tiling-keys-panel",
            "rects": {"a": [0.0, 0.0, 200.0, 100.0]},
        }]),
        "kind:text" => json!([
            {"id": "tiling-keys-row-l", "rects": {"a": [20.0, 0.0, 150.0, 20.0]}},
            {"id": "tiling-keys-row-x", "rects": {"a": [0.0, 0.0, 900.0, 20.0]}},
        ]),
        "id:tiling-chip-word" => json!([{
            "id": "tiling-chip-word",
            "rects": {"a": [0.0, 0.0, 64.0, 24.0]},
        }]),
        _ => json!([]),
    }
}

/// The key list is fitted to its widest word that sizes the panel: the
/// word ends 170 from the left of the panel, a word that does not size
/// the panel does not count.
#[test]
fn the_key_list_is_fitted_to_the_word_that_sizes_it() {
    let mut tiling = on_scene("fit", drawn);
    let size = [1280.0, 800.0];
    let fit = tiling.key_list_fit(size, 1.0);
    assert!(!fit.is_empty(), "a drawn panel is fitted");
    assert_eq!(
        format!("{fit:?}"),
        format!("{:?}", crate::keys::fit_list(size, 100.0, 170.0)),
        "the word ends at 170, the other word is left out"
    );
}

/// The layout chip takes the size that the renderer gave its word, and a
/// word the renderer did not draw has no size.
#[test]
fn the_renderer_sizes_the_chip_word_and_names_no_missing_word() {
    let mut tiling = on_scene("measure", drawn);
    assert_eq!(tiling.measured("tiling-chip-word", 1.0), Some([64.0, 24.0]));
    assert_eq!(tiling.measured("tiling-chip-missing", 1.0), None);
}

/// One tiling overlay at a time (ti-27): the helper panel that opens takes
/// the place of the key list, and a closed one does not touch it.
#[test]
fn an_opening_helper_panel_closes_the_key_list() {
    use chora_scene::Event;
    let (mut tiling, _) = on_fake_core("overlay-helper");
    one_window(&mut tiling);
    tiling.toggle_keys().unwrap();
    assert!(tiling.keys_open());
    let chat = |open: bool| Event::Emitted {
        event: "assistant.chat".into(),
        client: "assistant".into(),
        data: json!({"output": "X", "open": open, "rect": [300, 0, 100, 300]}),
    };
    tiling.handle(chat(false)).unwrap();
    assert!(tiling.keys_open(), "a closed panel leaves the key list");
    tiling.handle(chat(true)).unwrap();
    assert!(!tiling.keys_open(), "an open panel closes the key list");
}

/// The open chat lay over the right column of the key list. The list stands
/// beside the chat, or takes its place where both have no room.
#[test]
fn the_key_list_and_the_open_chat_do_not_overlap() {
    for (tag, [width, height], percent, x, beside) in [
        ("beside", [1920, 1200], 100, 1500, true),
        ("large", [1920, 1200], 150, 1400, false),
        ("small", [1366, 768], 100, 954, false),
        ("right-beside", [1920, 1200], 100, 1500, true),
        ("right-small", [1366, 768], 100, 954, false),
    ] {
        let desk = if tag.starts_with("right") { 1920 } else { 0 };
        let (mut tiling, log) = on_fake_core(&format!("keys-chat-{tag}"));
        let area = [desk, 48, width, height - 48];
        tiling.wm.set_output("X", area, [desk, 0, width, height]);
        let mut system = tiling.settings.value.common.system.clone();
        system.appearance.text_size = Some(percent);
        tiling.settings.value.common.system = system;
        let chat = json!({"output": "X", "open": true, "rect": [x, 56, width - x, height - 64]});
        let told = chora_scene::Event::Emitted {
            event: "assistant.chat".into(),
            client: "assistant".into(),
            data: chat,
        };
        tiling.handle(told).unwrap();
        tiling.toggle_keys().unwrap();
        assert!(tiling.keys_open(), "{tag}");
        let hides = |line: &&String| line.contains("chat.hide");
        let hidden = log.lock().unwrap().iter().filter(hides).count();
        assert_eq!(hidden == 0, beside, "{tag}: the chat stays");
        assert_eq!(tiling.wm.panel_open(), beside, "{tag}: its room");
        let (left, right) = list_sides(&log);
        let room = f64::from(if beside { x } else { width });
        assert!((left + right - room).abs() < 4.0, "{tag}: {left} {right}");
        assert!(left > 0.0, "{tag}: {left} {right}");
    }
}

/// The chat grew under the open list, or left it beside a room that was
/// free again.
#[test]
fn the_open_key_list_follows_the_width_of_the_chat() {
    let (mut tiling, log) = on_fake_core("keys-chat-follows");
    let full = [0, 0, 2560, 1440];
    tiling.wm.set_output("X", [0, 48, 2560, 1392], full);
    let mut chat = |x: i32, open: bool| {
        let told = chora_scene::Event::Emitted {
            event: "assistant.chat".into(),
            client: "assistant".into(),
            data: json!({"output": "X", "open": open, "rect": [x, 56, 2560 - x, 1376]}),
        };
        tiling.handle(told).unwrap();
        if !tiling.keys_open() {
            tiling.toggle_keys().unwrap();
        }
        list_sides(&log)
    };
    for (x, open, room) in [
        (2100, true, 2100.0),
        (1900, true, 1900.0),
        (1900, false, 2560.0),
    ] {
        let (left, right) = chat(x, open);
        assert!((left + right - room).abs() < 4.0, "{room}: {left} {right}");
    }
}

/// Where the panel of the key list was drawn from left to right, in the
/// pixels of the output.
fn list_sides(log: &chora_kit::testing::Log) -> (f64, f64) {
    use chora_scene::{Command, PropsUpdate};
    let made = |node: &str| -> PropsUpdate {
        let log = log.lock().unwrap();
        let sent = log
            .iter()
            .filter_map(|line| line.strip_prefix("scene.apply "));
        let sent = sent.map(|sent| serde_json::from_str::<Value>(sent).unwrap());
        let commands = sent.flat_map(|sent| {
            serde_json::from_value::<Vec<Command>>(sent["commands"].clone()).unwrap()
        });
        let found = commands.rev().find_map(|command| match command {
            Command::Create { id, props, .. } if id == node => Some(props),
            _ => None,
        });
        found.unwrap()
    };
    let group = made(crate::keys::KEYS).transform.unwrap_or_default();
    let (scale, _) = group.scale_2d().unwrap();
    let panel = made("tiling-keys-panel");
    let (left, _) = panel.transform.unwrap().translation_2d();
    (left * scale, (left + panel.size.unwrap()[0]) * scale)
}

/// The bar restarts with a change of the clock, the open helper panel tells
/// its new box, and the settings where the person made the change closed.
#[test]
fn a_helper_panel_that_is_open_already_leaves_the_settings() {
    use chora_scene::Event;
    let (mut tiling, _) = on_fake_core("overlay-helper-again");
    one_window(&mut tiling);
    let chat = |open: bool, y: i32| Event::Emitted {
        event: "assistant.chat".into(),
        client: "assistant".into(),
        data: json!({"output": "X", "open": open, "rect": [300, y, 100, 300]}),
    };
    tiling.handle(chat(true, 0)).unwrap();
    tiling.toggle_card().unwrap();
    tiling.handle(chat(true, 40)).unwrap();
    assert!(tiling.card_open(), "it only moved");
    tiling.handle(chat(false, 40)).unwrap();
    tiling.handle(chat(true, 40)).unwrap();
    assert!(!tiling.card_open(), "it opened");
}

/// The launcher and the power menu ask tiling to close the key list
/// before they open (`hide_keys`); with none open it does nothing.
#[test]
fn the_method_hide_keys_closes_the_key_list_and_is_idempotent() {
    let (mut tiling, _) = on_fake_core("overlay-hide-keys");
    one_window(&mut tiling);
    tiling.toggle_keys().unwrap();
    assert!(tiling.keys_open());
    tiling.tune("hide_keys", json!({})).unwrap();
    assert!(!tiling.keys_open(), "hide_keys closes the list");
    tiling.tune("hide_keys", json!({})).unwrap();
    assert!(!tiling.keys_open(), "and again nothing happens");
}
