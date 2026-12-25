//! A program that a plugin starts and keeps beside it: a part of its look
//! in a process of its own, or a window manager in a pane. It ends with the
//! plugin, also when the plugin ends without a word.

use std::{
    os::unix::process::CommandExt as _,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

use crate::runtime::{COME_BACK, TRY_AGAIN, next_failing};

/// A command whose process gets `SIGTERM` when the thread that starts it
/// ends, and reads no input.
#[must_use]
pub fn bound(program: &Path) -> Command {
    let mut command = Command::new(program);
    command.stdin(Stdio::null());
    // SAFETY: the closure only calls prctl, which is async-signal-safe.
    #[allow(unsafe_code, reason = "prctl between fork and exec")]
    unsafe {
        command.pre_exec(|| {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    command
}

/// The program `name` beside the program that runs, as a build and a
/// package put them, else the one of the search path.
#[must_use]
pub fn beside(name: &str) -> PathBuf {
    std::env::current_exe()
        .ok()
        .map(|exe| exe.with_file_name(name))
        .filter(|path| path.is_file())
        .unwrap_or_else(|| name.into())
}

/// What [`Part::watch`] found.
#[derive(Debug, PartialEq, Eq)]
pub enum Found {
    /// Nothing to tell: it runs, or it waits to start again.
    Fine,
    /// It ended or did not start, and starts again soon.
    Again(String),
    /// It failed for too long and stays away.
    Lost(String),
}

/// A program that a plugin keeps running.
pub struct Part {
    program: PathBuf,
    args: Vec<String>,
    child: Option<Child>,
    started: Instant,
    failing: Duration,
    /// When it starts next; none when it runs or stays away.
    due: Option<Instant>,
}

impl Part {
    /// A part that starts with the first [`Self::watch`].
    #[must_use]
    pub fn new(program: PathBuf, args: Vec<String>, now: Instant) -> Self {
        Self {
            program,
            args,
            child: None,
            started: now,
            failing: Duration::ZERO,
            due: Some(now),
        }
    }

    /// Starts the part when it is due, and looks whether it still runs.
    pub fn watch(&mut self, now: Instant) -> Found {
        if self.due.is_some_and(|due| now >= due) {
            self.due = None;
            self.started = now;
            match bound(&self.program).args(&self.args).spawn() {
                Ok(child) => self.child = Some(child),
                Err(err) => return self.failed(&err.to_string(), now),
            }
        }
        match self.child.as_mut().map(Child::try_wait) {
            Some(Ok(Some(status))) => self.failed(&format!("it ended: {status}"), now),
            Some(Err(err)) => self.failed(&err.to_string(), now),
            Some(Ok(None)) | None => Found::Fine,
        }
    }

    fn failed(&mut self, why: &str, now: Instant) -> Found {
        self.child = None;
        self.failing = next_failing(now.saturating_duration_since(self.started), self.failing);
        let what = format!("{}: {why}", self.program.display());
        if self.failing >= COME_BACK {
            return Found::Lost(what);
        }
        self.due = Some(now + TRY_AGAIN);
        Found::Again(what)
    }

    /// Ends the part: it has `grace` to go by itself, as when the plugin
    /// asked it to, else it is killed.
    pub fn end(&mut self, grace: Duration) {
        self.due = None;
        let Some(mut child) = self.child.take() else {
            return;
        };
        let by = Instant::now() + grace;
        while Instant::now() < by {
            if !matches!(child.try_wait(), Ok(None)) {
                return;
            }
            std::thread::sleep(Duration::from_millis(5));
        }
        if child.kill().is_ok() {
            let _ = child.wait();
        }
    }
}

impl Drop for Part {
    fn drop(&mut self) {
        self.end(Duration::ZERO);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn part(program: &str, args: &[&str], now: Instant) -> Part {
        let args = args.iter().map(|a| (*a).to_owned()).collect();
        Part::new(program.into(), args, now)
    }

    fn ended(part: &mut Part, now: Instant) -> Found {
        for _ in 0..400 {
            match part.watch(now) {
                Found::Fine => std::thread::sleep(Duration::from_millis(5)),
                found => return found,
            }
        }
        Found::Fine
    }

    #[test]
    fn a_part_that_ended_starts_again_after_a_wait() {
        let now = Instant::now();
        let mut part = part("sh", &["-c", "exit 3"], now);
        assert!(matches!(ended(&mut part, now), Found::Again(why) if why.contains('3')));
        assert_eq!(part.watch(now), Found::Fine);
        assert!(part.child.is_none(), "it waits");
        let later = now + TRY_AGAIN;
        assert!(matches!(ended(&mut part, later), Found::Again(_)));
    }

    #[test]
    fn a_part_that_only_fails_stays_away() {
        let mut now = Instant::now();
        let mut part = part("/no/such/program", &[], now);
        let mut tries = 0;
        while !matches!(part.watch(now), Found::Lost(_)) {
            tries += 1;
            assert!(tries < 1000, "it tries for ever");
            now += TRY_AGAIN;
        }
        assert_eq!(part.watch(now + COME_BACK), Found::Fine);
        assert!(part.child.is_none(), "it stays away");
    }

    #[test]
    fn a_part_ends_with_its_plugin() {
        let now = Instant::now();
        let mut part = part("sleep", &["60"], now);
        assert_eq!(part.watch(now), Found::Fine);
        let pid = part.child.as_ref().map(Child::id).expect("a child");
        part.end(Duration::ZERO);
        assert!(!crate::launch::alive(pid), "the process is gone");
        assert_eq!(part.watch(now + COME_BACK), Found::Fine);
        assert!(part.child.is_none(), "it does not come back");
    }
}
