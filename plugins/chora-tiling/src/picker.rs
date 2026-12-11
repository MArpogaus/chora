//! The scrim and the fuzzel of the pickers that the bar starts (the Looks menu, the Apps launcher): a press outside or a switch of
//! workspace ends the picker (ti-63, ti-65).

use crate::{NAME, launch_conn, looks};
use chora_kit::conn::Conn;
use chora_scene::{Command, Event, NodeKind, PropsUpdate};

use serde_json::{Value, json};

/// Ends the fuzzel that this process started.
pub(crate) fn close_fuzzel() {
    let me = std::process::id().to_string();
    let _ = std::process::Command::new("pkill")
        .args(["-P", &me, "fuzzel"])
        .status();
}

/// Waits while `running` and closes the fuzzel when the picker (the Looks menu,
/// the Apps launcher) is left: a press
/// anywhere on the screen outside it (a clear rect over each output, below
/// the layers, takes the press as the scrim of the key list does) or a
/// switch to another workspace. Escape and a row end it as before. The
/// rects go with the connection. Without a connection it only waits
/// (ti-63, ti-65).
///
/// injected: any press leaves the picker, a test's too
pub(crate) fn close_when_left(mut running: impl FnMut() -> bool) {
    let Ok(mut conn) = launch_conn() else {
        return;
    };
    if conn.listen(&["pointer.pressed"]).is_err() {
        return;
    }
    let outputs = conn.outputs().unwrap_or_default();
    let scrims = outputs.iter().map(|output| Command::Create {
        id: format!("picker-scrim-{}", output.name),
        kind: NodeKind::Rect,
        parent: format!("screen:{}", output.name),
        props: PropsUpdate {
            size: Some(output.size.map(f64::from)),
            color: Some([0.0, 0.0, 0.0, 0.0]),
            ..PropsUpdate::default()
        },
    });
    let _ = conn.apply(scrims.collect());
    let view = |conn: &mut Conn| {
        let params = json!({"client": NAME, "method": "get_tags", "params": {}});
        conn.call_within::<_, Value>("methods.call", params, std::time::Duration::from_secs(1))
            .map(|tags| looks::view(&tags))
            .unwrap_or_default()
    };
    let shown = view(&mut conn);
    while running() {
        let pressed = matches!(
            conn.next_event_timeout(std::time::Duration::from_millis(150)),
            Ok(Some(Event::PointerPressed { .. }))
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
