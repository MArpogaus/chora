//! The volume of the default sound output, through `wpctl` of
//! `WirePlumber`, the session manager of `PipeWire`: no daemon of its own.
//! A [`Mixer`] runs `wpctl` on a thread of its own, each call at most
//! [`WAIT`] long, so that a slow or hung `wpctl` never stalls the main
//! loop of a plugin. A reading is honest: a level, or why there is none.

use std::{
    io::Read as _,
    path::PathBuf,
    process::{Command, Stdio},
    sync::{
        Arc, Mutex,
        mpsc::{Sender, channel},
    },
    time::{Duration, Instant},
};

use crate::{
    conn::Conn,
    notice::{self, Notice, Urgency},
    words::{Language, Word},
};

/// The default sound output of `wpctl`.
const SINK: &str = "@DEFAULT_AUDIO_SINK@";
/// One step of a volume key, in percent.
pub const STEP: u32 = 5;
/// How long the indicator of a volume key shows, in milliseconds.
const SHOWN_MS: i32 = 1500;
/// How long one call of `wpctl` may take.
const WAIT: Duration = Duration::from_secs(2);

/// The volume of the default output.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Volume {
    /// From 0 to 100.
    pub percent: u32,
    /// The output is muted.
    pub muted: bool,
}

/// What a person learns about the volume.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reading {
    /// The volume of the default output.
    Level(Volume),
    /// `wpctl` is not installed.
    NoWpctl,
    /// `wpctl` runs, but there is no output device.
    NoOutput,
    /// `wpctl` does not answer.
    NoAnswer,
    /// A change failed or took too long.
    Failed,
}

/// A change of the volume.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize, schemars::JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Change {
    /// One step louder; it unmutes.
    Up,
    /// One step quieter.
    Down,
    /// Mutes or unmutes.
    Mute,
    /// Sets a volume in percent; it unmutes.
    Set(u32),
}

impl Reading {
    /// The words of the reading: `40%`, `Muted`, `Sound unavailable` or
    /// `Change failed`, in a language.
    #[must_use]
    pub fn words(self, language: Language) -> String {
        let word = match self {
            Self::Level(Volume {
                muted: false,
                percent,
            }) => return format!("{percent}%"),
            Self::Level(_) => Word::SoundMuted,
            Self::NoWpctl | Self::NoOutput | Self::NoAnswer => Word::SoundUnavailable,
            Self::Failed => Word::ChangeFailed,
        };
        word.text(language).to_owned()
    }

    /// Why there is no sound, for the details: `wpctl not found`, `No
    /// output device` or `No answer`; none for a reading with sound.
    #[must_use]
    pub fn why(self, language: Language) -> Option<String> {
        let word = match self {
            Self::NoWpctl => Word::NoWpctl,
            Self::NoOutput => Word::NoOutputDevice,
            Self::NoAnswer => Word::NoSoundAnswer,
            _ => return None,
        };
        Some(word.text(language).to_owned())
    }
}

/// The reading in the answer of `wpctl get-volume`, such as
/// `Volume: 0.40 [MUTED]`.
#[must_use]
pub fn parse(answer: &str) -> Option<Volume> {
    let rest = answer.trim().strip_prefix("Volume:")?;
    let mut words = rest.split_whitespace();
    let level: f64 = words.next()?.parse().ok()?;
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "clamped to 0 to 100"
    )]
    let percent = (level * 100.0).round().clamp(0.0, 100.0) as u32;
    let muted = words.any(|w| w == "[MUTED]");
    Some(Volume { percent, muted })
}

/// The `wpctl` calls of a change.
#[must_use]
pub fn calls(change: Change) -> Vec<Vec<String>> {
    let call = |args: &[&str]| args.iter().map(|a| (*a).to_owned()).collect();
    let unmute = call(&["set-mute", SINK, "0"]);
    match change {
        Change::Up => vec![
            unmute,
            call(&["set-volume", "-l", "1.0", SINK, &format!("{STEP}%+")]),
        ],
        Change::Down => vec![call(&["set-volume", SINK, &format!("{STEP}%-")])],
        Change::Mute => vec![call(&["set-mute", SINK, "toggle"])],
        Change::Set(percent) => vec![
            unmute,
            call(&["set-volume", SINK, &format!("{}%", percent.min(100))]),
        ],
    }
}

/// How a call of a program ended.
#[derive(Debug, PartialEq, Eq)]
enum Ran {
    /// It printed this and exited with success.
    Done(String),
    /// It exited with a failure.
    Refused,
    /// It is not installed.
    Missing,
    /// It took longer than the wait and was killed.
    Hung,
}

/// Runs a program with arguments, at most `wait` long.
fn run(program: &PathBuf, args: &[String], wait: Duration) -> Ran {
    let spawned = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ran::Missing,
        Err(_) => return Ran::Refused,
    };
    let deadline = Instant::now() + wait;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Ran::Hung;
            }
        }
    };
    let mut out = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_string(&mut out);
    }
    if status.success() {
        Ran::Done(out)
    } else {
        Ran::Refused
    }
}

/// Reads the volume with `wpctl get-volume`.
fn read(program: &PathBuf, wait: Duration) -> Reading {
    let args = ["get-volume".to_owned(), SINK.to_owned()];
    match run(program, &args, wait) {
        Ran::Done(answer) => parse(&answer).map_or(Reading::NoOutput, Reading::Level),
        Ran::Refused => Reading::NoOutput,
        Ran::Missing => Reading::NoWpctl,
        Ran::Hung => Reading::NoAnswer,
    }
}

/// Changes the volume and reads it again; a call that fails ends the
/// change.
fn apply(program: &PathBuf, change: Change, wait: Duration) -> Reading {
    for args in calls(change) {
        match run(program, &args, wait) {
            Ran::Done(_) => {}
            Ran::Missing => return Reading::NoWpctl,
            Ran::Refused | Ran::Hung => return Reading::Failed,
        }
    }
    read(program, wait)
}

impl Volume {
    /// The volume that a change of this one leads to.
    #[must_use]
    fn after(self, change: Change) -> Self {
        let level = |percent: u32| Self {
            percent: percent.min(100),
            muted: false,
        };
        match change {
            Change::Up => level(self.percent + STEP),
            Change::Down => Self {
                percent: self.percent.saturating_sub(STEP),
                ..self
            },
            Change::Mute => Self {
                muted: !self.muted,
                ..self
            },
            Change::Set(percent) => level(percent),
        }
    }
}

/// What a worker does next.
enum Job {
    Read,
    Change(Change, bool),
}

/// What the worker and the callers of a [`Mixer`] share.
#[derive(Default)]
struct Shared {
    /// The reading that [`Mixer::take`] answers next.
    newest: Option<Reading>,
    /// The level that the output has, with the changes on their way.
    level: Option<Volume>,
    /// The number of the last change. A reading that started before it says
    /// the level of the past, and nobody hears it.
    change: u64,
}

impl Shared {
    /// A reading that the worker made after `change` changes.
    fn read(&mut self, reading: Reading, change: u64) {
        if change < self.change {
            return;
        }
        self.level = match reading {
            Reading::Level(level) => Some(level),
            _ => None,
        };
        self.newest = Some(reading);
    }

    /// A change on its way: its level is told at once.
    fn change(&mut self, change: Change) {
        self.change += 1;
        self.level = self.level.map(|level| level.after(change));
        self.newest = self.level.map(Reading::Level);
    }
}

/// The jobs that waited while one ran, without the levels that a later
/// one takes the place of: a drag of a slider sets more of them than
/// `wpctl` follows.
fn worth(jobs: impl Iterator<Item = (Job, u64)>) -> Vec<(Job, u64)> {
    let mut left: Vec<(Job, u64)> = Vec::new();
    for job in jobs {
        let sets = |job: &(Job, u64)| matches!(job.0, Job::Change(Change::Set(_), false));
        if sets(&job) {
            left.pop_if(|last| sets(last));
        }
        left.push(job);
    }
    left
}

/// Shows the reading as a notice on a connection of the volume worker,
/// which opens at the first notice and again after a failure.
fn indicate_on(
    conn: &mut Option<Conn>,
    app: &str,
    shown: Option<u32>,
    message: &Notice<'_>,
) -> Option<u32> {
    if conn.is_none() {
        *conn = Conn::connect(&format!("{app}.volume"))
            .inspect_err(|err| eprintln!("{app}: the volume notice cannot connect: {err}"))
            .ok();
    }
    let shown = notice::show(conn.as_mut()?, shown, message);
    match shown {
        Ok(id) => Some(id),
        Err(err) => {
            eprintln!("{app}: volume notice: {err}");
            *conn = None;
            None
        }
    }
}

/// The worker that runs `wpctl`: [`Mixer::refresh`] and [`Mixer::change`]
/// return at once, and [`Mixer::take`] answers the newest reading once:
/// after a change the level that it leads to, then what `wpctl` says.
pub struct Mixer {
    jobs: Sender<(Job, u64)>,
    shared: Arc<Mutex<Shared>>,
}

impl Mixer {
    /// A mixer of `wpctl` on the PATH, whose volume keys show the
    /// indicator as the app `app`.
    #[must_use]
    pub fn new(app: &str) -> Self {
        Self::with("wpctl".into(), app, WAIT)
    }

    /// As [`Self::new`], and calls `changed` on the thread of the mixer after
    /// each change that `wpctl` made, for who shows the volume elsewhere.
    #[must_use]
    pub fn telling(app: &str, changed: fn()) -> Self {
        Self::start("wpctl".into(), app, WAIT, changed)
    }

    /// A mixer of another `wpctl` program and wait, for tests.
    #[must_use]
    pub fn with(program: PathBuf, app: &str, wait: Duration) -> Self {
        Self::start(program, app, wait, || {})
    }

    fn start(program: PathBuf, app: &str, wait: Duration, changed: fn()) -> Self {
        let (jobs, inbox) = channel();
        let shared = Arc::new(Mutex::new(Shared::default()));
        let told = Arc::clone(&shared);
        let owner = app.to_owned();
        let spawned = std::thread::Builder::new()
            .name("chora-volume".into())
            .spawn(move || {
                let mut conn: Option<Conn> = None;
                let mut shown = None;
                let waiting = std::iter::from_fn(|| {
                    let first = inbox.recv().ok()?;
                    Some(worth(std::iter::once(first).chain(inbox.try_iter())))
                });
                for (job, number) in waiting.flatten() {
                    let (reading, indicate) = match job {
                        Job::Read => (read(&program, wait), false),
                        Job::Change(change, indicate) => {
                            let reading = apply(&program, change, wait);
                            changed();
                            (reading, indicate)
                        }
                    };
                    if indicate {
                        let language = Language::of_session();
                        let body = reading.words(language);
                        let message = Notice {
                            app: &owner,
                            icon: "audio-volume-medium",
                            summary: Word::Volume.text(language),
                            body: &body,
                            expire_ms: SHOWN_MS,
                            urgency: Urgency::Normal,
                        };
                        shown = indicate_on(&mut conn, &owner, shown, &message);
                    }
                    if let Ok(mut told) = told.lock() {
                        told.read(reading, number);
                    }
                }
            });
        if let Err(err) = spawned {
            eprintln!("{app}: the volume thread does not start: {err}");
        }
        Self { jobs, shared }
    }

    /// Reads the volume again.
    pub fn refresh(&self) {
        self.send(Job::Read, |_| {});
    }

    /// Changes the volume and reads it again; `indicate` shows the
    /// reading for a moment, as after a volume key. [`Mixer::take`] has the
    /// new level at once, if the old one is known.
    pub fn change(&self, change: Change, indicate: bool) {
        self.send(Job::Change(change, indicate), |shared| {
            shared.change(change);
        });
    }

    fn send(&self, job: Job, note: impl FnOnce(&mut Shared)) {
        if let Ok(mut shared) = self.shared.lock() {
            note(&mut shared);
            let _ = self.jobs.send((job, shared.change));
        }
    }

    /// The reading that came since the last call, if one did.
    #[must_use]
    pub fn take(&self) -> Option<Reading> {
        self.shared.lock().ok()?.newest.take()
    }
}

#[cfg(test)]
mod tests;
