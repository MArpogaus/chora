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

/// How long after the menu opened a press near its door closes nothing: it
/// is the second one of a double click there.
const DOUBLE: Duration = Duration::from_millis(400);

/// How far, in logical pixels, the second press of a double click may lie
/// from the first one.
const NEAR: f64 = 16.0;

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
    let (door, opened) = (super::door(), Instant::now());
    close_at_a_press(
        || conn.next_event_timeout(LOOK),
        || ended.try_recv() != Err(TryRecvError::Disconnected),
        super::dismiss,
        |node, at| opened.elapsed() < DOUBLE && is_at_the_door(door, &outputs, node, at),
    )
}

/// Whether a press `at` a place of the area `node` lies where the person
/// pressed the door. A look tells the door on its screen or in the scene,
/// where the screens stand side by side. A menu that a key opened has none.
fn is_at_the_door(
    door: Option<[f64; 2]>,
    outputs: &[OutputInfo],
    node: &str,
    [x, y]: [f64; 2],
) -> bool {
    let Some([door_x, door_y]) = door else {
        return false;
    };
    let near = |[left, top]: [f64; 2]| (x + left - door_x).hypot(y + top - door_y) <= NEAR;
    let screen = (outputs.iter()).find(|output| node == area(&output.name));
    near([0.0; 2]) || screen.is_some_and(|output| near(output.position.map(f64::from)))
}

/// The id of the clear area over a screen.
fn area(output: &str) -> String {
    format!("{AREA}{output}-{}", std::process::id())
}

/// The clear area over each screen that a person sees.
fn areas(outputs: &[OutputInfo]) -> Vec<Command> {
    (outputs.iter())
        .filter(|output| output.is_virtual != Some(true))
        .map(|output| Command::Create {
            id: area(&output.name),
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
/// first one that is not the second of a double click, as `again` says. A
/// menu that is not up yet is closed as soon as it is.
fn close_at_a_press(
    mut next: impl FnMut() -> Result<Option<Event>, ClientError>,
    shown: impl Fn() -> bool,
    mut close: impl FnMut() -> bool,
    again: impl Fn(&str, [f64; 2]) -> bool,
) -> Result<(), ClientError> {
    let mut left = false;
    while shown() {
        let pressed = match next()? {
            Some(Event::PointerPressed { node, position, .. }) => Some((node, position)), // injected: any press leaves the menu, a test's too
            _ => None,
        };
        left |= pressed.is_some_and(|(node, at)| !again(&node, at));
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

    /// Runs the watch over a press at each of these places, one for each
    /// look, and answers how often it closed the menu; the menu is up from
    /// the look `up` on, and the door stood at 40, 20.
    fn closed(presses: &[[f64; 2]], up: usize) -> usize {
        let presses = RefCell::new(presses.iter());
        let (looks, closed) = (Cell::new(0), Cell::new(0));
        let next = || {
            looks.set(looks.get() + 1);
            let event = presses.borrow_mut().next().map(|at| {
                let event = json!({"event": "pointer.pressed", "node": "a", "button": 272,
                    "position": at, "injected": true});
                serde_json::from_value(event).unwrap()
            });
            Ok(event)
        };
        let close = || {
            let is_up = looks.get() >= up;
            closed.set(closed.get() + usize::from(is_up));
            is_up
        };
        let again = |node: &str, at| is_at_the_door(Some([40.0, 20.0]), &[], node, at);
        close_at_a_press(next, || looks.get() < 6, close, again).unwrap();
        closed.get()
    }

    /// The Power menu of mc and the construct stayed after a click on
    /// another door, and took what the person typed next. Later it still did
    /// so for a click right after it opened: only the second press on its
    /// own door is no such click.
    #[test]
    fn a_press_beside_the_menu_closes_it_at_once() {
        assert_eq!(closed(&[[300.0, 200.0]], 0), 1);
        assert_eq!(closed(&[[300.0, 200.0]], 4), 1, "it comes up late");
        assert_eq!(closed(&[[43.0, 18.0]], 0), 0, "a double click");
        assert_eq!(closed(&[[43.0, 18.0], [90.0, 20.0]], 0), 1, "another door");
        assert_eq!(closed(&[], 0), 0, "nobody pressed");
    }

    /// The door of a menu on the second screen is told in the scene, where
    /// that screen stands beside the first; a menu of a key has no door.
    #[test]
    fn the_door_is_found_on_its_screen() {
        let mut second = crate::testing::output("DP-2");
        second.position = [1920, 0];
        let outputs = [crate::testing::output("DP-1"), second];
        let at = |door, screen| is_at_the_door(door, &outputs, &area(screen), [40.0, 20.0]);
        assert!(at(Some([1962.0, 20.0]), "DP-2"));
        assert!(!at(Some([1962.0, 20.0]), "DP-1"));
        assert!(at(Some([42.0, 20.0]), "DP-2"), "told on its screen");
        assert!(!at(None, "DP-1"), "a key");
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
