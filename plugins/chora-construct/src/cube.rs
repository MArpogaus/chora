//! The cube (D69 step 10, D76): the construct adds virtual outputs,
//! starts one window manager on them as its child and shows each output
//! on a face of a cube in its 3D context. A face forwards the pointer
//! into its output, so the windows on it take clicks; it forwards
//! nothing while the cube turns, and hides while it looks away. The
//! cube steps back during a turn, so that its edge stays in view. When
//! the window manager ends, or does not connect in time, the outputs and
//! the cube go.

mod aside;
mod construct;
mod hand;
mod lay;
mod role;
mod shape;
mod slots;
mod start;

use std::{
    collections::BTreeSet,
    f64::consts::{FRAC_PI_2, PI, TAU},
    process::Child,
    sync::LazyLock,
    time::{Duration, Instant},
};

use chora_kit::{
    float::{self, Floating},
    geometry::{Geometry, Matrix, Turn},
    modes::{Act, View},
    words::Language,
};
use chora_scene::NodeKind;

pub(crate) use self::aside::Aside;
pub(crate) use self::shape::Spawn;
use super::{
    ClientError, Command, Construct, FLY_MS, FLY_OUT_MS, PANES, Pose, PropsUpdate, RpcError,
    Transform, create, faces::Health, update,
};

use self::start::{Tail, launch};

/// The group of the cube in the camera group, and the prefix of a face.
pub(crate) const CUBE: &str = "construct-cube";
/// A turn of this length or longer is a slide: it starts at rest too.
const SLIDE: Duration = Duration::from_secs(1);
/// The height of the face label.
const LABEL_HIGH: f64 = 32.0;
/// The prefix of every node of the cube: its faces and the planes of
/// its floating windows.
pub(crate) const CUBE_PREFIX: &str = "construct-cube-";
const FACE: &str = "construct-cube-face-";
/// The lit edge of the face under the pointer in navigate mode, and how
/// far it lies in front of the face.
const EDGE: &str = "construct-cube-edge";
const EDGE_WIDTH: f64 = 2.0;
const EDGE_LIFT: f64 = 1.0;
/// The glow around the lit edge: its node, its strength, and how long the
/// edge and the glow take to go out.
const EDGE_GLOW: &str = "construct-cube-edge-glow";
/// The edges of the cube and their glow, which a burn hides with the
/// first face (dm-3).
pub(crate) const EDGES: [&str; 2] = [EDGE, EDGE_GLOW];
pub(crate) const LIT_GLOW: f64 = 0.35;
pub(crate) const EDGE_OUT: f64 = 120.0;
/// How far the pointer moves at most between the press and the release
/// of a click on a face or on a pane beside the cube.
pub(crate) const CLICK: f64 = 8.0;
/// How long a quarter turn takes, by default.
pub(crate) const TURN: Duration = Duration::from_millis(360);
/// How long the cube takes to settle on a face after a drag.
pub(crate) const SETTLE: Duration = Duration::from_millis(320);
/// How fast a flick is, in widths of the view per second.
pub(crate) const FLICK: f64 = 1.5;
/// The plain fill of a face whose window manager is not up, and how far
/// it lies in front of the face.
const FILL: &str = "construct-cube-fill-";
const FILL_LIFT: f64 = 0.5;
/// How often the construct looks whether a starting manager exited.
const POLL: Duration = Duration::from_millis(100);
/// How far the cube turns off square toward the next face when it
/// stands back, in radians: 22 degrees, so that the next face
/// shows as a sliver of 25 px or more, enough to know it by.
pub(crate) const REST: f64 = 22.0 * std::f64::consts::PI / 180.0;
/// Which way the cube turns more for the angle at which the eye sees its
/// centre, so that it shows the same side as before it moved aside.
const LEAN: f64 = -1.0;
/// The mirror image of a face in the floor.
const MIRROR: &str = "construct-cube-mirror-";
/// The most faces: the side faces of a cube.
pub(crate) const FACES: usize = 4;
/// The most that a window lifts off its face to clear the planes of a
/// neighbour face, and the room it keeps from them.
const CLEAR_CAP: f64 = 2.0 * float::LIFT;
const CLEAR_GAP: f64 = 8.0;
/// How far the cube stands back in navigate mode, in focal lengths: the
/// front face shows at 1 / (1 + STAND) of its size. Far enough that the
/// next face shows at the rest pose: the eye is farther than the half
/// width over the sine of `REST` from the centre.
const STAND: f64 = 2.0;

/// The cube that the construct hosts: its outputs in face order, the
/// process of the window manager, where it stands and how it is turned.
pub(crate) struct Host {
    outputs: Vec<String>,
    /// The window manager, how it was started, when, the last line it
    /// wrote to its error output, and the health of each face.
    child: Option<Child>,
    command: String,
    program: String,
    name: String,
    since: Instant,
    tail: Tail,
    health: Vec<Health>,
    /// The geometry of the faces (D76): the cube, or another shape of
    /// `geometry.spawn`; and the number of places a turn goes round, one
    /// per face of the cube, one per slot of another shape.
    shape: Box<dyn Geometry>,
    slots: usize,
    /// The blur of the space behind the geometry, in logical pixels: the
    /// backdrop of a cylinder.
    blur: Option<f64>,
    /// The panes on the slots after the faces, from `geometry.spawn`.
    panes: Vec<slots::SlotPane>,
    /// How far the faces bend from the cube toward a cylinder (dm-13),
    /// 0 to 1, the running morph, whether the nodes of the slots have a
    /// mesh now, and the fade of the panes as they come.
    bend: f64,
    morph: Option<shape::Morph>,
    curved: bool,
    fade: Option<shape::Morph>,
    /// The fade-in of the backdrop and the wallpaper of a cylinder, made
    /// anew with each spawn (dj1-16).
    backdrop: Option<shape::Morph>,
    /// How long the last turn by a key or a method took (`cube.list`).
    turn_ms: Option<u64>,
    /// The centre on the ground, (x, z), and the yaw of the cube: face 0
    /// looks back along it.
    at: [f64; 2],
    yaw: f64,
    /// The face at the front, the angle and the running turn.
    front: usize,
    angle: f64,
    turn: Option<Turn>,
    /// Whether each face shows, as last sent, and the eye in the space of
    /// the cube then.
    shown: Vec<bool>,
    /// The opacity that each face has below its fill.
    bared: Vec<f64>,
    seen_from: [f64; 3],
    /// The mode of the view (K4), how far the cube stands back in
    /// navigate mode, the part of that way it stands at now, 0 to 1, and
    /// the running step.
    view: View,
    far: f64,
    stand: f64,
    /// How far the cube stands to the side of the view axis, so that
    /// its corners on the screen are centred on it, and how far it
    /// turns more, so that it still shows the same side to the eye.
    shift: f64,
    lean: f64,
    step: Option<Turn>,
    /// The pose that shows the front face at 1:1, and the window that
    /// had the keyboard before the step back.
    pub(crate) home: Pose,
    /// When the cube opened, until it has faded in (co-96).
    opened: Option<Instant>,
    fill: Fill,
    focus: Option<(String, usize)>,
    /// A turn that a person asked for during a turn took the place of
    /// the end of the running one; one such turn at most.
    queued: bool,
    /// A turn that a person asked for while a morph runs waits for its
    /// end (sh-78); one such turn at most.
    after_morph: Option<i32>,
    /// The window switcher of the faces shows, and has the binding of
    /// the step back.
    pub(crate) switching: bool,
    /// The floating windows of each face, the lowest first, while they
    /// float (`float.rs`), and when their planes go after they landed.
    floats: Vec<Option<Vec<Floating>>>,
    landing: Option<Instant>,
    /// The face under the pointer, the press of the pointer on a face
    /// in navigate mode, and the binding that steps back while the
    /// construct holds it.
    hover: Option<usize>,
    lit: Option<usize>,
    press: Option<Press>,
    live: Option<Live>,
    step_back_key: Option<String>,
    /// The faces whose window manager owes an answer, when the construct
    /// asks again, and the faces that stay flat until the cube rests.
    owing: BTreeSet<usize>,
    again: Option<Instant>,
    denied: BTreeSet<usize>,
    /// The front face and the turning that the event of the cube role
    /// told last.
    told: Option<chora_kit::cube::Turned>,
    /// The window of a pane that the give key of the face manager puts
    /// into the face at the front once that manager can place it (co-79
    /// r7, `put`).
    pub(crate) put_later: Option<crate::put::Put>,
    /// The drops onto a face whose manager cannot place the window yet
    /// (rcrr11-1).
    pub(crate) drops_later: Vec<crate::stand::LateDrop>,
}

/// The slot of the geometry of the kit that shows face `i`: the slots of
/// its ring of `ring` run the other way round.
fn mirrored(i: usize, ring: usize) -> usize {
    if i < ring { (ring - i) % ring } else { i }
}

/// The id of the plain fill of face `i`.
fn fill_id(i: usize) -> String {
    format!("{FILL}{i}")
}

/// The plain fill over the faces: it stays until the window manager shows
/// something on them, as a connected one has not drawn yet and its empty
/// outputs are black, and then fades out over the pictures.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Fill {
    Stays,
    Fades(Instant),
    Gone,
}

/// The opacity of a picture below its fill of opacity `fill`, both in a
/// cube of opacity `cube`: together they cover as much as the cube does
/// and the fill gives way to the picture evenly. The core multiplies the
/// opacity of a group into each node, so a whole picture would show
/// through the fill, black before the manager draws, and jump with it.
fn under_fill(cube: f64, fill: f64) -> f64 {
    if fill >= 1.0 {
        return 0.0;
    }
    (1.0 - fill) / (1.0 - cube * fill)
}

/// A press on a face in navigate mode: the face, where the pointer was at
/// the press, whether the pointer went farther than a click does, and
/// whether the cube turned then: a drag catches it, and a click is none.
#[derive(Clone)]
struct Press {
    face: usize,
    /// The window whose floating plane took a press: the drag pulls it out.
    window: Option<String>,
    start: [f64; 2],
    dragged: bool,
    catches: bool,
}

/// What a move of the pointer during a press on a face does.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Dragged {
    Nothing,
    /// The cube follows the hand: the drag so far in x.
    Yaw(f64),
    /// The drag of a plain press on the floating plane of a window pulls the window out.
    Pull(String),
}

/// A move of the pointer to `at` during a press: once it went farther
/// than a click, the cube follows the hand from the press, whatever is
/// under the pointer; a plain press on the floating plane of a
/// window pulls the window out instead (do-2, owner call 12-08).
fn drag_of(press: &mut Option<Press>, at: [f64; 2]) -> Dragged {
    let Some(press) = press else {
        return Dragged::Nothing;
    };
    let far = (at[0] - press.start[0]).hypot(at[1] - press.start[1]);
    press.dragged |= far > CLICK;
    if !press.dragged {
        return Dragged::Nothing;
    }
    match press.window.clone() {
        Some(window) => Dragged::Pull(window),
        None => Dragged::Yaw(at[0] - press.start[0]),
    }
}

/// The cube while the hand holds it: the angle at which its front face
/// rests, the angle where the hand took it, the width of the view, and the last positions of the hand for its speed, each
/// with the time of its input.
struct Live {
    base: f64,
    from: f64,
    width: f64,
    samples: Vec<(Duration, f64)>,
}

/// How far back the speed of the hand looks, and the least time that it
/// divides by.
const SAMPLED: Duration = Duration::from_millis(120);
const LEAST: f64 = 0.005;

impl Live {
    /// The speed of the hand at the input time `time` in widths per
    /// second, to the right positive; none when it rested. The times are
    /// those of the inputs, so a construct that handles the moves late
    /// sees the same speed.
    fn velocity(&self, time: Duration) -> f64 {
        let recent: Vec<&(Duration, f64)> = (self.samples.iter())
            .filter(|(at, _)| time.saturating_sub(*at) <= SAMPLED)
            .collect();
        let (Some(first), Some(last)) = (recent.first(), recent.last()) else {
            return 0.0;
        };
        let seconds = last.0.saturating_sub(first.0).as_secs_f64();
        (last.1 - first.1) / self.width / seconds.max(LEAST)
    }
}

/// The time of an input from the `time` of its event in milliseconds.
/// 0 means that the sender does not know it: then the time is that of
/// the handling, on the clock of the construct.
pub(crate) fn input_time(ms: u64) -> Duration {
    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    time_of(ms, START.elapsed())
}

/// `input_time` for a clock that stands at `elapsed`.
fn time_of(ms: u64, elapsed: Duration) -> Duration {
    match ms {
        0 => elapsed + Duration::from_millis(1),
        ms => Duration::from_millis(ms),
    }
}

/// The yaw of the cube for a drag of `dx` over a view `width` wide: the
/// whole width is one `step`, a quarter turn of the cube.
pub(crate) fn yaw_of(dx: f64, width: f64, step: f64) -> f64 {
    dx / width * step
}

/// By how many faces the cube turns when the hand lets go with the cube
/// at `yaw` off its face, moving at `velocity` widths per second (to the
/// right is positive): to the nearest face, `step` apart, and on to the
/// next one when the hand flicks.
pub(crate) fn settle_by(yaw: f64, velocity: f64, step: f64) -> i32 {
    let nearest = (-yaw / step).round();
    let towards = if velocity < 0.0 { 1.0 } else { -1.0 };
    let by = if velocity.abs() >= FLICK && nearest * towards < 1.0 {
        towards
    } else {
        nearest
    };
    #[allow(clippy::cast_possible_truncation, reason = "a few faces")]
    let by = by as i32;
    by
}

/// The face that the label names for the cube at `angle`: the nearest
/// one, of `faces` that stand `step` apart.
pub(crate) fn nearest_face(angle: f64, faces: usize, step: f64) -> usize {
    #[allow(clippy::cast_possible_truncation, reason = "a few faces")]
    let nearest = (-angle / step).round() as i32;
    next_front(0, nearest, faces)
}

/// How much of the front dot each of `faces` dots has at `angle`: the
/// face before the angle has the rest of what the next one has not yet.
pub(crate) fn dot_weights(angle: f64, faces: usize, step: f64) -> Vec<f64> {
    let place = -angle / step;
    let before = place.floor();
    #[allow(clippy::cast_possible_truncation, reason = "a few faces")]
    let before_face = next_front(0, before as i32, faces);
    let after_face = next_front(before_face, 1, faces);
    let mut weights = vec![0.0; faces];
    weights[before_face] += 1.0 - (place - before);
    weights[after_face] += place - before;
    weights
}

pub(crate) fn face_id(i: usize) -> String {
    format!("{FACE}{i}")
}

/// The id of the mirror image of face `i`.
pub(crate) fn mirror_id(i: usize) -> String {
    format!("{MIRROR}{i}")
}

/// The face of a node id of a face.
pub(crate) fn face_index(node: &str) -> Option<usize> {
    node.strip_prefix(FACE)?.parse().ok()
}

/// The window a press on `node` carries out of the cube: the window of a floating plane while the
/// cube rests stood back; a face or its fill turns the cube.
pub(crate) fn press_window(node: &str, rests: bool) -> Option<String> {
    super::float::plane_surface(node).filter(|_| rests)
}

/// The face of a node id of a face or of a floating plane on it.
pub(crate) fn face_of(node: &str) -> Option<usize> {
    face_index(node)
        .or_else(|| super::float::plane_face(node))
        .or_else(|| node.strip_prefix(FILL)?.parse().ok())
        .or_else(|| slots::slot_of_pane(node))
}

/// The transform of the cube group in the camera group: the space of the
/// cube, with y down, at `at` on the ground, turned by `yaw`.
fn placement([x, z]: [f64; 2], yaw: f64) -> Matrix {
    let (s, c) = yaw.sin_cos();
    [
        c, 0.0, -s, 0.0, 0.0, -1.0, 0.0, 0.0, s, 0.0, c, 0.0, x, 0.0, z, 1.0,
    ]
}

/// The face that is at the front after `by` quarter turns from `front`,
/// of `n` faces.
pub(crate) fn next_front(front: usize, by: i32, n: usize) -> usize {
    let n = i32::try_from(n).unwrap_or(1).max(1);
    let front = i32::try_from(front).unwrap_or(0).rem_euclid(n);
    #[allow(clippy::cast_sign_loss, reason = "rem_euclid of a positive n")]
    let next = (front + by.rem_euclid(n)).rem_euclid(n) as usize;
    next
}

/// How far the cube is in a turn at `angle` between faces `step` apart:
/// 0 at rest on a face, 1 half way to the next, 45 degrees on a cube.
fn turned(angle: f64, step: f64) -> f64 {
    let off = (angle / step - (angle / step).round()).abs();
    (PI * off).sin()
}

/// How far a ring of faces `step` apart, `reach` from its centre, steps
/// back at `angle`: nothing at rest, and half way to the next face enough
/// that the edge, 1 / cos(step / 2) times as far from the centre as a
/// face (sqrt(2) on a cube), stays as far as a face at rest, with a
/// margin.
fn step_back(angle: f64, step: f64, reach: f64) -> f64 {
    (reach * (1.0 / (step / 2.0).cos() - 1.0) * 1.1) * turned(angle, step)
}

const IDENTITY: Matrix = [
    1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
];

/// What the lit edge does in a frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Edge {
    /// Nothing: the edge is out and stays out.
    Off,
    /// The edge and its glow light face `face`; one pixel of the screen is
    /// `scale` units of the face.
    Lit { face: usize, scale: f64 },
    /// The pointer left: the edge goes out over `EDGE_OUT`.
    Fade,
    /// A turn or a step began: the edge goes out at once.
    Hide,
}

/// The product of two column-major matrices: `b` first, then `a`.
fn mul4(a: &Matrix, b: &Matrix) -> Matrix {
    let mut m = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            m[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    m
}

/// A floating window and its lift at full float.
type Lifted<'a> = (&'a Floating, f64);

/// The lift of a window of `width` wide faces at full float, `base` by
/// its place in the stack, grown until its plane clears the planes of
/// the windows across its left and its right edge, each with its own
/// base lift; at most `CLEAR_CAP`.
fn cleared(window: &Floating, base: f64, width: f64, (left, right): (&[Lifted], &[Lifted])) -> f64 {
    let [_, y, _, h] = window.rect;
    let level = |q: &Floating| q.rect[1] < y + h && y < q.rect[1] + q.rect[3];
    let past_left = |q: &Floating| -q.rect[0];
    let past_right = |q: &Floating| q.rect[0] + q.rect[2] - width;
    let reach = |reach: f64, others: &[Lifted], past: &dyn Fn(&Floating) -> f64| {
        (others.iter())
            .filter(|(q, lift)| level(q) && reach > *lift && past(q) > base)
            .map(|(q, _)| past(q) + CLEAR_GAP)
            .fold(base, f64::max)
    };
    let grown = reach(past_right(window), right, &past_left).max(reach(
        past_left(window),
        left,
        &past_right,
    ));
    grown.min(CLEAR_CAP.max(base))
}

impl Host {
    /// The client name of the window manager of the faces.
    pub(crate) fn client(&self) -> &str {
        super::names::client_of(&self.program)
    }

    /// Where the eye at `eye` on the ground is in the space of the cube.
    fn eye(&self, eye: [f64; 2]) -> [f64; 3] {
        let at = self.centre();
        let rel = [eye[0] - at[0], eye[1] - at[1]];
        let (s, c) = self.yaw.sin_cos();
        [rel[0] * c - rel[1] * s, 0.0, rel[0] * s + rel[1] * c]
    }

    /// How far the front face is from the eye of `pose`, along the view.
    pub(crate) fn front_depth(&self, pose: &Pose) -> f64 {
        super::space::depth(pose, self.centre()) - self.shape.reach()
    }

    /// How far the nearest corner of the ring is from the eye of `pose`,
    /// along the view: a cube seen at an angle has one before the middle of
    /// its front face.
    pub(crate) fn nearest_corner(&self, pose: &Pose) -> f64 {
        (0..self.slots)
            .flat_map(|i| {
                let (m, width) = (self.world(i), self.size_of(i)[0]);
                [0.0, width].map(|u| [m[0] * u + m[12], m[2] * u + m[14]])
            })
            .map(|at| super::space::depth(pose, at))
            .fold(f64::MAX, f64::min)
    }

    /// The width of a face.
    pub(crate) fn width(&self) -> f64 {
        self.shape.size_of(0)[0]
    }

    /// The size of the node of face `i`.
    pub(crate) fn size_of(&self, i: usize) -> [f64; 2] {
        self.shape.size_of(i)
    }

    /// The angle between two neighbour faces.
    pub(crate) fn step(&self) -> f64 {
        self.shape.step()
    }

    /// Whether the front face covers a pane at `at` for the eye of
    /// `pose`: the cube rests in use mode, where the face fills the view,
    /// and the pane is behind the face.
    pub(crate) fn covers(&self, pose: &Pose, at: [f64; 2]) -> bool {
        let rests = self.turn.is_none() && self.step.is_none() && self.stand <= 0.0;
        rests && self.view.forwards() && super::space::depth(pose, at) > self.front_depth(pose)
    }

    /// Face `i` of the cube at `angle`. The faces stand to the right in
    /// the order of their numbers, so that the next face comes from the
    /// right when a drag to the left turns the cube: the geometry of the
    /// kit puts them at the left, so the sides and the turn are mirrored.
    pub(crate) fn face_at(&self, i: usize, angle: f64) -> Matrix {
        self.shape.slot(mirrored(i, self.shape.ring()), -angle)
    }

    /// A plane lifted over face `i` at `angle`, as `Geometry::lifted`.
    pub(crate) fn lifted_at(&self, i: usize, angle: f64, at: [f64; 2], lift: f64) -> Matrix {
        self.shape
            .lifted(mirrored(i, self.shape.ring()), -angle, at, lift)
    }

    /// How squarely face `i` at `angle` looks at the eye.
    pub(crate) fn facing_at(&self, i: usize, angle: f64, eye: [f64; 3]) -> f64 {
        self.shape
            .facing(mirrored(i, self.shape.ring()), -angle, eye)
    }

    /// Whether face `i` at `angle` shows its front to the eye.
    pub(crate) fn faces_eye_at(&self, i: usize, angle: f64, eye: [f64; 3]) -> bool {
        self.shape
            .faces_eye(mirrored(i, self.shape.ring()), -angle, eye)
    }

    /// The angle at which face or slot `i` rests at the front.
    pub(crate) fn rest_angle(&self, i: usize) -> f64 {
        -self.shape.turn_of(mirrored(i, self.shape.ring()))
    }

    /// The angle at which the faces show: the angle of the turn, and the
    /// rest pose of a cube that stands back.
    pub(crate) fn drawn_angle(&self) -> f64 {
        self.angle - REST * self.step() / FRAC_PI_2 * self.stand + self.lean
    }

    /// The shadows of the cube on the floor, in the form of the shadows of
    /// panes: centre x and z, half width, and the lift with the yaw.
    pub(crate) fn shadows(&self, ground: f64) -> Vec<[f64; 4]> {
        let [x, z] = self.centre();
        let lift = (ground - self.size_of(0)[1] / 2.0).max(0.0);
        let face = self.world(0);
        let yaw = face[8].atan2(face[10]);
        let half = super::shadow_z(self.shape.reach(), self.faded_in());
        [yaw, yaw + FRAC_PI_2]
            .map(|yaw| [x, z, half, super::shadow_w(lift, yaw)])
            .to_vec()
    }

    /// Where the face label hangs: on the view axis at the bottom edge
    /// of the screen, 8 over the capsule of the hints (the label stands 8
    /// below the anchor and is 32 high), never in the middle of the
    /// screen (dm-1). `None` while the cube shows nowhere.
    pub(crate) fn label_anchor(&self, lens: &super::space::Lens, pose: &Pose) -> Option<[f64; 2]> {
        self.outline(lens, pose)?;
        let capsule = lens.h - chora_kit::glass::margin(lens.w) - chora_kit::glass::CAPSULE;
        Some([lens.w / 2.0, capsule - 8.0 - LABEL_HIGH - 8.0])
    }

    /// The place of face `i` in the camera group: the cube group over the
    /// face.
    pub(crate) fn world(&self, i: usize) -> Matrix {
        mul4(
            &placement(self.centre(), self.yaw),
            &self.face_at(i, self.drawn_angle()),
        )
    }

    /// The place of the mirror image of face `i` in the floor, `ground`
    /// below the eye, for a node of the face's size divided by its scale.
    pub(crate) fn mirror_world(&self, i: usize, ground: f64) -> Matrix {
        let mut flip = IDENTITY;
        flip[5] = -1.0;
        flip[13] = -2.0 * ground;
        let size = self.size_of(i);
        let k = size[0] / super::panes::mirror_size(size)[0];
        let mut scale = IDENTITY;
        scale[0] = k;
        scale[5] = k;
        mul4(&flip, &mul4(&self.world(i), &scale))
    }

    /// The opacity of the cube now: it fades in as it opens.
    fn faded_in(&self) -> f64 {
        self.opened.map_or(1.0, |at| {
            let ms = chora_kit::clock::since(at).as_secs_f64() * 1000.0;
            crate::camera::ease((ms / construct::OPEN_MS).min(1.0))
        })
    }

    /// The opacity of the cube while it fades in, else none.
    fn opening(&mut self) -> Option<f64> {
        let opacity = self.opened.map(|_| self.faded_in());
        self.opened = self.opened.filter(|_| self.faded_in() < 1.0);
        opacity
    }

    /// The opacity of the fill over a face that works.
    fn filled(&mut self) -> f64 {
        let Fill::Fades(start) = self.fill else {
            return if self.fill == Fill::Stays { 1.0 } else { 0.0 };
        };
        let k = chora_kit::clock::since(start).as_secs_f64() * 1000.0 / construct::OPEN_MS;
        if k >= 1.0 {
            self.fill = Fill::Gone;
            return 0.0;
        }
        1.0 - crate::camera::ease(k)
    }

    /// The centre of the cube on the ground and the reach of its faces: the
    /// circle that a flight round the cube keeps away from (co-95).
    pub(crate) fn round(&self) -> ([f64; 2], f64) {
        (self.centre(), self.shape.reach())
    }

    fn centre(&self) -> [f64; 2] {
        let back = step_back(self.angle, self.step(), self.shape.reach()) + self.stand * self.far;
        let (s, c) = self.yaw.sin_cos();
        [
            self.at[0] + s * back + c * self.shift,
            self.at[1] + c * back - s * self.shift,
        ]
    }

    /// The corners of the cube on the screen of `lens` and `pose`; none
    /// while a corner is behind the eye.
    fn corners(&self, lens: &super::space::Lens, pose: &Pose) -> Option<Vec<[f64; 2]>> {
        let mut corners = Vec::new();
        for i in 0..self.slots {
            let m = super::space::screen_matrix(lens, pose, &self.world(i));
            let [w, h] = self.size_of(i);
            for (u, v) in [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)] {
                if m[3] * u + m[7] * v + m[15] <= 1e-6 {
                    return None;
                }
                corners.push(super::space::project(&m, u, v));
            }
        }
        Some(corners)
    }

    /// The range of x that the cube covers on the screen, and its lowest
    /// y.
    fn outline(&self, lens: &super::space::Lens, pose: &Pose) -> Option<([f64; 2], f64)> {
        let corners = self.corners(lens, pose)?;
        let x = corners.iter().fold([f64::MAX, f64::MIN], |x, c| {
            [x[0].min(c[0]), x[1].max(c[0])]
        });
        let low = corners.iter().map(|c| c[1]).fold(f64::MIN, f64::max);
        (x[0] <= x[1]).then_some((x, low))
    }

    /// The box `[left, top, right, bottom]` that the cube covers on the
    /// screen.
    pub(crate) fn screen_box(&self, lens: &super::space::Lens, pose: &Pose) -> Option<[f64; 4]> {
        let corners = self.corners(lens, pose)?;
        let fold = |k: usize, f: fn(f64, f64) -> f64, from: f64| {
            corners.iter().map(|c| c[k]).fold(from, f)
        };
        Some([
            fold(0, f64::min, f64::MAX),
            fold(1, f64::min, f64::MAX),
            fold(0, f64::max, f64::MIN),
            fold(1, f64::max, f64::MIN),
        ])
    }

    /// Aims the cube that stands back: it moves sideways, across the
    /// view, until the corners that it covers on the screen are centred
    /// on the view axis, at the rest pose and in every turn. In use mode
    /// the face fills the view and nothing shifts.
    pub(crate) fn aim(&mut self, lens: &super::space::Lens, pose: &Pose) {
        self.shift = 0.0;
        self.lean = 0.0;
        if self.stand <= 0.0 {
            return;
        }
        for _ in 0..3 {
            self.centre_on_axis(lens, pose);
            let depth = super::space::depth(pose, self.centre()).max(1.0);
            self.lean = LEAN * self.shift.atan2(depth);
        }
        self.centre_on_axis(lens, pose);
    }

    /// Moves the cube sideways until its corners on the screen are
    /// centred on the view axis.
    fn centre_on_axis(&mut self, lens: &super::space::Lens, pose: &Pose) {
        let off = |host: &mut Self, shift: f64| {
            host.shift = shift;
            host.outline(lens, pose)
                .map(|([lo, hi], _)| lo.midpoint(hi) - lens.w / 2.0)
        };
        let limit = self.width();
        let mut shift = self.shift;
        for _ in 0..5 {
            let (Some(here), Some(next)) = (off(self, shift), off(self, shift + 1.0)) else {
                break;
            };
            let slope = next - here;
            if slope.abs() < 1e-9 {
                break;
            }
            shift = (shift - here / slope).clamp(-limit, limit);
        }
        self.shift = shift;
    }

    /// The updates of the cube at the angle now: its place, the transform
    /// of each face, whether it shows, sent on a change, and whether it
    /// forwards, which it does only while the cube rests.
    pub(crate) fn faces(&mut self, eye: [f64; 2], ground: f64) -> Vec<Command> {
        let eye = self.eye(eye);
        self.seen_from = eye;
        let opacity = self.opening();
        let filled = self.filled();
        let cube = opacity.unwrap_or(1.0);
        let mut commands = vec![update(
            CUBE,
            PropsUpdate {
                transform: Some(Transform::from_matrix(placement(self.centre(), self.yaw))),
                opacity,
                ..PropsUpdate::default()
            },
        )];
        for i in 0..self.outputs.len() {
            let shows = self.faces_eye_at(i, self.drawn_angle(), eye);
            let changed = self.shown.get(i) != Some(&shows);
            if let Some(slot) = self.shown.get_mut(i) {
                *slot = shows;
            }
            let up = self.health.get(i) == Some(&Health::Up);
            let fill = if up { filled } else { 1.0 };
            let under = under_fill(cube, fill);
            let bared = self.bared.get(i) != Some(&under);
            if let Some(slot) = self.bared.get_mut(i) {
                *slot = under;
            }
            let mesh = self.mesh_of(i, eye, 1.0);
            commands.push(update(
                &face_id(i),
                PropsUpdate {
                    transform: Some(Transform::from_matrix(self.face_at(i, self.drawn_angle()))),
                    visible: changed.then_some(shows),
                    forward: Some(up && self.view.forwards() && self.stand <= 0.0),
                    opacity: bared.then_some(under),
                    mesh: mesh.clone(),
                    ..PropsUpdate::default()
                },
            ));
            commands.push(update(
                &fill_id(i),
                PropsUpdate {
                    transform: Some(Transform::from_matrix(self.lifted_at(
                        i,
                        self.drawn_angle(),
                        [0.0, 0.0],
                        FILL_LIFT,
                    ))),
                    visible: Some(shows && fill > 0.0),
                    opacity: Some(fill),
                    mesh,
                    ..PropsUpdate::default()
                },
            ));
            commands.push(self.mirror(i, shows && self.stand > 0.0, ground));
            commands.extend(self.planes(i, shows));
        }
        commands.extend(self.slot_updates(eye));
        self.curved = self.bend > 0.0;
        commands
    }

    /// The update of the mirror image of face `i`: in place while it
    /// shows, which it does for a face that shows while the cube stands
    /// back.
    fn mirror(&self, i: usize, shows: bool, ground: f64) -> Command {
        let size = self.size_of(i);
        let k = size[0] / super::panes::mirror_size(size)[0];
        update(
            &mirror_id(i),
            PropsUpdate {
                transform: shows.then(|| Transform::from_matrix(self.mirror_world(i, ground))),
                visible: Some(shows),
                mesh: self.mesh_of(i, self.seen_from, k),
                ..PropsUpdate::default()
            },
        )
    }

    /// What the lit edge does now: it lights the face under the pointer
    /// while the cube rests in navigate mode, fades out when the pointer
    /// leaves, and is out at once when the cube turns or steps.
    pub(crate) fn edge_plan(&mut self) -> Edge {
        let face = self.lights();
        let was = std::mem::replace(&mut self.lit, face);
        match (face, was) {
            (Some(face), _) => Edge::Lit {
                face,
                scale: self.edge_scale(face),
            },
            (None, Some(_)) if self.rests() => Edge::Fade,
            (None, Some(_)) => Edge::Hide,
            (None, None) => Edge::Off,
        }
    }

    /// The face whose edge the pointer lights: the face under it while
    /// the cube rests in navigate mode.
    fn lights(&self) -> Option<usize> {
        let rests = self.rests() && !self.view.forwards() && self.bend <= 0.0;
        (self.hover).filter(|i| rests && self.shown.get(*i) == Some(&true))
    }

    /// Whether the pointer lights the edge of a face now.
    pub(crate) fn lights_edge(&self) -> bool {
        self.lights().is_some()
    }

    /// How many units of face `face` one pixel of the screen is at its
    /// middle: the distance of the eye over the focal length.
    fn edge_scale(&self, face: usize) -> f64 {
        let m = self.face_at(face, self.drawn_angle());
        let [w, h] = self.size_of(face);
        let centre = [0, 1, 2].map(|r| m[r] * w / 2.0 + m[4 + r] * h / 2.0 + m[12 + r]);
        let reach = (0..3)
            .map(|k| (centre[k] - self.seen_from[k]).powi(2))
            .sum::<f64>()
            .sqrt();
        let [w, h] = self.size_of(0);
        reach / super::space::Lens::new(w, h).focal
    }

    /// The health of face `i`.
    pub(crate) fn health_of(&self, face: usize) -> Health {
        self.health.get(face).cloned().unwrap_or(Health::Up)
    }

    /// Whether every face works.
    pub(crate) fn works(&self) -> bool {
        self.health.iter().all(|h| *h == Health::Up)
    }

    /// Whether the face at the front failed to start.
    pub(crate) fn front_failed(&self) -> bool {
        matches!(self.health.get(self.front), Some(Health::Failed(_)))
    }

    /// The display name of the window manager of the faces.
    pub(crate) fn manager_name(&self) -> &str {
        &self.name
    }

    /// Ends the window manager when the construct started it.
    fn end_manager(&mut self) {
        if let Some(child) = &mut self.child {
            end(child);
        }
    }

    /// The window manager connected: every face works.
    fn connected(&mut self) {
        self.health.fill(Health::Up);
    }

    /// The face fails, with a reason.
    fn fail(&mut self, reason: &str) {
        self.health.fill(Health::Failed(reason.to_owned()));
    }

    /// When the construct looks again at a manager that starts: at the
    /// end of its time, or soon, to see whether it exited.
    fn start_deadline(&self, now: Instant) -> Option<Instant> {
        let starting = self.health.contains(&Health::Starting);
        starting.then(|| (self.since + crate::faces::LIMIT).min(now + POLL))
    }

    /// Looks whether the manager that starts exited or is late; then its
    /// process ends, the faces fail, and the reason comes back.
    fn check_start(&mut self, language: Language, now: Instant) -> Option<String> {
        if !self.health.contains(&Health::Starting) {
            return None;
        }
        let exited = (self.child.as_mut()).is_some_and(|c| matches!(c.try_wait(), Ok(Some(_))));
        if exited {
            self.tail.settle();
        }
        let last = self.tail.last();
        let waited = now.saturating_duration_since(self.since);
        let reason = crate::faces::failure(language, &self.program, waited, exited, &last)?;
        self.end_manager();
        self.fail(&reason);
        Some(reason)
    }

    /// Starts the window manager again after it failed. Answers why it
    /// could not start.
    fn restart(&mut self, now: Instant) -> Result<(), String> {
        self.end_manager();
        let (child, tail) =
            launch(&self.command).map_err(|e| format!("cannot start {:?}: {e}", self.command))?;
        self.child = Some(child);
        self.tail = tail;
        self.since = now;
        self.health.fill(Health::Starting);
        self.fill = Fill::Stays;
        Ok(())
    }

    /// Whether the cube rests: no turn and no step runs.
    pub(crate) fn rests(&self) -> bool {
        self.turn.is_none() && self.step.is_none() && self.live.is_none() && self.morph.is_none()
    }

    /// The pointer is over a face, or over none.
    pub(crate) fn set_hover(&mut self, face: Option<usize>) -> bool {
        let changed = self.hover != face;
        self.hover = face;
        changed
    }

    /// The face under the pointer.
    pub(crate) fn hover(&self) -> Option<usize> {
        self.hover
    }

    /// A press on a face, or on the floating plane of a window on it, in
    /// navigate mode at a point of the screen. A click while the cube
    /// turns does nothing, and a drag then catches the cube, so that a
    /// second flick right after the first counts; a press during a step
    /// counts.
    pub(crate) fn press(&mut self, face: usize, window: Option<String>, at: [f64; 2]) {
        let catches = self.turn.is_some();
        self.press = self.live.is_none().then(|| Press {
            face,
            window: window.filter(|_| !catches),
            start: at,
            dragged: false,
            catches,
        });
    }

    /// The pointer moved to `at` during a press: once it went farther
    /// than a click, the cube follows the hand, a view `width` wide being
    /// a quarter turn, without a threshold and without lag. `time` is
    /// the time of the input of the move.
    pub(crate) fn drag(&mut self, at: [f64; 2], width: f64, time: Duration) -> Dragged {
        let dragged = drag_of(&mut self.press, at);
        if let Dragged::Yaw(dx) = dragged {
            let to_rest = if self.turn.take().is_some() {
                self.queued = false;
                self.rest_angle(self.front) - self.angle
            } else {
                0.0
            };
            let live = self.live.get_or_insert_with(|| Live {
                base: self.angle + (to_rest + PI).rem_euclid(TAU) - PI,
                from: self.angle,
                width,
                samples: Vec::new(),
            });
            live.samples
                .retain(|(t, _)| time.saturating_sub(*t) <= SAMPLED);
            live.samples.push((time, at[0]));
            let reach = 2.0 * width;
            self.angle = live.from + yaw_of(dx.clamp(-reach, reach), width, self.shape.step());
            self.view.act(Act::Turn(1));
        }
        dragged
    }

    /// The hand lets go: the cube settles on the nearest face over 320 ms,
    /// or goes on to the next one when the hand flicked: by its speed at
    /// the input time `released`, none when no release let it go.
    fn settle(&mut self, now: Instant, released: Option<Duration>) {
        let Some(live) = self.live.take() else {
            return;
        };
        let velocity = released.map_or(0.0, |time| live.velocity(time));
        let by = settle_by(self.angle - live.base, velocity, self.step());
        self.front = next_front(self.front, by, self.slots);
        let to = self.rest_angle(self.front);
        self.turn = Some(Turn::new(self.angle, to, now, SETTLE));
    }

    /// Forgets the press: after injected input during it, which is not
    /// the person. A cube that the hand held settles.
    pub(crate) fn forget_press(&mut self, now: Instant) {
        self.press = None;
        self.settle(now, None);
    }

    /// The release of a press, with the time of its input: the cube
    /// settles if the hand held it, and the face of a click, a press that
    /// did not move, comes back.
    pub(crate) fn release(&mut self, now: Instant, time: Duration) -> Option<usize> {
        let press = self.press.take()?;
        self.settle(now, Some(time));
        (!press.dragged && !press.catches).then_some(press.face)
    }

    /// The binding that steps back, while the construct holds it.
    pub(crate) fn step_back_key(&self) -> Option<&str> {
        self.step_back_key.as_deref()
    }

    /// Sets the binding that steps back; answers whether it changed.
    pub(crate) fn set_step_back_key(&mut self, key: Option<String>) -> bool {
        let changed = self.step_back_key != key;
        self.step_back_key = key;
        changed
    }

    /// The share of their full lift at which the windows of face `i`
    /// float now for an eye at `eye` in the space of the cube: from the
    /// stand back and the turn, times how squarely the face looks at the
    /// eye, so that a face at a grazing angle floats them flat and no
    /// plane shows as a sliver beside the cube.
    fn float_share(&self, i: usize, eye: [f64; 3]) -> f64 {
        let facing = self.facing_at(i, self.drawn_angle(), eye).clamp(0.0, 1.0);
        self.stand.max(turned(self.angle, self.step())) * facing
    }

    /// The lifts at full float of the windows of face `i`: each starts at
    /// the lift of its place in the stack and grows until it clears the
    /// planes across the shared edges (`cleared`).
    fn lifts(&self, i: usize) -> Vec<f64> {
        let based = |face: usize| -> Vec<Lifted> {
            let windows = self.floats_of(face).unwrap_or_default();
            let count = windows.len();
            let lifted = |(k, w)| (w, float::lift(1.0, k, count));
            windows.iter().enumerate().map(lifted).collect()
        };
        let own = based(i);
        let ring = self.shape.ring();
        let sides = (i < ring).then(|| (based((i + 1) % ring), based((i + ring - 1) % ring)));
        let (left, right) = sides.unwrap_or_default();
        let width = self.size_of(i)[0];
        (own.iter())
            .map(|(w, base)| cleared(w, *base, width, (&left, &right)))
            .collect()
    }

    /// The updates of the planes of the floating windows of face `i`:
    /// each at the place of its window, off the face by its lift, which
    /// grows with the stand back and with the turn.
    fn planes(&self, i: usize, shows: bool) -> Vec<Command> {
        let windows = self.floats_of(i).unwrap_or_default();
        let phase = self.float_share(i, self.seen_from);
        let lifts = self.lifts(i);
        let plane = |(k, window): (usize, &Floating)| {
            let lift = lifts.get(k).copied().unwrap_or_default() * phase;
            let at = [window.rect[0], window.rect[1]];
            update(
                &super::float::plane_id(i, &window.surface),
                PropsUpdate {
                    transform: Some(Transform::from_matrix(self.lifted_at(
                        i,
                        self.drawn_angle(),
                        at,
                        lift,
                    ))),
                    visible: Some(shows),
                    ..PropsUpdate::default()
                },
            )
        };
        windows.iter().enumerate().map(plane).collect()
    }

    /// The updates of the planes of a face as it shows now.
    pub(crate) fn plane_updates(&self, face: usize) -> Vec<Command> {
        self.planes(face, self.shown.get(face) == Some(&true))
    }

    /// The place of the plane of a floating window as it shows now, in the
    /// space of the panes.
    pub(crate) fn plane_world(&self, face: usize, surface: &str) -> Option<Matrix> {
        let id = super::float::plane_id(face, surface);
        let placed = self.plane_updates(face).into_iter().find_map(|c| match c {
            Command::Update { id: of, props } if of == id => props.transform,
            _ => None,
        })?;
        Some(mul4(&placement(self.centre(), self.yaw), placed.matrix()))
    }

    /// Where a window at `at` of the face `face` floats as the top one,
    /// in the world: the transform of its plane.
    pub(crate) fn landing_place(&self, face: usize, at: [f64; 2]) -> Matrix {
        let below = self.floats_of(face).map_or(0, <[_]>::len);
        let lift = float::lift(self.float_share(face, self.seen_from), below, below + 1);
        let placed = self.lifted_at(face, self.drawn_angle(), at, lift);
        mul4(&placement(self.centre(), self.yaw), &placed)
    }

    /// The outputs in face order.
    pub(crate) fn outputs(&self) -> &[String] {
        &self.outputs
    }

    /// Whether windows float now: the cube stands back, steps or turns.
    /// Not before the window manager connected.
    pub(crate) fn wants_float(&self) -> bool {
        let moves = self.turn.is_some() || self.step.is_some() || self.stand > 0.0;
        self.health.iter().all(|h| *h == Health::Up) && (moves || !self.view.forwards())
    }

    /// Whether the windows of a face float now: windows float, the face
    /// shows, and its planes were not refused.
    pub(crate) fn face_floats(&self, face: usize) -> bool {
        let shows = self.shown.get(face) == Some(&true);
        self.wants_float() && shows && !self.denied.contains(&face)
    }

    /// The floating windows of a face; none while it is flat.
    pub(crate) fn floats_of(&self, face: usize) -> Option<&[Floating]> {
        self.floats.get(face)?.as_deref()
    }

    /// The faces whose windows float.
    pub(crate) fn floating(&self) -> Vec<usize> {
        let faces = 0..self.floats.len();
        faces.filter(|i| self.floats_of(*i).is_some()).collect()
    }

    /// When the planes of the landed windows go.
    pub(crate) fn landing(&self) -> Option<Instant> {
        self.landing
    }

    /// The windows land at a time, or float on.
    pub(crate) fn land_at(&mut self, at: Option<Instant>) {
        self.landing = at;
    }

    /// The windows landed and the cube rests: answers the planes that
    /// go. Every face may float again.
    pub(crate) fn landed(&mut self) -> Vec<String> {
        self.landing = None;
        self.denied.clear();
        let faces = 0..self.floats.len();
        faces.flat_map(|i| self.set_floats(i, None)).collect()
    }

    /// Sets the floating windows of a face, or none for a flat face;
    /// answers the planes of before.
    pub(crate) fn set_floats(
        &mut self,
        face: usize,
        windows: Option<Vec<Floating>>,
    ) -> Vec<String> {
        let Some(slot) = self.floats.get_mut(face) else {
            return Vec::new();
        };
        let old = std::mem::replace(slot, windows).unwrap_or_default();
        let id = |w: Floating| super::float::plane_id(face, &w.surface);
        old.into_iter().map(id).collect()
    }

    /// Notes whether the window manager owes an answer for a face.
    /// Answers whether that is new.
    pub(crate) fn owes(&mut self, face: usize, owes: bool) -> bool {
        if owes {
            self.owing.insert(face)
        } else {
            self.owing.remove(&face)
        }
    }

    /// Whether the window manager owes an answer for a face.
    pub(crate) fn owed(&self, face: usize) -> bool {
        self.owing.contains(&face)
    }

    /// When the construct asks the window manager again.
    pub(crate) fn asks_again(&self) -> Option<Instant> {
        self.again
    }

    /// Sets when the construct asks again; none after every answer.
    pub(crate) fn ask_again(&mut self, at: Option<Instant>) {
        self.again = at;
    }

    /// A face stays flat until the cube rests.
    pub(crate) fn deny(&mut self, face: usize) {
        self.denied.insert(face);
    }

    /// Whether the cube is on its way back from the eye, or to it.
    pub(crate) fn steps(&self) -> bool {
        self.step.is_some()
    }

    /// Whether the cube waits for a time: the fill goes, the planes of
    /// landed windows go, or the construct asks the window manager again.
    fn waits(&self) -> bool {
        let fills = self.fill != Fill::Gone && self.works();
        fills || self.landing.is_some() || self.again.is_some()
    }

    /// The mode of the view.
    pub(crate) fn view(&self) -> View {
        self.view
    }

    /// The pose that shows the front face at 1:1.
    pub(crate) fn home(&self) -> Pose {
        self.home
    }

    /// Does a step back or a step in: the cube starts on its way. Answers
    /// whether the mode changed.
    pub(crate) fn act(&mut self, act: Act, now: Instant) -> bool {
        let changed = self.view.act(act);
        if changed {
            self.press = None;
            self.settle(now, None);
            let to = if act == Act::StepBack { 1.0 } else { 0.0 };
            let ms = if act == Act::StepBack {
                FLY_OUT_MS
            } else {
                FLY_MS
            };
            let time = Duration::from_secs_f64(ms / 1000.0);
            self.step = Some(if act == Act::StepBack {
                Turn::slide(self.stand, to, now, time)
            } else {
                Turn::new(self.stand, to, now, time)
            });
        }
        changed
    }

    /// Notes the window that had the keyboard before the step back, with
    /// the face at the front then.
    pub(crate) fn note_focus(&mut self, window: Option<String>) {
        self.focus = window.map(|window| (window, self.front));
    }

    /// Forgets `window` as the noted one, on whatever face it was noted:
    /// a window given away to a face that is not at the front has no keys
    /// at the step in, also after a turn back (rcdr1-1).
    pub(crate) fn forget_focus(&mut self, window: &str) {
        if self
            .focus
            .as_ref()
            .is_some_and(|(noted, _)| noted == window)
        {
            self.focus = None;
        }
    }

    /// The window that gets the keyboard again at the step in: the noted
    /// one, when its face is at the front again.
    pub(crate) fn take_focus(&mut self) -> Option<String> {
        let (window, front) = self.focus.take()?;
        (front == self.front).then_some(window)
    }

    /// The noted window, on whatever face it was noted: the put that
    /// waits ends when another one is noted (co-79 r8).
    pub(crate) fn noted_window(&self) -> Option<&str> {
        self.focus.as_ref().map(|(window, _)| window.as_str())
    }

    /// The window of the face at the front that had the keyboard before
    /// the step back, while it stands back: the pull key gives it (co-64).
    pub(crate) fn noted_focus(&self) -> Option<String> {
        let (window, front) = self.focus.as_ref()?;
        (*front == self.front && !self.view.forwards()).then(|| window.clone())
    }

    /// The face at the front and the number of faces.
    pub(crate) fn front_face(&self) -> (usize, usize) {
        (self.front, self.slots)
    }

    /// The face that the label names: the nearest one while the cube
    /// turns, else the one at the front.
    pub(crate) fn label_face(&self) -> usize {
        nearest_face(self.angle, self.slots, self.step())
    }

    /// Whether the cube turns, by a key or by the hand.
    pub(crate) fn turning(&self) -> bool {
        self.turn.is_some() || self.live.is_some()
    }

    /// How much of the accent each dot of the label has now.
    pub(crate) fn dot_weights(&self) -> Vec<f64> {
        dot_weights(self.angle, self.slots, self.step())
    }

    /// Whether the hints stay hidden: while the cube steps, while a
    /// turn of use mode runs, and while the planes of windows land.
    pub(crate) fn hides_hints(&self) -> bool {
        let turns_in_use = self.turn.is_some() && self.view.mode() == chora_kit::modes::Mode::Use;
        self.step.is_some() || self.waits() || turns_in_use
    }

    /// The output of the face at the front.
    pub(crate) fn front_output(&self) -> String {
        self.outputs.get(self.front).cloned().unwrap_or_default()
    }

    /// Starts a turn by `by` faces. During a turn, a turn that a person
    /// asked for takes the place of the end of the running one, once
    /// (`queue`); any other is ignored. During a morph, a turn that a
    /// person asked for waits for its end, once (sh-78): a key is never
    /// lost. Answers whether the cube turns to a new face, or will when
    /// the morph ends.
    fn start_turn(&mut self, by: i32, duration: Duration, queue: bool, now: Instant) -> bool {
        if self.morph.is_some() {
            let waits = queue && by != 0 && self.after_morph.is_none();
            if waits {
                self.after_morph = Some(by);
            }
            return waits;
        }
        let fresh = self.view.act(Act::Turn(by));
        let queues = queue && by != 0 && self.turn.is_some() && !self.queued;
        if !fresh && !queues {
            return false;
        }
        self.queued = !fresh;
        self.front = next_front(self.front, by, self.slots);
        let to = self.rest_angle(self.front);
        self.turn_ms = u64::try_from(duration.as_millis()).ok();
        self.turn = Some(if duration >= SLIDE {
            Turn::slide(self.angle, to, now, duration)
        } else {
            Turn::new(self.angle, to, now, duration)
        });
        true
    }

    /// The quarter turns from the front face to `face`, the short way.
    pub(crate) fn turns_to(&self, face: usize) -> i32 {
        chora_kit::cube::quarters_to(self.front, face, self.slots)
    }
}

/// Ends a window manager of the cube and reaps it.
pub(crate) fn end(child: &mut Child) {
    if let Err(err) = child.kill() {
        crate::log::log_warn!("chora-construct: end the window manager of the cube: {err}");
    }
    if let Err(err) = child.wait() {
        crate::log::log_warn!("chora-construct: wait for the window manager of the cube: {err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chora_kit::geometry::Cube;

    const PRESS: Press = Press {
        face: 0,
        window: None,
        start: [600.0, 300.0],
        dragged: false,
        catches: false,
    };

    #[test]
    fn a_drag_beyond_a_click_is_the_yaw_from_the_press() {
        let mut held = Some(PRESS.clone());
        assert_eq!(drag_of(&mut held, [605.0, 300.0]), Dragged::Nothing);
        assert_eq!(drag_of(&mut held, [560.0, 300.0]), Dragged::Yaw(-40.0));
        assert_eq!(
            drag_of(&mut held, [602.0, 300.0]),
            Dragged::Yaw(2.0),
            "once it is a drag it stays one, from the press and not from the last move"
        );
        let mut none = None;
        assert_eq!(drag_of(&mut none, [0.0, 0.0]), Dragged::Nothing);
    }

    /// Owner call 12-08 (stood back): a plain drag on the floating plane of a window pulls the
    /// window; a drag elsewhere on the cube, on a face or its fill, turns it. No modifier.
    #[test]
    fn a_plain_drag_on_a_floating_plane_pulls_its_window() {
        let plane = "construct-cube-float-3-s1";
        let window = press_window(plane, true);
        assert_eq!(window.as_deref(), Some("s1"), "a plain press on a plane");
        let mut held = Some(Press {
            window,
            ..PRESS.clone()
        });
        assert_eq!(
            drag_of(&mut held, [605.0, 300.0]),
            Dragged::Nothing,
            "a click"
        );
        assert_eq!(
            drag_of(&mut held, [100.0, 300.0]),
            Dragged::Pull("s1".into())
        );
    }

    #[test]
    fn a_press_on_a_face_or_its_fill_turns_the_cube() {
        for node in ["construct-cube-face-3", "construct-cube-fill-3"] {
            assert_eq!(press_window(node, true), None, "{node}");
        }
        assert_eq!(
            press_window("construct-cube-float-3-s1", false),
            None,
            "a plane while the cube turns is no pull"
        );
        let mut held = Some(PRESS.clone());
        assert_eq!(drag_of(&mut held, [560.0, 300.0]), Dragged::Yaw(-40.0));
    }

    fn floating(rect: [f64; 4]) -> Floating {
        Floating {
            node: "xp-win-s".into(),
            surface: "s".into(),
            rect,
        }
    }

    #[test]
    fn a_window_over_a_shared_edge_floats_until_it_clears_the_neighbour() {
        let width = 1280.0;
        let over_right = floating([1180.0, 100.0, 300.0, 200.0]);
        let over_left = floating([-150.0, 150.0, 300.0, 200.0]);
        let lift = cleared(&over_right, 100.0, width, (&[], &[(&over_left, 100.0)]));
        assert!(lift > 150.0, "past the reach of the neighbour: {lift}");
        let low = floating([-150.0, 500.0, 300.0, 200.0]);
        let apart = cleared(&over_right, 100.0, width, (&[], &[(&low, 100.0)]));
        assert!((apart - 100.0).abs() < 1e-9, "no overlap in height");
        let short = floating([-50.0, 150.0, 300.0, 200.0]);
        let clear = cleared(&over_right, 100.0, width, (&[], &[(&short, 100.0)]));
        assert!(
            (clear - 100.0).abs() < 1e-9,
            "the neighbour does not reach the plane"
        );
        let far = floating([-900.0, 150.0, 1000.0, 200.0]);
        let capped = cleared(&over_right, 100.0, width, (&[], &[(&far, 100.0)]));
        assert!(
            (capped - CLEAR_CAP).abs() < 1e-9,
            "at most the cap: {capped}"
        );
        let mirrored = cleared(&over_left, 100.0, width, (&[(&over_right, 100.0)], &[]));
        assert!(mirrored > 200.0, "across the left edge: {mirrored}");
    }

    #[test]
    fn a_face_at_a_grazing_angle_floats_its_windows_flat() {
        let mut host = host_at_rest();
        let eye = host.eye([0.0, 0.0]);
        let first = (1..90)
            .map(|k| -f64::from(k) * FRAC_PI_2 / 90.0)
            .find(|angle| host.faces_eye_at(1, *angle, eye))
            .expect("face 1 comes into view");
        host.angle = first;
        let share = host.float_share(1, host.eye([0.0, 0.0]));
        assert!(share < 0.2, "a sliver beside the cube: {share} at {first}");
        host.angle = 0.0;
        host.stand = 1.0;
        let front = host.float_share(0, host.eye([0.0, 0.0]));
        assert!(front > 0.85, "the front face stood back: {front}");
        let _ = host.child.as_mut().map(Child::wait);
    }

    #[test]
    fn a_click_stays_within_eight_pixels_on_both_axes() {
        let dragged = |at: [f64; 2]| {
            let mut held = Some(PRESS.clone());
            drag_of(&mut held, at);
            held.is_some_and(|p| p.dragged)
        };
        assert!(!dragged([603.0, 297.0]));
        assert!(dragged([600.0, 320.0]), "up and down counts too");
        assert!(dragged([609.0, 300.0]));
        assert!(dragged([606.0, 306.0]), "the distance, not one axis");
    }

    fn host_at_rest() -> Host {
        host_of(1)
    }

    pub(super) fn host_of(faces: usize) -> Host {
        let child = std::process::Command::new("true").spawn().expect("true");
        let cube = Cube {
            size: [1280.0, 800.0],
            caps: false,
        };
        Host {
            outputs: (1..=faces).map(|i| format!("VIRTUAL-{i}")).collect(),
            child: Some(child),
            command: String::new(),
            program: String::new(),
            name: String::new(),
            since: Instant::now(),
            tail: Tail::default(),
            health: vec![Health::Up; faces],
            shape: Box::new(cube),
            slots: faces,
            blur: None,
            panes: Vec::new(),
            bend: 0.0,
            morph: None,
            curved: false,
            fade: None,
            backdrop: None,
            turn_ms: None,
            at: [0.0, 832.0 + 640.0],
            yaw: 0.0,
            front: 0,
            angle: 0.0,
            turn: None,
            shown: vec![true; faces],
            bared: vec![1.0; faces],
            seen_from: [0.0; 3],
            view: View::default(),
            far: STAND * 832.0,
            stand: 0.0,
            shift: 0.0,
            lean: 0.0,
            step: None,
            home: Pose::default(),
            opened: None,
            fill: Fill::Gone,
            focus: None,
            queued: false,
            after_morph: None,
            switching: false,
            floats: vec![None; faces],
            landing: None,
            hover: None,
            lit: None,
            press: None,
            live: None,
            step_back_key: None,
            owing: BTreeSet::new(),
            again: None,
            denied: BTreeSet::new(),
            told: None,
            put_later: None,
            drops_later: Vec::new(),
        }
    }

    #[test]
    fn the_resting_front_face_covers_the_panes_behind_it_in_use_mode() {
        let mut host = host_at_rest();
        let pose = Pose::default();
        assert!((host.front_depth(&pose) - 832.0).abs() < 1e-9);
        assert!(host.covers(&pose, [0.0, 2000.0]), "behind the face");
        assert!(!host.covers(&pose, [0.0, 700.0]), "in front of the face");
        host.stand = 1.0;
        assert!(!host.covers(&pose, [0.0, 2000.0]), "stood back");
        let _ = host.child.as_mut().map(Child::wait);
    }

    const QUARTER: f64 = FRAC_PI_2;

    fn degrees(d: f64) -> f64 {
        d.to_radians()
    }

    #[test]
    fn the_cube_follows_the_hand_by_the_width_of_the_view() {
        assert!(
            (yaw_of(1280.0, 1280.0, FRAC_PI_2) - QUARTER).abs() < 1e-9,
            "a width is 90 degrees"
        );
        assert!((yaw_of(-640.0, 1280.0, FRAC_PI_2) + QUARTER / 2.0).abs() < 1e-9);
        assert!(
            yaw_of(1.0, 1280.0, FRAC_PI_2) > 0.0,
            "no threshold: one pixel turns it"
        );
        assert!(yaw_of(-1.0, 1280.0, FRAC_PI_2) < 0.0);
    }

    #[test]
    fn a_release_settles_on_the_nearest_face_and_a_flick_goes_on() {
        assert_eq!(
            settle_by(degrees(-30.0), 0.0, FRAC_PI_2),
            0,
            "30 degrees returns"
        );
        assert_eq!(settle_by(degrees(-44.0), 0.0, FRAC_PI_2), 0);
        assert_eq!(
            settle_by(degrees(-50.0), 0.0, FRAC_PI_2),
            1,
            "50 degrees goes on"
        );
        assert_eq!(
            settle_by(degrees(50.0), 0.0, FRAC_PI_2),
            -1,
            "to the right, the face before"
        );
        assert_eq!(
            settle_by(degrees(-10.0), -1.6, FRAC_PI_2),
            1,
            "a flick to the left"
        );
        assert_eq!(
            settle_by(degrees(-10.0), -1.4, FRAC_PI_2),
            0,
            "too slow for a flick"
        );
        assert_eq!(
            settle_by(degrees(10.0), 1.6, FRAC_PI_2),
            -1,
            "a flick to the right"
        );
        assert_eq!(
            settle_by(degrees(-50.0), -2.0, FRAC_PI_2),
            1,
            "a flick past 45 degrees goes one face"
        );
    }

    #[test]
    fn the_label_names_the_nearest_face_and_the_next_dot_fills_with_the_turn() {
        assert_eq!(nearest_face(degrees(-44.0), 4, FRAC_PI_2), 0);
        assert_eq!(nearest_face(degrees(-46.0), 4, FRAC_PI_2), 1);
        assert_eq!(nearest_face(degrees(30.0), 4, FRAC_PI_2), 0);
        assert_eq!(
            nearest_face(degrees(50.0), 4, FRAC_PI_2),
            3,
            "to the right of face 0 is face 3"
        );
        let close = |a: Vec<f64>, b: [f64; 4]| a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9);
        assert!(close(dot_weights(0.0, 4, FRAC_PI_2), [1.0, 0.0, 0.0, 0.0]));
        assert!(close(
            dot_weights(-QUARTER, 4, FRAC_PI_2),
            [0.0, 1.0, 0.0, 0.0]
        ));
        assert!(close(
            dot_weights(-QUARTER / 2.0, 4, FRAC_PI_2),
            [0.5, 0.5, 0.0, 0.0]
        ));
        assert!(close(
            dot_weights(QUARTER / 2.0, 4, FRAC_PI_2),
            [0.5, 0.0, 0.0, 0.5]
        ));
    }

    #[test]
    fn a_turn_by_key_takes_360_ms_and_the_settle_of_a_drag_320_ms() {
        assert_eq!(TURN, Duration::from_millis(360));
        assert_eq!(SETTLE, Duration::from_millis(320));
        assert!((FLICK - 1.5).abs() < 1e-9);
    }

    #[test]
    fn a_drag_on_a_face_turns_the_cube_with_the_hand_and_settles_on_release() {
        let at = Instant::now();
        let ms = Duration::from_millis;
        let mut host = host_of(4);
        host.press(0, None, [600.0, 300.0]);
        host.drag([560.0, 300.0], 1280.0, ms(0));
        assert!(
            (host.angle - yaw_of(-40.0, 1280.0, FRAC_PI_2)).abs() < 1e-9,
            "the cube follows at once: {}",
            host.angle
        );
        host.drag([100.0, 300.0], 1280.0, ms(400));
        assert!(
            (host.angle - yaw_of(-500.0, 1280.0, FRAC_PI_2)).abs() < 1e-9,
            "from the press, no lag"
        );
        let released = at + ms(900);
        assert_eq!(host.release(released, ms(900)), None, "a drag is no click");
        assert_eq!(host.front, 0, "35 degrees returns to the face of before");
        let turn = host.turn.expect("the cube settles");
        assert!(!turn.done(released + ms(300)));
        assert!(turn.done(released + ms(320)), "within 320 ms");
        assert!(turn.at(released + ms(320)).abs() < 1e-9, "back on face 0");
    }

    #[test]
    fn a_drag_past_45_degrees_settles_on_the_next_face() {
        let at = Instant::now();
        let ms = Duration::from_millis;
        let mut host = host_of(4);
        host.press(0, None, [600.0, 300.0]);
        host.drag([-111.0, 300.0], 1280.0, ms(0));
        let released = at + ms(900);
        host.release(released, ms(900));
        assert_eq!(host.front, 1, "50 degrees goes on to the next face");
        let turn = host.turn.expect("the cube settles");
        assert!(turn.done(released + ms(320)));
        assert!((turn.at(released + ms(320)) - -FRAC_PI_2).abs() < 1e-9);
    }

    #[test]
    fn a_flick_goes_on_to_the_next_face_and_a_click_does_not_turn() {
        let at = Instant::now();
        let ms = Duration::from_millis;
        let mut host = host_of(4);
        host.press(0, None, [600.0, 300.0]);
        host.drag([540.0, 300.0], 1280.0, ms(10));
        host.drag([440.0, 300.0], 1280.0, ms(60));
        host.release(at + ms(70), ms(70));
        assert_eq!(
            host.front, 1,
            "160 px in 50 ms is faster than 1.5 widths a second"
        );
        let mut host = host_of(4);
        host.press(0, None, [600.0, 300.0]);
        host.drag([604.0, 300.0], 1280.0, ms(0));
        assert_eq!(
            host.release(at + ms(50), ms(50)),
            Some(0),
            "a press that stays is a click"
        );
        assert!(host.turn.is_none() && host.angle == 0.0);
    }

    /// A person flicks twice in a row: the second press comes while the cube still settles from the
    /// first, and the hand catches it where it is, with no jump.
    #[test]
    fn a_hand_catches_a_cube_that_still_settles() {
        let at = Instant::now();
        let ms = Duration::from_millis;
        let mut host = host_of(4);
        host.front = 1;
        host.angle = -FRAC_PI_2 + 0.2;
        host.turn = Some(Turn::new(host.angle, -FRAC_PI_2, at, SETTLE));
        host.press(1, None, [740.0, 400.0]);
        let caught = host.angle;
        host.drag([730.0, 400.0], 1280.0, ms(5000));
        assert!(host.turn.is_none(), "the hand holds the cube");
        let follows = yaw_of(-10.0, 1280.0, FRAC_PI_2);
        assert!((host.angle - caught - follows).abs() < 1e-9, "it jumps");
        host.drag([440.0, 400.0], 1280.0, ms(5002));
        host.release(at + ms(20), ms(5003));
        assert_eq!(host.front, 2, "the second flick is lost");
    }

    #[test]
    fn the_speed_of_a_flick_is_that_of_the_inputs_not_of_their_handling() {
        let at = Instant::now();
        let ms = Duration::from_millis;
        let mut host = host_of(4);
        host.press(0, None, [740.0, 400.0]);
        for (x, time) in [(680.0, 5000), (560.0, 5001), (440.0, 5002)] {
            host.drag([x, 400.0], 1280.0, ms(time));
        }
        host.release(at + ms(900), ms(5003));
        assert_eq!(host.front, 1, "a flick that the construct handled late");
        let mut host = host_of(4);
        host.press(0, None, [740.0, 400.0]);
        for (x, time) in [(680.0, 5000), (560.0, 5001), (440.0, 5002)] {
            host.drag([x, 400.0], 1280.0, ms(time));
        }
        host.release(at, ms(5400));
        assert_eq!(host.front, 0, "a hand that rested before it let go");
    }

    #[test]
    fn an_event_without_a_time_takes_the_time_of_the_clock() {
        let ms = Duration::from_millis;
        assert_eq!(input_time(81_234), ms(81_234));
        assert_eq!(time_of(81_234, ms(5)), ms(81_234));
        let first = input_time(0);
        assert!(input_time(0) >= first, "the clock of the construct runs on");
        assert_eq!(time_of(0, ms(20)), ms(21), "the time of the handling");
        let mut host = host_of(4);
        host.press(0, None, [740.0, 400.0]);
        let mut now = ms(0);
        for x in [700.0, 680.0, 660.0] {
            host.drag([x, 400.0], 1280.0, time_of(0, now));
            now += ms(40);
        }
        host.release(Instant::now(), time_of(0, now));
        assert_eq!(host.front, 0, "a slow drag without times is no flick");
    }

    #[test]
    fn a_click_during_a_step_of_the_cube_counts() {
        let at = Instant::now();
        let ms = Duration::from_millis;
        let mut host = host_of(4);
        assert!(host.act(Act::StepBack, at));
        host.press(0, None, [600.0, 300.0]);
        assert_eq!(
            host.release(at + ms(50), ms(50)),
            Some(0),
            "a click during the step back is lost"
        );
        host.turn = Some(Turn::new(0.0, -FRAC_PI_2, at, TURN));
        host.press(0, None, [600.0, 300.0]);
        assert_eq!(
            host.release(at + ms(60), ms(60)),
            None,
            "a press during a turn"
        );
    }

    /// dj1-3 (take, beats 3, 5, 6): a step back starts from the full screen and eases: the front
    /// face is 100 % of the screen before it and, at 30 fps, at least 97 % of it one frame later and
    /// at most 12 % smaller than the frame before in every frame of the step (the take's first
    /// frame went to 75 % in one frame, an ease-out that starts at its fastest).
    #[test]
    fn a_step_back_starts_from_the_full_screen_and_eases() {
        let at = Instant::now();
        let mut host = host_of(4);
        assert!(host.act(Act::StepBack, at));
        let lens = lens_of(&host);
        let home = host.home();
        let step = host.step.expect("the step back runs");
        let share = |host: &mut Host, ms: u64| {
            host.stand = step.at(at + Duration::from_millis(ms));
            lens.focal / host.front_depth(&home)
        };
        let mut last = share(&mut host, 0);
        assert!(
            (last - 1.0).abs() < 1e-9,
            "the face is 1:1 before the step: {last}"
        );
        for ms in (33..=900).step_by(33) {
            let now = share(&mut host, ms);
            assert!(
                now >= last * 0.88,
                "{ms} ms: the front face is {:.0} % of the screen, {:.0} % the frame before",
                now * 100.0,
                last * 100.0
            );
            if ms == 33 {
                assert!(
                    now >= 0.97,
                    "the first frame is {:.0} % of the screen",
                    now * 100.0
                );
            }
            last = now;
        }
    }

    pub(super) fn lens_of(host: &Host) -> super::super::space::Lens {
        super::super::space::Lens::new(host.width(), host.size_of(0)[1])
    }

    fn visibility(commands: &[Command], id: &str) -> Option<bool> {
        commands.iter().find_map(|c| match c {
            Command::Update { id: i, props } if i == id => props.visible,
            _ => None,
        })
    }

    fn at_point(m: &Matrix, [u, v]: [f64; 2]) -> [f64; 3] {
        [0, 1, 2].map(|r| m[r] * u + m[4 + r] * v + m[12 + r])
    }

    #[test]
    fn a_cube_that_stands_back_rests_22_degrees_off_square_toward_the_next_face() {
        let mut host = host_of(4);
        assert!(
            (REST - degrees(22.0)).abs() < 1e-12,
            "the rest pose is 22 degrees"
        );
        assert!(host.drawn_angle().abs() < 1e-12, "in use mode it is square");
        host.stand = 1.0;
        assert!(
            ((host.drawn_angle() - host.angle).abs() - REST).abs() < 1e-9,
            "stood back it is turned by 22 degrees: {}",
            host.drawn_angle()
        );
        let eye = host.eye([0.0, 0.0]);
        assert!(host.faces_eye_at(0, host.drawn_angle(), eye), "the front");
        assert!(
            host.faces_eye_at(1, host.drawn_angle(), eye),
            "the next face"
        );
        assert!(
            !host.faces_eye_at(3, host.drawn_angle(), eye),
            "not the one before"
        );
        host.stand = 0.5;
        assert!(
            ((host.drawn_angle() - host.angle).abs() - REST / 2.0).abs() < 1e-9,
            "the step glides the offset away with the stand"
        );
    }

    #[test]
    fn the_rest_pose_goes_with_a_turn_by_key_or_by_hand() {
        let mut host = host_of(4);
        host.stand = 1.0;
        let rest = host.drawn_angle() - host.angle;
        host.press(0, None, [600.0, 300.0]);
        host.drag([560.0, 300.0], 1280.0, Duration::ZERO);
        assert!((host.drawn_angle() - host.angle - rest).abs() < 1e-9);
        assert!(host.angle < 0.0, "the hand still turns the cube");
        host.angle = -FRAC_PI_2;
        assert!((host.drawn_angle() - host.angle - rest).abs() < 1e-9);
        let eye = host.eye([0.0, 0.0]);
        assert!(
            host.faces_eye_at(2, host.drawn_angle(), eye),
            "the next face of face 1 shows"
        );
        let _ = host.child.as_mut().map(Child::wait);
    }

    #[test]
    fn a_cube_that_stepped_in_shows_its_face_at_one_to_one() {
        let host = host_of(4);
        let lens = lens_of(&host);
        let m = super::super::space::screen_matrix(&lens, &Pose::default(), &host.world(0));
        let [x0, y0] = super::super::space::project(&m, 0.0, 0.0);
        let [x1, y1] = super::super::space::project(&m, lens.w, lens.h);
        for (got, want) in [(x0, 0.0), (y0, 0.0), (x1, lens.w), (y1, lens.h)] {
            assert!((got - want).abs() < 1e-6, "{got} is not {want}");
        }
    }

    /// The film of 12-23: the whole shadow of a cube lay on the floor in
    /// the frame before the cube showed at all.
    #[test]
    fn the_shadow_of_a_cube_fades_in_with_it() {
        let mut host = host_of(4);
        chora_kit::clock::set(Some(0.0));
        host.opened = Some(chora_kit::clock::now());
        let mut strength = |ms: f64| {
            chora_kit::clock::set(Some(ms));
            let cube = host.opening().unwrap_or(1.0);
            let shadow = 1.0 - host.shadows(560.0)[0][2].fract() / 0.99;
            assert!((shadow - cube).abs() < 1e-9, "{ms}: {shadow} of {cube}");
            shadow
        };
        assert!(strength(0.0) < 1e-9, "no shadow before the cube");
        assert!((0.1..0.9).contains(&strength(200.0)));
        assert!(strength(500.0) > 1.0 - 1e-9);
        chora_kit::clock::set(None);
    }

    #[test]
    fn the_cube_has_the_floor_shadow_of_a_pane() {
        let mut host = host_of(4);
        host.stand = 1.0;
        let ground = 560.0;
        let shadows = host.shadows(ground);
        assert_eq!(shadows.len(), 2, "two ovals across each other");
        let centre = host.centre();
        for s in &shadows {
            assert!((s[0] - centre[0]).abs() < 1e-9 && (s[1] - centre[1]).abs() < 1e-9);
            assert!((s[2] - 640.0).abs() < 1e-9, "half the width of a face");
            assert!(s[3] >= 0.0 && s[3] < 1e6);
        }
        let yaw = |w: f64| (w.fract() / 0.99 - 0.5) * std::f64::consts::TAU;
        let across = (yaw(shadows[1][3]) - yaw(shadows[0][3])).rem_euclid(std::f64::consts::PI);
        assert!(
            (across - FRAC_PI_2).abs() < 1e-2,
            "a quarter apart: {across}"
        );
        let face = host.world(0);
        let towards = face[8].atan2(face[10]);
        let off = (yaw(shadows[0][3]) - towards).rem_euclid(FRAC_PI_2);
        assert!(
            off < 1e-2 || FRAC_PI_2 - off < 1e-2,
            "turned with the cube: {off}"
        );
    }

    #[test]
    fn the_mirror_image_of_a_face_hangs_under_the_floor() {
        let host = host_of(4);
        let ground = 560.0;
        let (face, mirror) = (host.world(0), host.mirror_world(0, ground));
        let k = 2.0;
        for p in [[0.0, 0.0], [1280.0, 0.0], [300.0, 800.0], [1280.0, 800.0]] {
            let (a, b) = (at_point(&face, p), at_point(&mirror, [p[0] / k, p[1] / k]));
            assert!((a[0] - b[0]).abs() < 1e-6 && (a[2] - b[2]).abs() < 1e-6);
            assert!((b[1] - (-2.0 * ground - a[1])).abs() < 1e-6, "{a:?} {b:?}");
        }
    }

    #[test]
    fn the_mirror_images_of_the_faces_that_show_come_with_the_step_back() {
        let mut host = host_of(4);
        host.shown = vec![false; 4];
        let in_use = host.faces([0.0, 0.0], 560.0);
        assert_ne!(
            visibility(&in_use, &mirror_id(0)),
            Some(true),
            "in use mode"
        );
        host.stand = 1.0;
        let back = host.faces([0.0, 0.0], 560.0);
        assert_eq!(visibility(&back, &mirror_id(0)), Some(true));
        assert_eq!(
            visibility(&back, &mirror_id(1)),
            Some(true),
            "the next face"
        );
        assert_ne!(
            visibility(&back, &mirror_id(3)),
            Some(true),
            "a face that looks away"
        );
    }

    fn navigating_host() -> Host {
        let mut host = host_of(4);
        host.stand = 1.0;
        host.view.act(Act::StepBack);
        host.faces([0.0, 0.0], 560.0);
        host
    }

    #[test]
    fn a_face_under_the_pointer_lights_its_edge_at_2_px_with_a_16_px_glow_on_the_screen() {
        assert!((LIT_GLOW - 0.35).abs() < 1e-12, "the glow is 0.35");
        assert!((EDGE_OUT - 120.0).abs() < 1e-12, "it goes out in 120 ms");
        assert!((EDGE_WIDTH - 2.0).abs() < 1e-12, "the edge is 2 px");
        let mut host = navigating_host();
        host.set_hover(Some(0));
        let Edge::Lit { face, scale } = host.edge_plan() else {
            panic!("the pointer on face 0 lights its edge");
        };
        assert_eq!(face, 0);
        let lens = lens_of(&host);
        let m = super::super::space::screen_matrix(&lens, &Pose::default(), &host.world(0));
        let [x0, y0] = super::super::space::project(&m, 640.0, 400.0);
        let [x1, y1] = super::super::space::project(&m, 640.0, 401.0);
        let px_of_unit = (x1 - x0).hypot(y1 - y0);
        assert!(
            (scale * px_of_unit - 1.0).abs() < 0.06,
            "a unit of the face is {px_of_unit} px, and the plan counts {scale} units a px"
        );
    }

    #[test]
    fn the_lit_edge_goes_out_in_120_ms_when_the_pointer_leaves() {
        let mut host = navigating_host();
        assert_eq!(host.edge_plan(), Edge::Off, "no pointer on a face");
        host.set_hover(Some(0));
        assert!(matches!(host.edge_plan(), Edge::Lit { .. }));
        host.set_hover(None);
        assert_eq!(host.edge_plan(), Edge::Fade, "the pointer left");
        assert_eq!(host.edge_plan(), Edge::Off, "and it is out");
    }

    #[test]
    fn the_lit_edge_is_out_at_once_in_a_turn_and_does_not_come_back() {
        let mut host = navigating_host();
        host.set_hover(Some(0));
        assert!(matches!(host.edge_plan(), Edge::Lit { .. }));
        host.turn = Some(Turn::new(0.0, -QUARTER, Instant::now(), TURN));
        assert_eq!(host.edge_plan(), Edge::Hide, "a turn puts it out at once");
        assert_eq!(host.edge_plan(), Edge::Off, "and it does not come back");
        host.turn = None;
        host.live = Some(Live {
            base: 0.0,
            from: 0.0,
            width: 1280.0,
            samples: Vec::new(),
        });
        assert_eq!(host.edge_plan(), Edge::Off, "not while the hand turns it");
    }

    #[test]
    fn the_edge_does_not_light_in_use_mode() {
        let mut in_use = host_of(4);
        in_use.set_hover(Some(0));
        assert_eq!(in_use.edge_plan(), Edge::Off);
    }

    fn bottom_of(host: &Host, face: usize) -> [f64; 2] {
        let lens = lens_of(host);
        let m = super::super::space::screen_matrix(&lens, &Pose::default(), &host.world(face));
        super::super::space::bottom_middle(&m, host.size_of(face))
    }

    #[test]
    fn the_next_face_stands_at_the_right_and_a_drag_to_the_left_follows_the_hand() {
        let mut host = host_of(4);
        host.stand = 1.0;
        let front = bottom_of(&host, 0)[0];
        assert!(
            bottom_of(&host, 1)[0] > front,
            "the next face is at the right of the front face"
        );
        assert!(
            bottom_of(&host, 3)[0] < front,
            "the face before is at the left"
        );
        host.angle = yaw_of(-100.0, 1280.0, FRAC_PI_2);
        assert!(
            bottom_of(&host, 0)[0] < front,
            "a drag to the left moves the front face to the left"
        );
        host.angle = yaw_of(100.0, 1280.0, FRAC_PI_2);
        assert!(bottom_of(&host, 0)[0] > front, "a drag to the right, right");
    }

    fn aimed(host: &mut Host) -> super::super::space::Lens {
        let lens = lens_of(host);
        host.aim(&lens, &Pose::default());
        lens
    }

    #[test]
    fn the_cube_stood_back_is_centred_on_the_view_axis_at_every_face_and_turn() {
        for front in 0..4 {
            for turn in [0.0, 0.2, -0.3, QUARTER / 2.0] {
                let mut host = host_of(4);
                host.stand = 1.0;
                host.angle = QUARTER * f64::from(front) + turn;
                let lens = aimed(&mut host);
                let ([lo, hi], _) = host.outline(&lens, &Pose::default()).expect("outline");
                assert!(
                    (lo.midpoint(hi) - lens.w / 2.0).abs() < 0.5,
                    "face {front} turn {turn}: {lo} to {hi}"
                );
            }
        }
    }

    #[test]
    fn the_cube_rests_turned_the_same_way_at_every_face() {
        for turns in 0..4_u8 {
            let front = usize::from(turns);
            let mut host = host_of(4);
            host.stand = 1.0;
            host.angle = -QUARTER * f64::from(turns);
            host.front = front;
            aimed(&mut host);
            let next = (front + 1) % 4;
            assert!(
                bottom_of(&host, next)[0] > bottom_of(&host, front)[0],
                "the next face shows at the right of face {front}"
            );
        }
    }

    fn side_width(host: &Host, lens: &super::super::space::Lens) -> f64 {
        let ([_, hi], _) = host.outline(lens, &Pose::default()).expect("outline");
        let m = super::super::space::screen_matrix(lens, &Pose::default(), &host.world(0));
        let [right, _] = super::super::space::project(&m, host.size_of(0)[0], 0.0);
        hi - right
    }

    #[test]
    fn centred_on_the_axis_the_cube_still_shows_its_next_face_as_before() {
        let mut host = host_of(4);
        host.stand = 1.0;
        let lens = lens_of(&host);
        let before = side_width(&host, &lens);
        host.aim(&lens, &Pose::default());
        let after = side_width(&host, &lens);
        assert!(before > 10.0, "the next face shows: {before}");
        assert!(
            (after - before).abs() < 0.2 * before,
            "{after} px of the next face, {before} before"
        );
    }

    #[test]
    fn a_cube_in_use_mode_is_not_shifted() {
        let mut host = host_of(4);
        host.stand = 1.0;
        aimed(&mut host);
        assert!(host.shift.abs() > 1.0, "stood back it shifts sideways");
        host.stand = 0.0;
        aimed(&mut host);
        assert_eq!(host.shift, 0.0, "stepped in the face fills the view");
    }

    #[test]
    fn the_face_label_stands_on_the_bottom_edge_over_the_hints_not_under_the_cube() {
        let mut host = host_of(4);
        host.stand = 1.0;
        for front in 0..4_u8 {
            host.angle = QUARTER * f64::from(front);
            let lens = aimed(&mut host);
            let at = host
                .label_anchor(&lens, &Pose::default())
                .expect("an anchor");
            assert!((at[0] - lens.w / 2.0).abs() < 1e-9, "on the view axis");
            let place = crate::hints::face_label_place(200.0, at);
            let capsule = lens.h - chora_kit::glass::margin(lens.w) - chora_kit::glass::CAPSULE;
            assert!(
                (place[1] + LABEL_HIGH + 8.0 - capsule.round()).abs() <= 1.0,
                "8 px over the hints: {place:?} {capsule}"
            );
            assert!(place[1] > lens.h - 120.0, "at the bottom edge: {place:?}");
        }
    }
}

#[cfg(test)]
mod tests_moved;

#[cfg(test)]
mod tests_construct;
