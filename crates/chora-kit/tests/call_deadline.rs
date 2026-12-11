//! A peer look that does not answer `methods.call` must not freeze the
//! caller: the call fails within a second and the caller keeps serving.

use std::time::{Duration, Instant};

use chora_kit::cube::{self, Turn};
use chora_kit::testing::FakeCore;

use serde_json::json;

/// The peer sleeps three seconds before it answers `cube.turn`.
fn core_with_slow_peer() -> FakeCore {
    let core = FakeCore::start();
    core.respond(|method, _| {
        (method == "methods.call").then(|| {
            std::thread::sleep(Duration::from_secs(3));
            json!(true)
        })
    });
    core
}

#[test]
fn a_silent_peer_fails_the_call_within_a_second() {
    let core = core_with_slow_peer();
    let mut conn = core.connect("caller");
    let start = Instant::now();
    let by = Turn {
        by: Some(1),
        ..Turn::default()
    };
    let result = cube::turn(&mut conn, "xp", by);
    assert!(result.is_err(), "the call to a silent peer is an error");
    assert!(
        start.elapsed() < Duration::from_secs(1),
        "the caller waited {:?}",
        start.elapsed()
    );
}

/// The late answer is skipped; a later call gets its own answer.
#[test]
fn the_caller_keeps_serving_after_the_deadline() {
    let core = core_with_slow_peer();
    let mut conn = core.connect("caller");
    let start = Instant::now();
    let late = conn.call_method::<serde_json::Value>("xp", "cube.turn", json!({"by": 1}));
    assert!(late.is_err() && start.elapsed() < Duration::from_secs(1));
    let listed: serde_json::Value = conn.call("output.list", serde_json::Value::Null).unwrap();
    assert!(listed.is_array(), "{listed}");
}
