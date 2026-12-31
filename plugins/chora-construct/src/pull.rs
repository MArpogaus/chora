//! The pull-out (E3): a window that another window manager gives with
//! its drag, as `chora-xp` does when a title bar leaves a face of the
//! cube, becomes a pane under the pointer and goes on with the drag and
//! with the wobble, now with a depth. A pane that a drag drops over a
//! resting face of the cube goes back: its window goes to the window
//! manager whose claim holds the drop point on the output of that face,
//! which puts it there. So a
//! move from face to face stays inside that manager for the user.

use std::time::{Duration, Instant};

use super::{
    BTN_LEFT, ClientError, Construct, Event, FLY_MS, LIFT_MS, Lift, Moving, NAME, PressState, cube,
    float, give, space, space::Pose,
};
use chora_kit::effects::Target;
use chora_scene::{
    Command, GivenGrab, OutputInfo, PropsUpdate,
    ipc::{MethodCall, Query},
};

use serde_json::{Value, json};

/// How long the window manager of a face may take to place a window.
pub(crate) const PLACE_WAIT: Duration = Duration::from_secs(2);

/// How often a put that waits looks whether the face manager of a cube
/// that the give key opened can place the window (co-79 r7), and how long
/// it waits at most.
const PUT_POLL: Duration = Duration::from_millis(150);
const PUT_LIMIT: Duration = Duration::from_secs(20);

/// The room above a window dropped onto a face for the title bar that
/// its face manager draws, in pixels of the face (co-80a).
pub(crate) const TITLE_ROOM: f64 = 32.0;

/// The room left of a window of xp in the frame that xp draws around it: the shadow and the
/// border, in pixels of the face (the decoration of the face manager: shadow 10 + border 4).
const FRAME_LEFT: f64 = 14.0;

/// The room above a window of xp in that frame: the shadow and the title bar (SHADOW 10 + TITLE 25).
const FRAME_TOP: f64 = 35.0;

/// The room at the bottom of a face for the taskbar of its face manager,
/// which a window dropped there never goes under (co-80a).
pub(crate) const BAR_ROOM: f64 = 40.0;

/// The way back of a window that the person just moved (co-80b): the
/// key that puts it back where it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Back {
    /// It went from a pane into a face: the pull key puts it back into a
    /// pane.
    Pull,
    /// It came out of a face into a pane: the give key of the face
    /// manager puts it back into the face.
    Put,
}

/// Where a window of `size` dropped at `point` of a face of `face` goes
/// (co-80a): the middle of its title bar at the drop point, moved in only
/// as far as it takes for the whole window, its title bar
/// (`TITLE_ROOM`) and the taskbar of the face (`BAR_ROOM`) to fit, so the
/// window lands whole on the face where the hand let it go. A window
/// larger than the face keeps its top left on the face.
pub(crate) fn whole_on_face(point: [f64; 2], size: [f64; 2], face: [f64; 2]) -> [i32; 2] {
    let [w, h] = size;
    let x = point[0].min(face[0] - w / 2.0).max(w / 2.0);
    let low = face[1] - BAR_ROOM - h - TITLE_ROOM / 2.0;
    let y = point[1].min(low).max(TITLE_ROOM / 2.0);
    point_on_face([x, y])
}

/// A point of a face, in whole pixels.
#[allow(clippy::cast_possible_truncation, reason = "a point of an output")]
pub(crate) fn point_on_face([x, y]: [f64; 2]) -> [i32; 2] {
    [x.round() as i32, y.round() as i32]
}

/// The share of the depth of the front face at which a pulled pane
/// comes, toward the eye.
const PULL: f64 = 0.9;

/// The ids of the faces of the cube start with this.
const FACE: &str = "construct-cube-face-";

/// The face of the cube that shows at a point of a screen, among the
/// nodes of a query: its virtual output, and the point in the logical
/// pixels of that output. A pane that is dragged covers the face under
/// the pointer, so the core cannot name the face; the box of the face on
/// the screen maps to its output. A face counts while it forwards, so
/// not during a turn.
pub(crate) fn face_under(
    nodes: &[Value],
    screen: &str,
    at: [f64; 2],
    rests: bool,
) -> Option<(String, [f64; 2])> {
    let number = |value: &Value, i: usize| value.get(i).and_then(Value::as_f64);
    nodes.iter().find_map(|node| {
        let live = node["visible"] == true && (node["forward"] == true || rests);
        let face = node["id"].as_str()?.starts_with(FACE) && live;
        let area = node["rects"].get(screen).filter(|_| face)?;
        let [x, y, w, h] = [0, 1, 2, 3].map(|i| number(area, i));
        let (x, y, w, h) = (x?, y?, w?, h?);
        let inside = (x..x + w).contains(&at[0]) && (y..y + h).contains(&at[1]);
        let size = [number(&node["size"], 0)?, number(&node["size"], 1)?];
        let output = node["uniforms"]["win"]["output"].as_str()?;
        (inside && w > 0.0 && h > 0.0).then(|| {
            let point = [(at[0] - x) / w * size[0], (at[1] - y) / h * size[1]];
            (output.to_owned(), point)
        })
    })
}

/// The centre and the yaw of a pane.
type Seat = ([f64; 2], f64);

/// Whether an output is a face of the cube: a virtual output that the
/// construct added. The release of a drag over a face names that output
/// and the point in it, since a face forwards the pointer (D69).
pub(crate) fn is_a_face(outputs: &[OutputInfo], output: &str) -> bool {
    let own = |o: &&OutputInfo| o.is_virtual == Some(true) && o.owner.as_deref() == Some(NAME);
    outputs.iter().filter(own).any(|o| o.name == output)
}

/// What an event does to the drag of a window pulled from a floating
/// plane, whose press stays on the plane: the event names the plane or a
/// face.
#[derive(Debug, PartialEq)]
enum PullStep {
    Move([f64; 2]),
    Drop([f64; 2]),
    /// Injected input that is not the hand of the person ends the drag in
    /// the space, and gives the window to no one.
    End,
}

fn pull_step(event: &Event, accepts_injected: bool) -> Option<PullStep> {
    let (node, position, injected, released) = match event {
        Event::PointerMoved {
            node,
            position,
            injected,
            ..
        } => (node, *position, *injected, false),
        Event::PointerReleased {
            node,
            button,
            position,
            injected,
            ..
        } if *button == BTN_LEFT => (node, *position, *injected, true),
        _ => return None,
    };
    if node == super::LOOK {
        return None;
    }
    Some(match (injected && !accepts_injected, released) {
        (true, _) => PullStep::End,
        (false, false) => PullStep::Move(position),
        (false, true) => PullStep::Drop(position),
    })
}

/// The depth of a pulled pane for the front face at `face`, by a lens of
/// `focal`: a little in front of the face, else at 1:1; never nearer than
/// a quarter of the focal length, and never a depth that is no number.
fn pull_depth(face: Option<f64>, focal: f64) -> f64 {
    let d = face.map_or(focal, |d| d * PULL);
    if d.is_finite() {
        d.max(focal * 0.25)
    } else {
        focal
    }
}

/// The ids of the title bars of the windows of xp start with this.
const TITLE: &str = "xp-title-";

/// The share of a face, each way, that a window without a size of its own
/// takes at most when it is dropped there.
const ON_FACE: f64 = 0.6;

/// The props between `from` at 0 and `to` at 1: the transform and the size.
fn blend(from: &PropsUpdate, to: &PropsUpdate, e: f64) -> PropsUpdate {
    let transform = match (&from.transform, &to.transform) {
        (Some(a), Some(b)) => Some(a.lerp(b, e)),
        (_, b) => *b,
    };
    let size = match (from.size, to.size) {
        (Some(a), Some(b)) => Some([a[0] + (b[0] - a[0]) * e, a[1] + (b[1] - a[1]) * e]),
        (_, b) => b,
    };
    PropsUpdate {
        transform,
        size,
        ..PropsUpdate::default()
    }
}

impl Construct {
    /// The hint of a title drag that cannot leave its face: in use mode
    /// on a single screen the press on a title bar shows the path that
    /// works today, the helper, until the button goes up. With a second
    /// output the designed drag works, and stood back a drag turns the
    /// cube, so no hint shows there.
    ///
    pub(crate) fn title_hint(&mut self, event: &Event) -> Result<(), ClientError> {
        let held = match event {
            Event::PointerPressed { node, button, .. } // injected: a hint draws, nothing acts
                if *button == BTN_LEFT && node.starts_with(TITLE) =>
            {
                true
            }
            Event::PointerReleased { node, button, .. } // injected: a hint goes, nothing acts
                if *button == BTN_LEFT && node.starts_with(TITLE) =>
            {
                false
            }
            _ => return Ok(()),
        };
        let show = held && self.cube_in_use() && self.on_one_screen()?;
        if show == self.pull_hint {
            return Ok(());
        }
        self.pull_hint = show;
        self.draw_hints()
    }

    /// Whether the session has one real output, so that no drag can
    /// leave a face over a screen edge onto another.
    fn on_one_screen(&mut self) -> Result<bool, ClientError> {
        let outputs = self.rt.all_outputs()?;
        Ok(outputs
            .iter()
            .filter(|o| o.is_virtual != Some(true))
            .count()
            == 1)
    }

    /// Takes the press of `move` that comes with a window and its drag,
    /// and the release of a moved pane that the space would not take: a
    /// drop over a face of the cube, and a release while the camera is in
    /// a window or on its way into one, which must still end the drag. A
    /// press of `move` without a drag, of a window that draws its own
    /// title bar, moves no pane while the camera is in a window. Any
    /// other event goes back to the caller.
    ///
    pub(crate) fn pulled(&mut self, event: Event) -> Result<Option<Event>, ClientError> {
        let released = match &event {
            Event::InputButton {
                state: PressState::Released,
                position,
                output,
                local,
                .. // injected: Construct::event drops an injected pointer event first
            } => Some((output.clone(), *local, self.local(*position))),
            _ => None,
        };
        if let Some((output, point, at)) = released {
            if self.drop_on_a_face(&output, point)? {
                return Ok(None);
            }
            if self.moving.is_some() && self.inside().is_some() {
                return self.release(at, None).map(|()| None);
            }
        }
        match event {
            Event::InputButton {
                binding,
                state: PressState::Pressed,
                position,
                surface: Some(surface),
                grab: Some(grab),
                .. // injected: Construct::event drops an injected pointer event first
            } if binding == give::MOVE => {
                let at = self.local(position);
                self.take_pulled(&surface, at, &grab).map(|()| None)
            }
            Event::InputButton {
                binding,
                state: PressState::Pressed,
                grab: None,
                .. // injected: Construct::event drops an injected pointer event first
            } if binding == give::MOVE && self.inside().is_some() => Ok(None),
            event => Ok(Some(event)),
        }
    }

    /// The drop of a moved pane of an own window over a resting face of
    /// the cube: the release names the output of the face and the point
    /// in it, or, under the dragged pane, the screen and the point there.
    /// The front face counts first, as the box of a face on the screen
    /// holds its whole quad only face on.
    /// The window goes to the window manager whose claim holds that point
    /// of the output of the face, as a drop on a screen does (D55), and
    /// that manager is asked to put it at the drop point, once the pane
    /// has gone from the hand to that place ([`Self::land_on`]): the window
    /// shows in every frame. Returns whether
    /// the window goes; else the drop of the space takes the pane.
    pub(crate) fn drop_on_a_face(
        &mut self,
        output: &str,
        point: [f64; 2],
    ) -> Result<bool, ClientError> {
        let dragged = self.moving.as_ref().and_then(|moving| {
            let pane = self.panes.iter().find(|p| p.name == moving.name)?;
            let window = pane.window().filter(|_| pane.attached)?;
            Some((window.to_owned(), pane.size))
        });
        let Some((surface, size)) = dragged else {
            return Ok(false);
        };
        let outputs = self.rt.outputs()?;
        let face = if is_a_face(&outputs, output) {
            Some((output.to_owned(), point))
        } else {
            let shaders = Query {
                selector: format!("owner:{NAME} kind:shader"),
                filter: None,
            };
            let mut nodes: Vec<Value> = self.rt.conn.call("scene.query", shaders)?;
            let front = self.cube.as_ref().map(cube::Host::front_output);
            nodes
                .sort_by_key(|node| node["uniforms"]["win"]["output"].as_str() != front.as_deref());
            let rests = self.cube.as_ref().is_some_and(cube::Host::rests);
            face_under(&nodes, output, point, rests)
        };
        let Some((output, point)) = face else {
            return Ok(false);
        };
        let Some(corner) = outputs.iter().find(|o| o.name == output) else {
            return Ok(false);
        };
        let [x, y] = corner.position.map(f64::from);
        let holder = (self.rt.conn).claimant_at([x + point[0], y + point[1]]);
        let Some(to) = holder.map_err(ClientError::Rpc)? else {
            return Ok(false);
        };
        let Some(moving) = self.moving.take() else {
            return Ok(false);
        };
        self.effects.release(&moving.name);
        let late = crate::stand::LateDrop::new(
            (&surface, &to, &output),
            (point, size, corner.size.map(f64::from)),
            ((moving.at, moving.yaw), self.stands_back()),
            PUT_LIMIT,
        );
        self.land_on(&late)?;
        if let Some(host) = self.cube.as_mut() {
            host.drops_later.push(late);
        }
        self.drops_when_ready()?;
        Ok(true)
    }

    /// The cube stands back, or is on its way there.
    fn stands_back(&self) -> bool {
        (self.cube.as_ref()).is_some_and(|c| c.view().mode() == crate::view::Mode::Navigate)
    }

    /// The pane of a dropped window goes over `LIFT_MS` from the hand to
    /// the place that the window gets on its face, the way of a pull out
    /// ([`Self::lift_out`]) backwards, and stays there until the window
    /// went. A face that moves takes the pane along ([`Self::lift_at`]).
    /// A window of the construct fills its pane no more: it is asked for
    /// the size that it lands with in the transaction that gives the pane
    /// that size, so that the core shows both in one frame.
    fn land_on(&mut self, late: &crate::stand::LateDrop) -> Result<(), ClientError> {
        let of_drop = |p: &crate::Pane| p.window() == Some(&late.surface);
        let Some(i) = self.panes.iter().position(of_drop) else {
            return Ok(());
        };
        let start = chora_kit::clock::now();
        let name = self.panes[i].name.clone();
        self.stand_up(&name);
        let on_the_way = (self.lifts.get(&name)).map(|lift| self.lift_at(&name, lift, start));
        let mut from = on_the_way.unwrap_or_else(|| self.placed_with(&self.panes[i], false));
        let mut commands = Vec::new();
        if self.panes[i].attached {
            let size = self.landing_size(&self.panes[i], late.face);
            self.panes[i].size = size;
            commands.push(crate::panes::sized(&late.surface, size, Vec::new()));
        }
        let Some((_, (at, yaw), to)) = self.on_its_face(late) else {
            return Ok(());
        };
        (self.panes[i].at, self.panes[i].yaw) = (at, yaw);
        refit(&mut from, &to);
        commands.extend(from.clone());
        let path = lift_steps(&from, &to);
        let lands = true;
        self.lifts.insert(name, Lift { start, path, lands });
        self.rt.conn.apply(commands)?;
        self.frame()
    }

    /// The size that the window of `pane` lands with on a face of the size
    /// `face`: the one it had before it filled its pane, else the one of
    /// the pane within `ON_FACE` of the face, so that the face shows.
    fn landing_size(&self, pane: &crate::Pane, face: [f64; 2]) -> [f64; 2] {
        let own = pane.window().and_then(|w| self.own_sizes.get(w));
        own.copied().unwrap_or_else(|| {
            let share = |axis: usize| face[axis] * ON_FACE / pane.size[axis].max(1.0);
            let scale = share(0).min(share(1)).min(1.0);
            pane.size.map(|side| (side * scale).round())
        })
    }

    /// The pane `i` as it shows now on its way to its face, if it lands.
    pub(crate) fn lands_now(&self, i: usize) -> Option<Vec<Command>> {
        let name = &self.panes[i].name;
        let lift = self.lifts.get(name).filter(|lift| lift.lands)?;
        Some(self.lift_at(name, lift, chora_kit::clock::now()))
    }

    /// A window that lands has the size of its own again, which no pane
    /// asks of it any more, and shows it now: the pane `i` keeps the frame
    /// of `shows`, where it was on the way, and goes on from there to the
    /// place of the new size, so that it lands as the window that the face
    /// shows.
    pub(crate) fn refit_landing(&mut self, i: usize, mut shows: Vec<Command>) -> Vec<Command> {
        let name = self.panes[i].name.clone();
        let start = chora_kit::clock::now();
        let to = self.landing_of(&name).unwrap_or_default();
        refit(&mut shows, &to);
        let path = lift_steps(&shows, &to);
        let lands = true;
        self.lifts.insert(name, Lift { start, path, lands });
        shows
    }

    /// Where the window of a drop goes on its face as that stands now: the
    /// pane, its centre and yaw there, and the commands that place it.
    fn on_its_face(&self, late: &crate::stand::LateDrop) -> Option<(usize, Seat, Vec<Command>)> {
        let i = (self.panes.iter()).position(|p| p.window() == Some(&late.surface))?;
        let host = self.cube.as_ref()?;
        let face = host.outputs().iter().position(|o| *o == late.output)?;
        let size = self.panes[i].size;
        let half = size.map(|side| side / 2.0);
        let title = whole_on_face(late.point, size, late.face).map(f64::from);
        let top = title[1] + crate::stand::MIDDLE_ABOVE_CLIENT;
        let place = host.landing_place(face, [title[0] - half[0], top]);
        let middle = |r: usize| place[r] * half[0] + place[4 + r] * half[1] + place[12 + r];
        let mut pane = self.panes[i].clone();
        pane.at = [middle(0), middle(2)];
        pane.yaw = (-place[2]).atan2(place[0]);
        let mut to = self.placed_with(&pane, false);
        self.raise(&mut to, i, middle(1));
        for command in &mut to {
            if let Command::Update { id, props } = command
                && *id == pane.node()
            {
                props.transform = Some(chora_scene::Transform::from_matrix(place));
            }
        }
        Some((i, (pane.at, pane.yaw), to))
    }

    /// Where the pane `name` that lands goes now, while its drop waits.
    fn landing_of(&self, name: &str) -> Option<Vec<Command>> {
        let pane = self.panes.iter().find(|p| p.name == name)?;
        let drops = &self.cube.as_ref()?.drops_later;
        let late = drops.iter().find(|d| pane.window() == Some(&d.surface))?;
        self.on_its_face(late).map(|(.., to)| to)
    }

    /// Whether the pane of a dropped window lies on its face: its way is
    /// over.
    fn has_landed(&self, surface: &str) -> bool {
        let pane = self.panes.iter().find(|p| p.window() == Some(surface));
        let lift = pane.and_then(|p| self.lifts.get(&p.name));
        lift.is_none_or(|lift| lift.until() <= chora_kit::clock::now())
    }

    /// The drops that wait (`drop_on_a_face`, rcrr11-1): a face manager
    /// that just started lists `window.move` before it adopts windows and
    /// answers no call until then, so the drop waits like the put of the
    /// give key (`put_when_ready`): once the manager lists `window.move`
    /// and answered a question that a thread asked, and the pane lies on
    /// the face, it gets the window and puts it at the drop point, and the
    /// keyboard goes where a drop sends it (`given_from_a_pane`). A wait
    /// that runs out is told, and the pane goes back. A pane that a hand
    /// took again, or whose window closed, lands no more.
    pub(crate) fn drops_when_ready(&mut self) -> Result<(), ClientError> {
        let waiting = match self.cube.as_mut() {
            Some(host) if !host.drops_later.is_empty() => std::mem::take(&mut host.drops_later),
            _ => return Ok(()),
        };
        let now = std::time::Instant::now();
        let mut kept = Vec::new();
        for mut late in waiting {
            let Some(name) = self.lands_still(&late.surface) else {
                continue;
            };
            if late.wait.at > now {
                kept.push(late);
                continue;
            }
            late.ready = late.ready
                || (self.exports_move(&late.to)
                    && late.wait.answered(self.socket.as_deref(), &late.to));
            if !late.ready && late.wait.until <= now {
                let why = format!("it did not answer within {} s", PUT_LIMIT.as_secs());
                self.snap_back(&name, &late, &why)?;
                continue;
            }
            if !late.ready || !self.has_landed(&late.surface) {
                late.wait.at = now + if late.ready { crate::FRAME } else { PUT_POLL };
                kept.push(late);
                continue;
            }
            let size = (self.pane_named(&name)).map_or(late.pane, |i| self.panes[i].size);
            if let Err(err) = self.give(&late.surface, &late.to) {
                self.snap_back(&name, &late, &err.to_string())?;
                continue;
            }
            self.lifts.remove(&name);
            self.landed(&late, size)?;
        }
        if let Some(host) = self.cube.as_mut() {
            host.drops_later.extend(kept);
        }
        Ok(())
    }

    /// The cube closes: each drop that waits ends without its face, and the
    /// pane goes back to where the drag took it.
    pub(crate) fn end_drops(&mut self) -> Result<(), ClientError> {
        let language = chora_kit::words::Language::of_session();
        let why = crate::names::Unput::Closed.words(language);
        let waiting = (self.cube.as_mut()).map(|host| std::mem::take(&mut host.drops_later));
        for late in waiting.unwrap_or_default() {
            if let Some(name) = self.lands_still(&late.surface) {
                self.snap_back(&name, &late, why)?;
            }
        }
        Ok(())
    }

    /// The name of the pane of a window that lands, unless a hand took it
    /// again or it is no pane any more.
    fn lands_still(&mut self, surface: &str) -> Option<String> {
        let pane = self.panes.iter().find(|p| p.window() == Some(surface))?;
        let name = pane.name.clone();
        if self.moving.as_ref().is_some_and(|m| m.name == name) {
            self.lifts.remove(&name);
            return None;
        }
        Some(name)
    }

    /// The window of a drop is one of the face manager, where its pane
    /// landed: that manager places it there, and the keyboard goes where a
    /// drop sends it. A person who stepped in meanwhile has it with the
    /// keyboard too.
    fn landed(&mut self, late: &crate::stand::LateDrop, size: [f64; 2]) -> Result<(), ClientError> {
        let at = whole_on_face(late.point, size, late.face);
        let placed = self.place_on(&late.surface, &late.to, &late.output, Some(at));
        let stepped_in = late.stood_back && !self.stands_back();
        let ahead = self.cube.as_ref().map(cube::Host::front_output) == Some(late.output.clone());
        let takes_keys = placed.is_ok() && stepped_in && ahead;
        self.given_from_a_pane(
            &late.surface,
            &late.to,
            &late.output,
            placed.err().as_deref(),
        )?;
        if takes_keys {
            self.activate_in_face(&late.surface);
        }
        Ok(())
    }

    /// A drop over a face whose manager did not take the window, for
    /// `reason` (co-80a): the pane goes back to where the drag took it,
    /// so the window is never left loose in front of the cube, and the
    /// refusal is told.
    fn snap_back(
        &mut self,
        name: &str,
        late: &crate::stand::LateDrop,
        reason: &str,
    ) -> Result<(), ClientError> {
        crate::log::log_warn!("chora-construct: {} stays a pane: {reason}", late.surface);
        if let Ok(i) = self.pane_named(name) {
            if self.panes[i].attached {
                let filled = self.asks_to_fill(&late.surface, late.pane);
                let mut shows = self.lands_now(i).unwrap_or_default();
                self.panes[i].size = late.pane;
                refit(&mut shows, &self.placed_with(&self.panes[i], false));
                self.lifts.remove(name);
                let filled = [vec![filled], shows.clone()].concat();
                self.rt.conn.apply(filled)?;
                self.glide_pane(i, late.home, shows)?;
            } else {
                self.glide_pane(i, late.home, Vec::new())?;
            }
        }
        let language = chora_kit::words::Language::of_session();
        self.tell(&crate::input::refusal(language, &late.to, reason));
        self.frame()
    }

    /// Asks the window manager `to`, which got `surface`, to put it on
    /// `output`, with the middle of its title bar at `at`, else at the
    /// same place there. When it cannot, the window stays where that
    /// manager put it, the construct logs why, and the answer is the
    /// reason.
    pub(crate) fn place_on(
        &mut self,
        surface: &str,
        to: &str,
        output: &str,
        at: Option<[i32; 2]>,
    ) -> Result<(), String> {
        let place = MethodCall {
            client: to.to_owned(),
            method: "window.move".into(),
            params: json!({"surface": surface, "output": output, "at": at}),
        };
        let placed: Result<Value, _> =
            (self.rt.conn).call_within("methods.call", place, PLACE_WAIT);
        if placed.is_ok() {
            self.keep_stand(surface, output, at);
        }
        placed.map(drop).map_err(|err| {
            crate::log::log_warn!(
                "chora-construct: {surface} is a window of {to}, not on {output}: {err}"
            );
            err.to_string()
        })
    }

    /// Where the keyboard goes once the window of a pane went to the face
    /// manager `to`, by a drop or the give key (rcr5-1, rcr5-2): a window
    /// that `to` could not place on `output`, for the reason `unplaced`,
    /// is told. Stood back, a window
    /// placed on the face at the front gets the keyboard there as the
    /// person steps in (co-79); on another face, or not placed, the cube
    /// stays stood back and the construct keeps the keyboard, so no key
    /// goes into a window on a face that the person does not see, and the
    /// step in gives it none. Stepped in, the keyboard stays where it is.
    fn given_from_a_pane(
        &mut self,
        surface: &str,
        to: &str,
        output: &str,
        unplaced: Option<&str>,
    ) -> Result<(), ClientError> {
        self.moved_by_hand(surface, Back::Pull);
        if let Some(err) = unplaced {
            let language = chora_kit::words::Language::of_session();
            let reason = crate::names::reason(err, language);
            self.tell(&crate::names::not_placed(language, to, &reason));
        }
        let Some(host) = self.cube.as_mut() else {
            return Ok(());
        };
        if host.view().mode() != crate::view::Mode::Navigate {
            return Ok(());
        }
        if unplaced.is_none() && host.front_output() == output {
            host.note_focus(Some(surface.to_owned()));
            return self.mode_act(crate::view::Act::StepIn, crate::modes::By::Person);
        }
        host.forget_focus(surface);
        self.walk_keys = true;
        self.rt.conn.apply(crate::modes::the_keyboard_to_the_look())
    }

    /// The give key of the face manager, stood back with the window of a
    /// pane (co-79): the window goes to the face at the front, the
    /// person steps into that face, and the window has the keyboard
    /// there. A refusal is a notice, and the pane stays; a window that
    /// the face manager could not place is told, and the cube stays
    /// stood back with the keyboard (rcr5-1). The step back is held before
    /// the window goes: pressed as it lands, it follows the step in.
    pub(crate) fn put_in_face(&mut self, surface: &str, to: &str) -> Result<(), ClientError> {
        let Some(output) = self.cube.as_ref().map(cube::Host::front_output) else {
            return Ok(());
        };
        self.hold_step_back();
        if let Err(err) = self.give(surface, to) {
            crate::log::log_warn!("chora-construct: {surface} stays a pane: {err}");
            let language = chora_kit::words::Language::of_session();
            let words = crate::input::refusal(language, to, &err.to_string());
            self.tell(&words);
            return Ok(());
        }
        let way = (self.way_back.take())
            .filter(|way| way.surface == surface && way.output == output)
            .map(|way| way.at);
        let placed = self.place_on(surface, to, &output, way);
        self.given_from_a_pane(surface, to, &output, placed.err().as_deref())
    }

    /// The window of a pane that the give key handed to the face manager
    /// `to`, which runs: it goes back to the point it was pulled out of
    /// (co-drop r1), while that face is at the front.
    pub(crate) fn placed_back(&mut self, surface: &str, to: &str) {
        let ahead = self.cube.as_ref().map(cube::Host::front_output);
        let way = (self.way_back.take())
            .filter(|way| way.surface == surface && Some(&way.output) == ahead.as_ref());
        if let Some(way) = way {
            let _ = self.place_on(surface, to, &way.output, Some(way.at));
        }
    }

    /// The top left and the size of the window `surface` on `output`, as
    /// the scene shows it.
    fn shown_on(&mut self, surface: &str, output: &str) -> Option<[f64; 4]> {
        let query = Query {
            selector: format!("id:{surface}"),
            filter: None,
        };
        let nodes: Vec<Value> = self.rt.conn.call("scene.query", query).ok()?;
        let rect = nodes.first()?["rects"][output].as_array()?;
        let at = |i: usize| rect.get(i).and_then(Value::as_f64);
        Some([at(0)?, at(1)?, at(2)?, at(3)?])
    }

    /// Keeps where the window `surface` went on `output`: the point `at`
    /// that `window.move` asked for, with where it showed then.
    fn keep_stand(&mut self, surface: &str, output: &str, at: Option<[i32; 2]>) {
        let Some(at) = at else {
            self.stands.forget(surface);
            return;
        };
        let seen = self.shown_on(surface, output).map(|[x, y, ..]| [x, y]);
        self.stands.keep(crate::stand::Stand {
            surface: surface.to_owned(),
            output: output.to_owned(),
            at,
            seen,
        });
    }

    /// The window `surface` is about to leave the face at the front for a
    /// pane (the pull key, a drag out): the point that puts it back where
    /// it stands now, or, once it left, where the construct put it last
    /// (co-drop r1: a put back returns to the place, not to where the face
    /// manager puts a new window).
    pub(crate) fn mark_the_way_back(&mut self, node: Option<&chora_scene::Node>, to: &str) {
        let Some(node) = node.filter(|n| to == NAME && n.owner.as_deref() != Some(to)) else {
            return;
        };
        self.way_of(&node.id, true);
    }

    /// The way back of `surface` (`mark_the_way_back`): `shown` when the
    /// window still shows on the face.
    pub(crate) fn way_of(&mut self, surface: &str, shown: bool) {
        let Some(output) = self.cube.as_ref().map(cube::Host::front_output) else {
            return;
        };
        let now = if shown {
            self.shown_on(surface, &output)
        } else {
            None
        };
        let at = crate::stand::way_back(self.stands.of(surface, &output), now).map(point_on_face);
        self.way_back = at.map(|at| crate::stand::Way {
            surface: surface.to_owned(),
            output,
            at,
        });
    }

    /// The give key of the face manager with the window of a pane
    /// (`pane_to_face`, co-79 r7): one key from every pane into a
    /// face. In the pane the camera steps out first (`step_out`); with no
    /// cube open the key opens one, stood back (`cube_key`), and the
    /// window goes to the face at the front as soon as the face manager
    /// can place it, also stood back with every face up, where it answers
    /// at once. A second key while that put waits keeps it (r8).
    pub(crate) fn put_pane(&mut self, surface: &str) -> Result<(), ClientError> {
        if self.put_waiting().as_deref() == Some(surface) {
            return Ok(());
        }
        if self.in_pane() {
            self.step_out()?;
        }
        if self.cube.is_none() {
            self.cube_key();
        }
        let Some(host) = self.cube.as_mut() else {
            return Ok(());
        };
        host.note_focus(Some(surface.to_owned()));
        let now = std::time::Instant::now();
        host.put_later = Some(crate::put::Put::new(surface, now, PUT_LIMIT));
        crate::log::log_info!("chora-construct: {surface} goes into the face at the front");
        self.put_when_ready()
    }

    /// The put that waits (`put_pane`): once every face is up, the face
    /// manager exports `window.move` and it answered a question that a
    /// thread asked (`put::Put::answered`, r8: the frame loop never waits
    /// on it), the window goes into the face at the front, and the person
    /// steps in (`put_in_face`). It ends unput, told (`unput`, r8), when
    /// the person moved on (stepped into a face, flew into a pane, another
    /// window noted at the cube), the window is no pane's any more, the
    /// face at the front failed or the wait is over.
    pub(crate) fn put_when_ready(&mut self) -> Result<(), ClientError> {
        let now = std::time::Instant::now();
        let Some(mut put) = (self.cube.as_mut()).and_then(|host| host.put_later.take()) else {
            return Ok(());
        };
        if put.at > now {
            self.keep_put(put);
            return Ok(());
        }
        if let Some(told) = self.unput(&put.surface, put.until <= now) {
            crate::log::log_info!("chora-construct: {} stays a pane: {told}", put.surface);
            self.tell(&told);
            return Ok(());
        }
        let to = self.face_manager();
        let works = (self.cube.as_ref()).is_some_and(crate::cube::Host::works);
        let ready = works && self.exports_move(&to) && put.answered(self.socket.as_deref(), &to);
        if !ready {
            put.at = now + PUT_POLL;
            self.keep_put(put);
            return Ok(());
        }
        self.put_in_face(&put.surface, &to)?;
        if put.launched {
            self.put_back = None;
        }
        Ok(())
    }

    /// The person moved `surface` between a pane and a face (co-80b): the
    /// bar tells `Put back` on the key of `back` while that key acts on
    /// it. A move that puts back the window of the last move ends the
    /// telling: the person acted. The face at the front is kept, as a
    /// window pulled out of it goes back only there (rcrr10-2).
    pub(crate) fn moved_by_hand(&mut self, surface: &str, back: Back) {
        let undo = match back {
            Back::Pull => Back::Put,
            Back::Put => Back::Pull,
        };
        let put_back = self.put_back.take();
        if !put_back.is_some_and(|(s, b, _)| s == surface && b == undo) {
            let face = self.cube.as_ref().map(cube::Host::front_output);
            self.put_back = Some((surface.to_owned(), back, face));
        }
    }

    /// The window whose way back the key of `back` is now (co-80b). The
    /// give key puts a pulled window back only while the face it came
    /// from is at the front; on another face it puts it into that face
    /// (rcrr10-2).
    pub(crate) fn put_back_of(&self, back: Back) -> Option<&str> {
        let ahead = self.cube.as_ref().map(cube::Host::front_output);
        (self.put_back.as_ref())
            .filter(|(_, b, face)| *b == back && (back == Back::Pull || *face == ahead))
            .map(|(s, ..)| s.as_str())
    }

    /// The put waits on.
    fn keep_put(&mut self, put: crate::put::Put) {
        if let Some(host) = self.cube.as_mut() {
            host.put_later = Some(put);
        }
    }

    /// Why the put of `surface` that waits ends now without the put, as
    /// the notice that tells it (co-79 r8); `late` once its 20 s are over.
    fn unput(&self, surface: &str, late: bool) -> Option<String> {
        use crate::names::{Unput, not_put};
        let host = self.cube.as_ref()?;
        let language = chora_kit::words::Language::of_session();
        let stood_back = host.view().mode() == crate::view::Mode::Navigate;
        let moved = if !self.own_window(surface) {
            Some(Unput::Gone)
        } else if self.in_pane() {
            Some(Unput::InPane)
        } else if !stood_back {
            Some(Unput::SteppedIn)
        } else if host.noted_window() != Some(surface) {
            Some(Unput::OtherWindow)
        } else {
            None
        };
        let failed = match host.health_of(host.front_face().0) {
            crate::faces::Health::Failed(reason) => Some(reason),
            _ => None,
        };
        let reason = (moved.map(|why| why.words(language).to_owned())).or(failed);
        let told = |reason: Option<&str>| not_put(language, &self.face_manager(), reason);
        match reason {
            Some(reason) => Some(told(Some(&reason))),
            None => late.then(|| told(None)),
        }
    }

    /// Whether the face manager `to` exports `window.move`, as the core
    /// lists it. A manager that just started exports its methods before
    /// it grabs its keys and adopts the windows, and answers no call until
    /// then (co-79 r7), so the put also waits for an answer (`put`).
    fn exports_move(&mut self, to: &str) -> bool {
        let listed: Result<Value, _> = self.rt.conn.call("methods.list", Value::Null);
        listed.is_ok_and(|listed| {
            (listed.as_array().into_iter().flatten()).any(|m| {
                m["name"].as_str() == Some("window.move") && m["client"].as_str() == Some(to)
            })
        })
    }

    /// Pulls the window of a floating plane out of the stood-back cube (do-2, owner call 12-08: fly
    /// out to the cube, then drag the window from its face to the construct). The press is on the plane, so the window manager of the face is asked to give the window, and
    /// the construct goes on with the drag of the person, held at the point of the window under the
    /// pointer. A refused give leaves the window on its face.
    pub(crate) fn pull_plane(&mut self, surface: &str, at: [f64; 2]) -> Result<(), ClientError> {
        let Some(screen) = self.output.as_ref().map(|o| o.name.clone()) else {
            return Ok(());
        };
        let found = (self.cube.as_ref()).and_then(|host| {
            (0..host.outputs().len()).find_map(|i| {
                let window = host.floats_of(i)?.iter().find(|w| w.surface == surface)?;
                Some((i, window.rect))
            })
        });
        let Some((face, rect)) = found else {
            return Ok(());
        };
        let plane: Vec<Value> = (self.rt.conn).call(
            "scene.query",
            Query::new(format!("id:{}", float::plane_id(face, surface))),
        )?;
        let shown = plane.first().and_then(|node| {
            let r = node["rects"].get(&screen)?;
            Some([0, 1, 2, 3].map(|i| r.get(i).and_then(Value::as_f64).unwrap_or(0.0)))
        });
        let on_frame = shown.filter(|r| r[2] > 0.0 && r[3] > 0.0).map_or(
            [rect[2] / 2.0, rect[3] / 2.0],
            |r| {
                [
                    (at[0] - r[0]) / r[2] * rect[2],
                    (at[1] - r[1]) / r[3] * rect[3],
                ]
            },
        );
        let point = [on_frame[0] - FRAME_LEFT, on_frame[1] - FRAME_TOP];
        let call = MethodCall {
            client: self.face_manager(),
            method: give::METHOD.into(),
            params: json!({"surface": surface, "to": NAME}),
        };
        let framed = self.unframe(face, surface)?;
        let given: Result<Value, _> = (self.rt.conn).call_within("methods.call", call, PLACE_WAIT);
        if let Err(err) = given {
            self.held_plane = None;
            crate::log::log_warn!("chora-construct: {surface} stays on its face: {err}");
            self.set_planes(face, framed)?;
            return Ok(());
        }
        let grab = GivenGrab {
            point,
            velocity: [0.0; 2],
            wobble: None,
        };
        self.take_pulled(surface, at, &grab)?;
        if self.held_plane.is_some() {
            let shown = self.unhold(surface);
            self.rt.conn.apply(shown)?;
        }
        self.rt.conn.apply(crate::modes::the_keyboard_to_the_look())
    }

    /// The plane of a window that is about to leave its face shows the
    /// window alone, at its place in the frame of its window manager,
    /// which draws that frame no more once it gave the window. The plane
    /// holds the place until the pane of the window takes it over
    /// ([`Self::unhold`]). Answers the windows of the face as they were.
    fn unframe(
        &mut self,
        face: usize,
        surface: &str,
    ) -> Result<Vec<chora_kit::float::Floating>, ClientError> {
        let node: Vec<Value> =
            (self.rt.conn).call("scene.query", Query::new(format!("id:{surface}")))?;
        let along = |i: usize| node.first()?["surface"]["size"].get(i)?.as_f64();
        let size = along(0).zip(along(1)).filter(|(w, h)| *w > 0.0 && *h > 0.0);
        let framed = (self.cube.as_ref())
            .and_then(|host| host.floats_of(face))
            .map(<[_]>::to_vec)
            .unwrap_or_default();
        let mut windows = framed.clone();
        if let Some(held) = windows.iter_mut().find(|w| w.surface == surface) {
            let [x, y, width, height] = held.rect;
            let (width, height) =
                size.unwrap_or((width - 2.0 * FRAME_LEFT, height - FRAME_TOP - FRAME_LEFT));
            surface.clone_into(&mut held.node);
            held.rect = [x + FRAME_LEFT, y + FRAME_TOP, width, height];
            self.held_plane = Some((face, held.clone()));
        }
        if let Some(err) = self.set_planes(face, windows)? {
            crate::log::log_warn!("chora-construct: the plane of {surface}: {err}");
        }
        Ok(framed)
    }

    /// The plane that held the place of the pulled window `surface` goes
    /// and the pane, clear until now, shows: one window in every frame.
    fn unhold(&mut self, surface: &str) -> Vec<Command> {
        let Some((face, held)) = self.held_plane.take_if(|(_, w)| w.surface == surface) else {
            return Vec::new();
        };
        if let Some(host) = self.cube.as_mut()
            && let Some(rest) = host.floats_of(face).map(<[_]>::to_vec)
        {
            let rest = rest.into_iter().filter(|w| w.surface != held.surface);
            let rest = rest.collect();
            host.set_floats(face, Some(rest));
        }
        let mut commands = vec![Command::Remove {
            id: float::plane_id(face, surface),
            to: None,
        }];
        let pane = self.panes.iter().find(|p| p.window() == Some(surface));
        if let Some(pane) = pane.filter(|p| !self.vanished_at(p)) {
            commands.extend(crate::panes::shown(pane));
        }
        commands
    }

    /// The moves and the release of the drag of a pane whose press did not
    /// land on the space: it stays on a floating plane, a face or the card
    /// of a seat, and they name that node, whatever it is by then. The
    /// release drops the pane over a face, which gives the window back, or
    /// in the space. None for any other event.
    pub(crate) fn plane_drag(&mut self, event: &Event) -> Option<Result<(), ClientError>> {
        self.moving.as_ref()?;
        Some(match pull_step(event, self.rt.accepts_injected())? {
            PullStep::Move(at) => self.moved(at),
            PullStep::Drop(at) => self.drop_pulled(at),
            PullStep::End => self.end_pull(),
        })
    }

    /// Ends the drag of a pulled window where its pane is, in the space:
    /// the window goes to no one.
    fn end_pull(&mut self) -> Result<(), ClientError> {
        if let Some(moving) = self.moving.take() {
            self.effects.release(&moving.name);
        }
        self.frame()
    }

    fn drop_pulled(&mut self, at: [f64; 2]) -> Result<(), ClientError> {
        self.release(at, None)
    }

    /// The depth of a pulled pane for the eye at `pose`: a little in front
    /// of the front face of the cube, so that the face never covers it,
    /// else at 1:1 ([`pull_depth`]).
    pub(crate) fn pull_depth(&self, pose: &Pose) -> f64 {
        let face = self.cube.as_ref().map(|c| c.front_depth(pose));
        pull_depth(face, self.lens.focal)
    }

    /// A window that came out of a face lifts into its pane (dm-2): the
    /// pane starts in the plane of the front face, where the window was,
    /// and moves to its place in front of the face in `LIFT_MS`, so that
    /// the pull is one motion and no pop. The drag goes on meanwhile and
    /// its placements wait for the end of the lift.
    fn lift_out(
        &mut self,
        i: usize,
        stays: &Pose,
        (at, point): ([f64; 2], [f64; 2]),
    ) -> Result<(), ClientError> {
        let Some(face) = self.cube.as_ref().map(|c| c.front_depth(stays)) else {
            return Ok(());
        };
        let eye = [stays.x, stays.z];
        let (place, size) = (self.panes[i].at, self.panes[i].size);
        let window = self.window_in_face(i);
        let (start, yaw, height) =
            space::lift_start((&self.lens, stays), size, face, (at, point), window);
        self.panes[i].put(start, eye);
        self.panes[i].yaw = yaw;
        let mut from = self.placed(&self.panes[i]);
        self.raise(&mut from, i, height);
        self.start_on_the_plane(&mut from, i);
        self.panes[i].put(place, eye);
        let to = self.placed(&self.panes[i]);
        let path = lift_steps(&from, &to);
        if let Some(surface) = self.panes[i].window().map(str::to_owned) {
            from.extend(self.unhold(&surface));
        }
        self.rt.conn.apply(from)?;
        let start = chora_kit::clock::now();
        let name = self.panes[i].name.clone();
        let lands = false;
        self.lifts.insert(name, Lift { start, path, lands });
        Ok(())
    }

    /// The pane `i` glides from where it shows now to the centre and the yaw
    /// `to` and has `size` from the first frame on, its frame staying where
    /// it is in that moment. A window of the construct is asked for the size
    /// in the same transaction, so that the core shows both in one frame.
    pub(crate) fn glide_sized(
        &mut self,
        i: usize,
        to: ([f64; 2], f64),
        size: [f64; 2],
    ) -> Result<(), ClientError> {
        let start = chora_kit::clock::now();
        let name = self.panes[i].name.clone();
        let on_the_way = (self.lifts.get(&name)).map(|lift| self.lift_at(&name, lift, start));
        let mut from = on_the_way.unwrap_or_else(|| self.placed_with(&self.panes[i], false));
        let mut commands = Vec::new();
        let window = self.panes[i].window().filter(|_| self.panes[i].attached);
        if let Some(surface) = window.map(str::to_owned) {
            self.loose.remove(&surface);
            commands.push(self.asks_to_fill(&surface, size));
        }
        self.panes[i].size = size;
        commands.extend(self.note_words(Some(i))?);
        (self.panes[i].at, self.panes[i].yaw) = to;
        let places = self.placed_with(&self.panes[i], false);
        refit(&mut from, &places);
        commands.extend(from.clone());
        let path = lift_steps(&from, &places);
        let lands = false;
        self.lifts.insert(name, Lift { start, path, lands });
        self.rt.conn.apply(commands)
    }

    /// The pane `i` glides over `LIFT_MS` to the centre and the yaw `to`,
    /// with a place in every frame (P3): from the place of the commands
    /// `from`, or where a lift of it has it on the way.
    pub(crate) fn glide_pane(
        &mut self,
        i: usize,
        to: ([f64; 2], f64),
        from: Vec<Command>,
    ) -> Result<(), ClientError> {
        let start = chora_kit::clock::now();
        let name = self.panes[i].name.clone();
        let on_the_way = (self.lifts.get(&name)).map(|lift| self.lift_at(&name, lift, start));
        let from = on_the_way.unwrap_or(from);
        (self.panes[i].at, self.panes[i].yaw) = to;
        let path = lift_steps(&from, &self.placed_with(&self.panes[i], false));
        self.rt.conn.apply(from)?;
        let lands = false;
        self.lifts.insert(name, Lift { start, path, lands });
        Ok(())
    }

    /// The top left of the window of pane `i` where its face showed it just now, in the use
    /// mode, where the face at the front fills the screen: the frame that xp draws around the
    /// window (`xp-win-`), less its shadow and borders (`FRAME_LEFT`, `FRAME_TOP`). None for a
    /// face manager with no such frame, and while the cube stands back.
    fn window_in_face(&mut self, i: usize) -> Option<[f64; 2]> {
        let host = self.cube.as_ref()?;
        if host.view().mode() != crate::view::Mode::Use {
            return None;
        }
        let output = host.front_output();
        let surface = self.panes[i].window()?.to_owned();
        let [x, y, ..] = self.shown_on(&format!("xp-win-{surface}"), &output)?;
        Some([x + FRAME_LEFT, y + FRAME_TOP])
    }

    /// Lifts the pane `i` and its mirror image in the `commands` of its place by `height`
    /// (a pane stands at the height of the eye; a window that was lower or higher in its
    /// face starts there), the mirror image going the other way.
    fn raise(&self, commands: &mut [Command], i: usize, height: f64) {
        let pane = &self.panes[i];
        for command in commands {
            let Command::Update { id, props } = command else {
                continue;
            };
            let sign = if *id == pane.node() {
                1.0
            } else if *id == pane.mirror() {
                -1.0
            } else {
                continue;
            };
            if let Some(transform) = props.transform.as_mut() {
                let mut matrix = *transform.matrix();
                matrix[13] += sign * height;
                *transform = chora_scene::Transform::from_matrix(matrix);
            }
        }
    }

    /// The pane `i` starts exactly where the plane that holds its place
    /// shows the window, leaning as its face does.
    fn start_on_the_plane(&self, commands: &mut [Command], i: usize) {
        let pane = &self.panes[i];
        let world = (self.held_plane.as_ref())
            .filter(|(_, held)| pane.window() == Some(&held.surface))
            .and_then(|(face, held)| {
                let host = self.cube.as_ref()?;
                host.plane_world(*face, &held.surface)
            });
        let Some(world) = world else {
            return;
        };
        for command in commands {
            if let Command::Update { id, props } = command
                && *id == pane.node()
            {
                props.transform = Some(chora_scene::Transform::from_matrix(world));
            }
        }
    }

    /// One frame of the lifts, with the glow and the shadows that go with
    /// the panes. After the last one the labels, which stay away meanwhile,
    /// are back.
    pub(crate) fn lifted(&mut self) -> Result<(), ClientError> {
        if self.lifts.is_empty() {
            return Ok(());
        }
        let panes = &self.panes;
        (self.lifts).retain(|name, _| panes.iter().any(|p| p.name == *name));
        let now = chora_kit::clock::now();
        let mut commands = self.lift_frame(now);
        commands.extend(self.lift_end(now));
        self.frame_with(commands)
    }

    /// The panes that lift at `now`, each on its way ([`Self::lift_at`]).
    pub(crate) fn lift_frame(&self, now: Instant) -> Vec<Command> {
        (self.lifts.iter())
            .flat_map(|(name, lift)| self.lift_at(name, lift, now))
            .collect()
    }

    /// One frame of the `lift` of the pane `name` at `now`: the pane, its mirror image and
    /// what else lifts are on their way from the face to their place,
    /// slowing down (`EaseOut`), to where the drag has the pane at `now`,
    /// so that the pane follows the pointer and no jump is left for the
    /// end of the lift (P3). Updates of the nodes that the drag
    /// sends do not end it (dm-21).
    pub(crate) fn lift_at(&self, name: &str, lift: &Lift, now: Instant) -> Vec<Command> {
        let ms = now.saturating_duration_since(lift.start).as_secs_f64() * 1000.0;
        let k = (ms / LIFT_MS).min(1.0);
        let e = 1.0 - (1.0 - k) * (1.0 - k);
        let here = if lift.lands {
            self.landing_of(name)
        } else {
            let pane = self.panes.iter().find(|p| p.name == name);
            pane.map(|pane| self.placed_with(pane, false))
        };
        let here = here.unwrap_or_default();
        let at = |id: &str| {
            here.iter().find_map(|command| match command {
                Command::Update { id: of, props } if of == id => Some(props),
                _ => None,
            })
        };
        let mut commands: Vec<Command> = (lift.path.iter())
            .map(|(id, from, to)| Command::Update {
                id: id.clone(),
                props: blend(from, at(id).unwrap_or(to), e),
            })
            .collect();
        self.outside_the_ring(name, &lift.path, e, &mut commands);
        commands
    }

    /// The commands for the end of the lifts that are over at `now`.
    /// A drag that goes on keeps its pane where the frames of the lift
    /// left it, which is where the drag has it ([`Self::lift_frame`]
    /// blends to that place), so that no jump is left for the end.
    pub(crate) fn lift_end(&mut self, now: Instant) -> Vec<Command> {
        let mut over = Vec::new();
        self.lifts.retain(|name, lift| {
            let on_the_way = lift.lands || now < lift.until();
            if !on_the_way {
                over.push(name.clone());
            }
            on_the_way
        });
        let dragged = self.moving.as_ref().map(|m| &m.name);
        (self.panes.iter())
            .filter(|p| over.contains(&p.name) && Some(&p.name) != dragged)
            .flat_map(|p| self.placed(p))
            .collect()
    }

    /// The press of `move` that comes with a window and its drag, at a
    /// point of the output. The window has its pane from the handover,
    /// or gets it now; a window that gets no pane is attached hidden, so
    /// it is not lost, and the drag ends for it. The camera flies to a
    /// window that is handed over: for a window that comes in the middle
    /// of a drag it turns back and stays where the user stands, and the
    /// keyboard stays where the flight left it. The pane
    /// comes under the pointer, with the point of the window that the
    /// giver names there, in front of the front face of the cube and
    /// turned to the eye, all for the pose where the camera stays: a drag that comes during the
    /// flight places the pane for the end of the turn back, not for the
    /// pose the flight passed (F21). The moves and the release of
    /// `move` drag and drop it as a drag with the modifier does. A pane
    /// of an own window wobbles on in 3D, from the springs of the giver
    /// when it sent some.
    pub(crate) fn take_pulled(
        &mut self,
        surface: &str,
        at: [f64; 2],
        grab: &GivenGrab,
    ) -> Result<(), ClientError> {
        let of_window =
            |construct: &Self| (construct.panes.iter()).position(|p| p.window() == Some(surface));
        if of_window(self).is_none() {
            self.way_of(surface, false);
            self.take_free(surface, false)?;
            self.moved_by_hand(surface, Back::Put);
        }
        if self.inside().as_deref() == Some(surface) {
            if self.flown.is_some() {
                self.fly_out()?;
            } else if let Some(into) = self.glide.take().and_then(|g| g.into) {
                self.glide_to(into.back, FLY_MS, None);
            }
        }
        let Some(i) = of_window(self) else {
            return Ok(());
        };
        self.pane_input()?;
        let stays = self.target();
        let boxed = |construct: &Self| {
            let pane = &construct.panes[i];
            space::screen_box(&construct.lens, &stays, pane.at, pane.size, pane.yaw)
        };
        let size = self.panes[i].size;
        let under = |d: f64| space::under_pointer(&self.lens, &stays, (at, grab.point), size, d);
        let first = under(self.pull_depth(&stays));
        let to = under(self.passing_depth(&stays, first, size));
        self.move_pane_facing(i, to, [stays.x, stays.z])?;
        self.lift_out(i, &stays, (at, grab.point))?;
        if boxed(self).is_none() {
            return Ok(());
        }
        let pane = &self.panes[i];
        self.moving = Some(Moving::starting(&pane.name, at, pane.at, pane.yaw));
        if pane.attached {
            let target = Target {
                node: pane.node(),
                origin: [0.0; 2],
                size: pane.size,
                set_size: true,
            };
            let held = [0, 1].map(|axis| grab.point[axis].clamp(0.0, pane.size[axis].max(0.0)));
            let name = pane.name.clone();
            (self.effects).grab_3d(&name, &target, [0.0; 3], [held[0], held[1], 0.0], [0.0; 2]);
            if let Some(springs) = &grab.wobble {
                self.effects.take_springs(&name, [0.0; 2], springs);
            }
        }
        self.moved(at)
    }
}

/// The nodes that `shows` places get the sizes that they have in `to` and
/// keep the frame on the screen that they have now.
fn refit(shows: &mut [Command], to: &[Command]) {
    for command in shows {
        let Command::Update { id, props } = command else {
            continue;
        };
        let size = to.iter().find_map(|command| match command {
            Command::Update { id: of, props } if of == id => props.size,
            _ => None,
        });
        let (Some(was), Some(size), Some(at)) = (props.size, size, &props.transform) else {
            continue;
        };
        let mut matrix = *at.matrix();
        for axis in 0..2 {
            let scale = was[axis] / size[axis].max(1.0);
            matrix[axis * 4..axis * 4 + 3]
                .iter_mut()
                .for_each(|v| *v *= scale);
        }
        props.transform = Some(chora_scene::Transform::from_matrix(matrix));
        props.size = Some(size);
    }
}

/// The steps of a lift from the commands `from` to the commands `to`, for
/// each node that both place.
fn lift_steps(from: &[Command], to: &[Command]) -> Vec<crate::LiftStep> {
    let at_start = |id: &str| {
        from.iter().find_map(|command| match command {
            Command::Update { id: of, props } if of == id => Some(props.clone()),
            _ => None,
        })
    };
    (to.iter())
        .filter_map(|command| match command {
            Command::Update { id, props } => Some((id.clone(), at_start(id)?, props.clone())),
            _ => None,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use chora_scene::{OutputInfo, Transform};

    use serde_json::json;

    use super::{Event, PullStep, face_under, is_a_face, pull_depth, pull_step};

    /// Under a dragged pane the core names the screen: the face is the
    /// one whose box on the screen holds the point, and the point maps
    /// into its output. A hidden or turning face, another node and a
    /// point beside the face are no face; a face of a cube that rests
    /// stood back is one.
    #[test]
    fn a_drop_on_the_box_of_a_face_names_its_output_and_the_point_in_it() {
        let face = |id: &str, visible: bool, forward: bool| {
            json!({"id": id, "visible": visible, "forward": forward,
                "size": [1280.0, 800.0], "uniforms": {"win": {"output": "VIRTUAL-2"}},
                "rects": {"DP-1": [320.0, 200.0, 640.0, 400.0]}})
        };
        let front = [face("construct-cube-face-1", true, true)];
        let hit = face_under(&front, "DP-1", [640.0, 400.0], false);
        assert_eq!(hit, Some(("VIRTUAL-2".into(), [640.0, 400.0])));
        assert_eq!(
            face_under(&front, "DP-1", [100.0, 400.0], false),
            None,
            "beside"
        );
        assert_eq!(
            face_under(&front, "DP-2", [640.0, 400.0], false),
            None,
            "a screen"
        );
        for hidden in [(false, true), (true, false)] {
            let face = [face("construct-cube-face-1", hidden.0, hidden.1)];
            assert_eq!(face_under(&face, "DP-1", [640.0, 400.0], false), None);
        }
        let stood = [face("construct-cube-face-1", true, false)];
        let hit = face_under(&stood, "DP-1", [640.0, 400.0], true);
        assert_eq!(
            hit,
            Some(("VIRTUAL-2".into(), [640.0, 400.0])),
            "stood back"
        );
        let pane = [face("construct-pane-s1-source", true, true)];
        assert_eq!(face_under(&pane, "DP-1", [640.0, 400.0], false), None);
    }

    fn moved(injected: bool) -> Event {
        Event::PointerMoved {
            node: "construct-cube-float-0-s1".into(),
            position: [10.0, 20.0],
            local: [0.0; 2],
            modifiers: Vec::new(),
            injected,
            time: 0,
        }
    }

    fn released(button: u32, injected: bool) -> Event {
        Event::PointerReleased {
            node: "construct-cube-face-0".into(),
            button,
            position: [30.0, 40.0],
            local: [0.0; 2],
            modifiers: Vec::new(),
            injected,
            time: 0,
        }
    }

    #[test]
    fn a_pull_out_lifts_and_a_fly_out_flies_for_long_enough_to_follow() {
        let [lift, fly] = [crate::LIFT_MS, crate::FLY_OUT_MS];
        assert!(lift >= 500.0, "the lift out of a face (dm-2): {lift} ms");
        assert!(fly >= 800.0, "the flight out of a pane (dm-9): {fly} ms");
    }

    /// Only the hand of the person goes on with a pull and drops it: an
    /// injected move or release ends it in the space outside a test
    /// session, and another button does nothing.
    #[test]
    fn injected_input_ends_a_pull_in_the_space() {
        let left = super::BTN_LEFT;
        assert_eq!(
            pull_step(&moved(false), false),
            Some(PullStep::Move([10.0, 20.0]))
        );
        assert_eq!(pull_step(&moved(true), false), Some(PullStep::End));
        assert_eq!(
            pull_step(&moved(true), true),
            Some(PullStep::Move([10.0, 20.0]))
        );
        assert_eq!(
            pull_step(&released(left, false), false),
            Some(PullStep::Drop([30.0, 40.0]))
        );
        assert_eq!(pull_step(&released(left, true), false), Some(PullStep::End));
        assert_eq!(
            pull_step(&released(left, true), true),
            Some(PullStep::Drop([30.0, 40.0]))
        );
        assert_eq!(
            pull_step(&released(273, false), false),
            None,
            "the right button"
        );
    }

    #[test]
    fn a_pulled_pane_is_never_behind_the_eye_or_at_no_depth() {
        assert!((pull_depth(Some(1000.0), 800.0) - 900.0).abs() < 1e-9);
        assert!((pull_depth(None, 800.0) - 800.0).abs() < 1e-9);
        assert!((pull_depth(Some(-50.0), 800.0) - 200.0).abs() < 1e-9);
        assert!((pull_depth(Some(f64::NAN), 800.0) - 800.0).abs() < 1e-9);
    }

    fn output(name: &str, owner: Option<&str>) -> OutputInfo {
        OutputInfo {
            name: name.into(),
            position: [0, 0],
            size: [1280, 800],
            scale: 1.0,
            camera: Transform::IDENTITY,
            work_area: [0, 0, 1280, 800],
            default_work_area: [0; 4],
            is_virtual: owner.map(|_| true),
            owner: owner.map(String::from),
        }
    }

    /// A pane dropped over a face goes back to the manager of the cube:
    /// only a virtual output that the construct added is a face.
    #[test]
    fn only_an_own_virtual_output_is_a_face() {
        let outputs = [
            output("DP-1", None),
            output("VIRTUAL-1", Some("construct")),
            output("VIRTUAL-2", Some("other")),
        ];
        assert!(is_a_face(&outputs, "VIRTUAL-1"));
        assert!(!is_a_face(&outputs, "VIRTUAL-2"), "of another client");
        assert!(!is_a_face(&outputs, "DP-1"), "a screen");
        assert!(!is_a_face(&outputs, "VIRTUAL-9"), "gone");
    }
}
