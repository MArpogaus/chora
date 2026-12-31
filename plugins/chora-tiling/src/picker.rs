//! The scrim and the fuzzel of the pickers that the bar starts (the Looks menu, the Apps launcher): a press outside or a switch of
//! workspace ends the picker (ti-63, ti-65).

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::{NAME, close_key_list, closer::AGAIN, keys, launch_conn, looks};
use chora_kit::conn::Conn;
use chora_scene::{Command, Event, NodeKind, OutputInfo};

use serde_json::{Value, json};

/// The prefix of the clear areas beside a picker; the name of the output
/// and the number of the process follow, so that a picker which opens while
/// another one closes draws its own.
pub(crate) const SCRIM: &str = "picker-scrim-";

/// The file of the runtime directory with the door of the open picker, when
/// it opened, and the process that has its fuzzel; empty without a picker.
const LAST: &str = "picker";

/// Whether a launch is that of a door with a menu: the Looks menu, or the
/// power menu or the Apps list, a fuzzel, without arguments. With one the
/// power script acts at once: a lock never closes a menu instead.
pub(crate) fn is_door(program: &str, rest: &[String]) -> bool {
    program == "looks" || (matches!(program, "power" | "fuzzel") && rest.is_empty())
}

/// Whether the door `name` was pressed again: its open picker closes, and
/// one that opened just now stays, so that a double click opens one menu.
/// Else the door opens now, and the key list closes.
pub(crate) fn toggled(name: &str) -> bool {
    let now = since_epoch();
    if let Some((at, process)) = last_of(&last(), name) {
        let again = now.abs_diff(Duration::from_millis(at)) < AGAIN;
        if again || process.is_some_and(close_fuzzel_of) {
            return true;
        }
    }
    note(name, now, None);
    close_key_list();
    false
}

/// The variable with the door for the fuzzels that a script starts: the
/// power menu, and then its question.
const DOOR_ENV: &str = "CHORA_PICKER_DOOR";

/// What `power.sh` gets of tiling: its menu, its locker and the door.
pub(crate) const POWER_ENV: [(&str, &str); 3] = [
    ("CHORA_MENU", "chora-tiling --launch fuzzel"),
    ("CHORA_LOCKER", "chora-tiling --launch swaylock"),
    (DOOR_ENV, "power"),
];

/// This process shows a picker of its door, or of the last one. It says so
/// before the picker opens: after [`note_end`] of one that ended at once the
/// note would stay, and the next press would be the second one of a double click.
pub(crate) fn note_open() {
    let last = last();
    let door = std::env::var(DOOR_ENV).ok();
    let name = door.as_deref().or_else(|| last.split(' ').next());
    if let Some(name) = name.filter(|name| !name.is_empty()) {
        note(name, since_epoch(), Some(std::process::id()));
    }
}

/// The picker of this process ended: its door opens it again at once. The
/// note of a door that was pressed meanwhile stays.
pub(crate) fn note_end() {
    let last = last();
    let mine = last.split(' ').next().and_then(|name| last_of(&last, name));
    if mine.is_some_and(|(_, process)| process == Some(std::process::id())) {
        let _ = chora_kit::runtime_file("chora-tiling", LAST, "");
    }
}

/// What the file says of the door `name`: the time and the process.
fn last_of(last: &str, name: &str) -> Option<(u64, Option<u32>)> {
    let mut words = last.split(' ');
    words.next().filter(|word| *word == name)?;
    let at = words.next()?.parse().ok()?;
    Some((at, words.next().and_then(|word| word.parse().ok())))
}

fn since_epoch() -> Duration {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
}

fn last() -> String {
    let file = chora_scene::paths::runtime_subdir("chora-tiling").map(|dir| dir.join(LAST));
    file.and_then(std::fs::read_to_string).unwrap_or_default()
}

fn note(name: &str, at: Duration, process: Option<u32>) {
    let process = process.map_or_else(String::new, |id| format!(" {id}"));
    let text = format!("{name} {}{process}", at.as_millis());
    let _ = chora_kit::runtime_file("chora-tiling", LAST, &text);
}

/// The output of a clear area beside a picker.
pub(crate) fn output_of(node: &str) -> Option<&str> {
    let (output, _) = node.strip_prefix(SCRIM)?.rsplit_once('-')?;
    Some(output)
}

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
    close_fuzzel_of(std::process::id());
}

/// Ends the fuzzel that a process started; false when it has none.
fn close_fuzzel_of(process: u32) -> bool {
    std::process::Command::new("pkill")
        .args(["-P", &process.to_string(), "fuzzel"])
        .status()
        .is_ok_and(|status| status.success())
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
    note_open();
    std::thread::scope(|scope| {
        scope.spawn(|| {
            close_when_left(|| !asked.load(Ordering::Relaxed));
        });
        let answer = ask();
        note_end();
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

    use super::{current_of_many, is_door, last_of};

    #[test]
    fn a_lock_is_no_second_press_of_the_power_menu() {
        assert!(is_door("power", &[]));
        assert!(!is_door("power", &["lock".to_owned()]));
        assert!(!is_door("fuzzel", &["--dmenu".to_owned()]));
    }

    #[test]
    fn the_last_picker_has_a_door_a_time_and_a_process() {
        assert_eq!(last_of("power 5100 77", "power"), Some((5100, Some(77))));
        assert_eq!(last_of("power 5100", "power"), Some((5100, None)));
        assert_eq!(last_of("power 5100 77", "looks"), None, "another door");
        assert_eq!(last_of("", "power"), None);
    }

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
