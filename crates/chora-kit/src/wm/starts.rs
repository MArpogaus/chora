//! The programs that the person started, for the windows that come of them:
//! where each start was, and whether a window comes late to a person who went
//! on with something else ([`Created::late`]).
//!
//! The activation token tells the start of the first window, and of each one
//! that brings it again, as after a picture that some programs show first. A
//! further window without a token is found by the process, until the person
//! goes to a window of that program.

use std::{
    collections::{BTreeMap, VecDeque},
    time::{Duration, Instant},
};

use chora_scene::Event;

use super::{Created, focus};

/// How many starts are remembered: few wait for their window at once.
const KEPT: usize = 32;
/// How long a start waits for its window, as long as the core keeps its
/// token.
const KNOWN: Duration = Duration::from_secs(300);
/// A window that goes sooner than this was a picture that the program showed
/// while it loads: no person closes a window that soon.
const PICTURE: Duration = Duration::from_secs(1);

#[derive(Debug)]
struct Start<T> {
    token: String,
    at: Instant,
    home: T,
    /// The process of its windows.
    pid: Option<u32>,
    /// The person went to a window of it.
    seen: bool,
}

/// The last starts, each with what the look keeps of it, such as the tag
/// that showed.
#[derive(Debug)]
pub struct Starts<T = ()> {
    last: VecDeque<Start<T>>,
    /// The process of each window, and when it came.
    windows: BTreeMap<String, (u32, Instant)>,
    /// The process of the window with the keyboard.
    in_use: Option<u32>,
}

impl<T> Default for Starts<T> {
    fn default() -> Self {
        Self {
            last: VecDeque::new(),
            windows: BTreeMap::new(),
            in_use: None,
        }
    }
}

impl<T: Clone> Starts<T> {
    /// A program started with `token` at `at`.
    pub fn note(&mut self, token: &str, at: Instant, home: T) {
        if self.last.len() == KEPT {
            self.last.pop_front();
        }
        self.last.push_back(Start {
            token: token.to_owned(),
            at,
            home,
            pid: None,
            seen: false,
        });
    }

    /// Takes in every event of the core, before [`Self::comes`]: whose
    /// windows there are, and to which the person goes.
    pub fn hear(&mut self, event: &Event) {
        if let Some(new) = Created::of(event)
            && let Some(pid) = new.pid
        {
            self.windows.insert(new.surface, (pid, Instant::now()));
        }
        if let Some(surface) = focus::changed(event) {
            let window = surface.and_then(|surface| self.windows.get(surface));
            self.in_use = window.map(|(pid, _)| *pid);
            self.sees(self.in_use, true);
        }
        if let Event::SurfaceDestroyed { surface } = event
            && let Some((pid, came)) = self.windows.remove(surface)
            && came.elapsed() < PICTURE
        {
            self.sees(Some(pid), false);
        }
    }

    /// The start that a new window belongs to, with how long ago it was.
    /// `None` when the look does not know it.
    pub fn comes(&mut self, new: &Created) -> Option<(Duration, T)> {
        self.last
            .retain(|s| s.pid.is_some() && !s.seen || s.at.elapsed() < KNOWN);
        let with_token = |s: &Start<T>| Some(&s.token) == new.token.as_ref();
        let of_the_program = |s: &Start<T>| s.pid.is_some() && s.pid == new.pid && !s.seen;
        let at = (self.last.iter().rposition(with_token))
            .or_else(|| self.last.iter().rposition(of_the_program))?;
        for start in self.last.iter_mut().filter(|s| s.pid == new.pid) {
            start.pid = None;
        }
        let start = &mut self.last[at];
        if new.pid != self.in_use {
            (start.pid, start.seen) = (new.pid, new.asked);
        }
        Some((start.at.elapsed(), start.home.clone()))
    }

    /// The person went to the program, or what they went to was a picture.
    fn sees(&mut self, program: Option<u32>, seen: bool) {
        let of_it = |s: &&mut Start<T>| program.is_some() && s.pid == program;
        for start in self.last.iter_mut().filter(of_it) {
            start.seen = seen;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        testing::{created_by, focus_changed},
        wm::LATE,
    };

    const EDITOR: u32 = 1;
    const SLOW: u32 = 2;

    fn ago(time: Duration) -> Instant {
        Instant::now().checked_sub(time).unwrap()
    }

    /// The window `id` of a process comes: the home of its start, and whether
    /// it is late.
    fn comes(
        starts: &mut Starts<u8>,
        id: &str,
        pid: u32,
        token: Option<&str>,
    ) -> Option<(u8, bool)> {
        let mut event = created_by(id, "app", None, token);
        if let Event::SurfaceCreated { pid: of, .. } = &mut event {
            *of = Some(pid);
        }
        starts.hear(&event);
        let new = Created::of(&event).unwrap();
        (starts.comes(&new)).map(|(took, home)| (home, new.late(took)))
    }

    fn goes(starts: &mut Starts<u8>, id: &str) {
        starts.hear(&Event::SurfaceDestroyed { surface: id.into() });
    }

    /// A person types in the editor `e`, and a program that they started so
    /// long ago at home 7 shows the window `a`.
    fn typing(took: Duration) -> Starts<u8> {
        let mut starts = Starts::default();
        assert_eq!(comes(&mut starts, "e", EDITOR, None), None);
        starts.hear(&focus_changed(Some("e")));
        starts.note("t", ago(took), 7);
        let late = took >= LATE;
        assert_eq!(comes(&mut starts, "a", SLOW, Some("t")), Some((7, late)));
        starts
    }

    #[test]
    fn each_window_of_a_late_program_is_late_until_the_person_goes_to_it() {
        let mut starts = typing(LATE);
        assert_eq!(comes(&mut starts, "b", SLOW, None), Some((7, true)));
        assert_eq!(comes(&mut starts, "f", EDITOR, None), None, "a dialog");
        assert_eq!(comes(&mut starts, "x", 3, None), None, "not known");
        starts.hear(&focus_changed(Some("b")));
        starts.hear(&focus_changed(Some("e")));
        assert_eq!(comes(&mut starts, "d", SLOW, None), None, "seen");
    }

    /// Inkscape shows a picture and closes it, and its window brings the same
    /// token: it belongs to the start, also when the picture came soon and
    /// had the keyboard for its moment.
    #[test]
    fn the_window_after_a_picture_belongs_to_the_start() {
        for (took, token) in [(LATE, Some("t")), (LATE, None), (LATE / 2, None)] {
            let mut starts = typing(took);
            if took < LATE {
                starts.hear(&focus_changed(Some("a")));
            }
            goes(&mut starts, "a");
            starts.hear(&focus_changed(Some("e")));
            starts.last[0].at = ago(LATE);
            assert_eq!(comes(&mut starts, "b", SLOW, token), Some((7, true)));
        }
    }

    #[test]
    fn a_start_is_forgotten_after_its_time() {
        let mut starts = typing(LATE);
        starts.note("old", ago(KNOWN), 8);
        assert_eq!(comes(&mut starts, "b", 3, Some("old")), None);
        starts.last[0].at = ago(KNOWN);
        let dialog = comes(&mut starts, "c", SLOW, None);
        assert_eq!(dialog, Some((7, true)), "nobody was there yet");
    }

    /// A program that runs already gets another start: that one counts now.
    #[test]
    fn a_new_start_of_the_program_counts() {
        let mut starts = typing(LATE);
        starts.note("again", Instant::now(), 9);
        let again = Some((9, false));
        assert_eq!(comes(&mut starts, "b", SLOW, Some("again")), again);
        assert_eq!(comes(&mut starts, "c", SLOW, None), again);
    }

    /// The person works in one window of a program and starts another one,
    /// which comes late: the dialogs of the first go on as before.
    #[test]
    fn a_program_in_use_is_not_late() {
        let mut starts = typing(LATE);
        starts.hear(&focus_changed(Some("a")));
        starts.note("u", ago(LATE), 9);
        assert_eq!(comes(&mut starts, "b", SLOW, Some("u")), Some((9, true)));
        assert_eq!(comes(&mut starts, "c", SLOW, None), None);
    }
}
