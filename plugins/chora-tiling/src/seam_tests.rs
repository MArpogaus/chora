//! The space between the tiles under the pointer, on the fake core of the
//! kit.

use crate::{Tiling, tests::on_fake_core};
use chora_kit::{runtime::Plugin, testing::Log};
use serde_json::{Value, json};

const NODE: &str = "tse-X";
const GROUP: &str = "tsg-X";

/// tiling with `count` tiles on an output of 400 by 300.
fn with_tiles(tag: &str, count: usize) -> (Tiling, Log) {
    let (mut tiling, methods) = on_fake_core(tag);
    let screen = [0, 0, 400, 300];
    tiling.wm.set_output("X", screen, screen);
    for index in 0..count {
        tiling.wm.add_window(&format!("s{index}"));
    }
    tiling.relayout().unwrap();
    (tiling, methods)
}

fn send(tiling: &mut Tiling, event: Value) {
    let event = serde_json::from_value(event).unwrap();
    tiling.event(event).unwrap();
}

fn pointer(tiling: &mut Tiling, what: &str, position: [f64; 2]) {
    let event = json!({"event": what, "node": NODE, "button": 272, "position": position,
        "local": position, "output": "X"});
    send(tiling, event);
}

/// The commands of the transactions since the last call.
fn commands(methods: &Log) -> Vec<Value> {
    let calls = std::mem::take(&mut *methods.lock().unwrap());
    let sent = (calls.iter()).filter_map(|c| c.strip_prefix("scene.apply "));
    sent.map(|c| serde_json::from_str::<Value>(c).unwrap())
        .flat_map(|c| c["commands"].as_array().cloned().unwrap_or_default())
        .collect()
}

fn share(tiling: &Tiling) -> f64 {
    let [x, _, w, _] = tiling.wm.seams()[0].1.expect("a seam");
    (f64::from(x) + f64::from(w) / 2.0) / 400.0
}

#[test]
fn two_tiles_have_a_seam_and_one_has_none() {
    let (mut tiling, methods) = with_tiles("seam-count", 1);
    let made = |commands: &[Value]| commands.iter().any(|c| c["create"]["id"] == GROUP);
    assert!(!made(&commands(&methods)));
    tiling.wm.add_window("s9");
    tiling.relayout().unwrap();
    assert!(made(&commands(&methods)));
    tiling.wm.remove_window("s9");
    tiling.relayout().unwrap();
    let hidden = |c: &Value| c["update"]["id"] == GROUP && c["update"]["props"]["visible"] == false;
    assert!(commands(&methods).iter().any(hidden));
}

#[test]
fn a_drag_brings_the_seam_to_the_pointer() {
    let (mut tiling, _methods) = with_tiles("seam-drag", 2);
    let before = share(&tiling);
    pointer(&mut tiling, "pointer.moved", [300.0, 150.0]);
    assert!((share(&tiling) - before).abs() < 1e-9, "no button is down");
    pointer(&mut tiling, "pointer.pressed", [202.0, 150.0]);
    pointer(&mut tiling, "pointer.moved", [262.0, 150.0]);
    pointer(&mut tiling, "pointer.released", [282.0, 150.0]);
    assert!((share(&tiling) - before - 0.2).abs() < 0.01);
    pointer(&mut tiling, "pointer.moved", [100.0, 150.0]);
    assert!(
        (share(&tiling) - before - 0.2).abs() < 0.01,
        "it was let go"
    );
}

/// A client that has not answered its last size gets no other one until it
/// does, and then the newest.
#[test]
fn a_slow_client_gets_no_queue_of_sizes() {
    let (mut tiling, methods) = with_tiles("seam-slow", 2);
    let sizes: Vec<(String, [i32; 2])> = (tiling.sent.iter())
        .map(|(id, p)| (id.clone(), p.size.unwrap()))
        .collect();
    for (id, size) in sizes {
        tiling.wm.set_size(&id, size);
    }
    tiling.relayout().unwrap();
    commands(&methods);
    let asked = |methods: &Log| {
        let sent = commands(methods);
        sent.iter().filter(|c| c.get("configure").is_some()).count()
    };
    pointer(&mut tiling, "pointer.pressed", [200.0, 150.0]);
    pointer(&mut tiling, "pointer.moved", [220.0, 150.0]);
    assert_eq!(asked(&methods), 2, "both tiles");
    pointer(&mut tiling, "pointer.moved", [240.0, 150.0]);
    pointer(&mut tiling, "pointer.moved", [260.0, 150.0]);
    assert_eq!(asked(&methods), 0, "both still owe an answer");
}

/// The pill shows under the pointer only.
#[test]
fn the_pill_shows_under_the_pointer() {
    let (mut tiling, methods) = with_tiles("seam-pill", 2);
    commands(&methods);
    let shows = |methods: &Log| {
        let sent = commands(methods);
        let pill = sent.iter().find(|c| c["update"]["id"] == "tsm-X").cloned();
        pill.map(|c| c["update"]["props"]["visible"].clone())
    };
    pointer(&mut tiling, "pointer.entered", [200.0, 150.0]);
    assert_eq!(shows(&methods), Some(json!(true)));
    send(&mut tiling, json!({"event": "pointer.left", "node": NODE}));
    assert_eq!(shows(&methods), Some(json!(false)));
}

/// A restart finds the node that stands and makes no second one.
/// The cable goes while the pointer rests between two tiles: the core
/// tells that it left after tiling removed the seam.
#[test]
fn a_seam_of_a_screen_that_went_hears_nothing() {
    let (mut tiling, methods) = with_tiles("seam-gone", 2);
    pointer(&mut tiling, "pointer.entered", [200.0, 150.0]);
    let other = [400, 0, 400, 300];
    tiling.wm.set_output("Y", other, other);
    send(&mut tiling, json!({"event": "output.removed", "name": "X"}));
    commands(&methods);
    send(&mut tiling, json!({"event": "pointer.left", "node": NODE}));
    assert_eq!(commands(&methods), Vec::<Value>::new());
}

#[test]
fn a_restart_keeps_the_seam() {
    let (mut tiling, methods) = with_tiles("seam-restart", 0);
    tiling.restore(&[json!({"id": GROUP, "kind": "group"})]);
    tiling.wm.add_window("s1");
    tiling.wm.add_window("s2");
    commands(&methods);
    tiling.relayout().unwrap();
    let sent = commands(&methods);
    assert!(sent.iter().all(|c| c["create"]["id"] != GROUP));
    let shown = |c: &Value| c["update"]["id"] == GROUP && c["update"]["props"]["visible"] == true;
    assert!(sent.iter().any(shown));
}
