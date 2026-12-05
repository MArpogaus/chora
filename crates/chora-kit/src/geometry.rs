//! Geometries of panes (D76): the slots of panes in one 3D context of
//! the core. Each shape is a [`Geometry`]: its slots, the transform of a
//! slot at a turn, the turn between neighbour slots, and the slots that
//! look away from the eye, which the plugin hides (D19). The first is the
//! cube: four side faces at 90 degrees around a centre, with an optional
//! top and bottom.
//!
//! The space is the one of a 3D context: x to the right, y down and z
//! away from the eye, in logical pixels. The cube has its centre at the
//! origin. A transform maps the point (u, v, z) of a face node to the
//! space, as a 4x4 matrix in the column-major order of the core.
#![allow(clippy::many_single_char_names, reason = "the names of the math")]

use std::{
    f64::consts::{FRAC_PI_2, PI, TAU},
    time::{Duration, Instant},
};

/// A 4x4 matrix in column-major order, as `transform` of a node takes it.
pub type Matrix = [f64; 16];

/// A geometry of panes (D76, ar-6): slots for panes, the transform of
/// each slot at a turn about the y axis, and which slots face the eye.
/// The slots of the ring stand one [`Geometry::step`] apart around the
/// centre, at [`Geometry::reach`] from it; slot `i` comes to the front,
/// at z = -reach, at [`Geometry::turn_of`]`(i)`. Further slots, such as
/// the caps of a cube, follow the ring.
pub trait Geometry: std::fmt::Debug + Send + Sync {
    /// The name of the shape: `cube` or `cylinder`.
    fn name(&self) -> &'static str;

    /// The number of slots.
    fn slots(&self) -> usize;

    /// The number of slots in the ring that a turn goes round.
    fn ring(&self) -> usize;

    /// The size of the node of slot `i`.
    fn size_of(&self, i: usize) -> [f64; 2];

    /// How far the plane of a slot of the ring lies from the centre.
    fn reach(&self) -> f64;

    /// The transform of slot `i` at `turn`, the angle about the y axis.
    fn slot(&self, i: usize, turn: f64) -> Matrix;

    /// The angle between two neighbour slots of the ring.
    fn step(&self) -> f64 {
        TAU / f64::from(u32::try_from(self.ring()).unwrap_or(u32::MAX).max(1))
    }

    /// The turn that brings slot `i` of the ring to the front.
    fn turn_of(&self, i: usize) -> f64 {
        -f64::from(u32::try_from(i).unwrap_or(u32::MAX)) * self.step()
    }

    /// The transform of a plane that lies over slot `i` at `turn`, with
    /// its corner at `at` of the slot, lifted by `lift` off the slot
    /// toward its front.
    fn lifted(&self, i: usize, turn: f64, at: [f64; 2], lift: f64) -> Matrix {
        let offset = columns(
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [at[0], at[1], -lift],
        );
        times(&self.slot(i, turn), &offset)
    }

    /// How squarely slot `i` at `turn` looks at an eye at `eye`: the
    /// cosine of the angle between its front, which looks along -z of
    /// the slot, and the way from its centre to the eye; 1 face on, 0
    /// edge on, below 0 when it looks away.
    fn facing(&self, i: usize, turn: f64, eye: [f64; 3]) -> f64 {
        let m = self.slot(i, turn);
        let [w, h] = self.size_of(i);
        let centre = [0, 1, 2].map(|r| m[r] * w / 2.0 + m[4 + r] * h / 2.0 + m[12 + r]);
        let normal = [0, 1, 2].map(|r| -m[8 + r]);
        let way = [0, 1, 2].map(|k| eye[k] - centre[k]);
        let far = way.iter().map(|v| v * v).sum::<f64>().sqrt();
        let dot = (0..3).map(|k| normal[k] * way[k]).sum::<f64>();
        if far > 0.0 { dot / far } else { 0.0 }
    }

    /// Whether slot `i` at `turn` shows its front to an eye at `eye`.
    fn faces_eye(&self, i: usize, turn: f64, eye: [f64; 3]) -> bool {
        self.facing(i, turn, eye) > 0.0
    }

    /// The bend of slot `i` at `turn` for an eye at `eye`: for each of
    /// `cols` + 1 columns of a grid over its node, from left to right,
    /// the x of the column in the node and its depth behind the plane of
    /// [`Geometry::slot`]. The part of the slot that looks away from the
    /// eye folds onto the edge that it sees, so that it draws nothing.
    /// `None` for a flat slot, which its node draws as it is.
    fn curve(&self, _i: usize, _turn: f64, _eye: [f64; 3], _cols: u32) -> Option<Vec<[f64; 2]>> {
        None
    }
}

/// A cube of faces of `size`: the side faces have this size, so the cube
/// is `size[0]` deep; the top and the bottom, with `caps`, are squares of
/// `size[0]`. Its ring is the four sides, a quarter turn apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cube {
    /// The width and height of a side face.
    pub size: [f64; 2],
    /// Whether the cube has a top and a bottom face.
    pub caps: bool,
}

/// The index of the top face, with caps.
pub const TOP: usize = 4;
/// The index of the bottom face, with caps.
pub const BOTTOM: usize = 5;

impl Geometry for Cube {
    fn name(&self) -> &'static str {
        "cube"
    }

    /// Four sides, and two caps with `caps`.
    fn slots(&self) -> usize {
        if self.caps { 6 } else { 4 }
    }

    fn ring(&self) -> usize {
        4
    }

    fn size_of(&self, i: usize) -> [f64; 2] {
        if i >= TOP {
            [self.size[0], self.size[0]]
        } else {
            self.size
        }
    }

    fn reach(&self) -> f64 {
        self.size[0] / 2.0
    }

    /// At turn 0, face 0 looks at the eye, at z = -depth / 2.
    fn slot(&self, i: usize, turn: f64) -> Matrix {
        let [w, h] = self.size;
        let d = w / 2.0;
        let local = match i {
            TOP => columns(
                [1.0, 0.0, 0.0],
                [0.0, 0.0, -1.0],
                [0.0, 1.0, 0.0],
                [-d, -h / 2.0, d],
            ),
            BOTTOM => columns(
                [1.0, 0.0, 0.0],
                [0.0, 0.0, 1.0],
                [0.0, -1.0, 0.0],
                [-d, h / 2.0, -d],
            ),
            side => ring_slot(self.size, d, -self.turn_of(side % 4)),
        };
        times(&yaw(turn), &local)
    }
}

/// A cylinder of `slots` curved slots of `size` around the y axis (D76,
/// dm-14): each slot is a part of the mantle, as wide as a face along it,
/// and the slots meet at their edges with no gap, so that the eye sees
/// one round surface. `bend` morphs it out of the cube (dm-13): at 0 it
/// is the cube, whose four sides are the first slots of the ring (slot
/// 0 and the last three), flat and a quarter turn apart, and the other
/// slots have no width between the sides at the corner; at 1 it is the
/// cylinder. In between, the sides close up and bend, the reach grows,
/// and the other slots open between them, so that the ring stays closed.
/// Slot 0 looks at the eye at turn 0, and a turn goes round all the
/// slots. A slot that bends draws through [`Geometry::curve`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cylinder {
    /// The width and height of a slot.
    pub size: [f64; 2],
    /// The number of slots, 3 or more.
    pub slots: usize,
    /// From the cube (0) to the cylinder (1).
    pub bend: f64,
}

/// The sides of the cube that a cylinder grows out of.
const SIDES: usize = 4;
/// Below this bend of a slot (its width over its radius) it draws flat.
const FLAT: f64 = 1e-6;

/// The place of a slot of a [`Cylinder`]: the angle of its middle about
/// the y axis, how far its middle is from the axis, its width along the
/// mantle and its curvature (one over the radius of its bend).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Arc {
    angle: f64,
    reach: f64,
    width: f64,
    curvature: f64,
}

impl Cylinder {
    /// The cylinder of `slots` slots of `size`, fully bent.
    #[must_use]
    pub fn round(size: [f64; 2], slots: usize) -> Self {
        Self {
            size,
            slots,
            bend: 1.0,
        }
    }

    fn count(&self) -> f64 {
        f64::from(u32::try_from(self.slots.max(1)).unwrap_or(u32::MAX))
    }

    /// How many slots are sides of the cube.
    fn sides(&self) -> usize {
        self.slots.min(SIDES)
    }

    /// The angle between the middles of two sides, and of two of the
    /// other slots.
    fn pitches(&self) -> (f64, f64) {
        let b = self.bend.clamp(0.0, 1.0);
        let side = FRAC_PI_2 + (TAU / self.count() - FRAC_PI_2) * b;
        let others = self.slots - self.sides();
        let other = if others == 0 {
            0.0
        } else {
            let sides = f64::from(u32::try_from(self.sides()).unwrap_or(4));
            ((TAU - sides * side) / f64::from(u32::try_from(others).unwrap_or(1))).max(0.0)
        };
        (side, other)
    }

    /// The curvature of every slot: none on the cube, one over the
    /// radius of the cylinder whose mantle is `slots` widths around.
    fn curvature(&self) -> f64 {
        self.bend.clamp(0.0, 1.0) * TAU / (self.count() * self.size[0])
    }

    /// How far the edges of the slots are from the axis: a side of a
    /// face's width bends between two of them.
    fn edge_reach(&self) -> f64 {
        let (side, _) = self.pitches();
        let k = self.curvature();
        let w = self.size[0];
        let chord = if k * w < FLAT {
            w
        } else {
            2.0 * (w * k / 2.0).sin() / k
        };
        chord / 2.0 / (side / 2.0).sin()
    }

    /// The place of slot `i` of the ring.
    fn arc(&self, i: usize) -> Arc {
        let n = self.slots.max(1);
        let i = i % n;
        let (side, other) = self.pitches();
        let k = self.curvature();
        let edge = self.edge_reach();
        let from_end = n - i;
        let (angle, pitch) = if i == 0 {
            (0.0, side)
        } else if from_end < self.sides() {
            (
                -f64::from(u32::try_from(from_end).unwrap_or(0)) * side,
                side,
            )
        } else {
            let k = f64::from(u32::try_from(i - 1).unwrap_or(0));
            (side / 2.0 + other / 2.0 + k * other, other)
        };
        let chord = 2.0 * edge * (pitch / 2.0).sin();
        let width = if k * chord < FLAT {
            chord
        } else {
            2.0 / k * (chord * k / 2.0).min(1.0).asin()
        };
        let sag = if k * width < FLAT {
            0.0
        } else {
            (1.0 - (width * k / 2.0).cos()) / k
        };
        Arc {
            angle,
            reach: edge * (pitch / 2.0).cos() + sag,
            width,
            curvature: k,
        }
    }

    /// The range of the angle along slot `i` at `turn` that shows to an
    /// eye at `eye`, from its middle; `None` when none of it does. The
    /// angle runs from -1/2 to 1/2 of its width times its curvature.
    fn seen(&self, i: usize, turn: f64, eye: [f64; 3]) -> Option<[f64; 2]> {
        let arc = self.arc(i);
        let half = arc.width * arc.curvature / 2.0;
        let (s, c) = (turn + arc.angle).sin_cos();
        let x = c * eye[0] - s * eye[2];
        let z = s * eye[0] + c * eye[2];
        let k = arc.curvature;
        let d = [x, z + arc.reach - 1.0 / k];
        let far = d[0].hypot(d[1]);
        if far * k <= 1.0 {
            return None;
        }
        let middle = d[0].atan2(-d[1]);
        let open = (1.0 / (far * k)).acos();
        let range = [(middle - open).max(-half), (middle + open).min(half)];
        (range[1] > range[0]).then_some(range)
    }
}

impl Geometry for Cylinder {
    fn name(&self) -> &'static str {
        "cylinder"
    }

    fn slots(&self) -> usize {
        self.slots
    }

    fn ring(&self) -> usize {
        self.slots
    }

    fn size_of(&self, _: usize) -> [f64; 2] {
        self.size
    }

    /// How far the middle of a side is from the axis.
    fn reach(&self) -> f64 {
        self.arc(0).reach
    }

    /// The angle between two neighbour sides.
    fn step(&self) -> f64 {
        self.pitches().0
    }

    fn turn_of(&self, i: usize) -> f64 {
        -self.arc(i).angle
    }

    /// The plane that touches slot `i` at its middle, squeezed across to
    /// the width of the slot: the node of the slot fills it from edge to
    /// edge, and its curve bends it back from there.
    fn slot(&self, i: usize, turn: f64) -> Matrix {
        let arc = self.arc(i);
        let [w, h] = self.size;
        let front = columns(
            [arc.width / w, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [-arc.width / 2.0, -h / 2.0, -arc.reach],
        );
        times(&yaw(turn + arc.angle), &front)
    }

    /// A slot shows while a part of it looks at the eye, and while it is
    /// wider than a pixel.
    fn faces_eye(&self, i: usize, turn: f64, eye: [f64; 3]) -> bool {
        let arc = self.arc(i);
        if arc.width < 1.0 {
            return false;
        }
        if arc.width * arc.curvature < FLAT {
            return self.facing(i, turn, eye) > 0.0;
        }
        self.seen(i, turn, eye).is_some()
    }

    fn curve(&self, i: usize, turn: f64, eye: [f64; 3], cols: u32) -> Option<Vec<[f64; 2]>> {
        let arc = self.arc(i);
        let k = arc.curvature;
        if arc.width * k < FLAT || arc.width < 1.0 {
            return None;
        }
        let half = arc.width * k / 2.0;
        let [lo, hi] = self.seen(i, turn, eye).unwrap_or([-half, half]);
        let w = self.size[0];
        let cols = cols.max(1);
        Some(
            (0..=cols)
                .map(|c| {
                    let t = f64::from(c) / f64::from(cols);
                    let a = (-half + 2.0 * half * t).clamp(lo, hi);
                    let x = a.sin() / k + arc.width / 2.0;
                    [x * w / arc.width, (1.0 - a.cos()) / k]
                })
                .collect(),
        )
    }
}

/// The slot of a ring at turn 0 that stands at the angle `a` about the y
/// axis: a plane of `size` at `reach` from the centre, which looks at
/// the centre's eye at a = 0.
fn ring_slot([w, h]: [f64; 2], reach: f64, a: f64) -> Matrix {
    let front = columns(
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        [0.0, 0.0, 1.0],
        [-w / 2.0, -h / 2.0, -reach],
    );
    times(&yaw(a), &front)
}

/// A matrix of the images of the x, y and z axis and of the origin.
fn columns(x: [f64; 3], y: [f64; 3], z: [f64; 3], t: [f64; 3]) -> Matrix {
    let mut m = [0.0; 16];
    for (c, column) in [x, y, z, t].into_iter().enumerate() {
        m[c * 4..c * 4 + 3].copy_from_slice(&column);
    }
    m[15] = 1.0;
    m
}

/// A turn about the y axis by `a`: the point (0, 0, -1) goes to
/// (-sin a, 0, -cos a).
fn yaw(a: f64) -> Matrix {
    let (s, c) = a.sin_cos();
    columns([c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c], [0.0; 3])
}

/// The product `a * b` of two column-major matrices.
fn times(a: &Matrix, b: &Matrix) -> Matrix {
    let mut m = [0.0; 16];
    for c in 0..4 {
        for r in 0..4 {
            m[c * 4 + r] = (0..4).map(|k| a[k * 4 + r] * b[c * 4 + k]).sum();
        }
    }
    m
}

/// An eased turn of a cube from one angle to another, the short way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turn {
    from: f64,
    by: f64,
    start: Instant,
    duration: Duration,
    /// Eased in too: a slide that starts at rest.
    slide: bool,
}

impl Turn {
    /// A turn from `from` to `to` that starts at `start`, the short way;
    /// a half turn always goes the negative way, so `by: 2` and `by: -2`
    /// turn alike.
    #[must_use]
    pub fn new(from: f64, to: f64, start: Instant, duration: Duration) -> Self {
        let by = (to - from + PI).rem_euclid(TAU) - PI;
        Self {
            from,
            by,
            start,
            duration,
            slide: false,
        }
    }

    /// A slow turn, as [`Turn::new`] but eased in and out, so that it
    /// starts and ends at rest (dm-16: panes slide, they do not whip).
    #[must_use]
    pub fn slide(from: f64, to: f64, start: Instant, duration: Duration) -> Self {
        Self {
            slide: true,
            ..Self::new(from, to, start, duration)
        }
    }

    /// The angle at `now`, eased out, or in and out for a slide.
    #[must_use]
    pub fn at(&self, now: Instant) -> f64 {
        let k = self.share(now);
        let eased = if !self.slide {
            1.0 - (1.0 - k).powi(3)
        } else if k < 0.5 {
            4.0 * k.powi(3)
        } else {
            1.0 - (2.0 - 2.0 * k).powi(3) / 2.0
        };
        self.from + self.by * eased
    }

    /// Whether the turn reached its end at `now`.
    #[must_use]
    pub fn done(&self, now: Instant) -> bool {
        self.share(now) >= 1.0
    }

    fn share(&self, now: Instant) -> f64 {
        let total = self.duration.as_secs_f64();
        if total <= 0.0 {
            return 1.0;
        }
        (now.saturating_duration_since(self.start).as_secs_f64() / total).min(1.0)
    }
}

#[cfg(test)]
mod tests {
    use std::f64::consts::FRAC_PI_2;

    use super::*;

    #[test]
    fn a_lifted_plane_leaves_its_face_toward_the_front() {
        let cube = Cube {
            size: [400.0, 300.0],
            caps: false,
        };
        assert_eq!(cube.lifted(0, 0.0, [0.0, 0.0], 0.0), cube.slot(0, 0.0));
        let plane = cube.lifted(0, 0.0, [10.0, 20.0], 50.0);
        let origin = [plane[12], plane[13], plane[14]];
        assert_eq!(origin, [-190.0, -130.0, -250.0], "nearer to the eye");
        let side = cube.lifted(1, 0.0, [0.0, 0.0], 50.0);
        let flat = cube.slot(1, 0.0);
        let moved = [side[12] - flat[12], side[14] - flat[14]];
        assert!((moved[0].abs() - 50.0).abs() < 1e-9 && moved[1].abs() < 1e-9);
    }

    const CUBE: Cube = Cube {
        size: [1280.0, 800.0],
        caps: false,
    };

    fn apply(m: &Matrix, [u, v, z]: [f64; 3]) -> [f64; 3] {
        [0, 1, 2].map(|r| m[r] * u + m[4 + r] * v + m[8 + r] * z + m[12 + r])
    }

    fn close(a: [f64; 3], b: [f64; 3]) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-6)
    }

    #[test]
    fn four_side_faces_ring_the_centre() {
        assert_eq!(CUBE.slots(), 4);
        assert_eq!(Cube { caps: true, ..CUBE }.slots(), 6);
        let d = 640.0;
        let centres = [[0.0, 0.0, -d], [-d, 0.0, 0.0], [0.0, 0.0, d], [d, 0.0, 0.0]];
        for (i, want) in centres.into_iter().enumerate() {
            let got = apply(&CUBE.slot(i, 0.0), [640.0, 400.0, 0.0]);
            assert!(close(got, want), "face {i}: {got:?}");
        }
        let front = CUBE.slot(0, 0.0);
        assert!(close(apply(&front, [0.0, 0.0, 0.0]), [-640.0, -400.0, -d]));
        assert!(close(
            apply(&front, [1280.0, 800.0, 0.0]),
            [640.0, 400.0, -d]
        ));
    }

    #[test]
    fn a_turn_of_a_face_brings_it_to_the_front() {
        for i in 0..4 {
            let at = CUBE.slot(i, CUBE.turn_of(i));
            let front = CUBE.slot(0, 0.0);
            for p in [[0.0, 0.0, 0.0], [1280.0, 800.0, 0.0], [300.0, 100.0, 0.0]] {
                assert!(close(apply(&at, p), apply(&front, p)), "face {i}");
            }
        }
    }

    #[test]
    fn faces_that_look_away_do_not_face_the_eye() {
        let eye = [0.0, 0.0, -3000.0];
        let shown = |turn: f64| -> Vec<usize> {
            (0..4).filter(|&i| CUBE.faces_eye(i, turn, eye)).collect()
        };
        assert_eq!(shown(0.0), vec![0]);
        assert_eq!(shown(CUBE.turn_of(1)), vec![1]);
        assert_eq!(shown(-FRAC_PI_2 / 3.0).len(), 2);
        let caps = Cube { caps: true, ..CUBE };
        assert_eq!(caps.size_of(TOP), [1280.0, 1280.0]);
        assert!(caps.faces_eye(TOP, 0.0, [0.0, -3000.0, -3000.0]));
        assert!(!caps.faces_eye(BOTTOM, 0.0, [0.0, -3000.0, -3000.0]));
        assert!(caps.faces_eye(BOTTOM, 0.0, [0.0, 3000.0, -3000.0]));
    }

    fn close2(a: [f64; 2], b: [f64; 2]) -> bool {
        (a[0] - b[0]).abs() < 1e-9 && (a[1] - b[1]).abs() < 1e-9
    }

    /// An eye far out in front of the middle of slot `i` of `cylinder`,
    /// which sees the whole slot.
    fn far_eye(cylinder: &Cylinder, i: usize) -> [f64; 3] {
        let a = -cylinder.turn_of(i);
        [-a.sin() * 1e7, 0.0, -a.cos() * 1e7]
    }

    /// The left and the right edge of slot `i` at half height, in the
    /// space of the cylinder.
    fn edges(cylinder: &Cylinder, i: usize) -> [[f64; 3]; 2] {
        let m = cylinder.slot(i, 0.0);
        let [w, h] = cylinder.size;
        match cylinder.curve(i, 0.0, far_eye(cylinder, i), 16) {
            Some(curve) => {
                let [x0, z0] = curve[0];
                let [x1, z1] = curve[16];
                [apply(&m, [x0, h / 2.0, z0]), apply(&m, [x1, h / 2.0, z1])]
            }
            None => [apply(&m, [0.0, h / 2.0, 0.0]), apply(&m, [w, h / 2.0, 0.0])],
        }
    }

    /// Each edge of a slot of `cylinder` that is wider than a pixel meets
    /// an edge of another slot: the ring is closed.
    fn ring_is_closed(cylinder: &Cylinder) {
        let all: Vec<[[f64; 3]; 2]> = (0..cylinder.slots).map(|i| edges(cylinder, i)).collect();
        for (i, [_, right]) in all.iter().enumerate() {
            let gap = (all.iter().enumerate())
                .filter(|(j, _)| *j != i)
                .map(|(_, [left, _])| {
                    (0..3)
                        .map(|k| (left[k] - right[k]).powi(2))
                        .sum::<f64>()
                        .sqrt()
                })
                .fold(f64::MAX, f64::min);
            assert!(
                gap < 1e-6,
                "bend {}: a gap of {gap} after slot {i}",
                cylinder.bend
            );
        }
    }

    #[test]
    fn the_slots_of_a_cylinder_lie_on_one_round_mantle_with_no_gap() {
        let cylinder = Cylinder::round([1280.0, 800.0], 8);
        assert_eq!((cylinder.slots(), cylinder.ring()), (8, 8));
        let radius = 8.0 * 1280.0 / TAU;
        assert!((cylinder.reach() - radius).abs() < 1e-6);
        assert!((cylinder.step() - TAU / 8.0).abs() < 1e-12);
        for i in 0..8 {
            let m = cylinder.slot(i, 0.0);
            let curve = cylinder
                .curve(i, 0.0, far_eye(&cylinder, i), 16)
                .expect("a bent slot");
            assert_eq!(curve.len(), 17);
            for [x, z] in curve {
                let p = apply(&m, [x, 400.0, z]);
                let far = p[0].hypot(p[2]);
                assert!(
                    (far - radius).abs() < 1e-6,
                    "slot {i}: a point at {far}, not {radius}"
                );
            }
        }
        ring_is_closed(&cylinder);
        let front = apply(&cylinder.slot(0, 0.0), [640.0, 400.0, 0.0]);
        assert!(close(front, [0.0, 0.0, -radius]), "slot 0 looks at the eye");
    }

    #[test]
    fn a_cylinder_of_no_bend_is_the_cube_and_its_ring_stays_closed_as_it_bends() {
        let size = [1280.0, 800.0];
        let cube = Cube { size, caps: false };
        let flat = Cylinder {
            size,
            slots: 8,
            bend: 0.0,
        };
        for (slot, side) in [(0, 0), (7, 3), (6, 2), (5, 1)] {
            let (a, b) = (flat.slot(slot, 0.3), cube.slot(side, 0.3));
            assert!(
                (0..16).all(|k| (a[k] - b[k]).abs() < 1e-9),
                "slot {slot} is side {side}"
            );
            assert!(
                flat.curve(slot, 0.3, [0.0, 0.0, -5000.0], 8).is_none(),
                "flat"
            );
        }
        let eye = [0.0, 0.0, -5000.0];
        assert!(
            (1..5).all(|i| !flat.faces_eye(i, 0.0, eye)),
            "the slots between the sides have no width"
        );
        assert!((flat.reach() - 640.0).abs() < 1e-9);
        for bend in [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 1.0] {
            for slots in [5, 8, 12] {
                ring_is_closed(&Cylinder { size, slots, bend });
            }
        }
    }

    /// Slot 2 stands at 90 degrees: the eye sees its front part only.
    #[test]
    fn the_part_of_a_slot_that_looks_away_folds_onto_the_edge_it_sees() {
        let cylinder = Cylinder::round([1280.0, 800.0], 8);
        let eye = [0.0, 0.0, -cylinder.reach() - 6000.0];
        let curve = cylinder.curve(2, 0.0, eye, 16).unwrap();
        let m = cylinder.slot(2, 0.0);
        let seen = |[x, z]: [f64; 2]| {
            let p = apply(&m, [x, 400.0, z]);
            let (n, way) = ([p[0], p[2]], [eye[0] - p[0], eye[2] - p[2]]);
            (way[0] * n[0] + way[1] * n[1]) / n[0].hypot(n[1]) / way[0].hypot(way[1])
        };
        let all: Vec<f64> = curve.iter().map(|c| seen(*c)).collect();
        assert!(
            all.iter().all(|v| *v > -1e-9),
            "no point looks away: {all:?}"
        );
        assert!(all.iter().any(|v| *v > 0.01), "a part looks at the eye");
        assert!(
            close2(curve[0], curve[1]) || close2(curve[15], curve[16]),
            "the back part folds onto one edge"
        );
        assert!(cylinder.faces_eye(2, 0.0, eye));
        assert!(!cylinder.faces_eye(4, 0.0, eye), "the back slot");
    }

    #[test]
    fn a_turn_of_a_slot_brings_it_to_the_front_and_the_back_looks_away() {
        let cylinder = Cylinder::round([1280.0, 800.0], 6);
        let front = cylinder.slot(0, 0.0);
        for i in 0..6 {
            let at = cylinder.slot(i, cylinder.turn_of(i));
            for p in [[0.0, 0.0, 0.0], [1280.0, 800.0, 0.0]] {
                assert!(close(apply(&at, p), apply(&front, p)), "slot {i}");
            }
        }
        let eye = [0.0, 0.0, -cylinder.reach() - 3000.0];
        let shown: Vec<usize> = (0..6)
            .filter(|&i| cylinder.faces_eye(i, 0.0, eye))
            .collect();
        assert_eq!(shown, vec![0, 1, 5], "the front and its neighbours");
        assert!((cylinder.facing(0, 0.0, eye) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn a_turn_goes_the_short_way_and_eases_out() {
        let start = Instant::now();
        let turn = Turn::new(0.1, TAU - 0.1, start, Duration::from_millis(400));
        assert!((turn.at(start) - 0.1).abs() < 1e-9);
        let end = turn.at(start + Duration::from_millis(400));
        assert!((end - (-0.1)).abs() < 1e-9, "{end}");
        let half = turn.at(start + Duration::from_millis(200));
        assert!(half < 0.0 && half > -0.1, "eased past the middle: {half}");
        assert!(!turn.done(start + Duration::from_millis(100)));
        assert!(turn.done(start + Duration::from_millis(400)));
        let slide = Turn::slide(0.0, 1.0, start, Duration::from_millis(2000));
        let first = slide.at(start + Duration::from_millis(100));
        assert!(
            first > 0.0 && first < 0.01,
            "a slide starts at rest: {first}"
        );
        assert!((slide.at(start + Duration::from_millis(1000)) - 0.5).abs() < 1e-9);
        assert!((slide.at(start + Duration::from_millis(2000)) - 1.0).abs() < 1e-9);
    }
}
