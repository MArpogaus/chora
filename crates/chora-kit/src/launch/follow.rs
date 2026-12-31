//! A start from the program list, followed to its window: the list serves
//! every look, so each says in the same way that a program is slow or did
//! not open.

use std::time::{Duration, Instant};

use chora_scene::ipc::ClientError;

use super::{Change, Launches};
use crate::{
    conn::Conn,
    notice::{self, Notice, Urgency},
    wm::Created,
};

/// The time between two looks at the start.
const LOOK: Duration = Duration::from_millis(200);

/// Starts `command` as the app `name` with the activation `token` and
/// follows it until its window shows or it ends. A typed command that ends
/// without a failure and without a window is no error: it may need none.
/// A `row` of the list is a program with a window, so it did not open when
/// none shows within [`super::HAND_OVER`], unless it has one already, to
/// which it handed its work.
///
/// # Errors
///
/// The connection fails.
pub fn follow(
    conn: &mut Conn,
    launches: &mut Launches,
    command: &str,
    (name, token): (String, Option<String>),
    row: bool,
) -> Result<(), ClientError> {
    conn.listen(&["surface.created"])?;
    let mut note = None;
    let mut handed = None;
    let mut changes = Vec::from_iter(launches.run(command, (name, token), Instant::now()));
    loop {
        tell(
            conn,
            (launches, &mut note),
            std::mem::take(&mut changes),
            row,
        );
        let ended = !launches.waits();
        if ended && !(row && launches.open()) {
            break;
        }
        if ended && *handed.get_or_insert_with(|| has_window(conn, command)) {
            break;
        }
        if let Some(created) = (conn.next_event_timeout(LOOK)?).and_then(|e| Created::of(&e)) {
            launches.window(created.token.as_deref());
        }
    }
    clear(conn, &mut note);
    Ok(())
}

/// Says `changes` and what became of the start since the last look.
fn tell(
    conn: &mut Conn,
    (launches, note): (&mut Launches, &mut Option<u32>),
    mut changes: Vec<Change>,
    row: bool,
) {
    changes.extend(launches.collect());
    changes.extend(launches.check(Instant::now()));
    for change in changes {
        say(conn, note, (&change, row));
        match (&change, &*note) {
            (Change::Failed { .. }, _) => crate::launcher::tell_no_window(conn),
            (Change::Starting { token, .. }, Some(id)) => launches.noted(token, *id),
            _ => {}
        }
    }
}

/// Whether a window of the program of `command` shows: its app id holds
/// the name of the program, or the command holds the app id.
fn has_window(conn: &mut Conn, command: &str) -> bool {
    let program = super::program_name(command).to_lowercase();
    let command = command.to_lowercase();
    let windows = conn.query("kind:surface").unwrap_or_default();
    let mut ids = (windows.iter()).filter_map(|w| w.surface.as_ref()?.app_id.as_deref());
    ids.any(|id| {
        let id = id.to_lowercase();
        !id.is_empty() && (id.contains(&program) || command.contains(&id))
    })
}

/// Shows a change in the place of the message before it, `note`. The one
/// that says that a program did not open stays when the follower goes. The
/// one that a `row` starts has no end: its window or its own end takes it
/// away. A typed command may never show a window, so its message ends.
fn say(conn: &mut Conn, note: &mut Option<u32>, (change, row): (&Change, bool)) {
    let failed = matches!(change, Change::Failed { .. });
    if matches!(change, Change::Done { .. }) {
        return clear(conn, note);
    }
    let waits = row && matches!(change, Change::Starting { .. });
    let (summary, body) = change.text();
    let shown = Notice {
        app: "launcher",
        icon: if failed { "dialog-error" } else { "" },
        summary: &summary,
        body: &body,
        expire_ms: if waits { 0 } else { -1 },
        urgency: Urgency::Normal,
    };
    let id = notice::show_or_log(conn, note.take(), &shown);
    *note = id.filter(|_| !failed);
}

/// Takes the message away.
fn clear(conn: &mut Conn, note: &mut Option<u32>) {
    if let Some(id) = note.take()
        && let Err(err) = notice::dismiss(conn, id)
    {
        eprintln!("launcher: notice {id}: {err}");
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use serde_json::json;

    use super::{super::Answer, *};
    use crate::testing::FakeCore;

    /// The window of a slow program came without the token of its start, as
    /// that of an X11 program does, and the message stayed on the screen
    /// for as long as the program ran.
    #[test]
    fn a_window_without_a_token_ends_the_message_of_a_slow_start() {
        let core = FakeCore::start();
        core.answer_with(notice::SHOW, json!({"id": 7}));
        let calls = core.record(|_, params| {
            let method = params["method"].as_str()?;
            method.starts_with("notify.").then(|| method.to_owned())
        });
        let mut rt: crate::runtime::Runtime<()> = core.runtime(crate::launcher::CLIENT);
        let me = Answer {
            token: "t-1".into(),
            pid: Some(std::process::id()),
            unit: None,
        };
        let mut launches = Launches::with_starter(Arc::new(move |_, _| Some(me.clone())));
        let start = ("Slow".to_owned(), None);
        let long_ago = Instant::now()
            .checked_sub(super::super::SHOW_AFTER)
            .unwrap();
        assert_eq!(launches.run("true", start, long_ago), None);
        let mut note = None;
        while note.is_none() {
            tell(&mut rt.conn, (&mut launches, &mut note), Vec::new(), true);
        }
        launches.window(None);
        tell(&mut rt.conn, (&mut launches, &mut note), Vec::new(), true);
        assert_eq!(*calls.lock().unwrap(), [notice::SHOW, notice::CLOSE]);
        assert!(launches.waits(), "the program runs on");
    }

    /// A look waited a minute for the window of a program that did not
    /// start, and took the next window of any other for it.
    #[test]
    fn a_program_that_does_not_open_is_told_to_the_look() {
        let core = FakeCore::start();
        let told = core.record(|method, params| {
            (method == "events.emit").then(|| params["event"].as_str().unwrap_or("").to_owned())
        });
        let mut rt: crate::runtime::Runtime<()> = core.runtime(crate::launcher::CLIENT);
        let start = ("Probe".to_owned(), None);
        let mut launches = Launches::new();
        let command = "chora-probe-that-does-not-exist";
        follow(&mut rt.conn, &mut launches, command, start, false).unwrap();
        let told = told.lock().unwrap();
        assert!(
            told.iter().any(|e| e == crate::launcher::NO_WINDOW),
            "{told:?}"
        );
    }
}
