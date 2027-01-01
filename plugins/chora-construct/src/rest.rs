//! The cameras of the other screens. The construct works through one
//! camera, whose screen has the bar and the windows themselves. On each
//! other screen a camera rests: it shows the same room from its own place,
//! with a live picture of each pane, face and card. A window is one node of
//! the core, so it can take the input in one room only, and a picture takes
//! none.
//!
//! The nodes of a resting room are those that the construct makes for its
//! own camera, made for the lens and the pose of the other one and with ids
//! of their own. Only what changed since the last time goes to the core, so
//! a still room sends nothing.

use std::{
    collections::{BTreeMap, BTreeSet},
    time::{Duration, Instant},
};

use super::{
    ClientError, Command, Construct, Content, Flown, LOOK, Lens, NAME, NodeKind, OutputInfo, Pane,
    PropsUpdate, Transform, Uniform, WINDOWS, panes, space, update,
};
use crate::{panes::PaneLook, space::Pose};
use chora_scene::overlay_id;

/// How long the construct looks for the claim of a client, and how often:
/// no event tells of a claim.
const COMES: Duration = Duration::from_secs(10);
const LOOKS: Duration = Duration::from_millis(100);

/// A node of a resting room: how it is made, and the updates after that.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Twin {
    id: String,
    kind: NodeKind,
    parent: String,
    props: PropsUpdate,
    later: Vec<PropsUpdate>,
}

/// A camera that rests on a screen, with the nodes that the core has of
/// its room.
pub(crate) struct Rest {
    pub(crate) output: OutputInfo,
    pub(crate) lens: Lens,
    pub(crate) pose: Pose,
    /// The pane that the camera is in, and where its window lies (`held`).
    pub(crate) flown: Option<Flown>,
    pub(crate) held: Option<crate::held::Place>,
    sent: Vec<Twin>,
}

/// The resting cameras.
#[derive(Default)]
pub(crate) struct Rests {
    pub(crate) list: Vec<Rest>,
    /// Where the camera of each screen stood, for a screen that comes back.
    places: BTreeMap<String, Pose>,
    /// The clients that connected or were there as a camera came, each with
    /// the end of the watch for its claim, and when the construct looks
    /// again.
    comers: BTreeMap<String, Instant>,
    /// The clients that held a claim when the construct looked last.
    claimants: BTreeSet<String>,
    /// The screens that they had then.
    taken: Vec<OutputInfo>,
    looks: Option<Instant>,
    /// The press on a resting room, and the change of the screen in use
    /// that waits for the camera (`screens`).
    pub(crate) press: Option<crate::screens::Press>,
    pub(crate) wish: Option<crate::screens::Wish>,
    /// The dialog that a window opened while another screen had it in full
    /// view, by that window.
    pub(crate) dialogs: BTreeMap<String, String>,
}

/// A camera: its screen, its lens, where it stands and the pane it is in.
pub(crate) type Camera = (OutputInfo, Lens, Pose, Option<Flown>);

impl Rests {
    /// When the construct looks again for the claims of new clients.
    pub(crate) fn deadline(&self) -> Option<Instant> {
        self.looks
    }

    /// Whether a camera rests on another screen.
    pub(crate) const fn any(&self) -> bool {
        !self.list.is_empty()
    }

    /// Whether the core has the room of each resting camera.
    pub(crate) fn drawn(&self) -> bool {
        self.list.iter().all(|rest| !rest.sent.is_empty())
    }

    /// How many screens show the room, with the one in use.
    pub(crate) const fn screens(&self) -> usize {
        1 + self.list.len()
    }

    /// Whether a camera rests on the screen `name`.
    pub(crate) fn shows(&self, name: &str) -> bool {
        self.list.iter().any(|rest| rest.output.name == name)
    }

    /// The camera that rests on the screen `name`.
    pub(crate) fn on(&self, name: &str) -> Option<&Rest> {
        self.list.iter().find(|rest| rest.output.name == name)
    }

    /// The screen whose resting camera is in the window `surface` itself.
    pub(crate) fn screen_with(&self, surface: &str) -> Option<String> {
        let rest = (self.list.iter()).find(|rest| rest.window() == Some(surface))?;
        Some(rest.output.name.clone())
    }

    /// Where the camera of the screen `name` rests.
    #[cfg(test)]
    pub(crate) fn pose_of(&self, name: &str) -> Option<Pose> {
        Some(self.on(name)?.pose)
    }

    /// Turns the camera of the screen `name`.
    #[cfg(test)]
    pub(crate) fn turn(&mut self, name: &str, yaw: f64) {
        let rest = self.list.iter_mut().find(|rest| rest.output.name == name);
        rest.unwrap().pose.yaw = yaw;
    }

    /// The screen of the resting room that has the node `id`.
    pub(crate) fn screen_of(&self, id: &str) -> Option<String> {
        let rest = (self.list.iter()).find(|r| r.sent.iter().any(|twin| twin.id == id))?;
        Some(rest.output.name.clone())
    }

    /// The width of the widest screen of a resting camera.
    pub(crate) fn widest(&self) -> f64 {
        (self.list.iter()).fold(0.0, |wide, rest| wide.max(rest.lens.w))
    }

    /// The camera `here` rests from now on instead of the one of the screen
    /// `name`; answers that one and the root of its room.
    pub(crate) fn change(
        &mut self,
        name: &str,
        (output, lens, pose, flown): Camera,
    ) -> Option<(Camera, String)> {
        let rest = self.list.iter_mut().find(|r| r.output.name == name)?;
        let sent = Vec::new();
        let rests = Rest {
            output,
            lens,
            pose,
            flown,
            held: None,
            sent,
        };
        let was = std::mem::replace(rest, rests);
        let root = twin_id(&was.output.name, NAME);
        Some(((was.output, was.lens, was.pose, was.flown), root))
    }
}

/// The start of the ids of all resting rooms.
const ROOM: &str = "construct-rest-";

/// The id of the node `id` in the room that rests on `output`.
pub(crate) fn twin_id(output: &str, id: &str) -> String {
    format!("{ROOM}{output}-{id}")
}

/// The nodes that `commands` make, in their order, in the room on `output`:
/// each node and what follows the space gets an id of its own, also where a
/// picture reads it. The group of the hidden windows, a focus
/// and an update of a node that no command makes have no place there.
fn twins(output: &str, commands: Vec<Command>) -> Vec<Twin> {
    let mut twins: Vec<Twin> = Vec::new();
    let mut at: BTreeMap<String, usize> = BTreeMap::new();
    for command in commands {
        match command {
            Command::Create {
                id,
                kind,
                parent,
                mut props,
            } if id != WINDOWS => {
                own_sources(output, &at, &mut props);
                let parent = if at.contains_key(&parent) {
                    twin_id(output, &parent)
                } else {
                    parent
                };
                at.insert(id.clone(), twins.len());
                twins.push(Twin {
                    id: twin_id(output, &id),
                    kind,
                    parent,
                    props,
                    later: Vec::new(),
                });
            }
            Command::Update { id, mut props } => {
                own_sources(output, &at, &mut props);
                if let Some(twin) = at.get(&id).and_then(|i| twins.get_mut(*i)) {
                    twin.later.push(props);
                }
            }
            _ => {}
        }
    }
    twins
}

/// The pictures of `props` that read a node of the room read its twin, and
/// none passes the pointer on.
fn own_sources(output: &str, made: &BTreeMap<String, usize>, props: &mut PropsUpdate) {
    props.forward = None;
    for uniform in props.uniforms.iter_mut().flat_map(BTreeMap::values_mut) {
        if let Uniform::Texture(source) = uniform
            && made.contains_key(&source.node)
        {
            source.node = twin_id(output, &source.node);
        }
    }
}

/// The commands that bring the nodes `had` of a room to `wanted`. A node
/// goes with its parent, so only the parent is removed.
fn changes(had: &[Twin], wanted: &[Twin]) -> Vec<Command> {
    let by_id = |twins: &[Twin]| -> BTreeMap<String, usize> {
        let ids = twins.iter().enumerate();
        ids.map(|(i, twin)| (twin.id.clone(), i)).collect()
    };
    let (before, after) = (by_id(had), by_id(wanted));
    let gone = |id: &str| before.contains_key(id) && !after.contains_key(id);
    let mut commands: Vec<Command> = (had.iter())
        .filter(|twin| gone(&twin.id) && !gone(&twin.parent))
        .map(|twin| Command::Remove {
            id: twin.id.clone(),
            to: None,
        })
        .collect();
    for twin in wanted {
        let was = before.get(&twin.id).and_then(|i| had.get(*i));
        let first = match was {
            Some(was) if was == twin => continue,
            Some(was) if was.props == twin.props => None,
            Some(_) => Some(update(&twin.id, twin.props.clone())),
            None => Some(panes::create(
                &twin.id,
                twin.kind,
                &twin.parent,
                twin.props.clone(),
            )),
        };
        commands.extend(first);
        commands.extend(
            twin.later
                .iter()
                .map(|props| update(&twin.id, props.clone())),
        );
    }
    commands
}

/// Whether a claim of another one of the connected `clients` overlaps the
/// screen `output`. The core keeps the nodes of a client that went for a
/// while.
fn taken(nodes: &[chora_scene::Node], clients: &BTreeSet<String>, output: &OutputInfo) -> bool {
    let [x, y] = output.position.map(f64::from);
    let [w, h] = output.size.map(f64::from);
    (clients.iter().filter(|o| *o != NAME))
        .any(|o| chora_kit::give::claims_over(nodes, o, [x, y, w, h]))
}

impl Construct {
    /// A camera rests on each screen that is not in use and that no other
    /// window manager claims; the room goes from the others. A camera of a
    /// screen that comes back stands where it stood; a new one stands a few
    /// steps back from the start and looks at the room.
    pub(crate) fn sync_rests(&mut self) -> Result<(), ClientError> {
        let Some(used) = self.output.as_ref().map(|o| o.name.clone()) else {
            return Ok(());
        };
        if self.overlay || !self.active {
            return Ok(());
        }
        let mut others = self.rt.outputs()?;
        others.retain(|o| o.is_virtual != Some(true) && o.name != used);
        if others.is_empty() && self.rests.list.is_empty() {
            return Ok(());
        }
        let had = self.rests.any();
        let others = self.free_of(others)?;
        let stays = |rest: &Rest| others.iter().any(|o| o.name == rest.output.name);
        let gone = self.rests.list.iter().filter(|rest| !stays(rest));
        for name in gone.map(|r| r.output.name.clone()).collect::<Vec<_>>() {
            self.release_held(&name)?;
        }
        for rest in std::mem::take(&mut self.rests.list) {
            if others.iter().any(|o| o.name == rest.output.name) {
                self.rests.list.push(rest);
            } else {
                self.end_rest(rest)?;
            }
        }
        let mut new = self.manager_is_on_a_screen();
        for output in others {
            let [w, h] = output.size.map(f64::from);
            if self.rests.shows(&output.name) {
                self.rest_screen_changed(&output)?;
                continue;
            }
            new = true;
            let back = Pose {
                z: -self.pane_distance() / 2.0,
                ..Pose::default()
            };
            let pose = self.rests.places.get(&output.name).copied();
            self.rests.list.push(Rest {
                lens: Lens::new(w, h),
                pose: pose.unwrap_or(back),
                output,
                flown: None,
                held: None,
                sent: Vec::new(),
            });
        }
        if new {
            let clients = self.clients.iter().filter(|name| *name != NAME);
            let names: Vec<String> = clients.cloned().collect();
            self.watch_claims(names);
        }
        if had != self.rests.any() {
            self.regrab()?;
        }
        self.draw_rests()
    }

    /// The `screens` that no other window manager has, and notes who has one.
    fn free_of(&mut self, screens: Vec<OutputInfo>) -> Result<Vec<OutputInfo>, ClientError> {
        let nodes = self.rt.conn.query("*")?;
        let claims = nodes.iter().filter(|n| n.props.claim.is_some());
        self.rests.claimants = claims.filter_map(|n| n.owner.clone()).collect();
        let (held, free) = (screens.into_iter()).partition(|o| taken(&nodes, &self.clients, o));
        self.rests.taken = held;
        Ok(free)
    }

    /// Whether the window manager of the faces still has a screen: it was
    /// there while no construct ran, and goes back to the faces.
    pub(crate) fn manager_is_on_a_screen(&self) -> bool {
        let manager = || self.rests.claimants.contains(&self.face_manager());
        self.cube.is_some() && !self.rests.taken.is_empty() && manager()
    }

    /// The screen of a resting camera is as `output` says now.
    fn rest_screen_changed(&mut self, output: &OutputInfo) -> Result<(), ClientError> {
        let known = (self.rests.list.iter_mut()).find(|r| r.output.name == output.name);
        let Some(rest) = known else {
            return Ok(());
        };
        let [w, h] = output.size.map(f64::from);
        let was = [rest.lens.w, rest.lens.h];
        rest.lens = Lens::new(w, h);
        rest.output = output.clone();
        self.fit_held(&output.name, [was, [w, h]])
    }

    /// A screen changed: the space follows its own, the resting cameras the
    /// others.
    pub(crate) fn screen_changed(&mut self, output: OutputInfo) -> Result<(), ClientError> {
        if output.is_virtual == Some(true) {
            return Ok(());
        }
        let own = self.output.as_ref();
        if own.is_none_or(|o| o.name == output.name) {
            let same = own.is_some_and(|o| o.size == output.size && o.position == output.position);
            self.output = Some(output);
            if !same {
                self.build()?;
            }
        }
        self.sync_rests()?;
        self.watch_moved_claims();
        Ok(())
    }

    /// The screens moved: a window manager that has one claims the old place
    /// until it heard of it, which may be that of another screen now.
    fn watch_moved_claims(&mut self) {
        if !self.rests.taken.is_empty() {
            let names = self.rests.claimants.iter().filter(|name| *name != NAME);
            self.watch_claims(names.cloned().collect());
        }
    }

    /// A screen went: when it was the one in use, the camera of the person
    /// moves to another one with all that it shows: to one where a camera
    /// rests, or that no look claims, before any other.
    pub(crate) fn screen_removed(&mut self, name: &str) -> Result<(), ClientError> {
        if self.output.as_ref().is_some_and(|o| o.name == name) {
            let mut others = self.rt.outputs()?;
            others.retain(|o| o.name != name && o.is_virtual != Some(true));
            let nodes = self.rt.conn.query("*")?;
            let rank =
                |o: &OutputInfo| (!self.rests.shows(&o.name), taken(&nodes, &self.clients, o));
            others.sort_by_key(rank);
            self.output = others.into_iter().next();
            if self.output.is_some() {
                self.build()?;
            }
        }
        self.sync_rests()?;
        self.watch_moved_claims();
        Ok(())
    }

    /// The rooms that an earlier construct left go, on every screen: it may
    /// have worked on another one than this one starts on.
    pub(crate) fn remove_left_rooms(&mut self) -> Result<(), ClientError> {
        let nodes = self.rt.conn.query(&format!("owner:{NAME}"))?;
        let is_room = |n: &chora_scene::Node| {
            let on_a_screen = n
                .parent
                .as_deref()
                .is_some_and(|p| p.starts_with(&overlay_id("")));
            on_a_screen && n.id.starts_with(ROOM)
        };
        let left: Vec<Command> = (nodes.into_iter().filter(is_room))
            .map(|n| removed(n.id))
            .collect();
        if left.is_empty() {
            return Ok(());
        }
        self.rt.conn.apply(left)
    }

    /// The nodes of the rooms get their shaders again with the next frame,
    /// after the watchdog of the core took them.
    pub(crate) fn rests_shaded(&mut self) {
        for twin in self.rests.list.iter_mut().flat_map(|r| &mut r.sent) {
            twin.props = PropsUpdate::default();
        }
    }

    /// The camera of a screen goes, and its place is kept.
    fn end_rest(&mut self, rest: Rest) -> Result<(), ClientError> {
        let root = twin_id(&rest.output.name, NAME);
        self.rests.places.insert(rest.output.name, rest.pose);
        if rest.sent.is_empty() {
            return Ok(());
        }
        self.rt.conn.apply(vec![removed(root)])
    }

    /// A client that connected may be a window manager with a claim on a
    /// screen where a camera rests. One that went may leave a screen free:
    /// one that held a claim, or a look, whose claim may have come unseen.
    /// Any other one costs nothing, as each `choractl` that asks one thing
    /// and goes.
    pub(crate) fn client_comes(&mut self, name: &str, comes: bool) -> Result<(), ClientError> {
        if !comes {
            self.rests.comers.remove(name);
            let look = chora_kit::give::KEYS.iter().any(|(_, look)| *look == name);
            if self.rests.claimants.remove(name) || look {
                self.sync_rests()?;
            }
            return Ok(());
        }
        if self.rests.any() {
            self.watch_claims(vec![name.into()]);
        }
        Ok(())
    }

    /// Looks for a while whether these clients claim a screen where a
    /// camera rests.
    fn watch_claims(&mut self, names: Vec<String>) {
        let now = Instant::now();
        let ends = names.into_iter().map(|name| (name, now + COMES));
        self.rests.comers.extend(ends);
        self.rests.looks = (!self.rests.comers.is_empty()).then_some(now);
    }

    /// Looks whether one of the watched clients claims a screen by now, or
    /// gave one back, as the `xp` of a cube that was on the screens while no
    /// construct ran.
    pub(crate) fn watch_comers(&mut self) -> Result<(), ClientError> {
        let now = Instant::now();
        if self.rests.looks.is_none_or(|at| at > now) {
            return Ok(());
        }
        let mut nodes = Vec::new();
        let claimants = (self.rests.claimants.iter()).filter(|_| !self.rests.taken.is_empty());
        for name in claimants
            .chain(self.rests.comers.keys())
            .collect::<BTreeSet<_>>()
        {
            nodes.extend(self.rt.conn.query(&format!("owner:{name}"))?);
        }
        let claimed = |rest: &Rest| taken(&nodes, &self.clients, &rest.output);
        let given_back = |o: &OutputInfo| !taken(&nodes, &self.clients, o);
        if self.rests.list.iter().any(claimed) || self.rests.taken.iter().any(given_back) {
            self.sync_rests()?;
            if !self.manager_is_on_a_screen() {
                let claimants = &self.rests.claimants;
                self.rests
                    .comers
                    .retain(|name, _| !claimants.contains(name));
            }
        }
        self.rests.comers.retain(|_, end| *end > now);
        let screens = self.rests.any() || !self.rests.taken.is_empty();
        self.rests.looks = (screens && !self.rests.comers.is_empty()).then(|| now + LOOKS);
        Ok(())
    }

    /// Sends what changed in the rooms of the resting cameras. A new room
    /// goes under what its screen shows, such as the space that leaves it or
    /// a window that burns there. A refusal drops the room, and the next
    /// frame makes it anew.
    pub(crate) fn draw_rests(&mut self) -> Result<(), ClientError> {
        for i in 0..self.rests.list.len() {
            self.follow_held(i)?;
            let wanted = self.rest_twins(i);
            let Some(rest) = self.rests.list.get_mut(i) else {
                continue;
            };
            let mut commands = changes(&rest.sent, &wanted);
            if commands.is_empty() {
                continue;
            }
            let had = !std::mem::replace(&mut rest.sent, wanted).is_empty();
            let root = twin_id(&rest.output.name, NAME);
            if !had {
                commands.push(Command::Move {
                    id: root.clone(),
                    parent: None,
                    index: Some(0),
                });
            }
            let Some(err) = self.rt.conn.try_apply(commands)? else {
                continue;
            };
            crate::log::log_warn!("chora-construct: {root}: {err}");
            let name = self.rests.list.get_mut(i).map(|rest| {
                rest.sent.clear();
                rest.output.name.clone()
            });
            if had {
                self.release_held(&name.unwrap_or_default())?;
                self.rt.conn.apply(vec![removed(root)])?;
            }
        }
        Ok(())
    }

    /// The nodes of the room of the resting camera `i` now.
    fn rest_twins(&mut self, i: usize) -> Vec<Twin> {
        let Some(rest) = self.rests.list.get(i) else {
            return Vec::new();
        };
        let output = rest.output.clone();
        let floor = rest.window().is_none();
        let inside = rest.flown.is_some();
        let focus = self.sent.as_ref().and_then(|look| look.focus.clone());
        let used = (self.lens, self.pose, self.sent.take());
        let overview = self.overview.take();
        (self.lens, self.pose) = (rest.lens, rest.pose);
        let look = self.pane_look(focus);
        self.sent = Some(look.clone());
        let mut commands = self.rest_commands(&output, &look);
        if !inside {
            commands.extend(self.rest_names());
        }
        let props = PropsUpdate {
            visible: Some(floor),
            ..PropsUpdate::default()
        };
        commands.push(update(LOOK, props));
        (self.lens, self.pose, self.sent) = used;
        self.overview = overview;
        twins(&output.name, commands)
    }

    /// The commands that make the whole room for the camera that is set
    /// now, as on a new screen.
    fn rest_commands(&self, output: &OutputInfo, look: &PaneLook) -> Vec<Command> {
        let mut commands = panes::space_nodes(&self.fog_shader, &overlay_id(&output.name));
        commands.extend(self.sized(output));
        commands.extend(self.space_frame(&self.near_panes()));
        commands.push(self.posed());
        commands.push(crate::shaders::mirrors(!self.glass.plain));
        commands.extend(self.rest_cylinders());
        commands.extend(self.cube_picture(look));
        for pane in self.panes.iter().filter(|p| !self.vanished_at(p)) {
            commands.extend(self.pane_picture(pane));
        }
        commands
    }

    /// A pane as a picture of its source, where the pane shows now; none
    /// from behind.
    fn pane_picture(&self, pane: &Pane) -> Vec<Command> {
        let (size, world) = self.drawn(pane);
        let (at, yaw) = space::stands_at(&world, size);
        if space::shows_back([self.pose.x, self.pose.z], at, yaw) {
            return Vec::new();
        }
        let picture = Pane {
            at,
            yaw,
            size,
            ..picture_of(pane)
        };
        let mut commands = self.pane_nodes(&picture);
        commands.push(update(
            &picture.node(),
            PropsUpdate {
                transform: Some(Transform::from_matrix(world)),
                ..PropsUpdate::default()
            },
        ));
        commands
    }

    /// The cards of the cylinders: those that show their front, with the
    /// word on the free ones.
    fn rest_cylinders(&self) -> Vec<Command> {
        let eye = [self.pose.x, self.pose.z];
        let mut commands = Vec::new();
        for cylinder in &self.cylinders {
            commands.extend(self.cylinder_nodes(cylinder));
            commands.extend(cylinder.shown_from(eye));
        }
        commands
    }
}

/// A pane that shows its source as a picture, whatever it holds.
pub(crate) fn picture_of(pane: &Pane) -> Pane {
    let content = match &pane.content {
        Content::Note { .. } => Content::Window { command: None },
        other => other.clone(),
    };
    Pane {
        content,
        attached: false,
        ..pane.clone()
    }
}

fn removed(id: String) -> Command {
    Command::Remove { id, to: None }
}

#[cfg(test)]
#[path = "rest_tests.rs"]
pub(crate) mod tests;
