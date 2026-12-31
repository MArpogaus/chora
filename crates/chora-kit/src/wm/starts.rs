//! The programs that the person started, for the windows that come of them:
//! where each start was, and whether a window comes late to a person who went
//! on with something else ([`Created::late`]).
//!
//! The activation token tells the start of the first window, and of each one
//! that brings it again, as after a picture that some programs show first. A
//! further window without a token is found by the process, until the person
//! goes to a window of that program. `LibreOffice` shows its picture from
//! another process than its windows: the next window of a new process belongs
//! to that start too.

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
/// How soon after a picture that the person waited for its window comes to
/// them. Longer than [`super::LATE`]: such a window often names no start, so
/// the core cannot tell that they pressed nothing, and the document of
/// `LibreOffice` comes 1.2 s after its picture.
const WAITS: Duration = Duration::from_secs(3);
/// How soon after a picture the window of another process belongs to it.
const NEXT: Duration = Duration::from_secs(5);

#[derive(Debug)]
struct Start<T> {
    token: String,
    at: Instant,
    home: T,
    /// The process of its windows.
    pid: Option<u32>,
    /// The person went to a window of it.
    seen: bool,
    /// The person asked for its last window with their last press.
    asked: bool,
    /// When its picture went, until the next window.
    picture: Option<Instant>,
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
            asked: false,
            picture: None,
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
            for start in self.last.iter_mut().filter(|s| s.pid == Some(pid)) {
                start.picture = Some(Instant::now());
            }
        }
    }

    /// The home of the start that a new window belongs to, and whether the
    /// window comes late to a person who went on with something else
    /// ([`Created::late`]). After a picture that the person waited for, the
    /// time counts from its end: nothing else tells that they still wait.
    /// `None` when the look does not know the start.
    pub fn comes(&mut self, new: &Created) -> Option<(bool, T)> {
        self.last
            .retain(|s| s.pid.is_some() && !s.seen || s.at.elapsed() < KNOWN);
        let with_token = |s: &Start<T>| Some(&s.token) == new.token.as_ref();
        let of_the_program = |s: &Start<T>| s.pid.is_some() && s.pid == new.pid && !s.seen;
        let at = (self.last.iter().rposition(with_token))
            .or_else(|| self.last.iter().rposition(of_the_program))
            .or_else(|| self.after_a_picture(new))?;
        for start in self.last.iter_mut().filter(|s| s.pid == new.pid) {
            start.pid = None;
        }
        let start = &mut self.last[at];
        let waited_for = start.picture.take().filter(|_| start.asked);
        let late = waited_for.map_or_else(
            || new.late(start.at.elapsed()),
            |end| !new.asked && end.elapsed() >= WAITS,
        );
        start.asked = new.asked || waited_for.is_some() && !late;
        if new.pid != self.in_use {
            (start.pid, start.seen) = (new.pid, new.asked);
        }
        Some((late, start.home.clone()))
    }

    /// The start whose picture went just before the first window of another
    /// process, which names neither a start nor a parent. None while a later
    /// start waits for its first window: it can be of that one. An earlier one
    /// was the program list, which has no window.
    fn after_a_picture(&self, new: &Created) -> Option<usize> {
        let first = |pid| self.windows.values().filter(|(p, _)| *p == pid).count() == 1;
        let alone = new.token.is_none() && new.parent.is_none() && new.pid.is_some_and(first);
        let went = |s: &Start<T>| s.picture.is_some_and(|at| at.elapsed() < NEXT);
        let at = self.last.iter().rposition(went).filter(|_| alone)?;
        let mut later = self.last.iter().skip(at + 1);
        later.all(|s| s.pid.is_some()).then_some(at)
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
mod tests;
