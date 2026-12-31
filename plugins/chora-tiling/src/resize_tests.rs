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

/// tiling with the tile s1, which has a size and starts to float.
fn let_go(tag: &str, size: [i32; 2]) -> (Tiling, Log) {
    let (mut tiling, methods) = with_a_window(tag, false);
    commit(&mut tiling, size);
    tiling.wm.act(&Own::ToggleFloating);
    tiling.relayout().unwrap();
    asked(&methods);
    (tiling, methods)
}

/// A window that starts to float chooses its size: neither the late size of
/// its tile nor two sizes on the way are a reason to ask it for one.
#[test]
fn a_window_that_starts_to_float_is_asked_for_nothing() {
    let (mut tiling, methods) = let_go("free-sizes", [190, 272]);
    for size in [[372, 272], [120, 90], [200, 100], [210, 110], [200, 100]] {
        commit(&mut tiling, size);
        assert_eq!(asked(&methods), Vec::<Value>::new(), "{size:?}");
    }
}

/// Only the pointer asks in the first resize of a window that kept the size
/// of its tile.
#[test]
fn the_first_resize_asks_for_the_steps_of_the_pointer() {
    let (mut tiling, methods) = let_go("free-by-hand", [372, 272]);
    button(&mut tiling, PressState::Pressed, [380.0, 280.0]);
    pull(&mut tiling, [360.0, 278.0]);
    commit(&mut tiling, [352, 270]);
    assert_eq!(asked(&methods), [json!([352, 270])]);
}

/// A window that grows past the screen by itself is asked to fit.
#[test]
fn a_window_that_grows_past_the_screen_is_asked_to_fit() {
    let (mut tiling, methods) = let_go("free-grows", [372, 272]);
    commit(&mut tiling, [320, 240]);
    commit(&mut tiling, [500, 400]);
    assert_eq!(asked(&methods), [json!([376, 276])]);
}
