//! The camera and navigation: walk, look, glide, fly in, snap into a
//! window, fly out, and the pane under a point.

use super::{
    Action, ClientError, Command, Construct, Content, FLY_MS, FLY_OUT_MS, FRONT, Flown, Glide,
    Grab, LOOK, LOOK_RATE, Own, Pane, Pose, PropsUpdate, RpcError, STEP, STEP_MS, System, TURN,
    Value, json, space, stride, update,
};
use chora_kit::wm::focus;
use chora_scene::Binding;

/// The surface that the camera is in or on its way into.
pub(crate) fn window_flown_into<'a>(
    flown: Option<&'a Flown>,
    glide: Option<&'a Glide>,
) -> Option<&'a str> {
    let into = flown.or_else(|| glide.and_then(|g| g.into.as_ref()));
    into.map(|f| f.surface.as_str())
}

/// Whether a window handed over takes the camera: not while the user is
/// in a window.
pub(crate) fn takes_the_camera(inside: Option<&str>) -> bool {
    inside.is_none()
}

/// Turns the pose by a drag of `dx`, `dy`, and a running glide with it,
/// so that a walk during the drag goes on. Only the yaw and the pitch
/// change. The drag grabs the world: the scene follows the hand, as the
/// cube does.
pub(crate) fn turn(pose: &mut Pose, glide: Option<&mut Glide>, dx: f64, dy: f64) {
    let by = |p: &mut Pose| {
        p.yaw -= dx * LOOK_RATE;
        p.pitch = (p.pitch + dy * LOOK_RATE).clamp(-1.2, 1.2);
    };
    by(pose);
    if let Some(glide) = glide {
        by(&mut glide.from);
        by(&mut glide.to);
    }
}

/// A place moved by `right` and `ahead` as a camera that looks
/// `forward` sees them.
pub(crate) fn moved(at: [f64; 2], [fx, fz]: [f64; 2], right: f64, ahead: f64) -> [f64; 2] {
    [
        at[0] + fx * ahead + fz * right,
        at[1] + fz * ahead - fx * right,
    ]
}

/// The eased share of a glide after `k` of its time.
pub(crate) fn ease(k: f64) -> f64 {
    1.0 - (1.0 - k).powi(3)
}

/// The share of a glide of `camera.glide` after `k` of its time: slow at
/// both ends.
pub(crate) fn ease_in_out(k: f64) -> f64 {
    k * k * k * (k * (k * 6.0 - 15.0) + 10.0)
}

/// The share of the way that a flight is at after `k` of its time. A
/// flight into or out of a pane keeps the pane growing or shrinking by the
/// same factor in each frame, as a flight of constant speed in the
/// picture: `zoom` is the factor of the whole flight and whether it is the
/// fly-in (co-95). Else the flight is eased in and out, or only out.
pub(crate) fn share(zoom: Option<(f64, bool)>, smooth: bool, k: f64) -> f64 {
    let e = ease_in_out(k);
    match zoom {
        Some((rho, true)) => 1.0 - (rho.powf(1.0 - e) - 1.0) / (rho - 1.0),
        Some((rho, false)) => (rho.powf(e) - 1.0) / (rho - 1.0),
        None if smooth => e,
        None => ease(k),
    }
}

/// The place for a curve round the circle of `radius` about `centre`, if
/// the straight way from `from` to `to` comes nearer to the centre than
/// that: out on the side of the nearest point, as far as the curve through
/// it keeps three quarters of the radius from the centre (the corners of a
/// cube reach 1.41 times its faces), at most eight radii out.
pub(crate) fn detour(
    from: [f64; 2],
    to: [f64; 2],
    centre: [f64; 2],
    radius: f64,
) -> Option<[f64; 2]> {
    let way = [to[0] - from[0], to[1] - from[1]];
    let length = way[0].hypot(way[1]);
    let t = ((centre[0] - from[0]) * way[0] + (centre[1] - from[1]) * way[1]) / length.powi(2);
    let near = [
        from[0] + way[0] * t.clamp(0.0, 1.0),
        from[1] + way[1] * t.clamp(0.0, 1.0),
    ];
    let out = [near[0] - centre[0], near[1] - centre[1]];
    let gap = out[0].hypot(out[1]);
    if !length.is_finite() || length < f64::EPSILON || gap >= radius {
        return None;
    }
    let side = if gap < f64::EPSILON {
        [-way[1] / length, way[0] / length]
    } else {
        [out[0] / gap, out[1] / gap]
    };
    let via = |radii: f64| {
        [
            centre[0] + side[0] * radii * radius,
            centre[1] + side[1] * radii * radius,
        ]
    };
    let clearance = |via: [f64; 2]| {
        (0..=32)
            .map(|n| f64::from(n) / 32.0)
            .map(|s| {
                let at = |a: f64, v: f64, b: f64| {
                    (1.0 - s).powi(2) * a + 2.0 * (1.0 - s) * s * v + s.powi(2) * b
                };
                (at(from[0], via[0], to[0]) - centre[0])
                    .hypot(at(from[1], via[1], to[1]) - centre[1])
            })
            .fold(f64::MAX, f64::min)
    };
    let radii = (4..=16)
        .map(|n| f64::from(n) / 2.0)
        .find(|r| clearance(via(*r)) >= 0.75 * radius)
        .unwrap_or(8.0);
    Some(via(radii))
}

/// The taps of the modifier `Super` alone, which a window in a pane does
/// not get either: without them the press of Super reaches the window
/// before each swallowed chord. Another modifier swallows nothing, as in
/// `chora_kit::swallow`.
pub(crate) fn lone_taps(modifier: &str) -> Vec<String> {
    if modifier != "Super" {
        return Vec::new();
    }
    vec!["Super+Super_L".into(), "Super+Super_R".into()]
}

/// The pane nearest the middle of the view, in front of the camera and
/// on the output: a pane out of sight is no pane ahead, so a key never
/// acts on a pane that is not there to see.
pub(crate) fn ahead(panes: &[Pane], lens: &space::Lens, pose: &Pose, far: f64) -> Option<usize> {
    let [fx, fz] = pose.forward();
    (panes.iter().enumerate())
        .filter(|(_, p)| space::sight(lens, pose, p.spot(), far) == "shown")
        .filter_map(|(i, p)| {
            let (dx, dz) = (p.at[0] - pose.x, p.at[1] - pose.z);
            let cos = (dx * fx + dz * fz) / dx.hypot(dz).max(f64::EPSILON);
            (cos > 0.3).then_some((i, cos))
        })
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(i, _)| i)
}

/// The flight into a pane that `glide` is on, taken out of it; a glide
/// that goes nowhere into a pane stays.
pub(crate) fn take_flight(glide: &mut Option<Glide>) -> Option<Flown> {
    glide.take_if(|g| g.into.is_some()).and_then(|g| g.into)
}

impl Construct {
    /// The leash radius: the construct file's, or the settings'.
    pub(crate) fn radius(&self) -> f64 {
        self.radius
            .unwrap_or(self.settings.value.radius * self.room_scale())
    }

    /// How far ahead of the person a new pane goes.
    pub(crate) fn pane_distance(&self) -> f64 {
        self.settings.value.pane_distance * self.room_scale()
    }

    /// The settings measure the space for an output of 1280; a pane is as
    /// wide as the output, so a wider one has as much more room and as
    /// much longer steps, and a pane there takes the same part of the
    /// view. Of several screens the widest counts, whichever is in use.
    fn room_scale(&self) -> f64 {
        let own = self.output.as_ref().map_or(0.0, |o| f64::from(o.size[0]));
        let wide = self.lens.w.max(own).max(self.rests.widest());
        (wide / 1280.0).max(1.0)
    }

    /// Whether the camera is in a pane or on its way into one.
    pub(crate) fn in_pane(&self) -> bool {
        self.flown.is_some() || self.flying_into()
    }

    /// Where the person stands: the pose to go back to while the camera
    /// is in a pane or on its way into one, or looks at all windows at
    /// once, else the end of its way. A new
    /// pane is placed from there, so that it stands beside the others and
    /// not out in the space from the pose inside a pane (co-86).
    pub(crate) fn stand(&self) -> Pose {
        let gliding_in = self.glide.as_ref().and_then(|g| g.into.as_ref());
        let flown = self.flown.as_ref().or(gliding_in).map(|f| f.back);
        flown
            .or_else(|| self.overview.as_ref().map(|o| o.back))
            .unwrap_or_else(|| self.target())
    }

    /// Whether the keyboard is with the window of a pane: the camera is
    /// in the pane or on its way into one, or a press on the pane in the
    /// walk gave its window the keyboard where the pane stands. Either way
    /// the construct holds its chords for that window (`regrab`).
    pub(crate) fn keys_with_pane(&self) -> bool {
        let pressed = (self.core_focus.as_deref()).is_some_and(|f| self.own_window(f));
        self.in_pane() || (pressed && !self.walk_keys)
    }

    /// The pane whose window has the keyboard where it stands in the
    /// walk: the keys of the walk type into it.
    pub(crate) fn typed_into(&self) -> Option<usize> {
        let types = !self.in_pane() && self.cube.is_none() && self.keys_with_pane();
        let window = self.core_focus.as_deref().filter(|_| types)?;
        (self.panes.iter()).position(|p| p.window() == Some(window))
    }

    /// The command that gives the keyboard to the look node of the walk,
    /// which notes that no window of a pane has it any more.
    pub(crate) fn keys_to_the_walk(&mut self) -> Command {
        self.walk_keys = true;
        Command::FocusNode {
            node: Some(LOOK.into()),
        }
    }

    /// Whether the camera glides into a pane.
    pub(crate) fn flying_into(&self) -> bool {
        self.glide.as_ref().is_some_and(|g| g.into.is_some())
    }

    /// The target of the walk: the end of the glide, or the pose.
    pub(crate) fn target(&self) -> Pose {
        self.glide.as_ref().map_or(self.pose, |g| g.to)
    }

    /// Starts a flight of the camera. One to another place ends a step of
    /// the walk that still runs, which would take the goal along; a turn
    /// goes on with it.
    pub(crate) fn glide_to(&mut self, to: Pose, ms: f64, into: Option<Flown>) {
        let from = self.target();
        if into.is_some() || (to.x - from.x).hypot(to.z - from.z) > 1e-6 {
            self.stride = None;
        }
        self.overview = None;
        self.glide = Some(Glide {
            from: self.pose,
            to,
            start: chora_kit::clock::now(),
            ms,
            into,
            smooth: false,
            zoom: None,
            via: None,
        });
    }

    /// Shapes the glide of a flight into or out of a pane (co-95): the
    /// share follows the picture of the pane, and the way bends round
    /// the cube when the straight way would cross it.
    pub(crate) fn shape_flight(&mut self, flying_in: bool) {
        let focal = self.lens.focal;
        let round = self.cube.as_ref().map(super::cube::Host::round);
        let Some(glide) = self.glide.as_mut() else {
            return;
        };
        let (from, to) = ([glide.from.x, glide.from.z], [glide.to.x, glide.to.z]);
        let rho = (focal + (to[0] - from[0]).hypot(to[1] - from[1])) / focal;
        glide.zoom = (rho > 1.0 + 1e-6).then_some((rho, flying_in));
        glide.via = round.and_then(|(centre, reach)| detour(from, to, centre, focal + reach));
    }

    /// `camera.glide`: flies the camera to a pose in `ms` milliseconds,
    /// slow at its start and at its end; the place stays on the leash.
    pub(crate) fn glide_smoothly(&mut self, to: Pose, ms: f64) -> Result<(), RpcError> {
        if self.flown.is_some() {
            return Err(RpcError::rejected("the camera is in a pane; fly out first"));
        }
        self.stride = None;
        let finite = [to.x, to.z, to.yaw, to.pitch, ms]
            .iter()
            .all(|v| v.is_finite());
        if !finite || !(0.0..=60_000.0).contains(&ms) {
            return Err(RpcError::invalid_params(
                "x, z, yaw and pitch are numbers, and ms is 0 to 60000",
            ));
        }
        let [x, z] = space::leash([0.0; 2], [to.x, to.z], self.radius());
        let to = Pose {
            x,
            z,
            pitch: to.pitch.clamp(-1.2, 1.2),
            ..to
        };
        self.overview = None;
        self.glide = Some(Glide {
            from: self.pose,
            to,
            start: chora_kit::clock::now(),
            ms: ms.max(1.0),
            into: None,
            smooth: true,
            zoom: None,
            via: None,
        });
        Ok(())
    }

    pub(crate) fn act(&mut self, action: Own) {
        let mut t = self.target();
        match action {
            Own::Forward => return self.walk(STEP, 0.0),
            Own::Back => return self.walk(-STEP, 0.0),
            Own::Left => return self.walk(0.0, -STEP),
            Own::Right => return self.walk(0.0, STEP),
            Own::TurnLeft => t.yaw -= TURN,
            Own::TurnRight => t.yaw += TURN,
            Own::LookUp => t.pitch = (t.pitch + TURN).min(1.2),
            Own::LookDown => t.pitch = (t.pitch - TURN).max(-1.2),
            Own::Home => {
                let yaw = self.first_place().map_or(0.0, |[x, z]| x.atan2(z));
                let floor = Pose {
                    x: 0.0,
                    z: 0.0,
                    yaw,
                    pitch: 0.0,
                    y: 0.0,
                };
                let home = (self.cube.as_ref()).map_or(floor, |cube| cube.overlook(&self.lens));
                self.stride = None;
                return self.glide_to(home, FLY_MS, None);
            }
            Own::Windows
            | Own::NextWindow
            | Own::PreviousWindow
            | Own::Cube
            | Own::Cylinder
            | Own::Overview
            | Own::Labels
            | Own::NextScreen
            | Own::PreviousScreen
            | Own::ToNextScreen => return,
            Own::FlyIn => {
                if let Some(i) = self.pane_ahead()
                    && let Err(err) = self.fly_in(i)
                {
                    crate::log::log_warn!("chora-construct: the fly-in: {err}");
                }
                return;
            }
        }
        self.glide_to(t, STEP_MS, None);
    }

    /// Where the first thing in the space stands: a pane, or the cylinder
    /// that it sits on, else a cylinder.
    fn first_place(&self) -> Option<[f64; 2]> {
        let pane = self.panes.first();
        let ring = pane.map_or(self.cylinders.first(), |p| self.cylinder_of(&p.name));
        ring.map(crate::cylinder::Cylinder::centre)
            .or_else(|| pane.map(|p| p.at))
    }

    /// A walk key went down: one pane step in a tap, more while it is
    /// held. A repeat of the key that is down changes nothing.
    pub(crate) fn stride_press(&mut self, key: &str, action: Own) {
        let (ahead, aside) = match action {
            Own::Forward => (1.0, 0.0),
            Own::Back => (-1.0, 0.0),
            Own::Left => (0.0, -1.0),
            Own::Right => (0.0, 1.0),
            _ => return,
        };
        if self.in_pane() {
            return;
        }
        if self
            .stride
            .as_ref()
            .is_some_and(|s| s.held() && s.key == key)
        {
            return;
        }
        let now = chora_kit::clock::now();
        let from = self
            .stride
            .as_ref()
            .map_or([self.pose.x, self.pose.z], |s| s.at(now).0);
        let [fx, fz] = self.pose.forward();
        let dir = [fx * ahead + fz * aside, fz * ahead - fx * aside];
        let dir = dir.map(|part| part * self.room_scale());
        self.stride = Some(stride::Stride::new(key, dir, from, now));
    }

    /// A walk key went up.
    pub(crate) fn stride_release(&mut self, key: &str) {
        if let Some(stride) = self.stride.as_mut().filter(|s| s.key == key) {
            let now = chora_kit::clock::now();
            stride.release(now);
            if stride.walks(now) {
                self.strip_goes();
            }
        }
    }

    /// One frame of the walk: the place of the camera on the leash.
    pub(crate) fn step_stride(&mut self) -> Result<(), ClientError> {
        if let Some(stride) = self.stride.as_mut() {
            stride.expire(chora_kit::clock::now());
        }
        let Some((key, held)) = self.stride.as_ref().map(|s| (s.key.clone(), s.held())) else {
            return Ok(());
        };
        if held && (self.help || self.list.is_some() || self.in_pane()) {
            self.stride_release(&key);
        }
        let Some(stride) = &self.stride else {
            return Ok(());
        };
        let (at, done) = stride.at(chora_kit::clock::now());
        let radius = self.radius();
        let length = at[0].hypot(at[1]);
        let at = if length > radius {
            [at[0] * radius / length, at[1] * radius / length]
        } else {
            at
        };
        [self.pose.x, self.pose.z] = at;
        if let Some(glide) = self.glide.as_mut().filter(|g| g.into.is_none()) {
            for pose in [&mut glide.from, &mut glide.to] {
                [pose.x, pose.z] = at;
            }
        }
        if done {
            self.stride = None;
        }
        if self.glide.is_some() {
            return Ok(());
        }
        if done {
            self.frame()
        } else {
            self.camera_frame()
        }
    }

    /// Walks `ahead` forward and `aside` to the right, on the leash.
    pub(crate) fn walk(&mut self, ahead: f64, aside: f64) {
        if self.flown.is_some() {
            return;
        }
        let [ahead, aside] = [ahead, aside].map(|part| part * self.room_scale());
        let mut t = self.target();
        let [fx, fz] = t.forward();
        let step = [fx * ahead + fz * aside, fz * ahead - fx * aside];
        [t.x, t.z] = space::leash([t.x, t.z], step, self.radius());
        self.glide_to(t, STEP_MS, None);
    }

    /// A drag looks around: sideways turns, up and down tilts. It turns
    /// by the move since the last event and keeps the place, so a walk
    /// during the drag stays.
    pub(crate) fn look(&mut self, p: [f64; 2]) -> Result<(), ClientError> {
        let Some(drag) = &mut self.drag else {
            return Ok(());
        };
        let (dx, dy) = (p[0] - drag.press[0], p[1] - drag.press[1]);
        drag.moved |= dx.abs() + dy.abs() >= 4.0;
        if !drag.moved {
            return Ok(());
        }
        let (dx, dy) = (p[0] - drag.last[0], p[1] - drag.last[1]);
        drag.last = p;
        self.glide.take_if(|g| g.into.is_some());
        turn(&mut self.pose, self.glide.as_mut(), dx, dy);
        self.unseen_focus_to_walk()?;
        self.camera_frame()
    }

    /// The keyboard goes back to the walk when a look or a step has taken
    /// the pane of the focused window out of sight: the focus is a window
    /// that shows, never one that no one sees, and a key then stays out of
    /// it. A press on the pane gives it the keyboard again. The chords held
    /// for that window go with it (`regrab`), also at the end of a glide.
    pub(crate) fn unseen_focus_to_walk(&mut self) -> Result<(), ClientError> {
        if self.in_pane() || self.cube.is_some() || !self.active || self.overlay {
            return Ok(());
        }
        let Some(focus) = (self.core_focus.clone()).filter(|f| self.own_window(f)) else {
            return Ok(());
        };
        let on_screen = |p: &Pane| !self.backs.contains(&p.name) && self.on_the_screen(p);
        if (self.panes.iter()).any(|p| p.window() == Some(&focus) && on_screen(p)) {
            return Ok(());
        }
        self.core_focus = None;
        let walk = self.keys_to_the_walk();
        self.rt.conn.apply(vec![walk])?;
        self.regrab()
    }

    /// A cube that opens takes the keyboard from the window of a pane that
    /// it covers: the focus is a window that shows, never one that no one
    /// sees, so a key stays out of it until a face takes the keyboard
    /// (co-46). The keyboard goes to nobody, as the cube stays a place for
    /// the windows of its faces.
    pub(crate) fn covered_focus_to_nobody(&mut self) -> Result<(), ClientError> {
        let Some(focus) = (self.core_focus.clone()).filter(|f| self.own_window(f)) else {
            return Ok(());
        };
        let seen = (self.panes.iter()).any(|p| p.window() == Some(&focus) && self.in_sight(p));
        if seen {
            return Ok(());
        }
        self.core_focus = None;
        self.walk_keys = true;
        self.rt.conn.apply(vec![chora_kit::wm::focus::release()])
    }

    /// Whether the pane is on the output for the camera now: in front of
    /// the eye, inside the depth of the view and not behind a cube.
    pub(crate) fn in_sight(&self, p: &Pane) -> bool {
        let covered = (self.cube.as_ref()).is_some_and(|c| c.covers(&self.pose, p.at));
        !covered
            && !self.backs.contains(&p.name)
            && space::sight(&self.lens, &self.pose, p.spot(), self.radius()) == "shown"
    }

    /// Whether the middle of the pane is on the output, however far it
    /// stands: the window that takes the keys shows clear through the fog.
    pub(crate) fn on_the_screen(&self, p: &Pane) -> bool {
        space::sight(&self.lens, &self.pose, p.spot(), f64::INFINITY) == "shown"
    }

    /// The pane under a point of the output, the nearest one, for the
    /// presses that the construct grabs and the pane label.
    pub(crate) fn pane_at(&self, p: [f64; 2]) -> Option<usize> {
        self.pane_hit(p, |_| true)
    }

    /// The nearest pane under a point of the output of those that `keep`.
    pub(crate) fn pane_hit(&self, p: [f64; 2], keep: impl Fn(&Pane) -> bool) -> Option<usize> {
        (self.panes.iter().enumerate())
            .filter(|(_, pane)| keep(pane))
            .filter_map(|(i, pane)| {
                space::hit(&self.lens, &self.pose, p, pane.at, pane.size, pane.yaw)
                    .map(|(t, _)| (i, t))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// The pane nearest the middle of the view that shows, one past the
    /// leash only when no nearer one does.
    pub(crate) fn pane_ahead(&self) -> Option<usize> {
        let within = |far| ahead(&self.panes, &self.lens, &self.pose, far);
        self.pane_left()
            .or_else(|| within(self.radius()))
            .or_else(|| within(f64::INFINITY))
    }

    /// The pane that the person stepped out of, while they stand where
    /// the step out brought them and it shows (co-85).
    pub(crate) fn pane_left(&self) -> Option<usize> {
        let (surface, at) = self.stepped_out.as_ref()?;
        if *at != self.target() || self.in_pane() {
            return None;
        }
        let i = (self.panes.iter()).position(|p| &p.source == surface)?;
        (space::sight(&self.lens, at, self.panes[i].spot(), f64::INFINITY) == "shown").then_some(i)
    }

    /// Flies in front of the face of a pane, which keeps its yaw. The
    /// window of a window pane then takes over; a plugin pane stays a
    /// pane, at 1:1. A fly-in from inside a pane, or during a fly-in,
    /// keeps the pose of the first to go back to, and the window of the
    /// pane left goes back into its pane first, so that no window stays
    /// flat in front of the space (co-86). The window of a window pane
    /// takes the keyboard at the start, before anything is drawn, so that
    /// no key typed during the flight is lost, after the chords of the construct are held, so that
    /// none reaches it (co-83).
    pub(crate) fn fly_in(&mut self, i: usize) -> Result<(), ClientError> {
        self.fly_in_for(i, FLY_MS)
    }

    /// `fly_in` in `ms` milliseconds.
    pub(crate) fn fly_in_for(&mut self, i: usize, ms: f64) -> Result<(), ClientError> {
        self.seen_aside(&self.panes[i].source.clone());
        self.comes_here(i)?;
        let left = self.flown.take().or_else(|| take_flight(&mut self.glide));
        let pane = &self.panes[i];
        let seat = self.seat_at_rest(&pane.name);
        let (at, yaw) = seat.unwrap_or((pane.at, pane.yaw));
        let to = space::fly_in(&self.lens, at, yaw);
        let back = (left.as_ref()).map_or_else(|| self.stand(), |f| f.back);
        let into = match &pane.content {
            Content::Window { .. } => Some(Flown {
                surface: pane.source.clone(),
                back,
                attached: pane.attached,
                plugin: None,
            }),
            Content::Plugin { plugin, scene } => Some(Flown {
                surface: pane.source.clone(),
                back,
                attached: false,
                plugin: Some((plugin.clone(), scene.clone())),
            }),
            Content::Manager { .. } | Content::Note { .. } => Some(Flown {
                surface: pane.source.clone(),
                back,
                attached: false,
                plugin: None,
            }),
        };
        let gives = pane.window().filter(|_| !self.keys_elsewhere);
        let window = gives.map(focus::give);
        self.glide_to(to, ms, into);
        self.shape_flight(true);
        self.regrab()?;
        if let Some(give) = window {
            self.rt.conn.apply(vec![give])?;
        }
        if let Some(left) = left {
            self.unsnap(left.attached.then_some(&left.surface), false)?;
        }
        Ok(())
    }

    pub(crate) fn step_glide(&mut self) -> Result<(), ClientError> {
        let Some(glide) = &self.glide else {
            return Ok(());
        };
        let k = (chora_kit::clock::since(glide.start).as_secs_f64() * 1000.0 / glide.ms).min(1.0);
        let share = share(glide.zoom, glide.smooth, k);
        self.pose = glide.from.lerp(&glide.to, share);
        if let Some(via) = glide.via {
            let bend = |a: f64, v: f64, b: f64| {
                (1.0 - share).powi(2) * a + 2.0 * (1.0 - share) * share * v + share.powi(2) * b
            };
            self.pose.x = bend(glide.from.x, via[0], glide.to.x);
            self.pose.z = bend(glide.from.z, via[1], glide.to.z);
        }
        if k >= 1.0 {
            self.pose = glide.to;
        }
        if let Some(host) = self.cube.as_ref().filter(|host| host.home() == glide.to) {
            self.pose = host.clear_of_the_turn(&self.pose, share);
        }
        if k < 1.0 {
            return self.camera_frame();
        }
        let into = self.glide.take().and_then(|g| g.into);
        if into.is_none() {
            self.unseen_focus_to_walk()?;
        }
        self.frame()?;
        if let Some(flown) = into {
            self.snap(flown)?;
        }
        Ok(())
    }

    /// Ends the flight at once.
    pub(crate) fn land_now(&mut self) -> Result<(), ClientError> {
        let Some(glide) = self.glide.take() else {
            return Ok(());
        };
        self.pose = glide.to;
        self.frame()?;
        glide.into.map_or(Ok(()), |flown| self.snap(flown))
    }

    /// The transform of the window that the camera flew into: whole
    /// pixels in the middle of the output, so that it shows 1:1.
    pub(crate) fn snap_place(&self, size: [f64; 2], surface: &str) -> Command {
        let x = ((self.lens.w - size[0]) / 2.0).round();
        let y = ((self.lens.h - size[1]) / 2.0).round();
        update(surface, PropsUpdate::at([x, y]))
    }

    /// The end of a fly-in: a pane of a window manager and a note only note
    /// where to fly back to; the window leaves its pane and shows over the
    /// space at whole pixels, takes the pointer and the keyboard, and the
    /// fly-out key is grabbed. While the key sheet shows, opened during
    /// the flight, the sheet keeps the keyboard and its close gives it to
    /// the window (co-80c r10).
    /// A window of another owner stays where its owner has it: the pane
    /// shows it at 1:1, and the owner gets the request for the keyboard
    /// (D31).
    pub(crate) fn snap(&mut self, flown: Flown) -> Result<(), ClientError> {
        if let Some((plugin, scene)) = &flown.plugin {
            let params = json!({"name": scene});
            if let Err(err) = (self.rt.conn).call_method::<Value>(plugin, "pane.focus", params) {
                crate::log::log_warn!("chora-construct: {plugin} pane.focus: {err}");
            }
            self.flown = Some(flown);
            self.frame()?;
            return self.regrab();
        }
        let surface = flown.surface.clone();
        self.seen_aside(&surface);
        if (self.panes.iter()).any(|p| p.window().is_none() && p.source == surface) {
            self.flown = Some(flown);
            self.frame()?;
            return self.regrab();
        }
        let Some(pane) = self.panes.iter().find(|p| p.window() == Some(&surface)) else {
            return Ok(());
        };
        let mut commands = if pane.attached {
            vec![
                self.snap_place(pane.size, &surface),
                Command::Move {
                    id: surface.clone(),
                    parent: Some(FRONT.into()),
                    index: None,
                },
                update(
                    LOOK,
                    PropsUpdate {
                        visible: Some(false),
                        ..PropsUpdate::default()
                    },
                ),
                update(&surface, crate::scene::notes_flown(true)),
            ]
        } else {
            Vec::new()
        };
        if self.help {
            self.help_back = Some(surface);
        } else if !self.keys_elsewhere {
            commands.push(focus::give(surface));
        }
        self.rt.conn.apply(commands)?;
        self.flown = Some(flown);
        self.frame()?;
        self.regrab()
    }

    /// A window that the camera flies into is in sight: it is no window
    /// opened out of sight any more (`opened_aside`, rcrr10-3), so the
    /// core's focus of it stays.
    fn seen_aside(&mut self, surface: &str) {
        self.opened_aside.take_if(|(opened, _)| opened == surface);
    }

    /// Grabs the drag with the modifier as the flavor, and the fly-out
    /// binding while the camera is in a pane. Without the grab of the
    /// drag, which another client may hold or the core refuses for Shift
    /// (D45), a press with the modifier on the empty space or on a pane
    /// that shows a node texture still moves a pane, and one on a window
    /// of the construct reaches the window. The bindings with a modifier
    /// are always grabbed, so that they work while the launcher, the chat
    /// or a window has the keyboard. While it is the window of a pane
    /// (`keys_with_pane`), and without a cube, the chords that no binding
    /// uses are swallowed. A cube in use mode leaves the tap of the modifier to
    /// the program of the face: the core ends that tap without its release
    /// when a chord of the construct comes between. A binding that stays
    /// is not let go in between, so its key never reaches a window.
    pub(crate) fn regrab(&mut self) -> Result<(), ClientError> {
        self.regrab_with(true)
    }

    /// As [`Self::regrab`]. Without the `claimed` space, the bindings that
    /// need a claim wait (`chora_kit::runtime::needs_claim`): the core
    /// refuses the drag to a client without a claim while another window
    /// manager holds it (D55). The keys that need none are held before the
    /// first node exists (sh-44).
    pub(crate) fn regrab_with(&mut self, claimed: bool) -> Result<(), ClientError> {
        let parse = |b: String| {
            b.parse()
                .map_err(|e| ClientError::Rpc(RpcError::invalid_params(format!("{b}: {e}"))))
        };
        let serves = self.active && !self.overlay;
        self.rt
            .accept_injected(self.settings.value.common.test_accept_injected_keys);
        self.rt.give_keys(serves.then_some(Grab::Give));
        self.rt.start_grabs();
        let mut drag_errors = Vec::new();
        self.grab_drags(claimed, &parse, &mut drag_errors)?;
        if let Err(err) = self.rt.grab_give_keys() {
            drag_errors.push(format!("the give keys: {err}"));
        }
        if self.in_pane() || self.typed_into().is_some() {
            let fly_out = parse(self.settings.value.fly_out.clone())?;
            if let Err(err) = self.rt.grab(fly_out, Grab::FlyOut) {
                drag_errors.push(format!("the fly-out key: {err}"));
            }
        }
        if !drag_errors.is_empty() {
            crate::log::log_warn!("chora-construct: {}", drag_errors.join("; "));
        }
        if serves || self.keys_with_pane() || self.cube.is_some() {
            self.grab_pane_keys(claimed);
        }
        self.grab_cube_keys();
        self.grab_cylinder_keys();
        if self.keys_with_pane() && self.cube.is_none() {
            self.swallow_for_window()?;
        }
        self.hints.stale = true;
        self.rt.end_grabs()
    }

    /// The two drags of [`Self::regrab_with`]: the modifier drag and the
    /// drag of a given window. A refusal of either is collected in
    /// `errors`, because a drag another client holds must not stop the
    /// keys of the regrab.
    fn grab_drags(
        &mut self,
        claimed: bool,
        parse: &impl Fn(String) -> Result<Binding, ClientError>,
        errors: &mut Vec<String>,
    ) -> Result<(), ClientError> {
        if claimed && self.active && !self.overlay {
            let drag = parse(format!("{}+BTN_LEFT", self.settings.value.modifier))?;
            if let Err(err) = self.rt.grab(drag, Grab::Drag) {
                errors.push(format!("the drag: {err}"));
            }
        }
        if self.active && !self.overlay && self.flown.is_none() {
            let moves = parse(chora_kit::give::MOVE.into())?;
            if let Err(err) = self.rt.grab(moves, Grab::Drag) {
                errors.push(format!("the drag of a given window: {err}"));
            }
        }
        Ok(())
    }

    /// Grabs the chords of [`Self::grab_keys`]; without the `claimed` space,
    /// those that need a claim wait. A chord that does not parse or that
    /// another client holds is logged and passed over, so that one bad or
    /// contested binding cannot take the other keys of the construct with it.
    fn grab_pane_keys(&mut self, claimed: bool) {
        for (key, grab) in self.grab_keys() {
            if !claimed && chora_kit::runtime::needs_claim(&key) {
                continue;
            }
            let Ok(binding) = key.parse() else {
                crate::log::log_warn!("chora-construct: the pane key {key}: no key name");
                continue;
            };
            if let Err(err) = self.rt.grab(binding, grab) {
                crate::log::log_warn!("chora-construct: the pane key {key}: {err}");
            }
        }
    }

    /// Swallows the chords of the modifier that no binding uses, and the
    /// tap of the modifier alone, for the window of a pane that has the
    /// keyboard; a tap that another client holds stays with it.
    fn swallow_for_window(&mut self) -> Result<(), ClientError> {
        let modifier = self.settings.value.modifier.clone();
        self.rt.grab_swallowed(&modifier, &Grab::Swallow)?;
        self.swallow_taps()
    }

    /// Swallows the tap of the modifier alone.
    fn swallow_taps(&mut self) -> Result<(), ClientError> {
        for tap in lone_taps(&self.settings.value.modifier) {
            let binding = tap
                .parse()
                .map_err(|e| ClientError::Rpc(RpcError::invalid_params(format!("{tap}: {e}"))))?;
            if let Err(err) = self.rt.grab(binding, Grab::Swallow) {
                crate::log::log_warn!("chora-construct: the tap of the modifier: {err}");
            }
        }
        Ok(())
    }

    /// Puts the window back into its pane and gives the keys back to the
    /// walk. A window of another client that had the keys in its pane (a
    /// manager's) is no focus any more then (I3, beat0-flight r2).
    pub(crate) fn unsnap(&mut self, surface: Option<&str>, walk: bool) -> Result<(), ClientError> {
        let mut commands = vec![update(
            LOOK,
            PropsUpdate {
                visible: Some(true),
                ..PropsUpdate::default()
            },
        )];
        if walk {
            if (self.core_focus.as_deref()).is_some_and(|f| !self.own_window(f)) {
                self.core_focus = None;
            }
            commands.push(self.keys_to_the_walk());
        }
        let pane = surface.and_then(|s| self.panes.iter().find(|p| p.window() == Some(s)));
        if let (Some(surface), Some(pane)) = (surface, pane) {
            commands.splice(
                0..0,
                [
                    Command::Move {
                        id: surface.into(),
                        parent: Some(pane.node()),
                        index: None,
                    },
                    update(surface, PropsUpdate::at([0.0, 0.0])),
                    update(surface, crate::scene::notes_flown(false)),
                ],
            );
        }
        self.rt.conn.try_apply(commands)?;
        self.regrab()
    }

    /// The step back out of the pane that the person just chose by name goes
    /// before it, when it would not show from where they stood: they looked
    /// for it.
    pub(crate) fn step_back_before_it(&mut self) {
        let Some(into) = self.glide.as_ref().and_then(|g| g.into.as_ref()) else {
            return;
        };
        let (back, source) = (into.back, &into.surface);
        let Some(pane) = self.panes.iter().find(|p| p.source == *source) else {
            return;
        };
        let (at, yaw) = (self.seat_at_rest(&pane.name)).unwrap_or((pane.at, pane.yaw));
        let covered = (self.cube.as_ref()).is_some_and(|c| c.covers(&back, at));
        let spot = (at, pane.size, yaw);
        if !covered && space::sight(&self.lens, &back, spot, self.radius()) == "shown" {
            return;
        }
        let far = self.pane_distance();
        let before = Pose {
            x: at[0] - yaw.sin() * far,
            z: at[1] - yaw.cos() * far,
            yaw,
            pitch: 0.0,
            y: 0.0,
        };
        if let Some(into) = self.glide.as_mut().and_then(|g| g.into.as_mut()) {
            into.back = before;
        }
    }

    /// Steps back out of the pane that the camera is in, or on its way
    /// into: the window goes back into its pane and the camera glides to
    /// where the fly-in began, turned to the pane if it does not show whole
    /// from there, as one of many that stand round the person. That pane stays the pane ahead while the
    /// person stands there (`stepped_out`), so that `Fly in` goes back
    /// into the window used before the step out (co-85), and it stays the
    /// marked one when another comes under a pointer that stands still.
    pub(crate) fn fly_out(&mut self) -> Result<(), ClientError> {
        let flown = self.flown.take().or_else(|| take_flight(&mut self.glide));
        let Some(flown) = flown else {
            return Ok(());
        };
        self.unsnap(flown.attached.then_some(&flown.surface), true)?;
        let back = self.turned_to(&flown.surface, flown.back);
        self.stepped_out = Some((flown.surface.clone(), back));
        self.pointer = None;
        self.glide_to(back, FLY_OUT_MS, None);
        if let Some(glide) = self.glide.as_mut() {
            glide.smooth = true;
        }
        self.shape_flight(false);
        self.frame()
    }

    /// `back`, turned to the pane of `source` in the walk when that shows
    /// more of it: whole and not cut off at the edge of the screen, or at
    /// all; a cube and a cylinder turn to the person on their own.
    fn turned_to(&self, source: &str, back: Pose) -> Pose {
        let sees = |pose: &Pose, pane: &Pane| {
            space::sight(&self.lens, pose, pane.spot(), self.radius()) == "shown"
        };
        let whole = |pose: &Pose, pane: &Pane| {
            let [left, _, right, _] = self.box_from(pose, pane);
            sees(pose, pane) && left >= 0.0 && right <= self.lens.w
        };
        let left = (self.panes.iter())
            .find(|p| p.source == source)
            .filter(|p| self.cube.is_none() && !self.seated(&p.name) && !whole(&back, p));
        let turned = left.map(|p| Pose {
            yaw: space::facing([back.x, back.z], p.at),
            pitch: 0.0,
            ..back
        });
        (turned.zip(left))
            .filter(|(pose, pane)| whole(pose, pane) || sees(pose, pane) && !sees(&back, pane))
            .map_or(back, |(pose, _)| pose)
    }

    /// The chords that the construct binds with a modifier, the media
    /// keys and F1: the keys that a window never gets, so that they work
    /// whatever has the keyboard. F1 has no modifier, so
    /// the core grabs it only with the grant `input.grab-any`.
    pub(crate) fn grab_keys(&self) -> Vec<(String, Grab)> {
        (self.settings.value.common.bindings.iter())
            .filter(|(key, _)| crate::config::works_in_window(key))
            .filter_map(|(key, action)| match action {
                Action::System(system)
                    if matches!(system, System::Terminal | System::Close | System::Run(_))
                        || system.in_every_look() =>
                {
                    Some((key.clone(), Grab::Key(system.clone())))
                }
                Action::Look(
                    own @ (Own::Cube
                    | Own::Cylinder
                    | Own::Overview
                    | Own::Labels
                    | Own::Windows
                    | Own::NextWindow
                    | Own::PreviousWindow),
                ) => Some((key.clone(), Grab::Own(*own))),
                Action::Look(own) if own.is_of_screens() && self.rests.any() => {
                    Some((key.clone(), Grab::Own(*own)))
                }
                Action::System(_) | Action::Look(_) => None,
            })
            .collect()
    }

    /// The place right of the panes for a new pane, as seen from `from`, at
    /// the distance of the panes, and the yaw that faces `from`.
    pub(crate) fn beside_spot(&self, from: Pose) -> ([f64; 2], f64) {
        let size = [self.lens.w, self.lens.h];
        let others: Vec<_> = self.panes.iter().map(|p| (p.at, p.size[0])).collect();
        let at = space::beside(&self.lens, &from, self.pane_distance(), size[0], &others);
        (at, space::facing([from.x, from.z], at))
    }

    /// Whether the camera is in a face of the cube, not in a pane: the
    /// windows there are the window manager's of the faces.
    pub(crate) fn in_a_face(&self) -> bool {
        !self.in_pane() && self.cube_in_use()
    }

    /// Whether the person is stepped into the cube, also while they are in
    /// a pane that they reached from there.
    pub(crate) fn cube_in_use(&self) -> bool {
        (self.cube.as_ref()).is_some_and(|c| c.view().mode() == crate::view::Mode::Use)
    }

    /// A terminal by its key: in the walk, beside the panes; from use mode,
    /// in a face, the terminal starts for the
    /// face (rcr1-1); else steps back, then starts the terminal
    /// to open right of the pane that the camera stood in, at the same
    /// distance from where the fly-in began, and fly into it. From a seat
    /// of a cylinder nobody steps back: the next free seat takes it.
    pub(crate) fn terminal_beside(&mut self) -> Result<(), ClientError> {
        if self.in_a_face() {
            self.start_terminal_in_face();
            return Ok(());
        }
        if self.in_a_seat() && self.seat_ahead().is_some() {
            self.start_terminal();
            return Ok(());
        }
        let back = self.in_pane().then(|| self.stand());
        self.fly_out()?;
        match back.map(|back| self.beside_spot(back)) {
            Some(spot) => self.start_terminal_at(Some(spot)),
            None => self.start_terminal(),
        }
        Ok(())
    }
}
