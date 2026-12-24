//! The level of the sound as a control shows it: the popup of the speaker
//! and Sounds and Audio Devices. What the person sets shows at once; the
//! mixer answers later.

use std::time::{Duration, Instant};

use chora_kit::volume::{Change, Volume, WAIT};

/// How long an answer of the mixer may be late: until then an older level
/// does not move the thumb back.
const LATE: Duration = WAIT;

/// A level that a control shows.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    level: Volume,
    /// When the person set it, until the mixer tells it.
    asked: Option<Instant>,
}

impl Shown {
    /// The level that the mixer told.
    pub const fn new(level: Volume) -> Self {
        Self { level, asked: None }
    }

    /// The percent of the slider.
    pub const fn percent(&self) -> u32 {
        self.level.percent
    }

    /// Whether the sound is muted.
    pub const fn muted(&self) -> bool {
        self.level.muted
    }

    /// The person sets a percent, at most 100, which turns Mute off: what
    /// the mixer gets, if that is another level.
    pub fn set(&mut self, percent: u32) -> Option<Change> {
        let level = Volume {
            percent: percent.min(100),
            muted: false,
        };
        if level == self.level {
            return None;
        }
        self.level = level;
        self.asked = Some(Instant::now());
        Some(Change::Set(level.percent))
    }

    /// The person turns Mute on or off.
    pub fn mute(&mut self) -> Change {
        self.level.muted = !self.level.muted;
        self.asked = Some(Instant::now());
        Change::Mute
    }

    /// The mixer tells a level. One from before the level that the person
    /// set last changes nothing. Whether another level shows now.
    pub fn told(&mut self, level: Volume) -> bool {
        let same = level == self.level;
        if !same && self.asked.is_some_and(|since| since.elapsed() < LATE) {
            return false;
        }
        self.asked = None;
        self.level = level;
        !same
    }
}

/// The percent at a part of the way of a slider, 0 to 1.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "0 to 100"
)]
pub fn percent_at(part: f64) -> u32 {
    (part.clamp(0.0, 1.0) * 100.0).round() as u32
}
