//! The per frame update of the space: the camera, the fog and the focus
//! glow. The core projects, sorts and clips the panes in its 3D context
//! (D75); the panes and their mirrors read `depth` and `facing` for their
//! haze, edge and gloss, so a walk sends no update per pane. A pane gets
//! new effect uniforms only when the focus or the style changes.

use super::{
    BTreeMap, ClientError, Command, Construct, FOCUS, FOCUS_SCALE, FOG, POSE, Pane, PropsUpdate,
    SHADOWS, SKY, Transform, Uniform, shadow_w, shadow_z, space, update, vec3,
};
use crate::panes::{HAZE, PaneLook};

/// Whether two boxes `[left, top, right, bottom]` overlap.
pub(crate) fn overlaps(a: [f64; 4], b: [f64; 4]) -> bool {
    a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3]
}

impl Construct {
    /// The cube, unless a burn hid every face of it (dm-3).
    pub(crate) fn cube_shown(&self) -> Option<&crate::cube::Host> {
        let burnt = (0..4).all(|i| self.burnt.contains(&crate::cube::face_id(i)));
        self.cube.as_ref().filter(|_| !burnt)
    }

    /// The shadows of the cube.
    fn cube_shadows(&self) -> Vec<[f64; 4]> {
        self.cube_shown()
            .map_or(Vec::new(), |c| c.shadows(self.lens.ground))
    }

    /// The shadows on the floor as the uniforms of fog.frag: those of the
    /// cube, then those of the panes that are near.
    fn shadow_uniforms(&self, near: &[&Pane]) -> BTreeMap<String, Uniform> {
        let of_panes = near.iter().map(|p| {
            let lift = (self.lens.ground - p.size[1] / 2.0).max(0.0);
            let (at, yaw) = self.shadow_at(p);
            let half = shadow_z(p.size[0] / 2.0, 1.0);
            [at[0], at[1], half, shadow_w(lift, yaw)]
        });
        let mut shadows = self.cube_shadows().into_iter().chain(of_panes);
        (0..SHADOWS)
            .map(|k| {
                let shadow = shadows.next().map_or(vec![0.0; 4], |s| s.to_vec());
                (format!("s{k}"), Uniform::Vector(shadow))
            })
            .collect()
    }

    /// The palette that shows now: the theme of the settings, or the mix of it with the theme
    /// before while the space cross-fades to dark or light.
    pub(crate) fn palette_now(&self) -> crate::config::Palette {
        let theme = self.settings.value.theme();
        match &self.theme_fade {
            Some(fade) => fade
                .from
                .palette()
                .mix(&theme.palette(), fade.share(chora_kit::clock::now())),
            None => theme.palette(),
        }
    }

    /// The strength of the mirror images now, as the palette: a mix while the space fades.
    pub(crate) fn gloss_now(&self) -> f64 {
        let theme = self.settings.value.theme();
        match &self.theme_fade {
            Some(fade) => {
                let k = fade.share(chora_kit::clock::now());
                fade.from.gloss() + (theme.gloss() - fade.from.gloss()) * k
            }
            None => theme.gloss(),
        }
    }

    /// Starts the cross-fade when the theme of the settings is not the one that shows.
    pub(crate) fn start_theme_fade(&mut self) {
        let theme = self.settings.value.theme();
        if theme == self.lit_theme {
            return;
        }
        self.theme_fade = Some(crate::ThemeFade::new(self.lit_theme));
        self.lit_theme = theme;
    }

    /// The capsules of the doors and the hints once more, in the glass of
    /// the frame (dj1-11).
    fn redraw_pills(&mut self) -> Result<(), ClientError> {
        self.doors.stale = true;
        self.hints.stale = true;
        self.start_card.stale = true;
        self.draw_card(false)?;
        self.draw_hints()
    }

    /// One frame of the cross-fade; the fade ends after its time.
    pub(crate) fn fade_frame(&mut self) -> Result<(), ClientError> {
        let Some(fade) = &self.theme_fade else {
            return Ok(());
        };
        let done = fade.done(chora_kit::clock::now());
        self.frame()?;
        self.redraw_pills()?;
        if done {
            self.theme_fade = None;
            self.frame()?;
            self.redraw_pills()?;
        }
        Ok(())
    }

    /// The sky, the ground and the fog for the pose, with the shadows of
    /// the nearest panes, `near` first.
    pub(crate) fn space_frame(&self, near: &[&Pane]) -> Vec<Command> {
        let palette = self.palette_now();
        let from = self.overview.as_ref().map_or(self.pose, |o| o.back);
        let edge = (from.x.hypot(from.z) / self.radius()).min(1.0);
        let mut uniforms = BTreeMap::from([
            (
                "view".into(),
                Uniform::Vector(vec![self.lens.w, self.lens.h]),
            ),
            (
                "pose".into(),
                Uniform::Vector(vec![
                    self.pose.yaw,
                    self.pose.pitch,
                    self.pose.x,
                    self.pose.z,
                ]),
            ),
            (
                "lens".into(),
                Uniform::Vector(vec![
                    self.lens.focal,
                    self.lens.ground + self.pose.y,
                    self.fog_scale,
                    edge,
                ]),
            ),
            ("sky".into(), vec3(palette.sky)),
            ("fog".into(), vec3(palette.horizon)),
            ("ground".into(), vec3(palette.ground)),
            ("sheen".into(), vec3(palette.sheen)),
            ("marble".into(), Uniform::Vector(palette.marble.to_vec())),
        ]);
        uniforms.extend(self.shadow_uniforms(near));
        let color = Some([palette.sky[0], palette.sky[1], palette.sky[2], 1.0]);
        vec![
            update(
                SKY,
                PropsUpdate {
                    color,
                    ..PropsUpdate::default()
                },
            ),
            update(
                FOG,
                PropsUpdate {
                    uniforms: Some(uniforms),
                    ..PropsUpdate::default()
                },
            ),
        ]
    }

    /// Sends the pose: the transform of the camera group and the camera
    /// of the fog; and on a change the focus glow, the look of the panes
    /// and which panes show their back.
    pub(crate) fn frame(&mut self) -> Result<(), ClientError> {
        self.frame_with(Vec::new())
    }

    /// As [`Self::frame`], in one transaction after the `commands` of the
    /// panes on their way, so that the glow and the shadow of a pane never
    /// show without it.
    pub(crate) fn frame_with(&mut self, commands: Vec<Command>) -> Result<(), ClientError> {
        self.own_frame(commands)?;
        self.draw_rests()
    }

    /// The frame of a step of the camera. The rooms of the resting cameras
    /// stay as they are, unless another pane has the focus now or one has
    /// no room yet.
    pub(crate) fn camera_frame(&mut self) -> Result<(), ClientError> {
        let focus = |c: &Self| c.sent.as_ref().map(|look| look.focus.clone());
        let had = focus(self);
        self.own_frame(Vec::new())?;
        if focus(self) == had && self.rests.drawn() {
            return Ok(());
        }
        self.draw_rests()
    }

    /// The frame of the camera in use alone.
    fn own_frame(&mut self, mut commands: Vec<Command>) -> Result<(), ClientError> {
        self.tell_cube();
        if self.output.is_none() || !self.active {
            return if commands.is_empty() {
                Ok(())
            } else {
                self.rt.conn.apply(commands)
            };
        }
        self.wait_for_the_way();
        let near = self.near_panes();
        commands.extend(self.space_frame(&near));
        commands.push(self.posed());
        commands.extend(self.back_faces());
        commands.extend(self.cylinder_frame());
        commands.extend(self.cube_faces());
        let focus = self.focus().filter(|k| self.shows_whole(*k));
        let look = self.pane_look(focus.map(|k| self.panes[k].name.clone()));
        if self.glow_bend.focus(look.focus.as_deref()) {
            commands.push(crate::wobble::flat_glow());
        }
        commands.extend(self.restyle_panes(&look));
        if self.sent.as_ref() != Some(&look) {
            commands.extend(self.cube_mirror_looks(&look));
        }
        self.sent = Some(look);
        if !self.glass.plain {
            let glow = (focus.filter(|_| self.flown.is_none())).map_or(
                PropsUpdate {
                    visible: Some(false),
                    ..PropsUpdate::default()
                },
                |k| self.focus_glow(&self.panes[k]),
            );
            if self.glow.as_ref() != Some(&glow) {
                commands.push(update(FOCUS, glow.clone()));
                self.glow = Some(glow);
            }
        }
        commands.extend(self.label_commands());
        self.rt.conn.apply(commands)
    }

    /// The camera group for the lens and the pose.
    pub(crate) fn posed(&self) -> Command {
        let camera = space::camera(&self.lens, &self.pose);
        let props = PropsUpdate {
            transform: Some(Transform::from_matrix(camera)),
            ..PropsUpdate::default()
        };
        update(POSE, props)
    }

    /// The nearest panes ahead of the camera, as many as the fog draws
    /// shadows of.
    pub(crate) fn near_panes(&self) -> Vec<&Pane> {
        let mut near: Vec<(&Pane, f64)> = (self.panes.iter())
            .filter(|p| !self.vanished_at(p))
            .map(|p| (p, space::depth(&self.pose, p.at)))
            .filter(|(_, depth)| *depth > 0.0)
            .collect();
        if near.len() > SHADOWS {
            near.select_nth_unstable_by(SHADOWS, |a, b| a.1.total_cmp(&b.1));
            near.truncate(SHADOWS);
        }
        near.sort_by(|a, b| a.1.total_cmp(&b.1));
        near.into_iter().map(|(p, _)| p).collect()
    }

    /// The effects of the panes whose look changed: of the old and the new
    /// focused pane when only the focus moved, else of every pane.
    fn restyle_panes(&self, look: &PaneLook) -> Vec<Command> {
        let Some(sent) = &self.sent else {
            return (self.panes.iter())
                .flat_map(|p| self.pane_effects(p, look))
                .collect();
        };
        if sent == look {
            return Vec::new();
        }
        let only_focus = PaneLook {
            focus: look.focus.clone(),
            ahead: look.ahead,
            ..sent.clone()
        } == *look;
        (self.panes.iter())
            .filter(|p| {
                let named = |f: &Option<String>| f.as_deref() == Some(p.name.as_str());
                !only_focus || named(&sent.focus) || named(&look.focus)
            })
            .flat_map(|p| self.pane_effects(p, look))
            .collect()
    }

    /// The box `[left, top, right, bottom]` that a pane covers on the
    /// screen.
    pub(crate) fn screen_box_of(&self, pane: &Pane) -> [f64; 4] {
        self.box_from(&self.pose, pane)
    }

    /// The box that a pane covers on the screen for a camera at `pose`.
    pub(crate) fn box_from(&self, pose: &crate::Pose, pane: &Pane) -> [f64; 4] {
        let world = space::pane_model(pane.at, pane.size, pane.yaw);
        self.box_of(pose, pane.size, &world)
    }

    /// The box that a pane of the size `[w, h]` whose place is the matrix
    /// `world` covers on the screen for a camera at `pose`.
    fn box_of(&self, pose: &crate::Pose, [w, h]: [f64; 2], world: &[f64; 16]) -> [f64; 4] {
        let m = space::screen_matrix(&self.lens, pose, world);
        [(0.0, 0.0), (w, 0.0), (0.0, h), (w, h)]
            .map(|(u, v)| space::project(&m, u, v))
            .into_iter()
            .fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, [x, y]| {
                [b[0].min(x), b[1].min(y), b[2].max(x), b[3].max(y)]
            })
    }

    /// The size and the transform of a pane as it shows now: on its way
    /// while it lifts, else in its place.
    pub(crate) fn drawn(&self, pane: &Pane) -> ([f64; 2], [f64; 16]) {
        let node = pane.node();
        let way = (self.lifts.get(&pane.name)).map_or(Vec::new(), |lift| {
            self.lift_at(&pane.name, lift, chora_kit::clock::now())
        });
        let on_the_way = way.iter().find_map(|command| match command {
            Command::Update { id, props } if *id == node => {
                let world = *props.transform.as_ref()?.matrix();
                Some((props.size.unwrap_or(pane.size), world))
            }
            _ => None,
        });
        on_the_way.unwrap_or_else(|| {
            let world = space::pane_model(pane.at, pane.size, pane.yaw);
            (pane.size, world)
        })
    }

    /// Whether a pane that glides away still shows where the cube stands.
    pub(crate) fn in_the_way(&self) -> bool {
        let cube = (self.cube.as_ref()).and_then(|c| c.screen_box(&self.lens, &self.pose));
        let Some(cube) = cube else {
            return false;
        };
        (self.panes.iter())
            .filter(|p| self.lifts.get(&p.name).is_some_and(|lift| !lift.lands))
            .any(|p| {
                let (size, world) = self.drawn(p);
                overlaps(cube, self.box_of(&self.pose, size, &world))
            })
    }

    /// A cube that opens comes in once the panes that give way are clear of
    /// it: until then its fade starts again.
    fn wait_for_the_way(&mut self) {
        let opens = self.cube.as_ref().is_some_and(crate::cube::Host::opens);
        if opens
            && self.in_the_way()
            && let Some(host) = self.cube.as_mut()
        {
            host.open_now();
        }
    }

    /// Hides a pane and its mirror image while the camera stands behind
    /// its face, and shows them again; only on a change. A pane never
    /// hides to make way for the cube: it gets a free slot beside it.
    fn back_faces(&mut self) -> Vec<Command> {
        let eye = [self.pose.x, self.pose.z];
        let mut commands = Vec::new();
        for pane in &self.panes {
            let back = self.overview.is_none() && space::shows_back(eye, pane.at, pane.yaw);
            if back == self.backs.contains(&pane.name) {
                continue;
            }
            if back {
                self.backs.insert(pane.name.clone());
            } else {
                self.backs.remove(&pane.name);
            }
            let visible = PropsUpdate {
                visible: Some(!back),
                ..PropsUpdate::default()
            };
            commands.push(update(&pane.node(), visible.clone()));
            commands.push(update(&pane.mirror(), visible));
        }
        self.backs
            .retain(|name| self.panes.iter().any(|p| p.name == *name));
        commands
    }

    /// The look of the panes now: the focused pane, the fog, the accent,
    /// the gloss and the haze. While a cube is open the panes are as clear
    /// as its faces, wherever they and the person stand, and so they are
    /// while the camera sees all of them at once.
    pub(crate) fn pane_look(&self, focus: Option<String>) -> PaneLook {
        PaneLook {
            focus,
            ahead: self.window_in_use().is_none() && self.overview.is_none(),
            fog: self.palette_now().horizon,
            accent: self.settings.value.style.accent,
            gloss: self.gloss_now(),
            reach: self.lens.focal / self.radius(),
            ground: self.lens.ground / self.lens.focal,
            haze: if self.cube.is_some() || self.overview.is_some() {
                0.0
            } else {
                HAZE[2]
            },
        }
    }

    /// The pane in focus: the pane flown into, from the start of the
    /// flight, else the one that a person types into, else the pane under
    /// the pointer or ahead, as the label picks it. None is ahead while the
    /// keys and the bar go to the cube, or the pointer marks a face of it,
    /// and none at all while a sheet or the window list has the keys.
    pub(crate) fn focus(&self) -> Option<usize> {
        let entered = crate::camera::window_flown_into(self.flown.as_ref(), self.glide.as_ref());
        if let Some(surface) = entered {
            return (self.panes.iter()).position(|p| p.window() == Some(surface));
        }
        if self.help || self.list.is_some() {
            return None;
        }
        if self.overview.is_some() {
            return self.marked_pane();
        }
        let hovered = (self.hovered.as_deref())
            .and_then(|s| self.panes.iter().position(|p| p.window() == Some(s)));
        (self.typed_into().or(hovered))
            .or_else(|| self.pointer.and_then(|p| self.pane_at(p)))
            .or_else(|| {
                let on_a_face = self.cube.as_ref().is_some_and(crate::cube::Host::is_lit);
                self.pane_ahead()
                    .filter(|_| self.cube_ahead().is_none() && !on_a_face)
            })
            .filter(|&i| self.on_the_screen(&self.panes[i]))
    }

    /// The soft accent glow behind the focused pane, as the glass of a
    /// panel has it: a node of a quarter of the size, scaled up, whose
    /// glow reaches 16 pixels of the output, behind the pane in the
    /// context.
    pub(crate) fn focus_glow(&self, pane: &Pane) -> PropsUpdate {
        let reach = self.glow_reach(pane);
        let ([w, h], world) = self.drawn(pane);
        let size = [w / FOCUS_SCALE, h / FOCUS_SCALE];
        let r = reach / FOCUS_SCALE;
        let uniforms = self.styled().glow_uniforms(size, 0.0, r, [0.0; 4], 0.0);
        let model = space::glow_model(&world, reach, FOCUS_SCALE);
        PropsUpdate {
            size: Some([size[0] + 2.0 * r, size[1] + 2.0 * r]),
            transform: Some(Transform::from_matrix(model)),
            uniforms: Some(uniforms),
            visible: Some(true),
            ..PropsUpdate::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::overlaps;

    #[test]
    fn a_pane_in_front_of_the_cube_overlaps_it_and_one_beside_it_does_not() {
        let cube = [430.0, 260.0, 850.0, 540.0];
        assert!(overlaps(cube, [375.0, 235.0, 905.0, 565.0]), "a pane ahead");
        assert!(
            !overlaps(cube, [900.0, 235.0, 1200.0, 565.0]),
            "a pulled pane"
        );
        assert!(
            !overlaps(cube, [850.0, 260.0, 1000.0, 540.0]),
            "touching only"
        );
    }
}
