//! The `FakeCore` script of `kit::launch` (slice KIT6): a look that
//! starts programs through a connection to the fake core and follows them
//! until their window maps. The programs are real processes of `sh`; the
//! clock of the look never advances, so a change that shows is no timeout.
#![allow(clippy::unwrap_used, reason = "a failure is a failed test")]

use std::{
    process::{Child, Command, Stdio},
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use chora_kit::{
    conn::Conn,
    launch::{self, Answer, Candidate, Change, Launches, Starter, Why},
    testing::FakeCore,
};
use chora_scene::SurfaceInfo;

/// The processes that the starter of the look started.
#[derive(Default)]
struct Children(Mutex<Vec<Child>>);

impl Drop for Children {
    fn drop(&mut self) {
        for child in self.0.lock().unwrap().iter_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// A look that starts its programs as `choractl run` does: the command
/// runs under `sh` with the token of the look, and the answer names the
/// token and the pid.
struct Look {
    conn: Conn,
    launches: Launches,
    _children: Arc<Children>,
    began: Instant,
}

impl Look {
    fn new(core: &FakeCore) -> Self {
        core.mint_tokens();
        let children = Arc::new(Children::default());
        let held = children.clone();
        let start: Starter = Arc::new(move |command, token| {
            let child = Command::new("sh")
                .args(["-c", command])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok()?;
            let pid = child.id();
            held.0.lock().unwrap().push(child);
            Some(Answer {
                token: token.unwrap_or("none").to_owned(),
                pid: Some(pid),
                unit: None,
            })
        });
        Self {
            conn: core.connect("look"),
            launches: Launches::with_starter(start),
            _children: children,
            began: Instant::now(),
        }
    }

    fn token(&mut self) -> String {
        self.conn.activation_token().unwrap()
    }

    fn run(&mut self, command: &str) -> String {
        let token = self.token();
        let candidate = (command.to_owned(), Some(token.clone()));
        let change = self.launches.run(command, candidate, self.began);
        assert_eq!(change, None, "{command} did not start");
        token
    }

    fn chain(&mut self, commands: [&str; 2]) -> String {
        let token = self.token();
        let chain = commands
            .iter()
            .zip(["writer", "gedit"])
            .map(|(command, name)| Candidate {
                name: name.into(),
                command: (*command).into(),
            })
            .collect();
        let changes =
            self.launches
                .run_chain("Notepad", (chain, None), Some(token.clone()), self.began);
        assert_eq!(changes, [], "the first editor started");
        token
    }

    /// The changes that the look hears at the start of its clock, once
    /// there are some.
    fn heard(&mut self) -> Vec<Change> {
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            let mut changes = self.launches.collect();
            changes.extend(self.launches.check(self.began));
            if !changes.is_empty() {
                return changes;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("no change within 5 s at the start of the clock");
    }

    /// What the look is told once the start that followed has served.
    fn told(&mut self) -> Vec<Change> {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let told = self.launches.collect();
            if !told.is_empty() || Instant::now() >= deadline {
                return told;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    fn mapped(&mut self, token: &str) -> Option<u32> {
        self.launches.window(Some(token))
    }
}

#[test]
fn a_program_that_exits_before_its_window_gives_exited_at_once() {
    let core = FakeCore::start();
    let mut look = Look::new(&core);
    look.run("exit 1");
    let changes = look.heard();
    assert!(
        matches!(
            changes.as_slice(),
            [Change::Failed {
                why: Why::Exited,
                ..
            }]
        ),
        "{changes:?}"
    );
    assert_eq!(look.launches.check(look.began), []);
}

#[test]
fn a_program_that_a_failed_exec_replaces_gives_exited_at_once() {
    let core = FakeCore::start();
    let mut look = Look::new(&core);
    look.run("exec false");
    let changes = look.heard();
    assert!(
        matches!(
            changes.as_slice(),
            [Change::Failed {
                why: Why::Exited,
                ..
            }]
        ),
        "{changes:?}"
    );
}

#[test]
fn an_editor_that_exits_before_its_window_gives_way_to_the_next_at_once() {
    let core = FakeCore::start();
    let mut look = Look::new(&core);
    let token = look.chain(["exit 1", "sleep 30"]);
    let changes = look.heard();
    assert!(
        matches!(changes.as_slice(), [Change::Done { note: None }]),
        "{changes:?}"
    );
    assert_eq!(look.mapped(&token), None);
    let told = look.told();
    assert_eq!(
        told.first().map(Change::text),
        Some((
            "Notepad opened with gedit".into(),
            "writer ended without a window.".into()
        )),
        "{told:?}"
    );
}

#[test]
fn a_launch_that_maps_a_window_ends_its_wait_and_closes_its_message() {
    let core = FakeCore::start();
    let mut look = Look::new(&core);
    let token = look.run("sleep 30");
    let late = look.began + Duration::from_secs(60);
    assert_eq!(look.mapped(&token), None);
    assert_eq!(look.launches.check(late), []);
    assert_eq!(look.launches.collect(), []);
}

#[test]
fn a_program_that_exits_after_its_window_is_no_failure() {
    let core = FakeCore::start();
    let mut look = Look::new(&core);
    let token = look.run("sleep 0.2");
    assert_eq!(look.mapped(&token), None);
    std::thread::sleep(Duration::from_millis(500));
    assert_eq!(look.launches.collect(), []);
    assert_eq!(look.launches.check(look.began), []);
}

/// Round 2 of the simulated users (12-25): a program from the list that
/// did not open said nothing, and a slow one looked the same. The list
/// follows what it starts: a failure is a notice that stays, a slow start
/// one that goes, and a command that a person typed and that needs no
/// window says nothing.
#[test]
fn the_list_says_that_a_program_is_slow_or_did_not_open() {
    assert_eq!(said("exit 3", false, None), ["Cannot open Writer"]);
    assert_eq!(said("true", false, None), [""; 0]);
    assert_eq!(
        said("sleep 2.3", false, None),
        ["Starting Writer", "closed"]
    );
}

/// A program of the list has a window: one that ends without a failure and
/// without a window did not open (an X11 program without an X server).
/// Where the program has a window already, it has handed its work to that.
#[test]
fn a_program_of_the_list_that_ends_without_a_window_did_not_open() {
    assert_eq!(said("true", true, None), ["Cannot open Writer"]);
    assert_eq!(
        said("true", true, Some("org.example.Other")),
        ["Cannot open Writer"]
    );
    assert_eq!(said("true", true, Some("org.example.True")), [""; 0]);
}

/// A program of the list still starts for as long as its window waits, so
/// its message has no end of its own; the one that it did not open takes
/// its place and ends. A typed command may never show a window, and its
/// message ends by itself.
#[test]
fn the_message_of_a_row_stays_until_its_program_shows_or_ends() {
    let ends = |row| -> Vec<(serde_json::Value, serde_json::Value)> {
        let calls = calls("sleep 2.3; exit 3", row, None);
        let two = |call: &serde_json::Value| {
            let params = &call["params"];
            (params["replaces"].clone(), params["expire_ms"].clone())
        };
        calls.iter().map(two).collect()
    };
    let [fresh, shown] = [serde_json::Value::Null, 7.into()];
    let failed = (shown, (-1).into());
    assert_eq!(ends(true), [(fresh.clone(), 0.into()), failed.clone()]);
    assert_eq!(ends(false), [(fresh, (-1).into()), failed]);
}

/// What the list tells about a start of `command`, as a row of the list or
/// as a typed command, while a window of the app `open` shows.
fn said(command: &str, row: bool, open: Option<&str>) -> Vec<String> {
    let line = |call: &serde_json::Value| {
        let summary = call["params"]["summary"].as_str().unwrap_or("closed");
        summary.to_owned()
    };
    calls(command, row, open).iter().map(line).collect()
}

/// The calls of the notification server for such a start.
fn calls(command: &str, row: bool, open: Option<&str>) -> Vec<serde_json::Value> {
    let core = FakeCore::start().selecting();
    core.answer_with(chora_kit::notice::SHOW, serde_json::json!({"id": 7}));
    if let Some(app_id) = open {
        let info = SurfaceInfo {
            app_id: Some(app_id.into()),
            ..SurfaceInfo::default()
        };
        core.model().lock().unwrap().scene.add_surface("s1", info);
    }
    let look = Look::new(&core);
    let start = ("Writer".to_owned(), None);
    let mut conn = look.conn;
    let mut launches = look.launches.with_hand_over(Duration::from_millis(300));
    launch::follow(&mut conn, &mut launches, command, start, row).unwrap();
    let model = core.model();
    model.lock().unwrap().called.clone()
}
