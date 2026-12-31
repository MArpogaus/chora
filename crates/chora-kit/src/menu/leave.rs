//! A click beside a menu closes it. fuzzel holds the keyboard as long as it
//! shows and hears no click beside its box, so what a person typed after a
//! click elsewhere went into the menu.

use std::{
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};

use crate::conn::Conn;
use chora_scene::{Command, Event, NodeKind, OutputInfo, PropsUpdate, ipc::ClientError};

/// The prefix of the clear areas over the screens; the name of the screen
/// and the number of the process follow.
const AREA: &str = "menu-beside-";

/// How long after the menu opened a press closes nothing: it is the second
/// one of a double click on the door of the menu.
const DOUBLE: Duration = Duration::from_millis(400);

/// How often the end of the menu is looked for.
const LOOK: Duration = Duration::from_millis(50);

/// Shows a menu with `ask` and closes it at a press beside its box. A clear
/// area over each screen takes that press, so it does nothing else, on a
/// window, a pane, a face of a cube or nothing. The areas go with the menu.
/// Without a connection to the core the menu shows as it would alone.
pub(crate) fn while_shown<T>(ask: impl FnOnce() -> T) -> T {
    std::thread::scope(|scope| {
        let (shown, ended) = mpsc::channel::<()>();
        scope.spawn(move || {
            if let Err(err) = watch(&ended) {
                eprintln!("menu: a click beside it does not close it: {err}");
            }
        });
        let answer = ask();
        drop(shown);
        answer
    })
}

fn watch(ended: &Receiver<()>) -> Result<(), ClientError> {
    let mut conn = Conn::visit(&format!("menu-{}", std::process::id()))?;
    conn.listen(&["pointer.pressed"])?;
    let outputs = conn.outputs()?;
    conn.apply(areas(&outputs))?;
    close_at_a_press(
        || conn.next_event_timeout(LOOK),
        || ended.try_recv() != Err(TryRecvError::Disconnected),
        super::dismiss,
        Instant::now() + DOUBLE,
    )
}

/// The clear area over each screen that a person sees.
fn areas(outputs: &[OutputInfo]) -> Vec<Command> {
    (outputs.iter())
        .filter(|output| output.is_virtual != Some(true))
        .map(|output| Command::Create {
            id: format!("{AREA}{}-{}", output.name, std::process::id()),
            kind: NodeKind::Rect,
            parent: format!("screen:{}", output.name),
            props: PropsUpdate {
                size: Some(output.size.map(f64::from)),
                color: Some([0.0; 4]),
                ..PropsUpdate::default()
            },
        })
        .collect()
}

/// Reads the presses while `shown` and closes the menu with `close` at the
/// first one from `from` on. A menu that is not up yet is closed as soon as
/// it is.
fn close_at_a_press(
    mut next: impl FnMut() -> Result<Option<Event>, ClientError>,
    shown: impl Fn() -> bool,
    mut close: impl FnMut() -> bool,
    from: Instant,
) -> Result<(), ClientError> {
    let mut left = false;
    while shown() {
        let pressed = matches!(
            next()?,
            Some(Event::PointerPressed { .. }) // injected: any press leaves the menu, a test's too
        );
        left |= pressed && Instant::now() >= from;
        if left && close() {
            left = false;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::{Cell, RefCell};

    use serde_json::json;

    use super::*;

    /// Runs the watch over these events, one for each look, and answers how
    /// often it asked the menu to close; the menu is up from the look
    /// `up` on.
    fn closed(events: &[&str], from: Instant, up: usize) -> usize {
        let events = RefCell::new(events.iter());
        let (looks, closed) = (Cell::new(0), Cell::new(0));
        let next = || {
            looks.set(looks.get() + 1);
            let event = events.borrow_mut().next().map(|name| {
                let event = json!({"event": name, "node": "menu-beside-DP-1-7", "button": 272,
                    "position": [5.0, 5.0], "injected": true});
                serde_json::from_value(event).unwrap()
            });
            Ok(event)
        };
        let close = || {
            let is_up = looks.get() >= up;
            closed.set(closed.get() + usize::from(is_up));
            is_up
        };
        close_at_a_press(next, || looks.get() < 6, close, from).unwrap();
        closed.get()
    }

    /// The Power menu of mc and the construct stayed after a click on
    /// another door, and took what the person typed next.
    #[test]
    fn a_press_beside_the_menu_closes_it() {
        let now = Instant::now();
        assert_eq!(closed(&["pointer.pressed"], now, 0), 1);
        assert_eq!(closed(&["pointer.pressed"], now, 4), 1, "it comes up late");
        assert_eq!(closed(&[], now, 0), 0, "nobody pressed");
        let soon = now + Duration::from_secs(600);
        assert_eq!(closed(&["pointer.pressed"], soon, 0), 0, "a double click");
    }

    /// The area covers each screen and none that only a cube shows.
    #[test]
    fn a_clear_area_covers_each_screen() {
        let mut face = crate::testing::output("cube-1");
        face.is_virtual = Some(true);
        let screen = crate::testing::output("DP-1");
        let size = screen.size.map(f64::from);
        let areas = areas(&[screen, face]);
        let [Command::Create { parent, props, .. }] = &areas[..] else {
            panic!("{areas:?}");
        };
        assert_eq!(parent, "screen:DP-1");
        assert_eq!((props.size, props.color), (Some(size), Some([0.0; 4])));
    }
}
