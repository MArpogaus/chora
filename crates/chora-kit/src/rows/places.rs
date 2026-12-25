//! Where the parts of the rows stand on a card, for the looks that draw a
//! choice as two words on a track with a thumb behind the word that holds,
//! and the volume as a line with a knob. A look gives its measures and
//! draws; a box is x, y, width and height from the top left of the card.

use super::{Now, Row};
use crate::volume::{Reading, Volume};

/// The measures of a card.
#[derive(Clone, Copy, Debug)]
pub struct Places {
    /// The width of the card.
    pub width: f64,
    /// The space at its sides, where the names stand.
    pub side: f64,
    /// The top of the first row, and the distance of the rows.
    pub top: f64,
    /// The height of a row.
    pub pitch: f64,
    /// Where the controls begin.
    pub left: f64,
    /// The height of the track of a choice.
    pub control: f64,
    /// The space around the thumb in its track.
    pub inset: f64,
    /// The length and the thickness of the line of the volume.
    pub line: [f64; 2],
    /// The size of the knob of the volume.
    pub knob: f64,
}

/// A small count as a length.
fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// The volume that a slider shows; none without sound.
#[must_use]
pub const fn sounding(now: &Now) -> Option<Volume> {
    match now.sound {
        Some(Reading::Level(volume)) => Some(volume),
        _ => None,
    }
}

impl Places {
    /// The y of the middle of a row.
    #[must_use]
    pub fn middle(&self, row: Row) -> f64 {
        let i = Row::ALL.iter().position(|r| *r == row).unwrap_or(0);
        self.pitch.mul_add(count(i), self.top + self.pitch / 2.0)
    }

    /// The y below the last row.
    #[must_use]
    pub fn bottom(&self) -> f64 {
        self.pitch.mul_add(count(Row::ALL.len()), self.top)
    }

    /// The box around a row, `air` apart from the sides of the card, and
    /// `height` high.
    #[must_use]
    pub fn mark(&self, row: Row, air: f64, height: f64) -> [f64; 4] {
        let y = self.middle(row) - height / 2.0;
        [air, y, 2.0f64.mul_add(-air, self.width), height]
    }

    /// The box that takes the pointer for a row: the track of a choice, or
    /// the line of the volume with the height of a track.
    #[must_use]
    pub fn track(&self, row: Row) -> [f64; 4] {
        let width = match row {
            Row::Sound => self.line[0],
            _ => self.width - self.side - self.left,
        };
        let y = self.middle(row) - self.control / 2.0;
        [self.left, y, width, self.control]
    }

    /// The thumb behind the word `chosen` of a choice.
    #[must_use]
    pub fn thumb(&self, row: Row, chosen: usize) -> [f64; 4] {
        let [x, y, width, height] = self.track(row);
        let step = width / 2.0 - self.inset;
        let x = step.mul_add(count(chosen), x + self.inset);
        [x, y + self.inset, step, 2.0f64.mul_add(-self.inset, height)]
    }

    /// The x of the word `i` of a choice that is `width` wide: in the
    /// middle of its half.
    #[must_use]
    pub fn word(&self, row: Row, i: usize, width: f64) -> f64 {
        let half = self.track(row)[2] / 2.0;
        (half.mul_add(count(i), self.left) + (half - width) / 2.0).round()
    }

    /// The x of a name `width` wide in the middle of the track of a row
    /// with steps.
    #[must_use]
    pub fn name(&self, row: Row, width: f64) -> f64 {
        (self.track(row)[2] - width).mul_add(0.5, self.left).round()
    }

    /// The x of the arrow of the step to the left (0) or to the right (1),
    /// `width` wide: in the middle of a square at that end of the track.
    #[must_use]
    pub fn arrow(&self, row: Row, i: usize, width: f64) -> f64 {
        let end = (self.track(row)[2] - self.control).mul_add(count(i), self.left);
        (self.control - width).mul_add(0.5, end).round()
    }

    /// The line of the volume up to `share` of its length.
    #[must_use]
    pub fn line(&self, share: f64) -> [f64; 4] {
        let [length, thick] = self.line;
        let y = self.middle(Row::Sound) - thick / 2.0;
        [self.left, y, (length * share).max(thick), thick]
    }

    /// The knob of the volume at a level.
    #[must_use]
    pub fn knob(&self, volume: Option<Volume>) -> [f64; 4] {
        let x = (self.line[0] - self.knob).mul_add(share(volume), self.left);
        let y = self.middle(Row::Sound) - self.knob / 2.0;
        [x, y, self.knob, self.knob]
    }

    /// The x of the words of the volume: `air` after its line, or in its
    /// place while there is no level.
    #[must_use]
    pub fn level(&self, volume: Option<Volume>, air: f64) -> f64 {
        volume.map_or(self.left, |_| self.left + self.line[0] + air)
    }

    /// The share of the track of a row that a point `x` from its start
    /// stands for, as [`super::List::press`] takes it.
    #[must_use]
    pub fn share(&self, row: Row, x: f64) -> f64 {
        x / self.track(row)[2]
    }
}

/// The share of the line that a level fills.
#[must_use]
pub fn share(volume: Option<Volume>) -> f64 {
    volume.map_or(0.0, |v| f64::from(v.percent.min(100)) / 100.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARD: Places = Places {
        width: 480.0,
        side: 24.0,
        top: 68.0,
        pitch: 48.0,
        left: 216.0,
        control: 32.0,
        inset: 2.0,
        line: [160.0, 6.0],
        knob: 16.0,
    };

    #[test]
    fn the_thumb_stays_in_its_track_and_ends_at_its_middle() {
        let [x, _, width, _] = CARD.track(Row::Clock);
        let [first, second] = [0, 1].map(|i| CARD.thumb(Row::Clock, i));
        assert_eq!(first[0], x + CARD.inset);
        assert_eq!(first[0] + first[2], x + width / 2.0);
        assert_eq!(second[0] + second[2], x + width - CARD.inset);
    }

    #[test]
    fn the_steps_stand_at_the_ends_of_the_track_and_the_name_between() {
        let [x, _, width, height] = CARD.track(Row::Terminal);
        let arrows = [0, 1].map(|i| CARD.arrow(Row::Terminal, i, 8.0));
        assert_eq!(arrows, [x + 12.0, x + width - height + 12.0]);
        assert_eq!(CARD.name(Row::Terminal, 40.0), x + (width - 40.0) / 2.0);
    }

    #[test]
    fn the_knob_goes_from_end_to_end_of_the_line() {
        let at = |percent| {
            let volume = Volume {
                percent,
                muted: false,
            };
            CARD.knob(Some(volume))[0]
        };
        assert_eq!([at(0), at(100)], [216.0, 216.0 + 160.0 - 16.0]);
        assert_eq!(at(130), at(100), "a level over 100 stays on the line");
    }

    #[test]
    fn without_a_level_its_words_take_the_place_of_the_line() {
        assert_eq!(CARD.level(None, 16.0), CARD.left);
    }
}
