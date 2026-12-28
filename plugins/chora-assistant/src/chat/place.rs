//! Where the person reads in the transcript: at its end, or further up
//! after the wheel or a click on "Older messages" went there.

use chora_kit::wheel::Wheel;

/// How many rows of the transcript one step of the wheel moves.
const ROWS: usize = 3;

/// The part of the transcript that shows.
#[derive(Clone, Copy, Debug, Default)]
pub struct Place {
    /// The number of rows up to the last one that shows, while the person
    /// reads older ones; what comes meanwhile does not move them.
    end: Option<usize>,
    /// The rows up to the last one that showed.
    last: usize,
    /// How many rows showed.
    shown: usize,
    /// Whether the view hides rows above the first one that shows.
    older: bool,
    /// The steps of the wheel over the view.
    pub wheel: Wheel,
}

impl Place {
    /// Leaves the rows out that come after the place, but never so many that
    /// a view of `room` rows has some free, and no name (`starts`) without
    /// its message at the end. The last draw tells with [`Self::drawn`] what
    /// it left out above.
    pub fn cut<T>(&mut self, rows: &mut Vec<T>, room: usize, starts: impl Fn(&T) -> bool) {
        let end = self.end.map(|end| end.max(room));
        self.end = end.filter(|end| *end < rows.len());
        if let Some(end) = self.end {
            rows.truncate(end);
            if rows.last().is_some_and(starts) {
                rows.pop();
            }
        }
        self.last = rows.len();
    }

    /// `rows` of the transcript show.
    pub fn drawn(&mut self, rows: usize) {
        self.shown = rows;
        self.older = rows < self.last;
    }

    /// Whether older rows are hidden above, and newer ones below.
    pub fn hides(&self) -> [bool; 2] {
        [self.older, self.end.is_some()]
    }

    /// The person goes `steps` down, or up for a negative number; whether
    /// the view changes.
    pub fn go(&mut self, steps: i32) -> bool {
        let rows = ROWS * usize::try_from(steps.unsigned_abs()).unwrap_or(0);
        if steps < 0 && self.older {
            self.end = Some(self.last.saturating_sub(rows).max(1));
            return true;
        }
        if steps > 0 && self.end.is_some() {
            self.end = Some(self.last.saturating_add(rows));
            return true;
        }
        false
    }

    /// A click on the words that there are more messages: a view back to
    /// the `older` ones, of which one row stays, or to the newest; whether
    /// the view changes.
    pub fn turn(&mut self, older: bool) -> bool {
        if older && self.older {
            let first = self.last.saturating_sub(self.shown);
            self.end = Some(first + 1);
            return true;
        }
        !older && self.end.take().is_some()
    }

    /// Back to the newest rows: the person sent something, or the chat is
    /// another one.
    pub fn newest(&mut self) {
        self.end = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows that a view of `room` rows shows of the first `all`.
    fn shown(place: &mut Place, all: usize, room: usize) -> Vec<usize> {
        let mut rows: Vec<usize> = (0..all).collect();
        place.cut(&mut rows, room, |_| false);
        let from = rows.len().saturating_sub(room);
        let rows = rows.split_off(from);
        place.drawn(rows.len());
        rows
    }

    #[test]
    fn the_wheel_reads_back_to_the_first_row_and_on_to_the_last() {
        let mut place = Place::default();
        assert_eq!(shown(&mut place, 10, 4), [6, 7, 8, 9]);
        assert_eq!(place.hides(), [true, false]);
        assert!(place.go(-1));
        assert_eq!(shown(&mut place, 10, 4), [3, 4, 5, 6]);
        assert_eq!(place.hides(), [true, true]);
        assert!(place.go(-1));
        assert_eq!(shown(&mut place, 10, 4), [0, 1, 2, 3]);
        assert_eq!(place.hides(), [false, true]);
    }

    #[test]
    fn the_wheel_stops_at_both_ends_and_new_rows_do_not_move_the_view() {
        let mut place = Place::default();
        shown(&mut place, 10, 4);
        assert!(!place.go(1), "nothing newer");
        place.go(-9);
        assert_eq!(shown(&mut place, 10, 4), [0, 1, 2, 3]);
        assert!(!place.go(-1), "the first row shows");
        assert_eq!(shown(&mut place, 12, 4), [0, 1, 2, 3], "it stays");
        assert!(place.go(9));
        assert_eq!(shown(&mut place, 12, 4), [8, 9, 10, 11]);
        assert_eq!(place.hides(), [true, false]);
    }

    /// A swipe far beyond the first row left the view nearly empty, and a
    /// name stood at its end without the message.
    #[test]
    fn a_long_swipe_stops_with_a_full_view_and_no_name_stands_alone() {
        let mut place = Place::default();
        shown(&mut place, 20, 4);
        assert!(place.go(-9));
        assert_eq!(shown(&mut place, 20, 4), [0, 1, 2, 3]);
        let mut rows: Vec<usize> = (0..20).collect();
        place.cut(&mut rows, 4, |row| *row == 3);
        assert_eq!(rows, [0, 1, 2]);
        place.drawn(rows.len());
        assert_eq!(place.hides(), [false, true]);
    }

    #[test]
    fn a_click_turns_a_view_back_and_goes_to_the_newest() {
        let mut place = Place::default();
        assert_eq!(shown(&mut place, 10, 4), [6, 7, 8, 9]);
        assert!(!place.turn(false), "the newest show");
        assert!(place.turn(true));
        assert_eq!(shown(&mut place, 10, 4), [3, 4, 5, 6]);
        assert!(place.turn(true));
        assert_eq!(shown(&mut place, 10, 4), [0, 1, 2, 3]);
        assert!(!place.turn(true), "the first row shows");
        assert!(place.turn(false));
        assert_eq!(shown(&mut place, 10, 4), [6, 7, 8, 9]);
    }

    #[test]
    fn what_the_person_sends_shows_at_once() {
        let mut place = Place::default();
        shown(&mut place, 10, 4);
        place.go(-1);
        place.newest();
        assert_eq!(shown(&mut place, 11, 4), [7, 8, 9, 10]);
    }

    #[test]
    fn a_short_transcript_does_not_move() {
        let mut place = Place::default();
        shown(&mut place, 3, 4);
        assert!(!place.go(-1) && !place.go(1));
        assert_eq!(place.hides(), [false, false]);
    }
}
