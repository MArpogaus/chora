//! The end of Wayland clients: how much a client may leave unread before
//! it loses its connection, and the removal of its windows at once then.

use std::{
    rc::Rc,
    sync::{Arc, Mutex, PoisonError},
};

use smithay::reexports::wayland_server::backend::ClientId;

use crate::state::State;

/// The bytes of events that wait for a client that does not read, beside
/// what its socket holds. A move of the pointer takes 28 bytes, with
/// relative motion 60, so 4 MiB hold more than a minute of a mouse with
/// 1000 moves a second. A client with more unread events loses its
/// connection, so each connection costs the core at most this much memory.
pub const MAX_UNREAD: usize = 4 << 20;

/// The clients that ended and that the display still holds. Each client
/// has a share of the list and adds itself.
#[derive(Clone, Default)]
pub struct Ended(Arc<Mutex<Vec<ClientId>>>);

impl Ended {
    /// A client ended.
    pub fn push(&self, client: ClientId) {
        let mut ended = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        ended.push(client);
    }

    fn take(&self) -> Vec<ClientId> {
        std::mem::take(&mut *self.0.lock().unwrap_or_else(PoisonError::into_inner))
    }
}

impl State {
    /// Removes the clients that the core dropped while it sent events, and
    /// tells the log. The display removes them only when another client
    /// writes; until then their windows would stay as dead pictures.
    pub(crate) fn drop_ended_clients(&mut self) {
        let display = Rc::clone(&self.display);
        let Ok(mut display) = display.try_borrow_mut() else {
            return;
        };
        for id in self.ended.take() {
            let handle = self.display_handle.backend_handle();
            let Ok(credentials) = handle.get_client_credentials(id.clone()) else {
                continue;
            };
            let pid = credentials.pid;
            if let Some(name) = crate::process::running(pid) {
                tracing::warn!(pid, %name, "a program read no events for too long and lost its connection");
            }
            let _ = display.backend().dispatch_single_client(self, id);
            self.loop_signal.wakeup();
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;
    use smithay::backend::input::InputTime;

    use crate::testing::{
        Client, Core,
        wayland::{PointerEvent, Wayland},
    };

    /// A client with a window under the pointer that reads nothing while
    /// the pointer moves this often.
    fn moves_over_a_busy_client(moves: u32) -> (Core, Wayland, Client) {
        let mut core = Core::new();
        core.add_output("test-1", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        let window = wayland.toplevel(&mut core, "busy");
        wayland.attach(&mut core, &window, (400, 300));
        let mut wm = core.named("wm");
        let attach = json!({"commands": [{"attach": {"surface": "s1", "parent": "root"}}]});
        wm.ok(&mut core, "scene.apply", attach);
        for i in 0..moves {
            let to = (f64::from(i % 300) + 1.0, 20.0).into();
            crate::input::move_pointer(&mut core.state, to, InputTime::now());
            if i % 100 == 0 {
                core.dispatch();
            }
        }
        core.dispatch();
        (core, wayland, wm)
    }

    #[test]
    fn a_busy_client_keeps_its_window_while_the_pointer_moves_over_it() {
        let (mut core, mut wayland, _wm) = moves_over_a_busy_client(12_000);
        assert!(core.state.windows.contains_key("s1"), "the core dropped it");
        wayland.roundtrip(&mut core);
        let last = wayland.take_pointer_events().pop();
        let at = PointerEvent::Motion { at: (300.0, 20.0) };
        assert_eq!(last, Some(at), "the last move arrives");
    }

    #[test]
    fn a_client_that_never_reads_goes_at_once_with_a_warning() {
        let log = crate::testing::logged(|| {
            let (core, _wayland, _wm) = moves_over_a_busy_client(200_000);
            assert!(
                core.state.windows.is_empty(),
                "the window stays as a picture"
            );
        });
        let pid = format!("pid={}", std::process::id());
        assert!(
            log.contains("lost its connection") && log.contains(&pid),
            "{log}"
        );
    }
}
