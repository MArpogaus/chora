//! Panes and their scene nodes: building the space, the pane nodes,
//! uniforms, and moving, resizing and removing a pane.

use chora_scene::ShaderEffect;

use crate::adopt::follows_buffer;

use super::{
    BTreeMap, ClientError, Command, Construct, Content, FOCUS, FOG, FRONT, InputMode, LOOK, Lens,
    MIRROR_SCALE, MIRRORS, NAME, NodeKind, OutputInfo, PANE_MAX, PANE_MIN, PANES, POSE, Pane,
    PaneFile, PropsUpdate, RpcError, SKY, SPACE, ToplevelState, Transform, Uniform, WINDOWS,
    overlay_id, space, unique,
};

/// What the effects of the panes and their mirror images show: the
/// focused pane, the fog, the accent, the gloss of the floor, the focal
/// length over the leash radius for the haze, and the height of the eye
/// over the focal length for the fresnel of the floor.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PaneLook {
    pub focus: Option<String>,
    /// The pane in focus is only the one that Return flies into: the keys
    /// walk.
    pub ahead: bool,
    pub fog: [f64; 3],
    pub accent: [f64; 3],
    pub gloss: f64,
    pub reach: f64,
    pub ground: f64,
    /// The most of the haze of the panes: `HAZE[2]`, or none.
    pub haze: f64,
}

pub(crate) fn create(id: &str, kind: NodeKind, parent: &str, props: PropsUpdate) -> Command {
    Command::Create {
        id: id.into(),
        kind,
        parent: parent.into(),
        props,
    }
}

pub(crate) fn update(id: &str, props: PropsUpdate) -> Command {
    Command::Update {
        id: id.into(),
        props,
    }
}

pub(crate) fn vec3(c: [f64; 3]) -> Uniform {
    Uniform::Vector(c.to_vec())
}

/// The nodes of the space on the screen root of an output, bottom
/// first: the hidden windows, the sky, the fog, the look rect, which
/// takes the presses on the empty space and the keys of the walk, the 3D
/// context with the camera group, the mirror images and the panes, and
/// the group of the window that the camera is in.
pub(crate) fn space_nodes(fog_shader: &str, root: &str) -> Vec<Command> {
    let group = |input| PropsUpdate {
        input,
        ..PropsUpdate::default()
    };
    vec![
        create(NAME, NodeKind::Group, root, group(None)),
        create(WINDOWS, NodeKind::Group, NAME, group(None)),
        create(SKY, NodeKind::Rect, NAME, PropsUpdate::default()),
        create(
            FOG,
            NodeKind::Shader,
            NAME,
            PropsUpdate {
                shader: Some(fog_shader.into()),
                ..PropsUpdate::default()
            },
        ),
        create(
            LOOK,
            NodeKind::Rect,
            NAME,
            PropsUpdate {
                color: Some([0.0; 4]),
                ..PropsUpdate::default()
            },
        ),
        create(SPACE, NodeKind::Group, NAME, group(None)),
        create(POSE, NodeKind::Group, SPACE, group(None)),
        create(MIRRORS, NodeKind::Group, POSE, group(Some(InputMode::Pass))),
        create(PANES, NodeKind::Group, POSE, group(None)),
        create(FRONT, NodeKind::Group, NAME, group(None)),
        Command::FocusNode {
            node: Some(LOOK.into()),
        },
    ]
}

/// The third value of a shadow uniform of fog.frag: the half width in
/// whole pixels, and what lacks of the opacity in the fraction.
pub(crate) fn shadow_z(half: f64, opacity: f64) -> f64 {
    half.floor() + (1.0 - opacity) * 0.99
}

/// The last value of a shadow uniform of fog.frag: the lift in whole
/// pixels, and the yaw in the fraction.
/// ponytail: two values in one float, as the core passes at most 16
/// uniforms; about 4e-4 rad of yaw at a lift of 1000 px, with highp.
pub(crate) fn shadow_w(lift: f64, yaw: f64) -> f64 {
    let turn = (yaw / std::f64::consts::TAU + 0.5).rem_euclid(1.0);
    lift.floor() + turn * 0.99
}

/// The effect of a pane: pane.frag over its layer, with the fog, the
/// accent and whether the pane has the focus, and the haze distance. The
/// line round a pane that is only ahead is quieter than the one round the
/// window that has the keyboard.
pub(crate) fn pane_effect(shader: &str, look: &PaneLook, focused: bool) -> ShaderEffect {
    let [r, g, b] = look.accent;
    let line = match (focused, look.ahead) {
        (false, _) => 0.0,
        (true, true) => QUIET,
        (true, false) => 1.0,
    };
    ShaderEffect {
        shader: shader.into(),
        uniforms: BTreeMap::from([
            ("fog".into(), vec3(look.fog)),
            ("edge".into(), Uniform::Vector(vec![r, g, b, line])),
            ("reach".into(), Uniform::Float(look.reach)),
            (
                "fade".into(),
                Uniform::Vector(vec![HAZE[0], HAZE[1], look.haze]),
            ),
        ]),
    }
}

/// The line round the pane ahead, of the one round the window with the
/// keyboard.
const QUIET: f64 = 0.35;

/// The haze of a pane in the distance: it starts at half of the
/// leash radius, so the neighbours of a pane in the walk keep their
/// colours, grows by `HAZE[1]` and reaches `HAZE[2]` at most.
pub(crate) const HAZE: [f64; 3] = [0.5, 3.0, 0.9];

/// The updates that show a pane that was clear, with its mirror image.
pub(crate) fn shown(pane: &Pane) -> [Command; 2] {
    faded(pane, 1.0)
}

/// The updates that show a pane and its mirror image at `opacity`.
pub(crate) fn faded(pane: &Pane, opacity: f64) -> [Command; 2] {
    [pane.node(), pane.mirror()].map(|id| {
        let props = PropsUpdate {
            opacity: Some(opacity),
            ..PropsUpdate::default()
        };
        update(&id, props)
    })
}

/// Whether a node is a pane of the scene whose opacity another client may
/// ask for (D58, dm-3): a face of the cube, a window that floats on a
/// face, a card of a cylinder, a note, the pane of a window, of a window
/// manager or of a plugin.
pub(crate) fn burnable(node: &str) -> bool {
    [
        "construct-cube-face-",
        "construct-cube-float-",
        "construct-cylinder-",
        "construct-note-",
        "construct-pane-",
        "construct-manager-",
        "construct-plugin-",
    ]
    .iter()
    .any(|prefix| node.starts_with(prefix))
}

/// How much of the fog covers a pane at `far` of the leash radius, with
/// a haze of `most`.
#[cfg(test)]
pub(crate) fn haze_at(far: f64, most: f64) -> f64 {
    (1.0 - (-(far - HAZE[0]).max(0.0) * HAZE[1]).exp()) * most
}

/// The pane of a window that another window manager hands over (D55):
/// at the size of the window, clamped to the view, else the view.
pub(crate) fn handed_over(size: Option<[f64; 2]>, lens: &space::Lens) -> PaneFile {
    let view = [lens.w, lens.h];
    let size = size.map_or(view, |s| {
        [0, 1].map(|i| s[i].clamp(PANE_MIN.min(view[i]), view[i]))
    });
    PaneFile {
        size: Some(size),
        ..PaneFile::default()
    }
}

/// The soft edge of the mirror image of a pane, in texture pixels.
pub(crate) const PANE_FEATHER: f64 = 60.0;
/// How far the mirror image of a pane reaches below it, in texture
/// pixels: a reflection with a body, not a stripe.
pub(crate) const PANE_FALL: f64 = 240.0;
/// The soft edge of the mirror image of a cube face, in texture pixels:
/// the faces meet on their edges.
pub(crate) const CUBE_FEATHER: f64 = 3.0;
/// How far the mirror image of a cube face reaches below it.
pub(crate) const CUBE_FALL: f64 = 60.0;

/// The roughness of the polished floor in a mirror image (mirror.frag):
/// the blur in pixels of its texture at the contact line and at the top,
/// the stretch of the blur along the view, and the waver of the bumps.
pub(crate) const ROUGH: [f64; 4] = [0.6, 10.0, 1.6, 1.2];

/// The uniforms of a mirror image: the pane's node, the gloss of the
/// floor, the distances of the haze and the fresnel, and the roughness.
pub(crate) fn mirror_uniforms(
    win: Uniform,
    look: &PaneLook,
    (feather, fall): (f64, f64),
) -> BTreeMap<String, Uniform> {
    BTreeMap::from([
        ("feather".into(), Uniform::Float(feather)),
        ("fall".into(), Uniform::Float(fall)),
        ("win".into(), win),
        ("rough".into(), Uniform::Vector(ROUGH.to_vec())),
        ("gloss".into(), Uniform::Float(look.gloss)),
        ("reach".into(), Uniform::Float(look.reach)),
        ("fade".into(), Uniform::Vector(HAZE.to_vec())),
        ("ground".into(), Uniform::Float(look.ground)),
    ])
}

pub(crate) fn mirror_size(size: [f64; 2]) -> [f64; 2] {
    size.map(|s| (s / MIRROR_SCALE).ceil())
}

/// Asks the window for a size and its `states`.
pub(crate) fn sized(surface: &str, size: [f64; 2], states: Vec<ToplevelState>) -> Command {
    #[allow(clippy::cast_possible_truncation, reason = "clamped to PANE_MAX")]
    let size = size.map(|s| s.round().clamp(1.0, PANE_MAX) as i32);
    Command::Configure {
        surface: surface.into(),
        size: Some(size),
        states,
    }
}

impl Construct {
    /// The index of the pane with the label `name`.
    pub(crate) fn pane_named(&self, name: &str) -> Result<usize, RpcError> {
        (self.panes.iter().position(|p| p.name == name)).ok_or_else(|| {
            RpcError::invalid_params(format!("no pane {name:?}; construct.list names them"))
        })
    }

    /// Moves a pane to `to`, inside the leash (C4), turned to an eye at
    /// `eye` on the ground: the place where the camera stays at the end of a
    /// glide.
    pub(crate) fn move_pane_facing(
        &mut self,
        i: usize,
        to: [f64; 2],
        eye: [f64; 2],
    ) -> Result<(), ClientError> {
        self.leash_pane(i, to, eye);
        self.rt.conn.apply(self.placed(&self.panes[i]))?;
        self.frame()
    }

    /// Puts the pane `i` at `to` inside the leash (C4), turned to an eye
    /// at `eye`, and sends nothing yet.
    pub(crate) fn leash_pane(&mut self, i: usize, to: [f64; 2], eye: [f64; 2]) {
        let len = to[0].hypot(to[1]);
        let r = self.radius();
        let to = if len > r {
            [to[0] * r / len, to[1] * r / len]
        } else {
            to
        };
        self.panes[i].put(to, eye);
        let name = self.panes[i].name.clone();
        if self.moving.as_ref().is_none_or(|m| m.name != name) {
            self.stand_up(&name);
        }
    }

    /// Scales a pane. A window of the flavor gets the new size, so that
    /// its content stays at 1:1; other panes stretch. While a cube stands
    /// back a pane that grows over the cube or another pane is placed
    /// again as a pane that moves is (sh-89).
    pub(crate) fn resize_pane(&mut self, i: usize, scale: f64) -> Result<(), ClientError> {
        let grown = |s: f64| (s * scale).round().clamp(PANE_MIN, PANE_MAX);
        let source = self.panes[i].source.clone();
        self.loose.remove(&source);
        self.size_pane(i, self.panes[i].size.map(grown))
    }

    /// Answers a window of the construct that asks for full screen, or for
    /// the end of it: its pane takes the size of the output, so that it
    /// fills the screen when the camera is in it, and gets its size back. On
    /// a seat of a cylinder it keeps the size of the seat.
    pub(crate) fn full_screen(&mut self, surface: &str, on: bool) -> Result<(), ClientError> {
        let own = |p: &Pane| p.attached && p.window() == Some(surface);
        let Some(i) = self.panes.iter().position(own) else {
            return self.hidden_full_screen(surface, on);
        };
        let (name, size) = (self.panes[i].name.clone(), self.panes[i].size);
        let off_the_seat = self.size_off_the_seat(&name).copied();
        let to = if on {
            let before = off_the_seat.unwrap_or(size);
            self.full.entry(surface.into()).or_insert(before);
            self.size_of_its_screen(surface)
        } else {
            (self.full.remove(surface)).unwrap_or(off_the_seat.unwrap_or(size))
        };
        let Some(before) = self.size_off_the_seat(&name) else {
            return self.size_pane(i, to);
        };
        *before = to;
        self.size_pane(i, size)
    }

    /// As [`Self::full_screen`], for a window that found no room and has no
    /// pane yet: a program may wait for the answer.
    fn hidden_full_screen(&mut self, surface: &str, on: bool) -> Result<(), ClientError> {
        if !self.hidden.iter().any(|h| h == surface) {
            return Ok(());
        }
        let whole = [self.lens.w, self.lens.h];
        if on {
            self.full.insert(surface.into(), whole);
        } else {
            self.full.remove(surface);
        }
        let asks = self.asks_to_fill(surface, whole);
        self.rt.conn.apply(vec![asks])
    }

    /// Asks the window to fill its pane of `size`, in full screen where it
    /// asked for that.
    /// A dialog chooses its size on its own.
    pub(crate) fn asks_to_fill(&mut self, surface: &str, size: [f64; 2]) -> Command {
        let full = self.full.contains_key(surface);
        let own_size = !full && self.loose.contains(surface);
        let fills = if full {
            ToplevelState::Fullscreen
        } else {
            ToplevelState::Maximized
        };
        let mut states = Vec::new();
        if !own_size {
            states.push(fills);
        }
        if self.lit_window.as_deref() == Some(surface) {
            states.push(ToplevelState::Activated);
        }
        if own_size {
            return Command::Configure {
                surface: surface.into(),
                size: None,
                states,
            };
        }
        self.asked_sizes.insert(surface.into(), size);
        sized(surface, size, states)
    }

    /// Tells the window that has the keyboard that it is the active one, and
    /// the one before that it is not: a program draws itself pale without.
    /// The size is the one it was asked for last, which its buffer may not
    /// have yet. A window on its way to a face has the size of the face.
    pub(crate) fn light_the_window(&mut self) -> Result<(), ClientError> {
        let typed = self.core_focus.as_ref().filter(|_| self.keys_with_pane());
        let now = typed.filter(|s| self.own_window(s)).cloned();
        if now == self.lit_window {
            return Ok(());
        }
        let before = std::mem::replace(&mut self.lit_window, now.clone());
        let mut commands = Vec::new();
        for surface in [before, now].into_iter().flatten() {
            let pane = |p: &Pane| p.attached && p.window() == Some(&surface);
            let at = self.panes.iter().position(pane);
            if let Some(i) = at.filter(|i| self.lands_now(*i).is_none()) {
                let asked = self.asked_sizes.get(&surface).copied();
                let size = asked.unwrap_or(self.panes[i].size);
                commands.push(self.asks_to_fill(&surface, size));
            }
        }
        self.rt.conn.try_apply(commands).map(drop)
    }

    /// Gives the pane `i` a size, and its window with it.
    pub(crate) fn size_pane(&mut self, i: usize, size: [f64; 2]) -> Result<(), ClientError> {
        self.panes[i].size = size;
        let pane = &self.panes[i];
        let mut commands = self.placed(pane);
        let window = (pane.window().filter(|_| pane.attached)).map(str::to_owned);
        if let Some(surface) = window {
            commands.push(self.asks_to_fill(&surface, size));
            if self.flown.as_ref().is_some_and(|f| f.surface == surface) {
                commands.push(self.snap_place(size, &surface));
            }
        }
        commands.extend(self.note_words(Some(i))?);
        self.rt.conn.apply(commands)?;
        self.make_room(i, Some(self.shows_at(i)))?;
        self.frame()
    }

    /// Removes a pane; its window gets a close request, so a program with
    /// unsaved state can ask the user first (F13). The window of another
    /// flavor's owner gets it through `node.requested`. The pane goes
    /// when the window does: a window that refuses stays a pane.
    pub(crate) fn remove_pane(&mut self, i: usize) -> Result<(), ClientError> {
        if self.panes[i].taken {
            let surface = self.panes[i].source.clone();
            return self.forget(&surface);
        }
        let Some(surface) = self.panes[i].window().map(String::from) else {
            let pane = self.panes.remove(i);
            self.burnt.remove(&pane.node());
            self.rt.conn.apply(pane.remove().into())?;
            if let Content::Manager { manager } = &pane.content {
                self.end_manager(manager);
            }
            let note = matches!(pane.content, Content::Note { .. });
            if self
                .flown
                .as_ref()
                .is_some_and(|f| (f.plugin.is_some() || note) && f.surface == pane.source)
            {
                return self.fly_out();
            }
            return self.frame();
        };
        if let Some(err) = self.rt.conn.try_apply(vec![Command::Close { surface }])? {
            crate::log::log_warn!("chora-construct: close: {err}");
        }
        Ok(())
    }

    /// The group of the space with the fog, the panes and the look rect,
    /// on the screen root of the output, at its size and below the voice HUD
    /// there, whichever of them came first; the windows stay.
    /// As a flavor, it claims the output, so that new windows come to it
    /// also beside another window manager (D55).
    #[allow(clippy::too_many_lines, reason = "one node after the other")]
    pub(crate) fn build(&mut self) -> Result<(), ClientError> {
        let Some(output) = &self.output else {
            return Ok(());
        };
        if !self.active {
            return Ok(());
        }
        let [w, h] = output.size.map(f64::from);
        let was = [self.lens.w, self.lens.h];
        self.lens = Lens::new(w, h);
        let root = overlay_id(&output.name);
        let below = Command::Move {
            id: NAME.into(),
            parent: Some(root.clone()),
            index: Some(0),
        };
        let mut commands = Vec::new();
        match self.rt.conn.query(&format!("id:{NAME}"))?.first() {
            None => {
                commands = space_nodes(&self.fog_shader, &root);
                if self.keys_elsewhere {
                    commands.retain(|c| !matches!(c, Command::FocusNode { .. }));
                }
                commands.push(below);
                self.walk_keys = true;
                if !self.glass.plain {
                    commands.push(create(
                        FOCUS,
                        NodeKind::Shader,
                        PANES,
                        PropsUpdate {
                            shader: Some(self.glow_shader.clone()),
                            visible: Some(false),
                            input: Some(InputMode::Pass),
                            ..PropsUpdate::default()
                        },
                    ));
                }
                self.sent = None;
                self.glow = None;
                self.backs.clear();
                commands.extend(self.styled().groups(NAME));
                self.labels.clear();
                self.sheets.clear();
                self.start_card = crate::start::State::default();
            }
            Some(node) if node.parent.as_deref() != Some(root.as_str()) => {
                commands.push(below);
            }
            Some(_) => {}
        }
        commands.extend(self.sized(output));
        commands.extend(self.fit_the_output(was));
        commands.extend(self.panes.iter().flat_map(|p| self.placed(p)));
        commands.extend(self.launcher_place());
        self.rt.conn.apply(commands)?;
        self.draw_modes()?;
        self.draw_sheet(false)?;
        self.frame()
    }

    /// The claim and the sizes of the nodes of the space for the lens, on
    /// `output`.
    pub(crate) fn sized(&self, output: &OutputInfo) -> [Command; 5] {
        let [w, h] = output.size.map(f64::from);
        let [x, y] = output.position.map(f64::from);
        let claim = (!self.overlay).then_some([x, y, w, h]);
        [
            update(
                NAME,
                PropsUpdate {
                    claim: Some(claim),
                    ..PropsUpdate::default()
                },
            ),
            update(
                SKY,
                PropsUpdate {
                    size: Some([w, h]),
                    ..PropsUpdate::default()
                },
            ),
            update(
                FOG,
                PropsUpdate {
                    size: Some([w / self.fog_scale, h / self.fog_scale]),
                    transform: Some(Transform::scale(self.fog_scale, self.fog_scale, 1.0)),
                    ..PropsUpdate::default()
                },
            ),
            update(
                LOOK,
                PropsUpdate {
                    size: Some([w, h]),
                    ..PropsUpdate::default()
                },
            ),
            update(
                SPACE,
                PropsUpdate {
                    size: Some([w, h]),
                    perspective: Some(Some(self.lens.focal)),
                    ..PropsUpdate::default()
                },
            ),
        ]
    }

    /// After the output, of the size `was` before, got another one: each
    /// window that filled it is asked for the new size, the camera in a pane
    /// or on its way into one goes where that pane shows at 1:1 now, and
    /// the window that it is in stands in the middle.
    fn fit_the_output(&mut self, was: [f64; 2]) -> Vec<Command> {
        let now = [self.lens.w, self.lens.h];
        let same = |a: [f64; 2], b: [f64; 2]| follows_buffer(a, b).is_none();
        if same(was, now) {
            return Vec::new();
        }
        let rests = &self.rests;
        for (surface, before) in &mut self.full {
            if same(*before, was) && rests.screen_with(surface).is_none() {
                *before = now;
            }
        }
        let mut commands = Vec::new();
        for i in 0..self.panes.len() {
            let name = self.panes[i].name.clone();
            if let Some(size) = (self.size_off_the_seat(&name)).filter(|size| same(**size, was)) {
                *size = now;
            }
            let pane = &self.panes[i];
            if let Some(surface) = pane.window().map(str::to_owned)
                && pane.attached
                && same(pane.size, was)
                && self.rests.screen_with(&surface).is_none()
            {
                commands.push(self.asks_to_fill(&surface, now));
                self.panes[i].size = now;
            }
        }
        let inside = self.inside();
        let Some(pane) = (self.panes.iter()).find(|p| inside.as_ref() == Some(&p.source)) else {
            return commands;
        };
        let (at, yaw) = (self.seat_at_rest(&pane.name)).unwrap_or((pane.at, pane.yaw));
        let to = space::fly_in(&self.lens, at, yaw);
        if self.flown.as_ref().is_some_and(|flown| flown.attached) {
            commands.push(self.snap_place(pane.size, &pane.source));
        }
        if self.flown.is_some() {
            self.pose = to;
        } else if let Some(glide) = self.glide.as_mut() {
            glide.to = to;
        }
        commands
    }

    /// A unique label from `base`: the app id or title of a window, or
    /// the scene of a plugin pane, with `-2`, `-3` and on after it.
    pub(crate) fn label(&self, base: &str) -> String {
        unique(base, |n| self.panes.iter().any(|p| p.name == n))
    }

    /// The place of its file, or of a new pane of `size`: a free seat of the
    /// cylinder ahead; while a cube stands back, the nearest free slot beside
    /// it (`free_slot`); else in the view (C7), with `force` ahead also when
    /// the view is full.
    pub(crate) fn place(
        &mut self,
        at: Option<[f64; 2]>,
        size: [f64; 2],
        force: bool,
    ) -> Option<[f64; 2]> {
        if let Some(at) = at {
            return Some(at);
        }
        if let Some(seat) = self.seat_ahead() {
            return Some(self.seat_place(seat).0);
        }
        if let Some(slot) = self.new_slot(size) {
            return Some(slot);
        }
        self.in_view(size, force)
    }

    /// A free place for a pane of `size` in the view, with `force` ahead
    /// also when the view is full: clear of the panes and the free seats.
    pub(crate) fn in_view(&self, size: [f64; 2], force: bool) -> Option<[f64; 2]> {
        let distance = self.pane_distance();
        let mut others: Vec<_> = self.panes.iter().map(|p| (p.at, p.size, p.yaw)).collect();
        others.extend(self.free_seats());
        let stand = self.stand();
        space::place(&self.lens, &stand, distance, size, &others).or_else(|| {
            let widths: Vec<_> = others.iter().map(|(at, size, _)| (*at, size[0])).collect();
            force.then(|| space::beside(&self.lens, &stand, distance, size[0], &widths))
        })
    }

    /// The yaw of a new pane at `at`: its file's, else facing the camera.
    pub(crate) fn yaw_at(&self, file: Option<&PaneFile>, at: [f64; 2]) -> f64 {
        let stand = self.stand();
        (file.and_then(|f| f.yaw)).unwrap_or_else(|| space::facing([stand.x, stand.z], at))
    }

    /// The look that the panes have now, or the look of no focus before
    /// the first frame.
    pub(crate) fn current_look(&self) -> PaneLook {
        self.sent.clone().unwrap_or_else(|| self.pane_look(None))
    }

    /// The effect of a pane and the uniforms of its mirror image for
    /// `look`.
    pub(crate) fn pane_effects(&self, pane: &Pane, look: &PaneLook) -> [Command; 2] {
        let focused = look.focus.as_deref() == Some(pane.name.as_str());
        [
            update(
                &pane.node(),
                PropsUpdate {
                    effects: Some(vec![pane_effect(&self.pane_shader, look, focused)]),
                    ..PropsUpdate::default()
                },
            ),
            update(
                &pane.mirror(),
                PropsUpdate {
                    uniforms: Some(mirror_uniforms(
                        pane.reads(),
                        look,
                        (PANE_FEATHER, PANE_FALL),
                    )),
                    ..PropsUpdate::default()
                },
            ),
        ]
    }

    /// The size and the transform of a pane, of its mirror image and of
    /// the shader node of its source, after a move or a resize.
    pub(crate) fn placed(&self, pane: &Pane) -> Vec<Command> {
        let lifting = (self.lifts.get(&pane.name))
            .is_some_and(|lift| lift.lands || chora_kit::clock::now() < lift.until());
        self.placed_with(pane, lifting)
    }

    /// As [`Self::placed`], with no transform of the pane and its mirror image while `lifting`: the
    /// lift places them itself.
    pub(crate) fn placed_with(&self, pane: &Pane, lifting: bool) -> Vec<Command> {
        let mirror = mirror_size(pane.size);
        let k = pane.size[0] / mirror[0];
        let at = |model| (!lifting).then(|| Transform::from_matrix(model));
        let mut commands = vec![
            update(
                &pane.node(),
                PropsUpdate {
                    size: Some(pane.size),
                    transform: at(space::pane_model(pane.at, pane.size, pane.yaw)),
                    ..PropsUpdate::default()
                },
            ),
            update(
                &pane.mirror(),
                PropsUpdate {
                    size: Some(mirror),
                    transform: at(space::mirror_model(
                        &self.lens, pane.at, pane.size, pane.yaw, k,
                    )),
                    ..PropsUpdate::default()
                },
            ),
        ];
        let words = matches!(pane.content, Content::Note { .. }).then(|| pane.source.clone());
        for node in words.into_iter().chain(pane.texture()) {
            commands.push(update(
                &node,
                PropsUpdate {
                    size: Some(pane.size),
                    ..PropsUpdate::default()
                },
            ));
        }
        commands
    }

    /// Answers a request of another client for the window of a pane
    /// (D58): `close` closes the window; `update` with an opacity of 0
    /// hides the pane with its mirror image and label, any other opacity
    /// shows them again.
    pub(crate) fn requested(
        &mut self,
        surface: &str,
        action: &str,
        args: &serde_json::Value,
    ) -> Result<(), ClientError> {
        if action == "close" {
            return self.rt.conn.apply(vec![Command::Close {
                surface: surface.into(),
            }]);
        }
        let Some(opacity) = args.get("opacity").and_then(serde_json::Value::as_f64) else {
            return Ok(());
        };
        let Some(pane) = self.panes.iter().find(|p| p.window() == Some(surface)) else {
            return Ok(());
        };
        let hidden = opacity <= 0.0;
        let nodes = [pane.node(), pane.mirror()];
        if hidden {
            self.vanished.insert(surface.into());
        } else {
            self.vanished.remove(surface);
        }
        let commands: Vec<Command> = nodes
            .iter()
            .map(|id| {
                update(
                    id,
                    PropsUpdate {
                        opacity: Some(opacity),
                        ..PropsUpdate::default()
                    },
                )
            })
            .collect();
        self.rt.conn.apply(commands)?;
        self.frame()
    }

    /// Answers a request of another client for a node of the construct:
    /// for the window of a pane (`requested`), or for the opacity of a
    /// pane of the scene (`pane_requested`).
    pub(crate) fn node_request(
        &mut self,
        node: &str,
        action: &str,
        args: &serde_json::Value,
    ) -> Result<(), ClientError> {
        if self.own_window(node) {
            return self.requested(node, action, args);
        }
        if action == "update" && burnable(node) {
            return self.pane_requested(node, args);
        }
        Ok(())
    }

    /// Answers a request of another client for the opacity of a pane of
    /// the scene (D58, dm-3: a burn of an effects plugin): a face of the
    /// cube with its mirror image and, for the first face, the edges; a
    /// window that floats on a face; a card of a cylinder; a pane of a window
    /// in the space as its window would; the pane of a window manager or
    /// of a plugin with its mirror image. 0 hides, any other value shows.
    pub(crate) fn pane_requested(
        &mut self,
        node: &str,
        args: &serde_json::Value,
    ) -> Result<(), ClientError> {
        let Some(opacity) = args.get("opacity").and_then(serde_json::Value::as_f64) else {
            return Ok(());
        };
        if let Some(window) = (self.panes.iter())
            .find(|p| p.node() == node)
            .and_then(|p| p.window().map(str::to_owned))
        {
            return self.requested(&window, "update", args);
        }
        if opacity <= 0.0 {
            self.burnt.insert(node.to_owned());
        } else {
            self.burnt.remove(node);
        }
        let mut ids = vec![node.to_owned()];
        if let Some(face) = crate::cube::face_index(node) {
            ids.push(crate::cube::mirror_id(face));
            if face == 0 {
                ids.extend(crate::cube::EDGES.map(str::to_owned));
            }
        } else if let Some(pane) = self.panes.iter().find(|p| p.node() == node) {
            ids.push(pane.mirror());
        } else if node.starts_with(crate::cylinder::CARD) {
            ids.push(crate::cylinder::mirror(node));
        }
        let commands: Vec<Command> = ids
            .iter()
            .map(|id| {
                update(
                    id,
                    PropsUpdate {
                        opacity: Some(opacity),
                        ..PropsUpdate::default()
                    },
                )
            })
            .collect();
        self.rt.conn.apply(commands)?;
        self.frame()
    }

    /// Whether another client hid the window of pane `k` (D58).
    pub(crate) fn vanished_pane(&self, k: usize) -> bool {
        self.panes.get(k).is_some_and(|p| self.vanished_at(p))
    }

    /// Whether a pane does not show: another client hid its window, or the
    /// pane of a window manager or of a plugin (D58), or its window has no
    /// buffer yet, or it still shows on the plane it is pulled from.
    pub(crate) fn vanished_at(&self, pane: &Pane) -> bool {
        pane.window()
            .is_some_and(|w| self.vanished.contains(w) || self.waits(w))
            || self.burnt.contains(&pane.node())
    }

    /// Whether a pane shows whole, so that its label and the glow of the
    /// focus show with it: it does not fade in any more.
    pub(crate) fn shows_whole(&self, k: usize) -> bool {
        let comes = |p: &Pane| p.window().is_some_and(|w| self.comes.contains_key(w));
        !self.vanished_pane(k) && !self.panes.get(k).is_some_and(comes)
    }

    /// One step of the panes that fade in over the time of a surface
    /// (docs/construct-style.md, rule 24). No animation of the core: the
    /// frames of the camera update both nodes, and an update ends the
    /// animation of its node.
    pub(crate) fn step_comes(&mut self) -> Result<(), ClientError> {
        let mut commands = Vec::new();
        for (surface, start) in std::mem::take(&mut self.comes) {
            let ms = chora_kit::clock::since(start).as_secs_f64() * 1000.0;
            let share = (ms / chora_kit::glass::APPEAR_MS).min(1.0);
            let pane = self.panes.iter().find(|p| p.window() == Some(&surface));
            let Some(pane) = pane.filter(|p| !self.vanished_at(p)) else {
                continue;
            };
            commands.extend(faded(pane, crate::camera::ease(share)));
            if share < 1.0 {
                self.comes.insert(surface, start);
            }
        }
        self.frame_with(commands)
    }

    /// Whether the pane of a window waits: for its first buffer, or for
    /// the plane that holds the place of the window in a pull.
    fn waits(&self, surface: &str) -> bool {
        self.unfilled.iter().any(|s| s == surface)
            || (self.held_plane.as_ref()).is_some_and(|(_, held)| held.surface == surface)
    }

    /// The nodes of a new pane: its mirror image, a shader node that reads
    /// its source; and the pane, a group with the effect pane.frag in the
    /// camera group of the 3D context. The group holds the window of the
    /// construct itself, which takes the input through the ray of the
    /// core, or else a shader node that shows the source through a node
    /// texture, or the card of a note. Both are clear while the window has
    /// no buffer.
    pub(crate) fn pane_nodes(&self, pane: &Pane) -> Vec<Command> {
        let look = self.current_look();
        let focused = look.focus.as_deref() == Some(pane.name.as_str());
        let mirror = mirror_size(pane.size);
        let k = pane.size[0] / mirror[0];
        let clear = (pane.window().is_some_and(|w| self.waits(w))).then_some(0.0);
        let mut commands = vec![
            create(
                &pane.mirror(),
                NodeKind::Shader,
                MIRRORS,
                PropsUpdate {
                    opacity: clear,
                    size: Some(mirror),
                    shader: Some(self.mirror_shader.clone()),
                    uniforms: Some(mirror_uniforms(
                        pane.reads(),
                        &look,
                        (PANE_FEATHER, PANE_FALL),
                    )),
                    transform: Some(Transform::from_matrix(space::mirror_model(
                        &self.lens, pane.at, pane.size, pane.yaw, k,
                    ))),
                    ..PropsUpdate::default()
                },
            ),
            create(
                &pane.node(),
                NodeKind::Group,
                PANES,
                PropsUpdate {
                    opacity: clear,
                    size: Some(pane.size),
                    effects: Some(vec![pane_effect(&self.pane_shader, &look, focused)]),
                    transform: Some(Transform::from_matrix(space::pane_model(
                        pane.at, pane.size, pane.yaw,
                    ))),
                    ..PropsUpdate::default()
                },
            ),
        ];
        if let Content::Note { title, text } = &pane.content {
            commands.extend(crate::note::nodes(&self.styled(), pane, [title, text]));
        } else if let Some(node) = pane.texture() {
            commands.push(create(
                &node,
                NodeKind::Shader,
                &pane.node(),
                PropsUpdate {
                    size: Some(pane.size),
                    shader: Some(self.source_shader.clone()),
                    uniforms: Some(BTreeMap::from([("win".into(), pane.reads())])),
                    forward: pane.forwards(),
                    ..PropsUpdate::default()
                },
            ));
        }
        commands
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_neighbour_in_the_walk_keeps_its_colours_and_a_far_pane_still_fades() {
        let dark_terminal = 0.14_f64;
        let fog = 0.93_f64;
        for far in [0.0, 0.2, 0.36, 0.5] {
            let seen = dark_terminal + (fog - dark_terminal) * haze_at(far, HAZE[2]);
            assert!(seen <= dark_terminal + 0.01, "far {far}: grey {seen}");
        }
        assert!(
            haze_at(1.0, HAZE[2]) > 0.6,
            "at the leash radius it is mostly fog"
        );
        assert!(
            haze_at(0.7, HAZE[2]) < haze_at(1.0, HAZE[2]),
            "it grows with the distance"
        );
    }
}
