//! What the core keeps for each Wayland client.

use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU32, Ordering},
};

use chora_scene::ipc::Capability;
use smithay::{
    reexports::wayland_server::backend::{ClientData, ClientId, DisconnectReason},
    wayland::{compositor::CompositorClientState, security_context::SecurityContext},
};

use crate::{ended::Ended, state::State};

/// Data of a Wayland client.
#[derive(Default)]
pub struct ClientState {
    /// Where the client says that it ended.
    pub ended: Ended,
    pub compositor_state: CompositorClientState,
    /// The log named the client for too many popups.
    pub flooded: AtomicBool,
    /// How many surfaces the client has.
    pub surfaces: AtomicU32,
    /// The serial of the last key or button press that the client got.
    pub last_press: AtomicU32,
    /// The serial of the last key or button event, press or release, that
    /// the client got.
    pub last_input: AtomicU32,
    /// The sandbox of a client that connected through
    /// `wp-security-context-v1`.
    pub security_context: Option<SecurityContext>,
    /// The client name of the client socket that the client connected
    /// through (D33).
    pub name: Option<String>,
    /// The grants of that name when the client connected.
    pub granted: Vec<Capability>,
    /// Whether the client connected while the session was locked.
    pub behind_lock: bool,
    /// The place of the client among the clients of its socket; held for
    /// its drop.
    pub _slot: Option<Slot>,
}

/// A place among the Wayland clients of a client socket; it frees itself
/// when the client goes.
#[derive(Debug)]
pub struct Slot(pub Arc<AtomicU32>);

impl Drop for Slot {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

impl ClientData for ClientState {
    fn disconnected(&self, client: ClientId, _reason: DisconnectReason) {
        self.ended.push(client);
    }
}

impl State {
    /// The data of a new client of the main socket.
    pub fn new_client(&self) -> ClientState {
        ClientState {
            ended: self.ended.clone(),
            behind_lock: self.lock.is_some(),
            ..ClientState::default()
        }
    }
}
