//! The mouse resize of a floating window on the fake core of the kit.

use crate::{Tiling, config::Own, tests::on_fake_core};
use chora_kit::{runtime::Plugin, testing::Log};
use chora_scene::{Event, ipc::PressState};
use serde_json::{Value, json};

const BINDING: &str = "Super+BTN_RIGHT";

/// tiling with the window s1 of 200 by 100 in the middle of an output of 400
/// by 300, so at 100, 100.
fn with_a_window(tag: &str, floats: bool) -> (Tiling, Log) {
    let (mut tiling, methods) = on_fake_core(tag);
    let screen = [0, 0, 400, 300];
    tiling.wm.set_output("X", screen, screen);
    tiling.wm.add_window("s1");
    if floats {
        tiling.wm.act(&Own::ToggleFloating);
    }
    tiling.wm.set_size("s1", [200, 100]);
    tiling.relayout().unwrap();
    methods.lock().unwrap().clear();
    (tiling, methods)
}

fn button(tiling: &mut Tiling, state: PressState, position: [f64; 2]) {
    let event = Event::InputButton {
        binding: BINDING.into(),
        state,
        position,
        output: "X".into(),
        local: position,
        surface: None,
        grab: None,
        injected: false,
    };
    tiling.event(event).unwrap();
}

fn pull(tiling: &mut Tiling, position: [f64; 2]) {
    let event = Event::InputMoved {
        binding: BINDING.into(),
        position,
        output: "X".into(),
        local: position,
        injected: false,
    };
    tiling.event(event).unwrap();
}

fn commit(tiling: &mut Tiling, size: [i32; 2]) {
    let event = json!({"event": "surface.changed", "surface": "s1", "size": size});
    tiling
        .event(serde_json::from_value(event).unwrap())
        .unwrap();
}

/// The sizes that the client was asked for since the last call.
fn asked(methods: &Log) -> Vec<Value> {
    let calls = std::mem::take(&mut *methods.lock().unwrap());
    let commands = (calls.iter()).filter_map(|c| c.strip_prefix("scene.apply "));
    let commands = commands.map(|c| serde_json::from_str::<Value>(c).unwrap());
    commands
        .flat_map(|c| c["commands"].as_array().cloned().unwrap_or_default())
        .filter_map(|c| c.get("configure").map(|c| c["size"].clone()))
        .filter(|size| !size.is_null())
        .collect()
}

fn place(tiling: &Tiling) -> [i32; 2] {
    tiling.sent["s1"].at.expect("s1 shows")
}

#[test]
fn the_corner_next_to_the_pointer_follows_it() {
    let (mut tiling, methods) = with_a_window("resize-corner", true);
    assert_eq!(place(&tiling), [100, 100]);
    button(&mut tiling, PressState::Pressed, [280.0, 190.0]);
    pull(&mut tiling, [300.0, 210.0]);
    pull(&mut tiling, [300.0, 210.0]);
    assert_eq!(asked(&methods), [json!([220, 120])], "one per size");
    commit(&mut tiling, [220, 120]);
    assert_eq!(place(&tiling), [100, 100], "the left top corner stays");
}

/// The client is a terminal: it commits less than it was asked for.
#[test]
fn the_corner_across_from_the_pointer_stays() {
    let (mut tiling, methods) = with_a_window("resize-across", true);
    button(&mut tiling, PressState::Pressed, [110.0, 110.0]);
    pull(&mut tiling, [90.0, 90.0]);
    assert_eq!(asked(&methods), [json!([220, 120])]);
    commit(&mut tiling, [215, 110]);
    assert_eq!(place(&tiling), [85, 90], "it ends at 300, 200 as before");
    button(&mut tiling, PressState::Released, [80.0, 90.0]);
    assert_eq!(asked(&methods), [json!([230, 120])], "the last size");
    commit(&mut tiling, [225, 110]);
    assert_eq!(place(&tiling), [75, 90]);
    pull(&mut tiling, [10.0, 10.0]);
    assert!(asked(&methods).is_empty(), "the button is up");
}

#[test]
fn a_resize_stops_at_the_work_area_and_at_a_smallest_size() {
    let (mut tiling, methods) = with_a_window("resize-area", true);
    button(&mut tiling, PressState::Pressed, [280.0, 190.0]);
    pull(&mut tiling, [900.0, 900.0]);
    pull(&mut tiling, [-900.0, -900.0]);
    assert_eq!(asked(&methods), [json!([300, 200]), json!([64, 48])]);
}

#[test]
fn a_window_that_tiles_or_is_maximized_keeps_its_size() {
    for (tag, floats) in [("resize-tile", false), ("resize-max", true)] {
        let (mut tiling, methods) = with_a_window(tag, floats);
        if floats {
            tiling.wm.act(&Own::ToggleMaximized);
            tiling.relayout().unwrap();
            methods.lock().unwrap().clear();
        }
        button(&mut tiling, PressState::Pressed, [280.0, 190.0]);
        asked(&methods);
        pull(&mut tiling, [300.0, 210.0]);
        assert!(asked(&methods).is_empty(), "{tag}");
    }
}

/// Whether the client was asked for its own size since the last call.
fn may_choose(methods: &Log) -> bool {
    methods
        .lock()
        .unwrap()
        .iter()
        .any(|c| c.contains("configure"))
}

/// A window that a person took out of the tiles, chose nearly the screen
/// and was asked for less: 320 by 240 of 400 by 300.
fn made_smaller(tag: &str) -> (Tiling, Log) {
    let (mut tiling, methods) = with_a_window(tag, false);
    commit(&mut tiling, [372, 272]);
    tiling.wm.act(&Own::ToggleFloating);
    tiling.relayout().unwrap();
    asked(&methods);
    commit(&mut tiling, [360, 290]);
    assert_eq!(asked(&methods), [json!([320, 240])]);
    (tiling, methods)
}

/// Each size that it had was asked for again: with two of them on the way
/// the window went back and forth between them for good.
#[test]
fn a_window_that_was_asked_for_less_is_asked_once() {
    let (mut tiling, methods) = made_smaller("less-once");
    for size in [[360, 288], [320, 240], [200, 100], [210, 110], [320, 240]] {
        commit(&mut tiling, size);
        assert!(!may_choose(&methods), "{size:?}: it has what it wants");
    }
    tiling.wm.act(&Own::ToggleOnTop);
    tiling.relayout().unwrap();
    assert!(
        asked(&methods)
            .iter()
            .all(|size| *size == json!([320, 240]))
    );
    assert_eq!(
        tiling.sent["s1"].size,
        Some([320, 240]),
        "nor its own again"
    );
}

/// A program with a larger smallest size was cut at the right and at the
/// bottom, and went back at each step of a resize.
#[test]
fn a_window_that_refuses_to_be_smaller_shows_whole() {
    let (mut tiling, methods) = made_smaller("less-refused");
    let frame = |tiling: &Tiling| tiling.wm.arrange()[0].frame;
    assert_eq!(frame(&tiling), [360, 276], "it did not answer yet");
    commit(&mut tiling, [350, 260]);
    assert_eq!((frame(&tiling), asked(&methods)), ([350, 260], Vec::new()));
    button(&mut tiling, PressState::Pressed, [360.0, 270.0]);
    pull(&mut tiling, [370.0, 280.0]);
    assert_eq!(asked(&methods), [json!([360, 270])]);
    commit(&mut tiling, [360, 270]);
    assert_eq!((frame(&tiling), asked(&methods)), ([360, 270], Vec::new()));
}

/// The size of a step is an old one when it comes: only the pointer asks.
#[test]
fn a_resize_past_the_room_of_the_tiles_does_not_go_back() {
    let (mut tiling, methods) = made_smaller("less-large");
    commit(&mut tiling, [320, 240]);
    button(&mut tiling, PressState::Pressed, [350.0, 260.0]);
    pull(&mut tiling, [398.0, 298.0]);
    assert_eq!(asked(&methods).len(), 1);
    for size in [[340, 250], [380, 280], [388, 288]] {
        commit(&mut tiling, size);
        assert_eq!(asked(&methods), Vec::<Value>::new(), "{size:?}");
    }
}

/// tiling with the tile s1 of 372 by 272 that a person lets float.
fn let_go(tag: &str, size: [i32; 2]) -> (Tiling, Log) {
    let (mut tiling, methods) = with_a_window(tag, false);
    commit(&mut tiling, size);
    tiling.wm.act(&Own::ToggleFloating);
    tiling.relayout().unwrap();
    asked(&methods);
    (tiling, methods)
}

/// The size of its cell came late and passed for the choice of the window,
/// which ended at four fifths of the screen in the place of its small size.
#[test]
fn a_late_size_of_the_tile_is_no_choice() {
    let (mut tiling, methods) = let_go("less-late", [190, 272]);
    for size in [[372, 272], [120, 90]] {
        commit(&mut tiling, size);
        assert_eq!(asked(&methods), Vec::<Value>::new(), "{size:?}");
    }
}

/// A window that kept the size of its cell was made lower in the middle of
/// the first resize.
#[test]
fn the_first_resize_of_a_window_is_no_choice() {
    let (mut tiling, methods) = let_go("less-by-hand", [372, 272]);
    button(&mut tiling, PressState::Pressed, [380.0, 280.0]);
    pull(&mut tiling, [360.0, 278.0]);
    commit(&mut tiling, [352, 270]);
    assert_eq!(asked(&methods).len(), 1, "the step of the pointer");
}

/// It stayed cut at the size of the screen.
#[test]
fn a_window_that_grows_past_the_screen_is_asked_to_fit() {
    let (mut tiling, methods) = made_smaller("less-grows");
    commit(&mut tiling, [320, 240]);
    commit(&mut tiling, [500, 400]);
    assert_eq!(asked(&methods), [json!([376, 276])]);
}
