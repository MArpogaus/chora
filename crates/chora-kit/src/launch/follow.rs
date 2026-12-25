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
/// follows it until its window shows or it ends. A program that ends
/// without a failure and without a window is no error here: it may be a
/// command that needs none, or it handed its work to a running instance.
///
/// # Errors
///
/// The connection fails.
pub fn follow(
    conn: &mut Conn,
    launches: &mut Launches,
    command: &str,
    (name, token): (String, Option<String>),
) -> Result<(), ClientError> {
    conn.listen(&["surface.created"])?;
    let mut note = None;
    let mut changes = Vec::from_iter(launches.run(command, (name, token), Instant::now()));
    loop {
        changes.extend(launches.collect());
        changes.extend(launches.check(Instant::now()));
        for change in changes.drain(..) {
            say(conn, &mut note, &change);
        }
        if !launches.waits() {
            break;
        }
        if let Some(created) = (conn.next_event_timeout(LOOK)?).and_then(|e| Created::of(&e)) {
            launches.window(created.token.as_deref());
        }
    }
    clear(conn, &mut note);
    Ok(())
}

/// Shows a change in the place of the message before it, `note`. The one
/// that says that a program did not open stays when the follower goes.
fn say(conn: &mut Conn, note: &mut Option<u32>, change: &Change) {
    let failed = matches!(change, Change::Failed { .. });
    if matches!(change, Change::Done { .. }) {
        return clear(conn, note);
    }
    let (summary, body) = change.text();
    let shown = Notice {
        app: "launcher",
        icon: if failed { "dialog-error" } else { "" },
        summary: &summary,
        body: &body,
        expire_ms: -1,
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
