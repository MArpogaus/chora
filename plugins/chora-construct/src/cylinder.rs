//! A cylinder: a ring of seats that stands anywhere in the space, beside
//! the cube and other cylinders (D76). A person spawns one two steps ahead
//! with a key, or a helper with `geometry.spawn`. Each seat is a card; a
//! pane of any kind takes a seat when a person drops it there or a helper
//! puts it there with `geometry.seat`. A seated pane stays an ordinary
//! pane: it takes the input, the camera flies into it, a drag takes it off
//! its seat again, and it burns as any other. The turn keys and a click on
//! a card turn the cylinder that the person looks at.

use std::{
    f64::consts::{PI, TAU},
    time::{Duration, Instant},
};

use super::{
    ClientError, Command, Construct, Event, InputMode, MIRROR_SCALE, MIRRORS, NodeKind, PANES,
    Pose, PressState, PropsUpdate, RpcError, Transform, create, space, unique, update,
};
use crate::{
    file::{CylinderFile, PaneFile, SeatFile},
    geometry::Turn,
    hud::{Look, Role},
};
use chora_kit::{
    glass::Type,
    words::{Language, Word},
};
use chora_scene::{Border, NodeTexture, Uniform};

use serde::Deserialize;
use serde_json::{Value, json};

/// The start of the ids of the cards of the cylinders.
pub(crate) const CARD: &str = "construct-cylinder-";
/// The most seats of a cylinder, the fewest and the usual number.
pub(crate) const MOST: usize = 12;
const FEWEST: usize = 3;
pub(crate) const SLOTS: std::ops::RangeInclusive<usize> = FEWEST..=MOST;
const USUAL: usize = 8;
/// The height of the word on a free seat, as a share of the width of the
/// seat.
const WORD: f64 = 0.04;
/// The share of the view that a seat takes, each way.
const SEAT: f64 = 0.75;
/// The gap between two seats, in logical pixels.
const GAP: f64 = 40.0;
/// How far a card lies behind the pane on it.
const BEHIND: f64 = 4.0;
/// How far ahead of the person the front seat of a new cylinder stands:
/// two steps.
const AHEAD: f64 = 2.0 * crate::stride::PANE_STEP;
/// The steepest that the ring falls back beside a seat, for one of few
/// seats.
const STEEPEST: f64 = PI / 3.0;
/// The angle between two places that a new cylinder or cube tries.
const TRY: f64 = PI / 12.0;
/// How long a turn by one seat takes, and the fade of a cylinder that
/// comes or goes.
const TURN_MS: u64 = 700;
const FADE: Duration = Duration::from_millis(600);
/// A cylinder whose middle lies further than this from the line of sight
/// is not the one that the person looks at.
const AIMED: f64 = 0.45;

/// The shapes of `geometry.spawn`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Shape {
    Cylinder,
}

/// Parameters of `geometry.spawn`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Spawn {
    #[serde(rename = "shape")]
    _shape: Shape,
    #[serde(default)]
    slots: Option<usize>,
}

/// Parameters of `geometry.turn`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct TurnBy {
    #[serde(default)]
    name: Option<String>,
    by: i32,
}

/// Parameters of `geometry.seat`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SeatPane {
    pane: String,
    #[serde(default)]
    name: Option<String>,
}

/// Parameters of `geometry.despawn`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Despawn {
    #[serde(default)]
    name: Option<String>,
}

/// A pane on a seat: its name, and the size it had before it sat down.
#[derive(Clone, Debug)]
struct Sitter {
    pane: String,
    was: [f64; 2],
}

/// A seat: the cylinder and the number of the seat on it.
pub(crate) type Seat = (usize, usize);

/// A cylinder in the space.
#[derive(Debug)]
pub(crate) struct Cylinder {
    name: String,
    /// The centre on the ground.
    at: [f64; 2],
    /// The size of a seat.
    size: [f64; 2],
    /// The direction from the centre to seat 0, as a yaw, now and at the
    /// end of a turn.
    angle: f64,
    aim: f64,
    turn: Option<Turn>,
    /// The pane on each seat.
    seats: Vec<Option<Sitter>>,
    /// Whether each card shows its front to the person, as last sent.
    fronts: Vec<bool>,
    /// Whether each card says that its seat is free, as last sent.
    says_free: Vec<bool>,
    /// When it came, until it stands there, and when it started to go.
    came: Option<Instant>,
    goes: Option<Instant>,
}

impl Cylinder {
    fn new(name: &str, (at, facing): ([f64; 2], f64), size: [f64; 2], slots: usize) -> Self {
        Self {
            name: name.to_owned(),
            at,
            size,
            angle: facing,
            aim: facing,
            turn: None,
            seats: vec![None; slots],
            fronts: vec![true; slots],
            says_free: vec![true; slots],
            came: Some(chora_kit::clock::now()),
            goes: None,
        }
    }

    /// The centre on the ground.
    pub(crate) const fn centre(&self) -> [f64; 2] {
        self.at
    }

    /// The corners of the seats on the ground, and half of their height.
    pub(crate) fn solid(&self) -> (Vec<[f64; 2]>, f64) {
        let corners = (0..self.seats.len()).flat_map(|i| {
            let ([x, z], yaw) = self.place_at_rest(i);
            let [rx, rz] = space::right(yaw).map(|v| v * self.size[0] / 2.0);
            [[x - rx, z - rz], [x + rx, z + rz]]
        });
        (corners.collect(), self.size[1] / 2.0)
    }

    /// The angle between two neighbour seats.
    fn step(&self) -> f64 {
        TAU / count(self.seats.len())
    }

    /// How far a seat stands from the centre, and how far its edges do.
    fn reach(size: [f64; 2], slots: usize) -> (f64, f64) {
        let half = f64::midpoint(size[0], GAP);
        let reach = half / (PI / count(slots)).tan();
        (reach, reach.hypot(half))
    }

    /// The way out from the centre through seat `i` with seat 0 at `angle`.
    fn out(&self, i: usize, angle: f64) -> [f64; 2] {
        let (sin, cos) = (angle + count(i) * self.step()).sin_cos();
        [sin, cos]
    }

    /// The centre and the yaw of a pane on seat `i` now, `behind` it.
    fn place(&self, i: usize, behind: f64) -> ([f64; 2], f64) {
        self.place_turned(i, self.angle, behind)
    }

    /// The same once a turn ended.
    fn place_at_rest(&self, i: usize) -> ([f64; 2], f64) {
        self.place_turned(i, self.aim, 0.0)
    }

    fn place_turned(&self, i: usize, angle: f64, behind: f64) -> ([f64; 2], f64) {
        let [x, z] = self.out(i, angle);
        let reach = Self::reach(self.size, self.seats.len()).0 - behind;
        let at = [self.at[0] + x * reach, self.at[1] + z * reach];
        (at, space::facing([at[0] + x, at[1] + z], at))
    }

    /// How far seat `i` is turned from an eye at `eye` once a turn ended,
    /// from -PI to PI: positive on the left of the person.
    fn aside(&self, i: usize, eye: [f64; 2]) -> f64 {
        let to_eye = (eye[0] - self.at[0]).atan2(eye[1] - self.at[1]);
        turned(self.aim + count(i) * self.step() - to_eye)
    }

    /// The seat of the pane `name`.
    fn seat_with(&self, name: &str) -> Option<usize> {
        let mut seats = self.seats.iter();
        seats.position(|s| s.as_ref().is_some_and(|s| s.pane == name))
    }

    /// The free seat nearest the front for an eye at `eye`; of two alike
    /// the one on the right, where a reader goes next.
    fn free(&self, eye: [f64; 2]) -> Option<usize> {
        let far = |i: usize| {
            let aside = self.aside(i, eye);
            (aside.abs() * 1e3).round() * 2.0 + f64::from(u8::from(aside > 0.0))
        };
        (0..self.seats.len())
            .filter(|&i| self.seats[i].is_none())
            .min_by(|&a, &b| far(a).total_cmp(&far(b)))
    }

    /// Turns until seat 0 looks along `aim`, from where it is now.
    fn turn_to(&mut self, aim: f64, seats: f64) {
        let ms = Duration::from_millis(TURN_MS).mul_f64(seats.max(1.0).sqrt());
        let now = chora_kit::clock::now();
        self.aim = aim;
        self.turn = Some(Turn::slide(self.angle, aim, now, ms));
    }

    /// Turns seat `i` to the front for an eye at `eye`.
    fn show(&mut self, i: usize, eye: [f64; 2]) {
        let aside = self.aside(i, eye);
        if aside.abs() > 1e-3 {
            self.turn_to(self.aim - aside, aside.abs() / self.step());
        }
    }

    /// How much of the cylinder shows at `now`.
    fn opacity(&self, now: Instant) -> f64 {
        let share = |since: Instant| {
            crate::camera::ease(
                now.saturating_duration_since(since).as_secs_f64() / FADE.as_secs_f64(),
            )
        };
        self.came.map_or(1.0, share) * (1.0 - self.goes.map_or(0.0, share))
    }

    fn moves(&self) -> bool {
        self.turn.is_some() || self.came.is_some() || self.goes.is_some()
    }

    fn card(&self, i: usize) -> String {
        format!("{CARD}{}-{i}", self.name)
    }

    /// The updates that show the cards whose front an eye at `eye` sees,
    /// with the word on those that are free, and hide the others.
    pub(crate) fn shown_from(&self, eye: [f64; 2]) -> Vec<Command> {
        let shows = |id: &str, visible| {
            let props = PropsUpdate {
                visible: Some(visible),
                ..PropsUpdate::default()
            };
            update(id, props)
        };
        (0..self.seats.len())
            .flat_map(|i| {
                let (at, yaw) = self.place(i, BEHIND);
                let (id, front) = (self.card(i), !space::shows_back(eye, at, yaw));
                [
                    shows(&mirror(&id), front),
                    shows(&word(&id), self.seats[i].is_none()),
                    shows(&id, front),
                ]
            })
            .collect()
    }

    /// The place of the word on a card, for its size as `look` draws it: in the middle.
    fn word_at(&self, look: &Look<'_>, word: &str) -> PropsUpdate {
        let role = Role::Face(Type::Text, 400);
        let font = WORD * self.size[0];
        let scale = font / Type::Text.face().size;
        let [w, h] = look.size(role, word, None);
        PropsUpdate {
            transform: Some(Transform::translate(
                (self.size[0] - w * scale) / 2.0,
                (self.size[1] - h * scale) / 2.0,
                0.0,
            )),
            font_size: Some(font),
            input: Some(InputMode::Pass),
            ..look.text_props(role, word, crate::glass::rgb(look.glass.opaque().muted))
        }
    }

    /// Moves on to `now`: the turn, and the end of the fade in.
    fn step_to(&mut self, now: Instant) {
        if let Some(turn) = self.turn {
            self.angle = turn.at(now);
            if turn.done(now) {
                self.turn = None;
                self.angle = turned(self.aim);
                self.aim = self.angle;
            }
        }
        self.came.take_if(|came| now >= *came + FADE);
    }

    /// The seat that looks at the person at `pose` once a turn ended.
    fn front(&self, pose: &Pose) -> usize {
        let eye = [pose.x, pose.z];
        let aside = |i: &usize| self.aside(*i, eye).abs();
        (0..self.seats.len())
            .min_by(|a, b| aside(a).total_cmp(&aside(b)))
            .unwrap_or(0)
    }

    /// How far a node with `props` stands outside the ring at the seat at
    /// `at` with `yaw`, where it comes nearest to a card; below 0 a part of
    /// it is inside. Beside the seat the ring falls back with the next card.
    fn outside(&self, props: &PropsUpdate, at: [f64; 2], yaw: f64) -> Option<f64> {
        let (m, [width, _]) = (*props.transform.as_ref()?.matrix(), props.size?);
        let ([rx, rz], half) = (space::right(yaw), self.size[0] / 2.0);
        let falls = self.step().min(STEEPEST).tan();
        let end = |along: f64| {
            let to = [m[0] * along + m[12] - at[0], m[2] * along + m[14] - at[1]];
            let before = -(to[0] * yaw.sin() + to[1] * yaw.cos());
            (to[0] * rx + to[1] * rz, before)
        };
        let ((from, near), (to, far)) = (end(0.0), end(width));
        let corners = [-half, half].into_iter().filter_map(|corner| {
            let share = (corner - from) / (to - from);
            (0.0..=1.0)
                .contains(&share)
                .then_some((corner, near + (far - near) * share))
        });
        [(from, near), (to, far)]
            .into_iter()
            .chain(corners)
            .map(|(side, before)| before + (side.abs() - half).max(0.0) * falls)
            .reduce(f64::min)
    }

    fn gone(&self, now: Instant) -> bool {
        self.goes.is_some_and(|goes| now >= goes + FADE)
    }
}

/// A small number of seats, for the math.
fn count(n: usize) -> f64 {
    f64::from(u32::try_from(n).unwrap_or(u32::MAX))
}

/// An angle, from -PI to PI.
fn turned(angle: f64) -> f64 {
    (angle + PI).rem_euclid(TAU) - PI
}

/// The directions that something new tries, from `yaw` to both sides.
pub(crate) fn around(yaw: f64) -> impl Iterator<Item = f64> {
    let steps = (0..=12).flat_map(|k| [f64::from(k), -f64::from(k)]);
    steps.map(move |k| yaw + k * TRY)
}

/// Half the angle at which a circle of `radius` shows, `far` away; all of
/// it from inside.
fn half_angle(radius: f64, far: f64) -> f64 {
    (radius / far.max(radius)).asin()
}

fn refuse(message: impl std::fmt::Display) -> ClientError {
    ClientError::Rpc(RpcError::rejected(message))
}

/// The id of the mirror image of the card `node`.
pub(crate) fn mirror(node: &str) -> String {
    format!("{node}-mirror")
}

/// The id of the surface of the card `node`, which takes the presses.
fn fill(node: &str) -> String {
    format!("{node}-fill")
}

/// The id of the word on the card `node`, which shows while its seat is
/// free.
fn word(node: &str) -> String {
    format!("{node}-word")
}

/// The cylinder and the seat of the card whose surface is `node`.
fn card_of(cylinders: &[Cylinder], node: &str) -> Option<Seat> {
    let of = |(k, c): (usize, &Cylinder)| {
        (0..c.seats.len())
            .find(|&i| fill(&c.card(i)) == node)
            .map(|i| (k, i))
    };
    cylinders.iter().enumerate().find_map(of)
}

impl Construct {
    /// The key of the cylinder: a new one stands two steps ahead of the
    /// person, who leaves a pane or a face first. A refusal is a notice.
    pub(crate) fn cylinder_key(&mut self) {
        let spawned = self
            .leave_for_the_space()
            .and_then(|()| self.spawn_cylinder(USUAL));
        if let Err(err) = spawned {
            self.tell(&err.to_string());
        }
    }

    /// The person stands in the space: out of a pane and back from a face.
    fn leave_for_the_space(&mut self) -> Result<(), ClientError> {
        self.leave_overview()?;
        if self.in_pane() {
            self.step_out()?;
        }
        if self.cube_in_use() {
            self.mode_act(crate::view::Act::StepBack, crate::modes::By::Person)?;
        }
        Ok(())
    }

    /// `geometry.spawn`.
    pub(crate) fn spawn_method(&mut self, spawn: &Spawn) -> Result<Value, ClientError> {
        let slots = spawn.slots.unwrap_or(USUAL);
        if !SLOTS.contains(&slots) {
            return Err(refuse(format!("slots: {slots} is not {FEWEST} to {MOST}")));
        }
        self.leave_for_the_space()?;
        self.spawn_cylinder(slots)
    }

    /// A new cylinder of `slots` seats, two steps ahead of the person; when
    /// something stands there, at the nearest free place around them, and
    /// the person turns to it.
    fn spawn_cylinder(&mut self, slots: usize) -> Result<Value, ClientError> {
        if !self.active {
            return Err(refuse("no construct shows; construct.load first"));
        }
        let size = self.seat_size();
        let stands = self.target();
        let (reach, outer) = Cylinder::reach(size, slots);
        let place = |yaw: f64| {
            let (sin, cos) = yaw.sin_cos();
            let far = AHEAD + reach;
            [stands.x + sin * far, stands.z + cos * far]
        };
        let yaw = around(stands.yaw)
            .find(|yaw| self.is_free(place(*yaw), outer))
            .ok_or_else(|| refuse("No room for a cylinder here. Walk to a free place."))?;
        let taken = |n: &str| self.cylinders.iter().any(|c| c.name == n);
        let name = unique("cylinder", taken);
        let cylinder = Cylinder::new(&name, (place(yaw), yaw + PI), size, slots);
        let nodes = self.cylinder_nodes(&cylinder);
        self.rt.conn.apply(nodes)?;
        self.cylinders.push(cylinder);
        if turned(yaw - stands.yaw).abs() > 1e-9 {
            self.glide_to(Pose { yaw, ..stands }, crate::FLY_MS, None);
            self.leave_the_window()?;
        }
        self.regrab()?;
        self.frame()?;
        Ok(json!({"name": name, "slots": slots}))
    }

    /// The person turns away from the window of a pane that has the
    /// keyboard: a key goes to the walk, never to a window out of sight.
    fn leave_the_window(&mut self) -> Result<(), ClientError> {
        let in_a_pane = (self.core_focus.as_deref()).is_some_and(|f| self.own_window(f));
        if in_a_pane {
            self.take_the_keyboard()?;
        }
        Ok(())
    }

    /// The cylinders of a construct file, where it has them.
    pub(crate) fn load_cylinders(&mut self, files: Vec<CylinderFile>) -> Result<(), ClientError> {
        for file in files {
            let facing = (file.at, file.yaw);
            let cylinder = Cylinder::new(&file.name, facing, self.seat_size(), file.seats);
            let nodes = self.cylinder_nodes(&cylinder);
            self.rt.conn.apply(nodes)?;
            self.cylinders.push(cylinder);
        }
        if self.cylinders.is_empty() {
            return Ok(());
        }
        self.regrab()
    }

    /// The cylinders as a construct file has them, but those that go.
    pub(crate) fn cylinder_files(&self) -> Vec<CylinderFile> {
        (self.cylinders.iter())
            .filter(|c| c.goes.is_none())
            .map(|c| CylinderFile {
                name: c.name.clone(),
                at: c.at,
                yaw: c.aim,
                seats: c.seats.len(),
            })
            .collect()
    }

    /// The seat of the pane `name` as a file has it, and the size that the
    /// pane has off the cylinder.
    pub(crate) fn seat_file(&self, name: &str) -> Option<(SeatFile, [f64; 2])> {
        let mut seats = (self.cylinders.iter())
            .flat_map(|c| (c.seats.iter().enumerate()).map(move |(i, sitter)| (c, i, sitter)));
        seats.find_map(|(c, seat, sitter)| {
            let sitter = sitter.as_ref().filter(|s| s.pane == name)?;
            let cylinder = c.name.clone();
            Some((SeatFile { cylinder, seat }, sitter.was))
        })
    }

    /// The seat that a file names, while it is free.
    pub(crate) fn seat_in_file(&self, file: &SeatFile) -> Option<Seat> {
        let k = self.cylinder_named(Some(&file.cylinder)).ok()?;
        let free = self.cylinders[k].seats.get(file.seat)?.is_none();
        free.then_some((k, file.seat))
    }

    /// The first `windows` panes, which a load kept, go to a free place when
    /// a cylinder of the file stands where they are: its seats are for the
    /// panes of the file.
    pub(crate) fn leave_the_seats(&mut self, windows: usize) -> Result<(), ClientError> {
        for i in 0..windows {
            let (at, size) = (self.panes[i].at, self.panes[i].size);
            let within = |c: &Cylinder| {
                let outer = Cylinder::reach(c.size, c.seats.len()).1;
                (at[0] - c.at[0]).hypot(at[1] - c.at[1]) < outer + GAP
            };
            if !self.cylinders.iter().any(within) {
                continue;
            }
            if let Some(to) = self.in_view(size, true) {
                self.glide_sized(i, (to, self.yaw_at(None, to)), size)?;
            }
        }
        Ok(())
    }

    /// The size of a seat on this output.
    pub(crate) fn seat_size(&self) -> [f64; 2] {
        [self.lens.w * SEAT, self.lens.h * SEAT].map(f64::round)
    }

    /// Whether nothing stands within `outer` of `at`, and the walk reaches
    /// it: the cube, another cylinder or a pane.
    fn is_free(&self, at: [f64; 2], outer: f64) -> bool {
        let clear =
            |to: [f64; 2], reach: f64| (to[0] - at[0]).hypot(to[1] - at[1]) > outer + reach + GAP;
        let of_panes = self.panes.iter().filter(|p| !self.seated(&p.name));
        let mut spots = of_panes.flat_map(|p| {
            let [x, z] = space::right(p.yaw).map(|v| v * p.size[0] / 2.0);
            [-1.0, 0.0, 1.0].map(|k| [p.at[0] + k * x, p.at[1] + k * z])
        });
        let cube = self.cube.as_ref().map(crate::cube::Host::round);
        at[0].hypot(at[1]) <= self.radius()
            && cube.is_none_or(|(centre, reach)| clear(centre, reach * std::f64::consts::SQRT_2))
            && (self.cylinders.iter())
                .all(|c| clear(c.at, Cylinder::reach(c.size, c.seats.len()).1))
            && spots.all(|spot| clear(spot, 0.0))
    }

    /// Whether a cylinder shows over a circle of `radius` at `at`, or that
    /// over the cylinder, for the person where they stand.
    pub(crate) fn a_cylinder_covers(&self, at: [f64; 2], radius: f64) -> bool {
        let eye = [self.pose.x, self.pose.z];
        let seen = |at: [f64; 2], radius: f64| {
            let far = (at[0] - eye[0]).hypot(at[1] - eye[1]);
            (space::facing(eye, at), half_angle(radius, far))
        };
        let (yaw, half) = seen(at, radius);
        (self.cylinders.iter().filter(|c| c.goes.is_none())).any(|c| {
            let (other, wide) = seen(c.at, Cylinder::reach(c.size, c.seats.len()).1);
            turned(other - yaw).abs() < half + wide
        })
    }

    /// Whether something stands in the space and none of it shows.
    pub(crate) fn nothing_in_sight(&self) -> bool {
        let stands = !(self.panes.is_empty() && self.cylinders.is_empty() && self.cube.is_none());
        let cube =
            (self.cube.as_ref()).is_some_and(|host| host.view().mode() == crate::view::Mode::Use);
        stands
            && !cube
            && !self.in_pane()
            && self.cylinder_bounds().is_empty()
            && !self.cube_in_sight()
            && !self.panes.iter().any(|p| self.in_sight(p))
    }

    /// The cards of `cylinder` and their mirror images, clear until the
    /// first frame of its fade.
    pub(crate) fn cylinder_nodes(&self, cylinder: &Cylinder) -> Vec<Command> {
        let look = self.current_look();
        let free = Word::DropHere.text(Language::of_session());
        let nodes = (0..cylinder.seats.len()).flat_map(|i| {
            let id = cylinder.card(i);
            let reads = Uniform::Texture(NodeTexture { node: id.clone() });
            let fall = (crate::panes::PANE_FEATHER, crate::panes::PANE_FALL);
            [
                create(
                    &id,
                    NodeKind::Group,
                    PANES,
                    PropsUpdate {
                        size: Some(cylinder.size),
                        ..PropsUpdate::default()
                    },
                ),
                create(
                    &fill(&id),
                    NodeKind::Rect,
                    &id,
                    PropsUpdate {
                        size: Some(cylinder.size),
                        radius: Some(self.settings.value.style.radius),
                        input: Some(InputMode::Accept),
                        ..PropsUpdate::default()
                    },
                ),
                create(
                    &word(&id),
                    NodeKind::Text,
                    &id,
                    cylinder.word_at(&self.styled(), free),
                ),
                create(
                    &mirror(&id),
                    NodeKind::Shader,
                    MIRRORS,
                    PropsUpdate {
                        size: Some(crate::panes::mirror_size(cylinder.size)),
                        shader: Some(self.mirror_shader.clone()),
                        uniforms: Some(crate::panes::mirror_uniforms(reads, &look, fall)),
                        ..PropsUpdate::default()
                    },
                ),
            ]
        });
        let mut commands: Vec<Command> = nodes.collect();
        commands.extend(self.card_colours(cylinder));
        commands.extend(self.card_places(cylinder));
        commands
    }

    /// The colours of the cards in the glass of now.
    fn card_colours(&self, cylinder: &Cylinder) -> Vec<Command> {
        let glass = self.glass_now().opaque();
        let border = Border {
            width: 1.0,
            color: glass.edge_out,
        };
        let props = PropsUpdate {
            color: Some(glass.strong),
            border: Some(Some(border)),
            ..PropsUpdate::default()
        };
        let ink = PropsUpdate {
            color: Some(glass.muted),
            ..PropsUpdate::default()
        };
        (0..cylinder.seats.len())
            .map(|i| cylinder.card(i))
            .flat_map(|id| {
                [
                    update(&fill(&id), props.clone()),
                    update(&word(&id), ink.clone()),
                ]
            })
            .collect()
    }

    /// The places of the cards now, and how much of them shows.
    fn card_places(&self, cylinder: &Cylinder) -> Vec<Command> {
        let opacity = cylinder.opacity(chora_kit::clock::now());
        let size = cylinder.size;
        let small = size[0] / crate::panes::mirror_size(size)[0];
        debug_assert!(small <= MIRROR_SCALE);
        let place = |i: usize| {
            let (at, yaw) = cylinder.place(i, BEHIND);
            let id = cylinder.card(i);
            let burnt = self.burnt.contains(&id);
            let props = |matrix| PropsUpdate {
                transform: Some(Transform::from_matrix(matrix)),
                opacity: Some(if burnt { 0.0 } else { opacity }),
                ..PropsUpdate::default()
            };
            [
                update(&id, props(space::pane_model(at, size, yaw))),
                update(
                    &mirror(&id),
                    props(space::mirror_model(&self.lens, at, size, yaw, small)),
                ),
            ]
        };
        (0..cylinder.seats.len()).flat_map(place).collect()
    }

    /// The places of all cards and their mirror images, for another lens.
    pub(crate) fn cylinder_places(&self) -> Vec<Command> {
        let places = |c| self.card_places(c);
        self.cylinders.iter().flat_map(places).collect()
    }

    /// Whether a cylinder turns, comes or goes and needs frames.
    pub(crate) fn cylinders_move(&self) -> bool {
        self.cylinders.iter().any(Cylinder::moves)
    }

    /// One frame of the cylinders that move: their cards, and the panes on
    /// their seats. One that faded out goes; its panes stay where they are.
    pub(crate) fn step_cylinders(&mut self) -> Result<(), ClientError> {
        let now = chora_kit::clock::now();
        let mut commands = Vec::new();
        for mut cylinder in std::mem::take(&mut self.cylinders) {
            if !cylinder.moves() {
                self.cylinders.push(cylinder);
                continue;
            }
            cylinder.step_to(now);
            if cylinder.gone(now) {
                commands.extend(removed(&cylinder));
                continue;
            }
            commands.extend(self.card_places(&cylinder));
            commands.extend(self.carry(&cylinder));
            self.cylinders.push(cylinder);
        }
        self.rt.conn.apply(commands)?;
        self.frame()
    }

    /// Takes the panes of `cylinder` along with their seats, but for one in
    /// the hand. One that is on its way to its seat goes on to where the
    /// seat is now.
    fn carry(&mut self, cylinder: &Cylinder) -> Vec<Command> {
        let mut commands = Vec::new();
        let held = self.moving.as_ref().map(|m| m.name.clone());
        for (i, seat) in cylinder.seats.iter().enumerate() {
            let name = seat
                .as_ref()
                .map(|s| &s.pane)
                .filter(|n| held.as_ref() != Some(n));
            let pane = name.and_then(|n| self.panes.iter().position(|p| p.name == *n));
            if let Some(k) = pane {
                (self.panes[k].at, self.panes[k].yaw) = cylinder.place(i, 0.0);
                commands.extend(self.placed(&self.panes[k]));
            }
        }
        commands
    }

    /// What changes on the cylinders with the frame: the cards whose back
    /// the camera sees hide, the seats of the panes that went are free, and
    /// the cards take the glass of now.
    pub(crate) fn cylinder_frame(&mut self) -> Vec<Command> {
        let eye = [self.pose.x, self.pose.z];
        let panes = &self.panes;
        let mut commands = Vec::new();
        for cylinder in &mut self.cylinders {
            for seat in &mut cylinder.seats {
                seat.take_if(|s| !panes.iter().any(|p| p.name == s.pane));
            }
            for i in 0..cylinder.seats.len() {
                let free = cylinder.seats[i].is_none();
                if free != cylinder.says_free[i] {
                    cylinder.says_free[i] = free;
                    let props = PropsUpdate {
                        visible: Some(free),
                        ..PropsUpdate::default()
                    };
                    commands.push(update(&word(&cylinder.card(i)), props));
                }
                let (at, yaw) = cylinder.place(i, BEHIND);
                let front = !space::shows_back(eye, at, yaw);
                if front == cylinder.fronts[i] {
                    continue;
                }
                cylinder.fronts[i] = front;
                let id = cylinder.card(i);
                commands.extend([mirror(&id), id].map(|id| {
                    let visible = Some(front);
                    let props = PropsUpdate {
                        visible,
                        ..PropsUpdate::default()
                    };
                    update(&id, props)
                }));
            }
        }
        commands
    }

    /// The cards and the notes take the glass of now once it changed, as
    /// with dark mode.
    pub(crate) fn recolour(&mut self) -> Result<(), ClientError> {
        let glass = Some(self.glass_now());
        if self.card_glass == glass {
            return Ok(());
        }
        self.card_glass = glass;
        let mut commands: Vec<Command> = (self.cylinders.iter())
            .flat_map(|c| self.card_colours(c))
            .collect();
        commands.extend(self.note_words(None)?);
        self.rt.conn.apply(commands)
    }

    /// Whether the camera is in a pane that sits on a cylinder, or on its
    /// way into one.
    pub(crate) fn in_a_seat(&self) -> bool {
        let inside = self.inside();
        let sits = |p: &crate::Pane| Some(&p.source) == inside.as_ref() && self.seated(&p.name);
        self.panes.iter().any(sits)
    }

    /// Whether the pane `name` has a seat.
    pub(crate) fn seated(&self, name: &str) -> bool {
        self.cylinder_of(name).is_some()
    }

    /// The size that the pane `name` had before it took its seat.
    pub(crate) fn size_off_the_seat(&mut self, name: &str) -> Option<&mut [f64; 2]> {
        (self.cylinders.iter_mut())
            .flat_map(|c| c.seats.iter_mut().flatten())
            .find(|s| s.pane == name)
            .map(|s| &mut s.was)
    }

    /// The cylinder that the pane `name` sits on.
    pub(crate) fn cylinder_of(&self, name: &str) -> Option<&Cylinder> {
        self.cylinders.iter().find(|c| c.seat_with(name).is_some())
    }

    /// The pane `name` leaves its seat, if it has one: it goes elsewhere.
    /// Answers the size that it had before.
    pub(crate) fn stand_up(&mut self, name: &str) -> Option<[f64; 2]> {
        let mut seats = self.cylinders.iter_mut().flat_map(|c| &mut c.seats);
        seats
            .find_map(|seat| seat.take_if(|s| s.pane == name))
            .map(|s| s.was)
    }

    /// The pane `name` has the seat `at` from now on, and had the size
    /// `was` before.
    pub(crate) fn sit(&mut self, name: &str, (k, i): Seat, was: [f64; 2]) {
        let was = self.stand_up(name).unwrap_or(was);
        let pane = name.to_owned();
        self.cylinders[k].seats[i] = Some(Sitter { pane, was });
    }

    /// The places of the free seats, their sizes and yaws: a new pane keeps
    /// clear of them.
    pub(crate) fn free_seats(&self) -> Vec<([f64; 2], [f64; 2], f64)> {
        let of = |c: &Cylinder| {
            let free = (0..c.seats.len()).filter(|&i| c.seats[i].is_none());
            free.map(|i| {
                let (at, yaw) = c.place(i, 0.0);
                (at, c.size, yaw)
            })
            .collect::<Vec<_>>()
        };
        self.cylinders.iter().flat_map(of).collect()
    }

    /// The seat for the pane `name` dropped at the point `at` of the
    /// output: the one under the pointer when it is free or its own, else
    /// the free one nearest the front of that cylinder.
    pub(crate) fn seat_under(&self, name: &str, at: [f64; 2]) -> Option<Seat> {
        let hit = |c: &Cylinder, i: usize| {
            let (place, yaw) = c.place(i, 0.0);
            let size = [c.size[0] + GAP, c.size[1]];
            let front = !space::shows_back([self.pose.x, self.pose.z], place, yaw);
            (space::hit(&self.lens, &self.pose, at, place, size, yaw))
                .filter(|_| front && c.goes.is_none())
                .map(|(far, _)| far)
        };
        let (k, i, _) = (self.cylinders.iter().enumerate())
            .flat_map(|(k, c)| (0..c.seats.len()).map(move |i| (k, i, hit(c, i))))
            .filter_map(|(k, i, far)| Some((k, i, far?)))
            .min_by(|a, b| a.2.total_cmp(&b.2))?;
        let cylinder = &self.cylinders[k];
        if cylinder.seats[i].as_ref().is_none_or(|s| s.pane == name) {
            return Some((k, i));
        }
        let free = cylinder.free([self.pose.x, self.pose.z])?;
        Some((k, free))
    }

    /// The pane `i` takes `seat`, gliding there from where it shows now.
    pub(crate) fn take_seat(&mut self, i: usize, seat: Seat) -> Result<(), ClientError> {
        let name = self.panes[i].name.clone();
        self.sit(&name, seat, self.panes[i].size);
        self.panes[i].placed = true;
        let size = self.seated_size(i, seat);
        self.glide_sized(i, self.seat_place(seat), size)?;
        self.frame()
    }

    /// Keeps the pane `name` outside the ring of the cards on the way to its
    /// seat, `e` of the `path` done: turned against the card, the pane would
    /// go through it, and the card would cover a strip of it. One that comes
    /// from inside the ring comes out as evenly as it glides.
    pub(crate) fn outside_the_ring(
        &self,
        name: &str,
        path: &[crate::LiftStep],
        e: f64,
        commands: &mut [Command],
    ) {
        let ring = self.cylinder_of(name);
        let pane = self.panes.iter().find(|p| p.name == name);
        let (Some(ring), Some(pane)) = (ring, pane) else {
            return;
        };
        let node = pane.node();
        let outside = |props: &PropsUpdate| ring.outside(props, pane.at, pane.yaw);
        let start = path.iter().find(|(id, ..)| *id == node);
        let start = start.and_then(|(_, from, _)| outside(from)).unwrap_or(0.0);
        let now = commands.iter().find_map(|command| match command {
            Command::Update { id, props } if *id == node => outside(props),
            _ => None,
        });
        let short = start.min(0.0) * (1.0 - e) - now.unwrap_or(0.0);
        if short <= 0.0 {
            return;
        }
        for command in commands {
            if let Command::Update { props, .. } = command
                && let Some(transform) = &mut props.transform
            {
                let mut m = *transform.matrix();
                m[12] -= pane.yaw.sin() * short;
                m[14] -= pane.yaw.cos() * short;
                *transform = Transform::from_matrix(m);
            }
        }
    }

    /// The free seat that a pane which opens now takes: the next one of the
    /// cylinder that the person looks at.
    pub(crate) fn seat_ahead(&self) -> Option<Seat> {
        self.free_seat(self.cylinder_ahead()?).ok()
    }

    /// The pane `i` that just opened takes the next free seat of the
    /// cylinder ahead, unless its file places it: it is there at once, and
    /// the seat turns to the person. A pane whose `file` names a seat takes
    /// that one, and the cylinder stands still. Whether it has a seat.
    pub(crate) fn seat_new(
        &mut self,
        i: usize,
        file: Option<&PaneFile>,
    ) -> Result<bool, ClientError> {
        let (name, was) = (self.panes[i].name.clone(), self.panes[i].size);
        let kept = (file.and_then(|f| f.seat.as_ref())).and_then(|s| self.seat_in_file(s));
        if kept.is_none() && (self.panes[i].placed || self.seated(&name)) {
            return Ok(self.seated(&name));
        }
        let Some(seat) = kept.or_else(|| self.seat_ahead()) else {
            return Ok(false);
        };
        self.sit(&name, seat, was);
        let size = self.seated_size(i, seat);
        let (at, yaw) = self.seat_place(seat);
        let pane = &mut self.panes[i];
        (pane.at, pane.yaw, pane.size, pane.placed) = (at, yaw, size, true);
        let pane = &self.panes[i];
        let mut commands = self.placed(pane);
        let window = (pane.window().filter(|_| pane.attached)).map(str::to_owned);
        commands.extend(window.map(|s| self.asks_to_fill(&s, size)));
        commands.extend(self.note_words(Some(i))?);
        self.rt.conn.apply(commands)?;
        if kept.is_none() {
            self.show_new_seat(seat);
        }
        Ok(true)
    }

    /// The size of the pane `i` on `seat`: a window of the construct fills
    /// it, any other pane keeps its form.
    fn seated_size(&self, i: usize, (k, _): Seat) -> [f64; 2] {
        let (pane, fits) = (&self.panes[i], self.cylinders[k].size);
        if pane.window().is_some() && pane.attached {
            fits
        } else {
            fitted(pane.size, fits)
        }
    }

    /// The centre and the yaw of the seat of the pane `name` now.
    pub(crate) fn seat_of(&self, name: &str) -> Option<([f64; 2], f64)> {
        let of = |c: &Cylinder| Some(c.place(c.seat_with(name)?, 0.0));
        self.cylinders.iter().find_map(of)
    }

    /// The same once the turn of its cylinder ended: where a flight into
    /// the pane goes.
    pub(crate) fn seat_at_rest(&self, name: &str) -> Option<([f64; 2], f64)> {
        let of = |c: &Cylinder| Some(c.place_at_rest(c.seat_with(name)?));
        self.cylinders.iter().find_map(of)
    }

    /// The centre and the yaw of a pane on `seat` now.
    pub(crate) fn seat_place(&self, (k, i): Seat) -> ([f64; 2], f64) {
        self.cylinders[k].place(i, 0.0)
    }

    /// The next free seat of the cylinder `k` for the person.
    pub(crate) fn free_seat(&self, k: usize) -> Result<Seat, ClientError> {
        let stands = self.target();
        (self.cylinders[k].free([stands.x, stands.z]))
            .map(|i| (k, i))
            .ok_or_else(|| refuse("every seat of the cylinder is taken"))
    }

    /// The cylinder `name`, or without a name the one that the person looks
    /// at, else the last one.
    pub(crate) fn cylinder_named(&self, name: Option<&str>) -> Result<usize, ClientError> {
        let stands = |c: &Cylinder| c.goes.is_none();
        let found = match name {
            Some(name) => (self.cylinders.iter()).position(|c| c.name == name && stands(c)),
            None => (self.cylinder_ahead()).or_else(|| self.cylinders.iter().rposition(stands)),
        };
        found.ok_or_else(|| match name {
            Some(name) => refuse(format!("no cylinder {name:?}")),
            None => refuse("no cylinder stands in the space; geometry.spawn makes one"),
        })
    }

    /// `geometry.seat`: the pane goes to the free seat nearest the front of
    /// a cylinder, which turns that seat to the person.
    pub(crate) fn seat_method(&mut self, params: &SeatPane) -> Result<Value, ClientError> {
        let i = self.pane_named(&params.pane).map_err(ClientError::Rpc)?;
        let k = self.cylinder_named(params.name.as_deref())?;
        self.leave_for_the_space()?;
        let seat = self.free_seat(k)?;
        self.take_seat(i, seat)?;
        self.show_seat(seat);
        Ok(json!({"name": self.cylinders[k].name, "seat": seat.1}))
    }

    /// `seat` turns to the person.
    pub(crate) fn show_seat(&mut self, (k, i): Seat) {
        self.stepped_out = None;
        let stands = self.target();
        self.cylinders[k].show(i, [stands.x, stands.z]);
    }

    /// The seat that something new just took turns to the person, but not
    /// while they are in a program on a seat: it would turn away from them.
    pub(crate) fn show_new_seat(&mut self, seat: Seat) {
        if !self.in_a_seat() {
            self.show_seat(seat);
        }
    }

    /// The seat of the pane `i`, which the camera is about to fly into,
    /// turns to the person.
    pub(crate) fn show_seat_of(&mut self, i: usize) {
        let name = &self.panes[i].name;
        let mut cylinders = self.cylinders.iter().enumerate();
        let seat = cylinders.find_map(|(k, c)| Some((k, c.seat_with(name)?)));
        if let Some(seat) = seat {
            self.show_seat(seat);
        }
    }

    /// The camera in a pane on the cylinder `k`, which turns, goes to the
    /// pane that comes to the front, and steps back before a free seat: no
    /// program stays flat before the person while its seat goes.
    fn go_with_the_turn(&mut self, k: usize) -> Result<(), ClientError> {
        let Some(inside) = self.inside() else {
            return Ok(());
        };
        let cylinder = &self.cylinders[k];
        let front = cylinder.front(&self.target());
        let of = |source: &str| {
            let name = &self.panes.iter().find(|p| p.source == source)?.name;
            cylinder.seat_with(name)
        };
        if of(&inside).is_none_or(|seat| seat == front) {
            return Ok(());
        }
        let next = (cylinder.seats[front].as_ref())
            .and_then(|s| self.panes.iter().position(|p| p.name == s.pane));
        let Some(next) = next else {
            self.fly_out()?;
            self.stepped_out = None;
            return Ok(());
        };
        let turn = cylinder
            .turn
            .map(|turn| turn.duration().as_secs_f64() * 1000.0);
        let ms = turn.unwrap_or(crate::FLY_MS);
        self.fly_in_for(next, ms)
    }

    /// `geometry.turn`.
    pub(crate) fn turn_method_of(&mut self, params: &TurnBy) -> Result<Value, ClientError> {
        let k = self.cylinder_named(params.name.as_deref())?;
        self.turn_cylinder(k, params.by)?;
        Ok(json!({"name": self.cylinders[k].name}))
    }

    /// Turns the cylinder `k` on by `by` seats, to the right for more than
    /// none, as a turn of the cube goes. The pane at the front is then the
    /// one ahead, not the one that the person stepped out of.
    pub(crate) fn turn_cylinder(&mut self, k: usize, by: i32) -> Result<(), ClientError> {
        self.stepped_out = None;
        let cylinder = &mut self.cylinders[k];
        let most = i32::try_from(cylinder.seats.len() / 2).unwrap_or(1);
        let by = f64::from(by.clamp(-most, most));
        if by != 0.0 {
            cylinder.turn_to(cylinder.aim + by * cylinder.step(), by.abs());
        }
        self.go_with_the_turn(k)
    }

    /// Turns the cylinder that the person looks at by `by` seats.
    pub(crate) fn turn_ahead(&mut self, by: i32) -> Result<(), ClientError> {
        (self.cylinder_ahead()).map_or(Ok(()), |k| self.turn_cylinder(k, by))
    }

    /// `geometry.despawn`: the cylinder fades out, and its panes stay in
    /// the space.
    pub(crate) fn despawn_method(&mut self, params: &Despawn) -> Result<Value, ClientError> {
        let k = self.cylinder_named(params.name.as_deref())?;
        self.close_cylinder(k)?;
        Ok(json!({"name": self.cylinders[k].name}))
    }

    /// The cylinder that the person looks at goes, as the cube does by the
    /// same key and hint.
    pub(crate) fn close_ahead(&mut self) -> Result<(), ClientError> {
        (self.cylinder_ahead()).map_or(Ok(()), |k| self.close_cylinder(k))
    }

    /// Cylinder `k` fades out, and its panes stay in the space.
    fn close_cylinder(&mut self, k: usize) -> Result<(), ClientError> {
        self.cylinders[k].goes = Some(chora_kit::clock::now());
        self.cylinders[k].seats.fill_with(|| None);
        self.regrab()
    }

    /// Removes every cylinder at once: another space comes.
    pub(crate) fn drop_cylinders(&mut self) -> Vec<Command> {
        let gone = std::mem::take(&mut self.cylinders);
        gone.iter().flat_map(removed).collect()
    }

    /// The cylinder that the person looks at: the one whose middle lies
    /// nearest the line of sight, unless the cube lies nearer to it and
    /// does not stand behind the cylinder.
    pub(crate) fn cylinder_ahead(&self) -> Option<usize> {
        let pose = self.target();
        let aside = |at: [f64; 2]| turned(space::facing([pose.x, pose.z], at) - pose.yaw).abs();
        let (k, off) = (self.cylinders.iter().enumerate())
            .filter(|(_, c)| c.goes.is_none())
            .map(|(k, c)| (k, aside(c.at)))
            .min_by(|a, b| a.1.total_cmp(&b.1))?;
        let nearer = |cube: &crate::cube::Host| {
            let (at, _) = cube.round();
            aside(at) <= off && !self.stands_behind(at, &self.cylinders[k])
        };
        (off < AIMED && !self.cube.as_ref().is_some_and(nearer)).then_some(k)
    }

    /// Whether the seats of a cylinder stand between the person and `at`.
    fn stands_behind(&self, at: [f64; 2], cylinder: &Cylinder) -> bool {
        let pose = self.target();
        let along = |p: [f64; 2]| {
            let off = turned(space::facing([pose.x, pose.z], p) - pose.yaw);
            (off, space::depth(&pose, p))
        };
        let seats = (0..cylinder.seats.len()).map(|i| along(cylinder.place(i, 0.0).0));
        let (left, right) = seats.fold((f64::MAX, f64::MIN), |(l, r), (off, _)| {
            (l.min(off), r.max(off))
        });
        let (off, depth) = along(at);
        (left..=right).contains(&off) && depth > along(cylinder.at).1
    }

    /// What a pane in the hand passes before, for each cylinder that shows:
    /// its box on the screen, and the depth of its nearest corner.
    pub(crate) fn cylinder_bounds(&self) -> Vec<([f64; 4], f64)> {
        let bounds = |c| self.bounds_of(c);
        self.cylinders.iter().filter_map(bounds).collect()
    }

    /// The box of a cylinder on the screen and the depth of its nearest
    /// corner; none when it goes or does not show.
    fn bounds_of(&self, c: &Cylinder) -> Option<([f64; 4], f64)> {
        let seats = (0..c.seats.len()).map(|i| c.place(i, 0.0));
        let all = (seats.clone())
            .filter_map(|(at, yaw)| space::screen_box(&self.lens, &self.pose, at, c.size, yaw))
            .reduce(|a, b| {
                [
                    a[0].min(b[0]),
                    a[1].min(b[1]),
                    a[2].max(b[2]),
                    a[3].max(b[3]),
                ]
            })?;
        let corners = seats.flat_map(|(at, yaw)| {
            let [x, z] = space::right(yaw).map(|v| v * c.size[0] / 2.0);
            [-1.0, 1.0].map(|k| space::depth(&self.pose, [at[0] + k * x, at[1] + k * z]))
        });
        let nearest = corners.fold(f64::MAX, f64::min);
        let shows = all[0] < self.lens.w && all[2] > 0.0 && nearest > 0.0;
        (shows && c.goes.is_none()).then_some((all, nearest))
    }

    /// The cube and the cylinders that show, without the one that the pane
    /// `name` sits on: the box of each on the screen and the depth of its
    /// nearest point.
    pub(crate) fn solids(&self, name: &str) -> Vec<([f64; 4], f64)> {
        let sits_on = |c: &Cylinder| c.seats.iter().flatten().any(|s| s.pane == name);
        let cube = self.cube.as_ref().and_then(|host| {
            let (centre, reach) = host.round();
            let shows = host.screen_box(&self.lens, &self.pose)?;
            Some((shows, space::depth(&self.pose, centre) - reach))
        });
        (self.cylinders.iter())
            .filter(|c| !sits_on(c))
            .filter_map(|c| self.bounds_of(c))
            .chain(cube)
            .collect()
    }

    /// A press on a card turns its seat to the person, and a turn key the
    /// cylinder that the person looks at; whether the event was for one.
    /// Beside a cube a press on a pane goes through it to the card, and is
    /// for the pane.
    pub(crate) fn cylinder_input(&mut self, event: &Event) -> Result<bool, ClientError> {
        if let Event::InputKey {
            binding,
            state: PressState::Pressed,
            .. // injected: the runtime drops an injected binding key unless it accepts them
        } = event
            && let Some(&crate::Grab::Turn(by)) = self.rt.action(binding)
            && let Some(k) = self.cylinder_ahead()
        {
            return self.turn_cylinder(k, by).map(|()| true);
        }
        let Event::PointerPressed { node, injected, .. } = event else {
            return Ok(false);
        };
        let Some(seat) = card_of(&self.cylinders, node) else {
            return Ok(false);
        };
        if self.press_on_a_pane(event)? {
            return Ok(true);
        }
        if !*injected || self.rt.accepts_injected() {
            self.show_seat(seat);
            self.go_with_the_turn(seat.0)?;
        }
        Ok(true)
    }

    /// Whether `node` is the card of a seat.
    pub(crate) fn is_card(&self, node: &str) -> bool {
        card_of(&self.cylinders, node).is_some()
    }

    /// The cylinders for `construct.list`.
    pub(crate) fn cylinder_list(&self) -> Vec<Value> {
        (self.cylinders.iter())
            .map(|c| {
                let name = |seat: &Option<Sitter>| seat.as_ref().map(|s| s.pane.clone());
                let seats: Vec<_> = c.seats.iter().map(name).collect();
                json!({"name": c.name, "shape": "cylinder", "at": c.at, "seats": seats,
                    "front": c.front(&self.target()), "turning": c.turn.is_some()})
            })
            .collect()
    }
}

/// The commands that remove the cards of a cylinder.
fn removed(cylinder: &Cylinder) -> Vec<Command> {
    let ids = (0..cylinder.seats.len()).map(|i| cylinder.card(i));
    ids.flat_map(|id| [mirror(&id), id])
        .map(|id| Command::Remove { id, to: None })
        .collect()
}

/// The size of a pane of `size` that fits whole on a seat of `seat`.
fn fitted(size: [f64; 2], seat: [f64; 2]) -> [f64; 2] {
    let scale = (seat[0] / size[0]).min(seat[1] / size[1]);
    size.map(|side| (side * scale).round())
}
