//! Another geometry for the faces of the cube (D76, beat 7 of the
//! playbook): `geometry.spawn` lays the faces of the open cube on the
//! slots of a cylinder, with the space behind it blurred, and
//! `geometry.despawn` gives them back to the cube. The faces, their
//! window manager and their windows stay; the turn keys, `cube.turn` and
//! the drag go round the slots as they go round the faces of the cube.
//! The slots beyond the faces show the plain fill until a pane comes on
//! them (beat 8). The front slot stays where the front face was: the
//! centre moves back by the difference of their reach.

use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use chora_kit::geometry::{Cube, Cylinder, Geometry, Turn};
use chora_scene::{Backdrop, InputMode, Mesh, NodeKind, OutputTexture, Uniform};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{CUBE, Host, Matrix, fill_id, mirrored, slots};
use crate::{ClientError, Command, Construct, PropsUpdate, RpcError, Transform, create, update};

/// How long the cube takes to bend into a cylinder (dm-13), and to come
/// back.
pub(crate) const MORPH: Duration = Duration::from_millis(1600);
const MORPH_BACK: Duration = Duration::from_millis(2000);
/// How long the panes of a spawn take to fade in.
const FADE: Duration = Duration::from_millis(700);
/// How long the backdrop and the wallpaper of a spawn take to fade in:
/// they never show in one frame (dj1-16).
const BACKDROP_FADE: Duration = Duration::from_millis(500);
/// The bend under which the free slots of a cylinder are fading out, as
/// they fade in over it on the way out (dj1-20).
const SLOTS_CLEAR: f64 = 0.45;
/// The columns of the grid of a bent slot: a slot of a cylinder of 8
/// bends by 45 degrees, under 2 degrees a column.
const COLS: u32 = 24;
/// The wallpaper behind the blur of a cylinder (dm-14): the desktop of
/// the first face, as wide as the backdrop, a little farther.
pub(crate) const AMBIENT: &str = "construct-cube-ambient";
/// How much of the wallpaper shows through the dark of the space.
const AMBIENT_OPACITY: f64 = 0.7;
/// The node of the wallpaper is this much smaller than a face: its blur
/// takes few taps, and the scene stretches it smoothly.
const AMBIENT_SHRINK: f64 = 8.0;
/// The reach of the blur of the wallpaper, in widths of the face.
const AMBIENT_SPREAD: f64 = 0.05;

/// An eased change of the bend of the faces, or of the fade of the panes,
/// from one value to another.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Morph {
    from: f64,
    to: f64,
    start: Instant,
    duration: Duration,
}

impl Morph {
    fn new(from: f64, to: f64, start: Instant, duration: Duration) -> Self {
        Self {
            from,
            to,
            start,
            duration,
        }
    }

    /// The value at `now`, eased in and out: it starts and ends at rest,
    /// so that no frame jumps.
    pub(crate) fn at(&self, now: Instant) -> f64 {
        let k = self.share(now);
        let eased = if k < 0.5 {
            4.0 * k.powi(3)
        } else {
            1.0 - (2.0 - 2.0 * k).powi(3) / 2.0
        };
        self.from + (self.to - self.from) * eased
    }

    pub(crate) fn done(&self, now: Instant) -> bool {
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

/// The backdrop node behind a cylinder.
pub(crate) const BLUR: &str = "construct-cube-blur";
/// The blur of the space behind a cylinder, in logical pixels, by default.
const BLUR_PX: f64 = 24.0;
/// The width of the node of the backdrop; its transform scales it to
/// cover the view, so that its cost for the watchdog stays that of one
/// 256x256 square.
const BLUR_NODE: f64 = 256.0;
/// How much wider than the view the backdrop is, for the shift and the
/// lean of a cylinder that stands back.
const BLUR_MARGIN: f64 = 1.25;
/// The tint of the backdrop over the blurred space.
const BLUR_TINT: [f64; 4] = [0.0, 0.0, 0.0, 0.15];
/// The most slots of a cylinder.
pub(crate) const MOST_SLOTS: usize = 12;

/// The shapes of `geometry.spawn`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Shape {
    Cube,
    Cylinder,
}

/// Parameters of `geometry.spawn`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Spawn {
    pub(crate) shape: Shape,
    #[serde(default)]
    pub(crate) slots: Option<usize>,
    #[serde(default)]
    pub(crate) blur: Option<f64>,
    #[serde(default)]
    pub(crate) panes: Option<String>,
}

impl Spawn {
    /// The spawn of a cylinder of the default slots and blur.
    pub(crate) fn cylinder() -> Self {
        Self {
            shape: Shape::Cylinder,
            slots: None,
            blur: None,
            panes: None,
        }
    }

    /// The spawn of the cube: `geometry.despawn`.
    pub(crate) fn cube() -> Self {
        Self {
            shape: Shape::Cube,
            slots: None,
            blur: None,
            panes: None,
        }
    }
}

fn refuse(message: String) -> ClientError {
    ClientError::Rpc(RpcError::new(RpcError::REJECTED, message))
}

impl Construct {
    /// `geometry.spawn`: the faces of the open cube go onto `shape`,
    /// which rests on the face at the front, or on slot 0 when that face
    /// has no slot; a running turn ends. A cylinder has `slots`, 8 by
    /// default and at least one per face, and the space behind it blurs
    /// by `blur` logical pixels, 24 by default, 0 for none. Answers the
    /// shape and its slots.
    pub(crate) fn spawn_geometry(&mut self, spawn: &Spawn) -> Result<Value, ClientError> {
        let Some(host) = &self.cube else {
            return Err(crate::modes::no_cube());
        };
        let faces = host.outputs.len();
        let size = host.size_of(0);
        let bend = host.bend;
        if spawn.shape == Shape::Cube && bend > 0.0 {
            return self.unbend();
        }
        let (shape, slots, blur): (Box<dyn Geometry>, usize, Option<f64>) = match spawn.shape {
            Shape::Cube => (Box::new(Cube { size, caps: false }), faces, None),
            Shape::Cylinder => {
                let slots = spawn.slots.unwrap_or(8);
                if !(3..=MOST_SLOTS).contains(&slots) || slots < faces {
                    return Err(refuse(format!(
                        "slots: {slots} is not {} to {MOST_SLOTS}",
                        faces.max(3)
                    )));
                }
                let blur = spawn.blur.unwrap_or(BLUR_PX);
                if !(blur == 0.0 || (2.0..=128.0).contains(&blur)) {
                    return Err(refuse(format!("blur: {blur} is not 0 or 2 to 128")));
                }
                let shape = Box::new(Cylinder { size, slots, bend });
                (shape, slots, (blur > 0.0).then_some(blur))
            }
        };
        let name = shape.name();
        let panes = match (&spawn.panes, spawn.shape) {
            (Some(path), Shape::Cylinder) => slots::read(path).map_err(refuse)?,
            (Some(_), Shape::Cube) => return Err(refuse("panes: a cube has no free slots".into())),
            (None, _) => Vec::new(),
        };
        let fade_in = !panes.is_empty();
        let commands = self.reshape(shape, slots, (blur, panes));
        if let Some(host) = self.cube.as_mut() {
            let now = chora_kit::clock::now();
            if spawn.shape == Shape::Cylinder && bend < 1.0 {
                host.morph = Some(Morph::new(bend, 1.0, now, MORPH));
            }
            host.fade = fade_in.then(|| Morph::new(0.0, 1.0, now, FADE));
        }
        self.rt.conn.apply(commands)?;
        self.tell_cube();
        self.draw_modes()?;
        self.frame()?;
        let shown = self.cube.as_ref().map_or(0, |c| c.paned().count());
        Ok(json!({"shape": name, "slots": slots, "panes": shown}))
    }

    /// Puts the faces of the cube onto `shape` of `slots`, with a backdrop
    /// of `blur`: the commands that remove the fills of the slots and the
    /// backdrop of before, and create those of now.
    fn reshape(
        &mut self,
        shape: Box<dyn Geometry>,
        slots: usize,
        (blur, panes): (Option<f64>, Vec<slots::SlotPane>),
    ) -> Vec<Command> {
        let [r, g, b, _] = self.styled().glass.strong;
        let gone = self.slot_pane_ids();
        let Some(host) = self.cube.as_mut() else {
            return Vec::new();
        };
        let faces = host.outputs.len();
        let mut commands: Vec<Command> = (faces..host.slots)
            .map(fill_id)
            .chain(gone)
            .chain(host.blur.map(|_| BLUR.to_owned()))
            .chain(host.blur.map(|_| AMBIENT.to_owned()))
            .map(|id| Command::Remove { id, to: None })
            .collect();
        if host.front >= slots {
            host.front = 0;
        }
        let deeper = shape.reach() - host.shape.reach();
        let (sin, cos) = host.yaw.sin_cos();
        host.at = [host.at[0] + sin * deeper, host.at[1] + cos * deeper];
        (host.turn, host.live, host.press, host.queued) = (None, None, None, false);
        (host.morph, host.fade, host.after_morph) = (None, None, None);
        host.backdrop = blur.map(|_| Morph::new(0.0, 1.0, chora_kit::clock::now(), BACKDROP_FADE));
        host.shape = shape;
        host.angle = host.rest_angle(host.front);
        host.slots = slots;
        host.blur = blur;
        host.panes = panes;
        commands.extend((faces..slots).map(|i| {
            create(
                &fill_id(i),
                NodeKind::Rect,
                CUBE,
                PropsUpdate {
                    size: Some(host.size_of(i)),
                    color: Some([r, g, b, 1.0]),
                    visible: Some(false),
                    input: Some(InputMode::Accept),
                    ..PropsUpdate::default()
                },
            )
        }));
        commands.extend(self.slot_pane_nodes());
        let source = self.ambient_shader.clone();
        let backdrop = (self.cube.as_ref())
            .zip(blur)
            .map(|(host, blur)| [host.ambient_node(source), host.blur_node(blur)]);
        commands.extend(backdrop.into_iter().flatten());
        commands
    }

    /// One frame of the morph of the faces and of the fade of the panes;
    /// gives the faces back to the cube when they bent back. Answers
    /// whether the morph ended in this frame.
    pub(crate) fn step_morph(&mut self, now: Instant) -> Result<bool, ClientError> {
        let Some(host) = self.cube.as_mut() else {
            return Ok(false);
        };
        if host.fade.is_some_and(|f| f.done(now)) {
            host.fade = None;
        }
        let Some(morph) = host.morph else {
            return Ok(false);
        };
        host.bend_to(morph.at(now));
        if !morph.done(now) {
            return Ok(false);
        }
        host.morph = None;
        let waiting = host.after_morph.take();
        if host.bend <= 0.0 {
            let size = host.size_of(0);
            let faces = host.outputs.len();
            let commands = self.reshape(
                Box::new(Cube { size, caps: false }),
                faces,
                (None, Vec::new()),
            );
            self.rt.conn.apply(commands)?;
            self.tell_cube();
        }
        self.make_rooms(true)?;
        if let Some(by) = waiting {
            self.turn_cube(by, None, true)?;
        }
        Ok(true)
    }

    /// `geometry.despawn` of a bent geometry: the faces bend back into
    /// the cube, and a pane at the front turns back to the first face on
    /// the way; the cube takes them when the morph ends.
    fn unbend(&mut self) -> Result<Value, ClientError> {
        let Some(host) = self.cube.as_mut() else {
            return Err(crate::modes::no_cube());
        };
        let now = chora_kit::clock::now();
        (host.live, host.press, host.queued) = (None, None, false);
        if host.front >= host.outputs.len() {
            host.front = 0;
            host.turn = Some(Turn::slide(host.angle, 0.0, now, MORPH_BACK));
        }
        host.morph = Some(Morph::new(host.bend, 0.0, now, MORPH_BACK));
        let faces = host.outputs.len();
        self.tell_cube();
        self.draw_modes()?;
        self.frame()?;
        Ok(json!({"shape": "cube", "slots": faces, "panes": 0}))
    }
}

impl Host {
    /// Bends the faces to `bend`, 0 the cube and 1 the cylinder of the
    /// slots: the front slot stays where it is, and the front face at the
    /// front while no turn runs.
    pub(crate) fn bend_to(&mut self, bend: f64) {
        let bend = bend.clamp(0.0, 1.0);
        let shape = Cylinder {
            size: self.size_of(0),
            slots: self.slots,
            bend,
        };
        let deeper = shape.reach() - self.shape.reach();
        let (sin, cos) = self.yaw.sin_cos();
        self.at = [self.at[0] + sin * deeper, self.at[1] + cos * deeper];
        self.shape = Box::new(shape);
        self.bend = bend;
        if self.turn.is_none() {
            self.angle = self.rest_angle(self.front);
        }
    }

    /// The mesh of the node of slot `i` for an eye at `eye`, its points
    /// over `scale` (the scale of a mirror image): the bend of the slot,
    /// a mesh without points to take a bend away once the slots are
    /// flat again, or `None` when nothing changes.
    pub(crate) fn mesh_of(&self, i: usize, eye: [f64; 3], scale: f64) -> Option<Mesh> {
        let ring = self.shape.ring();
        let curve = self
            .shape
            .curve(mirrored(i, ring), -self.drawn_angle(), eye, COLS);
        let Some(curve) = curve else {
            return self.curved.then(|| Mesh {
                cols: 1,
                rows: 1,
                points: Vec::new(),
                depth: Vec::new(),
            });
        };
        let h = self.size_of(i)[1] / scale;
        let points = [0.0, h]
            .iter()
            .flat_map(|y| curve.iter().map(move |[x, _]| [x / scale, *y]))
            .collect();
        let depth = (0..2).flat_map(|_| curve.iter().map(|[_, z]| *z)).collect();
        Some(Mesh {
            cols: COLS,
            rows: 1,
            points,
            depth,
        })
    }

    /// The node of the wallpaper behind the blur: the first face, drawn
    /// again as wide as the backdrop.
    fn ambient_node(&self, shader: String) -> Command {
        let win = Uniform::Output(OutputTexture {
            output: self.outputs.first().cloned().unwrap_or_default(),
        });
        let size = self.size_of(0).map(|s| (s / AMBIENT_SHRINK).ceil());
        create(
            AMBIENT,
            NodeKind::Shader,
            CUBE,
            PropsUpdate {
                size: Some(size),
                mesh: Some(Mesh::flat(1, 1, size)),
                shader: Some(shader),
                uniforms: Some(BTreeMap::from([
                    ("win".into(), win),
                    ("spread".into(), Uniform::Float(AMBIENT_SPREAD)),
                ])),
                opacity: Some(0.0),
                input: Some(InputMode::Pass),
                ..PropsUpdate::default()
            },
        )
    }

    /// The place of the wallpaper: the place of the backdrop, a little
    /// farther, its node scaled to the width of the backdrop.
    fn ambient_place(&self) -> Matrix {
        let mut m = self.blur_place();
        let k = m[0] * BLUR_NODE / (self.width() / AMBIENT_SHRINK).ceil();
        m[0] = k;
        m[5] = k;
        m[14] += 0.05 * self.width();
        m
    }

    /// The backdrop node of a blur: a flat mesh of one cell, which the core
    /// draws whole, never in pieces with a seam between them.
    fn blur_node(&self, blur: f64) -> Command {
        let size = self.size_of(0);
        let node = [BLUR_NODE, BLUR_NODE * size[1] / size[0]];
        create(
            BLUR,
            NodeKind::Rect,
            CUBE,
            PropsUpdate {
                size: Some(node),
                mesh: Some(Mesh::flat(1, 1, node)),
                color: Some(BLUR_TINT),
                opacity: Some(0.0),
                backdrop: Some(Some(Backdrop {
                    blur,
                    saturation: 1.0,
                })),
                input: Some(InputMode::Pass),
                ..PropsUpdate::default()
            },
        )
    }

    /// How much of the backdrop shows now: it fades in after a spawn.
    pub(crate) fn backdrop_fade(&self) -> f64 {
        self.backdrop
            .map_or(1.0, |fade| fade.at(chora_kit::clock::now()))
    }

    /// How much of the free slots shows: whole while the cylinder is
    /// round, clear before it is a cube, so that the cube never takes
    /// slots that show (dj1-20).
    pub(crate) fn slots_clear(&self) -> f64 {
        let k = (self.bend / SLOTS_CLEAR).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    }

    /// Whether the faces lie on the cube, not on another geometry.
    pub(crate) fn is_cube(&self) -> bool {
        self.shape.name() == "cube"
    }

    /// The updates of the slots without a face and of the backdrop, for
    /// an eye at `eye` in the space of the cube: each slot in its place,
    /// shown while it looks at the eye.
    pub(super) fn slot_updates(&self, eye: [f64; 3]) -> Vec<Command> {
        let angle = self.drawn_angle();
        let slot = |i: usize| {
            update(
                &fill_id(i),
                PropsUpdate {
                    transform: Some(Transform::from_matrix(self.face_at(i, angle))),
                    visible: Some(self.faces_eye_at(i, angle, eye)),
                    mesh: self.mesh_of(i, eye, 1.0),
                    opacity: Some(self.slots_clear()),
                    ..PropsUpdate::default()
                },
            )
        };
        let backdrop = self.backdrop_fade();
        let blur = self.blur.map(|_| {
            [
                update(
                    AMBIENT,
                    PropsUpdate {
                        transform: Some(Transform::from_matrix(self.ambient_place())),
                        opacity: Some(AMBIENT_OPACITY * self.bend * backdrop),
                        ..PropsUpdate::default()
                    },
                ),
                update(
                    BLUR,
                    PropsUpdate {
                        transform: Some(Transform::from_matrix(self.blur_place())),
                        opacity: Some(self.bend * backdrop),
                        ..PropsUpdate::default()
                    },
                ),
            ]
        });
        (self.outputs.len()..self.slots)
            .flat_map(|i| [Some(slot(i)), self.pane_update(i, eye)])
            .flatten()
            .chain(blur.into_iter().flatten())
            .collect()
    }

    /// The place of the backdrop in the space of the cube: a plane that
    /// faces the eye behind the farthest slot, a tenth of a slot farther,
    /// as wide as the view there with a margin, centred across the view.
    pub(crate) fn blur_place(&self) -> Matrix {
        let back = self.shape.reach() / (self.step() / 2.0).cos() + 0.1 * self.width();
        let eye = self.seen_from;
        let depth = (back - eye[2]).max(1.0);
        let focal = self.far / super::STAND;
        let k = BLUR_MARGIN * self.width() * depth / focal / BLUR_NODE;
        let [w, h] = [
            BLUR_NODE * k,
            BLUR_NODE * k * self.size_of(0)[1] / self.width(),
        ];
        [
            k,
            0.0,
            0.0,
            0.0,
            0.0,
            k,
            0.0,
            0.0,
            0.0,
            0.0,
            1.0,
            0.0,
            eye[0] - w / 2.0,
            -h / 2.0,
            back,
            1.0,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Pose, space};

    fn cylinder(stand: f64) -> Host {
        let mut host = super::super::tests::host_of(4);
        host.shape = Box::new(Cylinder::round(host.size_of(0), 8));
        host.slots = 8;
        host.bend = 1.0;
        host.blur = Some(BLUR_PX);
        host.stand = stand;
        host
    }

    fn spawn(shape: Shape, slots: Option<usize>) -> Spawn {
        Spawn {
            shape,
            slots,
            blur: None,
            panes: None,
        }
    }

    fn facts(dir: &chora_kit::testing::TempDir, name: &str, text: &str) -> String {
        let path = dir.path().join(format!("{name}.yaml"));
        std::fs::write(&path, text).unwrap();
        path.to_string_lossy().into_owned()
    }

    /// dm-13: the faces do not jump onto the cylinder in one frame; they
    /// start where they stood on the cube, and a morph runs.
    #[test]
    fn a_spawned_cylinder_grows_out_of_the_cube_without_a_jump() {
        let (mut construct, _core, _lines) = super::super::tests_construct::open_two("morph");
        let host = construct.cube.as_ref().unwrap();
        let before: Vec<Matrix> = (0..2).map(|i| host.world(i)).collect();
        construct
            .spawn_geometry(&spawn(Shape::Cylinder, Some(8)))
            .unwrap();
        let host = construct.cube.as_ref().unwrap();
        for (i, was) in before.iter().enumerate() {
            let now = host.world(i);
            let off = (0..16).map(|k| (now[k] - was[k]).abs()).fold(0.0, f64::max);
            assert!(
                off < 1e-6,
                "face {i} starts where it stood on the cube: {off}"
            );
        }
        assert!(construct.cube_turns(), "the morph runs");
        let frames = morph_frames(&mut construct, before);
        assert!(frames >= 72, "{frames} frames: under 1.2 s");
        let host = construct.cube.as_ref().unwrap();
        assert!(
            (host.bend - 1.0).abs() < 1e-12,
            "a round cylinder at the end"
        );
        let eye = host.seen_from;
        let bent = host.mesh_of(0, eye, 1.0);
        assert!(
            bent.is_some_and(|m| m.depth.iter().any(|z| *z > 1.0)),
            "the front face bends"
        );
        construct.close_cube().unwrap();
    }

    /// Steps the morph of `construct` at 60 frames a second to its end:
    /// no face moves by more than a tenth of a face in a frame. Answers
    /// the frames.
    fn morph_frames(construct: &mut Construct, mut last: Vec<Matrix>) -> u64 {
        let start = construct.cube.as_ref().unwrap().morph.unwrap().start;
        let mut frames = 0;
        while construct.cube.as_ref().unwrap().morph.is_some() {
            frames += 1;
            let now = start + Duration::from_micros(16_667 * frames);
            construct.step_morph(now).unwrap();
            let host = construct.cube.as_ref().unwrap();
            for (i, was) in last.iter_mut().enumerate() {
                let now = host.world(i);
                let moved = (12..15)
                    .map(|k| (now[k] - was[k]).abs())
                    .fold(0.0, f64::max);
                assert!(moved < 128.0, "frame {frames}: face {i} jumps by {moved}");
                *was = now;
            }
            assert!(frames < 600, "the morph ends");
        }
        frames
    }

    /// The end of the running morph of `construct`.
    fn morphed(construct: &mut Construct) {
        let start = construct
            .cube
            .as_ref()
            .and_then(|h| h.morph)
            .map(|m| m.start);
        if let Some(start) = start {
            construct
                .step_morph(start + Duration::from_secs(5))
                .unwrap();
        }
    }

    #[test]
    fn panes_of_a_file_lie_on_the_slots_after_the_faces() {
        let (mut construct, _core, _lines) = super::super::tests_construct::open_two("panes");
        let dir = chora_kit::testing::TempDir::new("chora-construct-facts");
        let file = facts(
            &dir,
            "two",
            "- {title: One, text: First}\n- {title: Two}\n- {title: Three}\n",
        );
        let mut with = spawn(Shape::Cylinder, Some(3));
        with.panes = Some(file.clone());
        let answer = construct.spawn_geometry(&with).unwrap();
        assert_eq!(answer, json!({"shape": "cylinder", "slots": 3, "panes": 1}));
        let host = construct.cube.as_ref().unwrap();
        assert_eq!(
            host.slot_title(2),
            Some("One"),
            "the first pane is on slot 2"
        );
        assert_eq!(host.slot_title(1), None, "a face has no pane");
        assert_eq!(construct.slot_pane_ids(), ["construct-cube-pane-2"]);
        let again = construct
            .spawn_geometry(&spawn(Shape::Cylinder, Some(3)))
            .unwrap();
        assert_eq!(again["panes"], 0, "a spawn without panes takes them away");
        let mut cube = Spawn::cube();
        cube.panes = Some(file);
        assert!(
            construct.spawn_geometry(&cube).is_err(),
            "a cube has no free slots"
        );
        construct.close_cube().unwrap();
    }

    #[test]
    fn a_file_of_panes_that_is_missing_or_wrong_is_refused() {
        let (mut construct, _core, _lines) = super::super::tests_construct::open_two("refuse");
        let dir = chora_kit::testing::TempDir::new("chora-construct-facts");
        for path in [
            "/nonexistent/facts.yaml".to_owned(),
            facts(&dir, "bad", "title: One\n"),
        ] {
            let mut with = spawn(Shape::Cylinder, Some(4));
            with.panes = Some(path);
            assert!(construct.spawn_geometry(&with).is_err());
        }
        assert_eq!(construct.cube.as_ref().unwrap().slots, 2, "the cube stays");
        construct.close_cube().unwrap();
    }

    /// The front after a turn to the right that ends at once.
    fn turned(construct: &mut Construct) -> usize {
        construct.turn_cube(1, Some(0), false).unwrap();
        construct.step_cube().unwrap();
        construct.cube.as_ref().unwrap().front
    }

    #[test]
    fn a_spawned_cylinder_takes_the_faces_and_the_despawn_gives_them_back() {
        let (mut construct, _core, _lines) = super::super::tests_construct::open_two("cylinder");
        let before = construct
            .cube
            .as_ref()
            .map(|h| (h.at, h.shape.reach()))
            .unwrap();
        assert_eq!(turned(&mut construct), 1);
        let answer = construct
            .spawn_geometry(&spawn(Shape::Cylinder, Some(6)))
            .unwrap();
        assert_eq!(answer, json!({"shape": "cylinder", "slots": 6, "panes": 0}));
        morphed(&mut construct);
        let host = construct.cube.as_ref().unwrap();
        assert_eq!((host.slots, host.front, host.blur), (6, 1, Some(BLUR_PX)));
        assert!(
            (host.angle - host.rest_angle(1)).abs() < 1e-9,
            "rests on the front face"
        );
        let deeper = host.shape.reach() - before.1;
        let moved = (host.at[0] - before.0[0]).hypot(host.at[1] - before.0[1]);
        assert!(
            (moved - deeper).abs() < 1e-6,
            "the front slot stays where the face was"
        );
        assert_eq!(host.outputs.len(), 2, "the faces stay");
        despawned(construct, before.0);
    }

    /// Turns the cylinder of 6 slots of `construct` round to slot 0 and
    /// gives its faces back to the cube, which stands at `at` again.
    fn despawned(mut construct: Construct, at: [f64; 2]) {
        let fronts: Vec<usize> = (1..=5).map(|_| turned(&mut construct)).collect();
        assert_eq!(fronts, [2, 3, 4, 5, 0], "a turn goes round the 6 slots");
        let back = construct.spawn_geometry(&Spawn::cube()).unwrap();
        assert_eq!(back, json!({"shape": "cube", "slots": 2, "panes": 0}));
        assert!(
            construct.cube.as_ref().unwrap().morph.is_some(),
            "the cylinder bends back"
        );
        morphed(&mut construct);
        let host = construct.cube.as_ref().unwrap();
        assert!(host.is_cube(), "the cube takes the faces");
        assert_eq!((host.slots, host.front, host.blur), (2, 0, None));
        let moved = (host.at[0] - at[0]).hypot(host.at[1] - at[1]);
        assert!(moved < 1e-6, "the cube stands where it stood");
        construct.close_cube().unwrap();
    }

    #[test]
    fn a_cylinder_needs_a_cube_and_a_slot_for_each_face() {
        let (mut construct, _core, _lines) = super::super::tests_construct::open_two("slots");
        for slots in [2, 13] {
            let refused = construct.spawn_geometry(&spawn(Shape::Cylinder, Some(slots)));
            assert!(refused.is_err(), "{slots} slots");
        }
        assert_eq!(construct.cube.as_ref().unwrap().slots, 2, "the cube stays");
        construct.close_cube().unwrap();
        assert!(
            construct
                .spawn_geometry(&spawn(Shape::Cylinder, None))
                .is_err()
        );
    }

    #[test]
    fn the_backdrop_covers_the_view_behind_the_farthest_slot() {
        for (stand, angle, yaw) in [
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.7),
            (1.0, -0.3, -2.0),
            (0.5, -2.0, 0.0),
        ] {
            let mut host = cylinder(stand);
            host.angle = angle;
            let lens = super::super::tests::lens_of(&host);
            let pose = Pose {
                x: 300.0,
                z: -200.0,
                yaw,
                pitch: 0.0,
            };
            let reach = lens.focal + host.shape.reach();
            host.at = [pose.x + yaw.sin() * reach, pose.z + yaw.cos() * reach];
            host.yaw = yaw;
            host.aim(&lens, &pose);
            host.faces([pose.x, pose.z], lens.ground);
            let world = super::super::mul4(
                &super::super::placement(host.centre(), host.yaw),
                &host.blur_place(),
            );
            let m = space::screen_matrix(&lens, &pose, &world);
            let [w, h] = [BLUR_NODE, BLUR_NODE * lens.h / lens.w];
            let [left, top] = space::project(&m, 0.0, 0.0);
            let [right, bottom] = space::project(&m, w, h);
            assert!(
                left < 0.0 && top < 0.0 && right > lens.w && bottom > lens.h,
                "stand {stand}, angle {angle}: the backdrop covers {left} {top} {right} {bottom}"
            );
            let back = host.shape.reach() / (host.step() / 2.0).cos();
            assert!(host.blur_place()[14] > back, "behind the farthest slot");
        }
    }

    #[test]
    fn the_wallpaper_covers_the_view_behind_the_backdrop() {
        for (stand, angle, yaw) in [
            (0.0, 0.0, 0.0),
            (1.0, 0.0, 0.7),
            (1.0, -0.3, -2.0),
            (0.5, -2.0, 0.0),
            (2.0, 0.0, 0.0),
            (2.0, 0.0, 0.5),
        ] {
            let mut host = cylinder(stand);
            host.angle = angle;
            let lens = super::super::tests::lens_of(&host);
            let pose = Pose {
                x: 300.0,
                z: -200.0,
                yaw,
                pitch: 0.0,
            };
            let reach = lens.focal + host.shape.reach();
            host.at = [pose.x + yaw.sin() * reach, pose.z + yaw.cos() * reach];
            host.yaw = yaw;
            host.aim(&lens, &pose);
            host.faces([pose.x, pose.z], lens.ground);
            let world = super::super::mul4(
                &super::super::placement(host.centre(), host.yaw),
                &host.ambient_place(),
            );
            let m = space::screen_matrix(&lens, &pose, &world);
            let size = host.size_of(0).map(|s| (s / AMBIENT_SHRINK).ceil());
            let [left, top] = space::project(&m, 0.0, 0.0);
            let [right, bottom] = space::project(&m, size[0], size[1]);
            assert!(
                left < 0.0 && top < 0.0 && right > lens.w && bottom > lens.h,
                "stand {stand}, yaw {yaw}: the wallpaper covers {left} {top} {right} {bottom} of {} {}, a hard edge in the blur",
                lens.w,
                lens.h
            );
        }
    }

    #[test]
    fn the_wallpaper_is_one_cell_so_the_core_draws_it_whole() {
        let host = cylinder(1.0);
        let Command::Create { props, .. } = host.ambient_node(String::new()) else {
            panic!("the wallpaper is created");
        };
        let size = host.size_of(0).map(|s| (s / AMBIENT_SHRINK).ceil());
        let mesh = props.mesh.expect("a mesh, else a seam at 72 %");
        assert_eq!((mesh.cols, mesh.rows), (1, 1));
        assert_eq!(mesh.points[3], size);
    }

    /// dj1-16: the blurred wallpaper and its backdrop come in with a fade,
    /// not in one frame: a node made for a finished cylinder starts clear.
    #[test]
    fn the_backdrop_and_the_wallpaper_start_clear_and_fade_in() {
        let host = cylinder(1.0);
        let Command::Create { props, .. } = host.blur_node(BLUR_PX) else {
            panic!("the backdrop is created");
        };
        assert!(props.opacity.unwrap_or(1.0) < 0.01, "the backdrop pops in");
        let Command::Create { props, .. } = host.ambient_node(String::new()) else {
            panic!("the wallpaper is created");
        };
        assert!(props.opacity.unwrap_or(1.0) < 0.01, "the wallpaper pops in");
    }

    /// dj1-20: the cylinder turns back to its first slot in a slide that
    /// no frame of 30 a second steps over an eighth of a radian in.
    #[test]
    fn the_despawn_turns_the_cylinder_back_in_a_slide_without_a_step() {
        let (mut construct, _core, _lines) = super::super::tests_construct::open_two("unbend");
        construct
            .spawn_geometry(&spawn(Shape::Cylinder, Some(8)))
            .unwrap();
        morphed(&mut construct);
        for _ in 0..5 {
            turned(&mut construct);
        }
        let start = chora_kit::clock::now();
        construct.spawn_geometry(&Spawn::cube()).unwrap();
        let turn = construct.cube.as_ref().unwrap().turn.expect("a turn back");
        let mut last = turn.at(start);
        for frame in 1..70 {
            let angle = turn.at(start + Duration::from_micros(33_333 * frame));
            assert!(
                (angle - last).abs() < 0.125,
                "frame {frame}: the cylinder steps by {} rad",
                angle - last
            );
            last = angle;
        }
        construct.close_cube().unwrap();
    }

    /// dj1-20: the free slots of a cylinder that bends back to the cube
    /// fade out before the cube takes the faces, so that no frame removes
    /// them while they show.
    #[test]
    fn the_free_slots_fade_out_while_the_cylinder_bends_back() {
        let opacity_at = |bend: f64| {
            let mut host = cylinder(1.0);
            host.bend_to(bend);
            let id = fill_id(host.outputs.len());
            host.slot_updates(host.seen_from)
                .into_iter()
                .find_map(|command| match command {
                    Command::Update { id: of, props } if of == id => props.opacity,
                    _ => None,
                })
                .unwrap_or(1.0)
        };
        assert!(opacity_at(1.0) > 0.99, "a round cylinder shows its slots");
        assert!(
            opacity_at(0.05) < 0.1,
            "a slot shows whole while the cylinder is nearly a cube"
        );
    }
}
