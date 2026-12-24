//! The level of the sound as a control shows it: the popup of the speaker
//! and Sounds and Audio Devices.

use chora_kit::volume::{Change, Volume};

/// A level that a control shows.
#[derive(Clone, Copy, Debug)]
pub struct Shown {
    level: Volume,
}

impl Shown {
    /// The level that the mixer told.
    pub const fn new(level: Volume) -> Self {
        Self { level }
    }

    /// The percent of the slider.
    pub const fn percent(self) -> u32 {
        self.level.percent
    }

    /// Whether the sound is muted.
    pub const fn muted(self) -> bool {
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
        Some(Change::Set(level.percent))
    }

    /// The person turns Mute on or off.
    pub fn mute(&mut self) -> Change {
        self.level.muted = !self.level.muted;
        Change::Mute
    }

    /// The mixer tells a level. Whether another level shows now.
    pub fn told(&mut self, level: Volume) -> bool {
        std::mem::replace(&mut self.level, level) != level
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
