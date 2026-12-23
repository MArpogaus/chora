//! The time that a recording holds the scene (`choractl record`).
//!
//! A recording steps the time of the scene by a fixed frame time and
//! calls `clock.step` of every client that exports it. Its frames take
//! longer than their time when the renderer is slow, and with `--hold`
//! the scene stands still between two stretches. The agent hears and
//! speaks on the wall clock, but the window of a question is time that
//! the person in the recording has to answer: it moves on by the time
//! that the recording held back.

use std::time::{Duration, Instant};

/// What a step of a recording tells the agent.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Step {
    /// The time that the wall clock ran ahead of the scene since the step
    /// before.
    pub held: Duration,
    /// When the step came and until when the scene stands there without a
    /// further one; `None` after the end of the recording.
    pub stands: Option<(Instant, Instant)>,
}

impl Step {
    /// The time of the scene at the wall time `now`: the step while the
    /// scene stands at it, else `now`.
    pub fn scene(&self, now: Instant) -> Instant {
        (self.stands.filter(|(_, until)| now < *until)).map_or(now, |(at, _)| at)
    }
}

/// The last step of a recording: its time in ms, when it came, and whether
/// it holds the scene for the next stretch of a take (`--hold`). Once it is
/// stale the recording counts as gone and the
/// time between counts as the person's, as the clocks of the plugins run
/// again then (`chora_kit::clock::stale`).
#[derive(Default)]
pub struct SceneClock {
    last: Option<(f64, Instant, bool)>,
}

impl SceneClock {
    /// Takes a step at `ms` of the scene, or the end of a recording with
    /// `None`, at `now`. The time held is zero for a first step, a step
    /// back (a new recording) outside of a held take, and a step after the
    /// one before is stale; at the end it is all the time since the step
    /// before.
    pub fn step(&mut self, ms: Option<f64>, hold: bool, now: Instant) -> Step {
        let ms = ms.filter(|ms| ms.is_finite());
        let stale = chora_kit::clock::stale(hold);
        let before = std::mem::replace(&mut self.last, ms.map(|ms| (ms, now, hold)));
        Step {
            held: before.map_or(Duration::ZERO, |before| held(before, ms, now)),
            stands: ms.map(|_| (now, now + stale)),
        }
    }
}

/// The time that a recording held the scene from its step `last` to `now`,
/// where the next one is at `ms`, or none as the recording ended. The time
/// of a recording starts at zero: in a held take a step back is the next
/// stretch, which goes on where the scene stands.
fn held((last, then, hold): (f64, Instant, bool), ms: Option<f64>, now: Instant) -> Duration {
    let wall = now.saturating_duration_since(then);
    let ms = ms.unwrap_or(last);
    let back = ms < last;
    if (back && !hold) || wall >= chora_kit::clock::stale(hold) {
        return Duration::ZERO;
    }
    let from = if back { 0.0 } else { last };
    wall.saturating_sub(Duration::from_secs_f64((ms - from).max(0.0) / 1000.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f64 = 1000.0 / 30.0;

    #[test]
    fn a_slow_frame_holds_the_scene_by_what_it_took_over_its_time() {
        let mut clock = SceneClock::default();
        let start = Instant::now();
        assert_eq!(clock.step(Some(0.0), false, start).held, Duration::ZERO);
        let late = start + Duration::from_millis(500);
        let held = clock.step(Some(FRAME), false, late).held;
        let want =
            Duration::from_millis(500).saturating_sub(Duration::from_secs_f64(FRAME / 1000.0));
        assert!(held.abs_diff(want) < Duration::from_micros(1), "{held:?}");
        let fast = late + Duration::from_millis(10);
        assert_eq!(
            clock.step(Some(2.0 * FRAME), false, fast).held,
            Duration::ZERO
        );
    }

    #[test]
    fn a_held_stretch_counts_until_it_is_stale() {
        let mut clock = SceneClock::default();
        let start = Instant::now();
        clock.step(Some(1000.0), false, start);
        let between = start + Duration::from_secs(4);
        assert_eq!(
            clock.step(Some(1000.0), false, between).held,
            Duration::from_secs(4)
        );
        let gone = between + chora_kit::clock::stale(false);
        assert_eq!(
            clock.step(Some(1000.0 + FRAME), false, gone).held,
            Duration::ZERO
        );
    }

    #[test]
    fn a_held_take_counts_a_long_pause() {
        let mut clock = SceneClock::default();
        let start = Instant::now();
        clock.step(Some(1000.0), true, start);
        let pause = Duration::from_secs(30);
        assert_eq!(clock.step(Some(1000.0), true, start + pause).held, pause);
    }

    /// The time of each recording starts at zero again, also for the next
    /// stretch of a held take, where the scene goes on: the pause between
    /// ended the question of the demo on 12-23.
    #[test]
    fn the_next_stretch_of_a_held_take_counts_the_pause_before_it() {
        let mut clock = SceneClock::default();
        let start = Instant::now();
        clock.step(Some(5000.0), true, start);
        let pause = Duration::from_secs(30);
        let next = clock.step(Some(FRAME), true, start + pause);
        let want = pause.saturating_sub(Duration::from_secs_f64(FRAME / 1000.0));
        assert_eq!(next.held, want);
    }

    #[test]
    fn an_end_or_a_new_recording_holds_nothing() {
        let mut clock = SceneClock::default();
        let start = Instant::now();
        clock.step(Some(5000.0), false, start);
        let later = start + Duration::from_secs(1);
        assert_eq!(
            clock.step(Some(0.0), false, later).held,
            Duration::ZERO,
            "back"
        );
        let end = later + Duration::from_millis(500);
        let ended = clock.step(None, false, end);
        assert_eq!(ended.held, Duration::from_millis(500), "until the end");
        assert_eq!(ended.stands, None, "the scene runs again");
        let next = later + Duration::from_secs(1);
        assert_eq!(
            clock.step(Some(FRAME), false, next).held,
            Duration::ZERO,
            "first"
        );
        assert_eq!(clock.step(Some(f64::NAN), false, next).held, Duration::ZERO);
    }

    /// Between two steps the scene stands at the first of them, until it
    /// is stale.
    #[test]
    fn the_scene_stands_between_two_steps() {
        let start = Instant::now();
        let step = SceneClock::default().step(Some(0.0), true, start);
        let pause = start + Duration::from_secs(30);
        assert_eq!(step.scene(pause), start);
        let gone = start + chora_kit::clock::stale(true);
        assert_eq!(step.scene(gone), gone);
        assert_eq!(Step::default().scene(pause), pause);
    }
}
