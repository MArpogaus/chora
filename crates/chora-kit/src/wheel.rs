//! What the wheel, a finger or a roll of the pointer means in steps.

use std::time::{Duration, Instant};

use chora_scene::ScrollSource;

/// The scroll of a finger or a roll that makes one step, in logical pixels.
const NOTCH: f64 = 40.0;
/// A pause after which a scroll event starts a new gesture and drops the
/// rest of the last one.
const GESTURE_GAP: Duration = Duration::from_millis(300);

/// The rest of a scroll that made no whole step yet.
#[derive(Clone, Copy, Debug, Default)]
pub struct Wheel {
    rest: f64,
    at: Option<Instant>,
}

impl Wheel {
    /// How many steps a scroll event makes, positive down (rmm2-3): a wheel
    /// makes one per notch (`discrete`), a finger or a roll adds its `dy` up
    /// to one per 40 pixels, so that a swipe of a touchpad makes a few steps
    /// and not one per event. `now` is the time of the event.
    pub fn steps(
        &mut self,
        dy: f64,
        discrete: [f64; 2],
        source: ScrollSource,
        now: Instant,
    ) -> i32 {
        let notches = match source {
            ScrollSource::Wheel if discrete[1] != 0.0 => discrete[1],
            _ => dy / NOTCH,
        };
        let fresh = self.at.is_none_or(|at| now - at > GESTURE_GAP);
        self.at = Some(now);
        if fresh || notches * self.rest < 0.0 {
            self.rest = 0.0;
        }
        self.rest += notches;
        let mut steps = 0;
        while self.rest.abs() >= 1.0 {
            let sign = self.rest.signum();
            steps += if sign < 0.0 { -1 } else { 1 };
            self.rest -= sign;
        }
        steps
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ScrollSource::{Continuous, Finger, Wheel as Notched};

    /// The wheel steps one notch per discrete step; a finger or a continuous
    /// scroll adds its dy up to one step per notch (rmm2-3).
    #[test]
    fn the_wheel_steps_one_notch_per_discrete_step() {
        let mut wheel = Wheel::default();
        let now = Instant::now();
        assert_eq!(wheel.steps(15.0, [0.0, 1.0], Notched, now), 1);
        assert_eq!(wheel.steps(-15.0, [0.0, -1.0], Notched, now), -1);
        let mut many = |dy: f64, source| -> i32 {
            (0..40)
                .map(|_| wheel.steps(dy, [0.0, 0.0], source, now))
                .sum()
        };
        let swipe = many(3.0, Finger);
        assert!((1..=4).contains(&swipe), "120 px are a few steps: {swipe}");
        let roll = many(-3.0, Continuous);
        assert!((-4..=-1).contains(&roll), "a roll as well: {roll}");
        assert_eq!(wheel.steps(1.0, [0.0, 0.0], Finger, now), 0, "a tiny move");
    }

    /// A rest under one notch is dropped at a new gesture, and a reversal
    /// resets it (rmm3-4).
    #[test]
    fn a_rest_under_one_notch_does_not_outlive_its_gesture() {
        let mut wheel = Wheel::default();
        let start = Instant::now();
        let later = start + Duration::from_millis(600);
        let mut finger = |dy, at| wheel.steps(dy, [0.0, 0.0], Finger, at);
        assert_eq!(finger(30.0, start), 0, "three quarters");
        assert_eq!(finger(30.0, later), 0, "a new gesture");
        assert_eq!(finger(-30.0, later), 0, "a reversal");
        assert_eq!(finger(-30.0, later), -1, "from zero");
    }
}
