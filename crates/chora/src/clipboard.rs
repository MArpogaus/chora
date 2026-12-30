//! The clipboard of tools: `ext-data-control` and the older
//! `wlr-data-control`, with which `wl-copy`, `wl-paste` and a clipboard
//! history set and read both selections without a window and without the
//! keyboard.
//!
//! Both are as privileged as the screen: a sandbox and a client socket see
//! neither, nor does a client that connects while the session is locked.
//! What a client sees stays the same as long as it lives, since a late
//! bind of a global that is hidden meanwhile would end it.

use crate::state::{ClientState, State};

use smithay::{
    reexports::wayland_server::{Client, DisplayHandle},
    wayland::selection::{
        ext_data_control, primary_selection::PrimarySelectionState, wlr_data_control,
    },
};

/// The two protocols of a clipboard tool.
pub struct Clipboard {
    ext: ext_data_control::DataControlState,
    wlr: wlr_data_control::DataControlState,
}

impl Clipboard {
    /// Offers both protocols, for the clipboard and the primary selection.
    pub fn new(dh: &DisplayHandle, primary: &PrimarySelectionState) -> Self {
        Self {
            ext: ext_data_control::DataControlState::new::<State, _>(dh, Some(primary), sees),
            wlr: wlr_data_control::DataControlState::new::<State, _>(dh, Some(primary), sees),
        }
    }
}

/// Whether a client sees the protocols of the clipboard.
fn sees(client: &Client) -> bool {
    let data = client.get_data::<ClientState>();
    crate::security::unrestricted(client) && data.is_none_or(|c| !c.behind_lock)
}

impl State {
    /// The data of a new client of the main socket.
    pub fn new_client(&self) -> ClientState {
        ClientState {
            behind_lock: self.lock.is_some(),
            ended: self.ended.clone(),
            ..ClientState::default()
        }
    }
}

impl ext_data_control::DataControlHandler for State {
    fn data_control_state(&mut self) -> &mut ext_data_control::DataControlState {
        &mut self.clipboard.ext
    }
}

impl wlr_data_control::DataControlHandler for State {
    fn data_control_state(&mut self) -> &mut wlr_data_control::DataControlState {
        &mut self.clipboard.wlr
    }
}

#[cfg(test)]
mod tests {
    use std::{io::Read, os::unix::net::UnixStream};

    use crate::testing::{Core, wayland::Wayland};

    use serde_json::json;
    use smithay::wayland::session_lock::SessionLockHandler;

    const GLOBALS: [&str; 2] = [
        "ext_data_control_manager_v1",
        "zwlr_data_control_manager_v1",
    ];

    /// Which of the two protocols a client sees.
    fn told(client: &Wayland) -> [bool; 2] {
        GLOBALS.map(|name| client.interfaces().iter().any(|i| i == name))
    }

    /// What a client pastes, after the owner of the clipboard sent it.
    fn text(mut stream: UnixStream) -> String {
        let mut text = String::new();
        stream.read_to_string(&mut text).expect("the text");
        text
    }

    /// `wl-copy` and `wl-paste` have no window, so the keyboard stays with
    /// the program that the person types into. The clipboard empties with
    /// the tool that holds it.
    #[test]
    fn a_tool_without_the_keyboard_sets_and_reads_the_clipboard() {
        for wlr in [false, true] {
            let mut core = Core::new();
            let mut copy = Wayland::connect(&mut core);
            let mut paste = Wayland::connect(&mut core);
            assert_eq!(text(paste.pastes(&mut core, wlr)), "", "wlr: {wlr}");
            copy.copies(&mut core, wlr, "a line");
            let stream = paste.pastes(&mut core, wlr);
            copy.roundtrip(&mut core);
            assert_eq!(text(stream), "a line", "wlr: {wlr}");
            drop(copy);
            core.dispatch();
            assert_eq!(text(paste.pastes(&mut core, wlr)), "", "wlr: {wlr}");
        }
    }

    /// A program in a sandbox or behind a client socket reads the
    /// clipboard only with the keyboard.
    #[test]
    fn a_sandbox_and_a_client_socket_see_no_protocol_of_the_clipboard() {
        let mut core = Core::new();
        assert_eq!(told(&Wayland::connect(&mut core)), [true; 2]);
        assert_eq!(told(&Wayland::sandboxed(&mut core)), [false; 2]);
        let dir = crate::testing::scratch_dir("chora-clipboard");
        core.state.ipc.path = Some(dir.join("wayland-1.sock"));
        let created = (core.admin()).ok(&mut core, "clients.create", json!({"name": "agent"}));
        let path = created["wayland"].as_str().expect("a socket");
        let agent = Wayland::connect_to(&mut core, path.as_ref());
        assert_eq!(told(&agent), [false; 2]);
        std::fs::remove_dir_all(dir).expect("the scratch folder");
    }

    #[test]
    fn a_locked_session_gives_no_clipboard_to_a_tool() {
        let mut core = Core::new();
        let mut locker = Wayland::connect(&mut core);
        let _lock = locker.lock(&mut core);
        assert_eq!(told(&Wayland::connect(&mut core)), [false; 2]);
        core.state.unlock();
        assert_eq!(told(&Wayland::connect(&mut core)), [true; 2]);
    }

    /// A refused global is a protocol error that ends the program with its
    /// unsaved work, so what a client saw stays true behind the lock.
    #[test]
    fn a_program_that_binds_the_clipboard_behind_the_lock_lives() {
        let mut core = Core::new();
        let mut editor = Wayland::connect(&mut core);
        let mut locker = Wayland::connect(&mut core);
        let _lock = locker.lock(&mut core);
        editor.binds_the_clipboard_late();
        assert!(!editor.closed(&mut core), "the core killed the editor");
    }
}
