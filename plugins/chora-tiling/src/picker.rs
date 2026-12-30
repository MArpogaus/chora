//! The scrim and the fuzzel of the pickers that the bar starts (the Looks menu, the Apps launcher): a press outside or a switch of
//! workspace ends the picker (ti-63, ti-65).

use crate::{NAME, keys, launch_conn, looks};
use chora_kit::conn::Conn;
use chora_scene::{Command, Event, NodeKind, OutputInfo};

use serde_json::{Value, json};

/// The prefix of the clear areas beside a picker; the name of the output
/// and the number of the process follow, so that a picker which opens while
/// another one closes draws its own.
pub(crate) const SCRIM: &str = "picker-scrim-";

/// The command line of a fuzzel with the screen where the person works, as
/// tiling knows it: the core cannot tell a screen without a window from its
/// keyboard. Another program, and one screen, need no name.
pub(crate) fn on_current_screen(mut line: Vec<String>) -> Vec<String> {
    if line.first().is_none_or(|program| program != "fuzzel") {
        return line;
    }
    let tags = launch_conn().map(|mut conn| tags(&mut conn));
    if let Some(name) = tags.ok().as_ref().and_then(current_of_many) {
        line.splice(1..1, ["--output".to_owned(), name.to_owned()]);
    }
    line
}

/// The name of the current output in an answer of `get_tags` that has more
/// than one.
fn current_of_many(tags: &Value) -> Option<&str> {
    let outputs = tags["outputs"].as_array().filter(|all| all.len() > 1)?;
    outputs.iter().find(|output| output["focused"] == true)?["name"].as_str()
}

/// The tags of every output, or null when tiling does not answer.
fn tags(conn: &mut Conn) -> Value {
    let params = json!({"client": NAME, "method": "get_tags", "params": {}});
    conn.call_within("methods.call", params, std::time::Duration::from_secs(1))
        .unwrap_or_default()
}

/// Ends the fuzzel that this process started.
pub(crate) fn close_fuzzel() {
    let me = std::process::id().to_string();
    let _ = std::process::Command::new("pkill")
        .args(["-P", &me, "fuzzel"])
        .status();
}

/// Waits while `running` and closes the fuzzel when the picker (the Looks menu,
/// the Apps launcher) is left: a press
/// anywhere on the screen outside it and the bar (a clear rect over each
/// output takes the press, as the scrim of the key list does) or a
/// switch to another workspace. Escape and a row end it as before. The
/// rects go with the connection. Without a connection it only waits
/// (ti-63, ti-65).
pub(crate) fn close_when_left(mut running: impl FnMut() -> bool) {
    let Ok(mut conn) = launch_conn() else {
        return;
    };
    if conn.listen(&["pointer.pressed"]).is_err() {
        return;
    }
    let outputs = conn.outputs().unwrap_or_default();
    let wanted = chora_kit::system::load().appearance.zoom();
    let scrim = |output: &OutputInfo| {
        let size = output.size.map(f64::from);
        Command::Create {
            id: format!("{SCRIM}{}-{}", output.name, std::process::id()),
            kind: NodeKind::Rect,
            parent: format!("screen:{}", output.name),
            props: keys::scrim(size, keys::bar_zoom(wanted, size[0])),
        }
    };
    if conn.apply(outputs.iter().map(scrim).collect()).is_err() {
        return;
    }
    let view = |conn: &mut Conn| looks::view(&tags(conn));
    let shown = view(&mut conn);
    while running() {
        let pressed = matches!(
            conn.next_event_timeout(std::time::Duration::from_millis(150)),
            Ok(Some(Event::PointerPressed { .. })) // injected: any press leaves the picker, a test's too
        );
        if pressed || view(&mut conn) != shown {
            close_fuzzel();
        }
    }
}

/// Runs `ask` (it shows a picker of fuzzel) and closes the fuzzel of this
/// process when the picker is left, as [`close_when_left`] says (ti-65).
pub(crate) fn ask_while_watched<T: Send>(ask: impl FnOnce() -> T + Send) -> T {
    use std::sync::atomic::{AtomicBool, Ordering};
    let asked = AtomicBool::new(false);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            close_when_left(|| !asked.load(Ordering::Relaxed));
        });
        let answer = ask();
        asked.store(true, Ordering::Relaxed);
        answer
    })
}

/// Runs a fuzzel that asks for a script, as the power menu does, and closes
/// it when the person leaves it.
pub(crate) fn watched(mut fuzzel: std::process::Command) -> std::process::ExitCode {
    match ask_while_watched(|| fuzzel.status()) {
        Ok(status) if status.success() => std::process::ExitCode::SUCCESS,
        Ok(_) => std::process::ExitCode::FAILURE,
        Err(err) => crate::cannot_start("fuzzel", &err),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::current_of_many;

    /// A simulated user on two screens: the list of programs came up on the
    /// laptop while the person worked on the monitor.
    #[test]
    fn a_picker_names_the_current_screen_of_two() {
        let laptop = json!({"name": "eDP-1", "focused": false});
        let monitor = json!({"name": "DP-1", "focused": true});
        let both = json!({"outputs": [laptop, monitor]});
        assert_eq!(current_of_many(&both), Some("DP-1"));
        assert_eq!(current_of_many(&json!({"outputs": [monitor]})), None);
        assert_eq!(current_of_many(&json!(null)), None);
    }
}
