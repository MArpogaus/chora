//! The IPC socket: JSON-RPC 2.0, one message per line, served by the event
//! loop of the core (D29).
//!
//! Limits keep a buggy client from exhausting the core: a number of
//! connections, a time until `hello`, a line length, an output buffer per
//! connection, and a read size per wakeup, so that one busy client cannot
//! stall the event loop.

use std::{
    collections::{HashMap, HashSet},
    io::{self, ErrorKind, Read, Write},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

use crate::{
    output::output_area,
    render::{bounding_box_from, projected_box, window_rect},
    state::State,
    uploads::Uploads,
};
use chora_scene::{
    Binding, Event, MOVE, Modifiers, Node, NodeKind, Placed, Scene, Selector, Transform,
    ipc::{
        Apply, Capability, Edges, Emit, Grab, Hello, Message, Query, Request, RpcError, Subscribe,
    },
    paths::{self, private_dir},
};

use serde::de::DeserializeOwned;
use serde_json::Value;
use smithay::utils::{Logical, Rectangle};
use smithay::{
    input::keyboard::{Keysym, ModifiersState, xkb},
    reexports::calloop::{
        Interest, Mode, PostAction, RegistrationToken,
        generic::Generic,
        timer::{TimeoutAction, Timer},
    },
    reexports::rustix::{net::sockopt::socket_peercred, process::Pid},
    reexports::wayland_server::ListeningSocket,
};

mod clients;

pub use clients::window_client;

mod boxes;
mod closing;
mod emit;
mod grabs;
mod hello;
mod query;

const MAX_CONNECTIONS: usize = 128;
/// The most connections of one process, so that one client cannot take
/// every slot.
const MAX_PER_PROCESS: usize = 16;
/// The last slots go only to processes without a connection, for example
/// `choractl` or a window manager that starts again.
const KEPT_FOR_NEW_PROCESSES: usize = 8;
const MAX_LINE: usize = 1 << 20;
const MAX_OUTPUT: usize = 8 << 20;
const READ_PER_WAKEUP: usize = 64 << 10;
/// How long the core handles the lines of one connection in a turn of the
/// event loop.
const WORK_PER_WAKEUP: Duration = Duration::from_millis(50);
/// How long a new connection may wait before its `hello`, so that idle
/// connections cannot take every slot.
const HELLO_TIMEOUT: Duration = Duration::from_secs(5);
/// How long the core keeps the nodes of a client with `resume` after its
/// last connection closed, so that a restart gets them back.
const GRACE: Duration = Duration::from_secs(10);
/// The most grabs of one connection: the swallow of a look holds about
/// 600 chords of Super with every other modifier (rpt2-1) beside its
/// own bindings.
const MAX_GRABS: usize = 1024;

/// The connections of the IPC socket.
#[derive(Default)]
pub struct Ipc {
    pub(crate) path: Option<PathBuf>,
    /// The files of `assets.put`.
    pub uploads: Uploads,
    listener: Option<RegistrationToken>,
    /// The listener of the admin socket and its path.
    admin: Option<(RegistrationToken, PathBuf)>,
    conns: HashMap<u64, Conn>,
    next: u64,
    grabs: Vec<(Binding, Trigger, u64)>,
    /// The chords that a client holds as a swallow of a chord that no
    /// binding uses; an explicit grab takes them over.
    swallow_holds: std::collections::HashSet<(Modifiers, Trigger)>,
    anywhere: Vec<(u64, Binding)>,
    /// The client names with `resume` without a connection, and the end of
    /// their grace time.
    graces: HashMap<String, Instant>,
    /// The client sockets by name: the source of the listener and the path.
    clients: HashMap<String, clients::ClientSocket>,
    /// A client said hello since the core started.
    pub greeted: bool,
    /// The emitted events per client name in the current window: its start
    /// and the count (D65).
    emits: HashMap<String, (Instant, u32)>,
}

impl Ipc {
    /// The counts of what the IPC holds, for `render.stats` "held".
    pub fn held(&self) -> Vec<(&'static str, usize)> {
        vec![
            ("ipc.conns", self.conns.len()),
            ("ipc.grabs", self.grabs.len()),
            ("ipc.graces", self.graces.len()),
            ("ipc.clients", self.clients.len()),
            ("ipc.emits", self.emits.len()),
        ]
    }
}

/// What a grab waits for: a key or a pointer button.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Trigger {
    Key(Keysym),
    Button(u32),
    /// The interactive moves of the own windows (`xdg_toplevel.move`).
    Move,
}

/// The names of the pointer buttons of a binding, with their Linux codes.
const BUTTONS: [(&str, u32); 7] = [
    ("BTN_LEFT", 0x110),
    ("BTN_RIGHT", 0x111),
    ("BTN_MIDDLE", 0x112),
    ("BTN_SIDE", 0x113),
    ("BTN_EXTRA", 0x114),
    ("BTN_FORWARD", 0x115),
    ("BTN_BACK", 0x116),
];

/// The keysym of a name, or no symbol: xkbcommon panics on a name with
/// a NUL, and a client sends the name.
pub(crate) fn keysym(name: &str, flags: xkb::KeysymFlags) -> Keysym {
    if name.contains('\0') {
        return Keysym::NoSymbol;
    }
    xkb::keysym_from_name(name, flags)
}

/// The key or the button of a binding, or the moves of `move`.
fn trigger(binding: &Binding) -> Result<Trigger, RpcError> {
    if binding.key == MOVE && binding.mods == Modifiers::default() {
        return Ok(Trigger::Move);
    }
    if let Some((_, code)) = BUTTONS
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(&binding.key))
    {
        return Ok(Trigger::Button(*code));
    }
    let sym = keysym(&binding.key, xkb::KEYSYM_CASE_INSENSITIVE);
    if sym.raw() == 0 {
        return Err(RpcError::invalid_params(format!(
            "unknown key {:?}",
            binding.key
        )));
    }
    Ok(Trigger::Key(sym))
}

/// Whether a key types something, alone or as a dead key with the next
/// one, that no key of a US keyboard types without Shift.
fn types_beside_us(sym: Keysym) -> bool {
    let us = |c: char| c.is_ascii_alphanumeric() || " -=[];'`\\,./".contains(c);
    let dead = (0xfe50..0xfea0).contains(&sym.raw());
    dead || sym.key_char().is_some_and(|c| !c.is_control() && !us(c))
}

/// The media keys that a window manager grabs without a modifier: they
/// type no text, and a person expects the session to answer them. The
/// Back and Home keys of a remote are among them, as a remote has no Super,
/// and Print, the key of a screenshot.
const MEDIA_KEYS: [Keysym; 12] = [
    Keysym::XF86_AudioRaiseVolume,
    Keysym::XF86_AudioLowerVolume,
    Keysym::XF86_AudioMute,
    Keysym::XF86_AudioMicMute,
    Keysym::XF86_AudioPlay,
    Keysym::XF86_AudioNext,
    Keysym::XF86_AudioPrev,
    Keysym::XF86_MonBrightnessUp,
    Keysym::XF86_MonBrightnessDown,
    Keysym::XF86_Back,
    Keysym::XF86_HomePage,
    Keysym::Print,
];

/// Whether a key is one of [`MEDIA_KEYS`].
fn media_key(trigger: Trigger) -> bool {
    matches!(trigger, Trigger::Key(sym) if MEDIA_KEYS.contains(&sym))
}

/// Each bool is one fact of the connection; no state machine joins them.
#[expect(
    clippy::struct_excessive_bools,
    reason = "the connection keeps several independent flags"
)]
struct Conn {
    stream: UnixStream,
    /// The process of the client; `None` if the core cannot see it.
    pid: Option<Pid>,
    /// The program of that process, from `/proc/PID/exe`.
    exe: Option<PathBuf>,
    input: Vec<u8>,
    output: Vec<u8>,
    /// The output passed `MAX_OUTPUT`; the connection closes.
    overflow: bool,
    /// The event loop watches for room in the socket of the client.
    awaits_room: bool,
    /// A timer goes on with the lines that a turn left.
    goes_on: bool,
    /// A line passed `MAX_LINE`: the core skips the rest of it, answers
    /// with an error and closes the connection.
    too_long: bool,
    name: Option<String>,
    /// The deadline of `hello`.
    hello_by: Instant,
    keep_nodes: bool,
    resume: bool,
    /// The `hello` asked for the capability rules of a client socket.
    confined: bool,
    /// The socket that the connection came through.
    socket: Socket,
    events: Option<Vec<String>>,
    /// The number of events sent to this connection; each event carries
    /// it as `seq` (D32).
    seq: u64,
    /// The edges of `output.reserve` by output name.
    reserves: HashMap<String, Edges>,
    /// The source that reads the connection. `None` after the end of the
    /// stream or a line that is too long: then the connection closes when
    /// its answers are out.
    reader: Option<RegistrationToken>,
}

/// Opens the socket in `chora/` of the runtime directory and returns its path.
pub fn listen(state: &mut State) -> io::Result<PathBuf> {
    listen_in(state, paths::runtime_home())
}

/// [`listen`] below a given runtime directory.
fn listen_in(state: &mut State, runtime: Option<PathBuf>) -> io::Result<PathBuf> {
    let dir = paths::runtime_subdir_in(runtime, "chora")?;
    let mut path = dir.join(&state.socket_name);
    path.set_extension("sock");
    let mut assets = path.clone();
    assets.set_extension("assets");
    state.ipc.uploads.open(assets)?;
    state.ipc.listener = Some(bind(state, &path, Socket::Main)?);
    let admin = chora_scene::ipc::admin_socket(&path);
    state.ipc.admin = Some((bind(state, &admin, Socket::Admin)?, admin));
    state.ipc.path = Some(path.clone());
    Ok(path)
}

/// Where a connection came from.
#[derive(Clone, PartialEq, Eq)]
enum Socket {
    Main,
    /// The admin socket of `choractl` (D40).
    Admin,
    /// A client socket of a name (D33).
    Client(String),
}

/// Binds the main or the admin socket, with mode 0600, and accepts its
/// connections in the event loop.
fn bind(state: &State, path: &Path, socket: Socket) -> io::Result<RegistrationToken> {
    match std::fs::remove_file(path) {
        Err(err) if err.kind() != ErrorKind::NotFound => return Err(err),
        _ => {}
    }
    let listener = UnixListener::bind(path)?;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    listener.set_nonblocking(true)?;
    state
        .loop_handle
        .insert_source(
            Generic::new(listener, Interest::READ, Mode::Level),
            move |_, listener, state| {
                if let Some(error) = state.ipc_accept_all(listener, &socket) {
                    tracing::warn!("IPC socket: {error}");
                }
                Ok(PostAction::Continue)
            },
        )
        .map_err(|err| io::Error::other(err.to_string()))
}

impl Drop for Ipc {
    fn drop(&mut self) {
        let admin = self.admin.iter().map(|(_, path)| path);
        for path in self.path.iter().chain(admin) {
            let _ = std::fs::remove_file(path);
        }
        for socket in self.clients.values() {
            socket.remove_files();
        }
    }
}

impl Ipc {
    /// The reserves of all connections on an output, added up.
    pub fn reserved(&self, output: &str) -> Edges {
        self.conns
            .values()
            .filter_map(|c| c.reserves.get(output))
            .fold(Edges::default(), |all, e| all.plus(*e))
    }

    /// Sets the reserve of a connection on an output; no space removes it.
    pub fn set_reserve(&mut self, conn: u64, output: String, edges: Edges) {
        if let Some(c) = self.conns.get_mut(&conn) {
            if edges.is_empty() {
                c.reserves.remove(&output);
            } else {
                c.reserves.insert(output, edges);
            }
        }
    }

    /// Sends an event to every connection that subscribed to it.
    /// `window_client` names the client socket of a surface, see
    /// [`Ipc::send_subscribed`].
    pub fn broadcast(&mut self, event: &Event, window_client: impl Fn(&str) -> Option<String>) {
        self.send_subscribed(None, event, window_client);
    }

    /// Sends an event of a node to the connections of a client name that
    /// subscribed to it, for example the keys of a focused node to its owner.
    pub fn send_to_client(&mut self, client: &str, event: &Event) {
        self.send_subscribed(Some(client), event, |_| None);
    }

    /// Tells the owner of a node what another client asks of it, unless
    /// that much output waits for the owner that the rest belongs to its own
    /// events: no other client may close its connection with requests.
    pub fn ask_owner(&mut self, owner: &str, event: &Event) {
        let full = (self.conns.values())
            .any(|c| c.name.as_deref() == Some(owner) && c.output.len() > MAX_OUTPUT / 2);
        if full {
            tracing::debug!(owner, "a request of another client is dropped");
        } else {
            self.send_to_client(owner, event);
        }
    }

    /// Sends an event to the subscribed connections, of a client name or
    /// all. A connection of a client socket gets a `surface.*` event only
    /// when `window_client` gives its name for the surface, and it or a
    /// confined one never `session.lock`, see `State::ipc_session_state`.
    pub fn send_subscribed(
        &mut self,
        client: Option<&str>,
        event: &Event,
        window_client: impl Fn(&str) -> Option<String>,
    ) {
        let message = Message::event(event);
        let core = !matches!(event, Event::Emitted { .. });
        let lock = matches!(event, Event::SessionLock { .. });
        let params = message.params.as_ref();
        let name = params.and_then(|p| p["event"].as_str());
        let window = name.filter(|n| n.starts_with("surface.")).map(|_| {
            params
                .and_then(|p| p["surface"].as_str())
                .and_then(window_client)
        });
        for conn in self.conns.values_mut() {
            let wanted = name.is_some_and(|n| conn.wants(n, core));
            let foreign = window
                .as_ref()
                .is_some_and(|w| conn.fixed().is_some_and(|f| w.as_deref() != Some(f)));
            let kept = lock && (conn.confined || conn.fixed().is_some());
            if wanted && !foreign && !kept && client.is_none_or(|c| conn.name.as_deref() == Some(c))
            {
                conn.seq += 1;
                conn.push(&stamped(&message, conn.seq));
            }
        }
    }

    /// Sends an event to one connection, subscribed or not.
    pub fn send_to(&mut self, conn: u64, event: &Event) {
        if let Some(c) = self.conns.get_mut(&conn) {
            c.seq += 1;
            c.push(&stamped(&Message::event(event), c.seq));
        }
    }

    /// Sends an event to one connection unless its output is too full:
    /// `false` then, and the connection stays open. For an event that
    /// another client causes, which must not close this one.
    pub fn send_if_room(&mut self, conn: u64, event: &Event) -> bool {
        let Some(c) = self.conns.get_mut(&conn) else {
            return false;
        };
        let line = stamped(&Message::event(event), c.seq + 1);
        if c.output.len() + line.len() > MAX_OUTPUT {
            return false;
        }
        c.seq += 1;
        c.push(&line);
        true
    }

    /// Sends a response to one connection. A result that does not fit in
    /// the output of the connection becomes an error, so that a large
    /// answer, for example of a query of all nodes, does not close it.
    pub fn respond(&mut self, conn: u64, message: &Message) {
        let Some(c) = self.conns.get_mut(&conn) else {
            return;
        };
        if let Some(error) = &message.error {
            refused(conn, c.name.as_deref(), error);
        }
        let mut bytes = line(message);
        if message.result.is_some() && c.output.len() + bytes.len() > MAX_OUTPUT {
            let error = RpcError::limit_reached(format!(
                "the answer has {} bytes and does not fit in the output of the connection, \
                     {MAX_OUTPUT} bytes; ask for less, for example with a narrower selector",
                bytes.len()
            ));
            let id = message.id.clone().unwrap_or(Value::Null);
            bytes = line(&Message::error(id, error));
        }
        c.push(&bytes);
    }

    /// The live connections of a client name.
    pub fn conns_of(&self, name: &str) -> Vec<u64> {
        self.conns
            .iter()
            .filter(|(_, c)| c.name.as_deref() == Some(name))
            .map(|(conn, _)| *conn)
            .collect()
    }

    /// The live connections of a process.
    pub fn conns_of_process(&self, pid: i32) -> Vec<u64> {
        (self.conns.iter())
            .filter(|(_, c)| c.pid.is_some_and(|p| p.as_raw_nonzero().get() == pid))
            .map(|(conn, _)| *conn)
            .collect()
    }

    /// Says that a connection comes from another process than the test.
    #[cfg(test)]
    pub fn set_process(&mut self, conn: u64, pid: i32) {
        self.conns.get_mut(&conn).expect("a connection").pid = Pid::from_raw(pid);
    }

    /// Drops the registrations of a connection for bindings without Ctrl,
    /// Alt or Super, as happens when `input.grab-any` is revoked. Returns
    /// the bindings of the dropped grabs, except `move`.
    pub fn drop_free_grabs(&mut self, conn: u64) -> Vec<Binding> {
        self.drop_grabs_where(|b, t, c| {
            c == conn && t != Trigger::Move && crate::input::free_binding(b)
        })
    }

    /// Drops all the registrations of a connection, as happens when it
    /// closes. Returns the bindings of the dropped grabs; `tell_ungrabbed` skips `move`.
    pub fn drop_grabs(&mut self, conn: u64) -> Vec<Binding> {
        self.drop_grabs_where(|_, _, c| c == conn)
    }

    fn drop_grabs_where(
        &mut self,
        dropped: impl Fn(&Binding, Trigger, u64) -> bool,
    ) -> Vec<Binding> {
        let mut told = Vec::new();
        self.anywhere.retain(|(c, b)| {
            !self
                .grabs
                .iter()
                .any(|(gb, t, gc)| gc == c && gb == b && dropped(gb, *t, *gc))
        });
        for (b, t, _) in self.grabs.iter().filter(|(b, t, c)| dropped(b, *t, *c)) {
            self.swallow_holds.remove(&(b.mods, *t));
        }
        self.grabs.retain(|(b, t, c)| {
            let gone = dropped(b, *t, *c);
            if gone {
                told.push(b.clone());
            }
            !gone
        });
        told
    }

    /// Drops the grab of `binding` that `conn` holds; whether it held one.
    fn drop_grab(&mut self, conn: u64, binding: &Binding, trigger: Trigger) -> bool {
        let before = self.grabs.len();
        (self.grabs).retain(|(b, t, c)| !(*c == conn && b.mods == binding.mods && *t == trigger));
        (self.anywhere).retain(|(c, b)| !(*c == conn && b == binding));
        self.grabs.len() < before
    }

    /// The connection that grabbed the pressed binding, and the binding.
    #[cfg(test)]
    pub fn grab_for(&self, mods: &ModifiersState, syms: &[Keysym]) -> Option<(u64, Binding)> {
        self.grab_for_where(mods, syms, |_| true)
    }

    /// As [`Self::grab_for`], among the connections that `allowed` accepts.
    pub fn grab_for_where(
        &self,
        mods: &ModifiersState,
        syms: &[Keysym],
        allowed: impl Fn(u64) -> bool,
    ) -> Option<(u64, Binding)> {
        self.grab_of(
            mods,
            |t| matches!(t, Trigger::Key(sym) if syms.contains(&sym)),
            allowed,
        )
    }

    /// The swallow of a chord whose key a US keyboard has not, as the ö of
    /// a German one: a client lists the keys of a US keyboard, and its
    /// swallow of these modifiers holds each other key that types
    /// something. The binding names the key by the keymap in use.
    pub fn swallow_for(
        &self,
        mods: &ModifiersState,
        syms: &[Keysym],
        allowed: impl Fn(u64) -> bool,
    ) -> Option<(u64, Binding)> {
        let sym = syms.first().filter(|sym| types_beside_us(**sym))?;
        let holds = |(b, t, conn): &&(Binding, Trigger, u64)| {
            let m = b.mods;
            (m.ctrl, m.alt, m.shift, m.logo) == (mods.ctrl, mods.alt, mods.shift, mods.logo)
                && matches!(t, Trigger::Key(_))
                && allowed(*conn)
                && self.swallow_holds.contains(&(m, *t))
        };
        let (held, _, conn) = self.grabs.iter().find(holds)?;
        let binding = Binding {
            mods: held.mods,
            key: xkb::keysym_get_name(*sym),
        };
        Some((*conn, binding))
    }

    /// Whether a client binds the chord; a swallow is no binding.
    pub fn binds(&self, mods: &ModifiersState, syms: &[Keysym]) -> bool {
        self.grab_for_where(mods, syms, |_| true)
            .and_then(|(_, binding)| Some((binding.mods, trigger(&binding).ok()?)))
            .is_some_and(|chord| !self.swallow_holds.contains(&chord))
    }

    /// Whether the grab of `binding` by `conn` is a give key: it goes to
    /// the grab wherever the keyboard is.
    pub fn is_anywhere(&self, conn: u64, binding: &Binding) -> bool {
        self.anywhere
            .iter()
            .any(|(c, b)| *c == conn && b == binding)
    }

    /// The connection of a client name that grabbed the interactive moves.
    pub fn move_grab_of(&self, name: &str) -> Option<u64> {
        (self.grabs.iter())
            .find(|(_, t, c)| *t == Trigger::Move && self.name(*c) == Some(name))
            .map(|(_, _, c)| *c)
    }

    /// The connection that grabbed a pressed pointer button with the
    /// modifiers, and the binding. Of several grabs, the one whose client
    /// owns the node under the pointer or its nearest ancestor of a
    /// grabber wins; over no node of a grabber, the one whose client holds
    /// the smallest claim under the pointer, else the first (D55, co-30).
    pub fn button_grab_for(
        &self,
        mods: &ModifiersState,
        button: u32,
        scene: &Scene,
        pointer: &Pointer<'_>,
    ) -> Option<(u64, Binding)> {
        let first = self.grab_of(mods, |t| t == Trigger::Button(button), |_| true)?;
        let grabbers: Vec<u64> = (self.grabs.iter())
            .filter(|(b, t, _)| b.mods == first.1.mods && *t == Trigger::Button(button))
            .map(|(_, _, conn)| *conn)
            .collect();
        let grabber = |name: &str| grabbers.iter().find(|c| self.name(**c) == Some(name));
        let owner = (pointer.node.into_iter())
            .flat_map(|id| scene.ancestors(id))
            .filter_map(|id| scene.node(id)?.owner.as_deref())
            .find_map(grabber);
        let conn = owner
            .or_else(|| {
                chora_scene::claimant_at(scene.nodes(), pointer.point, |n| grabber(n).is_some())
                    .and_then(grabber)
            })
            .map_or(first.0, |c| *c);
        Some((conn, first.1))
    }

    fn grab_of(
        &self,
        mods: &ModifiersState,
        matches: impl Fn(Trigger) -> bool,
        allowed: impl Fn(u64) -> bool,
    ) -> Option<(u64, Binding)> {
        self.grabs
            .iter()
            .find(|(b, trigger, conn)| {
                let m = b.mods;
                (m.ctrl, m.alt, m.shift, m.logo) == (mods.ctrl, mods.alt, mods.shift, mods.logo)
                    && matches(*trigger)
                    && allowed(*conn)
            })
            .map(|(b, _, conn)| (*conn, b.clone()))
    }

    /// The connections without a name whose deadline of `hello` passed.
    pub fn silent(&self, now: Instant) -> Vec<u64> {
        self.conns
            .iter()
            .filter(|(_, c)| c.name.is_none() && c.hello_by <= now)
            .map(|(id, _)| *id)
            .collect()
    }

    /// The client names whose grace time ended.
    pub fn graces_over(&self, now: Instant) -> Vec<String> {
        self.graces
            .iter()
            .filter(|(_, end)| **end <= now)
            .map(|(name, _)| name.clone())
            .collect()
    }

    /// Whether a connection of a client name subscribes to an event.
    pub fn subscribes(&self, client: &str, event: &str) -> bool {
        self.conns
            .values()
            .any(|c| c.name.as_deref() == Some(client) && c.wants(event, true))
    }

    /// Whether a connection of a client name is confined; they all are then.
    pub fn confined_client(&self, name: &str) -> bool {
        let mut of_name = self.conns_of(name).into_iter();
        of_name.any(|conn| self.confined(conn))
    }

    /// Whether a client name has a connection.
    pub fn has_client(&self, name: &str) -> bool {
        self.conns.values().any(|c| c.name.as_deref() == Some(name))
    }

    /// Whether a client name has a connection or is in its grace time.
    pub fn live(&self, name: &str) -> bool {
        self.has_client(name) || self.graces.contains_key(name)
    }

    /// Whether a client name has a client socket.
    pub fn has_socket(&self, name: &str) -> bool {
        self.clients.contains_key(name)
    }

    /// Whether a live connection of `name` comes from the process of
    /// `conn`, or from the same program, such as a second `choractl`
    /// (review A1): a live name of the main socket belongs to its program.
    fn same_program(&self, conn: u64, name: &str) -> bool {
        let Some(me) = self.conns.get(&conn) else {
            return false;
        };
        let same = |c: &Conn| {
            (me.pid.is_some() && c.pid == me.pid) || (me.exe.is_some() && c.exe == me.exe)
        };
        (self.conns.values()).any(|c| c.name.as_deref() == Some(name) && same(c))
    }

    /// Whether a connection came through the admin socket.
    pub(crate) fn admin(&self, conn: u64) -> bool {
        self.conns
            .get(&conn)
            .is_some_and(|c| c.socket == Socket::Admin)
    }

    /// The name of the client socket of a connection.
    pub(crate) fn fixed(&self, conn: u64) -> Option<&str> {
        self.conns.get(&conn)?.fixed()
    }

    /// Whether a connection follows the capability rules of a client
    /// socket: it came through one, or its `hello` confined it.
    pub(crate) fn confined(&self, conn: u64) -> bool {
        self.conns
            .get(&conn)
            .is_some_and(|c| c.confined || c.fixed().is_some())
    }

    /// The client name of a connection.
    pub fn name(&self, conn: u64) -> Option<&str> {
        self.conns.get(&conn)?.name.as_deref()
    }

    /// The ids of all connections.
    pub fn conn_ids(&self) -> Vec<u64> {
        self.conns.keys().copied().collect()
    }

    /// Why a new connection of a process cannot get a slot, if it cannot.
    fn refusal(&self, pid: Option<Pid>, fixed: Option<&str>) -> Option<String> {
        let total = self.conns.len();
        if let Some(name) = fixed {
            let socket = self.conns.values().filter(|c| c.fixed() == Some(name));
            let clients = self.conns.values().filter(|c| c.fixed().is_some()).count();
            if socket.count() >= clients::MAX_PER_SOCKET {
                return Some(format!(
                    "too many connections: this client socket holds {}",
                    clients::MAX_PER_SOCKET
                ));
            }
            if clients >= MAX_CONNECTIONS - clients::KEPT_FOR_MAIN {
                return Some(format!(
                    "too many connections: the last {} are kept for the main socket",
                    clients::KEPT_FOR_MAIN
                ));
            }
        }
        let own = pid.map_or(0, |pid| {
            self.conns.values().filter(|c| c.pid == Some(pid)).count()
        });
        if total >= MAX_CONNECTIONS {
            Some(format!(
                "too many connections: the core holds {MAX_CONNECTIONS}"
            ))
        } else if own >= MAX_PER_PROCESS {
            Some(format!(
                "too many connections: this process holds {MAX_PER_PROCESS}"
            ))
        } else if own > 0 && total >= MAX_CONNECTIONS - KEPT_FOR_NEW_PROCESSES {
            Some(format!(
                "too many connections: the last {KEPT_FOR_NEW_PROCESSES} are kept for \
                 processes without one"
            ))
        } else {
            None
        }
    }
}

impl Socket {
    /// The name of a client socket (D33).
    fn name(&self) -> Option<&str> {
        match self {
            Socket::Client(name) => Some(name),
            Socket::Main | Socket::Admin => None,
        }
    }
}

impl Conn {
    /// Whether the connection subscribes to an event; an empty list
    /// subscribes to all.
    /// Whether the connection subscribed to an event. An empty list means
    /// every core event; an emitted event needs its name or a pattern such
    /// as `voice.*` (D65).
    fn wants(&self, event: &str, core: bool) -> bool {
        (self.events.as_ref()).is_some_and(|e| {
            (core && e.is_empty())
                || e.iter().any(|n| {
                    n == event
                        || n.strip_suffix('*')
                            .is_some_and(|p| p.ends_with('.') && event.starts_with(p))
                })
        })
    }

    /// The name of the client socket of the connection (D33).
    fn fixed(&self) -> Option<&str> {
        self.socket.name()
    }

    fn push(&mut self, line: &[u8]) {
        if self.output.len() + line.len() > MAX_OUTPUT {
            self.overflow = true;
        } else {
            self.output.extend_from_slice(line);
        }
    }

    /// Writes as much output as the socket takes. `false` when the
    /// connection must close.
    fn flush(&mut self) -> bool {
        while !self.output.is_empty() && !self.overflow {
            match self.stream.write(&self.output) {
                Ok(0) => return false,
                Ok(n) => {
                    self.output.drain(..n);
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => break,
                Err(_) => return false,
            }
        }
        !self.overflow
    }

    /// Reads at most `READ_PER_WAKEUP` bytes. `false` at the end of the
    /// stream or on an error.
    fn read(&mut self) -> bool {
        let mut buf = [0; 4096];
        let mut total = 0;
        while total < READ_PER_WAKEUP {
            match (&self.stream).read(&mut buf) {
                Ok(0) => return false,
                Ok(n) => {
                    self.input.extend_from_slice(&buf[..n]);
                    total += n;
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => break,
                Err(_) => return false,
            }
        }
        true
    }

    /// Whether a complete line waits.
    fn has_line(&self) -> bool {
        self.input.contains(&b'\n')
    }

    /// The next complete line, without its newline.
    fn next_line(&mut self) -> Option<Vec<u8>> {
        let end = self.input.iter().position(|b| *b == b'\n')?;
        let mut line: Vec<u8> = self.input.drain(..=end).collect();
        line.pop();
        Some(line)
    }
}

fn line(message: &Message) -> Vec<u8> {
    #[allow(
        clippy::expect_used,
        reason = "a message has no map with non-string keys"
    )]
    let mut bytes = serde_json::to_vec(message).expect("messages always serialize");
    bytes.push(b'\n');
    bytes
}

/// The line of an event notification with the sequence number of the
/// connection (D32): every connection numbers its events from 1.
fn stamped(message: &Message, seq: u64) -> Vec<u8> {
    let mut message = message.clone();
    if let Some(Value::Object(params)) = message.params.as_mut() {
        params.insert("seq".into(), Value::from(seq));
    }
    line(&message)
}

impl State {
    /// Accepts every waiting connection. When accepting fails, for example
    /// because no file descriptors are left, the listener pauses for a
    /// second instead of stopping the compositor. Returns the error to log.
    fn ipc_accept_all(&mut self, listener: &UnixListener, socket: &Socket) -> Option<String> {
        loop {
            match listener.accept() {
                Ok((stream, _)) => {
                    if let Err(err) = self.ipc_accept_as(stream, socket.clone()) {
                        break Some(err);
                    }
                }
                Err(err) if err.kind() == ErrorKind::WouldBlock => break None,
                Err(err) => {
                    let token = match socket {
                        Socket::Client(name) => self.ipc.clients.get(name).map(|s| s.ipc),
                        Socket::Admin => self.ipc.admin.as_ref().map(|(t, _)| *t),
                        Socket::Main => self.ipc.listener,
                    };
                    self.pause_listener(token);
                    break Some(format!("accepting fails, pausing for a second: {err}"));
                }
            }
        }
    }

    /// Accepts every waiting client of the Wayland socket.
    pub fn accept_clients(&mut self, socket: &ListeningSocket) -> std::io::Result<()> {
        while let Some(stream) = socket.accept()? {
            let data = self.new_client();
            if let Err(err) = self.display_handle.insert_client(stream, Arc::new(data)) {
                tracing::warn!(?err, "a wayland client failed to connect");
            }
        }
        Ok(())
    }

    /// Lets a listener rest for a second, after an accept that failed: the
    /// connection still waits, so the listener would wake the event loop
    /// again at once and without end.
    pub fn pause_listener(&mut self, token: Option<RegistrationToken>) {
        let Some(token) = token else {
            return;
        };
        self.loop_handle.disable(&token).ok();
        let timer = Timer::from_duration(Duration::from_secs(1));
        let resumed = self.loop_handle.insert_source(timer, move |_, (), state| {
            state.loop_handle.enable(&token).ok();
            TimeoutAction::Drop
        });
        if resumed.is_err() {
            self.loop_handle.enable(&token).ok();
        }
    }

    /// Registers a connection, or refuses it beyond the limits of all
    /// connections and of its process. A refused connection gets an error
    /// line before the close.
    #[cfg(test)]
    pub fn ipc_accept(&mut self, stream: UnixStream) -> Result<(), String> {
        self.ipc_accept_as(stream, Socket::Main)
    }

    /// Registers a connection of the admin socket, for tests.
    #[cfg(test)]
    pub fn ipc_accept_admin(&mut self, stream: UnixStream) -> Result<(), String> {
        self.ipc_accept_as(stream, Socket::Admin)
    }

    /// Registers a connection of the main socket, or with `fixed` of a
    /// client socket.
    ///
    /// The event loop watches a copy; reads go through `Conn::stream`.
    fn ipc_accept_as(&mut self, stream: UnixStream, socket: Socket) -> Result<(), String> {
        /// A close with unread bytes in the receive queue sends an RST
        /// and eats the error line, so read what arrived before closing.
        fn drain(mut stream: &UnixStream) {
            let mut buf = [0; 4096];
            while matches!(stream.read(&mut buf), Ok(n) if n > 0) {}
        }
        fn failed(err: impl std::fmt::Display) -> String {
            format!("a connection failed: {err}")
        }
        stream.set_nonblocking(true).map_err(failed)?;
        let pid = socket_peercred(&stream).ok().map(|c| c.pid);
        if let Some(reason) = self.ipc.refusal(pid, socket.name()) {
            let error = RpcError::limit_reached(reason.clone());
            let _ = (&stream).write_all(&line(&Message::error(Value::Null, error)));
            drain(&stream);
            return Err(format!("refusing a connection: {reason}"));
        }
        let watched = stream.try_clone().map_err(failed)?;
        let id = self.ipc.next;
        self.ipc.next += 1;
        let hello_by = self.time.now() + HELLO_TIMEOUT;
        self.expire_at(hello_by)?;
        let token = self
            .loop_handle
            .insert_source(
                Generic::new(watched, Interest::READ, Mode::Level),
                move |_, _, state| Ok(state.ipc_readable(id)),
            )
            .map_err(failed)?;
        let exe =
            pid.and_then(|p| std::fs::read_link(format!("/proc/{}/exe", p.as_raw_nonzero())).ok());
        let conn = Conn {
            stream,
            pid,
            exe,
            input: Vec::new(),
            output: Vec::new(),
            overflow: false,
            awaits_room: false,
            goes_on: false,
            too_long: false,
            name: None,
            hello_by,
            keep_nodes: false,
            resume: false,
            confined: false,
            socket,
            events: None,
            seq: 0,
            reserves: HashMap::new(),
            reader: Some(token),
        };
        self.ipc.conns.insert(id, conn);
        Ok(())
    }

    /// Reads at most `READ_PER_WAKEUP` bytes and handles the complete
    /// lines, for at most `WORK_PER_WAKEUP`: a few bytes can ask for much
    /// work. What is left goes on in the next turn, before more is read. After the end of the stream, the requests that arrived still
    /// get their answers, also from waiting transactions. A line longer than
    /// `MAX_LINE` is read to its end and dropped, so that the client can
    /// finish its write and read the error; then the connection closes.
    fn ipc_readable(&mut self, id: u64) -> PostAction {
        let start = Instant::now();
        let conn = self.ipc.conns.get_mut(&id);
        let open = conn.is_some_and(|c| c.has_line() || c.read());
        while start.elapsed() < WORK_PER_WAKEUP
            && let Some(line) = self
                .ipc
                .conns
                .get_mut(&id)
                .filter(|c| !c.too_long)
                .and_then(Conn::next_line)
        {
            self.ipc_handle_line(id, &line);
        }
        let Some(conn) = self.ipc.conns.get_mut(&id) else {
            return PostAction::Remove;
        };
        if conn.has_line() && !conn.too_long {
            self.ipc_go_on(id);
            return PostAction::Continue;
        }
        conn.too_long |= conn.input.len() > MAX_LINE;
        if conn.too_long {
            let ended = conn.input.contains(&b'\n');
            conn.input.clear();
            if open && !ended {
                return PostAction::Continue;
            }
        } else if open {
            return PostAction::Continue;
        }
        conn.input = Vec::new();
        conn.reader = None;
        if conn.too_long {
            let error = RpcError::limit_reached(format!(
                "the request is longer than {MAX_LINE} bytes, the limit of a line; \
                     the core closes the connection"
            ));
            self.ipc.respond(id, &Message::error(Value::Null, error));
        }
        PostAction::Remove
    }

    /// Handles the lines that a turn left in the next one: the socket may
    /// have nothing more that would wake the event loop.
    fn ipc_go_on(&mut self, id: u64) {
        let Some(conn) = self.ipc.conns.get_mut(&id).filter(|c| !c.goes_on) else {
            return;
        };
        let timer = self
            .loop_handle
            .insert_source(Timer::immediate(), move |_, (), state| {
                if let Some(conn) = state.ipc.conns.get_mut(&id) {
                    conn.goes_on = false;
                    if conn.has_line() {
                        state.ipc_readable(id);
                    }
                }
                TimeoutAction::Drop
            });
        conn.goes_on = timer.is_ok();
    }

    fn ipc_handle_line(&mut self, conn: u64, line: &[u8]) {
        let request: Request = match serde_json::from_slice(line) {
            Ok(r) => r,
            Err(err) => {
                let error = RpcError::new(-32700, format!("parse error: {err}"));
                self.ipc.respond(conn, &Message::error(Value::Null, error));
                return;
            }
        };
        let id = request.id.clone().unwrap_or(Value::Null);
        if let Some(result) = self.ipc_dispatch(conn, id.clone(), request) {
            let message = match result {
                Ok(value) => Message::result(id, value),
                Err(error) => Message::error(id, error),
            };
            self.ipc.respond(conn, &message);
        }
    }

    /// Runs one request. `None` means that the response comes later.
    fn ipc_dispatch(
        &mut self,
        conn: u64,
        id: Value,
        request: Request,
    ) -> Option<Result<Value, RpcError>> {
        let params = request.params;
        Some(match request.method.as_str() {
            "hello" => params_of(params).and_then(|h| self.ipc_hello(conn, h)),
            "scene.query" => params_of::<Query>(params).and_then(|q| self.query(conn, &q)),
            "scene.boxes" => Ok(self.boxes(conn)),
            "scene.apply" => {
                let apply = match params_of::<Apply>(params) {
                    Ok(a) => a,
                    Err(e) => return Some(Err(e)),
                };
                let Some(owner) = self.ipc.name(conn).map(str::to_owned) else {
                    return Some(Err(RpcError::rejected("send hello first")));
                };
                let drag = match self.check_grab_gives(conn, &apply.commands) {
                    Ok(drag) => drag,
                    Err(e) => return Some(Err(e)),
                };
                let checked = self.check_paths(conn, &apply.commands);
                if let Err(e) = checked.and_then(|()| self.confine(conn, &apply.commands)) {
                    return Some(Err(e));
                }
                self.submit_transaction(conn, id, owner, (apply.commands, drag));
                return None;
            }
            "events.subscribe" => {
                params_of::<Subscribe>(params).and_then(|s| self.ipc_subscribe(conn, s))
            }
            "events.emit" => params_of::<Emit>(params).and_then(|e| self.ipc_emit(conn, e)),
            "input.grab" => params_of::<Grab>(params)
                .and_then(|g| self.ipc_grab(conn, g.binding, g.anywhere, g.swallow)),
            "input.ungrab" => {
                params_of::<Grab>(params).and_then(|g| self.ipc_ungrab(conn, &g.binding))
            }
            "output.list" => Ok(serde_json::json!(self.listed_outputs())),
            "output.reserve" => params_of(params).and_then(|r| self.ipc_reserve(conn, &r)),
            "output.configure" => {
                params_of(params).and_then(|c| self.ipc_output_configure(conn, &c))
            }
            "output.add" | "output.remove" => {
                self.ipc_output_hotplug(conn, &request.method, params)
            }
            "clients.list" => Ok(self.clients()),
            "methods.list" => Ok(self.list_methods()),
            "render.stats" => self.ipc_render_stats(conn),
            "camera.release" => self.ipc_admin(conn, &request.method, params),
            "grants.set" | "grants.revoke" | "grants.list" | "clients.create" => {
                self.ipc_admin(conn, &request.method, params)
            }
            "screen.capture" => self.ipc_capture(conn, params),
            "input.inject" => self.ipc_inject(conn, params),
            "input.configure" => self.ipc_input_configure(conn, params),
            "assets.put" | "assets.remove" => self.ipc_assets(conn, &request.method, params),
            "activation.token" => self.ipc_activation_token(conn),
            "session.quit" => self.ipc_quit(conn),
            "session.state" => self.ipc_session_state(conn),
            "methods.export" | "methods.call" | "methods.return" => {
                return self.ipc_methods(conn, id, &request.method, params);
            }
            other => self.ipc_record(conn, other, params),
        })
    }

    /// A token for `choractl run` (D42): an xdg activation token of no
    /// client, so that the started program can activate with it. A use
    /// ends the token; an unused token of no client is forgotten after
    /// `MAX_TOKEN_AGE`, by its own deadline and by every new token. A
    /// client socket needs the capability `activation.token`, because
    /// such a token skips the focus rule of its own tokens.
    ///
    /// The token carries the act of the person (the last command press)
    /// when the caller is unconfined, is a connection that received the
    /// act, handles no method call of a confined caller, the act is
    /// younger than `ACT_AGE` and no token carries it yet: one act, one
    /// stamped token. Only such a token gives the
    /// keyboard to an on-demand layer surface. Any other token still
    /// starts programs and places windows. A call without an act proves
    /// nothing (#102).
    fn ipc_activation_token(&mut self, conn: u64) -> Result<Value, RpcError> {
        self.check_socket_grant(conn, Capability::ActivationToken)?;
        self.forget_unused_tokens(crate::protocols::MAX_TOKEN_AGE);
        let data = self.act_stamped_data(conn);
        let (token, _) = self.activation_state.create_external_token(data);
        let token = token.as_str().to_owned();
        let _ = self.expire_at(self.time.now() + crate::protocols::MAX_TOKEN_AGE);
        Ok(serde_json::json!({"token": token}))
    }

    /// The token data of `activation.token`: stamped with the act when the
    /// caller is unconfined, received the act and handles no call of a
    /// confined caller, and the act is young and carried by no token yet.
    fn act_stamped_data(
        &mut self,
        conn: u64,
    ) -> smithay::wayland::xdg_activation::XdgActivationTokenData {
        let data = smithay::wayland::xdg_activation::XdgActivationTokenData::default();
        let press = self.last_real_press.map(u32::from);
        data.user_data
            .insert_if_missing_threadsafe(|| crate::protocols::PressStamp(press));
        let now = self.time.now();
        let confined = self.ipc.confined(conn) || self.methods.serves_confined(conn);
        let act = self.last_act.as_mut().filter(|a| {
            !a.stamped
                && !confined
                && a.conns.contains(&conn)
                && now.saturating_duration_since(a.at) < crate::protocols::ACT_AGE
        });
        if let Some(act) = act {
            act.stamped = true;
            let serial = u32::from(act.serial);
            data.user_data
                .insert_if_missing_threadsafe(|| crate::protocols::ActStamp { serial, at: now });
        }
        data
    }

    /// Ends chora as Ctrl+Alt+Backspace does, after the answer. A client
    /// socket needs the capability `session.quit`.
    fn ipc_quit(&mut self, conn: u64) -> Result<Value, RpcError> {
        let name = self
            .ipc
            .name(conn)
            .ok_or_else(|| RpcError::rejected("send hello first"))?;
        self.check_socket_grant(conn, Capability::SessionQuit)?;
        let reason = format!("session.quit of {name}");
        self.quit(&reason);
        Ok(Value::Null)
    }
}

pub fn params_of<T: DeserializeOwned>(params: Value) -> Result<T, RpcError> {
    let params = if params.is_null() {
        Value::Object(serde_json::Map::new())
    } else {
        params
    };
    serde_json::from_value(params).map_err(RpcError::invalid_params)
}

/// Refuses a client whose protocol is newer than the core's (D29); a
/// lower or missing protocol works.
pub fn check_protocol(protocol: Option<u64>) -> Result<(), RpcError> {
    if let Some(protocol) = protocol.filter(|p| *p > chora_scene::ipc::PROTOCOL) {
        return Err(RpcError::new(
            RpcError::UNSUPPORTED_PROTOCOL,
            format!(
                "client protocol {protocol} is newer than the core protocol {}",
                chora_scene::ipc::PROTOCOL
            ),
        ));
    }
    Ok(())
}

fn name_taken(message: impl Into<String>) -> RpcError {
    RpcError::new(RpcError::NAME_TAKEN, message)
}

/// A refusal by a rule of client sockets (D33).
pub fn socket_rule(message: impl Into<String>) -> RpcError {
    RpcError::new(RpcError::CLIENT_SOCKET_RULE, message)
}

/// Whether a node draws through a texture of its size: a layer, or a
/// node with a size under a transform that is not a 2D translation with
/// a positive scale.
fn is_texture(node: &Node, transform: &Transform) -> bool {
    node.is_layer() || (node.props.size.is_some() && !transform.is_plain())
}

/// The box of a layer node or a plane on the screen: the points of its
/// mesh, or the corners of its size clipped at `w = near`, through the
/// full transform of the renderer.
fn layer_box(node: &Node, transform: &Transform, near: f64) -> Option<Rectangle<f64, Logical>> {
    let size = node.props.size?;
    let Some(mesh) = &node.props.mesh else {
        return Some(bounding_box_from(transform, size, near));
    };
    Some(projected_box(transform, mesh.points.iter().copied(), near))
}

/// The largest rectangle inside both, or `None` when they miss each other.
fn intersect(
    a: Rectangle<f64, Logical>,
    b: Rectangle<f64, Logical>,
) -> Option<Rectangle<f64, Logical>> {
    let loc = (a.loc.x.max(b.loc.x), a.loc.y.max(b.loc.y));
    let end = (
        (a.loc.x + a.size.w).min(b.loc.x + b.size.w),
        (a.loc.y + a.size.h).min(b.loc.y + b.size.h),
    );
    (loc.0 < end.0 && loc.1 < end.1)
        .then(|| Rectangle::new(loc.into(), (end.0 - loc.0, end.1 - loc.1).into()))
}

/// Whether Ctrl+Alt with a key is a binding of the safety layer (D23):
/// `BackSpace` quits, `Escape` resets, `i` revokes the agents, `F1` to
/// `F12` switch the VT.
fn is_safety_key(sym: xkb::Keysym) -> bool {
    use xkb::Keysym;
    sym == Keysym::BackSpace
        || sym == Keysym::Escape
        || sym == Keysym::i
        || sym == Keysym::I
        || (Keysym::F1.raw()..=Keysym::F12.raw()).contains(&sym.raw())
}

/// One line per refused request: the client, the code and, of a
/// transaction, the place of the command that failed; never the message
/// or the parameters, which can carry typed text. A node or surface that
/// went meanwhile is a race of every client and logs at debug.
fn refused(conn: u64, client: Option<&str>, error: &RpcError) {
    let client = client.unwrap_or("-");
    let command = (error.data.as_ref()).and_then(|data| data["command"].as_u64());
    let code = error.code;
    if matches!(code, RpcError::GONE_SURFACE | RpcError::UNKNOWN_NODE) {
        refused_in_a_race(conn, client, code, command);
    } else {
        refused_at_info(conn, client, code, command);
    }
}

fn refused_in_a_race(conn: u64, client: &str, code: i64, command: Option<u64>) {
    tracing::debug!(conn, client, code, command, "refused");
}

fn refused_at_info(conn: u64, client: &str, code: i64, command: Option<u64>) {
    tracing::info!(conn, client, code, command, "refused");
}

/// Where a press of a button grab happens: the point in the scene and the
/// node of the scene under it that takes pointer input.
#[derive(Debug, Clone, Copy)]
pub struct Pointer<'a> {
    /// The pointer in scene coordinates.
    pub point: [f64; 2],
    /// The node under the pointer.
    pub node: Option<&'a str>,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use std::os::unix::fs::PermissionsExt;

    use crate::testing::{Client, Core, logged, rect, wayland::Wayland};

    const REJECTED: i64 = RpcError::REJECTED;

    fn ids(client: &mut Client, core: &mut Core, selector: &str) -> Vec<String> {
        let nodes = client.ok(core, "scene.query", json!({"selector": selector}));
        let mut ids: Vec<String> = nodes
            .as_array()
            .expect("a list")
            .iter()
            .map(|n| n["id"].as_str().expect("an id").to_owned())
            .collect();
        ids.sort();
        ids
    }

    /// One node of a query by id, or null.
    fn query_node(client: &mut Client, core: &mut Core, id: &str) -> Value {
        let nodes = client.ok(core, "scene.query", json!({"selector": format!("id:{id}")}));
        nodes
            .as_array()
            .expect("a list")
            .first()
            .cloned()
            .unwrap_or(Value::Null)
    }

    /// The 10x10 rect scales to 20x20 at (100, 50) and the pan moves it.
    #[test]
    fn query_reports_the_screen_rect_of_a_node() {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        let mut wm = core.named("wm");
        let setup = json!({"commands": [
            {"create": {"id": "here", "kind": "rect", "parent": "root",
                "props": {"size": [10, 10], "color": [1, 0, 0, 1],
                          "transform": {"translate": [100, 50], "scale": 2}}}},
            {"create": {"id": "far", "kind": "rect", "parent": "root",
                "props": {"size": [10, 10], "color": [0, 1, 0, 1],
                          "transform": {"translate": [5000, 0]}}}},
            {"camera": {"output": "out", "transform": {"translate": [-30, -20]}}},
        ]});
        wm.ok(&mut core, "scene.apply", setup);
        assert_eq!(
            query_node(&mut wm, &mut core, "here")["rects"],
            json!({"out": [70.0, 30.0, 20.0, 20.0]}),
            "the rect after its transform and the camera"
        );
        assert_eq!(
            query_node(&mut wm, &mut core, "far")["rects"],
            json!({}),
            "an output without the node is left out"
        );
    }

    #[test]
    fn query_cuts_the_rect_of_a_node_inside_a_clip() {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        let mut wm = core.named("wm");
        let setup = json!({"commands": [
            {"create": {"id": "frame", "kind": "group", "parent": "root",
                "props": {"size": [100, 100], "clip": {},
                          "transform": {"translate": [20, 30]}}}},
            {"create": {"id": "inside", "kind": "rect", "parent": "frame",
                "props": {"size": [10, 10], "color": [0, 1, 0, 1],
                          "transform": {"translate": [10, 10]}}}},
            {"create": {"id": "half", "kind": "rect", "parent": "frame",
                "props": {"size": [20, 10], "color": [0, 0, 1, 1],
                          "transform": {"translate": [90, 10]}}}},
            {"create": {"id": "gone", "kind": "rect", "parent": "frame",
                "props": {"size": [10, 10], "color": [1, 1, 0, 1],
                          "transform": {"translate": [200, 0]}}}},
        ]});
        wm.ok(&mut core, "scene.apply", setup);
        assert_eq!(
            query_node(&mut wm, &mut core, "inside")["rects"],
            json!({"out": [30.0, 40.0, 10.0, 10.0]}),
            "a node inside the clip keeps its box"
        );
        assert_eq!(
            query_node(&mut wm, &mut core, "half")["rects"],
            json!({"out": [110.0, 40.0, 10.0, 10.0]}),
            "a node over the clip edge is cut to it"
        );
        assert_eq!(
            query_node(&mut wm, &mut core, "gone")["rects"],
            json!({}),
            "a node clipped away shows on no output"
        );
    }

    /// The w row divides x by 1 + 0.01 * x, so x = 100 lands at 50.
    #[test]
    fn query_gives_the_box_of_the_projected_shape_for_a_mesh_or_perspective() {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        let mut wm = core.named("wm");
        let mut matrix = [0.0; 16];
        for i in [0, 5, 10, 15] {
            matrix[i] = 1.0;
        }
        matrix[3] = 0.01;
        let setup = json!({"commands": [
            {"create": {"id": "wobbly", "kind": "rect", "parent": "root",
                "props": {"size": [10, 10], "color": [1, 0, 0, 1],
                          "transform": {"translate": [5, 5]},
                          "mesh": {"cols": 1, "rows": 1,
                                   "points": [[0, 0], [30, 0], [0, 10], [30, 10]]}}}},
            {"create": {"id": "deep", "kind": "rect", "parent": "root",
                "props": {"size": [100, 50], "color": [0, 1, 0, 1],
                          "transform": {"matrix": matrix}}}},
        ]});
        wm.ok(&mut core, "scene.apply", setup);
        assert_eq!(
            query_node(&mut wm, &mut core, "wobbly")["rects"],
            json!({"out": [5.0, 5.0, 30.0, 10.0]}),
            "the mesh stretches the drawn shape to x 30"
        );
        assert_eq!(
            query_node(&mut wm, &mut core, "deep")["rects"],
            json!({"out": [0.0, 0.0, 50.0, 50.0]}),
            "the perspective moves the right edge in"
        );
    }

    /// The answer waits for the worker that decodes the file.
    #[test]
    fn query_boxes_mirrored_and_rotated_nodes_and_leaves_out_collapsed_ones() {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        let window = wayland.toplevel(&mut core, "win");
        wayland.attach(&mut core, &window, (40, 30));
        let mut wm = core.named("wm");
        let (_dir, path) = png("mirror", 8);
        let sent = wm.send(
            "scene.apply",
            json!({"commands": [
                {"attach": {"surface": "s1", "parent": "root"}},
                {"update": {"id": "s1", "props": {
                    "transform": {"translate": [400, 0], "scale": [-1, 1]}}}},
                {"create": {"id": "turn", "kind": "image", "parent": "root",
                    "props": {"image": &path,
                              "transform": {"translate": [10, 10], "rotate": 30}}}},
                {"create": {"id": "flat", "kind": "rect", "parent": "root",
                    "props": {"size": [50, 50], "transform": {"scale": [1, 0]}}}},
            ]}),
        );
        for _ in 0..1000 {
            if wm.answer(&mut core, sent).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(
            query_node(&mut wm, &mut core, "s1")["rects"],
            json!({"out": [360.0, 0.0, 40.0, 30.0]}),
            "the mirrored window shows left of its origin"
        );
        let turned = query_node(&mut wm, &mut core, "turn")["rects"]["out"].clone();
        let turned: Vec<f64> = serde_json::from_value(turned).unwrap();
        let (side, turn) = (8.0_f64, 30.0_f64.to_radians());
        let extent = side * (turn.cos() + turn.sin());
        for (got, want) in turned
            .iter()
            .zip([10.0 - side * turn.sin(), 10.0, extent, extent])
        {
            assert!((got - want).abs() < 1e-6, "the turned image: {turned:?}");
        }
        assert_eq!(
            query_node(&mut wm, &mut core, "flat")["rects"],
            json!({}),
            "a collapsed node draws nothing, so it shows on no output"
        );
        std::fs::remove_file(&path).unwrap();
    }

    /// A shader with a size is a layer and draws wherever it stands,
    /// also outside of any other layer.
    #[test]
    fn query_reports_the_box_of_a_shader_node_with_a_size() {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        let mut wm = core.named("wm");
        let setup = json!({"commands": [
            {"create": {"id": "glow", "kind": "shader", "parent": "root",
                "props": {"size": [40, 20], "shader": "/glow.glsl",
                          "transform": {"translate": [60, 70]}}}},
            {"create": {"id": "bare", "kind": "shader", "parent": "root",
                "props": {"shader": "/bare.glsl"}}},
        ]});
        wm.ok(&mut core, "scene.apply", setup);
        assert_eq!(
            query_node(&mut wm, &mut core, "glow")["rects"],
            json!({"out": [60.0, 70.0, 40.0, 20.0]}),
            "the shader draws as a layer and gets its box"
        );
        assert_eq!(
            query_node(&mut wm, &mut core, "bare")["rects"],
            json!({}),
            "a shader without a size draws nothing"
        );
    }

    /// The layer composes into a texture of its size: the mesh stretches
    /// it to x 120, and nodes outside the size are drawn nowhere. The
    /// mesh does not move the box of the node inside.
    #[test]
    fn query_cuts_nodes_to_their_ancestor_layer() {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        let mut wm = core.named("wm");
        let setup = json!({"commands": [
            {"create": {"id": "mat", "kind": "group", "parent": "root",
                "props": {"size": [100, 100], "mesh": {"cols": 1, "rows": 1,
                         "points": [[0, 0], [120, 0], [0, 100], [120, 100]]}}}},
            {"create": {"id": "on", "kind": "rect", "parent": "mat",
                "props": {"size": [10, 10], "transform": {"translate": [10, 10]}}}},
            {"create": {"id": "away", "kind": "rect", "parent": "mat",
                "props": {"size": [10, 10], "transform": {"translate": [200, 0]}}}},
        ]});
        wm.ok(&mut core, "scene.apply", setup);
        assert_eq!(
            query_node(&mut wm, &mut core, "on")["rects"],
            json!({"out": [10.0, 10.0, 10.0, 10.0]}),
            "a node inside the layer keeps its box"
        );
        assert_eq!(
            query_node(&mut wm, &mut core, "away")["rects"],
            json!({}),
            "a node outside the size of the layer is drawn nowhere"
        );
    }

    /// The w row divides x by 1 + 0.1 * x, so x 50 lands at 8.33. The
    /// renderer draws x 40 to 50 at 8.0 to 8.33; the affine box would
    /// say 40.0 to 50.0.
    #[test]
    fn query_cuts_a_clip_under_a_perspective_matrix_like_the_renderer() {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        let mut wm = core.named("wm");
        let mut matrix = [0.0; 16];
        for i in [0, 5, 10, 15] {
            matrix[i] = 1.0;
        }
        matrix[3] = 0.1;
        let setup = json!({"commands": [
            {"create": {"id": "win", "kind": "group", "parent": "root",
                "props": {"size": [50, 50], "clip": {},
                          "transform": {"matrix": matrix}}}},
            {"create": {"id": "bit", "kind": "rect", "parent": "win",
                "props": {"size": [10, 10], "transform": {"translate": [40, 0]}}}},
        ]});
        wm.ok(&mut core, "scene.apply", setup);
        let got = query_node(&mut wm, &mut core, "bit")["rects"]["out"]
            .as_array()
            .expect("a rect")
            .iter()
            .map(Value::as_f64)
            .collect::<Option<Vec<f64>>>()
            .expect("six numbers");
        let near = |got: f64, want: f64| (got - want).abs() < 1e-9;
        assert!(
            near(got[0], 8.0) && near(got[1], 0.0) && near(got[2], 1.0 / 3.0) && near(got[3], 2.0),
            "the clip cuts at the projected edge, not the affine one: {got:?}"
        );
    }

    /// The answer waits for the worker that decodes the file.
    #[test]
    fn query_leaves_out_an_image_without_its_asset() {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        let mut wm = core.named("wm");
        let (_dir, path) = png("asset", 4);
        let sent = wm.send(
            "scene.apply",
            json!({"commands": [
                {"create": {"id": "pic", "kind": "image", "parent": "root",
                    "props": {"size": [10, 10], "image": &path}}},
            ]}),
        );
        for _ in 0..1000 {
            if wm.answer(&mut core, sent).is_some() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert_eq!(
            query_node(&mut wm, &mut core, "pic")["rects"],
            json!({"out": [0.0, 0.0, 10.0, 10.0]}),
            "an image with its asset shows"
        );
        core.state.assets.images.forget(&path);
        assert_eq!(
            query_node(&mut wm, &mut core, "pic")["rects"],
            json!({}),
            "without the asset the renderer draws nothing"
        );
        std::fs::remove_file(&path).unwrap();
    }

    /// Writes a gray PNG file of a size and returns its path.
    fn png(name: &str, side: u32) -> (chora_scene::testing::TempDir, String) {
        let dir = chora_scene::testing::TempDir::new("chora-ipc");
        let path = dir.join(format!("{name}.png"));
        let file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
        let mut encoder = png::Encoder::new(file, side, side);
        encoder.set_color(png::ColorType::Grayscale);
        let mut writer = encoder.write_header().unwrap();
        writer
            .write_image_data(&vec![128; (side * side) as usize])
            .unwrap();
        let path = path.to_str().unwrap().to_owned();
        (dir, path)
    }

    #[test]
    fn query_marks_the_focused_surface_and_the_focused_node() {
        let mut core = Core::new();
        let mut wayland = Wayland::connect(&mut core);
        wayland.toplevel(&mut core, "foot");
        let mut wm = core.named("wm");
        let setup = json!({"commands": [
            {"create": {"id": "menu", "kind": "rect", "parent": "root",
                "props": {"size": [10, 10]}}},
            {"attach": {"surface": "s1", "parent": "root"}},
        ]});
        wm.ok(&mut core, "scene.apply", setup);
        assert!(
            query_node(&mut wm, &mut core, "s1")
                .get("focused")
                .is_none(),
            "nothing focused yet"
        );
        wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"focus": {"surface": "s1"}}]}),
        );
        assert_eq!(
            query_node(&mut wm, &mut core, "s1")["focused"],
            json!(true),
            "the focused surface"
        );
        let focus_node = json!({"commands": [{"focus_node": {"node": "menu"}}]});
        wm.ok(&mut core, "scene.apply", focus_node);
        assert_eq!(
            query_node(&mut wm, &mut core, "menu")["focused"],
            json!(true),
            "the focused node"
        );
        wayland.toplevel(&mut core, "edit");
        let take = json!({"commands": [
            {"attach": {"surface": "s2", "parent": "root"}},
            {"focus": {"surface": "s2"}},
        ]});
        wm.ok(&mut core, "scene.apply", take);
        assert!(
            query_node(&mut wm, &mut core, "menu")
                .get("focused")
                .is_none(),
            "a new surface focus ends the node focus"
        );
        assert_eq!(query_node(&mut wm, &mut core, "s2")["focused"], json!(true));
    }

    /// The sorted ids of a `scene.query` with the given parameters.
    fn query_ids(client: &mut Client, core: &mut Core, params: Value) -> Vec<String> {
        let mut ids: Vec<String> = client
            .ok(core, "scene.query", params)
            .as_array()
            .expect("a list")
            .iter()
            .map(|n| n["id"].as_str().expect("an id").to_owned())
            .collect();
        ids.sort();
        ids
    }

    /// Two outputs, a foot surface and a rect owned by "wm", a rect owned
    /// by "other" that only shows on "hdmi", and an invisible rect.
    struct Fixture {
        core: Core,
        _wayland: Wayland,
        _other: Client,
        wm: Client,
    }

    fn fixture() -> Fixture {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        core.add_output("hdmi", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        wayland.toplevel(&mut core, "foot");
        let mut wm = core.named("wm");
        let mut other = core.named("other");
        wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"create": {"id": "here", "kind": "rect", "parent": "root",
                    "props": {"size": [10, 10]}}},
                {"create": {"id": "hidden", "kind": "rect", "parent": "root",
                    "props": {"size": [10, 10], "visible": false}}},
                {"attach": {"surface": "s1", "parent": "root"}},
                {"focus": {"surface": "s1"}},
            ]}),
        );
        other.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"create": {"id": "theirs", "kind": "group", "parent": "root"}},
                {"create": {"id": "far", "kind": "rect", "parent": "root",
                    "props": {"size": [10, 10], "transform": {"translate": [900, 0]}}}},
            ]}),
        );
        Fixture {
            core,
            _wayland: wayland,
            _other: other,
            wm,
        }
    }

    /// The ids a filter of the query on the fixture.
    fn filtered(f: &mut Fixture, filter: &Value) -> Vec<String> {
        query_ids(&mut f.wm, &mut f.core, json!({"filter": filter}))
    }

    #[test]
    fn the_lock_order_stays_above_every_plugin() {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        let mut mc = core.named("mc");
        let mut bar = core.named("bar");
        let (status, message) = mc.fails(
            &mut core,
            "scene.apply",
            json!({"commands": [{"create": {"id": "mc", "kind": "group", "parent": "root",
                "props": {"order": "lock"}}}]}),
        );
        assert_eq!(status, 1, "SceneError::Invalid: {message}");
        assert!(message.contains("lock"), "{message}");
        bar.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"create": {"id": "bar", "kind": "group", "parent": "root",
                "props": {"order": "overlay"}}}]}),
        );
        mc.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"create": {"id": "mc", "kind": "group", "parent": "root",
                "props": {"order": "background"}}}]}),
        );
        let root = mc.ok(&mut core, "scene.query", json!({"selector": "id:root"}));
        assert_eq!(root[0]["children"], json!(["mc", "bar"]), "bottom first");
    }

    #[test]
    fn an_unknown_order_is_refused_at_the_parse_and_not_defaulted() {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        let mut mc = core.named("mc");
        let (status, message) = mc.fails(
            &mut core,
            "scene.apply",
            json!({"commands": [{"create": {"id": "mc", "kind": "group", "parent": "root",
                "props": {"order": "top"}}}]}),
        );
        assert_eq!(status, -32602, "{message}");
        let root = mc.ok(&mut core, "scene.query", json!({"selector": "id:root"}));
        assert_eq!(root[0]["children"], json!([]), "nothing was created");
    }

    #[test]
    fn query_filters_by_owner_kind_app_id_and_focus() {
        let mut f = fixture();
        assert_eq!(
            filtered(&mut f, &json!({"owner": "wm"})),
            ["here", "hidden", "s1"],
            "only the nodes of the owner, root has no owner"
        );
        assert_eq!(
            filtered(&mut f, &json!({"owner": "nobody"})),
            Vec::<String>::new(),
            "no node has the other owner"
        );
        assert_eq!(
            filtered(&mut f, &json!({"kind": "rect"})),
            ["far", "here", "hidden"],
            "only rects"
        );
        assert_eq!(
            filtered(&mut f, &json!({"app_id": "foot"})),
            ["s1"],
            "only the surface of that application"
        );
        assert_eq!(
            filtered(&mut f, &json!({"focused": true})),
            ["s1"],
            "only the focused surface"
        );
        assert_eq!(
            filtered(
                &mut f,
                &json!({"owner": "wm", "app_id": "foot", "focused": true})
            ),
            ["s1"],
            "all fields of a combined filter must match"
        );
    }

    #[test]
    fn query_filters_by_visibility_and_output() {
        let mut f = fixture();
        assert_eq!(
            query_ids(
                &mut f.wm,
                &mut f.core,
                json!({"selector": "*", "filter": {}})
            ),
            query_ids(&mut f.wm, &mut f.core, json!({"selector": "*"})),
            "an empty filter matches everything"
        );
        let visible = filtered(&mut f, &json!({"visible": true}));
        assert!(
            visible.contains(&"here".to_owned()) && visible.contains(&"far".to_owned()),
            "shown nodes are visible"
        );
        assert!(
            !visible.contains(&"hidden".to_owned()),
            "an invisible node shows on no output"
        );
        assert_eq!(
            filtered(&mut f, &json!({"output": "hdmi"})),
            ["far"],
            "only the node that shows on the second output"
        );
        assert_eq!(
            query_ids(
                &mut f.wm,
                &mut f.core,
                json!({"selector": "kind:rect", "filter": {"output": "out"}})
            ),
            ["here"],
            "selector and filter must both match"
        );
        let (error_code, _) = f.wm.fails(&mut f.core, "scene.query", json!({"filter": 3}));
        assert_eq!(
            error_code,
            RpcError::INVALID_PARAMS,
            "a filter that is no object fails"
        );
    }

    #[test]
    fn a_client_socket_sees_focused_only_on_its_own_nodes() {
        let (mut core, dir) = socket_dir("focused");
        let mut admin = core.admin();
        let created = admin.ok(&mut core, "clients.create", json!({"name": "agent"}));
        let ipc = PathBuf::from(created["path"].as_str().unwrap());
        let wayland = PathBuf::from(created["wayland"].as_str().unwrap());
        let mut agent = core.connect_to(&ipc);
        agent.ok(&mut core, "hello", json!({"name": "agent"}));
        let mut windows = Wayland::connect_to(&mut core, &wayland);
        windows.toplevel(&mut core, "app");
        core.state.pressed = Some("agent".into());
        let own = json!({"commands": [
            {"attach": {"surface": "s1", "parent": "root"}},
            {"focus": {"surface": "s1"}},
        ]});
        agent.ok(&mut core, "scene.apply", own);
        let mut wm = core.named("wm");
        let foreign = json!({"commands": [
            {"create": {"id": "hidden", "kind": "rect", "parent": "root",
                "props": {"size": [10, 10]}}},
            {"focus_node": {"node": "hidden"}},
        ]});
        wm.ok(&mut core, "scene.apply", foreign);
        let nodes = agent.ok(&mut core, "scene.query", json!({"selector": "*"}));
        let list = nodes.as_array().expect("a list");
        assert_eq!(list.len(), 1, "{list:?}");
        assert_eq!(list[0]["id"], json!("s1"), "only its own window");
        assert_eq!(list[0]["focused"], json!(true));
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The main socket takes the same names as the sockets of clients.
    #[test]
    fn hello_wants_a_name_of_letters_digits_and_dashes() {
        let mut core = Core::new();
        let mut client = core.connect();
        for name in ["", "Bad Name", "../x", "a b", "Ünicode"] {
            let (_, message) = client.fails(&mut core, "hello", json!({"name": name}));
            assert!(message.contains("lowercase letters"), "{name:?}: {message}");
        }
        client.ok(&mut core, "hello", json!({"name": "atk"}));
    }

    #[test]
    fn hello_names_a_connection_once() {
        let mut core = Core::new();
        let mut client = core.connect();
        client.ok(&mut core, "hello", json!({"name": "wm"}));
        assert_eq!(core.state.ipc.name(1), None);
        assert_eq!(core.state.ipc.name(0), Some("wm"));
        let (error_code, message) = client.fails(&mut core, "hello", json!({"name": "other"}));
        assert_eq!(
            (error_code, message.as_str()),
            (REJECTED, "hello was sent already")
        );
    }

    /// The full answer of the core, and a missing `protocol` means a
    /// client from before the versioning (D29).
    #[test]
    fn hello_without_a_protocol_gets_the_full_answer() {
        let mut core = Core::new();
        let mut client = core.connect();
        let answer = client.ok(&mut core, "hello", json!({"name": "wm"}));
        assert_eq!(
            answer,
            json!({
                "version": chora_scene::ipc::VERSION,
                "protocol": chora_scene::ipc::PROTOCOL,
                "features": [],
                "software": false,
            })
        );
    }

    /// The answer tells whether the core renders in software, as on
    /// llvmpipe, so that a client can choose a cheaper look.
    #[test]
    fn hello_tells_a_software_renderer() {
        let mut core = Core::with_renderer();
        let mut client = core.connect();
        let answer = client.ok(&mut core, "hello", json!({"name": "wm"}));
        assert_eq!(
            answer["software"],
            json!(true),
            "the tests render on llvmpipe"
        );
    }

    #[test]
    fn hello_with_an_equal_protocol_answers_with_the_core_own_values() {
        let mut core = Core::new();
        let mut client = core.connect();
        let answer = client.ok(
            &mut core,
            "hello",
            json!({"name": "wm", "protocol": 1, "features": ["drag"]}),
        );
        assert_eq!(answer["protocol"], json!(chora_scene::ipc::PROTOCOL));
        assert_eq!(answer["features"], json!([]), "the core tells its own");
    }

    #[test]
    fn hello_with_a_lower_protocol_works() {
        let mut core = Core::new();
        let mut client = core.connect();
        client.ok(&mut core, "hello", json!({"name": "wm", "protocol": 0}));
    }

    /// Beyond u32 the answer is still the protocol code.
    #[test]
    fn hello_with_a_higher_protocol_fails_with_the_protocol_code() {
        let mut core = Core::new();
        let mut client = core.connect();
        let (error_code, message) =
            client.fails(&mut core, "hello", json!({"name": "wm", "protocol": 2}));
        assert_eq!(error_code, RpcError::UNSUPPORTED_PROTOCOL);
        assert!(
            message.contains("client protocol 2") && message.contains("core protocol 1"),
            "{message}"
        );
        let (error_code, _) = client.fails(
            &mut core,
            "hello",
            json!({"name": "wm", "protocol": 1u64 << 40}),
        );
        assert_eq!(error_code, RpcError::UNSUPPORTED_PROTOCOL);
    }

    #[test]
    fn requests_that_need_a_name_wait_for_hello() {
        let mut core = Core::new();
        let mut client = core.connect();
        for (method, params) in [
            ("scene.apply", rect("r")),
            ("input.grab", json!({"binding": "Super+a"})),
            ("methods.export", json!({"names": ["go"]})),
            ("input.inject", json!({"actions": []})),
        ] {
            let (error_code, message) = client.fails(&mut core, method, params);
            assert_eq!(
                (error_code, message.as_str()),
                (REJECTED, "send hello first"),
                "{method}"
            );
        }
    }

    #[test]
    fn a_line_that_is_no_request_gets_a_parse_error() {
        let mut core = Core::new();
        let mut client = core.connect();
        client.send_line(b"{nope");
        core.dispatch();
        let responses = client.responses();
        assert_eq!(responses.len(), 1);
        assert_eq!(responses[0]["id"], Value::Null);
        assert_eq!(responses[0]["error"]["code"], -32700);
        assert!(
            !client.closed(&mut core),
            "a parse error keeps the connection"
        );
    }

    #[test]
    fn an_unknown_method_and_wrong_params_fail_with_their_codes() {
        let mut core = Core::new();
        let mut client = core.named("wm");
        let (error_code, _) = client.fails(&mut core, "scene.drop", json!({}));
        assert_eq!(error_code, RpcError::METHOD_NOT_FOUND);
        let (error_code, _) = client.fails(&mut core, "scene.query", json!({"selector": 3}));
        assert_eq!(error_code, RpcError::INVALID_PARAMS);
        let (error_code, _) =
            client.fails(&mut core, "scene.query", json!({"selector": "*", "x": 1}));
        assert_eq!(error_code, RpcError::INVALID_PARAMS, "unknown fields fail");
        let (error_code, _) = client.fails(&mut core, "scene.query", json!({"selector": "size:3"}));
        assert_eq!(
            error_code,
            RpcError::INVALID_PARAMS,
            "a wrong selector fails"
        );
    }

    #[test]
    fn the_connections_of_a_name_share_keep_nodes() {
        let mut core = Core::new();
        let mut first = core.connect();
        first.ok(
            &mut core,
            "hello",
            json!({"name": "wm", "keep_nodes": true}),
        );
        let mut second = core.connect();
        let (error_code, message) = second.fails(&mut core, "hello", json!({"name": "wm"}));
        assert_eq!(error_code, RpcError::NAME_TAKEN);
        assert_eq!(
            message,
            "\"wm\" is in use with keep_nodes true and resume false"
        );
        second.ok(
            &mut core,
            "hello",
            json!({"name": "wm", "keep_nodes": true}),
        );
    }

    /// Gate check 9 of 0.7: each error code has a test that provokes it.
    /// Code 2 has `a_gone_surface_has_its_own_code` in `transaction.rs`,
    /// code 3 `hello_with_a_higher_protocol_fails_with_the_protocol_code`
    /// above.
    #[test]
    fn a_method_without_its_grant_answers_missing_capability() {
        let mut core = Core::new();
        let mut agent = core.named("agent");
        let (error_code, _) = agent.fails(&mut core, "screen.capture", json!({}));
        assert_eq!(error_code, RpcError::MISSING_CAPABILITY);
    }

    #[test]
    fn a_command_for_a_missing_node_answers_unknown_node() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        let error = wm
            .call(
                &mut core,
                "scene.apply",
                json!({"commands": [{"update": {"id": "n9", "props": {"visible": false}}}]}),
            )
            .expect_err("the node does not exist");
        assert_eq!(error["code"], RpcError::UNKNOWN_NODE);
        assert_eq!(error["data"]["command"], 0, "data names the command");
    }

    #[test]
    fn a_second_hello_of_a_live_name_answers_name_taken() {
        let mut core = Core::new();
        let _wm = core.named("wm");
        let mut second = core.connect();
        let (error_code, _) =
            second.fails(&mut core, "hello", json!({"name": "wm", "resume": true}));
        assert_eq!(error_code, RpcError::NAME_TAKEN);
    }

    /// Review A1, high 1: while a name is connected, another program may
    /// not say `hello` under it, so a script cannot answer as `mc`; the
    /// same process may, and so may the same program, such as a second
    /// `choractl`.
    #[test]
    fn a_live_name_belongs_to_its_program() {
        let mut core = Core::new();
        let _mc = core.named("mc");
        let mut script = core.connect();
        let last = |core: &mut Core| *core.state.ipc.conns.keys().max().unwrap();
        let id = last(&mut core);
        let conn = core.state.ipc.conns.get_mut(&id).unwrap();
        conn.pid = Pid::from_raw(1_000_000);
        conn.exe = Some("/usr/bin/python3".into());
        let (error_code, message) = script.fails(&mut core, "hello", json!({"name": "mc"}));
        assert_eq!(error_code, RpcError::NAME_TAKEN);
        assert!(message.contains("another program"), "{message}");
        let mut same = core.connect();
        same.ok(&mut core, "hello", json!({"name": "mc"}));
        let mut twin = core.connect();
        let id = last(&mut core);
        core.state.ipc.conns.get_mut(&id).unwrap().pid = Pid::from_raw(1_000_001);
        twin.ok(&mut core, "hello", json!({"name": "mc"}));
    }

    #[test]
    fn an_admin_method_off_the_admin_socket_answers_its_code() {
        let mut core = Core::new();
        let mut agent = core.named("agent");
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        let (error_code, message) = agent.fails(&mut core, "grants.set", grant);
        assert_eq!(error_code, RpcError::ADMIN_SOCKET_ONLY);
        assert!(message.contains("only on the admin socket"), "{message}");
    }

    /// A refused transaction says which of its commands failed.
    #[test]
    fn a_refused_transaction_logs_the_place_of_the_command() {
        let log = logged(|| {
            let mut core = Core::new();
            let mut agent = core.named("agent");
            let group = json!({"create": {"id": "g", "kind": "group", "parent": "root"}});
            agent.fails(
                &mut core,
                "scene.apply",
                json!({"commands": [group, group]}),
            );
        });
        let line = log.lines().find(|l| l.contains("refused")).expect(&log);
        assert!(line.contains("code=1 command=1"), "{line}");
    }

    /// A refused request leaves a line at info with the client and the
    /// code, and nothing of its parameters, which can carry typed text.
    #[test]
    fn a_refused_request_logs_its_client_and_code_without_its_parameters() {
        let log = logged(|| {
            let mut core = Core::new();
            let mut agent = core.named("agent");
            let typed = json!({"actions": [{"type": "text", "text": "hunter2"}]});
            let (error_code, _) = agent.fails(&mut core, "input.inject", typed);
            assert_eq!(error_code, RpcError::MISSING_CAPABILITY);
        });
        let line = log
            .lines()
            .find(|l| l.contains("refused"))
            .unwrap_or_else(|| panic!("no line of the refusal: {log}"));
        assert!(
            line.contains("INFO") && line.contains("client=\"agent\"") && line.contains("code=4"),
            "{line}"
        );
        assert!(!line.contains("command="), "no transaction: {line}");
        assert!(!log.contains("hunter2"), "{log}");
    }

    /// A client socket gets an activation token over IPC only with the
    /// capability: such a token belongs to no client and skips the focus
    /// rule of its own tokens.
    #[test]
    fn a_client_socket_gets_activation_tokens_only_with_the_capability() {
        let (mut core, dir) = socket_dir("token");
        let mut admin = core.admin();
        let (mut agent, _) = fixed(&mut core, &mut admin, "agent");
        let (error_code, _) = agent.fails(&mut core, "activation.token", Value::Null);
        assert_eq!(error_code, RpcError::MISSING_CAPABILITY);
        let create = json!({"name": "runner", "capabilities": ["activation.token"]});
        admin.ok(&mut core, "clients.create", create);
        let path = dir.join("clients/runner/ipc.sock");
        let mut runner = core.connect_to(&path);
        runner.ok(&mut core, "hello", json!({"name": "runner"}));
        let answer = runner.ok(&mut core, "activation.token", Value::Null);
        assert!(answer["token"].is_string(), "{answer}");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `session.quit` ends the main loop after its answer; a client socket
    /// needs the capability, so an agent cannot end the session.
    #[test]
    fn session_quit_stops_the_loop_and_needs_the_capability_on_a_client_socket() {
        let (mut core, dir) = socket_dir("quit");
        let mut admin = core.admin();
        let (mut agent, _) = fixed(&mut core, &mut admin, "agent");
        let (error_code, _) = agent.fails(&mut core, "session.quit", Value::Null);
        assert_eq!(error_code, RpcError::MISSING_CAPABILITY);
        let mut plugin = core.connect();
        let (error_code, _) = plugin.fails(&mut core, "session.quit", Value::Null);
        assert_eq!(error_code, RpcError::REJECTED, "hello first");
        plugin.ok(&mut core, "hello", json!({"name": "xp"}));
        let id = plugin.send("session.quit", Value::Null);
        let mut turns = 0;
        core.event_loop
            .run(Duration::from_millis(10), &mut core.state, |state| {
                state.after_events();
                turns += 1;
                if turns == 50 {
                    state.loop_signal.stop();
                }
            })
            .unwrap();
        assert!(turns < 50, "session.quit stops the loop");
        let answer = plugin.responses();
        assert_eq!(answer[0]["id"], id);
        assert_eq!(answer[0]["result"], Value::Null, "{answer:?}");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A confined agent calls no plugin method without the capability, so
    /// it cannot ask a window manager for the focus.
    #[test]
    fn a_client_socket_calls_methods_only_with_the_capability() {
        let (mut core, dir) = socket_dir("call");
        let mut admin = core.admin();
        let call = json!({"client": "wm", "method": "focus"});
        let (mut agent, _) = fixed(&mut core, &mut admin, "agent");
        let (error_code, _) = agent.fails(&mut core, "methods.call", call.clone());
        assert_eq!(error_code, RpcError::MISSING_CAPABILITY);
        let create = json!({"name": "caller", "capabilities": ["methods.call"]});
        admin.ok(&mut core, "clients.create", create);
        let mut caller = core.connect_to(&dir.join("clients/caller/ipc.sock"));
        caller.ok(&mut core, "hello", json!({"name": "caller"}));
        let (error_code, message) = caller.fails(&mut core, "methods.call", call);
        assert_eq!(
            error_code,
            RpcError::REJECTED,
            "the grant lets the call pass"
        );
        assert_eq!(message, "wm.focus is no exported method");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// `choractl mcp` confines its connection of the main socket: the
    /// rules of a client socket hold until a grant of its name opens them.
    /// Another connection of the name without the flag stays free.
    #[test]
    fn a_confined_main_socket_connection_needs_the_grants_of_a_client_socket() {
        let mut core = Core::new();
        let mut admin = core.admin();
        let mut mc = core.named("mc");
        let names = json!({"names": [{"name": "app.open", "privileged": true}]});
        mc.ok(&mut core, "methods.export", names);
        let mut mcp = core.connect();
        mcp.ok(
            &mut core,
            "hello",
            json!({"name": "voice-mcp", "confined": true}),
        );
        let open = json!({"client": "mc", "method": "app.open", "params": {}});
        for (method, params) in [
            ("methods.call", open.clone()),
            ("activation.token", Value::Null),
            ("session.quit", Value::Null),
        ] {
            let (error_code, message) = mcp.fails(&mut core, method, params);
            assert_eq!(error_code, RpcError::MISSING_CAPABILITY, "{method}");
            assert!(message.contains("choractl grant voice-mcp"), "{message}");
        }
        let grant = json!({"client": "voice-mcp", "capabilities": ["methods.call"]});
        admin.ok(&mut core, "grants.set", grant);
        let (error_code, message) = mcp.fails(&mut core, "methods.call", open.clone());
        assert_eq!(error_code, RpcError::MISSING_CAPABILITY);
        assert!(message.contains("methods.privileged"), "{message}");
        let grant = json!({"client": "voice-mcp", "capabilities": ["methods.privileged"]});
        admin.ok(&mut core, "grants.set", grant);
        mcp.send("methods.call", open);
        assert_eq!(mc.event_names(&mut core), ["method.called"]);
        let mut free = core.connect();
        free.ok(&mut core, "hello", json!({"name": "other"}));
        free.ok(&mut core, "activation.token", Value::Null);
    }

    /// The scene rules of a client socket hold for a confined connection
    /// of the main socket too: only own assets, and no camera.
    #[test]
    fn a_confined_main_socket_connection_has_the_scene_rules() {
        let mut core = Core::new();
        let mut mcp = core.connect();
        let hello = json!({"name": "voice-mcp", "confined": true});
        mcp.ok(&mut core, "hello", hello);
        let image = json!({"commands": [{"create": {"id": "i", "kind": "image",
            "parent": "root", "props": {"image": "/etc/hostname"}}}]});
        let (_, message) = mcp.fails(&mut core, "scene.apply", image);
        assert!(message.contains("only its own assets"), "{message}");
        let camera = json!({"commands": [{"camera": {"output": "DP-1"}}]});
        let (_, message) = mcp.fails(&mut core, "scene.apply", camera);
        assert!(message.contains("no camera commands"), "{message}");
    }

    /// The connections of a name are all confined or all free: the event
    /// connection of `choractl mcp` is confined too, and a free one cannot
    /// join a confined name, nor the other way round.
    #[test]
    fn the_connections_of_a_name_share_confinement() {
        let mut core = Core::new();
        let confined = json!({"name": "voice-mcp", "confined": true});
        let mut first = core.connect();
        first.ok(&mut core, "hello", confined.clone());
        let mut free = core.connect();
        let hello = json!({"name": "voice-mcp", "confined": false});
        let (error_code, message) = free.fails(&mut core, "hello", hello);
        assert_eq!(error_code, RpcError::NAME_TAKEN);
        assert!(message.contains("confined"), "{message}");
        let mut events = core.connect();
        events.ok(&mut core, "hello", confined);
        events.ok(&mut core, "input.grab", json!({"binding": "Alt+y"}));
        events.ok(&mut core, "events.subscribe", json!({"events": []}));
        let mut other = core.connect();
        other.ok(&mut core, "hello", json!({"name": "other"}));
        let mut late = core.connect();
        let hello = json!({"name": "other", "confined": true});
        let (error_code, _) = late.fails(&mut core, "hello", hello);
        assert_eq!(error_code, RpcError::NAME_TAKEN);
    }

    /// Plugin settings hold commands that the plugin runs: a client socket
    /// with `methods.call` alone cannot write them, nor call a method that
    /// the export marks privileged (W12).
    #[test]
    fn a_client_socket_writes_settings_only_with_the_capability() {
        let (mut core, dir) = socket_dir("settings");
        let mut admin = core.admin();
        let create = json!({"name": "caller", "capabilities": ["methods.call"]});
        admin.ok(&mut core, "clients.create", create);
        let mut caller = core.connect_to(&dir.join("clients/caller/ipc.sock"));
        caller.ok(&mut core, "hello", json!({"name": "caller"}));
        let mut mc = core.named("mc");
        let names = json!({"names": ["look", {"name": "app.open", "privileged": true}]});
        mc.ok(&mut core, "methods.export", names);
        let open = json!({"client": "mc", "method": "app.open", "params": {}});
        let (error_code, message) = caller.fails(&mut core, "methods.call", open);
        assert_eq!(error_code, RpcError::MISSING_CAPABILITY, "{message}");
        let look = json!({"client": "mc", "method": "look", "params": {}});
        caller.send("methods.call", look);
        assert_eq!(
            mc.event_names(&mut core),
            ["method.called"],
            "a plain method passes"
        );
        for method in ["settings.set", "settings.reload"] {
            let call = json!({"client": "wm", "method": method, "params": {}});
            let (error_code, message) = caller.fails(&mut core, "methods.call", call);
            assert_eq!(error_code, RpcError::MISSING_CAPABILITY, "{method}");
            assert!(message.contains("methods.privileged"), "{message}");
        }
        let get = json!({"client": "wm", "method": "settings.get"});
        let (error_code, _) = caller.fails(&mut core, "methods.call", get);
        assert_eq!(
            error_code,
            RpcError::REJECTED,
            "settings.get needs no grant"
        );
        let create =
            json!({"name": "writer", "capabilities": ["methods.call", "methods.privileged"]});
        admin.ok(&mut core, "clients.create", create);
        let mut writer = core.connect_to(&dir.join("clients/writer/ipc.sock"));
        writer.ok(&mut core, "hello", json!({"name": "writer"}));
        let call = json!({"client": "wm", "method": "settings.set", "params": {}});
        let (error_code, message) = writer.fails(&mut core, "methods.call", call.clone());
        assert_eq!(
            error_code,
            RpcError::REJECTED,
            "the grant lets the call pass"
        );
        assert_eq!(message, "wm.settings.set is no exported method");
        let mut main = core.named("main");
        let (error_code, _) = main.fails(&mut core, "methods.call", call);
        assert_eq!(error_code, RpcError::REJECTED, "the main socket may always");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_name_connects_with_its_first_and_disconnects_with_its_last_connection() {
        let mut core = Core::new();
        let mut watcher = core.named("watcher");
        let events = json!({"events": ["client.connected", "client.disconnected"]});
        watcher.ok(&mut core, "events.subscribe", events);
        let first = core.named("wm");
        let second = core.named("wm");
        assert_eq!(watcher.event_names(&mut core), ["client.connected"]);
        drop(first);
        assert_eq!(watcher.event_names(&mut core), Vec::<String>::new());
        drop(second);
        assert_eq!(watcher.event_names(&mut core), ["client.disconnected"]);
    }

    #[test]
    fn the_nodes_of_a_name_go_with_its_last_connection() {
        let mut core = Core::new();
        let mut reader = core.named("reader");
        let mut wm = core.named("wm");
        wm.ok(&mut core, "scene.apply", rect("r"));
        let mut kept = core.connect();
        kept.ok(
            &mut core,
            "hello",
            json!({"name": "panel", "keep_nodes": true}),
        );
        kept.ok(&mut core, "scene.apply", rect("k"));
        assert_eq!(ids(&mut reader, &mut core, "kind:rect"), ["k", "r"]);
        drop(wm);
        drop(kept);
        core.dispatch();
        assert_eq!(ids(&mut reader, &mut core, "kind:rect"), ["k"]);
    }

    /// A window manager with `resume` that holds a group with meta and a
    /// transform, two rects in it in order, and the surface `s1` of a
    /// toplevel in it.
    fn resumable(core: &mut Core) -> (Client, Wayland) {
        let mut wayland = Wayland::connect(core);
        wayland.toplevel(core, "foot");
        let mut wm = hello_resume(core);
        let size = json!({"size": [1, 1]});
        let commands = json!({"commands": [
            {"create": {"id": "g", "kind": "group", "parent": "root",
                "props": {"meta": {"tag": "9"}, "transform": {"translate": [40, 50]}}}},
            {"create": {"id": "a", "kind": "rect", "parent": "g", "props": size}},
            {"create": {"id": "b", "kind": "rect", "parent": "g", "props": size}},
            {"attach": {"surface": "s1", "parent": "g"}},
        ]});
        wm.ok(core, "scene.apply", commands);
        (wm, wayland)
    }

    fn hello_resume(core: &mut Core) -> Client {
        let mut wm = core.connect();
        wm.ok(core, "hello", json!({"name": "wm", "resume": true}));
        wm
    }

    fn owned(reader: &mut Client, core: &mut Core) -> Value {
        reader.ok(core, "scene.query", json!({"selector": "owner:wm"}))
    }

    fn remove_s1_to(to: &str) -> Value {
        json!({"commands": [{"remove": {"id": "s1", "to": to}}]})
    }

    fn attach_s1(parent: &str) -> Value {
        json!({"commands": [{"attach": {"surface": "s1", "parent": parent}}]})
    }

    /// A window manager with a group that claims an area.
    fn claimer(core: &mut Core, name: &str, claim: [f64; 4]) -> Client {
        let mut wm = core.named(name);
        let group = json!({"commands": [{"create": {"id": name, "kind": "group",
            "parent": "root", "props": {"claim": claim}}}]});
        wm.ok(core, "scene.apply", group);
        wm
    }

    fn reserved_for(core: &Core, surface: &str) -> Option<String> {
        core.state.scene.node(surface).and_then(|n| n.to.clone())
    }

    #[test]
    fn a_new_toplevel_goes_to_the_focus_or_the_smallest_claim_under_the_pointer() {
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let mut a = claimer(&mut core, "a", [0.0, 0.0, 800.0, 600.0]);
        let _b = claimer(&mut core, "b", [100.0, 100.0, 200.0, 200.0]);
        let mut wayland = Wayland::connect(&mut core);
        core.state.pointer_layout = (150.0, 150.0).into();
        wayland.toplevel(&mut core, "one");
        assert_eq!(reserved_for(&core, "s1").as_deref(), Some("b"), "smallest");
        let (_, message) = a.fails(&mut core, "scene.apply", attach_s1("a"));
        assert!(message.contains("reserved"), "{message}");
        core.state.pointer_layout = (500.0, 500.0).into();
        wayland.toplevel(&mut core, "two");
        assert_eq!(reserved_for(&core, "s2").as_deref(), Some("a"));
        let take = json!({"commands": [{"attach": {"surface": "s2", "parent": "a"}},
            {"focus": {"surface": "s2"}}]});
        a.ok(&mut core, "scene.apply", take);
        core.state.pointer_layout = (150.0, 150.0).into();
        wayland.toplevel(&mut core, "three");
        assert_eq!(reserved_for(&core, "s3").as_deref(), Some("a"), "the focus");
    }

    /// With no focus and the pointer in no claim, a new toplevel goes to
    /// the window manager that connected first, not to the one that joined
    /// last nor to the first name (ti-38).
    #[test]
    fn a_new_toplevel_with_the_pointer_in_no_claim_goes_to_the_first_manager() {
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let _first = claimer(&mut core, "tiling", [0.0, 40.0, 800.0, 530.0]);
        let _joined = claimer(&mut core, "a-look", [0.0, 40.0, 800.0, 560.0]);
        let mut wayland = Wayland::connect(&mut core);
        core.state.pointer_layout = (0.0, 0.0).into();
        wayland.toplevel(&mut core, "one");
        assert_eq!(reserved_for(&core, "s1").as_deref(), Some("tiling"));
    }

    /// A click of a button at a point of the scene, real or injected.
    fn click_at(core: &mut Core, at: (f64, f64), injected: bool) {
        use smithay::backend::input::{ButtonState, InputTime};
        core.state.pointer_layout = at.into();
        for state in [ButtonState::Pressed, ButtonState::Released] {
            crate::input::press_button(&mut core.state, 272, state, InputTime::now(), injected);
        }
    }

    /// A click of the user on the empty claim of another window manager
    /// chooses that one for the next new window, before the focused one
    /// (D55): who clicks the empty screen on the right expects the window
    /// there. An injected click chooses nobody, a click in the claim of
    /// the focused manager gives the choice back, and so does a change of
    /// the focus.
    #[test]
    fn a_click_on_the_empty_claim_of_a_manager_chooses_it_for_a_new_window() {
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let mut a = claimer(&mut core, "a", [0.0, 0.0, 400.0, 600.0]);
        let _b = claimer(&mut core, "b", [400.0, 0.0, 400.0, 600.0]);
        let mut wayland = Wayland::connect(&mut core);
        core.state.pointer_layout = (100.0, 100.0).into();
        wayland.toplevel(&mut core, "one");
        let take = |surface: &str| {
            json!({"commands": [{"attach": {"surface": surface, "parent": "a"}},
                {"focus": {"surface": surface}}]})
        };
        a.ok(&mut core, "scene.apply", take("s1"));
        click_at(&mut core, (600.0, 300.0), true);
        wayland.toplevel(&mut core, "two");
        assert_eq!(reserved_for(&core, "s2").as_deref(), Some("a"), "injected");
        click_at(&mut core, (600.0, 300.0), false);
        wayland.toplevel(&mut core, "three");
        assert_eq!(reserved_for(&core, "s3").as_deref(), Some("b"), "the click");
        wayland.toplevel(&mut core, "four");
        assert_eq!(reserved_for(&core, "s4").as_deref(), Some("b"), "it lasts");
        click_at(&mut core, (100.0, 500.0), false);
        wayland.toplevel(&mut core, "five");
        assert_eq!(reserved_for(&core, "s5").as_deref(), Some("a"), "back");
        click_at(&mut core, (600.0, 300.0), false);
        a.ok(&mut core, "scene.apply", take("s2"));
        wayland.toplevel(&mut core, "six");
        assert_eq!(
            reserved_for(&core, "s6").as_deref(),
            Some("a"),
            "a new focus"
        );
    }

    /// A key that a window manager grabbed is an act of the person
    /// toward it, as a click on its empty screen is: when the pointer or
    /// the keyboard focus is in its claim, the window that the key starts
    /// opens there, not where the last click chose (M4). Elsewhere, and
    /// for an injected key, the key chooses nobody.
    #[test]
    fn a_grabbed_key_of_the_user_chooses_its_manager_where_the_person_is() {
        use smithay::backend::input::{InputTime, KeyState};
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let mut a = claimer(&mut core, "a", [0.0, 0.0, 400.0, 600.0]);
        let _b = claimer(&mut core, "b", [400.0, 0.0, 400.0, 600.0]);
        a.ok(&mut core, "input.grab", json!({"binding": "Super+Return"}));
        let mut wayland = Wayland::connect(&mut core);
        click_at(&mut core, (600.0, 300.0), false);
        let key = |core: &mut Core, code: u32, state, injected| {
            crate::input::key(
                &mut core.state,
                (code + 8).into(),
                state,
                InputTime::now(),
                injected,
            );
        };
        let super_return = |core: &mut Core, injected| {
            for (code, state) in [
                (125, KeyState::Pressed),
                (28, KeyState::Pressed),
                (28, KeyState::Released),
                (125, KeyState::Released),
            ] {
                key(core, code, state, injected);
            }
        };
        super_return(&mut core, false);
        wayland.toplevel(&mut core, "one");
        let one = reserved_for(&core, "s1");
        assert_eq!(one.as_deref(), Some("b"), "the pointer is in b");
        core.state.pointer_layout = (100.0, 300.0).into();
        super_return(&mut core, true);
        wayland.toplevel(&mut core, "two");
        let two = reserved_for(&core, "s2");
        assert_eq!(two.as_deref(), Some("b"), "injected");
        super_return(&mut core, false);
        wayland.toplevel(&mut core, "three");
        let three = reserved_for(&core, "s3");
        assert_eq!(three.as_deref(), Some("a"), "the pointer is in a");
    }

    /// Two looks on one screen: the person works in `b`, which holds the
    /// keyboard, and a key that only `a` binds starts a terminal. It opens
    /// in `b`, wherever the pointer rests; it went to `a` when the pointer
    /// lay in the claim of `a`, which is most of the screen (12-25).
    #[test]
    fn a_grabbed_key_keeps_the_next_window_with_the_look_on_the_same_screen() {
        use crate::input::tests::{RETURN, SUPER};
        use smithay::backend::input::{InputTime, KeyState};
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let mut a = claimer(&mut core, "a", [0.0, 30.0, 800.0, 570.0]);
        let mut b = claimer(&mut core, "b", [0.0, 0.0, 800.0, 600.0]);
        a.ok(&mut core, "input.grab", json!({"binding": "Super+Return"}));
        let focus = json!({"commands": [{"focus_node": {"node": "b"}}]});
        b.ok(&mut core, "scene.apply", focus);
        let mut wayland = Wayland::connect(&mut core);
        for (surface, pointer) in [("s1", (0.0, 0.0)), ("s2", (400.0, 300.0))] {
            core.state.pointer_layout = pointer.into();
            for (code, state) in [
                (SUPER, KeyState::Pressed),
                (RETURN, KeyState::Pressed),
                (RETURN, KeyState::Released),
                (SUPER, KeyState::Released),
            ] {
                let keycode = (code + 8).into();
                crate::input::key(&mut core.state, keycode, state, InputTime::now(), false);
            }
            wayland.toplevel(&mut core, surface);
            let got = reserved_for(&core, surface);
            assert_eq!(got.as_deref(), Some("b"), "the pointer at {pointer:?}");
        }
    }

    /// The same key where a window of a manager of a face has the
    /// keyboard and the pointer rests on the claim of the screen's
    /// manager: its chord still chooses it for the next new window (M4),
    /// a window in the look the person pointed at, and the keys of the
    /// face stay with the face: its own chord ends that choice.
    #[test]
    fn a_grabbed_key_of_the_screen_chooses_it_over_the_window_of_a_face() {
        use crate::input::tests::key_presses;
        use crate::input::tests::{E, F1, SUPER, face_window_with_a_chord_on_the_screen};
        use smithay::backend::input::{InputTime, KeyState};
        let (mut core, mut face, mut space, mut wayland) = face_window_with_a_chord_on_the_screen();
        let chord = |core: &mut Core, code: u32| {
            for (code, state) in [
                (SUPER, KeyState::Pressed),
                (code, KeyState::Pressed),
                (code, KeyState::Released),
                (SUPER, KeyState::Released),
            ] {
                let keycode = (code + 8).into();
                crate::input::key(&mut core.state, keycode, state, InputTime::now(), false);
            }
        };
        chord(&mut core, F1);
        let got = key_presses(&mut space, &mut core);
        assert_eq!(got.len(), 1, "the screen gets its chord: {got:?}");
        wayland.toplevel(&mut core, "two");
        let two = reserved_for(&core, "s2");
        assert_eq!(two.as_deref(), Some("space"), "the pointer is in space");
        chord(&mut core, E);
        let got = key_presses(&mut face, &mut core);
        assert!(
            got.iter().any(|e| e["binding"] == "Super+e"),
            "the face gets its chord: {got:?}"
        );
        wayland.toplevel(&mut core, "three");
        let three = reserved_for(&core, "s3");
        assert_eq!(three.as_deref(), Some("face"), "its chord ends the choice");
    }

    /// Where a surface is: `(owner, parent, reserved for)`.
    fn whereabouts(core: &Core, surface: &str) -> (Option<String>, Option<String>, Option<String>) {
        let node = core.state.scene.node(surface).unwrap();
        (node.owner.clone(), node.parent.clone(), node.to.clone())
    }

    /// Whether a client heard `surface.detached` of s1.
    fn heard_s1(client: &mut Client, core: &mut Core) -> bool {
        client
            .events_now(core)
            .iter()
            .any(|e| e["params"]["event"] == "surface.detached" && e["params"]["surface"] == "s1")
    }

    /// The core shows a free surface itself at the top left of the first
    /// output when no window manager is left; it is still free to take.
    fn placed_by_the_core(core: &Core) -> bool {
        let shown = whereabouts(core, "s1") == (None, Some(chora_scene::ROOT.into()), None);
        shown
            && core
                .state
                .scene
                .draw_list()
                .iter()
                .any(|p| p.node.id == "s1")
    }

    /// No window manager is left: the core shows the window.
    #[test]
    fn a_reservation_for_a_keep_nodes_client_ends_with_it() {
        let mut core = Core::new();
        let (mut wm, _wayland) = resumable(&mut core);
        let mut agent = core.connect();
        agent.ok(
            &mut core,
            "hello",
            json!({"name": "agent", "keep_nodes": true}),
        );
        let group = json!({"commands": [{"create": {"id": "agent", "kind": "group",
            "parent": "root", "props": {"claim": [0, 0, 10, 10]}}}]});
        agent.ok(&mut core, "scene.apply", group);
        let mut other = core.named("other");
        wm.ok(&mut core, "scene.apply", remove_s1_to("agent"));
        drop(agent);
        core.dispatch();
        assert!(placed_by_the_core(&core), "{:?}", whereabouts(&core, "s1"));
        other.ok(&mut core, "scene.apply", attach_s1("root"));
    }

    /// A window manager that never attaches a surface given to it does not
    /// hide it for good (D55): after a while it goes back to the giver,
    /// and when the giver does not take it either, the core shows it.
    #[test]
    fn a_reservation_that_nobody_attaches_goes_back_to_the_giver_then_shows() {
        let mut core = Core::new();
        core.state.time.stop();
        let (mut wm, _wayland) = resumable(&mut core);
        let claim =
            json!({"commands": [{"update": {"id": "g", "props": {"claim": [0, 0, 10, 10]}}}]});
        wm.ok(&mut core, "scene.apply", claim);
        wm.ok(&mut core, "events.subscribe", json!({"events": []}));
        let mut wm2 = claimer(&mut core, "wm2", [0.0, 0.0, 10.0, 10.0]);
        wm2.ok(&mut core, "events.subscribe", json!({"events": []}));
        let mut other = claimer(&mut core, "other", [0.0, 0.0, 5.0, 5.0]);
        other.ok(&mut core, "events.subscribe", json!({"events": []}));
        wm.ok(&mut core, "scene.apply", remove_s1_to("wm2"));
        assert!(heard_s1(&mut wm2, &mut core));
        core.advance(crate::state::RESERVATION / 2);
        assert_eq!(reserved_for(&core, "s1").as_deref(), Some("wm2"));
        core.advance(crate::state::RESERVATION);
        assert_eq!(
            reserved_for(&core, "s1").as_deref(),
            Some("wm"),
            "the giver first"
        );
        assert!(heard_s1(&mut wm, &mut core));
        assert!(!heard_s1(&mut other, &mut core), "no race of all managers");
        core.advance(crate::state::RESERVATION * 2);
        assert!(placed_by_the_core(&core), "{:?}", whereabouts(&core, "s1"));
        other.ok(&mut core, "scene.apply", attach_s1("other"));
    }

    /// A window that no window manager takes shows after a while, also
    /// one that never had a window manager.
    #[test]
    fn a_new_window_without_a_window_manager_shows() {
        let mut core = Core::new();
        core.state.time.stop();
        core.add_output("A", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        wayland.toplevel(&mut core, "foot");
        assert_eq!(whereabouts(&core, "s1"), (None, None, None));
        core.advance(crate::state::RESERVATION * 2);
        assert!(placed_by_the_core(&core), "{:?}", whereabouts(&core, "s1"));
    }

    /// A receiver that goes between the give and the attach: the window
    /// goes back to the giver at once, not to the first manager.
    #[test]
    fn a_window_given_to_a_client_that_goes_returns_to_the_giver() {
        let mut core = Core::new();
        let (mut wm, _wayland) = resumable(&mut core);
        let claim =
            json!({"commands": [{"update": {"id": "g", "props": {"claim": [0, 0, 10, 10]}}}]});
        wm.ok(&mut core, "scene.apply", claim);
        wm.ok(&mut core, "events.subscribe", json!({"events": []}));
        let mut other = claimer(&mut core, "other", [0.0, 0.0, 5.0, 5.0]);
        other.ok(&mut core, "events.subscribe", json!({"events": []}));
        let receiver = claimer(&mut core, "receiver", [0.0, 0.0, 10.0, 10.0]);
        wm.ok(&mut core, "scene.apply", remove_s1_to("receiver"));
        drop(receiver);
        core.dispatch();
        assert_eq!(reserved_for(&core, "s1").as_deref(), Some("wm"));
        assert!(heard_s1(&mut wm, &mut core));
        assert!(!heard_s1(&mut other, &mut core));
        wm.ok(&mut core, "scene.apply", attach_s1("g"));
    }

    /// Battle W14: several window managers die in one tick. The windows of
    /// a dead one go only to a connected one, again when that one dies
    /// before it attaches them, and the core shows them after the last.
    /// b is under the pointer, but it dies in the same tick.
    #[test]
    fn the_windows_of_a_dead_manager_go_to_a_live_one_until_none_is_left() {
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        wayland.toplevel(&mut core, "foot");
        let mut a = claimer(&mut core, "a", [0.0, 0.0, 800.0, 600.0]);
        a.ok(&mut core, "scene.apply", attach_s1("a"));
        let b = claimer(&mut core, "b", [0.0, 0.0, 400.0, 600.0]);
        let mut c = claimer(&mut core, "c", [400.0, 0.0, 400.0, 600.0]);
        c.ok(&mut core, "events.subscribe", json!({"events": []}));
        core.state.pointer_layout = (100.0, 100.0).into();
        drop(a);
        drop(b);
        core.dispatch();
        assert_eq!(
            reserved_for(&core, "s1").as_deref(),
            Some("c"),
            "the live one"
        );
        assert!(heard_s1(&mut c, &mut core));
        drop(c);
        core.dispatch();
        assert!(placed_by_the_core(&core), "{:?}", whereabouts(&core, "s1"));
    }

    /// A reservation for a client that goes ends: anyone takes it.
    #[test]
    fn a_surface_removed_to_a_client_goes_only_to_it() {
        let mut core = Core::new();
        let (mut wm, _wayland) = resumable(&mut core);
        let focus = json!({"commands": [{"focus": {"surface": "s1"}}]});
        wm.ok(&mut core, "scene.apply", focus);
        let mut b = core.named("b");
        b.ok(&mut core, "events.subscribe", json!({"events": []}));
        let group = json!({"commands": [{"create": {"id": "bg", "kind": "group",
            "parent": "root", "props": {"claim": [0, 0, 10, 10]}}}]});
        b.ok(&mut core, "scene.apply", group);
        let mut other = claimer(&mut core, "other", [0.0, 0.0, 20.0, 20.0]);
        other.ok(&mut core, "events.subscribe", json!({"events": []}));
        let (_, message) = wm.fails(&mut core, "scene.apply", remove_s1_to("nobody"));
        assert!(message.contains("no claim"), "{message}");
        wm.ok(&mut core, "scene.apply", remove_s1_to("b"));
        let heard = |events: Vec<Value>| {
            events.iter().any(|e| {
                e["params"]["event"] == "surface.detached" && e["params"]["surface"] == "s1"
            })
        };
        assert!(heard(b.events_now(&mut core)));
        assert!(!heard(other.events_now(&mut core)), "only b hears of it");
        assert_eq!(core.state.focused_surface(), None, "the focus stays behind");
        let (_, message) = other.fails(&mut core, "scene.apply", attach_s1("root"));
        assert!(message.contains("reserved for \"b\""), "{message}");
        b.ok(&mut core, "scene.apply", attach_s1("bg"));
        let node = core.state.scene.node("s1").unwrap();
        assert_eq!(
            (node.owner.as_deref(), node.to.as_deref()),
            (Some("b"), None)
        );
        b.ok(&mut core, "scene.apply", remove_s1_to("other"));
        drop(other);
        core.dispatch();
        assert!(
            b.event_names(&mut core)
                .contains(&"surface.detached".to_owned())
        );
        b.ok(&mut core, "scene.apply", attach_s1("bg"));
    }

    /// A client changes a node of another client only by request (D31).
    /// The owner gets every action with the arguments of the command and
    /// decides by doing it or not: nothing happened to the window. Changes
    /// beyond the four actions stay refused; the owner still changes its
    /// own node without a request.
    #[test]
    fn a_change_of_a_foreign_node_reaches_its_owner_as_a_request() {
        let mut core = Core::new();
        let (mut wm, _wayland) = resumable(&mut core);
        wm.ok(&mut core, "events.subscribe", json!({"events": []}));
        let mut b = core.named("b");
        b.ok(&mut core, "events.subscribe", json!({"events": []}));
        let mut watcher = core.named("watcher");
        watcher.ok(&mut core, "events.subscribe", json!({"events": []}));
        for (command, action, args) in [
            (json!({"close": {"surface": "s1"}}), "close", json!({})),
            (json!({"focus": {"surface": "s1"}}), "focus", json!({})),
            (
                json!({"move": {"id": "s1", "parent": "root"}}),
                "move",
                json!({"parent": "root", "index": null}),
            ),
            (
                json!({"configure": {"surface": "s1", "size": [7, 9]}}),
                "resize",
                json!({"size": [7, 9], "states": []}),
            ),
        ] {
            b.ok(&mut core, "scene.apply", json!({"commands": [command]}));
            let events = wm.events_now(&mut core);
            assert!(
                node_requested(&events, "b", action, &args),
                "{action}: {events:?}"
            );
            assert!(!node_requested(
                &b.events_now(&mut core),
                "b",
                action,
                &args
            ));
            assert!(
                !node_requested(&watcher.events_now(&mut core), "b", action, &args),
                "only the owner"
            );
        }
        assert!(core.state.windows.contains_key("s1"));
        assert_eq!(
            core.state.scene.node("s1").unwrap().parent.as_deref(),
            Some("g")
        );
        assert_eq!(core.state.focused_surface(), None);
        let update = json!({"commands": [{"update": {"id": "s1", "props": {"visible": false}}}]});
        let (_, message) = b.fails(&mut core, "scene.apply", update);
        assert!(message.contains("belongs to"), "{message}");
        wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"close": {"surface": "s1"}}
            ]}),
        );
    }

    /// An update of the look of a foreign node reaches its owner after the
    /// core checked it (D58).
    /// An owner that does not listen would lose the change.
    #[test]
    fn an_update_of_a_foreign_node_reaches_its_owner_as_a_request() {
        let mut core = Core::new();
        let (mut wm, _wayland) = resumable(&mut core);
        wm.ok(&mut core, "events.subscribe", json!({"events": []}));
        let mut b = core.named("b");
        let update = |props: Value| json!({"commands": [{"update": {"id": "s1", "props": props}}]});
        let props = json!({"opacity": 0.5, "meta": {"k": "v"}});
        b.ok(&mut core, "scene.apply", update(props.clone()));
        let events = wm.events_now(&mut core);
        assert!(node_requested(&events, "b", "update", &props), "{events:?}");
        assert_eq!(core.state.scene.node("s1").unwrap().props.opacity, 1.0);
        let (_, message) = b.fails(
            &mut core,
            "scene.apply",
            update(json!({"meta": {"k": "v".repeat(2000)}})),
        );
        assert!(message.contains("meta data"), "{message}");
        let (_, message) = b.fails(
            &mut core,
            "scene.apply",
            update(json!({"opacity": 0.5, "visible": false, "size": [1, 1]})),
        );
        assert!(
            message.contains("belongs to") && message.ends_with("not size, visible"),
            "the owner-only props: {message}"
        );
        assert_eq!(wm.events_now(&mut core), Vec::<Value>::new());
        wm.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["surface.created"]}),
        );
        let (_, message) = b.fails(&mut core, "scene.apply", update(props));
        assert!(message.contains("belongs to"), "{message}");
    }

    /// Whether one of the events is a `node.requested` of `s1` by `by`.
    fn node_requested(events: &[Value], by: &str, action: &str, args: &Value) -> bool {
        events.iter().any(|e| {
            let p = &e["params"];
            p["event"] == "node.requested"
                && p["node"] == "s1"
                && p["client"] == by
                && p["action"] == action
                && p["args"] == *args
        })
    }

    #[test]
    fn a_client_with_resume_gets_its_nodes_back_within_the_grace_time() {
        let mut core = Core::new();
        let mut reader = core.named("reader");
        let (wm, _wayland) = resumable(&mut core);
        let before = owned(&mut reader, &mut core);
        assert_eq!(before.as_array().map(Vec::len), Some(4));
        drop(wm);
        core.dispatch();
        core.advance(GRACE.saturating_sub(Duration::from_millis(1)));
        assert_eq!(owned(&mut reader, &mut core), before);
        let mut wm = hello_resume(&mut core);
        assert_eq!(owned(&mut reader, &mut core), before);
        assert_eq!(
            core.state.scene.node("g").unwrap().children,
            ["a", "b", "s1"]
        );
        let hide = json!({"commands": [{"update": {"id": "s1", "props": {"visible": false}}}]});
        wm.ok(&mut core, "scene.apply", hide);
        core.advance(GRACE);
        assert!(
            core.state.scene.node("g").is_some(),
            "the timer of the old grace time removes nothing"
        );
    }

    /// The kept nodes of a window manager with `resume` stay shown during
    /// the grace time: no hide, no flicker on a quick restart.
    #[test]
    fn kept_nodes_stay_visible_during_the_resume_grace() {
        let mut core = Core::new();
        let mut reader = core.named("reader");
        let (wm, _wayland) = resumable(&mut core);
        let shown = |reader: &mut Client, core: &mut Core| {
            let all = owned(reader, core);
            let hidden = all
                .as_array()
                .unwrap()
                .iter()
                .filter(|n| n["visible"] != json!(true))
                .count();
            (all, hidden)
        };
        let (all, hidden) = shown(&mut reader, &mut core);
        assert_eq!(all.as_array().map(Vec::len), Some(4));
        assert_eq!(hidden, 0, "shown before the disconnect");
        drop(wm);
        core.dispatch();
        core.advance(GRACE.saturating_sub(Duration::from_millis(1)));
        let (during, hidden) = shown(&mut reader, &mut core);
        assert_eq!(during, all, "the nodes are kept");
        assert_eq!(hidden, 0, "and still visible in the grace");
        let _wm = hello_resume(&mut core);
        let (after, hidden) = shown(&mut reader, &mut core);
        assert_eq!(after, all, "unchanged after the resume hello");
        assert_eq!(hidden, 0);
    }

    /// A core whose main socket would be in a fresh directory.
    fn socket_dir(tag: &str) -> (Core, PathBuf) {
        let dir = crate::testing::scratch_dir(&format!("chora-{tag}"));
        let mut core = Core::new();
        core.state.ipc.path = Some(dir.join("wayland-1.sock"));
        (core, dir)
    }

    /// A client socket of a name, and a client through it after hello.
    fn fixed(core: &mut Core, admin: &mut Client, name: &str) -> (Client, PathBuf) {
        let created = admin.ok(core, "clients.create", json!({"name": name}));
        let path = PathBuf::from(created["path"].as_str().unwrap());
        let mut client = core.connect_to(&path);
        client.ok(core, "hello", json!({"name": name}));
        (client, path)
    }

    /// Only a free client of the main socket owns a virtual output.
    #[test]
    fn a_client_socket_cannot_add_one() {
        let (mut core, dir) = socket_dir("virtual");
        let mut admin = core.admin();
        let (mut agent, _) = fixed(&mut core, &mut admin, "agent");
        let mut confined = core.connect();
        let hello = json!({"name": "voice-mcp", "confined": true});
        confined.ok(&mut core, "hello", hello);
        let add = json!({"spec": "32x32", "virtual": true});
        for client in [&mut agent, &mut confined] {
            let (number, error) = client.fails(&mut core, "output.add", add.clone());
            assert_eq!(number, RpcError::CLIENT_SOCKET_RULE, "{error}");
        }
        let mut nameless = core.connect();
        let (_, error) = nameless.fails(&mut core, "output.add", add);
        assert!(error.contains("hello"), "{error}");
        let list = admin.ok(&mut core, "output.list", json!({}));
        assert_eq!(list, json!([]), "nothing was added");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_client_wayland_socket_names_its_windows_and_hides_protocols_without_grants() {
        let (mut core, dir) = socket_dir("wayland");
        let mut admin = core.admin();
        let created = admin.ok(&mut core, "clients.create", json!({"name": "agent"}));
        let path = PathBuf::from(created["wayland"].as_str().unwrap());
        assert_eq!(path, dir.join("clients/agent/wayland.sock"));
        let offers =
            |wayland: &Wayland, part: &str| wayland.interfaces().iter().any(|i| i.contains(part));
        let privileged = [
            "zwlr_screencopy",
            "ext_image_copy_capture",
            "input_method",
            "zwlr_output_manager",
        ];
        let plain = Wayland::connect(&mut core);
        assert!(
            privileged.iter().all(|p| offers(&plain, p)),
            "{:?}",
            plain.interfaces()
        );
        let mut agent = Wayland::connect_to(&mut core, &path);
        assert!(offers(&agent, "wl_compositor"));
        for part in privileged {
            assert!(!offers(&agent, part), "{part}: {:?}", agent.interfaces());
        }
        agent.toplevel(&mut core, "app");
        let surface = core
            .state
            .scene
            .node("s1")
            .unwrap()
            .surface
            .clone()
            .unwrap();
        assert_eq!(surface.client.as_deref(), Some("agent"));
        admin.ok(
            &mut core,
            "clients.create",
            json!({"name": "agent", "capabilities": ["screen.capture"]}),
        );
        let granted = Wayland::connect_to(&mut core, &path);
        assert!(offers(&granted, "zwlr_screencopy") && offers(&granted, "ext_image_copy_capture"));
        assert!(!offers(&granted, "input_method") && !offers(&granted, "zwlr_output_manager"));
        core.state.reset();
        assert!(!path.exists());
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_client_wayland_socket_offers_no_lock_and_no_window_list() {
        let (mut core, dir) = socket_dir("wayland-lock");
        let mut admin = core.admin();
        let created = admin.ok(&mut core, "clients.create", json!({"name": "agent"}));
        let path = PathBuf::from(created["wayland"].as_str().unwrap());
        let agent = Wayland::connect_to(&mut core, &path);
        let offers = |part: &str| agent.interfaces().iter().any(|i| i.contains(part));
        let hidden = [
            "session_lock",
            "foreign_toplevel",
            "security_context",
            "idle_inhibit",
            "idle_notifier",
            "zxdg_importer",
        ];
        for part in hidden {
            assert!(!offers(part), "{part}: {:?}", agent.interfaces());
        }
        assert!(offers("zwlr_layer_shell"), "panels in containers");
        assert!(offers("zxdg_exporter"), "a dialog of the portal");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The 17th closes at once: it reads the end of the stream. The core
    /// itself says when the place is free.
    #[test]
    fn a_client_wayland_socket_holds_at_most_16_clients() {
        let (mut core, dir) = socket_dir("wayland-cap");
        let mut admin = core.admin();
        let created = admin.ok(&mut core, "clients.create", json!({"name": "agent"}));
        let path = PathBuf::from(created["wayland"].as_str().unwrap());
        let mut clients: Vec<Wayland> = (0..clients::MAX_PER_SOCKET)
            .map(|_| Wayland::connect_to(&mut core, &path))
            .collect();
        let refused = |core: &mut Core| {
            let mut extra = UnixStream::connect(&path).unwrap();
            core.dispatch();
            extra.set_nonblocking(true).unwrap();
            matches!(std::io::Read::read(&mut extra, &mut [0; 1]), Ok(0))
        };
        assert!(refused(&mut core));
        clients.pop();
        let held = |core: &Core| {
            usize::try_from(
                core.state.ipc.clients["agent"]
                    .wayland_count
                    .load(std::sync::atomic::Ordering::Relaxed),
            )
            .unwrap()
        };
        let mut freed = false;
        for _ in 0..50 {
            core.dispatch();
            if held(&core) == clients::MAX_PER_SOCKET - 1 {
                freed = true;
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
        assert!(freed, "a gone client frees its place");
        let _place = Wayland::connect_to(&mut core, &path);
        assert!(refused(&mut core), "the 16 places are full again");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A create with other capabilities recreates the socket (D33) and
    /// ends its Wayland clients, so none keeps a capability that the
    /// clients file took away. The reset ends all of them.
    #[test]
    fn changed_capabilities_and_the_reset_disconnect_the_wayland_clients() {
        let (mut core, dir) = socket_dir("wayland-recreate");
        let mut admin = core.admin();
        let caps = json!({"name": "agent", "capabilities": ["screen.capture"]});
        let created = admin.ok(&mut core, "clients.create", caps);
        let path = PathBuf::from(created["wayland"].as_str().unwrap());
        let mut capturer = Wayland::connect_to(&mut core, &path);
        let inject = json!({"name": "agent", "capabilities": ["input.inject"]});
        admin.ok(&mut core, "clients.create", inject);
        assert!(
            capturer.closed(&mut core),
            "the recreate ends the client that had screen.capture"
        );
        let mut plain = Wayland::connect_to(&mut core, &path);
        assert!(!plain.closed(&mut core));
        core.state.reset();
        assert!(plain.closed(&mut core), "the reset ends all of them");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_client_socket_gets_no_overlay_and_no_exclusive_keyboard() {
        use wayland_protocols_wlr::layer_shell::v1::client::{
            zwlr_layer_shell_v1::Layer, zwlr_layer_surface_v1::KeyboardInteractivity,
        };
        let (mut core, dir) = socket_dir("wayland-overlay");
        let output = core.add_output("A", (800, 600));
        let mut admin = core.admin();
        let created = admin.ok(&mut core, "clients.create", json!({"name": "agent"}));
        let path = PathBuf::from(created["wayland"].as_str().unwrap());
        let mut agent = Wayland::connect_to(&mut core, &path);
        let layers = |core: &Core| {
            let _ = core;
            smithay::desktop::layer_map_for_output(&output)
                .layers()
                .count()
        };
        agent.layer(&mut core, Layer::Overlay, KeyboardInteractivity::None);
        assert_eq!(layers(&core), 0, "no overlay");
        let panel = agent.layer(&mut core, Layer::Top, KeyboardInteractivity::Exclusive);
        assert_eq!(layers(&core), 1, "a panel stays");
        assert_eq!(core.state.exclusive_layer(), None, "no exclusive keyboard");
        panel.layer.set_layer(Layer::Overlay);
        panel.surface.commit();
        agent.roundtrip(&mut core);
        assert_eq!(layers(&core), 0, "no move to the overlay layer");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_client_socket_forgets_the_wayland_clients_that_went() {
        let (mut core, dir) = socket_dir("wayland-gone");
        let mut admin = core.admin();
        let created = admin.ok(&mut core, "clients.create", json!({"name": "agent"}));
        let path = PathBuf::from(created["wayland"].as_str().unwrap());
        for _ in 0..3 {
            let gone = Wayland::connect_to(&mut core, &path);
            drop(gone);
            core.dispatch();
        }
        let _live = Wayland::connect_to(&mut core, &path);
        assert_eq!(core.state.ipc.clients["agent"].clients.len(), 1);
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A name that already has a socket gets its path in the error data, so
    /// that `choractl clients create` can name the socket it must reuse.
    #[test]
    fn a_taken_name_reports_its_socket_path() {
        let (mut core, dir) = socket_dir("taken-name");
        let mut admin = core.admin();
        admin.ok(&mut core, "clients.create", json!({"name": "agent"}));
        let error = admin
            .call(&mut core, "clients.create", json!({"name": "agent"}))
            .expect_err("the name has a socket already");
        assert_eq!(error["code"], RpcError::NAME_TAKEN);
        assert_eq!(error["data"]["reason"], "socket_exists");
        assert_eq!(
            error["data"]["path"],
            dir.join("clients/agent/ipc.sock").to_str().unwrap(),
        );
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn clients_create_refuses_a_live_name() {
        let (mut core, dir) = socket_dir("live");
        let mut admin = core.admin();
        let squatter = core.named("agent");
        let (error_code, message) =
            admin.fails(&mut core, "clients.create", json!({"name": "agent"}));
        assert_eq!(error_code, RpcError::NAME_TAKEN);
        assert!(
            message.contains("connected or in its grace time"),
            "{message}"
        );
        drop(squatter);
        let resumed = hello_resume(&mut core);
        drop(resumed);
        core.dispatch();
        let (_, message) = admin.fails(&mut core, "clients.create", json!({"name": "wm"}));
        assert!(message.contains("grace time"), "{message}");
        admin.ok(&mut core, "clients.create", json!({"name": "agent"}));
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The bound of the logical size holds for `output.configure` too.
    /// The same size at scale 1 reaches the backend untouched.
    #[test]
    fn a_configure_makes_the_logical_side_not_grow() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        core.add_output("BIG", (16384, 64));
        let (error_code, text) = wm.fails(
            &mut core,
            "output.configure",
            json!({"output": "BIG", "scale": 0.1}),
        );
        assert_eq!(error_code, RpcError::REJECTED);
        assert!(text.contains("logical side"), "{text}");
        let (_, text) = wm.fails(
            &mut core,
            "output.configure",
            json!({"output": "BIG", "scale": 1.0}),
        );
        assert_eq!(text, "no backend");
    }

    /// `output.configure` and `output.reserve` change the whole session,
    /// so a confined connection needs `methods.privileged` for them (C05).
    #[test]
    fn output_changes_of_a_confined_client_are_privileged() {
        let mut core = Core::new();
        core.add_output("DP-1", (800, 600));
        let mut agent = core.connect();
        agent.ok(
            &mut core,
            "hello",
            json!({"name": "voice-mcp", "confined": true}),
        );
        let configure = json!({"output": "DP-1", "scale": 1.0});
        let reserve = json!({"output": "DP-1", "edges": {"top": 30}});
        for (method, params) in [
            ("output.configure", &configure),
            ("output.reserve", &reserve),
        ] {
            let (error_code, text) = agent.fails(&mut core, method, params.clone());
            assert_eq!(error_code, RpcError::MISSING_CAPABILITY, "{method}: {text}");
            assert!(text.contains("methods.privileged"), "{text}");
        }
        let grant = json!({"client": "voice-mcp", "capabilities": ["methods.privileged"]});
        core.admin().ok(&mut core, "grants.set", grant);
        agent.ok(&mut core, "output.reserve", reserve);
        let (error_code, text) = agent.fails(&mut core, "output.configure", configure);
        assert_eq!(
            (error_code, text.as_str()),
            (RpcError::REJECTED, "no backend")
        );
    }

    #[test]
    fn the_reset_removes_the_client_sockets() {
        let (mut core, dir) = socket_dir("reset");
        let mut admin = core.admin();
        let (_agent, path) = fixed(&mut core, &mut admin, "agent");
        core.state.reset();
        core.dispatch();
        assert!(!path.exists());
        assert!(UnixStream::connect(&path).is_err());
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// Each connection counts as from a process of its own, as in a
    /// container. One more than the cap, with the first: the last is
    /// refused. Many client sockets together keep room for the main
    /// socket.
    #[test]
    fn a_client_socket_leaves_room_for_the_main_socket() {
        let (mut core, dir) = socket_dir("flood");
        let mut admin = core.admin();
        let (first, path) = fixed(&mut core, &mut admin, "agent");
        let connect = |core: &mut Core, path: &Path| {
            let client = core.connect_to(path);
            as_other_processes(core);
            client
        };
        let flood: Vec<Client> = (1..=clients::MAX_PER_SOCKET)
            .map(|_| connect(&mut core, &path))
            .collect();
        let fixed_conns = |core: &Core| {
            core.state
                .ipc
                .conns
                .values()
                .filter(|c| c.fixed().is_some())
                .count()
        };
        assert_eq!(fixed_conns(&core), clients::MAX_PER_SOCKET);
        drop((first, flood));
        let mut all = Vec::new();
        for i in 0..8 {
            let created = admin.ok(
                &mut core,
                "clients.create",
                json!({"name": format!("c{i}")}),
            );
            let path = PathBuf::from(created["path"].as_str().unwrap());
            all.extend((0..clients::MAX_PER_SOCKET).map(|_| connect(&mut core, &path)));
        }
        core.dispatch();
        assert_eq!(fixed_conns(&core), MAX_CONNECTIONS - clients::KEPT_FOR_MAIN);
        core.named("main");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_client_socket_names_only_its_own_assets() {
        let (mut core, dir) = socket_dir("paths");
        core.state
            .ipc
            .uploads
            .open(dir.join("wayland-1.assets"))
            .unwrap();
        let mut admin = core.admin();
        let (mut agent, _) = fixed(&mut core, &mut admin, "agent");
        let image = |id: &str, path: &str| {
            json!({"commands": [{"create": {"id": id, "kind": "image", "parent": "root",
                "props": {"image": path}}}]})
        };
        for path in ["/etc/hostname", "/nonexistent.png"] {
            let (_, message) = agent.fails(&mut core, "scene.apply", image("i", path));
            assert!(message.contains("only its own assets"), "{message}");
        }
        let effect = json!({"commands": [{"create": {"id": "e", "kind": "group", "parent": "root",
            "props": {"size": [1, 1], "effects": [{"shader": "/etc/hostname"}]}}}]});
        let (_, message) = agent.fails(&mut core, "scene.apply", effect);
        assert!(message.contains("only its own assets"), "{message}");
        let put = json!({"name": "x.png", "data": "AAAA"});
        let own = agent.ok(&mut core, "assets.put", put)["path"]
            .as_str()
            .unwrap()
            .to_owned();
        let conn = core
            .state
            .ipc
            .conns
            .iter()
            .find(|(_, c)| c.fixed().is_some())
            .map(|(id, _)| *id);
        let own: Vec<chora_scene::Command> =
            serde_json::from_value(image("j", &own)["commands"].clone()).unwrap();
        assert!(core.state.check_paths(conn.unwrap(), &own).is_ok());
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A long directory, so that a long name passes no socket path.
    #[test]
    fn a_client_socket_dir_is_private_and_fits_a_socket_path() {
        let (mut core, dir) = socket_dir("dirs-long");
        let mut admin = core.admin();
        fixed(&mut core, &mut admin, "agent");
        let made = std::fs::metadata(dir.join("clients/agent")).unwrap();
        assert_eq!(made.permissions().mode() & 0o777, 0o700);
        let long = "a".repeat(64);
        let (_, message) = admin.fails(&mut core, "clients.create", json!({"name": long}));
        assert!(message.contains("too long"), "{message}");
        assert!(!dir.join("clients").join(&long).exists());
        for i in 1..64 {
            admin.ok(
                &mut core,
                "clients.create",
                json!({"name": format!("c{i}")}),
            );
        }
        let (_, message) = admin.fails(&mut core, "clients.create", json!({"name": "c64"}));
        assert!(message.contains("64 client sockets"), "{message}");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn listen_refuses_a_runtime_dir_that_others_can_write() {
        let runtime = crate::testing::scratch_dir("chora-listen-open");
        std::fs::set_permissions(&runtime, std::fs::Permissions::from_mode(0o777)).unwrap();
        let mut core = Core::new();
        let error = listen_in(&mut core.state, Some(runtime.clone())).expect_err("refused");
        let text = error.to_string();
        assert!(text.contains(&runtime.display().to_string()), "{text}");
        assert!(text.contains("0777"), "{text}");
        assert!(!runtime.join("chora").exists(), "no directory is made");
        assert!(core.state.ipc.path.is_none(), "no socket is bound");
        drop(core);
        std::fs::remove_dir_all(&runtime).unwrap();
    }

    #[test]
    fn the_wayland_socket_binds_below_the_given_dir_not_the_env_one() {
        let good = crate::testing::scratch_dir("chora-wl-good");
        let evil = crate::testing::scratch_dir("chora-wl-evil");
        let link = good.with_extension("link");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&good, &link).unwrap();
        let canonical = std::fs::canonicalize(&link).unwrap();
        std::fs::remove_file(&link).unwrap();
        std::os::unix::fs::symlink(&evil, &link).unwrap();
        let mut core = Core::new();
        core.state.listen_in(&canonical).expect("bound");
        let name = core.state.socket_name.clone();
        assert!(
            good.join(&name).exists(),
            "the socket is below the checked dir"
        );
        assert!(!evil.join(&name).exists(), "none below the swapped link");
        drop(core);
        std::fs::remove_file(&link).unwrap();
        std::fs::remove_dir_all(&good).unwrap();
        std::fs::remove_dir_all(&evil).unwrap();
    }

    #[test]
    fn listen_binds_below_a_runtime_dir_of_the_user() {
        let runtime = crate::testing::scratch_dir("chora-listen-ok");
        let mut core = Core::new();
        core.state.socket_name = "wayland-1".into();
        let path = listen_in(&mut core.state, Some(runtime.clone())).expect("bound");
        assert!(
            path.starts_with(runtime.join("chora")),
            "{}",
            path.display()
        );
        let mode = std::fs::metadata(runtime.join("chora"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(mode & 0o777, 0o700);
        drop(core);
        std::fs::remove_dir_all(&runtime).unwrap();
    }

    #[test]
    fn a_client_socket_dir_with_group_bits_is_refused() {
        let (mut core, dir) = socket_dir("dirs-loose");
        let old = dir.join("clients/agent");
        std::fs::create_dir_all(&old).unwrap();
        std::fs::set_permissions(&old, std::fs::Permissions::from_mode(0o770)).unwrap();
        let mut admin = core.admin();
        let (_, message) = admin.fails(&mut core, "clients.create", json!({"name": "agent"}));
        assert!(message.contains("mode"), "{message}");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// A camera owner that never comes back does not hold the view.
    #[test]
    fn the_admin_releases_the_camera_of_a_gone_owner() {
        let mut core = Core::new();
        core.add_output("out", (800, 600));
        let mut admin = core.admin();
        let mut holder = core.connect();
        holder.ok(&mut core, "hello", json!({"name": "holder"}));
        holder.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"camera": {"output": "out", "transform": {"scale": 2}}}]}),
        );
        let mut other = core.connect();
        other.ok(&mut core, "hello", json!({"name": "other"}));
        let (_, message) = other.fails(
            &mut core,
            "scene.apply",
            json!({"commands": [{"camera": {"output": "out", "transform": {"scale": 1}}}]}),
        );
        assert!(message.contains("belongs to \"holder\""), "{message}");
        let (_, message) = other.fails(&mut core, "camera.release", json!({"output": "out"}));
        assert!(message.contains("only on the admin socket"), "{message}");
        let answer = admin.ok(&mut core, "camera.release", json!({"output": "out"}));
        assert_eq!(answer["was"], "holder");
        other.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [{"camera": {"output": "out", "transform": {"scale": 1}}}]}),
        );
        let answer = admin.ok(&mut core, "camera.release", json!({"output": "out"}));
        assert_eq!(answer["was"], "other");
    }

    #[test]
    fn a_client_socket_fixes_the_name_and_grants_nothing() {
        let dir = crate::testing::scratch_dir("chora-clients");
        let mut core = Core::new();
        core.state.ipc.path = Some(dir.join("wayland-1.sock"));
        let mut admin = core.admin();
        let created = admin.ok(&mut core, "clients.create", json!({"name": "agent"}));
        let path = PathBuf::from(created["path"].as_str().unwrap());
        assert_eq!(path, dir.join("clients/agent/ipc.sock"));
        let mut agent = core.connect_to(&path);
        let (_, message) = agent.fails(&mut core, "hello", json!({"name": "tiling"}));
        assert!(message.contains("belongs to \"agent\""), "{message}");
        let grant = json!({"client": "agent", "capabilities": ["input.inject"]});
        let (_, message) = agent.fails(&mut core, "grants.set", grant);
        assert!(message.contains("only on the admin socket"), "{message}");
        let (_, message) = agent.fails(&mut core, "clients.create", json!({"name": "x"}));
        assert!(message.contains("only on the admin socket"), "{message}");
        agent.ok(&mut core, "hello", json!({"name": "agent"}));
        agent.ok(&mut core, "scene.apply", rect("r"));
        assert_eq!(
            core.state.scene.node("r").unwrap().owner.as_deref(),
            Some("agent")
        );
        let mut other = core.connect();
        let (_, message) = other.fails(&mut core, "hello", json!({"name": "agent"}));
        assert!(message.contains("connects only through it"), "{message}");
        let (_, message) = admin.fails(&mut core, "clients.create", json!({"name": "agent"}));
        assert!(message.contains("already"), "{message}");
        let (_, message) = admin.fails(&mut core, "clients.create", json!({"name": "../x"}));
        assert!(message.contains("lowercase"), "{message}");
        drop(core);
        assert!(!path.exists(), "the core removes the socket");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn two_connections_of_a_client_socket_share_confinement_without_the_flag() {
        let dir = crate::testing::scratch_dir("chora-peers");
        let mut core = Core::new();
        core.state.ipc.path = Some(dir.join("wayland-1.sock"));
        let mut admin = core.admin();
        let created = admin.ok(&mut core, "clients.create", json!({"name": "agent"}));
        let path = PathBuf::from(created["path"].as_str().unwrap());
        let mut first = core.connect_to(&path);
        first.ok(
            &mut core,
            "hello",
            json!({"name": "agent", "confined": true}),
        );
        let mut second = core.connect_to(&path);
        second.ok(&mut core, "hello", json!({"name": "agent"}));
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_resume_while_the_name_is_connected_fails_and_keeps_the_nodes() {
        let mut core = Core::new();
        let mut reader = core.named("reader");
        let (_wm, _wayland) = resumable(&mut core);
        let before = owned(&mut reader, &mut core);
        let mut second = core.connect();
        let hello = json!({"name": "wm", "resume": true});
        let (_, message) = second.fails(&mut core, "hello", hello);
        assert!(message.contains("is connected"), "{message}");
        assert_eq!(owned(&mut reader, &mut core), before);
    }

    #[test]
    fn the_nodes_go_after_the_grace_time() {
        let mut core = Core::new();
        let mut reader = core.named("reader");
        let (wm, _wayland) = resumable(&mut core);
        drop(wm);
        core.dispatch();
        core.advance(GRACE);
        assert_eq!(owned(&mut reader, &mut core), json!([]));
        assert_eq!(core.state.scene.node("s1").unwrap().owner, None);
        let _wm = hello_resume(&mut core);
        assert_eq!(owned(&mut reader, &mut core), json!([]));
    }

    #[test]
    fn only_the_name_and_only_with_resume_gets_the_nodes_back() {
        let mut core = Core::new();
        let mut reader = core.named("reader");
        let (wm, _wayland) = resumable(&mut core);
        drop(wm);
        core.dispatch();
        let mut other = core.named("other");
        let hide = json!({"commands": [{"update": {"id": "g", "props": {"visible": false}}}]});
        let (error_code, _) = other.fails(&mut core, "scene.apply", hide);
        assert_eq!(error_code, REJECTED);
        let _plain = core.named("wm");
        assert_eq!(
            owned(&mut reader, &mut core),
            json!([]),
            "a hello without resume"
        );
    }

    #[test]
    fn the_reset_ends_the_grace_time() {
        let mut core = Core::new();
        let (wm, _wayland) = resumable(&mut core);
        drop(wm);
        core.dispatch();
        core.state.reset();
        assert!(core.state.ipc.graces.is_empty());
    }

    /// A swallow holds only the chords that no binding uses, and a look
    /// that binds a chord takes it over: the swallow of another client
    /// steps aside (the act-37 flake of the demo).
    #[test]
    fn an_explicit_grab_displaces_a_swallow_of_the_same_chord() {
        let mut core = Core::new();
        let mut swallow = core.named("mc");
        let mut bind = core.named("construct");
        swallow.ok(
            &mut core,
            "input.grab",
            json!({"binding": "Super+y", "swallow": true}),
        );
        bind.ok(&mut core, "input.grab", json!({"binding": "Super+y"}));
        let mods = smithay::input::keyboard::ModifiersState {
            logo: true,
            ..Default::default()
        };
        let holder = core
            .state
            .ipc
            .grab_for_where(&mods, &[smithay::input::keyboard::Keysym::y], |_| true)
            .map(|(conn, _)| core.state.ipc.name(conn).unwrap_or("?").to_owned());
        assert_eq!(holder.as_deref(), Some("construct"));
    }

    /// Two names of one key, as two looks may write it.
    #[test]
    fn an_explicit_grab_displaces_a_swallow_under_another_name() {
        for (swallowed, bound) in [("Super+y", "Super+Y"), ("Super+Prior", "Super+Page_Up")] {
            let mut core = Core::new();
            let mut look = core.named("mc");
            let mut bind = core.named("construct");
            look.ok(
                &mut core,
                "events.subscribe",
                json!({"events": ["input.ungrabbed"]}),
            );
            let swallow = json!({"binding": swallowed, "swallow": true});
            look.ok(&mut core, "input.grab", swallow);
            bind.ok(&mut core, "input.grab", json!({"binding": bound}));
            let told = look.events_now(&mut core);
            assert_eq!(told[0]["params"]["binding"], swallowed, "in its own words");
        }
    }

    /// A client without any grant sends a line of requests to the owner of a
    /// node: they reach it as far as they fit, and its connection stays.
    #[test]
    fn requests_of_another_client_close_no_connection() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        wm.ok(&mut core, "events.subscribe", json!({"events": []}));
        wm.ok(&mut core, "scene.apply", rect("bar"));
        let mut other = core.named("a-client-with-a-name-that-is-rather-long");
        let moves = vec![json!({"move": {"id": "bar"}}); 45_000];
        let request = json!({"jsonrpc": "2.0", "id": 1, "method": "scene.apply",
            "params": {"commands": moves}});
        let lines = format!("{request}\n{request}\n");
        let mut rest = lines.as_bytes();
        while !rest.is_empty() {
            rest = &rest[other.write(rest).unwrap_or(0)..];
            core.dispatch();
        }
        core.dispatch();
        assert!(!wm.closed(&mut core));
        let answers = other.responses();
        assert!(answers[0].get("error").is_none(), "{}", answers[0]);
        let asked = wm.events_now(&mut core).len();
        assert!(asked > 1000, "{asked} requests arrive");
    }

    #[test]
    fn a_swallow_stays_refused_over_an_explicit_grab() {
        let mut core = Core::new();
        let mut bind = core.named("construct");
        let mut swallow = core.named("mc");
        bind.ok(&mut core, "input.grab", json!({"binding": "Super+y"}));
        let answer = swallow.call(
            &mut core,
            "input.grab",
            json!({"binding": "Super+y", "swallow": true}),
        );
        assert!(answer.is_err(), "the swallow of a bound chord is refused");
    }

    /// A window manager that joins takes the swallow of the one before it
    /// (D118). The old one let about 600 chords go and the joiner asked for
    /// each of them after that: in between `Super+y` typed a `y` into the
    /// window. The late `input.ungrab` of the old one takes nothing.
    #[test]
    fn a_swallow_goes_to_the_joiner_without_a_gap() {
        let mut core = Core::new();
        let mut old = core.named("xp");
        let mut joiner = core.named("tiling");
        let chord = json!({"binding": "Super+y", "swallow": true});
        let holder = |core: &Core| {
            let mods = smithay::input::keyboard::ModifiersState {
                logo: true,
                ..Default::default()
            };
            let ipc = &core.state.ipc;
            ipc.grab_for_where(&mods, &[smithay::input::keyboard::Keysym::y], |_| true)
                .and_then(|(conn, _)| ipc.name(conn).map(str::to_owned))
        };
        old.ok(&mut core, "input.grab", chord.clone());
        joiner.ok(&mut core, "input.grab", chord.clone());
        assert_eq!(holder(&core).as_deref(), Some("tiling"));
        old.fails(&mut core, "input.ungrab", json!({"binding": "Super+y"}));
        assert_eq!(holder(&core).as_deref(), Some("tiling"));
        joiner.fails(&mut core, "input.grab", chord);
        old.ok(&mut core, "input.grab", json!({"binding": "Super+y"}));
        assert_eq!(holder(&core).as_deref(), Some("xp"), "a binding wins");
    }

    #[test]
    fn a_grab_needs_a_modifier_and_spares_the_safety_layer() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        let grab = |binding: &str| json!({"binding": binding});
        let normal = wm.ok(&mut core, "input.grab", grab("Super+Shift+Return"));
        assert_eq!(normal, "Shift+Super+Return");
        for (binding, code, message) in [
            (
                "Shift+a",
                RpcError::MISSING_CAPABILITY,
                "Shift+a needs Ctrl, Alt or Super or the capability input.grab-any",
            ),
            (
                "Ctrl+Alt+BackSpace",
                REJECTED,
                "Ctrl+Alt+BackSpace belongs to the safety layer",
            ),
            (
                "Ctrl+Alt+F3",
                REJECTED,
                "Ctrl+Alt+F3 belongs to the safety layer",
            ),
            (
                "Super+NoSuchKey",
                RpcError::INVALID_PARAMS,
                "unknown key \"NoSuchKey\"",
            ),
        ] {
            let (error_code, got) = wm.fails(&mut core, "input.grab", grab(binding));
            assert_eq!((error_code, got.as_str()), (code, message));
        }
    }

    /// Only an unconfined window manager with a claim grabs the listed
    /// media keys without a modifier; any other key, a client without a
    /// claim and a confined client still need one.
    #[test]
    fn only_a_window_manager_grabs_the_listed_media_keys_without_a_modifier() {
        let mut core = Core::new();
        let mut wm = claimer(&mut core, "wm", [0.0, 0.0, 800.0, 600.0]);
        for key in [
            "XF86AudioRaiseVolume",
            "XF86AudioLowerVolume",
            "XF86AudioMute",
            "XF86AudioMicMute",
            "XF86AudioPlay",
            "XF86AudioNext",
            "XF86AudioPrev",
            "XF86MonBrightnessUp",
            "XF86MonBrightnessDown",
            "Print",
            "XF86Back",
            "XF86HomePage",
        ] {
            let grabbed = wm.ok(&mut core, "input.grab", json!({"binding": key}));
            assert_eq!(grabbed, key);
        }
        let grab = json!({"binding": "XF86Calculator"});
        let (error, _) = wm.fails(&mut core, "input.grab", grab);
        assert_eq!(error, RpcError::MISSING_CAPABILITY, "a key off the list");
        let mut plain = core.named("plain");
        let grab = json!({"binding": "XF86AudioPlay"});
        let (error, _) = plain.fails(&mut core, "input.grab", grab.clone());
        assert_eq!(error, RpcError::MISSING_CAPABILITY, "no claim");
        let mut confined = core.connect();
        confined.ok(
            &mut core,
            "hello",
            json!({"name": "boxed", "confined": true}),
        );
        let claim = json!({"commands": [{"create": {"id": "boxed", "kind": "group",
            "parent": "root", "props": {"claim": [0, 0, 10, 10]}}}]});
        confined.send("scene.apply", claim);
        core.dispatch();
        let (error, _) = confined.fails(&mut core, "input.grab", grab);
        assert_eq!(error, RpcError::MISSING_CAPABILITY, "a confined client");
    }

    /// The safety layer stays free even with the capability, and a bare
    /// grab fails once the capability is revoked.
    #[test]
    fn grab_any_grabs_keys_without_a_modifier() {
        let mut core = Core::new();
        let grant = json!({"client": "agent", "capabilities": ["input.grab-any"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut agent = core.named("agent");
        let grab = |binding: &str| json!({"binding": binding});
        assert_eq!(agent.ok(&mut core, "input.grab", grab("F13")), "F13");
        assert_eq!(agent.ok(&mut core, "input.grab", grab("a")), "a");
        let (_, message) = agent.fails(&mut core, "input.grab", grab("Ctrl+Alt+F3"));
        assert_eq!(message, "Ctrl+Alt+F3 belongs to the safety layer");
        core.admin()
            .ok(&mut core, "grants.revoke", json!({"client": "agent"}));
        let mut late = core.named("agent");
        let (_, message) = late.fails(&mut core, "input.grab", grab("b"));
        assert_eq!(
            message,
            "b needs Ctrl, Alt or Super or the capability input.grab-any"
        );
    }

    #[test]
    fn a_key_name_with_a_nul_is_an_unknown_key() {
        let mut core = Core::new();
        let mut client = core.named("wm");
        let binding = json!({"binding": "Super+a\u{0}"});
        let (_, message) = client.fails(&mut core, "input.grab", binding.clone());
        assert_eq!(message, "unknown key \"a\\0\"");
        let (_, message) = client.fails(&mut core, "input.ungrab", binding);
        assert_eq!(message, "unknown key \"a\\0\"");
    }

    #[test]
    fn a_connection_holds_at_most_max_grabs() {
        let mut core = Core::new();
        let mut client = core.named("wm");
        let mods = ["Super", "Ctrl", "Alt", "Super+Ctrl", "Super+Alt"];
        let named = "minus equal comma period slash semicolon apostrophe grave backslash \
            bracketleft bracketright space Tab Return Left Right Up Down Home End Prior Next \
            Insert Delete Print";
        let keys: Vec<String> = ("abcdefghijklmnopqrstuvwxyz0123456789".chars())
            .map(String::from)
            .chain((1..=35).map(|f| format!("F{f}")))
            .chain((0..=9).map(|n| format!("KP_{n}")))
            .chain(named.split_whitespace().map(String::from))
            .collect();
        let mut bindings = mods
            .iter()
            .flat_map(|m| [format!("{m}+"), format!("{m}+Shift+")])
            .flat_map(|m| keys.iter().map(move |k| format!("{m}{k}")));
        for binding in bindings.by_ref().take(MAX_GRABS) {
            client.ok(&mut core, "input.grab", json!({"binding": binding}));
        }
        let next = json!({"binding": bindings.next().unwrap()});
        let (answer, message) = client.fails(&mut core, "input.grab", next);
        assert_eq!(answer, RpcError::LIMIT_REACHED, "{message}");
    }

    #[test]
    fn a_binding_has_one_grab_until_its_connection_closes() {
        let mut core = Core::new();
        let mut first = core.named("wm");
        let mut second = core.named("other");
        let grab = json!({"binding": "Super+a"});
        first.ok(&mut core, "input.grab", grab.clone());
        let (_, message) = second.fails(&mut core, "input.grab", grab.clone());
        assert_eq!(message, "Super+a is grabbed already");
        let (_, message) = second.fails(&mut core, "input.ungrab", grab.clone());
        assert_eq!(message, "Super+a is no grab of this connection");
        drop(first);
        core.dispatch();
        second.ok(&mut core, "input.grab", grab.clone());
        second.ok(&mut core, "input.ungrab", grab.clone());
        second.ok(&mut core, "input.grab", grab);
    }

    /// A client that gave a grab up says so to the others, so that one that
    /// was refused the key can ask again (D117). The core does not know
    /// who waits: every subscriber hears it, and a refused ungrab says
    /// nothing.
    #[test]
    fn an_ungrab_is_told_to_the_subscribers() {
        let mut core = Core::new();
        let mut holder = core.named("holder");
        let mut waiting = core.named("waiting");
        waiting.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["input.ungrabbed"]}),
        );
        let grab = json!({"binding": "Alt+Escape"});
        holder.ok(&mut core, "input.grab", grab.clone());
        let told = |waiting: &mut crate::testing::Client, core: &mut Core| {
            (waiting.events_now(core).into_iter())
                .map(|e| e["params"].clone())
                .filter(|e| e["event"] == "input.ungrabbed")
                .collect::<Vec<_>>()
        };
        assert!(
            told(&mut waiting, &mut core).is_empty(),
            "a grab is not told"
        );
        let (_, _) = waiting.fails(&mut core, "input.ungrab", grab.clone());
        assert!(
            told(&mut waiting, &mut core).is_empty(),
            "a refused ungrab is not told"
        );
        holder.ok(&mut core, "input.ungrab", grab);
        let events = told(&mut waiting, &mut core);
        assert_eq!(events.len(), 1, "{events:?}");
        assert_eq!(events[0]["binding"], "Alt+Escape");
    }

    /// A `move` grab is not told: it is the own moves of a window manager
    /// and nobody waits for it (docs/api.md, `input.ungrabbed`; rd-9).
    #[test]
    fn an_explicit_ungrab_of_move_is_not_told() {
        let mut core = Core::new();
        let mut holder = core.named("holder");
        let mut waiting = core.named("waiting");
        waiting.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["input.ungrabbed"]}),
        );
        holder.ok(&mut core, "input.grab", json!({"binding": "move"}));
        holder.ok(&mut core, "input.ungrab", json!({"binding": "move"}));
        let told = (waiting.events_now(&mut core).into_iter())
            .map(|e| e["params"].clone())
            .filter(|e| e["event"] == "input.ungrabbed")
            .collect::<Vec<_>>();
        assert!(told.is_empty(), "{told:?}");
    }

    /// The `move` filter is one rule in one place, `tell_ungrabbed` (rd-9b):
    /// whichever path ends a grab, a `move` binding is not told.
    #[test]
    fn tell_ungrabbed_does_not_tell_a_move_binding() {
        let mut core = Core::new();
        let mut waiting = core.named("waiting");
        waiting.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["input.ungrabbed"]}),
        );
        core.state.tell_ungrabbed(["move".parse().unwrap()]);
        let told = (waiting.events_now(&mut core).into_iter())
            .map(|e| e["params"].clone())
            .filter(|e| e["event"] == "input.ungrabbed")
            .collect::<Vec<_>>();
        assert!(told.is_empty(), "{told:?}");
    }

    /// A `move` grab that ends with its connection is not told (rd-9b).
    #[test]
    fn a_move_grab_that_ends_with_its_connection_is_not_told() {
        let mut core = Core::new();
        let mut holder = core.named("holder");
        let mut waiting = core.named("waiting");
        waiting.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["input.ungrabbed"]}),
        );
        holder.ok(&mut core, "input.grab", json!({"binding": "move"}));
        waiting.events_now(&mut core);
        holder.shut_down_writes();
        assert!(holder.closed(&mut core), "the holder is gone");
        let told = (waiting.events_now(&mut core).into_iter())
            .map(|e| e["params"].clone())
            .filter(|e| e["event"] == "input.ungrabbed")
            .collect::<Vec<_>>();
        assert!(told.is_empty(), "{told:?}");
    }

    /// A grab that ends with its connection is told as an explicit
    /// release is (rd-7), and the key is free for the next to grab.
    #[test]
    fn a_grab_that_ends_with_its_connection_is_told() {
        let mut core = Core::new();
        let mut holder = core.named("holder");
        let mut waiting = core.named("waiting");
        waiting.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["input.ungrabbed"]}),
        );
        let grab = json!({"binding": "Alt+Escape"});
        holder.ok(&mut core, "input.grab", grab.clone());
        holder.ok(&mut core, "input.grab", json!({"binding": "Super+a"}));
        holder.ok(
            &mut core,
            "input.grab",
            json!({"binding": "Super+BTN_LEFT"}),
        );
        let (_, _) = waiting.fails(&mut core, "input.grab", grab.clone());
        waiting.events_now(&mut core);
        holder.shut_down_writes();
        assert!(holder.closed(&mut core), "the holder is gone");
        let mut told = (waiting.events_now(&mut core).into_iter())
            .map(|e| e["params"].clone())
            .filter(|e| e["event"] == "input.ungrabbed")
            .map(|e| e["binding"].as_str().unwrap_or_default().to_string())
            .collect::<Vec<_>>();
        told.sort();
        assert_eq!(told, ["Alt+Escape", "Super+BTN_LEFT", "Super+a"]);
        waiting.ok(&mut core, "input.grab", grab);
    }

    #[test]
    fn a_grab_takes_its_key_with_exactly_its_modifiers() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        wm.ok(&mut core, "input.grab", json!({"binding": "Super+a"}));
        let logo = ModifiersState {
            logo: true,
            ..ModifiersState::default()
        };
        let both = ModifiersState {
            shift: true,
            ..logo
        };
        let a = [Keysym::a];
        assert_eq!(
            core.state.ipc.grab_for(&logo, &a),
            Some((0, "Super+a".parse().unwrap()))
        );
        assert_eq!(core.state.ipc.grab_for(&both, &a), None);
        assert_eq!(core.state.ipc.grab_for(&logo, &[Keysym::b]), None);
    }

    #[test]
    fn requests_before_the_end_of_the_stream_get_their_answers() {
        let mut core = Core::new();
        let mut client = core.named("wm");
        let id = client.send("clients.list", Value::Null);
        client.shut_down_writes();
        assert_eq!(
            client.answer(&mut core, id),
            Some(Ok(json!([{"methods": [], "name": "wm"}])))
        );
        assert!(client.closed(&mut core));
    }

    /// A child between its fork and its exec holds such a copy.
    #[test]
    fn a_closed_connection_ends_while_a_forked_child_holds_its_socket() {
        let mut core = Core::new();
        let mut client = core.named("wm");
        let conn = *core.state.ipc.conns.keys().next().expect("a connection");
        let _copy = core.state.ipc.conns[&conn].stream.try_clone().unwrap();
        client.shut_down_writes();
        assert!(client.closed(&mut core));
    }

    /// `choractl run` asks the core for a token (D42). A toplevel that
    /// activates with it before or with its first commit shows it in
    /// `surface.created`, and its use ends the token.
    #[test]
    fn the_issued_token_reaches_the_surface_created_of_its_window() {
        for after_commit in [false, true] {
            token_reaches_surface_created(after_commit);
        }
    }

    fn token_reaches_surface_created(after_commit: bool) {
        let mut core = Core::new();
        core.add_output("A", (64, 48));
        let mut ctl = core.named("choractl");
        let answer = ctl.ok(&mut core, "activation.token", Value::Null);
        let token = answer["token"]
            .as_str()
            .expect("an activation token")
            .to_owned();
        assert!(
            core.state
                .activation_state
                .tokens()
                .any(|(t, _)| t.as_str() == token),
            "the core knows the token it answered",
        );
        let mut wm = core.named("wm");
        wm.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["surface.created"]}),
        );
        let mut client = Wayland::connect(&mut core);
        let _top = client.activated_toplevel(&mut core, "run", &token, after_commit);
        let created: Vec<Value> = wm
            .events_now(&mut core)
            .into_iter()
            .filter(|e| e["params"]["event"] == "surface.created")
            .collect();
        assert_eq!(created.len(), 1, "one toplevel was created");
        assert_eq!(
            created[0]["params"]["token"], token,
            "after commit: {after_commit}"
        );
        assert!(created[0]["params"]["pid"].as_u64().is_some());
        assert!(
            !core
                .state
                .activation_state
                .tokens()
                .any(|(t, _)| t.as_str() == token),
            "one use ends the token",
        );
    }

    /// A program that never activates leaves its token behind. The core
    /// forgets such unused tokens of no client once they grow old; a
    /// fresh token and the tokens of clients stay.
    #[test]
    fn an_unused_activation_token_is_forgotten() {
        let mut core = Core::new();
        let mut ctl = core.named("choractl");
        let answer = ctl.ok(&mut core, "activation.token", Value::Null);
        let token = answer["token"]
            .as_str()
            .expect("an activation token")
            .to_owned();
        core.state.forget_unused_tokens(Duration::from_secs(30));
        assert_eq!(
            core.state.activation_state.tokens().count(),
            1,
            "a fresh token survives the sweep",
        );
        std::thread::sleep(Duration::from_millis(5));
        core.state.forget_unused_tokens(Duration::ZERO);
        assert_eq!(
            core.state.activation_state.tokens().count(),
            0,
            "{token} of a program that never activated stayed",
        );
    }

    #[test]
    fn a_line_that_is_too_long_gets_an_error_before_the_close() {
        let mut core = Core::new();
        let mut client = core.connect();
        let mut line = vec![b'x'; MAX_LINE + (64 << 10)];
        line.push(b'\n');
        let mut sent = 0;
        let mut responses = Vec::new();
        while sent < line.len() {
            match client.write(&line[sent..]) {
                Ok(n) => sent += n,
                Err(err) if err.kind() == ErrorKind::WouldBlock => {}
                Err(err) => panic!("the core must read the whole line: {err}"),
            }
            core.dispatch();
            responses.extend(client.responses());
        }
        for _ in 0..3 {
            core.dispatch();
            responses.extend(client.responses());
        }
        assert_eq!(responses.len(), 1);
        assert_eq!(responses[0]["error"]["code"], RpcError::LIMIT_REACHED);
        assert_eq!(
            responses[0]["error"]["message"],
            "the request is longer than 1048576 bytes, the limit of a line; \
             the core closes the connection"
        );
        assert!(client.closed(&mut core));
    }

    #[test]
    fn an_answer_beyond_the_output_limit_is_an_error() {
        let mut core = Core::new();
        let mut c = core.named("c");
        let value = "x".repeat(1000);
        let meta: serde_json::Map<String, Value> =
            (0..4).map(|i| (format!("k{i}"), json!(value))).collect();
        for batch in 0..250 {
            let nodes: Vec<Value> = (0..10)
                .map(|i| {
                    json!({"create": {"id": format!("g{}", batch * 10 + i),
                    "kind": "group", "parent": "root", "props": {"meta": meta}}})
                })
                .collect();
            c.ok(&mut core, "scene.apply", json!({"commands": nodes}));
        }
        let mut asker = core.named("asker");
        let (error_code, message) = asker.fails(&mut core, "scene.query", json!({}));
        assert_eq!(error_code, RpcError::LIMIT_REACHED);
        assert!(message.contains("does not fit in the output"), "{message}");
        assert!(!asker.closed(&mut core));
        assert_eq!(ids(&mut asker, &mut core, "id:g7"), ["g7"]);
    }

    /// A picture is larger than the buffer of a socket. On a still screen
    /// nothing else wakes the event loop, so each room that the client
    /// makes must.
    #[test]
    fn a_large_answer_needs_no_other_event_to_arrive() {
        let mut core = Core::new();
        let mut c = core.named("c");
        let conn = core.state.ipc.conns_of("c")[0];
        let answer = json!("x".repeat(3 << 20));
        let message = Message::result(json!(99), answer.clone());
        core.state.ipc.respond(conn, &message);
        core.state.after_events();
        let long = Duration::from_secs(5);
        let start = Instant::now();
        let mut messages = c.read().unwrap();
        while messages.is_empty() {
            core.event_loop
                .dispatch(Some(long), &mut core.state)
                .unwrap();
            assert!(start.elapsed() < long, "nothing woke the event loop");
            core.state.after_events();
            messages = c.read().unwrap();
        }
        assert_eq!(messages[0]["result"], answer);
        core.dispatch();
        assert_eq!(ids(&mut c, &mut core, "id:none"), Vec::<String>::new());
    }

    /// A client that asks without waiting for its answers, on a scene of a
    /// few thousand nodes, leaves the turns of the event loop short, and gets
    /// all its answers in order.
    #[test]
    fn many_large_queries_leave_the_event_loop_free() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        let nodes: Vec<Value> = (0..2000)
            .map(|n| rect(&format!("n{n}"))["commands"][0].clone())
            .collect();
        for some in nodes.chunks(200) {
            wm.ok(&mut core, "scene.apply", json!({"commands": some}));
        }
        let ask: Vec<u64> = (0..40).map(|_| wm.send("scene.query", json!({}))).collect();
        let start = Instant::now();
        let mut longest = Duration::ZERO;
        let mut answered = Vec::new();
        while answered.len() < ask.len() {
            let turn = Instant::now();
            core.dispatch();
            longest = longest.max(turn.elapsed());
            answered.extend(wm.responses().iter().filter_map(|r| r["id"].as_u64()));
        }
        let all = start.elapsed();
        assert_eq!(answered, ask);
        assert!(longest * 3 < all, "a turn took {longest:?} of {all:?}");
    }

    /// A script asks much, changes the scene and ends without a look at the
    /// answers: its last line counts, however long the others take.
    #[test]
    fn the_last_line_of_a_client_that_is_gone_still_counts() {
        let mut core = Core::new();
        let mut script = core.named("script");
        for some in (0..2000).collect::<Vec<_>>().chunks(200) {
            let nodes: Vec<Value> = (some.iter())
                .map(|n| rect(&format!("n{n}"))["commands"][0].clone())
                .collect();
            script.ok(&mut core, "scene.apply", json!({"commands": nodes}));
        }
        let mut ends = core.connect();
        ends.send("hello", json!({"name": "ends", "keep_nodes": true}));
        for _ in 0..20 {
            ends.send("scene.query", json!({}));
        }
        ends.send("scene.apply", rect("mark"));
        drop(ends);
        core.dispatch();
        while !core.state.ipc.conns_of("ends").is_empty() {
            core.dispatch();
        }
        assert!(core.state.scene.node("mark").is_some());
    }

    #[test]
    fn a_connection_without_hello_closes_at_its_deadline() {
        let mut core = Core::new();
        let mut silent = core.connect();
        let mut named = core.named("wm");
        core.advance(HELLO_TIMEOUT.saturating_sub(Duration::from_millis(1)));
        assert!(!silent.closed(&mut core));
        core.advance(Duration::from_millis(1));
        assert!(silent.closed(&mut core));
        assert!(!named.closed(&mut core));
    }

    /// The error line of a refused connection.
    fn refused(core: &mut Core) -> String {
        let (mut ours, theirs) = UnixStream::pair().unwrap();
        assert!(core.state.ipc_accept(theirs).is_err());
        let mut answer = String::new();
        ours.read_to_string(&mut answer).unwrap();
        let answer: Value = serde_json::from_str(&answer).unwrap();
        assert_eq!(answer["error"]["code"], RpcError::LIMIT_REACHED);
        answer["error"]["message"].as_str().unwrap().to_owned()
    }

    /// Gives all connections other processes, as if each came from its
    /// own.
    fn as_other_processes(core: &mut Core) {
        for (id, conn) in &mut core.state.ipc.conns {
            conn.pid = Pid::from_raw(1_000_000 + i32::try_from(*id).unwrap());
        }
    }

    /// A process without a connection gets a kept slot, but no second.
    #[test]
    fn the_core_refuses_connections_beyond_its_limits_with_a_reason() {
        let mut core = Core::new();
        let mut clients: Vec<Client> = (0..MAX_PER_PROCESS).map(|_| core.connect()).collect();
        assert_eq!(
            refused(&mut core),
            "too many connections: this process holds 16"
        );
        as_other_processes(&mut core);
        while clients.len() < MAX_CONNECTIONS - KEPT_FOR_NEW_PROCESSES {
            clients.push(core.connect());
            as_other_processes(&mut core);
        }
        clients.push(core.connect());
        assert_eq!(
            refused(&mut core),
            "too many connections: the last 8 are kept for processes without one"
        );
        while clients.len() < MAX_CONNECTIONS {
            as_other_processes(&mut core);
            clients.push(core.connect());
        }
        assert_eq!(
            refused(&mut core),
            "too many connections: the core holds 128"
        );
        drop(clients);
        core.dispatch();
        let (_, theirs) = UnixStream::pair().unwrap();
        assert!(core.state.ipc_accept(theirs).is_ok());
    }

    /// A refused client has often already sent its `hello`. Closing with
    /// unread bytes sends an RST and eats the error line, so the core
    /// reads before it closes.
    #[test]
    fn a_refused_connection_reads_its_error_line_after_its_hello() {
        let mut core = Core::new();
        let _full: Vec<Client> = (0..MAX_PER_PROCESS).map(|_| core.connect()).collect();
        let (mut ours, theirs) = UnixStream::pair().unwrap();
        ours.write_all(b"hello\n").unwrap();
        assert!(core.state.ipc_accept(theirs).is_err());
        let mut answer = String::new();
        ours.read_to_string(&mut answer).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&answer).unwrap()["error"]["code"],
            RpcError::LIMIT_REACHED
        );
    }

    #[test]
    fn reserves_of_a_connection_add_up_and_go_with_it() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut panel = core.named("panel");
        let mut dock = core.named("dock");
        let top = json!({"output": "HDMI-1", "edges": {"top": 30}});
        panel.ok(&mut core, "output.reserve", top);
        let both = json!({"edges": {"top": 10, "left": 40}});
        let info = dock.ok(&mut core, "output.reserve", both);
        assert_eq!(info["name"], "HDMI-1", "the first output without a name");
        let (_, message) = dock.fails(&mut core, "output.reserve", json!({"output": "DP-1"}));
        assert_eq!(message, "no output Some(\"DP-1\")");
        let edges = core.state.ipc.reserved("HDMI-1");
        assert_eq!((edges.top, edges.left, edges.bottom), (40, 40, 0));
        drop(panel);
        core.dispatch();
        assert_eq!(core.state.ipc.reserved("HDMI-1").top, 10);
        assert_eq!(core.state.ipc.reserved("DP-1"), Edges::default());
    }

    /// A claim of a `keep_nodes` client outlives it; new toplevels must not
    /// stay reserved for a client that is gone.
    #[test]
    fn a_claim_of_a_gone_client_reserves_nothing() {
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let mut gone = core.connect();
        gone.ok(
            &mut core,
            "hello",
            json!({"name": "wmb", "keep_nodes": true}),
        );
        let group = json!({"commands": [{"create": {"id": "g", "kind": "group",
            "parent": "root", "props": {"claim": [0.0, 0.0, 800.0, 600.0]}}}]});
        gone.ok(&mut core, "scene.apply", group);
        drop(gone);
        core.dispatch();
        let mut other = core.named("xp");
        let mut wayland = Wayland::connect(&mut core);
        core.state.pointer_layout = (100.0, 100.0).into();
        wayland.toplevel(&mut core, "foot");
        assert_eq!(
            reserved_for(&core, "s1"),
            None,
            "reserved for a gone client"
        );
        other.ok(&mut core, "scene.apply", attach_s1("root"));
    }

    #[test]
    fn the_reservations_end_with_the_last_claim() {
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let mut a = claimer(&mut core, "a", [0.0, 0.0, 800.0, 600.0]);
        let mut wayland = Wayland::connect(&mut core);
        core.state.pointer_layout = (100.0, 100.0).into();
        wayland.toplevel(&mut core, "foot");
        assert_eq!(reserved_for(&core, "s1").as_deref(), Some("a"));
        let remove = json!({"commands": [{"remove": {"id": "a"}}]});
        a.ok(&mut core, "scene.apply", remove);
        assert_eq!(reserved_for(&core, "s1"), None);
    }

    /// A claim goes with null.
    #[test]
    fn a_claim_goes_with_null() {
        let mut core = Core::new();
        let mut a = claimer(&mut core, "a", [0.0, 0.0, 10.0, 10.0]);
        let clear = json!({"commands": [{"update": {"id": "a", "props": {"claim": null}}}]});
        a.ok(&mut core, "scene.apply", clear);
        assert_eq!(core.state.scene.node("a").unwrap().props.claim, None);
    }

    #[test]
    fn a_claim_made_again_in_the_same_transaction_keeps_the_reservations() {
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let mut a = claimer(&mut core, "a", [0.0, 0.0, 800.0, 600.0]);
        let mut wayland = Wayland::connect(&mut core);
        core.state.pointer_layout = (100.0, 100.0).into();
        wayland.toplevel(&mut core, "foot");
        let again = json!({"commands": [{"remove": {"id": "a"}},
            {"create": {"id": "a", "kind": "group", "parent": "root",
                "props": {"claim": [0.0, 0.0, 800.0, 600.0]}}}]});
        a.ok(&mut core, "scene.apply", again);
        assert_eq!(reserved_for(&core, "s1").as_deref(), Some("a"));
    }

    #[test]
    fn a_window_manager_hears_when_another_takes_the_focus() {
        let mut core = Core::new();
        let mut wayland = Wayland::connect(&mut core);
        wayland.toplevel(&mut core, "one");
        wayland.toplevel(&mut core, "two");
        let mut a = core.named("a");
        let mut b = core.named("b");
        b.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["focus.changed"]}),
        );
        let take = |s: &str| {
            json!({"commands": [{"attach": {"surface": s, "parent": "root"}},
            {"focus": {"surface": s}}]})
        };
        a.ok(&mut core, "scene.apply", take("s1"));
        let heard = |b: &mut Client, core: &mut Core| -> Vec<Value> {
            b.events_now(core)
                .into_iter()
                .map(|e| {
                    let mut params = e["params"].clone();
                    if let Some(params) = params.as_object_mut() {
                        params.remove("seq");
                    }
                    params
                })
                .collect()
        };
        assert_eq!(
            heard(&mut b, &mut core),
            [json!({"event": "focus.changed", "surface": "s1"})]
        );
        b.ok(&mut core, "scene.apply", take("s2"));
        assert_eq!(
            heard(&mut b, &mut core),
            [json!({"event": "focus.changed", "surface": "s2"})]
        );
        let clear = json!({"commands": [{"focus": {}}]});
        b.ok(&mut core, "scene.apply", clear);
        assert_eq!(
            heard(&mut b, &mut core),
            [json!({"event": "focus.changed", "surface": null})]
        );
    }

    /// A node that takes the keyboard does not change the focused surface:
    /// the focus returns to it when the node lets go (docs/api.md, Keyboard
    /// focus of nodes), so `focus.changed` says nothing for the node (rw-3).
    #[test]
    fn a_node_that_takes_the_keyboard_sends_no_focus_changed() {
        let mut core = Core::new();
        let mut wayland = Wayland::connect(&mut core);
        wayland.toplevel(&mut core, "one");
        let mut a = core.named("a");
        let mut b = core.named("b");
        b.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["focus.changed"]}),
        );
        let setup = json!({"commands": [
            {"create": {"id": "menu", "kind": "rect", "parent": "root",
                "props": {"size": [10, 10]}}},
            {"attach": {"surface": "s1", "parent": "root"}},
            {"focus": {"surface": "s1"}},
        ]});
        a.ok(&mut core, "scene.apply", setup);
        b.events_now(&mut core);
        let node = json!({"commands": [{"focus_node": {"node": "menu"}}]});
        a.ok(&mut core, "scene.apply", node);
        let back = json!({"commands": [{"focus_node": {}}]});
        a.ok(&mut core, "scene.apply", back);
        let heard = (b.events_now(&mut core).into_iter())
            .filter(|e| e["params"]["event"] == "focus.changed")
            .collect::<Vec<_>>();
        assert!(heard.is_empty(), "{heard:?}");
    }

    /// A node of another client that takes the keyboard is told with
    /// `focus.node`, node and owner, and so is its end: a window manager
    /// whose window stays the focused surface holds no keyboard meanwhile
    /// (I3 of tests/acts, p2r2 ricer).
    #[test]
    fn a_node_that_takes_the_keyboard_is_told_with_its_owner() {
        let mut core = Core::new();
        let mut wayland = Wayland::connect(&mut core);
        wayland.toplevel(&mut core, "one");
        let mut a = core.named("a");
        a.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["node.key"]}),
        );
        let mut b = core.named("b");
        b.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["focus.node"]}),
        );
        let setup = json!({"commands": [
            {"create": {"id": "menu", "kind": "rect", "parent": "root",
                "props": {"size": [10, 10]}}},
            {"attach": {"surface": "s1", "parent": "root"}},
            {"focus": {"surface": "s1"}},
        ]});
        a.ok(&mut core, "scene.apply", setup);
        b.events_now(&mut core);
        let told = |b: &mut Client, core: &mut Core| -> Vec<Value> {
            (b.events_now(core).into_iter())
                .map(|e| e["params"].clone())
                .filter(|e| e["event"] == "focus.node")
                .map(|mut e| {
                    e.as_object_mut().map(|o| o.remove("seq"));
                    e
                })
                .collect()
        };
        let node = json!({"commands": [{"focus_node": {"node": "menu"}}]});
        a.ok(&mut core, "scene.apply", node);
        assert_eq!(
            told(&mut b, &mut core),
            [json!({"event": "focus.node", "node": "menu", "owner": "a"})]
        );
        let back = json!({"commands": [{"focus_node": {}}]});
        a.ok(&mut core, "scene.apply", back);
        assert_eq!(
            told(&mut b, &mut core),
            [json!({"event": "focus.node", "node": null, "owner": null})]
        );
    }

    /// A transaction that lets the surface go and gives the keyboard to a
    /// node of its own (the step back of the construct) tells `focus.node`
    /// before `focus.changed`: a window manager that hears the surface go
    /// then knows that a node of another client has the keys, and does not
    /// give them to its icons (co-38).
    #[test]
    fn a_node_that_takes_the_keyboard_is_told_before_the_surface_goes() {
        let mut core = Core::new();
        let mut wayland = Wayland::connect(&mut core);
        wayland.toplevel(&mut core, "one");
        let mut a = core.named("a");
        a.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["node.key"]}),
        );
        let mut b = core.named("b");
        b.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["focus.node", "focus.changed"]}),
        );
        let setup = json!({"commands": [
            {"create": {"id": "menu", "kind": "rect", "parent": "root",
                "props": {"size": [10, 10]}}},
            {"attach": {"surface": "s1", "parent": "root"}},
            {"focus": {"surface": "s1"}},
        ]});
        a.ok(&mut core, "scene.apply", setup);
        b.events_now(&mut core);
        let step = json!({"commands": [{"focus": {}}, {"focus_node": {"node": "menu"}}]});
        a.ok(&mut core, "scene.apply", step);
        let heard: Vec<String> = (b.events_now(&mut core).into_iter())
            .filter_map(|e| e["params"]["event"].as_str().map(str::to_owned))
            .collect();
        assert_eq!(heard, ["focus.node", "focus.changed"]);
    }

    /// `surface.created` carries the `parent` of a dialog as it is at the
    /// first commit; a later `set_parent` sends no event (docs/api.md,
    /// D116; rc-6).
    #[test]
    fn surface_created_carries_the_parent_of_the_first_commit() {
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let mut wm = core.named("wm");
        wm.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["surface.created"]}),
        );
        let mut wayland = Wayland::connect(&mut core);
        let created = |wm: &mut crate::testing::Client, core: &mut Core| {
            (wm.events_now(core).into_iter())
                .map(|e| e["params"].clone())
                .filter(|e| e["event"] == "surface.created")
                .collect::<Vec<_>>()
        };
        let parent = wayland.toplevel(&mut core, "app");
        let first = created(&mut wm, &mut core);
        assert_eq!(first.len(), 1, "{first:?}");
        assert!(first[0].get("parent").is_none(), "{first:?}");
        let child = wayland.child(&mut core, &parent);
        let second = created(&mut wm, &mut core);
        assert_eq!(second.len(), 1, "{second:?}");
        assert_eq!(second[0]["surface"], "s2");
        assert_eq!(second[0]["parent"], "s1");
        let late = wayland.toplevel(&mut core, "other");
        assert_eq!(created(&mut wm, &mut core).len(), 1, "the late toplevel");
        wayland.reparent(&mut core, &late, Some(&parent));
        wayland.reparent(&mut core, &child, None);
        let after = created(&mut wm, &mut core);
        assert!(
            after.is_empty(),
            "a later set_parent sends no event: {after:?}"
        );
    }

    /// A window whose smallest and largest size are one cannot change its
    /// size: `surface.created` says so, and `surface.changed` when that
    /// changes alone. A bound of 0 is none.
    #[test]
    fn a_window_of_a_fixed_size_is_told_as_one() {
        for (min, max, fixed) in [
            ([300, 200], [300, 200], true),
            ([300, 200], [300, 0], false),
            ([300, 200], [400, 200], false),
            ([0, 0], [0, 0], false),
        ] {
            let mut core = Core::new();
            core.add_output("A", (800, 600));
            let mut wm = core.named("wm");
            let events = json!({"events": ["surface.created", "surface.changed"]});
            wm.ok(&mut core, "events.subscribe", events);
            let mut wayland = Wayland::connect(&mut core);
            let window = wayland.bounded_toplevel(&mut core, min, max);
            let mut told = |core: &mut Core| {
                (wm.events_now(core).into_iter())
                    .map(|e| (e["params"]["event"].clone(), e["params"]["fixed"] == true))
                    .collect::<Vec<_>>()
            };
            assert_eq!(told(&mut core), [(json!("surface.created"), fixed)]);
            wayland.bound(&mut core, &window, [10, 10], [500, 500]);
            wayland.bound(&mut core, &window, [20, 20], [500, 500]);
            let free = (json!("surface.changed"), false);
            assert_eq!(told(&mut core), vec![free; usize::from(fixed)], "{min:?}");
            wayland.bound(&mut core, &window, [90, 90], [90, 90]);
            assert_eq!(told(&mut core), [(json!("surface.changed"), true)]);
        }
    }

    /// The dialog that another client opens for a window, as the desktop
    /// portal does for a file, has that window as its parent.
    #[test]
    fn the_dialog_of_another_client_carries_its_parent() {
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let mut wm = core.named("wm");
        let mut app = Wayland::connect(&mut core);
        let mut portal = Wayland::connect(&mut core);
        let window = app.toplevel(&mut core, "app");
        let handle = app.export(&mut core, &window);
        let events = json!({"events": ["surface.created"]});
        wm.ok(&mut core, "events.subscribe", events);
        portal.dialog_of(&mut core, handle);
        let created = (wm.events_now(&mut core).into_iter())
            .map(|e| e["params"].clone())
            .find(|e| e["event"] == "surface.created" && e["surface"] == "s2")
            .expect("the dialog");
        assert_eq!(created["parent"], "s1");
    }

    /// A dialog goes to the window manager of its parent, not by the pointer.
    #[test]
    fn a_child_toplevel_goes_to_the_manager_of_its_parent() {
        let mut core = Core::new();
        core.add_output("A", (800, 600));
        let mut a = claimer(&mut core, "a", [0.0, 0.0, 400.0, 600.0]);
        let _b = claimer(&mut core, "b", [400.0, 0.0, 400.0, 600.0]);
        let mut wayland = Wayland::connect(&mut core);
        core.state.pointer_layout = (100.0, 100.0).into();
        let parent = wayland.toplevel(&mut core, "app");
        a.ok(&mut core, "scene.apply", attach_s1("a"));
        core.state.pointer_layout = (600.0, 100.0).into();
        wayland.child(&mut core, &parent);
        assert_eq!(reserved_for(&core, "s2").as_deref(), Some("a"));
    }
}
