//! The strip of a window in the hand, on the fake core of the kit.

use super::{Language, Target, cells};
use crate::{Tiling, tests::on_fake_core};
use chora_kit::{runtime::Plugin, testing::Log};
use serde_json::{Value, json};

const OUTPUT: [f64; 2] = [1280.0, 800.0];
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
    let (_, cells) = cells(OUTPUT, &tiling.wm.tags_of("X"), floats, Language::En);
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
    let ([x, y, w, h], found) = cells(OUTPUT, &TAGS, Some(false), Language::En);
    let words: Vec<&str> = found.iter().map(|c| c.word.as_str()).collect();
    assert_eq!(words, ["1", "2", "3", "Floating"]);
    assert_eq!(found[3].target, Target::Float(true));
    assert!((x + w / 2.0 - 640.0).abs() < 1.0, "in the middle");
    assert!(y + h < OUTPUT[1], "on the output");
    let last = found[3].place;
    assert!(last[0] + last[2] < x + w, "inside the glass");
}

#[test]
fn a_floating_window_is_offered_the_tiles_and_a_full_one_nothing() {
    let (_, floating) = cells(OUTPUT, &TAGS, Some(true), Language::De);
    assert_eq!(floating[3].word, "Kacheln");
    assert_eq!(floating[3].target, Target::Float(false));
    assert_eq!(cells(OUTPUT, &TAGS, None, Language::En).1.len(), 3);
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
