//! The construct's side of the cube: open it, look after it each frame,
//! build and update its nodes, and close it.

use std::{
    collections::BTreeSet,
    process::Child,
    time::{Duration, Instant},
};

use super::{
    CUBE, EDGE, EDGE_GLOW, EDGE_LIFT, EDGE_OUT, EDGE_WIDTH, Edge, FACES, Fill, Host, IDENTITY,
    LIT_GLOW, STAND, TURN, Tail, face_id, fill_id, launch, mirror_id, mul4,
};
use crate::{
    BTreeMap, ClientError, Command, Construct, FLY_OUT_MS, PANES, Pose, PropsUpdate, RpcError,
    Transform, Uniform, create, faces::Health, geometry::Cube, update, view::View,
};
use chora_kit::words::Language;
use chora_scene::{Border, Event, InputMode, NodeKind, OutputInfo, OutputTexture, ipc::Query};

use serde_json::{Value, json};

/// How long a cube that opens takes to fade in (co-96): the group of the
/// cube is updated in each frame (its place), which would end an animation
/// of the core, so `Host::faces` sets its opacity as the cube opens.
pub(super) const OPEN_MS: f64 = 400.0;

/// The group of the cube, clear: it fades in as the cube opens (co-96).
pub(super) fn cube_group() -> Command {
    let clear = PropsUpdate {
        opacity: Some(0.0),
        ..PropsUpdate::default()
    };
    create(CUBE, NodeKind::Group, PANES, clear)
}

impl Construct {
    /// Opens the cube: `faces` virtual outputs of the size of the view at
    /// its scale, one window manager on all of them, and a face for each,
    /// ahead of the camera, which levels, so that the front face shows its
    /// output at 1:1. From inside a pane, or on the way into one, the
    /// camera first leaves it, to where it stood before; the cube stands
    /// ahead of the goal of a running glide. The camera starts where it is,
    /// so that the open never cuts the picture. Refused while another
    /// client `xp` runs.
    /// With `back` it opens standing back, at its place beside the panes,
    /// which give way: no face comes before the eye, as the person did not
    /// fly into one.
    pub(crate) fn open_cube(&mut self, faces: usize, back: bool) -> Result<Value, ClientError> {
        let refuse = |m: String| Err(ClientError::Rpc(RpcError::rejected(m)));
        if let Some(why) = self.no_cube_now(faces)? {
            return refuse(why);
        }
        if self.inside().is_some() {
            self.leave_window()?;
        }
        let size = [self.lens.w, self.lens.h];
        let outputs = self.add_outputs(faces, size)?;
        let flags: Vec<String> = outputs.iter().map(|o| format!("--output {o}")).collect();
        let manager = self.settings.value.cube_manager.clone();
        let command = format!("exec {manager} {}", flags.join(" "));
        let spawned = launch(&command);
        let (child, tail) = match spawned {
            Ok(started) => started,
            Err(err) => {
                self.remove_outputs(&outputs);
                return refuse(format!("cannot start {command:?}: {err}"));
            }
        };
        let start = self.pose;
        self.pose = Pose {
            pitch: 0.0,
            ..self.target()
        };
        self.glide = None;
        let mut host = self.host(
            outputs.clone(),
            Some((child, tail)),
            (&manager, &command),
            Cube { size },
        );
        host.open_now();
        if back {
            host.open_back(&self.lens, &self.pose);
            self.pose.yaw = self.beside_the_cylinders(&mut host);
        }
        let mut commands = vec![cube_group()];
        commands.extend(self.face_nodes(&outputs, &host.shape));
        commands.extend(self.edge_nodes());
        commands.extend(host.faces([self.pose.x, self.pose.z], self.lens.ground));
        if let Some(err) = self.rt.conn.try_apply(commands)? {
            self.pose = start;
            host.end_manager();
            self.remove_outputs(&outputs);
            return Err(ClientError::Rpc(err));
        }
        self.come_in(host, start, back)?;
        self.frame()?;
        Ok(json!({"outputs": outputs}))
    }

    /// Puts the new cube `host` where no cylinder covers it, as near ahead
    /// of the person as it goes, and answers the yaw to it.
    pub(super) fn beside_the_cylinders(&self, host: &mut Host) -> f64 {
        let ahead = self.pose;
        let mut free = |yaw: &f64| {
            host.stand_before(&self.lens, &Pose { yaw: *yaw, ..ahead });
            let (at, reach) = host.round();
            !self.a_cylinder_covers(at, reach * std::f64::consts::SQRT_2)
        };
        let found = crate::cylinder::around(ahead.yaw).find(&mut free);
        found.unwrap_or_else(|| {
            free(&ahead.yaw);
            ahead.yaw
        })
    }

    /// Why no cube of `faces` opens now, if so.
    fn no_cube_now(&mut self, faces: usize) -> Result<Option<String>, ClientError> {
        if self.cube.is_some() {
            return Ok(Some("a cube is open; cube.close first".into()));
        }
        if !(1..=FACES).contains(&faces) {
            return Ok(Some(format!("faces: {faces} is not 1 to {FACES}")));
        }
        let client = self.face_manager();
        let runs = self.has_manager(&client) || self.manager_runs()?;
        Ok(runs.then(|| format!("a client {client} runs already")))
    }

    /// The new cube `host` comes in, with the camera from `start`: standing
    /// `back` the panes before it give way, and the camera moves only to
    /// level or out of a pane.
    fn come_in(&mut self, host: Host, start: Pose, back: bool) -> Result<(), ClientError> {
        let reach = if back { 0.0 } else { host.shape.reach() };
        self.cube = Some(host);
        if back {
            self.make_way()?;
        }
        self.covered_focus_to_nobody()?;
        self.open_modes()?;
        if !back || start != self.pose {
            self.glide_in_from(start, reach);
        }
        Ok(())
    }

    /// The cube that opens comes into view: the camera glides from `start`
    /// on a curve to its place, `reach` further back half the way, so that
    /// the cube stands before it while it fades in (co-96). The bend lies
    /// twice as far back, as the curve passes it at half the distance.
    fn glide_in_from(&mut self, start: Pose, reach: f64) {
        let place = std::mem::replace(&mut self.pose, start);
        let [fx, fz] = place.forward();
        self.glide_to(place, FLY_OUT_MS, None);
        if let Some(glide) = self.glide.as_mut() {
            glide.smooth = true;
            glide.via = Some([
                f64::midpoint(start.x, place.x) - fx * 2.0 * reach,
                f64::midpoint(start.z, place.z) - fz * 2.0 * reach,
            ]);
        }
    }

    /// The host of a new cube ahead of the camera, in use mode.
    pub(super) fn host(
        &self,
        outputs: Vec<String>,
        started: Option<(Child, Tail)>,
        (manager, command): (&str, &str),
        shape: Cube,
    ) -> Host {
        let [fx, fz] = self.pose.forward();
        let reach = self.lens.focal + shape.reach();
        let faces = outputs.len();
        let (child, tail) = started.unzip();
        let mut host = Host {
            shown: vec![false; faces],
            bared: vec![1.0; faces],
            seen_from: [0.0; 3],
            floats: vec![None; faces],
            outputs,
            child,
            command: command.to_owned(),
            program: crate::names::program_of(manager).to_owned(),
            name: crate::names::cube_manager_name(manager),
            since: Instant::now(),
            tail: tail.unwrap_or_default(),
            health: vec![Health::Starting; faces],
            shape,
            turn_ms: None,
            at: [self.pose.x + fx * reach, self.pose.z + fz * reach],
            yaw: self.pose.yaw,
            front: 0,
            angle: 0.0,
            turn: None,
            view: View::default(),
            far: STAND * self.lens.focal,
            stand: 0.0,
            owes_keys: false,
            step: None,
            home: self.pose,
            focus: None,
            queued: false,
            switching: false,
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
            noted: None,
            put_later: None,
            drops_later: Vec::new(),
            opened: None,
            fill: Fill::Stays,
        };
        host.seen_from = host.eye([self.pose.x, self.pose.z]);
        host
    }

    /// The window manager of the cube connected, and no longer has to;
    /// or it went, and the cube goes with it.
    pub(crate) fn cube_client(&mut self, event: &Event) -> Result<(), ClientError> {
        if matches!(event, Event::ClientDisconnected { .. }) {
            return self.close_cube();
        }
        if let Some(host) = &mut self.cube {
            host.connected();
        }
        self.frame()
    }

    /// The time by which the construct looks again at a window manager.
    pub(crate) fn cube_deadline(&self) -> Option<Instant> {
        let cube = self
            .cube
            .as_ref()
            .and_then(|c| c.start_deadline(Instant::now()));
        let panes = self.manager_deadline();
        let put = (self.cube.as_ref()).and_then(|c| c.put_later.as_ref().map(|put| put.at));
        let drops =
            (self.cube.as_ref()).and_then(|c| c.drops_later.iter().map(|d| d.wait.at).min());
        cube.into_iter().chain(panes).chain(put).chain(drops).min()
    }

    /// The faces fail when their window manager exited or did not connect
    /// in time; the cube stays, and the card says why.
    pub(crate) fn check_cube(&mut self) -> Result<(), ClientError> {
        self.check_managers()?;
        self.put_when_ready()?;
        self.drops_when_ready()?;
        let language = Language::of_session();
        let failed = (self.cube.as_mut()).and_then(|c| c.check_start(language, Instant::now()));
        if let Some(reason) = failed {
            crate::log::log_error!(
                "chora-construct: the window manager of the cube failed: {reason}"
            );
            self.frame()?;
        }
        Ok(())
    }

    /// Tries again: the window manager of the faces that failed starts
    /// anew.
    pub(crate) fn retry_cube(&mut self) -> Result<(), ClientError> {
        let Some(host) = &mut self.cube else {
            return Ok(());
        };
        if let Err(reason) = host.restart(Instant::now()) {
            crate::log::log_warn!("chora-construct: the window manager of the cube: {reason}");
            host.fail(&reason);
        }
        self.frame()
    }

    /// Turns the cube by `by` quarter turns in `ms`, a quarter turn in
    /// 360 ms by default. A turn while one runs is ignored; with `queue`,
    /// for the keys, the chips and the drag of a person, one such turn
    /// goes on from the running one. Answers whether the cube took the
    /// turn.
    pub(crate) fn turn_cube(
        &mut self,
        by: i32,
        ms: Option<u64>,
        queue: bool,
    ) -> Result<bool, ClientError> {
        let Some(host) = &mut self.cube else {
            return Err(crate::modes::no_cube());
        };
        let duration = ms.map_or(TURN, Duration::from_millis);
        let taken = host.start_turn(by, duration, queue, chora_kit::clock::now());
        if taken {
            self.draw_modes()?;
        }
        Ok(taken)
    }

    /// The fill of the faces that work fades from now on, once a node of
    /// another client shows on the face at the front, that of their window
    /// manager or of a program that draws for it, or when the manager had the
    /// time of a start for it.
    fn check_fill(&mut self) -> Result<(), ClientError> {
        let Some(host) = (self.cube.as_ref()).filter(|h| h.fill == Fill::Stays && h.works()) else {
            return Ok(());
        };
        let late = host.since.elapsed() >= crate::faces::LIMIT;
        let output = host.front_output();
        let nodes: Vec<Value> = self.rt.conn.call("scene.query", Query::new("*"))?;
        let foreign = |node: &Value| {
            node["owner"]
                .as_str()
                .is_some_and(|owner| owner != crate::NAME)
        };
        let shows = (nodes.iter()).any(|n| foreign(n) && n["rects"].get(&output).is_some());
        if let Some(host) = self.cube.as_mut().filter(|_| shows || late) {
            host.fill = Fill::Fades(chora_kit::clock::now());
        }
        Ok(())
    }

    /// One step of the turn of the cube, then the frame.
    pub(crate) fn step_cube(&mut self) -> Result<(), ClientError> {
        self.check_fill()?;
        let Some(host) = &mut self.cube else {
            return Ok(());
        };
        let now = chora_kit::clock::now();
        let before = self.pose == host.before_the_turn();
        if let Some(turn) = host.turn {
            host.angle = turn.at(now);
            if turn.done(now) {
                host.turn = None;
                host.queued = false;
                host.view.turn_ended();
            }
        }
        if let Some(step) = host.step {
            host.stand = step.at(now);
            if step.done(now) {
                host.stand = host.stand.round();
                host.step = None;
            }
        }
        if before {
            self.pose = host.before_the_turn();
        }
        self.frame()?;
        self.sync_float()
    }

    /// The updates of the faces of the cube, and of the lit edge.
    pub(crate) fn cube_faces(&mut self) -> Vec<Command> {
        let eye = [self.pose.x, self.pose.z];
        let ground = self.lens.ground;
        let Some(host) = self.cube.as_mut() else {
            return Vec::new();
        };
        let mut commands = host.faces(eye, ground);
        let plan = host.edge_plan();
        commands.extend(self.edge_commands(plan));
        commands
    }

    /// The effects of the mirror images of the faces for `look`.
    pub(crate) fn cube_mirror_looks(&self, look: &crate::panes::PaneLook) -> Vec<Command> {
        let Some(host) = &self.cube else {
            return Vec::new();
        };
        (host.outputs.iter().enumerate())
            .map(|(i, output)| {
                let win = Uniform::Output(OutputTexture {
                    output: output.clone(),
                });
                update(
                    &mirror_id(i),
                    PropsUpdate {
                        uniforms: Some(crate::panes::mirror_uniforms(
                            win,
                            look,
                            (crate::panes::CUBE_FEATHER, crate::panes::CUBE_FALL),
                        )),
                        ..PropsUpdate::default()
                    },
                )
            })
            .collect()
    }

    /// Whether the cube turns or steps and needs frames.
    pub(crate) fn cube_turns(&self) -> bool {
        (self.cube.as_ref()).is_some_and(|c| c.turn.is_some() || c.steps() || c.waits())
    }

    /// Closes the cube: its window manager ends, its outputs and the cube
    /// go, and the floor loses its shadow. The windows on it come back as
    /// panes, while the camera stays. A drop that its face did not take yet
    /// ends, and its pane goes back.
    pub(crate) fn close_cube(&mut self) -> Result<(), ClientError> {
        self.end_drops()?;
        let Some(mut host) = self.cube.take() else {
            return Ok(());
        };
        if let Some(crate::put::Put { surface, .. }) = host.put_later.take() {
            let language = Language::of_session();
            let why = crate::names::Unput::Closed.words(language);
            let told = crate::names::not_put(language, host.client(), Some(why));
            crate::log::log_info!("chora-construct: {surface} stays a pane: {told}");
            self.tell(&told);
        }
        self.clients.remove(host.client());
        self.note_returning(host.client());
        host.end_manager();
        self.tell_end(&host);
        self.remove_outputs(&host.outputs);
        let removed = (0..host.outputs.len())
            .map(mirror_id)
            .chain([CUBE.to_owned()])
            .map(|id| Command::Remove { id, to: None })
            .collect();
        self.rt.conn.try_apply(removed)?;
        if !self.in_pane() {
            self.hints.until = Some(Instant::now() + crate::hints::WALK);
        }
        self.close_modes()?;
        self.go_home()?;
        self.frame()
    }

    /// The shader nodes of the faces, hidden until the first frame: each
    /// reads its output.
    pub(super) fn face_nodes(&self, outputs: &[String], shape: &Cube) -> Vec<Command> {
        let [r, g, b, _] = self.styled().glass.strong;
        let look = self.current_look();
        (outputs.iter().enumerate())
            .flat_map(|(i, output)| {
                let win = Uniform::Output(OutputTexture {
                    output: output.clone(),
                });
                [
                    create(
                        &mirror_id(i),
                        NodeKind::Shader,
                        crate::MIRRORS,
                        PropsUpdate {
                            size: Some(crate::panes::mirror_size(shape.size)),
                            shader: Some(self.mirror_shader.clone()),
                            uniforms: Some(crate::panes::mirror_uniforms(
                                win.clone(),
                                &look,
                                (crate::panes::CUBE_FEATHER, crate::panes::CUBE_FALL),
                            )),
                            visible: Some(false),
                            ..PropsUpdate::default()
                        },
                    ),
                    create(
                        &face_id(i),
                        NodeKind::Shader,
                        CUBE,
                        PropsUpdate {
                            size: Some(shape.size),
                            shader: Some(self.source_shader.clone()),
                            uniforms: Some(BTreeMap::from([("win".into(), win)])),
                            visible: Some(false),
                            ..PropsUpdate::default()
                        },
                    ),
                    create(
                        &fill_id(i),
                        NodeKind::Rect,
                        CUBE,
                        PropsUpdate {
                            size: Some(shape.size),
                            color: Some([r, g, b, 1.0]),
                            visible: Some(false),
                            input: Some(InputMode::Pass),
                            ..PropsUpdate::default()
                        },
                    ),
                ]
            })
            .collect()
    }

    /// The glow and the lit edge of a face, hidden: the glow in the accent
    /// colour, and a border in it; both pass the pointer to the face
    /// behind them.
    pub(super) fn edge_nodes(&self) -> [Command; 2] {
        let [r, g, b] = self.settings.value.style.accent;
        let hidden = PropsUpdate {
            visible: Some(false),
            input: Some(InputMode::Pass),
            ..PropsUpdate::default()
        };
        [
            create(
                EDGE_GLOW,
                NodeKind::Shader,
                CUBE,
                PropsUpdate {
                    size: Some([1.0, 1.0]),
                    shader: Some(self.glow_shader.clone()),
                    ..hidden.clone()
                },
            ),
            create(
                EDGE,
                NodeKind::Rect,
                CUBE,
                PropsUpdate {
                    size: Some([1.0, 1.0]),
                    color: Some([0.0; 4]),
                    border: Some(Some(Border {
                        width: EDGE_WIDTH,
                        color: [r, g, b, 1.0],
                    })),
                    ..hidden
                },
            ),
        ]
    }

    /// The edge and the glow lit around face `face`, `scale` units of it
    /// to a pixel of the screen.
    fn lit_edge(&self, host: &Host, face: usize, scale: f64) -> Vec<Command> {
        let style = &self.settings.value.style;
        let [r, g, b] = style.accent;
        let size = host.face_size();
        let angle = host.angle;
        let lit = PropsUpdate {
            visible: Some(true),
            opacity: Some(1.0),
            ..PropsUpdate::default()
        };
        let edge = PropsUpdate {
            transform: Some(Transform::from_matrix(host.lifted_at(
                face,
                angle,
                [0.0, 0.0],
                EDGE_LIFT,
            ))),
            size: Some(size),
            border: Some(Some(Border {
                width: EDGE_WIDTH * scale,
                color: [r, g, b, 1.0],
            })),
            ..lit.clone()
        };
        let reach = style.glow * scale;
        let k = crate::FOCUS_SCALE;
        let inner = [size[0] / k, size[1] / k];
        let mut uniforms = self
            .styled()
            .glow_uniforms(inner, 0.0, reach / k, [0.0; 4], 0.0);
        uniforms.insert("accent".into(), Uniform::Vector(vec![r, g, b, LIT_GLOW]));
        let mut grown = IDENTITY;
        (grown[0], grown[5], grown[12], grown[13]) = (k, k, -reach, -reach);
        let place = mul4(
            &host.lifted_at(face, angle, [0.0, 0.0], EDGE_LIFT / 2.0),
            &grown,
        );
        let glow = PropsUpdate {
            transform: Some(Transform::from_matrix(place)),
            size: Some([inner[0] + 2.0 * reach / k, inner[1] + 2.0 * reach / k]),
            uniforms: Some(uniforms),
            ..lit
        };
        vec![update(EDGE_GLOW, glow), update(EDGE, edge)]
    }

    /// What the lit edge and its glow do in this frame (`Host::edge_plan`).
    /// Lit, the edge is 2 px wide on the screen and the glow reaches 16 px
    /// out at 0.35, however far the cube stands.
    fn edge_commands(&self, plan: Edge) -> Vec<Command> {
        let Some(host) = &self.cube else {
            return Vec::new();
        };
        let shown = |id: &str, visible: bool| {
            update(
                id,
                PropsUpdate {
                    visible: Some(visible),
                    ..PropsUpdate::default()
                },
            )
        };
        match plan {
            Edge::Off => Vec::new(),
            Edge::Hide => vec![shown(EDGE_GLOW, false), shown(EDGE, false)],
            Edge::Fade => vec![
                crate::hud::fade(EDGE_GLOW, 0.0, EDGE_OUT),
                crate::hud::fade(EDGE, 0.0, EDGE_OUT),
            ],
            Edge::Lit { face, .. } if self.burnt.contains(&super::face_id(face)) => {
                vec![shown(EDGE_GLOW, false), shown(EDGE, false)]
            }
            Edge::Lit { face, scale } => self.lit_edge(host, face, scale),
        }
    }

    /// Adds `faces` virtual outputs of `size` at the scale of the view, in
    /// one round trip ([`chora_kit::conn::Conn::call_all`]): under load each
    /// round trip waits for a frame of the core, and four in a row put
    /// `cube.open` past its 300 ms (docs/cube-modes.md). None when one
    /// fails: the others go again.
    pub(crate) fn add_outputs(
        &mut self,
        faces: usize,
        size: [f64; 2],
    ) -> Result<Vec<String>, ClientError> {
        let scale = self.output.as_ref().map_or(1.0, |o| o.scale);
        let spec = format!(
            "{}x{}@{scale}",
            (size[0] * scale).round(),
            (size[1] * scale).round()
        );
        let add = ("output.add", json!({"spec": spec, "virtual": true}));
        let answers = self.rt.conn.call_all(&vec![add; faces])?;
        let mut outputs = Vec::new();
        let mut failed = None;
        for answer in answers {
            let added = answer.map_err(ClientError::Rpc).and_then(|value| {
                serde_json::from_value::<OutputInfo>(value).map_err(ClientError::from)
            });
            match added {
                Ok(output) => outputs.push(output.name),
                Err(err) => failed = failed.or(Some(err)),
            }
        }
        if let Some(err) = failed {
            self.remove_outputs(&outputs);
            return Err(err);
        }
        Ok(outputs)
    }

    pub(crate) fn remove_outputs(&mut self, outputs: &[String]) {
        for output in outputs {
            let removed: Result<Value, _> =
                (self.rt.conn).call("output.remove", json!({"output": output}));
            if let Err(err) = removed {
                crate::log::log_warn!("chora-construct: output.remove {output}: {err}");
            }
        }
    }
}
