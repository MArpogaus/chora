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

/// The last step of a recording: its time in ms, when it came, and how long
/// it stays the last one. After that the recording counts as gone and the
/// time between counts as the person's, as the clocks of the plugins run
/// again then (`chora_kit::clock::stale`).
#[derive(Default)]
pub struct SceneClock {
    last: Option<(f64, Instant, Duration)>,
}

impl SceneClock {
    /// Takes a step at `ms` of the scene, or the end of a recording with
    /// `None`, at `now`. Answers the time that the wall clock ran ahead of
    /// the scene since the step before: zero for a first step, a step
    /// back (a new recording), and a step after the one before is stale.
    pub fn step(&mut self, ms: Option<f64>, hold: bool, now: Instant) -> Duration {
        let Some(ms) = ms.filter(|ms| ms.is_finite()) else {
            self.last = None;
            return Duration::ZERO;
        };
        let before = self.last.replace((ms, now, chora_kit::clock::stale(hold)));
        let Some((last, then, stale)) = before else {
            return Duration::ZERO;
        };
        let wall = now.saturating_duration_since(then);
        if ms < last || wall >= stale {
            return Duration::ZERO;
        }
        wall.saturating_sub(Duration::from_secs_f64((ms - last) / 1000.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FRAME: f64 = 1000.0 / 30.0;

    #[test]
    fn a_slow_frame_holds_the_scene_by_what_it_took_over_its_time() {
        let mut clock = SceneClock::default();
        let start = Instant::now();
        assert_eq!(clock.step(Some(0.0), false, start), Duration::ZERO);
        let late = start + Duration::from_millis(500);
        let held = clock.step(Some(FRAME), false, late);
        let want =
            Duration::from_millis(500).saturating_sub(Duration::from_secs_f64(FRAME / 1000.0));
        assert!(held.abs_diff(want) < Duration::from_micros(1), "{held:?}");
        let fast = late + Duration::from_millis(10);
        assert_eq!(clock.step(Some(2.0 * FRAME), false, fast), Duration::ZERO);
    }

    #[test]
    fn a_held_stretch_counts_until_it_is_stale() {
        let mut clock = SceneClock::default();
        let start = Instant::now();
        clock.step(Some(1000.0), false, start);
        let between = start + Duration::from_secs(4);
        assert_eq!(
            clock.step(Some(1000.0), false, between),
            Duration::from_secs(4)
        );
        let gone = between + chora_kit::clock::stale(false);
        assert_eq!(
            clock.step(Some(1000.0 + FRAME), false, gone),
            Duration::ZERO
        );
    }

    #[test]
    fn a_held_take_counts_a_long_pause() {
        let mut clock = SceneClock::default();
        let start = Instant::now();
        clock.step(Some(1000.0), true, start);
        let pause = Duration::from_secs(30);
        assert_eq!(clock.step(Some(1000.0), true, start + pause), pause);
    }

    #[test]
    fn an_end_or_a_new_recording_holds_nothing() {
        let mut clock = SceneClock::default();
        let start = Instant::now();
        clock.step(Some(5000.0), false, start);
        let later = start + Duration::from_secs(1);
        assert_eq!(clock.step(Some(0.0), false, later), Duration::ZERO, "back");
        assert_eq!(clock.step(None, false, later), Duration::ZERO);
        let next = later + Duration::from_secs(1);
        assert_eq!(
            clock.step(Some(FRAME), false, next),
            Duration::ZERO,
            "first"
        );
        assert_eq!(clock.step(Some(f64::NAN), false, next), Duration::ZERO);
    }
}
