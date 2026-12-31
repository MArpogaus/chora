//! The pure math of the space: the camera pose, the transforms of the
//! camera group and of the panes in the 3D context of the core (D75), the
//! projection of a pane for its label and its place, the leash, the place
//! of a new pane, the fly-in pose and the ray of a press that the
//! construct grabs.
//!
//! The world has x to the right, y up and z forward at yaw 0. One unit is
//! one logical pixel. The eye and the centres of the panes sit at y = 0,
//! so a pane turns about the y axis only. A pane keeps its own yaw (F8):
//! it faces the camera where it was placed, moved or flown into, and
//! shows at an angle when the camera walks past. The ground lies at
//! y = -`Lens::ground`.
#![allow(clippy::many_single_char_names, reason = "the names of the math")]

/// A 4x4 matrix, row by row.
type Mat = [[f64; 4]; 4];

/// Where the camera stands and looks.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct Pose {
    pub x: f64,
    pub z: f64,
    /// The turn about the y axis; 0 looks along +z.
    pub yaw: f64,
    /// Positive looks up.
    pub pitch: f64,
    /// How far the eye is over its height on the walk: only where the
    /// camera sees all windows at once.
    #[serde(skip_serializing_if = "is_default")]
    pub y: f64,
}

/// Whether a field has its default, as the height of the eye on the walk.
fn is_default<T: Default + PartialEq>(field: &T) -> bool {
    *field == T::default()
}

impl Pose {
    /// The forward direction on the ground, (x, z).
    #[must_use]
    pub fn forward(&self) -> [f64; 2] {
        [self.yaw.sin(), self.yaw.cos()]
    }

    /// The pose a share `k` from 0 to 1 of the way to `to`, the short way
    /// round for the yaw.
    #[must_use]
    pub fn lerp(&self, to: &Self, k: f64) -> Self {
        let turn = (to.yaw - self.yaw + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU)
            - std::f64::consts::PI;
        Self {
            x: self.x + (to.x - self.x) * k,
            z: self.z + (to.z - self.z) * k,
            yaw: self.yaw + turn * k,
            pitch: self.pitch + (to.pitch - self.pitch) * k,
            y: self.y + (to.y - self.y) * k,
        }
    }
}

/// The view of one output: its logical size and the focal length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lens {
    pub w: f64,
    pub h: f64,
    /// In logical pixels: a pane at this distance shows at 1:1.
    pub focal: f64,
    /// The height of the eye above the ground.
    pub ground: f64,
}

impl Lens {
    /// A lens with about 75 degrees of horizontal view, as the prototype.
    #[must_use]
    pub fn new(w: f64, h: f64) -> Self {
        Self {
            w,
            h,
            focal: w * 0.65,
            ground: h * 0.7,
        }
    }
}

fn mul(a: &Mat, b: &Mat) -> Mat {
    let mut m = [[0.0; 4]; 4];
    for (i, row) in m.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = (0..4).map(|k| a[i][k] * b[k][j]).sum();
        }
    }
    m
}

/// The yaw of a pane at `at` that faces `eye`: the yaw of a camera at
/// `eye` that looks at it.
#[must_use]
pub fn facing(eye: [f64; 2], at: [f64; 2]) -> f64 {
    (at[0] - eye[0]).atan2(at[1] - eye[1])
}

/// Whether an eye at `eye` sees the back of a pane at `at` with `yaw`:
/// its front looks against its yaw, toward an eye that faces it.
#[must_use]
pub fn shows_back(eye: [f64; 2], at: [f64; 2], yaw: f64) -> bool {
    let [fx, fz] = [yaw.sin(), yaw.cos()];
    (eye[0] - at[0]) * fx + (eye[1] - at[1]) * fz >= 0.0
}

/// The right direction (x, z) of a pane with `yaw`, seen from its front.
pub(crate) fn right(yaw: f64) -> [f64; 2] {
    [yaw.cos(), -yaw.sin()]
}

/// The camera: world to camera space, with the pitch.
fn view(pose: &Pose) -> Mat {
    let (s, c) = pose.yaw.sin_cos();
    let yaw = [
        [c, 0.0, -s, -c * pose.x + s * pose.z],
        [0.0, 1.0, 0.0, -pose.y],
        [s, 0.0, c, -s * pose.x - c * pose.z],
        [0.0, 0.0, 0.0, 1.0],
    ];
    let (sp, cp) = pose.pitch.sin_cos();
    let pitch = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, cp, -sp, 0.0],
        [0.0, sp, cp, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    mul(&pitch, &yaw)
}

/// The model of a pane of `size` with its centre at `at` and its own
/// `yaw`: node point (u, v, z) to the world, with z along the facing.
#[must_use]
fn model(at: [f64; 2], size: [f64; 2], yaw: f64) -> Mat {
    let r = right(yaw);
    let [w, h] = size;
    [
        [r[0], 0.0, yaw.sin(), at[0] - r[0] * w / 2.0],
        [0.0, -1.0, 0.0, h / 2.0],
        [r[1], 0.0, yaw.cos(), at[1] - r[1] * w / 2.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// A matrix, row by row, in the column-major order of the core.
fn column_major(m: &Mat) -> [f64; 16] {
    let mut out = [0.0; 16];
    for (c, column) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
        for (r, cell) in column.iter_mut().enumerate() {
            *cell = m[r][c];
        }
    }
    out
}

/// The transform of the camera group in the 3D context of the output,
/// whose eye sits `lens.focal` in front of its centre: the world as the
/// camera at `pose` sees it, with y down and z = 0 at the focal distance.
#[must_use]
pub fn camera(lens: &Lens, pose: &Pose) -> [f64; 16] {
    let context = [
        [1.0, 0.0, 0.0, lens.w / 2.0],
        [0.0, -1.0, 0.0, lens.h / 2.0],
        [0.0, 0.0, 1.0, -lens.focal],
        [0.0, 0.0, 0.0, 1.0],
    ];
    column_major(&mul(&context, &view(pose)))
}

/// Where a camera stood on the walk whose group has the transform `group`,
/// as [`camera`] made it: the pose without its height and its pitch.
#[must_use]
pub fn stood_at(lens: &Lens, group: &[f64; 16]) -> Pose {
    let (yaw, pitch) = ((-group[8]).atan2(group[0]), group[6].atan2(-group[5]));
    let across = group[12] - lens.w / 2.0;
    let up = lens.h / 2.0 - group[13];
    let ahead = pitch.cos() * (group[14] + lens.focal) - pitch.sin() * up;
    let (s, c) = yaw.sin_cos();
    Pose {
        x: -(c * across + s * ahead),
        z: s * across - c * ahead,
        yaw,
        ..Pose::default()
    }
}

/// The transform of a pane node in the camera group.
#[must_use]
pub fn pane_model(at: [f64; 2], size: [f64; 2], yaw: f64) -> [f64; 16] {
    column_major(&model(at, size, yaw))
}

/// The transform of the mirror image of a pane in the ground, for a node
/// of the pane's size divided by `k`: the node's top row is the pane's
/// top row, deepest below the ground.
#[must_use]
pub fn mirror_model(lens: &Lens, at: [f64; 2], size: [f64; 2], yaw: f64, k: f64) -> [f64; 16] {
    let flip = [
        [1.0, 0.0, 0.0, 0.0],
        [0.0, -1.0, 0.0, -2.0 * lens.ground],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ];
    column_major(&mul(&flip, &mul(&model(at, size, yaw), &scale(k, 0.0))))
}

/// The transform of the glow node behind a pane at `pane`: a node of the pane's
/// size plus `reach` on each side, divided by `k`, so that its point
/// (0, 0) lies at (-reach, -reach) of the pane.
#[must_use]
pub fn glow_model(pane: &[f64; 16], reach: f64, k: f64) -> [f64; 16] {
    column_major(&mul(&rows(pane), &scale(k, -reach)))
}

/// The centre on the ground and the turn of a pane of `size` whose place
/// in the camera group is the column-major `pane`.
#[must_use]
pub fn stands_at(pane: &[f64; 16], [w, h]: [f64; 2]) -> ([f64; 2], f64) {
    let middle = |k: usize| pane[k] * w / 2.0 + pane[4 + k] * h / 2.0 + pane[12 + k];
    ([middle(0), middle(2)], (-pane[2]).atan2(pane[0]))
}

/// A scale by `k` in the plane of a node, then a shift by `by` on both
/// axes.
fn scale(k: f64, by: f64) -> Mat {
    [
        [k, 0.0, 0.0, by],
        [0.0, k, 0.0, by],
        [0.0, 0.0, 1.0, 0.0],
        [0.0, 0.0, 0.0, 1.0],
    ]
}

/// The matrix for the `transform` of a pane node, column-major: the core
/// divides by w.
#[must_use]
pub fn pane_matrix(lens: &Lens, pose: &Pose, at: [f64; 2], size: [f64; 2], yaw: f64) -> [f64; 16] {
    to_screen(lens, pose, &model(at, size, yaw))
}

/// The matrix for the `transform` of a node whose place in the camera
/// group is the column-major `world`, as [`pane_matrix`] gives it for a
/// pane: it takes the point (u, v) of the node to the output.
#[must_use]
pub fn screen_matrix(lens: &Lens, pose: &Pose, world: &[f64; 16]) -> [f64; 16] {
    to_screen(lens, pose, &rows(world))
}

/// A matrix in the column-major order of the core, row by row.
fn rows(m: &[f64; 16]) -> Mat {
    let mut rows = [[0.0; 4]; 4];
    for (c, column) in m.as_chunks::<4>().0.iter().enumerate() {
        for (r, cell) in column.iter().enumerate() {
            rows[r][c] = *cell;
        }
    }
    rows
}

/// The projection of a model to the output, column-major.
fn to_screen(lens: &Lens, pose: &Pose, model: &Mat) -> [f64; 16] {
    let proj = [
        [lens.focal, 0.0, lens.w / 2.0, 0.0],
        [0.0, -lens.focal, lens.h / 2.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.0, 1.0, 0.0],
    ];
    column_major(&mul(&proj, &mul(&view(pose), model)))
}

/// The point (u, v) of a node on the output, through the column-major
/// matrix of [`pane_matrix`].
#[must_use]
pub fn project(m: &[f64; 16], u: f64, v: f64) -> [f64; 2] {
    let x = m[0] * u + m[4] * v + m[12];
    let y = m[1] * u + m[5] * v + m[13];
    let w = m[3] * u + m[7] * v + m[15];
    [x / w, y / w]
}

/// The depth of a point in front of the camera, in camera space.
#[must_use]
pub fn depth(pose: &Pose, at: [f64; 2]) -> f64 {
    let v = view(pose);
    v[2][0] * at[0] + v[2][2] * at[1] + v[2][3]
}

/// Where a pane (`at`, `size`, `yaw`) is for the camera: `shown` when its centre is on
/// the output, else `behind` the eye, `far` beyond the depth `far`, or
/// `aside` out of the view (F29).
///
/// As `frame` hides it: a corner at or behind the eye is not shown.
#[must_use]
pub fn sight(
    lens: &Lens,
    pose: &Pose,
    (at, size, yaw): ([f64; 2], [f64; 2], f64),
    far: f64,
) -> &'static str {
    let v = view(pose);
    let cam = |r: usize| v[r][0] * at[0] + v[r][2] * at[1] + v[r][3];
    let d = cam(2);
    if d <= lens.focal * 0.1 || !in_front(lens, pose, at, size, yaw) {
        return "behind";
    }
    if d > far {
        return "far";
    }
    let x = lens.w / 2.0 + lens.focal * cam(0) / d;
    let y = lens.h / 2.0 - lens.focal * cam(1) / d;
    if (0.0..=lens.w).contains(&x) && (0.0..=lens.h).contains(&y) {
        "shown"
    } else {
        "aside"
    }
}

/// The leash: a step from `from`, slowed in the outer quarter of the
/// radius `r` when it leads outwards, and cut at `r`.
#[must_use]
pub fn leash(from: [f64; 2], step: [f64; 2], r: f64) -> [f64; 2] {
    let d = from[0].hypot(from[1]);
    let outwards = from[0] * step[0] + from[1] * step[1] > 0.0;
    let slow = if outwards {
        ((r - d) / (r * 0.25)).clamp(0.0, 1.0)
    } else {
        1.0
    };
    let to = [from[0] + step[0] * slow, from[1] + step[1] * slow];
    let len = to[0].hypot(to[1]);
    if len > r {
        [to[0] * r / len, to[1] * r / len]
    } else {
        to
    }
}

/// The pose in front of the face of a pane at `at` with `yaw`, from
/// which it shows at 1:1 and centred: at the focal distance, level.
#[must_use]
pub fn fly_in(lens: &Lens, at: [f64; 2], yaw: f64) -> Pose {
    let (fx, fz) = yaw.sin_cos();
    Pose {
        x: at[0] - fx * lens.focal,
        z: at[1] - fz * lens.focal,
        yaw,
        pitch: 0.0,
        y: 0.0,
    }
}

/// Where a pane of `size` that faces the camera goes at the depth `d`,
/// so that the point `point` of it shows under the screen x of `at`,
/// for `(at, point)`: the
/// pulled window stays under the pointer. A pane that fits in the view
/// stays wholly in it, also for a pointer beside the view.
#[must_use]
pub fn under_pointer(
    lens: &Lens,
    pose: &Pose,
    (at, point): ([f64; 2], [f64; 2]),
    size: [f64; 2],
    d: f64,
) -> [f64; 2] {
    let k = lens.focal / d;
    let width = size[0] * k;
    let left = (at[0] - point[0] * k).clamp(0.0, (lens.w - width).max(0.0));
    let [fx, fz] = pose.forward();
    let [rx, rz] = right(pose.yaw);
    let place = |left: f64| {
        let offset = (left + width / 2.0 - lens.w / 2.0) / k;
        [pose.x + fx * d + rx * offset, pose.z + fz * d + rz * offset]
    };
    let first = place(left);
    let turned = screen_box(lens, pose, first, size, facing([pose.x, pose.z], first));
    let over = turned.map_or(0.0, |b| (b[2] - lens.w).max(0.0) - (-b[0]).max(0.0));
    if over == 0.0 {
        first
    } else {
        place(left - over)
    }
}

/// Where the lift of a pulled pane starts, as `(centre, yaw, height)`: with the top left of the
/// window where it showed (`window`, a point of the output at the front face) the pane shows
/// there at the depth `d`, flat to the view and at its own height; without it, under the pointer
/// as `under_pointer` puts it, facing the eye, at the height of the eye.
#[must_use]
pub fn lift_start(
    (lens, pose): (&Lens, &Pose),
    size: [f64; 2],
    d: f64,
    hold: ([f64; 2], [f64; 2]),
    window: Option<[f64; 2]>,
) -> ([f64; 2], f64, f64) {
    let Some([left, top]) = window else {
        let at = under_pointer(lens, pose, hold, size, d);
        return (at, facing([pose.x, pose.z], at), 0.0);
    };
    let k = lens.focal / d;
    let offset = (left + size[0] * k / 2.0 - lens.w / 2.0) / k;
    let [fx, fz] = pose.forward();
    let [rx, rz] = right(pose.yaw);
    let at = [pose.x + fx * d + rx * offset, pose.z + fz * d + rz * offset];
    (at, pose.yaw, (lens.h / 2.0 - top - size[1] * k / 2.0) / k)
}

/// Whether the whole pane lies in front of the eye. A corner at or behind
/// it has `w <= 0`, and the core would stretch the quad over the output.
#[must_use]
pub fn in_front(lens: &Lens, pose: &Pose, at: [f64; 2], size: [f64; 2], yaw: f64) -> bool {
    screen_box(lens, pose, at, size, yaw).is_some()
}

/// The box of a pane on the output: left, top, right, bottom; `None`
/// when a corner lies at or behind the eye.
pub fn screen_box(
    lens: &Lens,
    pose: &Pose,
    at: [f64; 2],
    size: [f64; 2],
    yaw: f64,
) -> Option<[f64; 4]> {
    if depth(pose, at) <= lens.focal * 0.1 {
        return None;
    }
    let m = pane_matrix(lens, pose, at, size, yaw);
    let corners = [
        [0.0, 0.0],
        [size[0], 0.0],
        [0.0, size[1]],
        [size[0], size[1]],
    ];
    let mut b = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    for [u, v] in corners {
        let w = m[3] * u + m[7] * v + m[15];
        if w <= 0.0 {
            return None;
        }
        let [x, y] = project(&m, u, v);
        b = [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)];
    }
    Some(b)
}

/// The place of a new pane of `size` in the view direction (C7): ahead
/// at `distance`, else shifted sideways, nearer or farther, but always
/// with its whole face in the view, clear of the other panes on the
/// output and on the ground. `others` are the centres, sizes and yaws of
/// the panes; the new pane faces the camera. `None` when no spot in the
/// view is free.
///
/// ponytail: a fixed grid of 7 depths and 17 shifts of 1/16 of the
/// output; a finer search if panes get packed tight.
#[must_use]
pub fn place(
    lens: &Lens,
    pose: &Pose,
    distance: f64,
    size: [f64; 2],
    others: &[([f64; 2], [f64; 2], f64)],
) -> Option<[f64; 2]> {
    let [fx, fz] = pose.forward();
    let boxes: Vec<[f64; 4]> = (others.iter())
        .filter_map(|(at, size, yaw)| screen_box(lens, pose, *at, *size, *yaw))
        .collect();
    let gap = 8.0;
    let free = |p: [f64; 2]| {
        let Some(b) = screen_box(lens, pose, p, size, facing([pose.x, pose.z], p)) else {
            return false;
        };
        let inside = b[0] >= 0.0 && b[1] >= 0.0 && b[2] <= lens.w && b[3] <= lens.h;
        let clear = boxes.iter().all(|o| {
            b[2] + gap <= o[0] || o[2] + gap <= b[0] || b[3] + gap <= o[1] || o[3] + gap <= b[1]
        });
        let apart = (others.iter())
            .all(|(q, s, _)| (p[0] - q[0]).hypot(p[1] - q[1]) >= f64::midpoint(size[0], s[0]));
        inside && clear && apart
    };
    [1.0, 0.8, 1.25, 1.6, 2.0, 2.5, 3.0]
        .into_iter()
        .flat_map(|k| {
            (0..17_i32).map(move |i| {
                let lateral = f64::from((i + 1) / 2) * if i % 2 == 1 { 1.0 } else { -1.0 };
                (distance * k, lateral)
            })
        })
        .map(|(z, side)| {
            let shift = side * lens.w / 16.0 * z / lens.focal;
            [pose.x + fx * z + fz * shift, pose.z + fz * z - fx * shift]
        })
        .find(|&p| free(p))
}

/// The place of a pane of `size` whose box on the screen of `lens` is
/// `wide` wide and has its inner edge `gap` clear of `edge`, on the left
/// of it for `left`, else on the right, its face to the eye; and the box.
/// The pane goes out along the line of sight until it is as narrow as
/// asked, and across it until its edge sits where it should (dj2-21).
#[must_use]
pub fn slot_beside(
    lens: &Lens,
    pose: &Pose,
    size: [f64; 2],
    (edge, gap, wide): (f64, f64, f64),
    left: bool,
) -> Option<([f64; 2], [f64; 4])> {
    let [fx, fz] = pose.forward();
    let sign = if left { -1.0 } else { 1.0 };
    let (mut depth, mut across) = (size[0] * lens.focal / wide, 0.0);
    let mut found = None;
    for _ in 0..8 {
        let at = [
            pose.x + fx * depth + fz * across,
            pose.z + fz * depth - fx * across,
        ];
        let b = screen_box(lens, pose, at, size, facing([pose.x, pose.z], at))?;
        found = Some((at, b));
        let inner = if left { b[2] } else { b[0] };
        across += (edge + sign * gap - inner) * depth / lens.focal;
        depth *= (b[2] - b[0]) / wide;
    }
    found
}

/// The place of a pane of `width` that must come although no spot in
/// the view is free, such as a pane of a construct file: `distance`
/// ahead of the camera, or beside the panes in the way, right first,
/// then left. `others` are the centres and widths of the panes. The
/// spot goes farther out along its line of sight until the whole pane
/// is on the screen of `lens`, so that no pane stands cut by the edge.
/// A fixed search of 16 slots, each moved out along the line of sight and
/// toward or past the slot. With no such spot the pane stands round the
/// camera, out of the view ([`around`]), and never in another one.
#[must_use]
pub fn beside(
    lens: &Lens,
    pose: &Pose,
    distance: f64,
    width: f64,
    others: &[([f64; 2], f64)],
) -> [f64; 2] {
    let [fx, fz] = pose.forward();
    let ahead = [pose.x + fx * distance, pose.z + fz * distance];
    let gap = width * 0.1;
    let free = |p: [f64; 2]| {
        others
            .iter()
            .all(|(q, w)| (p[0] - q[0]).hypot(p[1] - q[1]) >= (width + w) / 2.0 + gap)
    };
    let size = [width, width * lens.h / lens.w];
    let from = [pose.x, pose.z];
    let boxes: Vec<[f64; 4]> = (others.iter())
        .filter_map(|(q, w)| {
            screen_box(lens, pose, *q, [*w, w * lens.h / lens.w], facing(from, *q))
        })
        .collect();
    let seen = |p: [f64; 2]| {
        let clear = |b: [f64; 4]| {
            b[0] >= 0.0
                && b[2] <= lens.w
                && boxes
                    .iter()
                    .all(|o| b[2] + 8.0 <= o[0] || o[2] + 8.0 <= b[0])
        };
        screen_box(lens, pose, p, size, facing(from, p)).is_some_and(clear) && free(p)
    };
    let slot = |k: i32| {
        let sign = if k % 2 == 1 { 1.0 } else { -1.0 };
        let shift = f64::from((k + 1) / 2) * sign * (width + gap);
        [ahead[0] + fz * shift, ahead[1] - fx * shift]
    };
    let moved = |spot: [f64; 2], m: f64, s: f64| {
        let slot = [
            ahead[0] + (spot[0] - ahead[0]) * s,
            ahead[1] + (spot[1] - ahead[1]) * s,
        ];
        [
            from[0] + (slot[0] - from[0]) * m,
            from[1] + (slot[1] - from[1]) * m,
        ]
    };
    let nearest = |spot: [f64; 2]| {
        (0..=30_i32)
            .flat_map(|k| {
                [
                    0, 1, -1, 2, -2, 3, -3, 4, -4, 5, -5, 6, -6, 7, -7, 8, -8, 9, -9, 10, -10,
                ]
                .map(|j| (1.0 + f64::from(k) * 0.1, 1.0 + f64::from(j) * 0.1))
            })
            .map(|(m, s)| moved(spot, m, s))
            .find(|&p| seen(p))
    };
    (0..16_i32)
        .find_map(|k| nearest(slot(k)))
        .unwrap_or_else(|| around(pose, distance, (width, gap), others))
}

/// The free place round the camera nearest to its view: `distance` away,
/// right first, then left, a tenth of a pane at a time, and clear of the
/// panes `others`, also of those farther out in the line of sight. When
/// none is left, panes stand behind others, a pane farther out.
fn around(
    pose: &Pose,
    distance: f64,
    (width, gap): (f64, f64),
    others: &[([f64; 2], f64)],
) -> [f64; 2] {
    let from = [pose.x, pose.z];
    let half = |p: [f64; 2], w: f64| (w / 2.0 / (p[0] - from[0]).hypot(p[1] - from[1])).atan();
    let apart = |p: [f64; 2]| {
        others
            .iter()
            .all(|(q, w)| (p[0] - q[0]).hypot(p[1] - q[1]) >= f64::midpoint(width, *w) + gap)
    };
    let clear = |p: [f64; 2]| {
        others.iter().all(|(q, w)| {
            let turn = (facing(from, p) - facing(from, *q)).rem_euclid(std::f64::consts::TAU);
            turn.min(std::f64::consts::TAU - turn) >= half(p, width) + half(*q, *w)
        })
    };
    let ring = |n: usize| {
        let r = (0..n).fold(distance, |r, _| r + width + gap);
        let step = width * 0.1 / r;
        (std::iter::successors(Some(0.0), move |turn| Some(turn + step)))
            .take_while(|turn| *turn <= std::f64::consts::PI)
            .flat_map(|turn| [turn, -turn])
            .map(move |turn| {
                let (x, z) = (pose.yaw + turn).sin_cos();
                [pose.x + x * r, pose.z + z * r]
            })
    };
    (ring(0).find(|&p| apart(p) && clear(p)))
        .or_else(|| (0..=others.len()).flat_map(ring).find(|&p| apart(p)))
        .unwrap_or(from)
}

/// Where the ray through the screen point `p` hits a pane of `size` at
/// `at` with `yaw`, from either side: its distance along the ray, or
/// `None`. Only a press that the construct grabs needs it: the core casts
/// the ray of all other input. With the distance comes the point (u, v)
/// of the pane under the ray.
///
/// The ray in camera space, then undo the pitch and the yaw.
///
/// The plane of the pane, its normal along its yaw.
#[must_use]
#[allow(clippy::too_many_arguments, reason = "the ray and the pane")]
pub fn hit(
    lens: &Lens,
    pose: &Pose,
    p: [f64; 2],
    at: [f64; 2],
    size: [f64; 2],
    yaw: f64,
) -> Option<(f64, [f64; 2])> {
    let (x, y) = (
        (p[0] - lens.w / 2.0) / lens.focal,
        -(p[1] - lens.h / 2.0) / lens.focal,
    );
    let (sp, cp) = pose.pitch.sin_cos();
    let (ry, rz) = (cp * y + sp, -sp * y + cp);
    let (s, c) = pose.yaw.sin_cos();
    let ray = [c * x + s * rz, ry, -s * x + c * rz];
    let eye = [pose.x, pose.z];
    let r = right(yaw);
    let n = [-r[1], r[0]];
    let denom = ray[0] * n[0] + ray[2] * n[1];
    if denom.abs() <= 1e-9 {
        return None;
    }
    let t = ((at[0] - eye[0]) * n[0] + (at[1] - eye[1]) * n[1]) / denom;
    let hit = [
        eye[0] + ray[0] * t - at[0],
        pose.y + ray[1] * t,
        eye[1] + ray[2] * t - at[1],
    ];
    let u = hit[0] * r[0] + hit[2] * r[1];
    (t > 0.0 && u.abs() <= size[0] / 2.0 && hit[1].abs() <= size[1] / 2.0)
        .then_some((t, [u + size[0] / 2.0, size[1] / 2.0 - hit[1]]))
}

#[cfg(test)]
mod tests {
    use super::*;

    const LENS: Lens = Lens {
        w: 1280.0,
        h: 800.0,
        focal: 832.0,
        ground: 560.0,
    };

    fn close(a: [f64; 2], b: [f64; 2]) -> bool {
        (a[0] - b[0]).abs() < 1e-6 && (a[1] - b[1]).abs() < 1e-6
    }

    /// The camera group tells where the person stood, from any height and at
    /// any pitch.
    #[test]
    fn the_camera_group_tells_where_the_camera_stood() {
        let pose = Pose {
            x: 320.0,
            z: -1500.0,
            yaw: 2.6,
            pitch: -0.3,
            y: 240.0,
        };
        let stood = stood_at(&LENS, &camera(&LENS, &pose));
        assert!(close([stood.x, stood.z], [pose.x, pose.z]), "{stood:?}");
        assert!(close([stood.yaw, stood.y], [pose.yaw, 0.0]), "{stood:?}");
    }

    /// dj1-2 (take, beat 3): a window dragged out of its face lifts from where it showed: the
    /// pane starts with the top left of the window, at its size, flat to the view like the face,
    /// at the height of the window (the take's pane started clamped into the view, turned to
    /// the eye and at the height of the eye, a jump of the whole window by 390 px and 1.1x).
    #[test]
    fn the_lift_of_a_pulled_pane_starts_where_the_window_was() {
        let pose = Pose::default();
        let size = [560.0, 375.0];
        let window = [982.0, 278.0];
        let hold = ([1288.0, 300.0], [248.5, 12.5]);
        let (at, yaw, y) = lift_start((&LENS, &pose), size, LENS.focal, hold, Some(window));
        assert!(
            (yaw - pose.yaw).abs() < 1e-9,
            "flat to the view like the face, not turned to the eye: yaw {yaw}"
        );
        let left = LENS.w / 2.0 + at[0] - size[0] / 2.0;
        assert!(
            (left - window[0]).abs() < 1e-6,
            "the pane starts at x {left}, the window showed at {}",
            window[0]
        );
        let top = LENS.h / 2.0 - y - size[1] / 2.0;
        assert!(
            (top - window[1]).abs() < 1e-6,
            "the pane starts at y {top}, the window showed at {}",
            window[1]
        );
        assert!(
            (at[1] - LENS.focal).abs() < 1e-6,
            "at the depth of the face: {at:?}"
        );
    }

    /// A pane that faces the camera, from any side, shows upright and
    /// unmirrored, its left edge left of its right edge.

    #[test]
    fn a_pulled_pane_holds_its_point_under_the_pointer_inside_the_view() {
        let pose = Pose::default();
        let size = [200.0, 100.0];
        let at = under_pointer(&LENS, &pose, ([900.0, 300.0], [50.0, 10.0]), size, 700.0);
        assert!((depth(&pose, at) - 700.0).abs() < 1e-9);
        let yaw = facing([pose.x, pose.z], at);
        let shown = screen_box(&LENS, &pose, at, size, yaw).expect("in view");
        let left = 900.0 - 50.0 * LENS.focal / 700.0;
        assert!((shown[0] - left).abs() < 5.0, "{shown:?} {left}");
        let beside = under_pointer(&LENS, &pose, ([1480.0, 300.0], [50.0, 10.0]), size, 700.0);
        let yaw = facing([pose.x, pose.z], beside);
        let shown = screen_box(&LENS, &pose, beside, size, yaw).expect("in view");
        assert!(
            shown[2] <= LENS.w + 5.0 && shown[0] > 0.0,
            "in the view: {shown:?}"
        );
    }
    /// A camera that stands back from the pane and looks at it.
    /// Facing: both edges equally far, so equally tall on screen.
    #[test]
    fn a_pane_faces_the_camera() {
        let at = [300.0, 2000.0];
        for yaw_deg in [0.0, 70.0, 160.0, -120.0] {
            let yaw = f64::to_radians(yaw_deg);
            let pose = Pose {
                x: at[0] - yaw.sin() * 1500.0,
                z: at[1] - yaw.cos() * 1500.0,
                yaw,
                pitch: 0.0,
                y: 0.0,
            };
            let face = facing([pose.x, pose.z], at);
            let m = pane_matrix(&LENS, &pose, at, [1280.0, 800.0], face);
            let [l, r] = [project(&m, 0.0, 400.0), project(&m, 1280.0, 400.0)];
            let [t, b] = [project(&m, 640.0, 0.0), project(&m, 640.0, 800.0)];
            assert!(
                l[0] < r[0] && t[1] < b[1],
                "{yaw_deg}: {l:?} {r:?} {t:?} {b:?}"
            );
            assert!((l[0] + r[0] - 1280.0).abs() < 1e-6, "centred: {l:?} {r:?}");
            let scale = (r[0] - l[0]) / 1280.0;
            assert!((scale - 832.0 / 1500.0).abs() < 1e-9, "{scale}");
        }
    }

    /// From the fly-in pose, the pane of the output size covers the
    /// output at 1:1: the matrix maps each corner to itself, also for a
    /// pane that the camera sees at an angle before.
    /// A smaller window shows centred at 1:1.
    #[test]
    fn the_fly_in_pose_shows_the_pane_at_one_to_one() {
        let at = [-900.0, 2400.0];
        let yaw = facing([100.0, -300.0], at) + 0.7;
        let pose = fly_in(&LENS, at, yaw);
        assert!(pose.pitch.abs() < f64::EPSILON);
        assert!((pose.x - at[0]).hypot(pose.z - at[1]) - 832.0 < 1e-9);
        let m = pane_matrix(&LENS, &pose, at, [1280.0, 800.0], yaw);
        for (u, v) in [(0.0, 0.0), (1280.0, 0.0), (0.0, 800.0), (1280.0, 800.0)] {
            assert!(close(project(&m, u, v), [u, v]), "{u} {v}");
        }
        let m = pane_matrix(&LENS, &pose, at, [800.0, 600.0], yaw);
        assert!(close(project(&m, 0.0, 0.0), [240.0, 100.0]));
        assert!(close(project(&m, 800.0, 600.0), [1040.0, 700.0]));
    }

    /// A point (u, v) of a node with the transform `model` in the camera
    /// group, as the 3D context of the core projects it: w = 1 + z / d
    /// around the centre of the output.
    fn in_context(pose: &Pose, model: &[f64; 16], u: f64, v: f64) -> [f64; 2] {
        let c = camera(&LENS, pose);
        let apply = |m: &[f64; 16], p: [f64; 3]| {
            [0, 1, 2].map(|r| m[r] * p[0] + m[4 + r] * p[1] + m[8 + r] * p[2] + m[12 + r])
        };
        let [x, y, z] = apply(&c, apply(model, [u, v, 0.0]));
        let w = 1.0 + z / LENS.focal;
        [
            LENS.w / 2.0 + (x - LENS.w / 2.0) / w,
            LENS.h / 2.0 + (y - LENS.h / 2.0) / w,
        ]
    }

    /// The core shows a pane in the camera group where the projection of
    /// the construct puts it, from any pose.
    #[test]
    fn the_context_of_the_core_shows_a_pane_where_the_lens_projects_it() {
        let (at, size, yaw) = ([-400.0, 1800.0], [640.0, 400.0], 0.6);
        let pose = Pose {
            x: 120.0,
            z: -300.0,
            yaw: 0.2,
            pitch: 0.1,
            y: 0.0,
        };
        let model = pane_model(at, size, yaw);
        let m = pane_matrix(&LENS, &pose, at, size, yaw);
        for (u, v) in [(0.0, 0.0), (640.0, 0.0), (100.0, 300.0), (640.0, 400.0)] {
            assert!(
                close(in_context(&pose, &model, u, v), project(&m, u, v)),
                "{u} {v}"
            );
        }
    }

    /// From the fly-in pose the camera group maps the pane at z = 0, so the
    /// core draws it at 1:1.
    #[test]
    fn a_pane_flown_into_lies_at_the_focal_plane() {
        let (at, yaw) = ([300.0, 2000.0], -0.4);
        let pose = fly_in(&LENS, at, yaw);
        let model = pane_model(at, [1280.0, 800.0], yaw);
        for (u, v) in [(0.0, 0.0), (1280.0, 800.0)] {
            assert!(close(in_context(&pose, &model, u, v), [u, v]), "{u} {v}");
        }
    }

    /// The mirror image hangs under the ground: the pane's bottom row
    /// shows as deep below the ground as the pane floats above it, the
    /// top row deeper still.
    /// The world point (0, y, 2000) shows at 400 - y * 832 / 2000.
    #[test]
    fn the_mirror_image_hangs_under_the_ground() {
        let at = [0.0, 2000.0];
        let m = mirror_model(&LENS, at, [1280.0, 800.0], 0.0, 4.0);
        let screen = |y: f64| [640.0, 400.0 - y * 832.0 / 2000.0];
        let pose = Pose::default();
        assert!(close(
            in_context(&pose, &m, 160.0, 200.0),
            screen(-1120.0 + 400.0)
        ));
        assert!(close(
            in_context(&pose, &m, 160.0, 0.0),
            screen(-1120.0 - 400.0)
        ));
    }

    /// The label of a pane straight ahead sits centred under it.
    #[test]
    fn the_label_place_of_a_pane_ahead_is_centred_under_it() {
        let size = [1280.0, 800.0];
        let m = pane_matrix(&LENS, &Pose::default(), [0.0, 1664.0], size, 0.0);
        let [x, y] = project(&m, size[0] / 2.0, size[1]);
        assert!((x - 640.0).abs() < 1e-9, "{x}");
        assert!((y - 600.0).abs() < 1e-9, "{y}");
    }

    /// In the outer quarter, outwards: slower.
    /// At R, outwards: no move; inwards: the full step.
    /// A step along the border never leaves the circle.
    /// No number of steps passes R.
    #[test]
    fn the_leash_slows_near_r_and_stops_at_r() {
        let r = 1000.0;
        assert_eq!(leash([0.0, 0.0], [0.0, 100.0], r), [0.0, 100.0]);
        let near = leash([0.0, 875.0], [0.0, 100.0], r);
        assert!((near[1] - 925.0).abs() < 1e-9, "{near:?}");
        assert_eq!(leash([0.0, 1000.0], [0.0, 100.0], r), [0.0, 1000.0]);
        assert_eq!(leash([0.0, 1000.0], [0.0, -100.0], r), [0.0, 900.0]);
        let side = leash([0.0, 990.0], [300.0, 0.0], r);
        assert!(side[0].hypot(side[1]) <= r + 1e-9, "{side:?}");
        let mut p = [0.0, 0.0];
        for _ in 0..1000 {
            p = leash(p, [37.0, 59.0], r);
        }
        assert!(p[0].hypot(p[1]) <= r + 1e-9);
    }

    /// A new pane goes ahead if it is free, else to a spot in the view;
    /// with the view full, nowhere.
    /// A pane that fills the view leaves no room.
    #[test]
    fn a_new_pane_goes_into_the_view_or_nowhere() {
        let pose = Pose::default();
        let size = [640.0, 400.0];
        assert_eq!(place(&LENS, &pose, 2000.0, size, &[]), Some([0.0, 2000.0]));
        let first = [([0.0, 2000.0], size, 0.0)];
        let spot = place(&LENS, &pose, 2000.0, size, &first).unwrap();
        assert_ne!(spot, [0.0, 2000.0]);
        let b = screen_box(&LENS, &pose, spot, size, facing([0.0, 0.0], spot)).unwrap();
        assert!(
            b[0] >= 0.0 && b[2] <= LENS.w && b[1] >= 0.0 && b[3] <= LENS.h,
            "{b:?}"
        );
        let a = screen_box(&LENS, &pose, first[0].0, size, 0.0).unwrap();
        assert!(
            b[0] >= a[2] || b[2] <= a[0] || b[1] >= a[3] || b[3] <= a[1],
            "{a:?} {b:?}"
        );
        let full = [([0.0, 800.0], [1400.0, 900.0], 0.0)];
        assert_eq!(place(&LENS, &pose, 2000.0, size, &full), None);
    }

    /// A pane turned by 60 degrees shows about half as wide: it stands
    /// at twice the focal length, its far left edge lies at 520, so a
    /// click at 544 hits, one at 512 misses; facing, both hit.
    #[test]
    fn a_click_hits_the_pane_under_it() {
        let pose = Pose {
            x: 0.0,
            z: 0.0,
            yaw: 0.0,
            pitch: 0.0,
            y: 0.0,
        };
        let at = [0.0, 1664.0];
        let size = [1280.0, 800.0];
        assert!(
            (hit(&LENS, &pose, [640.0, 400.0], at, size, 0.0).unwrap().0 - 1664.0).abs() < 1e-9
        );
        assert!(hit(&LENS, &pose, [330.0, 400.0], at, size, 0.0).is_some());
        assert!(hit(&LENS, &pose, [310.0, 400.0], at, size, 0.0).is_none());
        assert!(hit(&LENS, &pose, [640.0, 190.0], at, size, 0.0).is_none());
        let behind = Pose { yaw: 3.0, ..pose };
        assert!(hit(&LENS, &behind, [640.0, 400.0], at, size, 0.0).is_none());
        let turned = f64::to_radians(60.0);
        assert!(hit(&LENS, &pose, [544.0, 400.0], at, size, turned).is_some());
        assert!(hit(&LENS, &pose, [512.0, 400.0], at, size, turned).is_none());
        assert!(hit(&LENS, &pose, [512.0, 400.0], at, size, 0.0).is_some());
    }

    /// A pane keeps its yaw while the camera walks past it and looks at
    /// it: its matrix is the one of a fixed object, so the near edge
    /// shows taller than the far one.
    /// The right edge is nearer to a camera on the right.
    #[test]
    fn a_pane_does_not_turn_while_the_camera_walks() {
        let at = [0.0, 2000.0];
        let size = [1280.0, 800.0];
        let yaw = facing([0.0, 0.0], at);
        let past = Pose {
            x: 1500.0,
            yaw: facing([1500.0, 0.0], at),
            ..Pose::default()
        };
        let m = pane_matrix(&LENS, &past, at, size, yaw);
        let height = |u: f64| project(&m, u, size[1])[1] - project(&m, u, 0.0)[1];
        assert!(
            height(size[0]) > height(0.0) * 1.1,
            "{} {}",
            height(0.0),
            height(size[0])
        );
    }

    /// Walking sideways past a pane puts its near corner level with or
    /// behind the eye while its centre is still ahead: it must not show.
    #[test]
    fn a_pane_with_a_corner_behind_the_eye_does_not_show() {
        let at = [0.0, 2000.0];
        let size = [1280.0, 800.0];
        let yaw = facing([0.0, 0.0], at);
        assert!(in_front(&LENS, &Pose::default(), at, size, yaw));
        let beside = Pose {
            x: 670.0,
            z: 1900.0,
            ..Pose::default()
        };
        assert!(depth(&beside, at) > LENS.focal * 0.1);
        assert!(!in_front(&LENS, &beside, at, size, 0.5));
    }

    /// The centre shows, but a corner of the turned pane is behind the eye.
    #[test]
    fn the_sight_tells_where_a_pane_is() {
        let pose = Pose::default();
        assert_eq!(
            sight(&LENS, &pose, ([0.0, 2000.0], [640.0, 400.0], 0.0), 6000.0),
            "shown"
        );
        assert_eq!(
            sight(&LENS, &pose, ([0.0, -2000.0], [640.0, 400.0], 0.0), 6000.0),
            "behind"
        );
        assert_eq!(
            sight(&LENS, &pose, ([0.0, 9000.0], [640.0, 400.0], 0.0), 6000.0),
            "far"
        );
        assert_eq!(
            sight(
                &LENS,
                &pose,
                ([4000.0, 2000.0], [640.0, 400.0], 0.0),
                6000.0
            ),
            "aside"
        );
        let up = Pose { pitch: 1.0, ..pose };
        let turned = ([0.0, 400.0], [4000.0, 400.0], std::f64::consts::FRAC_PI_2);
        assert_eq!(sight(&LENS, &pose, turned, 6000.0), "behind");
        assert_eq!(
            sight(&LENS, &up, ([0.0, 2000.0], [640.0, 400.0], 0.0), 6000.0),
            "aside"
        );
    }

    #[test]
    fn a_pane_shows_its_back_to_an_eye_behind_its_face() {
        let at = [0.0, 2000.0];
        let yaw = facing([0.0, 0.0], at);
        assert!(!shows_back([0.0, 0.0], at, yaw));
        assert!(shows_back([0.0, 3000.0], at, yaw));
        assert!(shows_back(
            [-3000.0, 0.0],
            [-3000.0, 2000.0],
            std::f64::consts::PI
        ));
    }

    #[test]
    fn a_glide_turns_the_short_way() {
        let a = Pose {
            x: 0.0,
            z: 0.0,
            yaw: 3.0,
            pitch: 0.0,
            y: 0.0,
        };
        let b = Pose { yaw: -3.0, ..a };
        let mid = a.lerp(&b, 0.5);
        assert!((mid.yaw - (3.0 + (std::f64::consts::TAU - 6.0) / 2.0)).abs() < 1e-9);
    }

    /// Twenty windows on the outputs of a laptop: each stands where no
    /// other one does, and so near that one can turn to it.
    #[test]
    fn a_pane_past_the_view_stands_round_the_camera_and_in_no_other() {
        for (w, h) in [(1280.0, 800.0), (1920.0, 1200.0)] {
            let lens = Lens::new(w, h);
            let mut others: Vec<([f64; 2], f64)> = Vec::new();
            for n in 0..20 {
                let at = beside(&lens, &Pose::default(), 2000.0, w, &others);
                for (q, _) in &others {
                    let apart = (at[0] - q[0]).hypot(at[1] - q[1]);
                    assert!(apart >= w, "pane {n} at {at:?} stands in {q:?}");
                }
                if n < 5 {
                    let turn = |q: [f64; 2]| facing([0.0, 0.0], q);
                    let hides = (others.iter()).any(|(q, _)| (turn(at) - turn(*q)).abs() < 0.3);
                    assert!(!hides, "pane {n} at {at:?} hides another");
                }
                let far = at[0].hypot(at[1]);
                assert!(n >= 5 || far < 6000.0, "pane {n} is {far} away");
                others.push((at, w));
            }
        }
    }

    #[test]
    fn panes_beside_stand_whole_on_the_screen_and_clear_of_each_other() {
        let lens = Lens::new(1280.0, 800.0);
        let pose = Pose::default();
        let size = [1280.0, 800.0];
        let mut others: Vec<([f64; 2], f64)> = Vec::new();
        for n in 0..3 {
            let at = beside(&lens, &pose, 2000.0, size[0], &others);
            let b = screen_box(&lens, &pose, at, size, facing([0.0, 0.0], at)).unwrap();
            assert!(b[0] >= 0.0 && b[2] <= lens.w, "pane {n} is cut: {b:?}");
            others.push((at, size[0]));
        }
    }
}
