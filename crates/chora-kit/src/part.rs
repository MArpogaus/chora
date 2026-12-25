//! A program that a plugin starts and keeps beside it: a part of its look
//! in a process of its own, or a window manager in a pane. It ends with the
//! plugin, also when the plugin ends without a word.
//!
//! A part of a look has a topic, such as `desk`: its client name, the
//! method of the plugin that it calls and the last part of the name of the
//! event `NAME.desk` that the plugin tells it with. The part waits for the
//! answers, the plugin waits for nothing ([`Host`]), so the two never wait
//! for each other.

use std::{
    collections::VecDeque,
    os::unix::process::CommandExt as _,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    time::{Duration, Instant},
};

use chora_scene::{
    Event,
    ipc::{ClientError, RpcError},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

use crate::{
    conn::Conn,
    runtime::{COME_BACK, TRY_AGAIN, next_failing, report},
};

/// How long a part has to take its nodes away when the plugin ends.
const GOODBYE: Duration = Duration::from_millis(500);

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

    /// Whether the part runs or starts again.
    #[must_use]
    pub fn stays(&self) -> bool {
        self.child.is_some() || self.due.is_some()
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

/// The event with which a plugin tells its part something.
#[must_use]
pub fn event(plugin: &str, topic: &str) -> String {
    format!("{plugin}.{topic}")
}

/// A part of a look as its plugin knows it: the program and the state `S`
/// that it was told last.
pub struct Host<S> {
    plugin: &'static str,
    topic: &'static str,
    /// The program; none in a test of the plugin alone.
    part: Option<Part>,
    told: Option<S>,
    /// What the part has not heard yet, the oldest first: the core takes so
    /// many events of a client in a second.
    waiting: VecDeque<Told>,
    /// The part ended and has not asked for the state again.
    lost: bool,
}

/// Something that a part shall hear.
struct Told {
    data: Value,
    /// It is a whole state, which a later one makes needless.
    state: bool,
}

impl<S: Clone + PartialEq + Serialize> Host<S> {
    /// A part without a program, which tells what it would be told.
    #[must_use]
    pub fn alone(plugin: &'static str, topic: &'static str) -> Self {
        Self {
            plugin,
            topic,
            part: None,
            told: None,
            waiting: VecDeque::new(),
            lost: false,
        }
    }

    /// The part that the program `name` beside the plugin draws. It starts
    /// with the first [`Self::watch`].
    #[must_use]
    pub fn of(plugin: &'static str, topic: &'static str, name: &str, args: &[&str]) -> Self {
        let args = [&["--manager", plugin], args].concat();
        let args = args.into_iter().map(String::from).collect();
        let mut host = Self::alone(plugin, topic);
        host.part = Some(Part::new(beside(name), args, Instant::now()));
        host
    }

    /// Whether the part has a program that runs or will run again.
    #[must_use]
    pub fn runs(&self) -> bool {
        self.part.as_ref().is_some_and(Part::stays)
    }

    /// Starts the part, at first and when it ended; whether it ended or did
    /// not start.
    pub fn watch(&mut self) -> bool {
        match self.part.as_mut().map(|part| part.watch(Instant::now())) {
            None | Some(Found::Fine) => return false,
            Some(Found::Again(why)) => report(self.plugin, &format!("{why}; it starts again")),
            Some(Found::Lost(why)) => report(self.plugin, &format!("{why}; it stays away")),
        }
        self.lost();
        true
    }

    /// The part ended: it hears nothing until it asks again.
    pub fn lost(&mut self) {
        self.told = None;
        self.waiting.clear();
        self.lost = true;
    }

    /// Whether the part ended and has not asked for the state again.
    #[must_use]
    pub fn is_lost(&self) -> bool {
        self.lost
    }

    /// The part asked for the state: it knows this one from now on.
    ///
    /// # Errors
    ///
    /// The state has no JSON form.
    pub fn asked(&mut self, state: S) -> Result<Value, RpcError> {
        self.waiting.clear();
        self.lost = false;
        let answer = serde_json::to_value(&state).map_err(RpcError::rejected);
        self.told = Some(state);
        answer
    }

    /// Tells the part its state when it changed, and what it has not heard
    /// yet. One that has not asked yet hears nothing.
    pub fn tell<O: Serialize>(&mut self, conn: &mut Conn, state: S, order: impl Fn(S) -> O) {
        if self.told.as_ref().is_some_and(|told| *told != state) {
            if self.waiting.back().is_some_and(|last| last.state) {
                self.waiting.pop_back();
            }
            self.wait(&order(state.clone()), true);
            self.told = Some(state);
        }
        self.send(conn);
    }

    /// Whether the part waits for something that the core refused.
    #[must_use]
    pub fn behind(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// Tells the part something, after all that it has not heard yet.
    pub fn order(&mut self, conn: &mut Conn, order: &impl Serialize) {
        self.wait(order, false);
        self.send(conn);
    }

    fn wait(&mut self, order: &impl Serialize, state: bool) {
        match serde_json::to_value(order) {
            Ok(data) => self.waiting.push_back(Told { data, state }),
            Err(err) => report(self.plugin, &format!("{}: {err}", self.topic)),
        }
    }

    /// Sends what waits, in its order, until the core takes no more events
    /// in this second.
    fn send(&mut self, conn: &mut Conn) {
        while let Some(told) = self.waiting.front() {
            match self.emit(conn, &told.data) {
                Err(ClientError::Rpc(err)) if err.code == RpcError::LIMIT_REACHED => return,
                Err(err) => report(self.plugin, &format!("{}: {err}", self.topic)),
                Ok(()) => {}
            }
            self.waiting.pop_front();
        }
    }

    fn emit(&self, conn: &mut Conn, data: &impl Serialize) -> Result<(), ClientError> {
        let event = event(self.plugin, self.topic);
        conn.call::<_, Value>("events.emit", json!({"event": event, "data": data}))
            .map(|_| ())
    }

    /// Ends the part. With a last order it takes its nodes away; else they
    /// stay for the next one, as over a restart of the plugin.
    pub fn end(&mut self, conn: &mut Conn, last: Option<&impl Serialize>) {
        let Some(mut part) = self.part.take() else {
            return;
        };
        let told = last.is_some_and(|order| self.emit(conn, order).is_ok());
        part.end(if told { GOODBYE } else { Duration::ZERO });
    }

    /// Whether a call comes from the part.
    ///
    /// # Errors
    ///
    /// It comes from another client.
    pub fn is_caller(&self, caller: &str) -> Result<(), RpcError> {
        if caller == self.topic {
            return Ok(());
        }
        Err(RpcError::rejected(format!(
            "only {} calls this",
            self.topic
        )))
    }
}

/// The plugin of a part, as the part knows it.
pub struct Link {
    plugin: String,
    topic: &'static str,
}

impl Link {
    /// The plugin `plugin` of the part of a topic.
    #[must_use]
    pub fn new(plugin: &str, topic: &'static str) -> Self {
        Self {
            plugin: plugin.into(),
            topic,
        }
    }

    /// The event that [`Self::order`] reads.
    #[must_use]
    pub fn event(&self) -> String {
        event(&self.plugin, self.topic)
    }

    /// Calls the plugin and waits; none when it refuses or does not answer.
    pub fn say<T: DeserializeOwned>(&self, conn: &mut Conn, say: &impl Serialize) -> Option<T> {
        match conn.call_method(&self.plugin, self.topic, say) {
            Ok(answer) => Some(answer),
            Err(err) => {
                report(
                    self.topic,
                    &format!("{}.{}: {err}", self.plugin, self.topic),
                );
                None
            }
        }
    }

    /// What the plugin tells with an event; none for another event.
    #[must_use]
    pub fn order<O: DeserializeOwned>(&self, event: &Event) -> Option<O> {
        let Event::Emitted {
            event,
            client,
            data,
        } = event
        else {
            return None;
        };
        if *client != self.plugin || *event != self.event() {
            return None;
        }
        serde_json::from_value(data.clone())
            .inspect_err(|err| report(self.topic, &format!("{event}: {err}")))
            .ok()
    }

    /// Whether the plugin came back: it knows nothing of the part then.
    #[must_use]
    pub fn came(&self, event: &Event) -> bool {
        matches!(event, Event::ClientConnected { name } if *name == self.plugin)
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

    /// What the core refuses because the plugin emits too much waits and
    /// comes later in its order; of the states only the last one counts, and
    /// what the core never takes is dropped.
    #[test]
    fn a_part_hears_all_in_its_order_when_the_core_is_busy() {
        let core = crate::testing::FakeCore::start();
        let heard = core
            .record(|method, params| (method == "events.emit").then(|| params["data"].to_string()));
        let mut conn = core.connect("look");
        let mut host = Host::alone("look", "desk");
        assert_eq!(host.asked(1).unwrap(), json!(1));
        core.limit_next("events.emit");
        host.tell(&mut conn, 2, |state| state);
        assert!(host.behind());
        core.limit_next("events.emit");
        host.tell(&mut conn, 3, |state| state);
        core.limit_next("events.emit");
        host.order(&mut conn, &"key");
        assert!(host.behind());
        heard.lock().unwrap().clear();
        host.tell(&mut conn, 3, |state| state);
        assert!(!host.behind());
        assert_eq!(*heard.lock().unwrap(), ["3", "\"key\""]);
        core.refuse_next("events.emit");
        host.order(&mut conn, &"never");
        assert!(!host.behind());
    }

    /// A part that ended hears nothing until it asks again.
    #[test]
    fn a_part_that_ended_is_lost_until_it_asks() {
        let core = crate::testing::FakeCore::start();
        let mut conn = core.connect("look");
        let mut host = Host::of("look", "desk", "no-such-program", &[]);
        assert!(!host.is_lost(), "it starts");
        assert!(host.watch());
        assert!(host.is_lost());
        core.limit_next("events.emit");
        host.order(&mut conn, &"key");
        host.asked(1).unwrap();
        assert!(!host.is_lost() && !host.behind(), "it knows all");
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
