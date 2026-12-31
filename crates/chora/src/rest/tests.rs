//! Tests of the rest of the core on the headless backend, with its frame
//! clock in real time.

use super::{Pace, ROUNDS, Round, Screen};
use crate::{
    backend::headless::run_clock,
    testing::{Client, Core, wayland::Wayland},
};

use serde_json::{Value, json};
use std::time::{Duration, Instant};

const BEAT: Duration = crate::hang::BEAT_EVERY;

fn ms(ms: u64) -> Duration {
    Duration::from_millis(ms)
}

/// Runs the event loop for a time as the core does.
fn run(core: &mut Core, time: Duration) {
    let end = Instant::now() + time;
    while let Some(left) = end.checked_duration_since(Instant::now()) {
        let wait = Some(left.min(BEAT));
        (core.event_loop.dispatch(wait, &mut core.state)).expect("the event loop runs");
        core.state.after_events();
    }
}

/// Runs the event loop until the screen rests: each run ends with a wake.
fn settle(core: &mut Core) {
    while !(Screen::Headless.pace(&mut core.state)).is_some_and(|pace| pace.rests()) {
        (core.event_loop.dispatch(Some(BEAT), &mut core.state)).expect("the event loop runs");
        core.state.after_events();
    }
}

/// A core with one output, its frame clock and a time that runs, with a
/// square, after a rest.
fn resting() -> (Core, Client) {
    let mut core = Core::with_renderer();
    core.state.time = crate::time::Time::default();
    let mut wm = core.named("wm");
    wm.ok(&mut core, "output.add", json!({"spec": "320x200"}));
    let square = json!({"commands": [{"create": {"id": "square", "kind": "rect",
        "parent": "root", "props": {"size": [20, 20], "color": [1, 0, 0, 1]}}}]});
    wm.ok(&mut core, "scene.apply", square);
    run_clock(&mut core.state);
    run(&mut core, ms(400));
    settle(&mut core);
    (core, wm)
}

fn animate(props: &Value, duration: u32) -> Value {
    json!({"commands": [{"animate": {"id": "square", "duration": duration, "props": props}}]})
}

fn rounds(core: &Core) -> u64 {
    core.state.assets.stats.frames
}

fn drawn(core: &Core) -> u64 {
    core.state.assets.stats.damaged_frames
}

/// The rounds in a time.
fn rounds_in(core: &mut Core, time: Duration) -> u64 {
    let before = rounds(core);
    run(core, time);
    rounds(core) - before
}

#[test]
fn a_scene_at_rest_has_a_few_rounds_a_second() {
    let (mut core, _wm) = resting();
    let rounds = rounds_in(&mut core, ms(3000));
    assert!(
        (3..15).contains(&rounds),
        "{rounds} rounds in three seconds"
    );
}

#[test]
fn a_core_that_must_not_sleep_has_a_round_for_each_frame() {
    let (mut core, _wm) = resting();
    core.state.rest.never = true;
    let rounds = rounds_in(&mut core, ms(1000 + 600));
    assert!(rounds > 25, "{rounds} rounds");
}

#[test]
fn a_change_after_a_rest_is_in_the_next_round() {
    let (mut core, mut wm) = resting();
    for x in 1..4 {
        run(&mut core, ms(130));
        settle(&mut core);
        let before = drawn(&core);
        let moved = json!({"commands": [{"update": {"id": "square",
            "props": {"transform": {"translate": [x * 10, 0]}}}}]});
        wm.ok(&mut core, "scene.apply", moved);
        run(&mut core, ms(20));
        assert_eq!(drawn(&core) - before, 1, "a frame with the new place");
    }
}

#[test]
fn a_commit_after_a_rest_is_in_the_next_round() {
    let (mut core, mut wm) = resting();
    let mut wayland = Wayland::connect(&mut core);
    let window = wayland.toplevel(&mut core, "window");
    wayland.attach(&mut core, &window, (50, 40));
    let shown = json!({"commands": [{"attach": {"surface": "s1", "parent": "root"}}]});
    wm.ok(&mut core, "scene.apply", shown);
    run(&mut core, ms(300));
    settle(&mut core);
    let before = drawn(&core);
    let red = (
        wayland_client::protocol::wl_shm::Format::Argb8888,
        0xffff_0000,
    );
    wayland.attach_filled(&mut core, &window, (50, 40), red);
    run(&mut core, ms(20));
    assert_eq!(drawn(&core) - before, 1);
}

/// The clock of a minute of chora-mc runs all the time beside it, and no
/// turn of the loop comes for a while before the animation.
#[test]
fn an_animation_after_a_rest_starts_at_its_start() {
    let (mut core, mut wm) = resting();
    let clock = json!({"commands": [{"create": {"id": "clock", "kind": "group", "parent": "root"}},
        {"animate": {"id": "clock", "duration": 60_000, "props": {}}}]});
    wm.ok(&mut core, "scene.apply", clock);
    run(&mut core, ms(400));
    settle(&mut core);
    std::thread::sleep(ms(300));
    let across = json!({"transform": {"translate": [2000, 0]}});
    wm.ok(&mut core, "scene.apply", animate(&across, 2000));
    let place = core.state.scene.node("square").expect("the square");
    let (x, _) = place.props.transform.translation_2d();
    assert!(x < 50.0, "{x} ms of the animation are lost");
}

/// The first half second of the animation moves the square by less than a
/// pixel.
#[test]
fn an_animation_that_starts_slowly_goes_on() {
    let (mut core, mut wm) = resting();
    let mut slow = animate(&json!({"opacity": 0.999}), 3000);
    slow["commands"][0]["animate"]["easing"] = json!("ease_in");
    wm.ok(&mut core, "scene.apply", slow);
    let rounds = rounds_in(&mut core, ms(600));
    assert!(rounds > 15, "{rounds} rounds");
}

#[test]
fn an_animation_that_changes_nothing_ends_in_time_and_draws_nothing() {
    let (mut core, mut wm) = resting();
    wm.ok(
        &mut core,
        "events.subscribe",
        json!({"events": ["animation.done"]}),
    );
    let start = Instant::now();
    wm.ok(&mut core, "scene.apply", animate(&json!({}), 700));
    let before = rounds(&core);
    while core.state.scene.animating() {
        let wait = Some(BEAT);
        (core.event_loop.dispatch(wait, &mut core.state)).expect("the event loop runs");
        core.state.after_events();
    }
    let took = start.elapsed();
    assert!(
        (ms(670)..ms(900)).contains(&took),
        "it ended after {took:?}"
    );
    let rounds = rounds(&core) - before;
    assert!(rounds < 10, "{rounds} rounds");
    assert_eq!(wm.events_now(&mut core).len(), 1, "the client hears it");
}

/// A recording holds the clock of the scene, so the end of the animation
/// never comes, also with next to nothing left.
#[test]
fn an_animation_under_a_held_clock_wakes_nothing() {
    let (mut core, mut wm) = resting();
    let mut admin = core.admin();
    admin.ok(&mut core, "record.hold", json!({"on": true}));
    wm.ok(&mut core, "scene.apply", animate(&json!({}), 1000));
    core.state.animate_by(1000.0 - 1e-9);
    assert!(core.state.scene.animating());
    let rounds = rounds_in(&mut core, ms(1000));
    assert!(rounds < 10, "{rounds} rounds");
    std::thread::sleep(ms(200));
    admin.ok(&mut core, "record.hold", json!({"on": false}));
    run(&mut core, ms(100));
    assert!(!core.state.scene.animating(), "it ends when the clock runs");
}

/// What is left of the only animation, in milliseconds.
fn left(core: &Core) -> f64 {
    core.state.scene.next_end().expect("the animation runs")
}

/// The time of a rest before the hold passes, and the time of the hold does
/// not.
#[test]
fn a_hold_after_a_rest_takes_the_animation_as_it_is() {
    let (mut core, mut wm) = resting();
    let mut admin = core.admin();
    wm.ok(&mut core, "scene.apply", animate(&json!({}), 60_000));
    settle(&mut core);
    std::thread::sleep(ms(400));
    admin.ok(&mut core, "record.hold", json!({"on": true}));
    let held = left(&core);
    assert!(held < 59_650.0, "{held} ms left, the rest is lost");
    std::thread::sleep(ms(400));
    admin.ok(&mut core, "record.hold", json!({"on": false}));
    run(&mut core, ms(50));
    let after = left(&core);
    assert!(held - after < 300.0, "{after} ms left, the hold counts");
}

/// The nodes of a client that reads nothing go at the write of an event,
/// after the rounds of that turn.
#[test]
fn the_nodes_of_a_client_that_went_leave_the_screen_at_once() {
    let (mut core, _wm) = resting();
    let mut panel = core.named("panel");
    let bar = json!({"commands": [{"create": {"id": "bar", "kind": "rect", "parent": "root",
        "props": {"size": [90, 20], "color": [0, 1, 0, 1]}}}]});
    panel.ok(&mut core, "scene.apply", bar);
    run(&mut core, ms(300));
    settle(&mut core);
    let before = drawn(&core);
    core.state.clocked(Screen::Headless);
    core.state.overflow_output("panel");
    core.state.after_events();
    assert!(core.state.scene.node("bar").is_none(), "its nodes went");
    let start = Instant::now();
    (core.event_loop.dispatch(Some(BEAT), &mut core.state)).expect("the event loop runs");
    core.state.after_events();
    assert!(start.elapsed() < BEAT / 2, "the loop wakes at once");
    run(&mut core, ms(40));
    assert_eq!(drawn(&core) - before, 1, "and the screen shows it");
}

#[test]
fn a_hidden_window_gets_its_frame_callback_during_a_rest() {
    let (mut core, _wm) = resting();
    let mut wayland = Wayland::connect(&mut core);
    let window = wayland.toplevel(&mut core, "window");
    wayland.attach(&mut core, &window, (50, 40));
    wayland.frame(&mut core, &window);
    run(&mut core, ms(300));
    let before = wayland.configures(&window).frames;
    wayland.frame(&mut core, &window);
    run(&mut core, ms(1500));
    wayland.roundtrip(&mut core);
    assert!(wayland.configures(&window).frames > before);
}

#[test]
fn a_round_that_fails_does_not_bring_a_rest() {
    let now = Instant::now();
    let mut pace = Pace::default();
    for _ in 0..10 {
        assert!(pace.ends(Round::Failed, false, now), "it tries again");
    }
    for left in (0..ROUNDS).rev() {
        assert_eq!(pace.ends(Round::Quiet, false, now), left > 0);
    }
    assert!(pace.ends(Round::Quiet, true, now), "an animation runs");
    assert!(pace.ends(Round::Drew, false, now));
    assert!(!pace.ends(Round::Sent, false, now), "the vblank goes on");
}
