//! The clock of the animations of a plugin: the monotonic clock, or the
//! stepped time of a recording.
//!
//! `choractl record` steps the scene time of the core by a fixed frame
//! time and calls the method `clock.step` of every plugin that exports
//! it, so that the frames of a recording do not depend on the speed of
//! the renderer. A plugin takes the time of its animations from [`now`],
//! exports [`method`] and hands the call to [`step`], then draws one
//! frame.

use std::{
    cell::Cell,
    time::{Duration, Instant},
};

use crate::runtime;
use chora_scene::ipc::{ExportMethod, RpcError};

use serde::Deserialize;
use serde_json::{Value, json};

/// The time of day as `date` formats it in the language of the person;
/// empty when `date` fails. AM and PM are written in every language: many
/// have no word for them, and a time of 12 hours is unclear without one.
#[must_use]
pub fn wall(format: &str) -> String {
    let said = std::process::Command::new("date")
        .arg(format!("+{}", format.replace("%p", "\u{1}%H\u{1}")))
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .unwrap_or_default();
    let mut parts = said.split('\u{1}');
    let mut text = parts.next().unwrap_or_default().to_owned();
    while let (Some(hour), Some(rest)) = (parts.next(), parts.next()) {
        text += if hour < "12" { "AM" } else { "PM" };
        text += rest;
    }
    text
}

/// The name of the method that steps the clock.
pub const METHOD: &str = "clock.step";

/// The field of the answer to a step with the parts of the plugin.
pub const PARTS: &str = "parts";

/// The answer of a plugin whose `parts`, clients too, draw what it tells
/// them: the recording steps their clocks after it, so that they have heard
/// it when the frame is taken.
#[must_use]
pub fn stepped(parts: &[&str]) -> Value {
    json!({ PARTS: parts })
}

/// The longest recording: a day.
const MAX_MS: f64 = 86_400_000.0;

/// How long a stepped clock stands without a step. After that the
/// recording counts as gone, for example a `choractl record` that was
/// killed, and the clock runs again. A frame of a full take can take
/// seconds: the HUD host answered its step 3 s late after a switch to
/// dark mode, and the fade of the space then ran out on the wall clock
/// (dm-27).
const STALE: Duration = Duration::from_secs(10);

/// As `STALE` for a step that holds the clock (`hold`): a take of several
/// recordings, one after the other. The core keeps its scene clock still
/// for such a take until it is told otherwise, so the clock of a plugin
/// stands as well while the desktops of a new cube start on a busy
/// machine; only a take that is long gone lets it run.
const HELD_STALE: Duration = Duration::from_secs(600);

/// How long a clock stands after a step, for a step that holds it or not.
#[must_use]
pub fn stale(hold: bool) -> Duration {
    if hold { HELD_STALE } else { STALE }
}

/// A stopped clock: its time, when it was stopped on the monotonic
/// clock, and where the recording started, as the time of the plugin
/// then and the time of the recording.
#[derive(Clone, Copy)]
struct Stepped {
    time: Instant,
    since: Instant,
    start: Instant,
    first: f64,
    last: f64,
    stale: Duration,
}

thread_local! {
    /// The stepped time of the thread of the plugin's loop.
    static STEPPED: Cell<Option<Stepped>> = const { Cell::new(None) };
}

/// The time of the animations: of the last step of a recording on this
/// thread, else now.
#[must_use]
pub fn now() -> Instant {
    at(Instant::now())
}

/// When the monotonic clock is at a time of the animations, for the loop
/// of a plugin that waits for it.
#[must_use]
pub fn real(time: Instant) -> Instant {
    Instant::now() + time.saturating_duration_since(now())
}

/// The time of the animations at a time of the monotonic clock. A step
/// older than `STALE`, or `HELD_STALE` if it holds, ends the stepped time.
fn at(real: Instant) -> Instant {
    match STEPPED.get() {
        Some(stepped) if real.saturating_duration_since(stepped.since) < stepped.stale => {
            stepped.time
        }
        Some(_) => {
            STEPPED.set(None);
            real
        }
        None => real,
    }
}

/// A recording holds the clock: its time stands still between two steps.
#[must_use]
pub fn held() -> bool {
    let real = Instant::now();
    at(real) != real
}

/// The time that passed since `earlier` on the clock of the animations.
#[must_use]
pub fn since(earlier: Instant) -> Duration {
    now().saturating_duration_since(earlier)
}

/// Stops the clock at `ms` of a recording, or lets it run again with
/// `None`. The first step of a recording stops the clock where it is, and
/// the later steps move it on from there, so the time never goes back. A
/// `ms` below the one before starts a new recording, which goes on from the
/// time where the stopped clock stands.
pub fn set(ms: Option<f64>) {
    stand(ms, STALE);
}

/// As [`set`]; the clock stands for `stale` without a further step.
fn stand(ms: Option<f64>, stale: Duration) {
    let Some(ms) = ms else {
        STEPPED.set(None);
        return;
    };
    let (ms, real) = (ms.clamp(0.0, MAX_MS), Instant::now());
    let held = at(real);
    let running = STEPPED.get().filter(|s| held == s.time && ms >= s.last);
    let (start, first) = running.map_or((held, ms), |s| (s.start, s.first));
    STEPPED.set(Some(Stepped {
        time: start + Duration::from_secs_f64((ms - first) / 1000.0),
        since: real,
        start,
        first,
        last: ms,
        stale,
    }));
}

/// The parameters of `clock.step`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    ms: Option<f64>,
    #[serde(default)]
    hold: bool,
}

/// The export of `clock.step`. It is privileged: it stops the animations
/// of the plugin.
#[must_use]
pub fn method() -> ExportMethod {
    runtime::privileged(
        [
            "Shall I stop the animations for a recording?",
            "Soll ich die Animationen für eine Aufnahme anhalten?",
        ],
        runtime::method(
            METHOD,
            "Stops the clock of the animations at MS milliseconds of a recording, so \
         that the next frame shows that time; null lets the clock run again. \
         choractl record calls it for each frame. With `hold` the clock also \
         stands between the recordings of one take.",
            json!({"ms": {"type": ["number", "null"]}, "hold": {"type": "boolean"}}),
            &["ms"],
        ),
    )
}

/// Takes a call of `clock.step`. The plugin then draws one frame of its
/// animations.
///
/// # Errors
///
/// The parameters are wrong.
pub fn step(params: Value) -> Result<Value, RpcError> {
    let Step { ms, hold } = runtime::params(params)?;
    if ms.is_some_and(|ms| !ms.is_finite()) {
        return Err(RpcError::invalid_params("ms is a number"));
    }
    stand(ms, stale(hold));
    Ok(Value::Null)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stepped_clock_moves_only_with_its_steps() {
        let before = Instant::now();
        step(json!({"ms": 1000.0})).unwrap();
        let first = now();
        assert!(
            first >= before,
            "the first step keeps the time of the plugin"
        );
        std::thread::sleep(Duration::from_millis(5));
        assert_eq!(now(), first);
        step(json!({"ms": 1000.0 + 1000.0 / 30.0})).unwrap();
        let frame = now().duration_since(first).as_secs_f64();
        assert!((frame - 1.0 / 30.0).abs() < 1e-6, "{frame}");
        assert!(step(json!({"ms": "soon"})).is_err());
        step(json!({"ms": null})).unwrap();
        let running = now();
        std::thread::sleep(Duration::from_millis(5));
        assert!(now() > running);
    }

    #[test]
    fn a_stepped_clock_runs_again_when_no_step_comes() {
        step(json!({"ms": 0.0})).unwrap();
        let stopped = now();
        let soon = Instant::now() + Duration::from_millis(500);
        assert_eq!(at(soon), stopped, "between the steps of a slow frame");
        let late = Instant::now() + Duration::from_secs(11);
        assert_eq!(at(late), late, "the recording died: the clock runs");
        assert_eq!(
            at(late + Duration::from_secs(1)),
            late + Duration::from_secs(1)
        );
        set(None);
    }

    /// The four desktops of a new cube started for 11 s on a busy machine: the clock ran on
    /// and the cube stood in place in one frame, half way through its flight.
    #[test]
    fn a_held_clock_stands_while_the_desktops_of_a_cube_start() {
        step(json!({"ms": 0.0, "hold": true})).unwrap();
        let stopped = now();
        let busy = Instant::now() + Duration::from_secs(60);
        assert_eq!(at(busy), stopped, "the take goes on after a minute");
        let gone = Instant::now() + Duration::from_secs(601);
        assert_eq!(at(gone), gone, "the take is gone: the clock runs");
        set(None);
    }

    #[test]
    fn a_stepped_clock_stands_through_a_frame_that_takes_seconds() {
        step(json!({"ms": 0.0})).unwrap();
        let stopped = now();
        let slow = Instant::now() + Duration::from_secs(4);
        assert_eq!(
            at(slow),
            stopped,
            "a slow plugin answers its step after 3 s"
        );
        set(None);
    }

    /// dj1-2 (take): the clock stands between two recordings, so that an animation of 700 ms
    /// that a segment of the take left after four frames goes on with the next segment: a new
    /// recording starts from the time where the stopped clock stands, not from the wall clock
    /// of the second or so that the next segment takes to start (the lift of a pane then ended
    /// in its first segment and the pane jumped to its place).
    #[test]
    fn a_new_recording_goes_on_where_the_stopped_clock_stands() {
        step(json!({"ms": 0.0})).unwrap();
        step(json!({"ms": 1000.0 / 30.0})).unwrap();
        let stopped = now();
        std::thread::sleep(Duration::from_millis(300));
        step(json!({"ms": 0.0})).unwrap();
        let gap = now().saturating_duration_since(stopped);
        set(None);
        assert!(
            gap < Duration::from_millis(5),
            "the next segment starts {gap:?} after where the clock stopped"
        );
    }

    #[test]
    fn a_new_recording_starts_from_the_time_of_the_plugin() {
        step(json!({"ms": 5000.0})).unwrap();
        step(json!({"ms": 5033.0})).unwrap();
        std::thread::sleep(Duration::from_millis(5));
        let before = Instant::now();
        step(json!({"ms": 0.0})).unwrap();
        assert!(now() >= before, "a time that goes down starts anew");
        set(None);
    }
}
