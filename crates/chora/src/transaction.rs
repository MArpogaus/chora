//! Transactions that wait for client commits (D22).
//!
//! A transaction with `configure` commands waits until every configured
//! client commits a buffer for its configure, or until a deadline passes.
//! Then the core applies the whole transaction to the scene in one step.
//! Transactions run one after the other, in the order of their arrival.
//!
//! A commit that answers a configure of a transaction waits as a commit
//! blocker until the transaction applies, as in niri and Pinnacle. So the
//! new buffers of a transaction and its scene changes show in one frame.
//!
//! A transaction that names an image file waits aside until a worker
//! thread decoded the file; transactions of other connections go on
//! meanwhile, and the later transactions of the same connection wait
//! behind it. A file that fails to decode rejects the transaction.
//!
//! A surface that a transaction waits for and that no output shows gets its
//! frame callbacks at once: some clients draw only after them.
//!
//! A surface that misses a deadline is late. No transaction waits for it
//! until it commits a buffer for its newest configure, so a hung client
//! delays the queue once, not once per transaction. Its client is hung, and
//! its other windows count as late too, until it commits to one of them.

use std::{
    collections::{HashMap, HashSet, VecDeque},
    time::{Duration, Instant},
};

use crate::{
    images::{self, Decoded},
    state::State,
};
use chora_scene::{
    Command, Effect, InputMode, NodeKind, SceneError, TransactionError,
    ipc::{Message, RpcError},
};

use serde_json::{Value, json};
use smithay::{
    reexports::wayland_server::{Resource, backend::ClientId, protocol::wl_surface::WlSurface},
    utils::Serial,
    wayland::{
        compositor::{Barrier, CompositorHandler, add_blocker, with_states},
        seat::WaylandFocus,
        shell::xdg::XdgToplevelSurfaceData,
    },
};

/// How long a transaction waits for its clients.
pub const DEADLINE: Duration = Duration::from_millis(150);
/// How many transactions of one connection can wait in the queue.
const MAX_PENDING: usize = 16;

/// The queue of transactions.
#[derive(Default)]
pub struct Transactions {
    queue: VecDeque<Pending>,
    /// The transactions that wait for their images, or behind one of their
    /// connection that does, in the order of their arrival.
    staged: Vec<Pending>,
    next_ticket: u64,
    /// The late surfaces, and the newest configure serial of each.
    late: HashMap<String, Serial>,
    /// The clients that missed a deadline and committed nothing since.
    hung: HashSet<ClientId>,
}

impl Transactions {
    /// The counts of what it holds, for `render.stats` "held".
    pub fn held(&self) -> Vec<(&'static str, usize)> {
        vec![
            ("transactions.queue", self.queue.len()),
            ("transactions.staged", self.staged.len()),
            ("transactions.late", self.late.len()),
            ("transactions.hung", self.hung.len()),
        ]
    }
}

struct Pending {
    conn: u64,
    id: Value,
    owner: String,
    commands: Vec<Command>,
    /// Names the images that the worker decodes for the transaction.
    ticket: u64,
    /// How many images the worker still decodes for it.
    decoding: usize,
    /// The first image that failed to load.
    failed: Option<images::Error>,
    /// The configure serial that each surface still has to commit.
    waiting: HashMap<String, Serial>,
    /// Set when the configure events are out.
    deadline: Option<Instant>,
    /// Holds the commits that answered, until the transaction applies.
    barrier: Barrier,
    /// The surfaces whose commits the barrier holds.
    held: Vec<WlSurface>,
    /// The press of the drag that a `give_grab` of the transaction gives,
    /// as the core saw it when the transaction came: it must still be the
    /// press when the transaction applies.
    drag: Option<crate::input::Press>,
}

impl Transactions {
    /// Notes a commit of a toplevel, before Smithay applies it, with the
    /// newest configure serial that the client acknowledged. Returns the
    /// transaction at the head of the queue, if it waited for the commit.
    fn answered(&mut self, id: &str, acked: Option<Serial>) -> Option<&mut Pending> {
        let caught_up = |serial: &Serial| acked.is_some_and(|a| a >= *serial);
        if self.late.get(id).is_some_and(caught_up) {
            self.late.remove(id);
        }
        let head = self.queue.front_mut()?;
        if !head.waiting.get(id).is_some_and(caught_up) {
            return None;
        }
        head.waiting.remove(id);
        Some(head)
    }

    /// Stops waiting for a destroyed surface.
    pub fn forget(&mut self, id: &str) {
        self.late.remove(id);
        for pending in &mut self.queue {
            pending.waiting.remove(id);
        }
    }

    /// Notes a configure that a transaction sent. The transaction waits for
    /// it, unless the surface is late; a late surface must then catch up
    /// with this newer configure.
    fn configured(&mut self, waiting: &mut HashMap<String, Serial>, surface: &str, serial: Serial) {
        if let Some(missed) = self.late.get_mut(surface) {
            *missed = serial;
        } else {
            waiting.insert(surface.into(), serial);
        }
    }

    fn all(&self) -> impl Iterator<Item = &Pending> {
        self.queue.iter().chain(&self.staged)
    }

    /// Whether a transaction of the connection waits.
    pub fn waits_for(&self, conn: u64) -> bool {
        self.all().any(|p| p.conn == conn)
    }

    /// The image files that the waiting transactions name, which the cache
    /// keeps for them.
    fn images(&self) -> HashSet<&str> {
        self.all()
            .flat_map(|p| &p.commands)
            .filter_map(|c| match c {
                Command::Create { props, .. }
                | Command::Update { props, .. }
                | Command::Animate { props, .. } => props.image.as_deref(),
                _ => None,
            })
            .collect()
    }

    /// Moves the transactions whose images are in to the queue, each
    /// connection in order.
    fn promote(&mut self) {
        let mut blocked = HashSet::new();
        let mut i = 0;
        while i < self.staged.len() {
            let pending = &self.staged[i];
            if pending.decoding == 0 && !blocked.contains(&pending.conn) {
                self.queue.push_back(self.staged.remove(i));
            } else {
                blocked.insert(pending.conn);
                i += 1;
            }
        }
    }

    /// Drops the transactions of a closed connection. Returns the surfaces
    /// whose commits they held, for `release`.
    pub fn drop_conn(&mut self, conn: u64) -> Vec<WlSurface> {
        self.staged.retain(|p| p.conn != conn);
        let mut held = Vec::new();
        self.queue.retain_mut(|p| {
            if p.conn != conn {
                return true;
            }
            p.barrier.signal();
            held.append(&mut p.held);
            false
        });
        held
    }
}

impl State {
    /// Queues a transaction. The response follows when it completes.
    pub fn submit_transaction(
        &mut self,
        conn: u64,
        id: Value,
        owner: String,
        (commands, drag): (Vec<Command>, Option<crate::input::Press>),
    ) {
        let waiting = self.transactions.all().filter(|p| p.conn == conn).count();
        if waiting >= MAX_PENDING {
            let error = RpcError::limit_reached("too many waiting transactions");
            self.ipc.respond(conn, &Message::error(id, error));
            return;
        }
        let ticket = self.transactions.next_ticket;
        self.transactions.next_ticket += 1;
        let (decoding, failed) = match self.assets.images.decode_for(ticket, &commands) {
            Ok(n) => (n, None),
            Err(error) => (0, Some(error)),
        };
        let pending = Pending {
            conn,
            id,
            owner,
            commands,
            ticket,
            decoding,
            failed,
            waiting: HashMap::new(),
            deadline: None,
            barrier: Barrier::new(false),
            held: Vec::new(),
            drag,
        };
        if decoding > 0 || self.transactions.staged.iter().any(|p| p.conn == conn) {
            self.transactions.staged.push(pending);
        } else {
            self.transactions.queue.push_back(pending);
            self.complete_transactions();
        }
    }

    /// Puts an image that the worker decoded into the cache, and lets its
    /// transaction go on.
    /// A file that a node already shows, loaded again after
    /// `assets.put` replaced it. The next frame draws the new
    /// bytes; a failure keeps the old image.
    /// The connection closed.
    pub fn decoded(&mut self, decoded: Decoded) {
        let ticket = decoded.ticket;
        if ticket == crate::images::RELOAD_TICKET {
            if let Err(error) = self.assets.images.insert(decoded) {
                tracing::warn!(error = %error, "a replaced asset does not load");
            }
            return;
        }
        let Some(pending) = self
            .transactions
            .staged
            .iter_mut()
            .find(|p| p.ticket == ticket)
        else {
            return;
        };
        pending.decoding -= 1;
        if let Err(error) = self.assets.images.insert(decoded) {
            pending.failed.get_or_insert(error);
        }
        self.transactions.promote();
        self.complete_transactions();
    }

    /// Drops the images that no node shows and no waiting transaction
    /// names.
    fn prune_images(&mut self) {
        let named = self.transactions.images();
        self.assets.images.prune(&self.scene, &named);
    }

    /// Starts and completes the transactions at the head of the queue, as
    /// far as their clients allow.
    /// The surfaces that still wait missed the deadline: now they
    /// are late.
    pub fn complete_transactions(&mut self) {
        while let Some(mut head) = self.transactions.queue.pop_front() {
            if head.deadline.is_none()
                && let Err(error) = self.start(&mut head)
            {
                self.prune_images();
                self.ipc.respond(head.conn, &Message::error(head.id, error));
                continue;
            }
            let due = head.deadline.is_some_and(|d| self.time.now() >= d);
            if !head.waiting.is_empty() && !due {
                self.transactions.queue.push_front(head);
                break;
            }
            self.note_hung(&head);
            self.transactions.late.extend(head.waiting.drain());
            self.finish(head);
        }
    }

    /// The client of a window.
    fn client_of(&self, id: &str) -> Option<ClientId> {
        Some(self.windows.get(id)?.wl_surface()?.client()?.id())
    }

    /// Notes the clients that a transaction waited for in vain. One that
    /// answered it with another window is not hung. Clients that ended go.
    fn note_hung(&mut self, head: &Pending) {
        let silent: Vec<_> = (head.waiting.keys())
            .filter_map(|id| self.client_of(id))
            .filter(|client| {
                let answers = |s: &WlSurface| s.client().is_some_and(|c| c.id() == *client);
                !head.held.iter().any(answers)
            })
            .collect();
        let display = self.display_handle.backend_handle();
        let hung = &mut self.transactions.hung;
        hung.retain(|client| display.get_client_data(client.clone()).is_ok());
        hung.extend(silent);
    }

    /// Checks the transaction on a copy of the scene and sends its
    /// configure events.
    /// A missing timer is logged; the clients still end the wait.
    fn start(&mut self, head: &mut Pending) -> Result<(), RpcError> {
        let effects = self
            .scene
            .check(&head.owner, &head.commands)
            .map_err(|e| transaction_error(&e))?;
        if let Some(error) = head.failed.take() {
            return Err(if error.limit {
                RpcError::limit_reached(error.message)
            } else {
                RpcError::rejected(error.message)
            });
        }
        self.check_effects(&head.commands)
            .map_err(RpcError::rejected)?;
        self.check_requests(&head.commands, &effects)?;
        for effect in &effects {
            if let Effect::Configure {
                surface,
                size,
                states,
            } = effect
                && let Some(serial) = self.configure(surface, *size, states)
            {
                if !self.transactions.hung.is_empty()
                    && (self.client_of(surface))
                        .is_some_and(|c| self.transactions.hung.contains(&c))
                {
                    self.transactions.late.insert(surface.clone(), serial);
                }
                self.transactions
                    .configured(&mut head.waiting, surface, serial);
                self.frame_if_hidden(surface);
            }
        }
        let deadline = self.time.now() + DEADLINE;
        head.deadline = Some(deadline);
        if !head.waiting.is_empty() {
            let _ = self.expire_at(deadline);
        }
        Ok(())
    }

    /// An `update` of the look of another client's node goes to its owner
    /// as `node.requested` (D58), so the owner must subscribe to it;
    /// otherwise the change would be lost while the caller sees success.
    fn check_requests(&self, commands: &[Command], effects: &[Effect]) -> Result<(), RpcError> {
        for effect in effects {
            if let Effect::Requested {
                node,
                owner,
                action: "update",
                ..
            } = effect
                && !self.ipc.subscribes(owner, "node.requested")
            {
                let update = |c: &Command| matches!(c, Command::Update { id, .. } if id == node);
                let error = TransactionError {
                    index: commands.iter().position(update).unwrap_or_default(),
                    error: SceneError::NotOwner(node.clone(), owner.clone()),
                };
                return Err(transaction_error(&error));
            }
        }
        Ok(())
    }

    /// The `to` name of each `remove` needs a connection. Checked at the
    /// start and again at the end: a target that ends while the
    /// transaction waits would keep the surface reserved for nobody.
    fn check_targets(&self, commands: &[Command]) -> Result<(), String> {
        for command in commands {
            if let Command::Remove { to: Some(to), .. } = command
                && !self.ipc.has_client(to)
            {
                return Err(format!("{to:?} has no connection"));
            }
        }
        Ok(())
    }

    /// Compiles the shaders of the effects and of the shader nodes that the
    /// commands name, unless they compiled before in their current version.
    /// Without a backend, for example before the first output, the check
    /// waits for the first frame. The `to` of a `remove` needs a connection.
    fn check_effects(&mut self, commands: &[Command]) -> Result<(), String> {
        self.check_targets(commands)?;
        for command in commands {
            let (Command::Create { props, .. }
            | Command::Update { props, .. }
            | Command::Animate { props, .. }) = command
            else {
                continue;
            };
            let shaders = props.effects.iter().flatten().map(|e| &e.shader);
            for path in shaders.chain(props.shader.iter()) {
                let modified = std::fs::metadata(path).and_then(|m| m.modified()).ok();
                let checked = self.assets.checked_effects.get(path);
                if modified.is_some() && checked == Some(&modified) {
                    continue;
                }
                if let Some(backend) = &mut self.backend {
                    backend.check_effect(path)?;
                    self.assets.checked_effects.insert(path.clone(), modified);
                }
            }
        }
        Ok(())
    }

    /// Holds a commit of a toplevel that answers the transaction at the
    /// head of the queue. Runs before Smithay applies the commit; the
    /// transaction completes after it.
    pub fn hold_commit(&mut self, surface: &WlSurface) {
        let Some(id) = self.surface_id(surface) else {
            return;
        };
        if !self.transactions.hung.is_empty()
            && let Some(client) = surface.client()
        {
            self.transactions.hung.remove(&client.id());
        }
        let acked = with_states(surface, |states| {
            let role = states.data_map.get::<XdgToplevelSurfaceData>()?;
            role.lock().ok()?.last_acked.as_ref().map(|c| c.serial)
        });
        let Some(head) = self.transactions.answered(&id, acked) else {
            return;
        };
        head.held.push(surface.clone());
        let complete = head.waiting.is_empty();
        add_blocker(surface, head.barrier.clone());
        if complete {
            self.loop_handle.insert_idle(Self::complete_transactions);
        }
    }

    /// Lets a hidden surface draw when the transaction at the head of the
    /// queue waits for it. Runs after Smithay applied a commit.
    pub fn frame_if_awaited(&self, id: &str) {
        let head = self.transactions.queue.front();
        if head.is_some_and(|h| h.waiting.contains_key(id)) {
            self.frame_if_hidden(id);
        }
    }

    /// Sends the frame callbacks of a surface that no output shows. A
    /// client may draw its new size only after the callback of its last
    /// frame; without it, client and transaction wait for each other until
    /// the deadline.
    fn frame_if_hidden(&self, id: &str) {
        let shown = |output| crate::render::shown_surfaces(self, output).contains(id);
        let (Some(window), Some(output)) = (self.windows.get(id), self.outputs.first()) else {
            return;
        };
        if self.outputs.iter().any(shown) {
            return;
        }
        let time = self.time.now().saturating_duration_since(self.start_time);
        window.send_frame(output, time, Some(Duration::ZERO), |_, _| {
            Some(output.clone())
        });
    }

    /// Applies the commits that a transaction held.
    pub fn release(&mut self, held: &[WlSurface]) {
        let mut clients = Vec::new();
        for client in held.iter().filter_map(Resource::client) {
            if !clients.contains(&client) {
                clients.push(client);
            }
        }
        let display = self.display_handle.clone();
        for client in clients {
            self.client_compositor_state(&client)
                .blocker_cleared(self, &display);
        }
    }

    /// Applies the transaction to the scene, answers the client, and then
    /// applies the commits that the transaction held.
    /// A `to:` target that ended during the wait must not get its
    /// reservation: the whole transaction fails instead.
    fn finish(&mut self, mut head: Pending) {
        self.sync_default_cameras();
        let applied = self
            .check_targets(&head.commands)
            .map_err(RpcError::rejected)
            .and_then(|()| self.check_grab_still_gives(&head.owner, &head.commands, head.drag))
            .and_then(|()| {
                self.catch_up_animations();
                self.scene
                    .apply(&head.owner, &head.commands)
                    .map_err(|error| transaction_error(&error))
            });
        self.prune_images();
        let message = match applied {
            Ok(effects) => {
                let warnings = self.warnings(&head.commands);
                self.execute(effects);
                self.refresh_pointer();
                Message::result(head.id, json!({ "warnings": warnings }))
            }
            Err(error) => Message::error(head.id, error),
        };
        self.ipc.respond(head.conn, &message);
        head.barrier.signal();
        let surfaces = std::mem::take(&mut head.held);
        self.release(&surfaces);
    }

    /// The warnings of a transaction that applied (D59): what will not
    /// work as the client probably expects.
    /// The cost of a layer grows with the scale: the smallest scale
    /// decides whether any output can draw it.
    /// The node and its layer ancestors: a node under a big layer
    /// can push that layer over the budget. The outermost layer
    /// over it is the one that no frame draws.
    fn warnings(&self, commands: &[Command]) -> Vec<Value> {
        let limits: Vec<(f64, u64)> = (self.outputs.iter())
            .map(|output| {
                let size = crate::render::physical_size(output);
                let scale = output.current_scale().fractional_scale();
                (scale, crate::mesh::frame_budget(size))
            })
            .collect();
        let scene = &self.scene;
        let mut warnings = Vec::new();
        let mut warn = |code: &str, id: &str, message: &str| {
            let warning = json!({"code": code, "node": id, "message": message});
            if !warnings.contains(&warning) {
                warnings.push(warning);
            }
        };
        let mut over_budget: HashMap<&str, bool> = HashMap::new();
        for command in commands {
            let (Command::Attach { surface: id, .. }
            | Command::Move { id, .. }
            | Command::Create { id, .. }
            | Command::Update { id, .. }
            | Command::Animate { id, .. }) = command
            else {
                continue;
            };
            let Some(node) = scene.node(id) else {
                continue;
            };
            let placed = matches!(command, Command::Attach { .. } | Command::Move { .. });
            let mut ancestors = scene.ancestors(id).skip(1).filter_map(|a| scene.node(a));
            if placed
                && node.kind == NodeKind::Surface
                && ancestors.any(|n| n.props.input != InputMode::Accept)
            {
                warn(
                    "deaf_surface",
                    id,
                    "an ancestor has input pass or block, so the surface gets no pointer input",
                );
            }
            let over = scene
                .ancestors(id)
                .filter(|a| scene.node(a).is_some_and(chora_scene::Node::is_layer))
                .filter(|a| {
                    *over_budget.entry(*a).or_insert_with(|| {
                        let over = |limit| crate::mesh::over_budget(scene, a, limit);
                        !limits.is_empty() && limits.iter().all(|limit| over(*limit))
                    })
                })
                .last();
            if let Some(layer) = over {
                warn(
                    "layer_over_budget",
                    layer,
                    "the layers of this node need more pixels than a frame of any output has, so no frame draws it",
                );
            }
        }
        warnings
    }
}

/// The answer to a transaction that the scene rejected, at the check as at
/// the end of a wait.
fn transaction_error(error: &TransactionError) -> RpcError {
    RpcError::new(error.code(), error.to_string())
        .with_data(serde_json::json!({"command": error.index}))
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use serde_json::json;

    use super::*;
    use crate::testing::{Client, Core, rect, wayland::Wayland};

    /// A rejected transaction names the failed command in `data` too.
    #[test]
    fn a_rejected_transaction_names_the_command_in_data() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        let one = rect("a")["commands"][0].clone();
        let error = wm
            .call(
                &mut core,
                "scene.apply",
                json!({"commands": [one.clone(), one]}),
            )
            .expect_err("the id exists the second time");
        assert_eq!(error["code"], RpcError::REJECTED);
        assert_eq!(error["data"]["command"], 1);
    }

    /// A scene limit answers code 6, not code 1.
    #[test]
    fn a_scene_limit_answers_the_limit_code() {
        let error = transaction_error(&TransactionError {
            index: 3,
            error: SceneError::Limit("the scene holds 16384 nodes, its limit".into()),
        });
        assert_eq!(error.code, RpcError::LIMIT_REACHED);
        assert_eq!(error.data.expect("the failed command")["command"], 3);
    }

    /// A transaction of a connection that waits for the configures of
    /// surfaces.
    fn waiting(conn: u64, id: u64, surfaces: &[(&str, u32)], deadline: Instant) -> Pending {
        Pending {
            conn,
            id: json!(id),
            owner: "wm".into(),
            commands: Vec::new(),
            ticket: id,
            decoding: 0,
            failed: None,
            waiting: surfaces
                .iter()
                .map(|(s, serial)| ((*s).to_owned(), Serial::from(*serial)))
                .collect(),
            deadline: Some(deadline),
            barrier: Barrier::new(false),
            held: Vec::new(),
            drag: None,
        }
    }

    /// A core whose first connection `wm` waits for `s1` and `s2`.
    fn blocked() -> (Core, Client) {
        let mut core = Core::new();
        let wm = core.named("wm");
        let deadline = core.state.time.now() + DEADLINE;
        let head = waiting(0, 99, &[("s1", 1), ("s2", 1)], deadline);
        core.state.transactions.queue.push_back(head);
        (core, wm)
    }

    /// Writes a gray PNG file of a size and returns its path.
    fn png(name: &str, side: u32) -> (chora_scene::testing::TempDir, String) {
        let dir = chora_scene::testing::TempDir::new("chora-transaction");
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

    fn image(id: &str, path: &str) -> Value {
        json!({"commands": [{"create": {"id": id, "kind": "image", "parent": "root",
            "props": {"image": path}}}]})
    }

    /// The responses of a client, once the worker decoded the images and
    /// `n` arrived.
    fn decoded(core: &mut Core, client: &mut Client, n: usize) -> Vec<Value> {
        let mut responses = Vec::new();
        for _ in 0..1000 {
            core.dispatch();
            responses.extend(client.responses());
            if responses.len() >= n {
                return responses;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("no answer after the decode");
    }

    #[test]
    fn a_decode_does_not_stop_other_clients() {
        let mut core = Core::new();
        let mut loader = core.named("loader");
        let mut panel = core.named("panel");
        let (_dir, path) = png("large", 2048);
        let first = loader.send("scene.apply", image("picture", &path));
        let second = loader.send("scene.apply", rect("after"));
        let other = panel.send("scene.apply", rect("p"));
        assert_eq!(
            panel.answer(&mut core, other),
            Some(Ok(json!({"warnings": []})))
        );
        assert_eq!(loader.responses(), Vec::<Value>::new(), "both wait");
        let responses = decoded(&mut core, &mut loader, 2);
        let ids: Vec<Value> = responses.iter().map(|r| r["id"].clone()).collect();
        assert_eq!(ids, [json!(first), json!(second)], "in order");
        assert!(
            responses
                .iter()
                .all(|r| r["result"]["warnings"] == json!([])),
            "{responses:?}"
        );
        assert_eq!(core.state.assets.images.get(&path).unwrap().size, [2048; 2]);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn an_image_that_fails_to_decode_rejects_the_transaction() {
        let mut core = Core::new();
        let mut loader = core.named("loader");
        let dir = crate::testing::TempDir::new("chora-bad-png");
        let path = dir.join("bad.png");
        std::fs::write(&path, b"no png").unwrap();
        let path = path.to_str().unwrap();
        let id = loader.send("scene.apply", image("picture", path));
        let response = decoded(&mut core, &mut loader, 1).remove(0);
        assert_eq!(response["id"], json!(id));
        let message = response["error"]["message"].as_str().unwrap();
        assert!(message.starts_with(path), "{message}");
        let nodes = loader.ok(&mut core, "scene.query", json!({"selector": "id:picture"}));
        assert_eq!(nodes, json!([]));
        std::fs::remove_file(path).unwrap();
    }

    /// The `to:` target of a `remove` may end while the transaction
    /// waits: the transaction must not reserve the surface for it.
    /// The transaction of `wm` waits with a configure out and a
    /// `remove s1 to agent` in it.
    #[test]
    fn a_remove_to_a_client_that_ends_while_waiting_is_rejected() {
        let mut core = Core::new();
        let mut wayland = Wayland::connect(&mut core);
        wayland.toplevel(&mut core, "foot");
        let mut wm = core.named("wm");
        wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"attach": {"surface": "s1", "parent": "root"}}
            ]}),
        );
        let mut agent = core.connect();
        agent.ok(
            &mut core,
            "hello",
            json!({"name": "agent", "keep_nodes": true}),
        );
        let deadline = core.state.time.now() + DEADLINE;
        let mut head = waiting(0, 5, &[("s1", 1)], deadline);
        head.commands =
            serde_json::from_value(json!([{"remove": {"id": "s1", "to": "agent"}}])).unwrap();
        core.state.transactions.queue.push_back(head);
        drop(agent);
        core.dispatch();
        core.advance(DEADLINE);
        let error = wm
            .answer(&mut core, 5)
            .expect("the deadline passed")
            .expect_err("agent is gone");
        assert!(
            error["message"].as_str().unwrap().contains("no connection"),
            "{error}"
        );
        let node = core.state.scene.node("s1").unwrap();
        assert_eq!(
            (node.to.as_deref(), node.owner.as_deref()),
            (None, Some("wm"))
        );
    }

    /// A client that draws only after its frame callback, as foot does,
    /// answers a configure at once even when no output shows its window,
    /// whether it asks for the callback before the configure or after it.
    #[test]
    fn a_hidden_window_that_a_transaction_waits_for_gets_its_frame() {
        for asks_first in [true, false] {
            let mut core = Core::new();
            core.add_output("HDMI-1", (800, 600));
            let mut wayland = Wayland::connect(&mut core);
            let window = wayland.toplevel(&mut core, "foot");
            wayland.attach(&mut core, &window, (100, 100));
            let mut wm = core.named("wm");
            if asks_first {
                wayland.frame(&mut core, &window);
            }
            let id = wm.send("scene.apply", shown_at("s1", [300, 200]));
            assert_eq!(wm.answer(&mut core, id), None, "waits for the client");
            if !asks_first {
                wayland.frame(&mut core, &window);
            }
            wayland.roundtrip(&mut core);
            assert_eq!(wayland.configures(&window).frames, 1, "{asks_first}");
            wayland.attach(&mut core, &window, (300, 200));
            assert_eq!(
                wm.answer(&mut core, id),
                Some(Ok(json!({"warnings": []}))),
                "before the deadline"
            );
        }
    }

    /// A transaction that shows a surface with a size.
    fn shown_at(surface: &str, size: [i32; 2]) -> Value {
        json!({"commands": [
            {"attach": {"surface": surface, "parent": "root"}},
            {"configure": {"surface": surface, "size": size}},
        ]})
    }

    /// The codes and nodes of the warnings in the answer of a transaction.
    fn warned(answer: &Value) -> Vec<(&str, &str)> {
        let warnings = answer["warnings"].as_array().expect("a list of warnings");
        warnings
            .iter()
            .map(|w| (w["code"].as_str().unwrap(), w["node"].as_str().unwrap()))
            .collect()
    }

    #[test]
    fn a_clean_transaction_has_no_warnings() {
        let mut core = Core::new();
        core.add_output("DP-1", (1920, 1080));
        let mut wm = core.named("wm");
        let answer = wm.ok(&mut core, "scene.apply", rect("a"));
        assert_eq!(answer, json!({"warnings": []}));
    }

    #[test]
    fn a_surface_under_a_group_that_passes_input_is_deaf() {
        let mut core = Core::new();
        let mut wayland = Wayland::connect(&mut core);
        wayland.toplevel(&mut core, "foot");
        let mut wm = core.named("wm");
        let answer = wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"create": {"id": "g", "kind": "group", "parent": "root",
                            "props": {"input": "pass"}}},
                {"attach": {"surface": "s1", "parent": "g"}}
            ]}),
        );
        assert_eq!(warned(&answer), [("deaf_surface", "s1")]);
        let moved = json!({"commands": [{"move": {"id": "s1", "parent": "root"}}]});
        let answer = wm.ok(&mut core, "scene.apply", moved);
        assert_eq!(warned(&answer), [], "the root accepts input");
    }

    /// 3 textures of 4096 x 4096 for the clip and the effect, and 2
    /// for the clip of the inner layer: 5 x 16 Mi pixels, over 64 Mi.
    /// A child added later under the big layer warns for that layer:
    /// first one under the budget, then one more that passes it.
    #[test]
    fn a_layer_over_the_pixel_budget_of_every_output_warns() {
        let mut core = Core::new();
        core.add_output("DP-1", (1920, 1080));
        let mut wm = core.named("wm");
        let side = json!([4096, 4096]);
        let answer = wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"create": {"id": "big", "kind": "group", "parent": "root",
                            "props": {"size": side, "clip": {"radius": 0},
                                      "effects": [{"shader": "/glow.frag"}]}}},
                {"create": {"id": "inner", "kind": "group", "parent": "big",
                            "props": {"size": side, "clip": {"radius": 0}}}}
            ]}),
        );
        assert_eq!(warned(&answer), [("layer_over_budget", "big")]);
        let answer = wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"remove": {"id": "inner"}},
                {"create": {"id": "child", "kind": "group", "parent": "big",
                            "props": {"size": [1, 1]}}}
            ]}),
        );
        assert_eq!(warned(&answer), []);
        let answer = wm.ok(
            &mut core,
            "scene.apply",
            json!({"commands": [
                {"create": {"id": "inner", "kind": "group", "parent": "child",
                            "props": {"size": side, "clip": {"radius": 0}}}}
            ]}),
        );
        assert_eq!(warned(&answer), [("layer_over_budget", "big")]);
        let node = core
            .state
            .scene
            .node("big")
            .expect("a warning still applies");
        assert!(node.is_layer());
    }

    #[test]
    fn a_transaction_applies_all_or_nothing() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        let mut commands = rect("a")["commands"].as_array().unwrap().clone();
        commands.extend(rect("a")["commands"].as_array().unwrap().clone());
        let (error_code, _) = wm.fails(&mut core, "scene.apply", json!({"commands": commands}));
        assert_eq!(error_code, RpcError::REJECTED);
        let nodes = wm.ok(&mut core, "scene.query", json!({"selector": "id:a"}));
        assert_eq!(nodes, json!([]));
    }

    #[test]
    fn a_gone_surface_has_its_own_code() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        let update = json!({"commands": [{"update": {"id": "s9", "props": {"visible": true}}}]});
        let (error_code, _) = wm.fails(&mut core, "scene.apply", update);
        assert_eq!(error_code, RpcError::GONE_SURFACE);
    }

    #[test]
    fn a_commit_answers_only_the_newest_configure() {
        let mut transactions = Transactions::default();
        let deadline = Instant::now() + DEADLINE;
        transactions
            .queue
            .push_back(waiting(0, 1, &[("s1", 5), ("s2", 5)], deadline));
        assert!(transactions.answered("s1", None).is_none());
        assert!(transactions.answered("s1", Some(Serial::from(4))).is_none());
        let head = transactions
            .answered("s1", Some(Serial::from(5)))
            .expect("the head");
        assert_eq!(head.waiting.keys().collect::<Vec<_>>(), ["s2"]);
        assert!(transactions.answered("s3", Some(Serial::from(9))).is_none());
    }

    #[test]
    fn a_late_surface_waits_for_nobody_until_it_catches_up() {
        let mut transactions = Transactions::default();
        transactions.late.insert("s1".into(), Serial::from(3));
        let mut waits = HashMap::new();
        transactions.configured(&mut waits, "s1", Serial::from(7));
        transactions.configured(&mut waits, "s2", Serial::from(8));
        assert_eq!(waits.keys().collect::<Vec<_>>(), ["s2"]);
        transactions.answered("s1", Some(Serial::from(5)));
        assert_eq!(transactions.late.get("s1"), Some(&Serial::from(7)));
        transactions.answered("s1", Some(Serial::from(7)));
        assert!(transactions.late.is_empty());
    }

    #[test]
    fn a_destroyed_surface_holds_no_transaction() {
        let mut transactions = Transactions::default();
        let deadline = Instant::now() + DEADLINE;
        transactions
            .queue
            .push_back(waiting(0, 1, &[("s1", 1)], deadline));
        transactions
            .queue
            .push_back(waiting(0, 2, &[("s1", 2)], deadline));
        transactions.late.insert("s1".into(), Serial::from(1));
        transactions.forget("s1");
        assert!(transactions.late.is_empty());
        assert!(transactions.queue.iter().all(|p| p.waiting.is_empty()));
    }

    #[test]
    fn transactions_wait_behind_the_head_and_answer_in_order() {
        let (mut core, mut wm) = blocked();
        let mut panel = core.named("panel");
        let first = wm.send("scene.apply", rect("a"));
        let second = panel.send("scene.apply", rect("b"));
        let third = wm.send("scene.apply", rect("c"));
        assert_eq!(wm.answer(&mut core, first), None);
        assert_eq!(panel.answer(&mut core, second), None);
        core.state.transactions.forget("s1");
        core.state.transactions.forget("s2");
        core.state.complete_transactions();
        core.dispatch();
        let ids: Vec<Value> = wm.responses().iter().map(|r| r["id"].clone()).collect();
        assert_eq!(ids, [json!(99), json!(first), json!(third)]);
        assert_eq!(
            panel.answer(&mut core, second),
            Some(Ok(json!({"warnings": []})))
        );
    }

    #[test]
    fn a_missed_deadline_makes_the_surfaces_late() {
        let (mut core, mut wm) = blocked();
        let first = wm.send("scene.apply", rect("a"));
        core.advance(DEADLINE.saturating_sub(Duration::from_millis(1)));
        assert_eq!(wm.answer(&mut core, first), None);
        core.advance(Duration::from_millis(1));
        let ids: Vec<Value> = wm.responses().iter().map(|r| r["id"].clone()).collect();
        assert_eq!(ids, [json!(99), json!(first)]);
        let mut late: Vec<&String> = core.state.transactions.late.keys().collect();
        late.sort();
        assert_eq!(late, ["s1", "s2"]);
    }

    #[test]
    fn a_connection_has_a_limit_of_waiting_transactions() {
        let (mut core, mut wm) = blocked();
        for i in 1..MAX_PENDING {
            wm.send("scene.apply", rect(&format!("r{i}")));
        }
        core.dispatch();
        assert_eq!(wm.responses(), Vec::<Value>::new());
        let (error_code, message) = wm.fails(&mut core, "scene.apply", rect("over"));
        assert_eq!(error_code, RpcError::LIMIT_REACHED);
        assert_eq!(message, "too many waiting transactions");
        let mut panel = core.named("panel");
        let id = panel.send("scene.apply", rect("p"));
        assert_eq!(
            panel.answer(&mut core, id),
            None,
            "the queue is the same for all"
        );
    }

    #[test]
    fn a_closed_connection_lets_the_next_transaction_go() {
        let (mut core, _wm) = blocked();
        let mut panel = core.named("panel");
        let id = panel.send("scene.apply", rect("p"));
        assert_eq!(panel.answer(&mut core, id), None);
        assert!(core.state.transactions.waits_for(0));
        core.state.ipc_close(0);
        assert!(!core.state.transactions.waits_for(0));
        assert_eq!(
            panel.answer(&mut core, id),
            Some(Ok(json!({"warnings": []})))
        );
    }

    #[test]
    fn the_end_of_the_stream_waits_for_the_transactions_of_the_connection() {
        let (mut core, mut wm) = blocked();
        let id = wm.send("scene.apply", rect("a"));
        wm.shut_down_writes();
        assert!(!wm.closed(&mut core));
        core.advance(DEADLINE);
        let ids: Vec<Value> = wm.responses().iter().map(|r| r["id"].clone()).collect();
        assert_eq!(ids, [json!(99), json!(id)]);
        assert!(wm.closed(&mut core));
    }

    /// Test-only load: `CHORA_TX_LOAD=1` spawns busy threads (four per
    /// available core) that spin until dropped.
    struct BusyThreads(Arc<AtomicBool>, Vec<std::thread::JoinHandle<()>>);

    /// One thread that spins until `stop` is set.
    fn spin_until(stop: Arc<AtomicBool>) -> std::thread::JoinHandle<()> {
        std::thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                std::hint::spin_loop();
            }
        })
    }

    impl BusyThreads {
        fn from_env() -> Self {
            let stop = Arc::new(AtomicBool::new(false));
            let load = std::env::var("CHORA_TX_LOAD").as_deref() == Ok("1");
            let cores = std::thread::available_parallelism().map_or(1, std::num::NonZero::get);
            let n = if load { 4 * cores } else { 0 };
            let handles = (0..n).map(|_| spin_until(stop.clone())).collect();
            Self(stop, handles)
        }
    }

    impl Drop for BusyThreads {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
            for h in self.1.drain(..) {
                let _ = h.join();
            }
        }
    }

    /// CPU time of the calling thread: utime and stime (fields 14 and 15)
    /// of `/proc/thread-self/stat`, in clock ticks. The tick is the fixed
    /// `USER_HZ` of 100 that Linux reports to user space, so no `sysconf`
    /// call (and no `unsafe`) is needed. The command name (field 2) may
    /// hold spaces, so the fields are counted from its closing parenthesis.
    fn thread_cpu() -> Duration {
        const USER_HZ: u64 = 100;
        let stat = std::fs::read_to_string("/proc/thread-self/stat").expect("read thread stat");
        let rest = stat.rsplit_once(')').expect("thread stat has a command").1;
        let mut fields = rest.split_whitespace().skip(11);
        let mut ticks = || -> u64 {
            fields
                .next()
                .and_then(|f| f.parse().ok())
                .expect("utime and stime in thread stat")
        };
        let (utime, stime) = (ticks(), ticks());
        Duration::from_millis((utime + stime) * 1000 / USER_HZ)
    }

    /// sl-3: one `scene.apply` of 10000 creates under the root answers
    /// before the hang watchdog calls the main loop stalled (3 s,
    /// `hang::STALL_AFTER`). The commands of `repro-sl3.sh`, under
    /// `MAX_LINE`. The bar is on the CPU time of the dispatching thread,
    /// not on wall time: the watchdog sees a stalled loop, which is CPU
    /// work on that thread, and other test threads are not the core's
    /// cost. Wall time only guards against a hang (60 s).
    #[test]
    fn a_big_transaction_answers_before_the_stall_line() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        let commands: Vec<Value> = (0..10_000)
            .map(|i| {
                json!({"create": {"id": format!("n{i}"), "kind": "rect",
                "parent": "root", "props": {"size": [1, 1]}}})
            })
            .collect();
        let request = json!({"jsonrpc": "2.0", "id": 1, "method": "scene.apply",
            "params": {"commands": commands}});
        let mut line = request.to_string().into_bytes();
        line.push(b'\n');
        let busy = BusyThreads::from_env();
        let cpu_start = thread_cpu();
        let start = Instant::now();
        let mut sent = 0;
        let mut responses = Vec::new();
        while responses.is_empty() && start.elapsed() < Duration::from_secs(120) {
            match wm.write(&line[sent..]) {
                Ok(n) => sent += n,
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {}
                Err(err) => panic!("the core must read the whole line: {err}"),
            }
            core.dispatch();
            responses.extend(wm.responses());
        }
        let wall = start.elapsed();
        let time = thread_cpu().saturating_sub(cpu_start);
        drop(busy);
        writeln!(std::io::stderr(), "sl-3 cpu {time:?} wall {wall:?}").expect("stderr");
        assert_eq!(responses.len(), 1, "{responses:?}");
        assert!(responses[0].get("result").is_some(), "{:?}", responses[0]);
        assert!(time < Duration::from_secs(3), "cpu {time:?}");
        assert!(wall < Duration::from_secs(60), "wall {wall:?}");
    }
}
