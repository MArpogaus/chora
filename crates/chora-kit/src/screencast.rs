//! The screencast door (playbook beat 2): `screencast.start`,
//! `screencast.stop` and `screencast.state`, the three methods that a look
//! exports for the recorder of the shared script `screencast.sh`
//! (wf-recorder, a critical notice as the sign while it records). A look
//! only forwards the call: the script owns the state, so that a key, the
//! voice agent and a click on a card all see the same recording.
//!
//! `screencast.start` is privileged: it records the screen, so the voice
//! agent and a helper ask the person first (docs/voice.md section 5).
//! `screencast.stop` and `screencast.state` are not: ending a recording
//! is always safe, and by voice it must work without a question.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use crate::conn::Conn;
use crate::notice::{self, Notice, Urgency};
use crate::words::{Language, Word};
use crate::{runtime, shared};
use chora_scene::ipc::{ExportMethod, RpcError};

use serde::Serialize;
use serde_json::{Value, json};

/// The method that starts a recording.
pub const START: &str = "screencast.start";
/// The method that ends a recording.
pub const STOP: &str = "screencast.stop";
/// The method that tells whether a recording runs.
pub const STATE: &str = "screencast.state";

/// What a recording is: whether one runs, and its file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct State {
    /// Whether the recorder runs.
    pub recording: bool,
    /// The file that is written, or that the stop completed.
    pub file: Option<String>,
}

impl State {
    /// The state that a line of the script says: `recording FILE`,
    /// `saved FILE` or `idle`.
    #[must_use]
    pub fn of_line(line: &str) -> Self {
        let line = line.trim();
        match line.split_once(' ') {
            Some(("recording", file)) => Self {
                recording: true,
                file: Some(file.into()),
            },
            Some(("saved", file)) => Self {
                recording: false,
                file: Some(file.into()),
            },
            _ => Self::default(),
        }
    }
}

/// The exports of the three methods. `screencast.start` is privileged.
#[must_use]
pub fn methods() -> Vec<ExportMethod> {
    vec![
        runtime::privileged(
            [
                "Shall I record the screen?",
                "Soll ich den Bildschirm aufnehmen?",
            ],
            runtime::method(
                START,
                "Starts a screencast of the screen into a video file, with a sign on the screen \
             while it records. The person is asked first.",
                json!({}),
                &[],
            ),
        ),
        runtime::method(
            STOP,
            "Ends the screencast; answers the file.",
            json!({}),
            &[],
        ),
        runtime::method(
            STATE,
            "Answers whether a screencast runs, and its file.",
            json!({}),
            &[],
        ),
    ]
}

/// Runs the shared script for a method and answers the state.
///
/// # Errors
///
/// An error when no folder has the script, when it cannot start, or when
/// `screencast.start` fails (no recorder, no sign); the line that the
/// script wrote on its error output is the reason.
pub fn call(method: &str) -> Result<State, RpcError> {
    let action = match method {
        START => "start",
        STOP => "stop",
        STATE => "state",
        _ => {
            return Err(RpcError::new(
                RpcError::METHOD_NOT_FOUND,
                format!("no method {method}"),
            ));
        }
    };
    let command = shared::command("screencast", &[action])
        .ok_or_else(|| rejected("the shared script screencast.sh is not installed"))?;
    run(&command, action)
}

/// The action that ends a recording: its signal is sent at once, the file
/// is closed by the script a moment later.
const STOP_ACTION: &str = "stop";

/// How long a call waits for the script. A look serves frames and keys on
/// one thread, so a script that takes longer is left to finish by itself.
const WAIT: Duration = Duration::from_millis(900);

fn run(command: &str, action: &str) -> Result<State, RpcError> {
    let mut child = Command::new("sh")
        .args(["-c", command])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| rejected(&format!("screencast.sh: {e}")))?;
    let until = Instant::now() + WAIT;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < until => std::thread::sleep(Duration::from_millis(10)),
            Ok(None) => {
                std::thread::spawn(move || child.wait());
                if action == STOP_ACTION {
                    return Ok(State::default());
                }
                return Err(rejected(&format!(
                    "screencast.sh {action} is still working; ask for the state again"
                )));
            }
            Err(e) => return Err(rejected(&format!("screencast.sh: {e}"))),
        }
    };
    let (mut out, mut err) = (String::new(), String::new());
    if let Some(mut pipe) = child.stdout.take() {
        let _ = pipe.read_to_string(&mut out);
    }
    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_string(&mut err);
    }
    if !status.success() && action != "state" {
        return Err(rejected(err.trim()));
    }
    Ok(State::of_line(out.lines().last().unwrap_or_default()))
}

/// The answer of a call, for a method of a look.
///
/// # Errors
///
/// See [`call`].
pub fn answer(method: &str) -> Result<Value, RpcError> {
    Ok(serde_json::to_value(call(method)?).unwrap_or(Value::Null))
}

/// The voice agent, which sends the helper its task.
const VOICE: &str = "voice";

/// What a look asks a helper to do when the person starts the recording.
fn task(client: &str) -> String {
    format!(
        "Please record a screencast of the screen: ask me first, then start it with the \
         screencast tool of {client} and tell me the file. I stop it with the key \
         Super+Shift+Print or by voice."
    )
}

/// The name of the first helper that the voice agent lists, if one runs.
fn first_helper(conn: &mut Conn) -> Option<String> {
    let listed: Value = conn
        .call_agent(VOICE, "agent", json!({"tool": "agent_list"}))
        .ok()?;
    let text = listed.as_str()?;
    let agents = text
        .split(';')
        .find_map(|part| part.trim().strip_prefix("agents:"))?;
    let name = agents.split('(').next()?.trim();
    (!name.is_empty() && name != "none").then(|| name.to_owned())
}

/// Asks a helper to record: it asks the person before it acts. `helper`
/// is the helper the look knows, else the first the voice agent lists.
/// A notice says what did not work.
pub fn ask(conn: &mut Conn, helper: Option<String>) {
    let Some(name) = helper.or_else(|| first_helper(conn)) else {
        say(conn, Word::NoHelper.text(Language::of_session()));
        return;
    };
    let say_task = json!({"tool": "agent_say", "name": name, "text": task(conn.name())});
    if let Err(err) = conn.call_agent::<Value>(VOICE, "agent", say_task) {
        tracing::warn!("screencast: agent_say {name}: {err}");
        say(conn, Word::ScreencastNoAnswer.text(Language::of_session()));
    }
}

/// The key of the screencast in every look: Stop ends a recording at once,
/// else a helper is asked.
pub fn key(conn: &mut Conn) {
    match call(STATE) {
        Ok(state) if state.recording => {
            if let Err(err) = call(STOP) {
                say(conn, &err.message);
            }
        }
        _ => ask(conn, None),
    }
}

/// A critical notice of the screencast.
pub fn say(conn: &mut Conn, body: &str) {
    let notice = Notice {
        app: "screencast",
        icon: "",
        summary: Word::ScreencastNotice.text(Language::of_session()),
        body,
        expire_ms: 0,
        urgency: Urgency::Critical,
    };
    notice::show_or_log(conn, None, &notice);
}

fn rejected(reason: &str) -> RpcError {
    RpcError::new(RpcError::REJECTED, reason)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// dj3a-16, dj2-8: the task that the helper chat and the task card show
    /// is plain words: no dotted method name, no path, no flag.
    #[test]
    fn the_task_of_a_helper_is_plain_words() {
        let text = task("mc");
        for word in text.split_whitespace() {
            let word = word.trim_end_matches(['.', ',', ':']);
            assert!(
                !word.contains('.') && !word.starts_with('/') && !word.starts_with("--"),
                "{text}"
            );
        }
        assert!(text.contains("screencast") && text.contains("mc"), "{text}");
    }

    #[test]
    fn a_script_that_sleeps_does_not_hold_the_caller() {
        let start = std::time::Instant::now();
        let answer = run("sleep 3; echo idle", "stop");
        assert!(
            start.elapsed() < Duration::from_secs(1),
            "{:?}",
            start.elapsed()
        );
        assert_eq!(answer, Ok(State::default()));
        assert!(run("sleep 3", "start").is_err());
    }

    #[test]
    fn the_lines_of_the_script_are_states() {
        assert_eq!(
            State::of_line("recording /v/a b.mp4\n"),
            State {
                recording: true,
                file: Some("/v/a b.mp4".into())
            }
        );
        assert_eq!(
            State::of_line("saved /v/a.mp4"),
            State {
                recording: false,
                file: Some("/v/a.mp4".into())
            }
        );
        assert_eq!(State::of_line("idle"), State::default());
        assert_eq!(State::of_line(""), State::default());
    }

    #[test]
    fn only_the_start_is_privileged() {
        let privileged: Vec<(String, bool)> = methods()
            .into_iter()
            .map(|m| match m {
                ExportMethod::Described(d) => (d.name, d.privileged),
                ExportMethod::Plain(n) => (n, false),
            })
            .collect();
        assert_eq!(
            privileged,
            [
                (START.to_owned(), true),
                (STOP.to_owned(), false),
                (STATE.to_owned(), false)
            ]
        );
    }

    #[test]
    fn the_checkout_has_the_script() {
        assert!(shared::command("screencast", &["state"]).is_some());
    }

    #[test]
    fn an_unknown_method_is_refused() {
        assert!(call("screencast.pause").is_err());
    }
}
