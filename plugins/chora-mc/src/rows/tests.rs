//! Unit tests of the settings in the margin column.

use super::*;
use chora_kit::{
    runtime::Plugin as _,
    system::{System, load_beside},
    volume::{Reading, Volume},
};
use chora_scene::{Event, ipc::PressState};

fn open_rows(name: &str) -> Mc {
    let (mut mc, _) = crate::testing::mc(name, [1280, 720]);
    mc.show("agenda", true).unwrap();
    let percent = 40;
    let muted = false;
    mc.volume_reading = Some(Reading::Level(Volume { percent, muted }));
    mc.rows_toggle().unwrap();
    mc
}

fn saved(mc: &Mc) -> System {
    load_beside(mc.settings.file())
}

fn key(mc: &mut Mc, key: &str) {
    mc.event(Event::NodeKey {
        node: crate::page_id("agenda"),
        key: key.into(),
        code: 0,
        state: PressState::Pressed,
        modifiers: Vec::new(),
        text: None,
        injected: false,
    })
    .unwrap();
}

fn press(mc: &mut Mc, part: &str, x: f64) {
    let node = format!("{}-settings-{part}-hit", mc.region_id(Region::Right));
    mc.press(&node, [[0.0; 2], [x, 4.0]], false).unwrap();
}

fn column(mc: &Mc) -> Vec<Item> {
    let mut plan = mc.items("agenda");
    plan.remove(&Region::Right)
        .map(|(i, _)| i)
        .unwrap_or_default()
}

/// Two quick keys both count: the second one finds what the first one
/// changed, before the core has told of it.
#[test]
fn a_second_key_finds_the_change_of_the_first() {
    let mut mc = open_rows("rows-quick");
    for name in [
        "Left", "Right", "Down", "Right", "Down", "Down", "Right", "Left",
    ] {
        key(&mut mc, name);
    }
    let saved = saved(&mc);
    assert_eq!(saved.appearance.dark, Some(true));
    assert_eq!(saved.appearance.text_size, Some(125));
    assert_eq!(saved.clock.hours, Some(24));
}

/// The arrows change the rows and turn no page; Escape closes the rows
/// and goes back no step.
#[test]
fn the_keys_change_the_settings_and_not_the_page() {
    let mut mc = open_rows("rows-keys");
    for name in ["Left", "Down", "Down", "Down", "Right", "Down", "Right"] {
        key(&mut mc, name);
    }
    let saved = saved(&mc);
    assert_eq!(saved.appearance.dark, Some(false));
    assert_eq!(saved.clock.hours, Some(12));
    assert_eq!(saved.effects.motion, Some(false));
    key(&mut mc, "Escape");
    assert!(mc.rows.is_none());
    assert_eq!(mc.current.as_deref(), Some("agenda"));
}

/// A press on a word takes it, one elsewhere closes the rows.
#[test]
fn the_pointer_takes_the_word_that_it_presses() {
    let mut mc = open_rows("rows-pointer");
    press(&mut mc, "clock-1", 3.0);
    assert_eq!(saved(&mc).clock.hours, Some(12));
    press(&mut mc, "motion-name", 3.0);
    assert_eq!(mc.rows_hit().as_deref(), Some("row:motion"));
    mc.press("mc-bg", [[0.0; 2]; 2], false).unwrap();
    assert!(mc.rows.is_none());
}

/// The rows stand in the place of the keys, on no more lines than the
/// column has at 720, and the level has its bar.
#[test]
fn the_rows_stand_where_the_keys_do() {
    let mc = open_rows("rows-column");
    let items = column(&mc);
    assert!(items.iter().all(|i| !i.id.contains("-keys-")));
    let bars: Vec<_> = items.iter().filter_map(|i| i.bar).collect();
    let (percent, muted) = (40, false);
    assert_eq!(bars, [Bar { percent, muted }]);
    let titles = items.iter().filter(|i| i.id.ends_with("-settings-title"));
    assert_eq!(titles.count(), 1);
}

/// A hidden column comes back for the rows and goes with them.
#[test]
fn the_rows_bring_a_hidden_column_back_and_take_it_away() {
    let mut mc = open_rows("rows-hidden");
    mc.rows_close().unwrap();
    mc.toggle(Region::Right, Some(false), false).unwrap();
    mc.rows_toggle().unwrap();
    assert!(mc.column_box().is_some());
    mc.rows_close().unwrap();
    assert!(mc.column_box().is_none());
}

/// The rows take the keyboard from the window of the page and give it
/// back.
#[test]
fn a_window_gives_the_keyboard_to_the_rows_and_has_it_back() {
    let mut mc = open_rows("rows-window");
    mc.rows_close().unwrap();
    mc.windows.insert("agenda".into(), "s1".into());
    mc.core_focus = Some("s1".into());
    mc.rows_toggle().unwrap();
    assert!(mc.focus.surface.is_none());
    mc.rows_close().unwrap();
    assert_eq!(mc.focus.surface.as_deref(), Some("s1"));
}

/// A question of a helper takes the place of the rows: the window has its
/// keyboard back and the column that they brought goes with the question.
#[test]
fn a_question_closes_the_rows_and_gives_the_keyboard_back() {
    let mut mc = open_rows("rows-question");
    mc.rows_close().unwrap();
    mc.toggle(Region::Right, Some(false), false).unwrap();
    mc.windows.insert("agenda".into(), "s1".into());
    mc.core_focus = Some("s1".into());
    mc.rows_toggle().unwrap();
    assert!(mc.focus.surface.is_none());
    let ask = serde_json::json!({
        "id": "3", "prompt": "Delete the file?",
    });
    mc.follow("voice.confirm", "voice", ask).unwrap();
    assert!(mc.rows.is_none() && mc.asked.is_some());
    assert!(mc.sheet_window.is_none());
    assert_eq!(mc.focus.surface.as_deref(), Some("s1"));
    assert!(mc.column_box().is_some(), "the question has its place");
    let end = serde_json::json!({"id": "3", "done": true});
    mc.follow("voice.confirm", "voice", end).unwrap();
    assert!(mc.asked.is_none() && mc.column_box().is_none());
}

/// The rows and the key list take turns.
#[test]
fn the_key_list_takes_the_place_of_the_rows() {
    use chora_kit::actions::perform::Host as _;
    let mut mc = open_rows("rows-turns");
    let Ok(()) = mc.keys();
    assert!(mc.rows.is_none());
    assert_eq!(mc.keys, keys::List::All);
    let Ok(()) = mc.shared_settings();
    assert!(mc.rows.is_some());
    assert_eq!(mc.keys, keys::List::Six);
}

/// The node that takes the pointer lies over the line, the fill and the
/// knob: a press on the line itself fell beside the settings and closed
/// them.
#[test]
fn the_track_takes_the_pointer_over_its_line() {
    let (mut mc, model) = crate::testing::mc("rows-order", [1280, 720]);
    mc.show("agenda", true).unwrap();
    let (percent, muted) = (40, false);
    mc.volume_reading = Some(Reading::Level(Volume { percent, muted }));
    mc.rows_toggle().unwrap();
    let region = mc.region_id(Region::Right);
    let model = model.lock().unwrap();
    let order = model.scene.node(&region).unwrap().children.clone();
    let at = |part: &str| {
        let id = format!("{region}-settings-sound-bar-{part}");
        order.iter().position(|child| *child == id).unwrap()
    };
    assert!(["track", "fill", "knob"].iter().all(|p| at(p) < at("hit")));
}

/// The mark leaves a row whole: the row that had it was drawn bold for
/// ever, as an update without a weight keeps the last one.
#[test]
fn only_the_row_of_the_keys_is_bold() {
    let mut mc = open_rows("rows-bold");
    for name in ["Down", "Down"] {
        key(&mut mc, name);
    }
    let names: Vec<_> = (column(&mc).into_iter())
        .filter(|i| i.id.ends_with("-name"))
        .map(|i| i.props.weight)
        .collect();
    assert_eq!(names, [400, 400, 500, 400, 400, 400, 400].map(Some));
}

/// A build made the page anew and nobody had the keyboard after it, so
/// that no plain key worked once the clock had changed.
#[test]
fn a_page_built_anew_keeps_the_keyboard() {
    let (mut mc, model) = crate::testing::mc("rows-keyboard", [1280, 720]);
    mc.show("agenda", true).unwrap();
    let focused = || {
        model
            .lock()
            .unwrap()
            .scene
            .focused_node()
            .map(str::to_owned)
    };
    let page = focused();
    assert!(page.is_some());
    mc.build().unwrap();
    assert_eq!(focused(), page, "after a build");
    mc.windows.insert("agenda".into(), "s1".into());
    mc.rebuild_pages().unwrap();
    assert_eq!(focused(), page, "a page over its window");
}

/// A new terminal changes no page, so mc drew nothing and the open
/// settings kept the name of the last one.
#[test]
fn the_open_settings_show_another_terminal_at_once() {
    let (mut mc, model) = crate::testing::mc("rows-terminal", [1280, 720]);
    mc.show("agenda", true).unwrap();
    mc.rows_toggle().unwrap();
    let name = |mc: &Mc| {
        let region = mc.region_id(Region::Right);
        chora_kit::testing::text(&model, &format!("{region}-settings-terminal-program"))
    };
    assert_eq!(name(&mc).as_deref(), Some("Foot"));
    let file = mc.settings.file().to_owned();
    chora_kit::testing::set_system(&mut mc, &file, "programs.terminal", "kitty");
    assert_eq!(name(&mc).as_deref(), Some("Kitty"));
}

/// In a large text size the column kept no room for the settings, which
/// stood over the chat, and on a narrow output there was no column: the
/// row that changes the size back was out of reach.
#[test]
fn the_settings_and_all_keys_fit_the_column_in_every_text_size() {
    for output in [[1366, 768], [1280, 720], [1920, 1200]] {
        for percent in [125, 150] {
            let case = format!("rows-size-{}-{percent}", output[0]);
            let (mut mc, _) = crate::testing::mc(&case, output);
            mc.show("agenda", true).unwrap();
            let file = mc.settings.file().to_owned();
            chora_kit::testing::set_system(&mut mc, &file, "appearance.text_size", percent);
            let grown = mc.settings.value.scale().baseline / mc.settings.value.scale.baseline;
            assert!(grown > 1.0, "{case}: the text grew");
            mc.rows_toggle().unwrap();
            assert_eq!(overrun(&mc), None, "{case}: the settings");
            mc.rows_toggle().unwrap();
            mc.keys = crate::keys::List::All;
            assert_eq!(overrun(&mc), None, "{case}: all keys");
        }
    }
}

/// How far the texts of the margin column are too high for it, or its
/// height when it does not show.
fn overrun(mc: &Mc) -> Option<f64> {
    let column = mc.boxes_of("agenda")[&Region::Right];
    if mc.side_widths("agenda")[1] <= 0.0 {
        return Some(column[3]);
    }
    let (items, _) = &mc.items("agenda")[&Region::Right];
    let baseline = mc.settings.value.scale().baseline;
    let ty = mc.ty("margin", None);
    let heights = items.iter().map(|item| {
        let words = item.props.text.as_deref().unwrap_or_default();
        let size = item.props.font_size.unwrap_or(ty.size) / ty.size;
        let lines = ty.times(size, 1.0).lines_at(words, column[2] - item.x);
        baseline * item.line * f64::from(u32::try_from(lines).unwrap().max(1))
    });
    let heights: Vec<f64> = heights.collect();
    let keep: Vec<bool> = items.iter().map(|i| !i.shed).collect();
    let lines = |foot| crate::region::lines_of(items, &heights, foot, baseline, &keep).1;
    let over = lines(false) + baseline + lines(true) - column[3];
    (over > 0.5).then_some(over)
}

/// A page that was scrolled in one text size stood between two lines in
/// another, or beyond its end.
#[test]
fn a_scrolled_page_stays_on_its_line_in_another_text_size() {
    let (mut mc, _) = crate::testing::mc("rows-scrolled", [1366, 768]);
    mc.show("agenda", true).unwrap();
    let lines = (0..60)
        .map(|n| format!("Call number {n}"))
        .collect::<Vec<_>>();
    mc.set_text("notes", None, |_| lines).unwrap();
    let file = mc.settings.file().to_owned();
    let line = |mc: &Mc| mc.settings.value.scale().baseline;
    mc.scroll.insert("agenda".into(), 2.0 * line(&mc));
    let far = mc.scroll_most("agenda") >= 2.0 * line(&mc);
    chora_kit::testing::set_system(&mut mc, &file, "appearance.text_size", 125);
    let at = mc.scroll["agenda"];
    assert_eq!(at % line(&mc), 0.0, "between two lines: {at}");
    assert!(at <= mc.scroll_most("agenda"), "beyond the end: {at}");
    assert!(!far || at > 0.0, "it stays scrolled");
}

/// A person clicked the size larger until it was large enough: the rows
/// grew upwards from the foot of the column, and the next click changed the
/// clock. A pointer that moved takes what is under it.
#[test]
fn a_second_click_on_the_text_size_changes_nothing_else() {
    let mut mc = open_rows("rows-again");
    let click = |mc: &mut Mc, part: &str, at: [f64; 2]| {
        let node = format!("{}-settings-{part}-hit", mc.region_id(Region::Right));
        mc.press(&node, [at, [3.0, 4.0]], false).unwrap();
        (saved(mc).appearance.text_size, saved(mc).clock.hours)
    };
    let at = [900.0, 400.0];
    assert_eq!(click(&mut mc, "clock-1", at), (None, Some(12)));
    assert_eq!(click(&mut mc, "text-program", at), (Some(125), Some(12)));
    assert_eq!(click(&mut mc, "clock-0", at), (Some(150), Some(12)));
    assert_eq!(mc.rows_hit().as_deref(), Some("row:text"));
    let moved = [900.0, 420.0];
    assert_eq!(click(&mut mc, "clock-0", moved), (Some(150), Some(24)));
    assert_eq!(click(&mut mc, "clock-1", at), (Some(150), Some(12)));
}
