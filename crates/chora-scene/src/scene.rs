//! The scene tree and the rules that change it.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    Command, Easing, Effect, InputMode, MAX_DURATION, MAX_EFFECTS, MAX_MESH_CELLS,
    MAX_NODE_TEXTURES, MAX_UNIFORMS, Node, NodeKind, Order, Props, PropsUpdate, ROOT, Selector,
    ShaderEffect, SurfaceInfo, ToplevelState, Transform, Uniform,
    animation::{Animation, CameraMove},
    ipc::RpcError,
    node::apply_meta,
};

use imbl::OrdMap;

mod checks;
mod commands;
mod tree;

use checks::{backdrop_units, check_forward, check_meta, check_props, strip};

/// Why a command failed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum SceneError {
    /// The node does not exist.
    #[error("node {0:?} does not exist")]
    Missing(String),
    /// A node with this id exists already.
    #[error("node {0:?} exists already")]
    Exists(String),
    /// The node has another owner.
    #[error("node {0:?} belongs to {1:?}")]
    NotOwner(String, String),
    /// The node has the wrong kind for this command.
    #[error("node {0:?} is not a {1}")]
    WrongKind(String, &'static str),
    /// The surface has an owner; the owner moves it with `move`.
    #[error("surface {0:?} has an owner; the owner moves it with move")]
    Attached(String),
    /// The command would put a node into its own subtree.
    #[error("node {0:?} cannot move into its own subtree")]
    Cycle(String),
    /// A value is out of range, for example a negative size.
    #[error("{0}")]
    Invalid(String),
    /// A limit of the scene is reached, for example the number of nodes.
    #[error("{0}")]
    Limit(String),
    /// The root cannot change.
    #[error("the root cannot change")]
    Root,
    /// The camera of the output has another owner.
    #[error("the camera of {0:?} belongs to {1:?}")]
    CameraOwner(String, String),
}

/// A failed transaction: the index of the failed command and the reason.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("command {index}: {error}")]
pub struct TransactionError {
    /// The position of the failed command in the transaction.
    pub index: usize,
    /// The reason.
    pub error: SceneError,
}

impl TransactionError {
    /// Whether the transaction failed on a surface node that is gone.
    #[must_use]
    pub fn is_gone_surface(&self) -> bool {
        matches!(&self.error, SceneError::Missing(id) if is_surface_id(id))
    }

    /// The code of the answer to the client. A surface that is gone gets
    /// its own, so that a client can tell a closed window from its own
    /// mistake.
    #[must_use]
    pub fn code(&self) -> i64 {
        match &self.error {
            _ if self.is_gone_surface() => RpcError::GONE_SURFACE,
            SceneError::Missing(_) => RpcError::UNKNOWN_NODE,
            SceneError::Limit(_) => RpcError::LIMIT_REACHED,
            _ => RpcError::REJECTED,
        }
    }
}

/// A visible node with its absolute transform, in drawing order.
#[derive(Debug, Clone, PartialEq)]
pub struct Placed<'a> {
    /// The node.
    pub node: &'a Node,
    /// From node coordinates to scene coordinates.
    pub transform: Transform,
    /// The product of the opacities of the node and its ancestors.
    pub opacity: f64,
    /// The input mode, after the modes of the ancestors.
    pub input: InputMode,
    /// The clips of the node and its ancestors: the transform and the size
    /// of each node with a clip or a texture of its own, which ends at its
    /// size, for hit tests.
    pub clips: Vec<(Transform, [f64; 2])>,
    /// The outermost group around the node, or the node itself, that only
    /// clips: the popups of its windows show in front of all of it.
    pub freed: Option<Freed<'a>>,
}

/// A clip that the popups of the windows in it leave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Freed<'a> {
    /// The id of the group with the clip.
    pub from: &'a str,
    /// How many of the clips of a node in it are outside the group and
    /// still cut the popups.
    pub outer: usize,
    /// Whether the popups of the node itself leave the clip: a node between
    /// them that draws its content as one picture keeps them.
    pub leaves: bool,
}

impl Placed<'_> {
    /// Whether the popups of the windows below the node show in front of
    /// it, outside its clip.
    #[must_use]
    pub fn frees_popups(&self) -> bool {
        self.freed.is_some_and(|f| f.from == self.node.id)
    }
}

/// Where a walk stops to descend.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Stop {
    /// Nowhere: all visible nodes.
    Never,
    /// At layers and planes, which render into a texture of their own.
    Layers,
    /// At planes, which a hit test enters through their homography.
    Planes,
}

impl Stop {
    fn at(self, node: &Node, transform: &Transform) -> bool {
        let plane = node.props.size.is_some() && !transform.is_plain();
        match self {
            Self::Never => false,
            Self::Layers => node.is_layer() || plane || node.is_context(),
            Self::Planes => plane || node.is_context(),
        }
    }
}

/// A node of a walk with the transform, the opacity, the input mode, the
/// clips and the freed popups of its parent.
type Step<'a> = (
    &'a Node,
    Transform,
    f64,
    InputMode,
    Vec<(Transform, [f64; 2])>,
    Option<Freed<'a>>,
);

impl Node {
    /// The clip that popups leave at the node, from that of its parent, its
    /// place in the list and the number of clips above it. A node that
    /// draws its content as one picture keeps the popups in it, except a
    /// group that only clips.
    fn freed<'a>(
        &'a self,
        parent: Option<Freed<'a>>,
        transform: &Transform,
        outer: usize,
    ) -> Option<Freed<'a>> {
        let props = &self.props;
        let clips = self.kind == NodeKind::Group
            && props.clip.is_some()
            && props.mesh.is_none()
            && props.effects.is_empty();
        if !transform.is_plain() || self.is_context() || (self.is_layer() && !clips) {
            return parent.map(|p| Freed { leaves: false, ..p });
        }
        let own = self.is_layer().then_some(Freed {
            from: &self.id,
            outer,
            leaves: true,
        });
        parent.filter(|p| p.leaves).or(own).or(parent)
    }
}

/// The limit of the cameras that clients set.
pub const MAX_CAMERAS: usize = 64;
/// The largest translation of a camera, in logical pixels.
const MAX_PAN: f64 = 1e7;
/// The largest radius and border width, in logical pixels.
const MAX_LENGTH: f64 = 10_000.0;
/// The largest zoom of a camera, and the inverse of the smallest.
const MAX_ZOOM: f64 = 64.0;
/// The range of `font_size`, in logical pixels. A size of 0 gives a line
/// height of 0, on which the layout of the core panics.
const FONT_SIZES: std::ops::RangeInclusive<f64> = 1.0..=1024.0;
/// The range of `line_height`, as a multiple of the font size; 0 would
/// panic like a font size of 0.
const LINE_HEIGHTS: std::ops::RangeInclusive<f64> = 0.5..=10.0;
/// The range of `weight`, as in CSS.
const WEIGHTS: std::ops::RangeInclusive<u16> = 1..=1000;
/// The range of `letter_spacing`, in em.
const LETTER_SPACINGS: std::ops::RangeInclusive<f64> = -1.0..=1.0;
/// The range of `perspective`, in logical pixels.
const PERSPECTIVES: std::ops::RangeInclusive<f64> = 1.0..=1e6;
/// The radius of a backdrop blur in logical pixels: at least 2, so that
/// the pixels behind a glass rect show only blurred.
const BLURS: std::ops::RangeInclusive<f64> = 2.0..=128.0;
/// The saturation of a backdrop.
const SATURATIONS: std::ops::RangeInclusive<f64> = 0.0..=4.0;
/// The most OpenType features of a text node.
const MAX_FEATURES: usize = 32;

/// A transform without its z axis: a camera works in 2D, so the z of a
/// uniform scale such as `{"scale": 1.5}`, or of a translation, does not
/// matter.
fn flat(t: Transform) -> Transform {
    let mut m = *t.matrix();
    m[10] = 1.0;
    m[14] = 0.0;
    Transform::from_matrix(m)
}

/// Whether a transform is a camera: exactly a translation in x and y after
/// a scale in x and y, within the limits.
#[allow(
    clippy::float_cmp,
    reason = "the other entries of such a matrix are exactly 0 or 1"
)]
fn valid_camera(t: &Transform) -> bool {
    let m = t.matrix();
    let zero = [1, 2, 3, 4, 6, 7, 8, 9, 11, 14];
    let plain = zero.iter().all(|&i| m[i] == 0.0) && m[10] == 1.0 && m[15] == 1.0;
    let zoom = |s: f64| (1.0 / MAX_ZOOM..=MAX_ZOOM).contains(&s);
    let pan = |p: f64| (-MAX_PAN..=MAX_PAN).contains(&p);
    plain && zoom(m[0]) && zoom(m[5]) && pan(m[12]) && pan(m[13])
}

/// The limit of the groups and rects that clients create. Surfaces do not
/// count, so that Wayland clients cannot use up the limit. The limit
/// keeps a buggy client from growing the scene, and with it each frame,
/// without bound.
pub const MAX_NODES: usize = 16_384;

/// The most levels of nodes below the root. Each frame, layout and query
/// walks the tree; a chain of 5000 groups in one transaction stalled the
/// core for 10 s (W12).
pub const MAX_DEPTH: usize = 64;

/// The scene tree.
#[derive(Debug, Clone, PartialEq)]
pub struct Scene {
    nodes: OrdMap<String, Node>,
    /// The cameras that clients set: the owner and the transform by output.
    cameras: OrdMap<String, (String, Transform)>,
    /// The number of surface nodes, which the node limit leaves out.
    surfaces: usize,
    /// The running animations by node.
    animations: OrdMap<String, Animation>,
    /// The cameras that move to their target, by output.
    camera_moves: OrdMap<String, CameraMove>,
    /// The default camera of each output, which the core sets; the start
    /// and the end of moves from and to the default camera.
    default_cameras: OrdMap<String, Transform>,
    /// The owners of the virtual outputs by output name, which the core
    /// sets: only the owner reads its output as a texture.
    output_owners: OrdMap<String, String>,
    /// The surface with the keyboard focus, which the core sets.
    focused: Option<String>,
    /// The surface that had the focus when a client cleared it, by client.
    focus_returns: OrdMap<String, String>,
    /// The outputs that went and whose name does not come back, while
    /// nodes of clients are left on their overlay roots: a root goes
    /// when its last node goes (rmsr2-2).
    forgotten: BTreeSet<String>,
    /// The node of a client with the keyboard focus, above the focus of the
    /// surface.
    focused_node: Option<String>,
}

impl Scene {
    /// The counts of what the scene holds, for `render.stats` "held" (sim-long
    /// sl-11..13): a count that grows with 0 windows open is a leak.
    #[must_use]
    pub fn held(&self) -> Vec<(&'static str, usize)> {
        vec![
            ("scene.nodes", self.nodes.len()),
            ("scene.cameras", self.cameras.len()),
            ("scene.surfaces", self.surfaces),
            ("scene.animations", self.animations.len()),
            ("scene.camera_moves", self.camera_moves.len()),
            ("scene.default_cameras", self.default_cameras.len()),
            ("scene.output_owners", self.output_owners.len()),
            ("scene.focus_returns", self.focus_returns.len()),
        ]
    }
}

impl Default for Scene {
    fn default() -> Self {
        let root = Node {
            id: ROOT.into(),
            kind: NodeKind::Group,
            owner: None,
            parent: None,
            children: Vec::new(),
            props: Props::default(),
            surface: None,
            to: None,
        };
        Self {
            nodes: OrdMap::unit(ROOT.into(), root),
            cameras: OrdMap::new(),
            surfaces: 0,
            animations: OrdMap::new(),
            camera_moves: OrdMap::new(),
            default_cameras: OrdMap::new(),
            output_owners: OrdMap::new(),
            focused: None,
            focus_returns: OrdMap::new(),
            forgotten: BTreeSet::new(),
            focused_node: None,
        }
    }
}

/// What decides the window manager of a new toplevel
/// ([`Scene::manager_of_new`]).
#[derive(Debug, Clone, Copy)]
pub struct NewToplevel<'a> {
    /// The surface node of its parent toplevel, for a dialog.
    pub parent: Option<&'a str>,
    /// The surface node with the keyboard focus.
    pub focused: Option<&'a str>,
    /// The window manager that a click of the user on its empty claim
    /// chose.
    pub chosen: Option<&'a str>,
    /// The pointer in scene coordinates.
    pub point: [f64; 2],
    /// The window manager that connected first, for a pointer in no
    /// claim: a look that joins later takes no window by coming (ti-38).
    pub first: Option<&'a str>,
}

/// The owner of the smallest claim that contains `[px, py]`, among the
/// owners that `accept` takes (D55): the window manager under a point.
pub fn claimant_at<'a>(
    nodes: impl IntoIterator<Item = &'a Node>,
    [px, py]: [f64; 2],
    accept: impl Fn(&str) -> bool,
) -> Option<&'a str> {
    nodes
        .into_iter()
        .filter_map(|n| Some((n.owner.as_deref()?, n.props.claim?)))
        .filter(|(owner, _)| accept(owner))
        .filter(|(_, [x, y, w, h])| (*x..x + w).contains(&px) && (*y..y + h).contains(&py))
        .min_by(|(_, a), (_, b)| (a[2] * a[3]).total_cmp(&(b[2] * b[3])))
        .map(|(owner, _)| owner)
}

impl Scene {
    /// The camera that a client set for an output; `None` for the default
    /// camera.
    #[must_use]
    pub fn camera(&self, output: &str) -> Option<&Transform> {
        self.cameras.get(output).map(|(_, t)| t)
    }

    /// The camera of an output now, on the way of a move; `None` for the
    /// default camera.
    #[must_use]
    pub fn current_camera(&self, output: &str) -> Option<Transform> {
        let target = self.camera(output).copied();
        let Some(moving) = self.camera_moves.get(output) else {
            return target;
        };
        let to = target.or_else(|| self.default_cameras.get(output).copied())?;
        Some(moving.at(&to))
    }

    /// Sets the default camera of an output, where moves to and from the
    /// default camera end and start.
    pub fn set_default_camera(&mut self, output: &str, camera: Transform) {
        self.default_cameras.insert(output.into(), camera);
    }

    /// Sets or clears the owner of a virtual output.
    pub fn set_output_owner(&mut self, output: &str, owner: Option<&str>) {
        match owner {
            Some(owner) => self.output_owners.insert(output.into(), owner.into()),
            None => self.output_owners.remove(output),
        };
    }

    /// Fails unless every output that the uniforms read is a virtual
    /// output of the client.
    fn check_output_reads(&self, client: &str, props: &PropsUpdate) -> Result<(), SceneError> {
        for uniform in props.uniforms.iter().flat_map(BTreeMap::values) {
            let Uniform::Output(read) = uniform else {
                continue;
            };
            let name = &read.output;
            match self.output_owners.get(name) {
                Some(owner) if owner == client => {}
                Some(owner) => {
                    return Err(SceneError::Invalid(format!(
                        "only its owner {owner:?} reads the output {name:?}"
                    )));
                }
                None => {
                    return Err(SceneError::Invalid(format!("no virtual output {name:?}")));
                }
            }
        }
        Ok(())
    }

    /// Fails unless the client owns every output that the uniforms read
    /// and the node, after the update, forwards into exactly one.
    fn check_reader(&self, client: &str, id: &str, props: &PropsUpdate) -> Result<(), SceneError> {
        self.check_output_reads(client, props)?;
        let now = self.nodes.get(id).map(|n| &n.props);
        let forward = props.forward.unwrap_or(now.is_some_and(|p| p.forward));
        let none = BTreeMap::new();
        let kept = now.map_or(&none, |p| &p.uniforms);
        check_forward(id, forward, props.uniforms.as_ref().unwrap_or(kept))
    }

    /// A node by id.
    #[must_use]
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.get(id)
    }

    /// All nodes, in id order.
    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values()
    }

    /// All nodes that match a selector, in id order.
    #[must_use]
    pub fn query(&self, selector: &Selector) -> Vec<&Node> {
        self.nodes
            .values()
            .filter(|n| selector.matches(n))
            .collect()
    }

    /// Adds a detached surface node without an owner.
    pub fn add_surface(&mut self, id: &str, info: SurfaceInfo) {
        debug_assert!(!self.nodes.contains_key(id), "{id} exists");
        let node = Node {
            id: id.into(),
            kind: NodeKind::Surface,
            owner: None,
            parent: None,
            children: Vec::new(),
            props: Props::default(),
            surface: Some(info),
            to: None,
        };
        self.nodes.insert(id.into(), node);
        self.surfaces += 1;
    }

    /// Replaces the client data of a surface node.
    pub fn set_surface_info(&mut self, id: &str, info: SurfaceInfo) {
        if let Some(node) = self.nodes.get_mut(id) {
            node.surface = Some(info);
        }
    }

    /// Removes a surface node after its client destroyed the surface.
    /// Returns whether the node existed.
    pub fn remove_surface(&mut self, id: &str) -> bool {
        self.unlink(id);
        let existed = self.nodes.remove(id).is_some();
        self.surfaces -= usize::from(existed);
        self.sweep_forgotten();
        existed
    }

    /// Applies a transaction for `owner`. Either all commands apply, or
    /// none.
    ///
    /// # Errors
    ///
    /// The first command that breaks a rule.
    pub fn apply(
        &mut self,
        owner: &str,
        commands: &[Command],
    ) -> Result<Vec<Effect>, TransactionError> {
        let mut next = self.clone();
        let effects = next.run(owner, commands)?;
        *self = next;
        Ok(effects)
    }

    /// The effects that [`Scene::apply`] would return, without a change of
    /// the scene.
    ///
    /// # Errors
    ///
    /// The first command that breaks a rule.
    pub fn check(
        &self,
        owner: &str,
        commands: &[Command],
    ) -> Result<Vec<Effect>, TransactionError> {
        self.clone().run(owner, commands)
    }

    /// Runs the commands in place; a failure leaves a partial change.
    /// A window manager that gave up its last claim frees the surfaces
    /// reserved for it. A node with the keyboard that goes and comes back
    /// under its id keeps it, so its client need not ask for it again with
    /// what it knew of the keyboard when it wrote the transaction.
    fn run(&mut self, owner: &str, commands: &[Command]) -> Result<Vec<Effect>, TransactionError> {
        let mut effects = Vec::new();
        let asks = |c: &Command| matches!(c, Command::Focus { .. } | Command::FocusNode { .. });
        let kept = self.focused_node.clone();
        let kept = kept.filter(|_| !commands.iter().any(asks));
        let had = self.holds_claim(owner);
        let mut thinned = BTreeSet::new();
        for (index, command) in commands.iter().enumerate() {
            if !matches!(command, Command::Remove { to: None, .. }) {
                self.thin(&mut thinned);
            }
            self.apply_one(owner, command, &mut effects, &mut thinned)
                .map_err(|error| TransactionError { index, error })?;
        }
        self.thin(&mut thinned);
        if self.focused_node.is_none()
            && let Some(id) = kept
        {
            self.refocus_node(&id);
        }
        if had && !self.holds_claim(owner) {
            effects.extend(self.unreserve(owner));
        }
        self.sweep_forgotten();
        Ok(effects)
    }

    /// The window manager of a new toplevel (D55): the owner of its
    /// parent toplevel; else the manager that a click of the user chose,
    /// if it holds a claim; else the owner of the focused node, else of
    /// the focused surface, if it holds a claim; else the owner of the
    /// smallest claim that contains the pointer; else the manager that
    /// connected first, if it holds a claim. Only owners that `live`
    /// accepts count, so a claim of a client that is gone reserves
    /// nothing.
    #[must_use]
    pub fn manager_of_new<'a>(
        &'a self,
        new: &NewToplevel<'a>,
        live: impl Fn(&str) -> bool,
    ) -> Option<&'a str> {
        let owner = |id: Option<&str>| self.nodes.get(id?)?.owner.as_deref();
        let claims = |o: &&str| live(o) && self.holds_claim(o);
        let focus = || {
            self.focused_node_owner()
                .or_else(|| owner(new.focused))
                .filter(claims)
        };
        let pointer = || claimant_at(self.nodes.values(), new.point, &live);
        owner(new.parent)
            .filter(|o| live(o))
            .or_else(|| new.chosen.filter(claims))
            .or_else(focus)
            .or_else(pointer)
            .or_else(|| new.first.filter(claims))
    }

    /// Whether a client name holds a claim.
    #[must_use]
    pub fn holds_claim(&self, name: &str) -> bool {
        self.nodes
            .values()
            .any(|n| n.owner.as_deref() == Some(name) && n.props.claim.is_some())
    }

    /// Reserves a detached surface for a client name: only that client can
    /// attach it.
    pub fn reserve(&mut self, surface: &str, to: Option<&str>) {
        if let Some(node) = self.nodes.get_mut(surface) {
            node.to = to.map(String::from);
        }
    }

    /// Shows a free surface at the root without an owner, at `at`, as
    /// the emergency reset does: no window manager took it. Any window
    /// manager can attach it later.
    pub fn place_free(&mut self, surface: &str, at: [f64; 2]) {
        let free =
            (self.nodes.get(surface)).is_some_and(|n| n.owner.is_none() && n.parent.is_none());
        if !free {
            return;
        }
        self.link(surface, ROOT, None);
        if let Some(node) = self.nodes.get_mut(surface) {
            node.to = None;
            node.props = Props::default();
            node.props.transform = Transform::translate(at[0], at[1], 0.0);
        }
    }

    /// The visible nodes below the root, bottom first, with their absolute
    /// transforms. The walk uses a stack, so deep trees cannot overflow the
    /// call stack.
    #[must_use]
    pub fn draw_list(&self) -> Vec<Placed<'_>> {
        self.walk(ROOT, Stop::Never)
    }

    /// The visible nodes of a hit test, bottom first: the nodes below
    /// the root, the overlay root of an output, or a plane, in the
    /// coordinates of that start. A plane is a node with a size whose
    /// transform is not a 2D translation with a positive scale; the list
    /// holds it, and the hit test maps the point into it and walks its own
    /// list. Without planes it equals [`Self::draw_list`].
    #[must_use]
    pub fn hit_list(&self, id: &str) -> Vec<Placed<'_>> {
        self.walk(id, Stop::Planes)
    }

    /// The visible nodes under the overlay root of an output, bottom first,
    /// in the logical coordinates of the output (D43).
    #[must_use]
    pub fn overlay_draw_list(&self, output: &str) -> Vec<Placed<'_>> {
        self.walk(&overlay_id(output), Stop::Never)
    }

    /// The nodes that the overlay root of an output shows as a layer list.
    #[must_use]
    pub fn overlay_layer_list(&self, output: &str) -> Vec<Placed<'_>> {
        self.walk(&overlay_id(output), Stop::Layers)
    }

    /// Adds the overlay root of an output: a group without owner, outside
    /// of the root, for nodes fixed to the screen (D43).
    pub fn add_overlay(&mut self, output: &str) {
        let id = overlay_id(output);
        if self.nodes.contains_key(&id) {
            return;
        }
        let node = Node {
            id: id.clone(),
            kind: NodeKind::Group,
            owner: None,
            parent: None,
            children: Vec::new(),
            props: Props::default(),
            surface: None,
            to: None,
        };
        self.nodes.insert(id, node);
    }

    /// Forgets an output whose name does not come back: its default
    /// camera, the camera that a client set for it and its move go now,
    /// and its overlay root goes when no node of a client is left on it:
    /// a client removes its nodes on a removed output itself, and finds
    /// each one there until it does. The overlay root of an output whose
    /// name can return stays with its default camera (D43).
    pub fn forget_output(&mut self, output: &str) {
        self.default_cameras.remove(output);
        self.cameras.remove(output);
        self.camera_moves.remove(output);
        self.forgotten.insert(output.into());
        self.sweep_forgotten();
    }

    /// Removes the overlay roots of the forgotten outputs that hold no
    /// node any more. It runs after a change, never inside one: a move
    /// of the last node of a root unlinks it before it links it again.
    fn sweep_forgotten(&mut self) {
        let nodes = &mut self.nodes;
        self.forgotten.retain(|output| {
            let id = overlay_id(output);
            let empty = nodes.get(&id).is_none_or(|n| n.children.is_empty());
            if empty {
                nodes.remove(&id);
            }
            !empty
        });
    }

    /// Shows the injection mark of the core: a small yellow rect without
    /// owner under the overlay root of `output`, at its logical
    /// coordinates (D23). It passes pointer input. No client can own
    /// the id, `create` reserves it.
    pub fn show_injection(&mut self, output: &str, at: [f64; 2]) {
        self.remove_injection();
        let parent = overlay_id(output);
        let Some(overlay) = self.nodes.get_mut(&parent) else {
            return;
        };
        overlay.children.push(INJECTION.into());
        let props = Props {
            size: Some([MARK_SIDE, MARK_SIDE]),
            color: Some([1.0, 1.0, 0.0, 1.0]),
            input: InputMode::Pass,
            transform: Transform::translate(at[0], at[1], 0.0),
            ..Props::default()
        };
        self.nodes.insert(
            INJECTION.into(),
            Node {
                id: INJECTION.into(),
                kind: NodeKind::Rect,
                owner: None,
                parent: Some(parent),
                children: Vec::new(),
                props,
                surface: None,
                to: None,
            },
        );
    }

    /// Removes the injection mark.
    pub fn remove_injection(&mut self) -> bool {
        self.unlink(INJECTION);
        self.nodes.remove(INJECTION).is_some()
    }

    /// The visible nodes that a layer shows, bottom first, in the
    /// coordinates of the layer: for the root, the nodes outside of
    /// layers; for a layer node, the node itself at the identity and its
    /// descendants. A nested layer is in the list, its descendants are
    /// not.
    #[must_use]
    pub fn layer_list(&self, id: &str) -> Vec<Placed<'_>> {
        self.walk(id, Stop::Layers)
    }

    /// The start of a layer list shows without its own transform,
    /// opacity and clip; the layer applies them.
    fn walk(&self, start: &str, stop: Stop) -> Vec<Placed<'_>> {
        let Some(first) = self.nodes.get(start) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        let mut stack = Vec::new();
        if start == ROOT || is_overlay(start) || stop == Stop::Never {
            stack.push((
                first,
                Transform::IDENTITY,
                1.0,
                InputMode::Accept,
                Vec::new(),
                None,
            ));
        } else if first.props.visible {
            let placed = Placed {
                node: first,
                transform: Transform::IDENTITY,
                opacity: 1.0,
                input: first.props.input,
                clips: Vec::new(),
                freed: None,
            };
            self.push_children(&mut stack, &placed);
            out.push(placed);
        }
        self.descend(stack, stop, out)
    }

    /// The descendants of a placed 3D context, bottom first, with the
    /// transforms, opacities, input modes and clips of the list that holds
    /// it and the projection of the context. The list stops at layers,
    /// planes and nested contexts, as [`Self::layer_list`] does.
    #[must_use]
    pub fn context_list<'a>(&'a self, context: &Placed<'a>) -> Vec<Placed<'a>> {
        let mut stack = Vec::new();
        self.push_children(&mut stack, context);
        self.descend(stack, Stop::Layers, Vec::new())
    }

    /// The surfaces whose popups leave the clip of a placed group, bottom
    /// first; none for a node that [frees none](Placed::frees_popups).
    #[must_use]
    pub fn freed_surfaces<'a>(&'a self, group: &Placed<'a>) -> Vec<Placed<'a>> {
        if !group.frees_popups() {
            return Vec::new();
        }
        let mut stack = Vec::new();
        self.push_children(&mut stack, group);
        let mut out = self.descend(stack, Stop::Planes, Vec::new());
        out.retain(|p| p.node.kind == NodeKind::Surface && p.freed == group.freed);
        out
    }

    /// Walks the nodes of a stack and their descendants into `out`.
    fn descend<'a>(
        &'a self,
        mut stack: Vec<Step<'a>>,
        stop: Stop,
        mut out: Vec<Placed<'a>>,
    ) -> Vec<Placed<'a>> {
        while let Some((node, parent, opacity, input, mut clips, freed)) = stack.pop() {
            if !node.props.visible {
                continue;
            }
            let transform = parent.then(&node.props.transform);
            let freed = node.freed(freed, &transform, clips.len());
            let cuts = node.props.clip.is_some() || (node.is_layer() && transform.is_plain());
            if let Some(size) = node.props.size.filter(|_| cuts) {
                clips.push((transform, size));
            }
            let placed = Placed {
                node,
                transform,
                opacity: opacity * node.props.opacity,
                input: if input == InputMode::Accept {
                    node.props.input
                } else {
                    input
                },
                clips,
                freed,
            };
            if !stop.at(node, &transform) {
                self.push_children(&mut stack, &placed);
            }
            if node.id != ROOT {
                out.push(placed);
            }
        }
        out
    }

    /// Puts the children of a placed node on the stack of a walk, the
    /// bottom one last.
    /// A missing child is a bug of the tree links; a frame without
    /// it is better than a crash of the session.
    fn push_children<'a>(&'a self, stack: &mut Vec<Step<'a>>, placed: &Placed<'a>) {
        let parent = placed
            .node
            .projection()
            .map_or(placed.transform, |p| placed.transform.then(&p));
        for id in placed.node.children.iter().rev() {
            debug_assert!(self.nodes.contains_key(id), "missing child {id:?}");
            if let Some(child) = self.nodes.get(id) {
                stack.push((
                    child,
                    parent,
                    placed.opacity,
                    placed.input,
                    placed.clips.clone(),
                    placed.freed,
                ));
            }
        }
    }

    /// Runs `update` and `animate`. Either ends a running animation of the
    /// node where it is. An `update` of opacity, effects or meta of a node
    /// of another client answers with a request (D58).
    /// An empty update asks for nothing and stays refused.
    fn change_props(
        &mut self,
        owner: &str,
        command: &Command,
        effects: &mut Vec<Effect>,
    ) -> Result<(), SceneError> {
        let (id, props, timing) = match command {
            Command::Update { id, props } => (id, props, None),
            Command::Animate {
                id,
                props,
                duration,
                easing,
            } => (id, props, Some((*duration, *easing))),
            _ => unreachable!("only update and animate"),
        };
        if timing.is_some_and(|(d, _)| !(0.0..=MAX_DURATION).contains(&d)) {
            return Err(SceneError::Invalid(format!(
                "the duration of {id:?} is not from 0 to {MAX_DURATION} ms"
            )));
        }
        let look = PropsUpdate {
            opacity: props.opacity,
            effects: props.effects.clone(),
            meta: props.meta.clone(),
            ..PropsUpdate::default()
        };
        if timing.is_none()
            && look != PropsUpdate::default()
            && let Some(other) = self.other_owner(owner, id)
        {
            if *props != look {
                return Err(mixed_request(id, &other, props));
            }
            let node = &self.nodes[id];
            check_props(id, node.kind, props)?;
            self.check_reader(owner, id, props)?;
            check_meta(id, &node.props.meta, props)?;
            #[allow(clippy::expect_used, reason = "props have string keys only")]
            let args = serde_json::to_value(props).expect("props serialize");
            effects.push(request(owner, id, other, "update", args));
            return Ok(());
        }
        self.check_reader(owner, id, props)?;
        let node = self.owned_mut(owner, id)?;
        check_props(id, node.kind, props)?;
        check_meta(id, &node.props.meta, props)?;
        self.interrupt(id, props, timing.is_some());
        self.set_order(id, props.order);
        #[allow(clippy::expect_used, reason = "checked above")]
        let node = self.nodes.get_mut(id).expect("owned above");
        let Some((duration, easing)) = timing else {
            node.props.apply(props);
            return Ok(());
        };
        let animation = Animation {
            from: node.props.clone(),
            to: props.clone(),
            duration,
            elapsed: 0.0,
            easing,
        };
        self.animations.insert(id.clone(), animation);
        Ok(())
    }

    /// Ends the animation of a node that gets `props`. An update of nothing
    /// but the meta shows nothing: the animation takes it and goes on.
    fn interrupt(&mut self, id: &str, props: &PropsUpdate, animates: bool) {
        let notes = PropsUpdate {
            meta: props.meta.clone(),
            ..PropsUpdate::default()
        };
        let only_notes = !animates && props.meta.is_some() && *props == notes;
        match self.animations.get_mut(id) {
            Some(moving) if only_notes => moving.from.apply(props),
            _ => drop(self.animations.remove(id)),
        }
    }

    /// Moves the animations forward by a time in milliseconds. Returns the
    /// nodes whose animations ended.
    pub fn advance(&mut self, ms: f64) -> Vec<String> {
        let ids: Vec<String> = self.animations.keys().cloned().collect();
        let mut done = Vec::new();
        for id in ids {
            let Some(animation) = self.animations.get_mut(&id) else {
                continue;
            };
            animation.elapsed += ms;
            let (props, ended) = (animation.props(), animation.progress() >= 1.0);
            if let Some(node) = self.nodes.get_mut(&id) {
                node.props = props;
            }
            if ended {
                self.animations.remove(&id);
                done.push(id);
            }
        }
        done
    }

    /// Removes the effects of the nodes of an owner, for the watchdog: the
    /// meshes, the shaders and the backdrops, also at the start and the
    /// end of animations. Returns whether there were some.
    pub fn drop_effects(&mut self, owner: &str) -> bool {
        let of_owner =
            |node: Option<&Node>| node.is_some_and(|n| n.owner.as_deref() == Some(owner));
        let mut found = false;
        let ids: Vec<String> = self.nodes.keys().cloned().collect();
        for id in ids {
            if let Some(node) = self.nodes.get_mut(&id).filter(|n| of_owner(Some(n))) {
                found |= strip(&mut node.props);
            }
        }
        let ids: Vec<String> = self.animations.keys().cloned().collect();
        for id in ids {
            if !of_owner(self.nodes.get(&id)) {
                continue;
            }
            if let Some(animation) = self.animations.get_mut(&id) {
                found |= strip(&mut animation.from);
                found |= animation.to.mesh.take().is_some()
                    | animation.to.effects.take().is_some()
                    | animation.to.perspective.take().is_some()
                    | animation.to.backdrop.take().is_some();
            }
        }
        found
    }

    /// The load that the visible nodes of each owner put on a frame, for
    /// the watchdog: a node counts 1, a layer or a plane 25 more, each
    /// effect 25 more, and a backdrop 25 for each started 256x256 logical
    /// pixels of its size. A plane is a node that draws something under a
    /// transform that is not a 2D translation with a positive scale, also
    /// the projection of a 3D context.
    #[must_use]
    pub fn load_by_owner(&self) -> BTreeMap<String, u64> {
        /// ponytail: fixed weights from the thresholds of #59, where 200
        /// rounded rects slow a frame as much as 5000 plain ones; measure
        /// the passes of each owner if the blame misses.
        const LAYER: u64 = 25;
        let mut load = BTreeMap::new();
        let overlays = self.nodes.keys().filter(|id| is_overlay(id));
        for start in std::iter::once(ROOT).chain(overlays.map(String::as_str)) {
            for placed in self.walk(start, Stop::Never) {
                let node = placed.node;
                let Some(owner) = &node.owner else {
                    continue;
                };
                let effects = node.props.effects.len() as u64 + backdrop_units(node);
                let draws = node.kind != NodeKind::Group || node.props.size.is_some();
                let plane = draws && !placed.transform.is_plain();
                let cost = 1 + LAYER * (u64::from(node.is_layer() || plane) + effects);
                *load.entry(owner.clone()).or_default() += cost;
            }
        }
        load
    }

    /// Moves the cameras forward by a time in milliseconds. Returns the
    /// outputs whose cameras reached their targets.
    pub fn advance_cameras(&mut self, ms: f64) -> Vec<String> {
        let outputs: Vec<String> = self.camera_moves.keys().cloned().collect();
        let mut done = Vec::new();
        for output in outputs {
            let Some(moving) = self.camera_moves.get_mut(&output) else {
                continue;
            };
            moving.elapsed += ms;
            if moving.ended() {
                self.camera_moves.remove(&output);
                done.push(output);
            }
        }
        done
    }

    /// Whether an animation runs, of a node or of a camera.
    #[must_use]
    pub fn animating(&self) -> bool {
        !self.animations.is_empty() || !self.camera_moves.is_empty()
    }

    /// Removes a node and its descendants. Surfaces become detached and
    /// lose their owner. Returns the detached surfaces.
    fn remove_subtree(&mut self, id: &str) -> Vec<String> {
        self.unlink(id);
        self.drop_subtree(id)
    }

    /// One remove of a run of removes: the node goes at once, its parent
    /// goes into `thinned` and keeps the id among its children until
    /// [`Scene::thin`]. To take each id out of the children by itself was
    /// quadratic for many siblings (sl-3).
    fn remove_of_run(
        &mut self,
        owner: &str,
        id: &str,
        thinned: &mut BTreeSet<String>,
    ) -> Result<Vec<String>, SceneError> {
        let node = self.owned_mut(owner, id)?;
        thinned.extend(node.parent.take());
        Ok(self.drop_subtree(id))
    }

    /// Takes the children that a run of removes took out of the parents in
    /// `thinned`, in one walk for each parent.
    fn thin(&mut self, thinned: &mut BTreeSet<String>) {
        for parent in std::mem::take(thinned) {
            let Some(node) = self.nodes.get_mut(&parent) else {
                continue;
            };
            let mut children = std::mem::take(&mut node.children);
            children.retain(|child| self.is_child(child, &parent));
            if let Some(node) = self.nodes.get_mut(&parent) {
                node.children = children;
            }
        }
    }

    /// Whether the node `id` exists and names `parent` as its parent.
    fn is_child(&self, id: &str, parent: &str) -> bool {
        (self.nodes.get(id)).is_some_and(|node| node.parent.as_deref() == Some(parent))
    }

    /// Removes a node that is out of the children of its parent, and its
    /// descendants; answers the detached surfaces.
    fn drop_subtree(&mut self, id: &str) -> Vec<String> {
        let mut detached = Vec::new();
        let mut stack = vec![id.to_owned()];
        while let Some(current) = stack.pop() {
            self.animations.remove(&current);
            if self.focused_node.as_ref() == Some(&current) {
                self.focused_node = None;
            }
            let Some(node) = self.nodes.get_mut(&current) else {
                continue;
            };
            let children = std::mem::take(&mut node.children);
            if node.kind == NodeKind::Surface {
                node.parent = None;
                node.owner = None;
                node.props = Props::default();
                detached.push(current.clone());
            } else {
                self.nodes.remove(&current);
            }
            stack.extend(children.into_iter().filter(|c| self.is_child(c, &current)));
        }
        detached
    }

    #[allow(clippy::expect_used, reason = "the caller checks both nodes")]
    fn link(&mut self, id: &str, parent: &str, index: Option<usize>) {
        let [low, high] = self.band(id, parent);
        let siblings = &mut self
            .nodes
            .get_mut(parent)
            .expect("checked by the caller")
            .children;
        let at = index.map_or(high, |i| i.clamp(low, high));
        siblings.insert(at, id.into());
        self.nodes
            .get_mut(id)
            .expect("checked by the caller")
            .parent = Some(parent.into());
    }

    /// The places among the children of `parent` where `id` may go: for
    /// the root, from the first to after the last root of the same
    /// [`Order`] (D89); anywhere under another parent. The root children
    /// stay sorted by order, since `link` puts a root child only inside its
    /// band and `set_order` links it again, so a binary search finds the
    /// band (a walk over all of them was quadratic for many creates, sl-3).
    fn band(&self, id: &str, parent: &str) -> [usize; 2] {
        let Some(siblings) = self.nodes.get(parent).map(|p| &p.children) else {
            return [0, 0];
        };
        if parent != ROOT {
            return [0, siblings.len()];
        }
        let order = self.order_of(id);
        let low = siblings.partition_point(|s| self.order_of(s) < order);
        let high = siblings.partition_point(|s| self.order_of(s) <= order);
        [low, high]
    }

    /// The order of a node; a surface is normal.
    fn order_of(&self, id: &str) -> Order {
        self.nodes.get(id).map_or(Order::Normal, |n| n.props.order)
    }

    /// Gives a node a new order; a root group goes on top of it.
    fn set_order(&mut self, id: &str, order: Option<Order>) {
        let Some(order) = order.filter(|o| *o != self.order_of(id)) else {
            return;
        };
        let Some(node) = self.nodes.get_mut(id) else {
            return;
        };
        node.props.order = order;
        if node.parent.as_deref() == Some(ROOT) {
            self.unlink(id);
            self.link(id, ROOT, None);
        }
    }

    fn unlink(&mut self, id: &str) {
        let Some(parent) = self.nodes.get_mut(id).and_then(|n| n.parent.take()) else {
            return;
        };
        if let Some(p) = self.nodes.get_mut(&parent)
            && let Some(at) = p.children.iter().position(|c| c == id)
        {
            p.children.remove(at);
        }
    }

    /// Refuses `levels` levels of nodes, `id` on top, under `parent`
    /// when they pass [`MAX_DEPTH`].
    /// The ancestors of the parent count the parent and the root.
    fn check_depth(&self, id: &str, parent: &str, levels: usize) -> Result<(), SceneError> {
        if self.ancestors(parent).count() - 1 + levels > MAX_DEPTH {
            return Err(SceneError::Limit(format!(
                "{id:?}: the scene is at most {MAX_DEPTH} levels deep"
            )));
        }
        Ok(())
    }

    /// The levels of a node and its subtree, 1 for a node without
    /// children.
    fn height(&self, id: &str) -> usize {
        let children = self.nodes.get(id).map(|n| n.children.as_slice());
        1 + (children.unwrap_or_default().iter())
            .map(|c| self.height(c))
            .max()
            .unwrap_or(0)
    }

    /// The id and the ids of the ancestors of a node, from the node up.
    pub fn ancestors<'a>(&'a self, id: &'a str) -> impl Iterator<Item = &'a str> {
        std::iter::successors(Some(id), |current| {
            self.nodes.get(*current)?.parent.as_deref()
        })
    }

    /// The order of the root group that holds a node, the node itself
    /// included (D89); `None` for the root and for nodes outside of it.
    #[must_use]
    pub fn root_order(&self, id: &str) -> Option<Order> {
        let mut line: Vec<&str> = self.ancestors(id).collect();
        if line.pop() != Some(ROOT) {
            return None;
        }
        line.last().map(|top| self.order_of(top))
    }

    fn node_mut(&mut self, id: &str) -> Result<&mut Node, SceneError> {
        self.nodes
            .get_mut(id)
            .ok_or_else(|| SceneError::Missing(id.into()))
    }

    fn owned_mut(&mut self, owner: &str, id: &str) -> Result<&mut Node, SceneError> {
        if id == ROOT {
            return Err(SceneError::Root);
        }
        let node = self.node_mut(id)?;
        match node.owner.as_deref() {
            Some(o) if o == owner => Ok(node),
            other => Err(SceneError::NotOwner(
                id.into(),
                other.unwrap_or("nobody").into(),
            )),
        }
    }

    /// A client focuses its own surfaces. After it cleared the focus, it may
    /// give the focus back to the surface that had it, also of another
    /// client. A new focus ends every return, as in [`Scene::set_focused`].
    /// The focus of a surface of another client answers with a request
    /// (D31).
    /// The focus follows the commands, so that a later command of the
    /// same transaction sees it.
    fn focus_command(
        &mut self,
        owner: &str,
        surface: Option<&str>,
        effects: &mut Vec<Effect>,
    ) -> Result<(), SceneError> {
        let Some(id) = surface else {
            if let Some(had) = self.focused.take() {
                self.focus_returns.insert(owner.into(), had);
            }
            effects.push(Effect::Focus(None));
            return Ok(());
        };
        self.surface(id)?;
        let returns = self.focus_returns.get(owner).is_some_and(|had| had == id);
        if !returns && let Some(other) = self.other_owner(owner, id) {
            let empty = serde_json::json!({});
            effects.push(request(owner, id, other, "focus", empty));
            return Ok(());
        }
        if returns {
            self.focus_returns.remove(owner);
        } else {
            self.owned_surface(owner, id)?;
        }
        self.set_focused(Some(id));
        self.focused_node = None;
        effects.push(Effect::Focus(Some(id.to_owned())));
        Ok(())
    }

    /// A client gives the keyboard to one of its nodes that is no surface,
    /// or ends the focus of its node.
    fn focus_node_command(&mut self, owner: &str, node: Option<&str>) -> Result<(), SceneError> {
        let Some(id) = node else {
            if self.focused_node_owner() == Some(owner) {
                self.focused_node = None;
            }
            return Ok(());
        };
        if self.owned_mut(owner, id)?.kind == NodeKind::Surface {
            return Err(SceneError::WrongKind(
                id.into(),
                "group, rect, image or shader; a surface takes the focus with focus",
            ));
        }
        self.focused_node = Some(id.into());
        Ok(())
    }

    /// The surface node with the keyboard focus.
    #[must_use]
    pub fn focused_surface(&self) -> Option<&str> {
        self.focused.as_deref()
    }

    /// The node with the keyboard focus of `focus_node`.
    #[must_use]
    pub fn focused_node(&self) -> Option<&str> {
        self.focused_node.as_deref()
    }

    /// The owner of the node with the keyboard focus.
    #[must_use]
    pub fn focused_node_owner(&self) -> Option<&str> {
        let node = self.nodes.get(self.focused_node.as_deref()?)?;
        node.owner.as_deref()
    }

    /// Ends the keyboard focus of a node, for example when the session
    /// locks or its client disconnects.
    pub fn unfocus_node(&mut self) {
        self.focused_node = None;
    }

    /// Gives the keyboard back to a node that a client focused before.
    pub fn refocus_node(&mut self, id: &str) {
        if self.nodes.contains_key(id) {
            self.focused_node = Some(id.into());
        }
    }

    /// Whether a node is `ancestor` or below it.
    #[must_use]
    pub fn is_within(&self, id: &str, ancestor: &str) -> bool {
        let mut current = Some(id);
        while let Some(node) = current {
            if node == ancestor {
                return true;
            }
            current = self.nodes.get(node).and_then(|n| n.parent.as_deref());
        }
        false
    }

    /// Tells the scene the surface with the keyboard focus. A focus that
    /// the scene did not know yet, for example a click of the user, ends
    /// every return of an earlier focus, so that no client takes the focus
    /// from a window that the user chose since.
    pub fn set_focused(&mut self, surface: Option<&str>) {
        if surface.is_some() && self.focused.as_deref() != surface {
            self.focus_returns = OrdMap::new();
            self.focused_node = None;
        }
        self.focused = surface.map(Into::into);
    }

    /// The owner of an existing node, when a different client has it:
    /// that owner gets the request (D31). A node without an owner and a
    /// missing node answer `None`, so the command fails as before.
    fn other_owner(&self, owner: &str, id: &str) -> Option<String> {
        let node = self.nodes.get(id)?;
        node.owner.clone().filter(|other| other != owner)
    }

    fn owned_surface(&mut self, owner: &str, id: &str) -> Result<(), SceneError> {
        self.surface(id)?;
        self.owned_mut(owner, id).map(|_| ())
    }

    fn surface(&self, id: &str) -> Result<&Node, SceneError> {
        let node = self
            .nodes
            .get(id)
            .ok_or_else(|| SceneError::Missing(id.into()))?;
        if node.kind == NodeKind::Surface {
            Ok(node)
        } else {
            Err(SceneError::WrongKind(id.into(), "surface"))
        }
    }

    fn group(&self, id: &str) -> Result<(), SceneError> {
        match self.nodes.get(id) {
            None => Err(SceneError::Missing(id.into())),
            Some(n) if n.kind == NodeKind::Group => Ok(()),
            Some(_) => Err(SceneError::WrongKind(id.into(), "group")),
        }
    }
}

/// Whether the id has the form of a surface id: `s` and digits. The core
/// gives these ids to surfaces before their nodes exist.
/// The start of the ids of the overlay roots of the outputs (D43).
pub const OVERLAY: &str = "screen:";

/// The id of the injection mark of the core (D23).
pub const INJECTION: &str = "chora:inject";

/// The side of the injection mark, in logical pixels.
pub const MARK_SIDE: f64 = 12.0;

/// The id of the overlay root of an output.
#[must_use]
pub fn overlay_id(output: &str) -> String {
    format!("{OVERLAY}{output}")
}

fn is_overlay(id: &str) -> bool {
    id.starts_with(OVERLAY)
}

fn is_surface_id(id: &str) -> bool {
    id.strip_prefix('s')
        .is_some_and(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// The longest path of an image file.
fn owned_node(owner: &str, id: &str, kind: NodeKind, update: &PropsUpdate) -> Node {
    let mut props = Props::default();
    props.apply(update);
    Node {
        id: id.into(),
        kind,
        owner: Some(owner.into()),
        parent: None,
        children: Vec::new(),
        props,
        surface: None,
        to: None,
    }
}

fn configure(surface: &str, size: Option<[i32; 2]>, states: Vec<ToplevelState>) -> Effect {
    Effect::Configure {
        surface: surface.into(),
        size,
        states,
    }
}

/// The effect of a command that another client's node would need (D31).
/// The error of an `update` of a foreign node that mixes the look, which
/// the owner gets as a request, with props that only the owner changes.
fn mixed_request(id: &str, owner: &str, props: &PropsUpdate) -> SceneError {
    #[allow(clippy::expect_used, reason = "props have string keys only")]
    let props = serde_json::to_value(props).expect("props serialize");
    let owner_only: Vec<&str> = (props.as_object().into_iter().flatten())
        .map(|(key, _)| key.as_str())
        .filter(|key| !["opacity", "effects", "meta"].contains(key))
        .collect();
    SceneError::Invalid(format!(
        "node {id:?} belongs to {owner:?}: a request takes only opacity, effects and meta, not {}",
        owner_only.join(", ")
    ))
}

fn request(
    by: &str,
    node: &str,
    owner: String,
    action: &'static str,
    args: serde_json::Value,
) -> Effect {
    Effect::Requested {
        node: node.into(),
        owner,
        by: by.into(),
        action,
        args,
    }
}

/// Cells of a grid for `n` items that fills `area`: x, y, width, height.
#[expect(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "a window count, small and non-negative"
)]
fn grid(count: usize, [left, top, width, height]: [f64; 4]) -> Vec<[f64; 4]> {
    if count == 0 {
        return Vec::new();
    }
    let cols = (count as f64).sqrt().ceil() as usize;
    let rows = count.div_ceil(cols);
    let (cw, ch) = (width / cols as f64, height / rows as f64);
    (0..count)
        .map(|i| {
            let (col, row) = ((i % cols) as f64, (i / cols) as f64);
            [left + col * cw, top + row * ch, cw, ch]
        })
        .collect()
}
