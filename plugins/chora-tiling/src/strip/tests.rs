//! The strip of a window in the hand, on the fake core of the kit.

use super::{HEIGHT, Language, Target, cells, corner};
use crate::{Tiling, tests::on_fake_core};
use chora_kit::{runtime::Plugin, testing::Log};
use serde_json::{Value, json};

const AT: [f64; 2] = [12.0, 48.0];
const TAGS: [(usize, bool); 3] = [(1, true), (2, false), (3, false)];

/// tiling with the tiles s0 and s1 on an output at 100, 50, and the
/// commands that it sent.
fn with_two_tiles(tag: &str) -> (Tiling, Log) {
    let (mut tiling, methods) = on_fake_core(tag);
    let screen = [100, 50, 1280, 800];
    tiling.wm.set_output("X", screen, screen);
    for id in ["s0", "s1"] {
        tiling.wm.add_window(id);
        tiling.wm.set_size(id, [400, 300]);
    }
    tiling.relayout().unwrap();
    methods.lock().unwrap().clear();
    (tiling, methods)
}

fn pointer(tiling: &mut Tiling, what: &str, position: [f64; 2]) {
    let event = json!({"event": what, "node": "txg-s1", "button": 272, "position": position,
        "local": position, "output": "X"});
    tiling
        .event(serde_json::from_value(event).unwrap())
        .unwrap();
}

/// A drag from the grip of s1 to a point, with the button still down.
fn carried(tiling: &mut Tiling, to: [f64; 2]) {
    pointer(tiling, "pointer.pressed", [500.0, 60.0]);
    pointer(tiling, "pointer.moved", [500.0, 100.0]);
    pointer(tiling, "pointer.moved", to);
}

/// The middle of a cell of the strip of s1, in scene coordinates.
fn cell(tiling: &Tiling, target: Target) -> [f64; 2] {
    let floats = tiling.wm.floats("s1");
    let (_, cells) = cells(
        corner(&tiling.wm.outputs[0], 12, 1.0),
        &tiling.wm.tags_of("X"),
        floats,
        Language::En,
    );
    let found = cells.into_iter().find(|c| c.target == target);
    let [x, y, w, h] = found.expect("the cell").place;
    [100.0 + x + w / 2.0, 50.0 + y + h / 2.0]
}

fn sent(methods: &Log, what: &str) -> Vec<Value> {
    let calls = methods.lock().unwrap().clone();
    let sent = calls.iter().filter_map(|c| c.strip_prefix("scene.apply "));
    sent.map(|c| serde_json::from_str::<Value>(c).unwrap())
        .flat_map(|c| c["commands"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| c.get(what).cloned())
        .collect()
}

fn has(commands: &[Value], id: &str) -> bool {
    commands.iter().any(|c| c["id"] == id)
}

fn tags_of(tiling: &Tiling) -> u16 {
    let window = tiling.wm.windows.iter().find(|w| w.id == "s1");
    window.expect("s1").tags
}

#[test]
fn the_strip_has_a_cell_for_each_tag_and_one_to_float() {
    let ([x, y, w, h], found) = cells(AT, &TAGS, Some(false), Language::En);
    let words: Vec<&str> = found.iter().map(|c| c.word.as_str()).collect();
    assert_eq!(words, ["1", "2", "3", "Floating"]);
    assert_eq!(found[3].target, Target::Float(true));
    assert_eq!([x, y, h], [AT[0], AT[1], HEIGHT]);
    let last = found[3].place;
    assert!(last[0] + last[2] < x + w, "inside the glass");
}

#[test]
fn a_floating_window_is_offered_the_tiles_and_a_full_one_nothing() {
    let (_, floating) = cells(AT, &TAGS, Some(true), Language::De);
    assert_eq!(floating[3].word, "Kacheln");
    assert_eq!(floating[3].target, Target::Float(false));
    assert_eq!(cells(AT, &TAGS, None, Language::En).1.len(), 3);
}

/// The bar has the same numbers, and a person dropped the window on them:
/// the strip was at the other end of the screen (Ella, 12-30).
#[test]
fn the_strip_lies_beside_the_bar_at_its_numbers() {
    let (mut tiling, _methods) = with_two_tiles("strip-bar");
    let full = [100, 50, 1280, 800];
    for (bar, area, at) in [
        ("top", [100, 90, 1280, 760], [12.0, 48.0]),
        ("bottom", [100, 50, 1280, 760], [12.0, 752.0 - HEIGHT]),
        ("left", [140, 50, 1240, 800], [52.0, 8.0]),
        ("none", full, [12.0, 8.0]),
    ] {
        tiling.wm.set_output("X", area, full);
        assert_eq!(corner(&tiling.wm.outputs[0], 12, 1.0), at, "{bar}");
    }
}

/// The strip comes up under a grip near the bar: a short move sent the
/// window to the tag that happened to lie there.
#[test]
fn the_cell_where_the_strip_comes_up_counts_only_after_the_pointer_left_it() {
    let (mut tiling, _methods) = with_two_tiles("strip-under");
    let to = cell(&tiling, Target::Tag(3));
    let beside = cell(&tiling, Target::Tag(4));
    for (path, tags) in [(vec![to], 1), (vec![to, beside, to], 1 << 2)] {
        pointer(&mut tiling, "pointer.pressed", [to[0], to[1] - 10.0]);
        for at in &path {
            pointer(&mut tiling, "pointer.moved", *at);
        }
        pointer(&mut tiling, "pointer.released", to);
        assert_eq!(tags_of(&tiling), tags, "{path:?}");
    }
}

#[test]
fn a_press_that_is_no_drag_shows_no_strip() {
    let (mut tiling, methods) = with_two_tiles("strip-press");
    pointer(&mut tiling, "pointer.pressed", [500.0, 60.0]);
    pointer(&mut tiling, "pointer.moved", [503.0, 62.0]);
    assert!(!has(&sent(&methods, "create"), "tiling-strip"));
    pointer(&mut tiling, "pointer.moved", [500.0, 80.0]);
    assert!(has(&sent(&methods, "create"), "tiling-strip"));
}

#[test]
fn the_cell_under_the_pointer_is_lit_until_it_leaves() {
    let (mut tiling, methods) = with_two_tiles("strip-lit");
    let to = cell(&tiling, Target::Tag(3));
    carried(&mut tiling, to);
    let fills = |methods: &Log| {
        let updates = sent(methods, "update");
        let of = updates.into_iter().filter(|u| u["id"] == "tiling-strip-3");
        of.filter_map(|u| u["props"]["color"][3].as_f64())
            .collect::<Vec<_>>()
    };
    assert_eq!(fills(&methods), [0.0, 1.0]);
    pointer(&mut tiling, "pointer.moved", [500.0, 300.0]);
    assert_eq!(fills(&methods), [0.0, 1.0, 0.0]);
}

#[test]
fn a_window_let_go_on_a_number_goes_to_that_tag() {
    let (mut tiling, methods) = with_two_tiles("strip-tag");
    let to = cell(&tiling, Target::Tag(3));
    carried(&mut tiling, to);
    pointer(&mut tiling, "pointer.released", to);
    assert_eq!(tags_of(&tiling), 1 << 2);
    assert!(has(&sent(&methods, "remove"), "tiling-strip"));
    assert!(tiling.gripped.is_none());
}

#[test]
fn a_window_let_go_on_the_last_cell_floats_and_tiles_again() {
    let (mut tiling, _methods) = with_two_tiles("strip-float");
    for floats in [true, false] {
        let to = cell(&tiling, Target::Float(floats));
        carried(&mut tiling, to);
        pointer(&mut tiling, "pointer.released", to);
        assert_eq!(tiling.wm.floats("s1"), Some(floats));
        assert!(tiling.dragged.is_none());
    }
}

#[test]
fn a_floating_window_keeps_its_place_when_it_goes_to_a_tag() {
    let (mut tiling, _methods) = with_two_tiles("strip-spot");
    tiling.wm.set_floating("s1", true);
    tiling.wm.put_at("s1", Some([30, 40]));
    tiling.relayout().unwrap();
    let to = cell(&tiling, Target::Tag(2));
    carried(&mut tiling, to);
    assert_ne!(tiling.wm.spot("s1"), Some([30, 40]), "it follows");
    pointer(&mut tiling, "pointer.released", to);
    assert_eq!(tiling.wm.spot("s1"), Some([30, 40]));
    assert_eq!(tags_of(&tiling), 1 << 1);
}

#[test]
fn the_strip_goes_with_a_window_that_closes_in_the_hand() {
    let (mut tiling, methods) = with_two_tiles("strip-gone");
    carried(&mut tiling, [500.0, 300.0]);
    tiling.forget_window("s1", &chora_kit::wm::Why::Destroyed);
    tiling.relayout().unwrap();
    assert!(has(&sent(&methods, "remove"), "tiling-strip"));
    assert!(tiling.gripped.is_none());
}

/// A second screen of tiling right of the first, and the window `there` on it.
fn second_screen(tiling: &mut Tiling, there: Option<&str>) {
    let screen = [1380, 50, 1280, 800];
    tiling.wm.set_output("Y", screen, screen);
    if let Some(id) = there {
        tiling.wm.add_window(id);
        tiling.wm.set_size(id, [400, 300]);
        tiling.wm.focus(id);
        while tiling.wm.output_of(id).is_some_and(|(name, _)| name != "Y") {
            tiling.wm.act(&crate::config::Own::MoveToNextOutput);
        }
    }
    tiling.relayout().unwrap();
}

fn screen_of(tiling: &Tiling, id: &str) -> String {
    tiling.wm.output_of(id).expect("shown").0
}

#[test]
fn a_tile_let_go_on_an_empty_screen_goes_there_and_keeps_the_keyboard() {
    let (mut tiling, _methods) = with_two_tiles("strip-screen");
    second_screen(&mut tiling, None);
    tiling.wm.focus("s0");
    carried(&mut tiling, [2000.0, 400.0]);
    pointer(&mut tiling, "pointer.released", [2000.0, 400.0]);
    assert_eq!(screen_of(&tiling, "s1"), "Y");
    assert_eq!(screen_of(&tiling, "s0"), "X");
    assert_eq!(tiling.wm.focused(), Some("s1"));
}

#[test]
fn a_tile_let_go_on_a_window_of_another_screen_takes_its_place_beside_it() {
    let (mut tiling, _methods) = with_two_tiles("strip-beside");
    second_screen(&mut tiling, Some("s2"));
    carried(&mut tiling, [2000.0, 400.0]);
    pointer(&mut tiling, "pointer.released", [2000.0, 400.0]);
    assert_eq!(screen_of(&tiling, "s1"), "Y");
    assert_eq!(screen_of(&tiling, "s2"), "Y", "the other one stays");
    let places = tiling.wm.arrange();
    let at = |id: &str| places.iter().find(|p| p.id == id).and_then(|p| p.at);
    assert!(at("s1").is_some() && at("s2").is_some());
    assert_ne!(at("s1"), at("s2"));
}

/// The window under the pointer fills its screen until the other one comes:
/// what counts is the half on which the button goes up.
#[test]
fn a_tile_let_go_on_another_screen_lands_under_the_pointer() {
    for (name, x) in [("left", 1600.0), ("right", 2400.0)] {
        let (mut tiling, _methods) = with_two_tiles(&format!("strip-side-{name}"));
        second_screen(&mut tiling, Some("s2"));
        carried(&mut tiling, [x, 400.0]);
        pointer(&mut tiling, "pointer.released", [x, 400.0]);
        let places = tiling.wm.arrange();
        let place = places.iter().find(|p| p.id == "s1").expect("s1");
        let ([left, _], [width, _]) = (place.at.unwrap(), place.size.unwrap());
        let across = f64::from(left)..f64::from(left + width);
        assert!(across.contains(&x), "{name}: {across:?}");
    }
}

/// A floating window that goes to another screen in the hand keeps the
/// keyboard: what the person types after the drop goes into it.
#[test]
fn a_floating_window_let_go_on_another_screen_keeps_the_keyboard() {
    let (mut tiling, _methods) = with_two_tiles("strip-float-screen");
    second_screen(&mut tiling, None);
    tiling.wm.set_floating("s1", true);
    tiling.relayout().unwrap();
    carried(&mut tiling, [2000.0, 400.0]);
    pointer(&mut tiling, "pointer.released", [2000.0, 400.0]);
    assert_eq!(screen_of(&tiling, "s1"), "Y");
    assert_eq!(tiling.wm.focused(), Some("s1"));
    assert_eq!(tiling.focus.surface.as_deref(), Some("s1"));
}

#[test]
fn a_tile_dragged_with_a_key_goes_to_the_screen_under_the_pointer() {
    let (mut tiling, _methods) = with_two_tiles("strip-key-drag");
    second_screen(&mut tiling, None);
    tiling.hold("s1".into(), [500.0, 60.0]);
    tiling.let_go([2000.0, 400.0]);
    assert_eq!(screen_of(&tiling, "s1"), "Y");
}

/// The middle of a cell of the strip of the second screen.
fn cell_of_the_second(tiling: &Tiling, target: Target) -> [f64; 2] {
    let (_, cells) = cells(
        corner(&tiling.wm.outputs[1], 12, 1.0),
        &tiling.wm.tags_of("Y"),
        Some(false),
        Language::En,
    );
    let found = cells.into_iter().find(|c| c.target == target);
    let [x, y, w, h] = found.expect("the cell").place;
    [1380.0 + x + w / 2.0, 50.0 + y + h / 2.0]
}

#[test]
fn the_strip_goes_with_the_pointer_to_another_screen() {
    let (mut tiling, methods) = with_two_tiles("strip-follows");
    second_screen(&mut tiling, None);
    carried(&mut tiling, [500.0, 300.0]);
    let on = |methods: &Log| -> Vec<Value> {
        let made = sent(methods, "create").into_iter();
        made.filter(|c| c["id"] == "tiling-strip")
            .map(|c| c["parent"].clone())
            .collect()
    };
    assert_eq!(on(&methods), ["screen:X"]);
    pointer(&mut tiling, "pointer.moved", [2000.0, 400.0]);
    assert_eq!(on(&methods), ["screen:X", "screen:Y"]);
    assert!(has(&sent(&methods, "remove"), "tiling-strip"));
}

#[test]
fn a_cell_of_the_strip_of_another_screen_counts_there() {
    for floats in [false, true] {
        let (mut tiling, _methods) = with_two_tiles(&format!("strip-there-{floats}"));
        second_screen(&mut tiling, None);
        tiling.wm.set_floating("s1", floats);
        tiling.relayout().unwrap();
        let to = cell_of_the_second(&tiling, Target::Tag(3));
        carried(&mut tiling, to);
        pointer(&mut tiling, "pointer.released", to);
        assert_eq!(
            (screen_of(&tiling, "s1"), tags_of(&tiling)),
            ("Y".into(), 1 << 2)
        );
        carried(&mut tiling, to);
        let to = cell_of_the_second(&tiling, Target::Float(true));
        pointer(&mut tiling, "pointer.moved", to);
        pointer(&mut tiling, "pointer.released", to);
        assert_eq!(tiling.wm.floats("s1"), Some(!floats));
    }
}

/// What the strip marks while a tile is in the hand is the place that the
/// tile has after the button goes up.
#[test]
fn the_place_where_a_tile_lands_is_marked() {
    for (name, x) in [("same", 1000.0), ("left", 1600.0), ("right", 2400.0)] {
        let (mut tiling, methods) = with_two_tiles(&format!("strip-lands-{name}"));
        second_screen(&mut tiling, Some("s2"));
        carried(&mut tiling, [x, 400.0]);
        let updates = sent(&methods, "update").into_iter();
        let mut marks = updates.filter(|u| u["id"] == "tiling-strip-slot");
        let mark = marks.next_back().expect("a mark")["props"].clone();
        assert_eq!(mark["opacity"], 1.0, "{name}");
        pointer(&mut tiling, "pointer.released", [x, 400.0]);
        let places = tiling.wm.arrange();
        let place = places.iter().find(|p| p.id == "s1").expect("s1");
        let origin = if name == "same" {
            [100, 50]
        } else {
            [1380, 50]
        };
        let at = place.at.unwrap();
        let near = json!([at[0] - origin[0], at[1] - origin[1]]);
        let sides = |v: &Value| [v[0].as_f64(), v[1].as_f64()];
        let matrix = &mark["transform"]["matrix"];
        assert_eq!(
            sides(&json!([matrix[12], matrix[13]])),
            sides(&near),
            "{name}"
        );
        assert_eq!(
            sides(&mark["size"]),
            place.size.unwrap().map(|side| Some(f64::from(side)))
        );
    }
}

#[test]
fn a_tile_over_its_own_place_marks_nothing() {
    let (mut tiling, methods) = with_two_tiles("strip-own-place");
    carried(&mut tiling, [300.0, 400.0]);
    let updates = sent(&methods, "update").into_iter();
    let shown = updates.filter(|u| u["id"] == "tiling-strip-slot" && u["props"]["opacity"] == 1.0);
    assert_eq!(shown.count(), 0);
}

/// Letters between two pixels are drawn soft, each number in another way.
#[test]
fn the_words_of_the_cells_start_on_a_whole_pixel() {
    let (_, cells) = cells(AT, &TAGS, Some(false), Language::En);
    for cell in cells {
        let moved = serde_json::to_value(cell.centre(9.3)).unwrap();
        let x = &moved["update"]["props"]["transform"]["matrix"][12];
        assert_eq!(x.as_f64().map(f64::fract), Some(0.0), "{moved}");
    }
}

/// The window below moves up and its close button comes under the pointer:
/// the second press of a double click closes no second window.
#[test]
fn a_double_click_on_a_close_button_closes_one_window() {
    let (mut tiling, methods) = with_two_tiles("strip-close-twice");
    let press = |tiling: &mut Tiling, id: &str| {
        let event = json!({"event": "pointer.pressed", "node": format!("txd-{id}"), "button": 272,
            "position": [500.0, 60.0], "local": [5.0, 5.0], "output": "X"});
        tiling
            .event(serde_json::from_value(event).unwrap())
            .unwrap();
        let closed = sent(&methods, "close").into_iter();
        closed.map(|c| c["surface"].clone()).collect::<Vec<_>>()
    };
    assert_eq!(press(&mut tiling, "s1"), ["s1"]);
    assert_eq!(
        press(&mut tiling, "s0"),
        ["s1"],
        "too soon for another window"
    );
    let (_, at) = tiling.closed.as_mut().expect("the last close");
    *at -= crate::closer::AGAIN;
    assert_eq!(press(&mut tiling, "s0"), ["s1", "s0"]);
}

/// The press on the clear area of the second screen named its place there,
/// and the window at the same place of the first one took the keyboard.
#[test]
fn a_press_beside_a_panel_of_the_second_screen_stays_there() {
    for panel in [
        "tiling-settings-scrim",
        "tiling-keys-scrim",
        "picker-scrim-Y-77",
    ] {
        let (mut tiling, _methods) = with_two_tiles(&format!("strip-second-{panel}"));
        second_screen(&mut tiling, Some("s2"));
        for slot in tiling.wm.arrange() {
            tiling.wm.set_size(&slot.id, slot.size.expect("a tile"));
        }
        tiling.relayout().unwrap();
        match panel {
            "tiling-settings-scrim" => tiling.toggle_card().unwrap(),
            "tiling-keys-scrim" => tiling.toggle_keys().unwrap(),
            _ => {}
        }
        let event = json!({"event": "pointer.pressed", "node": panel, "button": 272,
            "position": [300.0, 400.0], "local": [300.0, 400.0]});
        tiling
            .event(serde_json::from_value(event).unwrap())
            .unwrap();
        assert_eq!(tiling.focus.surface.as_deref(), Some("s2"), "{panel}");
    }
}

/// A menu is left by a press on the screen of another look, too.
#[test]
fn a_press_on_a_screen_that_is_not_of_tiling_focuses_no_window_of_it() {
    let (mut tiling, _methods) = with_two_tiles("strip-foreign");
    for slot in tiling.wm.arrange() {
        tiling.wm.set_size(&slot.id, slot.size.expect("a tile"));
    }
    tiling.wm.focus("s0");
    tiling.relayout().unwrap();
    let event = json!({"event": "pointer.pressed", "node": "picker-scrim-Z-77",
        "button": 272, "position": [300.0, 400.0], "local": [300.0, 400.0]});
    tiling
        .event(serde_json::from_value(event).unwrap())
        .unwrap();
    assert_eq!(tiling.wm.focused(), Some("s0"));
}

/// A click beside a panel or a list closes it and is a click into the
/// window that it hits: what the person types next goes there.
#[test]
fn a_press_beside_an_open_panel_gives_the_window_under_it_the_keyboard() {
    for panel in [
        "tiling-settings-scrim",
        "tiling-keys-scrim",
        "picker-scrim-X-77",
    ] {
        let (mut tiling, _methods) = with_two_tiles(&format!("strip-beside-{panel}"));
        for slot in tiling.wm.arrange() {
            tiling.wm.set_size(&slot.id, slot.size.expect("a tile"));
        }
        tiling.wm.focus("s0");
        tiling.focus.take();
        tiling.relayout().unwrap();
        assert_eq!(tiling.window_at([300.0, 400.0]).as_deref(), Some("s1"));
        match panel {
            "tiling-settings-scrim" => tiling.toggle_card().unwrap(),
            "tiling-keys-scrim" => tiling.toggle_keys().unwrap(),
            _ => {}
        }
        let event = json!({"event": "pointer.pressed", "node": panel, "button": 272,
            "position": [200.0, 350.0], "local": [200.0, 350.0]});
        tiling
            .event(serde_json::from_value(event).unwrap())
            .unwrap();
        assert!(!tiling.sheet_open(), "{panel}");
        assert_eq!(tiling.focus.surface.as_deref(), Some("s1"), "{panel}");
    }
}
