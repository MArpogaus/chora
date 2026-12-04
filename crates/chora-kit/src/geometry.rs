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
    f64::consts::{PI, TAU},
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
        #[allow(clippy::cast_precision_loss, reason = "a few slots")]
        let ring = self.ring().max(1) as f64;
        TAU / ring
    }

    /// The turn that brings slot `i` of the ring to the front.
    fn turn_of(&self, i: usize) -> f64 {
        #[allow(clippy::cast_precision_loss, reason = "a slot index")]
        let i = i as f64;
        -i * self.step()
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

/// A cylinder of `slots` flat slots of `size` around the y axis (D76):
/// the ring of a cube with more sides, [`GAP`] of a slot apart at their
/// edges, so that the eye sees a ring of panes. Slot 0 looks at the eye
/// at turn 0, and a turn goes round all the slots.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cylinder {
    /// The width and height of a slot.
    pub size: [f64; 2],
    /// The number of slots, 3 or more.
    pub slots: usize,
}

/// The gap between two neighbour slots of a cylinder, in widths of a slot.
pub const GAP: f64 = 0.04;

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

    /// The apothem of the polygon whose sides are the slots and the gaps.
    fn reach(&self) -> f64 {
        self.size[0] * (1.0 + GAP) / 2.0 / (self.step() / 2.0).tan()
    }

    fn slot(&self, i: usize, turn: f64) -> Matrix {
        let a = -self.turn_of(i % self.slots.max(1));
        times(&yaw(turn), &ring_slot(self.size, self.reach(), a))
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
        }
    }

    /// The angle at `now`, eased out.
    #[must_use]
    pub fn at(&self, now: Instant) -> f64 {
        let k = self.share(now);
        self.from + self.by * (1.0 - (1.0 - k).powi(3))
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

    #[test]
    fn the_slots_of_a_cylinder_ring_the_centre_a_gap_apart() {
        let cylinder = Cylinder {
            size: [1280.0, 800.0],
            slots: 8,
        };
        assert_eq!((cylinder.slots(), cylinder.ring()), (8, 8));
        let reach = cylinder.reach();
        let step = TAU / 8.0;
        assert!((cylinder.step() - step).abs() < 1e-12);
        for i in 0..8 {
            let m = cylinder.slot(i, 0.0);
            let centre = apply(&m, [640.0, 400.0, 0.0]);
            let far = centre[0].hypot(centre[2]);
            assert!((far - reach).abs() < 1e-6, "slot {i} at {far}, not {reach}");
            assert!(centre[1].abs() < 1e-9);
            let next = apply(&cylinder.slot((i + 1) % 8, 0.0), [1280.0, 400.0, 0.0]);
            let edge = apply(&m, [0.0, 400.0, 0.0]);
            let gap = (0..3)
                .map(|k| (next[k] - edge[k]).powi(2))
                .sum::<f64>()
                .sqrt();
            let want = GAP * 1280.0 * (step / 2.0).cos();
            assert!((gap - want).abs() < 1e-6, "gap {gap} after slot {i}");
        }
        let front = apply(&cylinder.slot(0, 0.0), [640.0, 400.0, 0.0]);
        assert!(close(front, [0.0, 0.0, -reach]), "slot 0 looks at the eye");
    }

    #[test]
    fn a_turn_of_a_slot_brings_it_to_the_front_and_the_back_looks_away() {
        let cylinder = Cylinder {
            size: [1280.0, 800.0],
            slots: 6,
        };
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
    }
}
