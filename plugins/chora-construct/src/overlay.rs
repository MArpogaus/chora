//! HUD glue: drawing the list and the help, styling, text measure and
//! restyle.

use super::{
    BTreeMap, ClientError, Command, Construct, Duration, Instant, LIST, LIST_ROWS, Look, NAME,
    NodeKind, PropsUpdate, Query, Value, create, hud,
};

impl Construct {
    /// The window list over the scrim (construct HUD spec, section 5):
    /// the search line with the count, a row per window that its search
    /// leaves, with its thumbnail, its name and where it is, and the keys
    /// at the bottom. `open` fades it in; any change makes the body anew.
    /// A redraw after the fade time sets the opacity to 1 itself: under
    /// load the animation of the scene lags, and the update of the redraw
    /// stops it short of 1.
    #[allow(
        clippy::too_many_lines,
        reason = "the parts of the list, one after the other"
    )]
    pub(crate) fn draw_list(&mut self, open: bool) -> Result<(), ClientError> {
        use chora_kit::words::{Language, Word};
        let Some((sel, query, hovered, giving, opened)) = self.list.as_ref().map(|l| {
            (
                l.sel,
                l.query.clone(),
                l.hovered,
                l.give.is_some(),
                l.opened,
            )
        }) else {
            return Ok(());
        };
        let left = hud::FADE_IN - opened.elapsed().as_secs_f64() * 1000.0;
        let rows = self.window_rows()?;
        let sel = sel.min(rows.len().saturating_sub(1));
        if let Some(list) = self.list.as_mut() {
            list.sel = sel;
        }
        let first = (sel + 1).saturating_sub(LIST_ROWS);
        let shown: Vec<crate::command::WindowRow> =
            rows.into_iter().skip(first).take(LIST_ROWS).collect();
        let language = Language::of_session();
        let count = rows_count(self.windows()?.len(), language, giving);
        let out = [self.lens.w, self.lens.h];
        let thumb = self.thumb_shader.clone();
        let mut commands = Vec::new();
        if !self
            .rt
            .conn
            .query(&format!("id:{}", crate::command::LIST_BODY))?
            .is_empty()
        {
            commands.push(Command::Remove {
                id: crate::command::LIST_BODY.into(),
                to: None,
            });
            commands.push(Command::Remove {
                id: crate::command::SCRIM.into(),
                to: None,
            });
        }
        commands.push(crate::panes::update(
            LIST,
            PropsUpdate {
                transform: Some(chora_scene::Transform::translate(0.0, 0.0, 0.0)),
                visible: Some(true),
                meta: Some(hud::list_meta("open")),
                ..PropsUpdate::default()
            },
        ));
        let footer = [
            (
                vec!["↑".to_owned(), "↓".to_owned()],
                Word::Choose.text(language).to_owned(),
            ),
            (
                vec!["Return".to_owned()],
                Word::FlyTo.text(language).to_owned(),
            ),
            (vec!["Esc".to_owned()], close_word(&query, language)),
        ];
        let placeholder = Word::FindWindow.text(language).to_owned();
        commands.extend(self.fitted(|s| {
            let model = crate::command::ListModel {
                rows: &shown,
                sel: sel - first,
                hovered: hovered.and_then(|h| h.checked_sub(first)),
                query: &query,
                count: count.clone(),
                placeholder: placeholder.clone(),
                footer: footer.clone(),
                thumb_shader: Some(&thumb),
            };
            crate::command::list(&s.styled(), &model, LIST, out)
        })?);
        if open {
            commands.push(hud::fade(LIST, 1.0, hud::FADE_IN));
        } else if left > 0.0 {
            commands.push(hud::fade(LIST, 1.0, left));
        } else {
            commands.push(crate::panes::update(
                LIST,
                PropsUpdate {
                    opacity: Some(1.0),
                    ..PropsUpdate::default()
                },
            ));
        }
        commands.extend(self.label_commands());
        self.rt.conn.apply(commands)?;
        self.draw_modes()
    }

    /// The windows of the list that its search leaves, with their notes
    /// and thumbnails; the window managers while it gives a window.
    fn window_rows(&mut self) -> Result<Vec<crate::command::WindowRow>, ClientError> {
        let rows = self.rows()?;
        let entries = self.windows()?;
        let titles = self.titles()?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let entry = entries.iter().find(|e| e.surface == row.target);
                let title = titles
                    .iter()
                    .find(|(id, _)| *id == row.target)
                    .map(|(_, t)| t.clone());
                let shown = entry.is_some_and(|e| e.pane == "shown");
                let thumb = (shown && !self.glass.plain)
                    .then(|| {
                        self.pane_size(&row.target)
                            .map(|size| (row.target.clone(), size))
                    })
                    .flatten();
                crate::command::WindowRow {
                    name: title.filter(|t| !t.trim().is_empty()).unwrap_or(row.label),
                    note: entry.map_or_else(|| row.note.clone(), |e| self.bearing(e)),
                    thumb,
                }
            })
            .collect())
    }

    /// The titles of the windows by surface.
    fn titles(&mut self) -> Result<Vec<(String, String)>, ClientError> {
        let nodes = self.rt.conn.query("kind:surface")?;
        Ok(nodes
            .into_iter()
            .filter_map(|n| Some((n.id, n.surface?.title?)))
            .collect())
    }

    /// The size of the pane of a window.
    fn pane_size(&self, surface: &str) -> Option<[f64; 2]> {
        (self.panes.iter())
            .find(|p| p.window() == Some(surface))
            .map(|p| p.size)
    }

    /// Where a window is from the camera: ahead, left, right, behind,
    /// or not in view.
    fn bearing(&self, entry: &crate::Entry) -> String {
        if entry.pane != "shown" {
            return if entry.pane == "none" || entry.pane == "covered" {
                "not in view".into()
            } else {
                "behind you".into()
            };
        }
        let Some(pane) = self
            .panes
            .iter()
            .find(|p| p.window() == Some(entry.surface.as_str()))
        else {
            return String::new();
        };
        side(
            self.pose.forward(),
            [pane.at[0] - self.pose.x, pane.at[1] - self.pose.z],
        )
        .into()
    }

    /// The glass of the elements over the space: the one of the theme of the
    /// settings, or the mix of it with the glass before while the space
    /// cross-fades, so that the pills fade with it (dj1-11).
    pub(crate) fn glass_now(&self) -> chora_kit::glass::Material {
        use chora_kit::glass::Material;
        let dark = |theme| theme == crate::config::Theme::Dark;
        let now = Material::of(dark(self.settings.value.theme()));
        match &self.theme_fade {
            Some(fade) => {
                Material::of(dark(fade.from)).mix(&now, fade.share(chora_kit::clock::now()))
            }
            None => now,
        }
    }

    /// What the elements over the space draw with.
    pub(crate) fn styled(&self) -> Look<'_> {
        let style = &self.settings.value.style;
        Look {
            style,
            colors: style.colors(self.settings.value.theme()),
            plain: self.glass.plain,
            shader: &self.glass_shader,
            shadow: &self.shadow_shader,
            glass: self.glass_now(),
            metrics: &self.metrics,
        }
    }

    /// Builds the elements over the space with the sizes of their texts
    /// as the core lays them out: a build that asks for texts not yet
    /// measured runs again after the core measured them.
    pub(crate) fn fitted<T>(
        &mut self,
        mut build: impl FnMut(&mut Self) -> T,
    ) -> Result<T, ClientError> {
        let mut out = build(self);
        for _ in 0..3 {
            let misses = self.metrics.take_misses();
            if misses.is_empty() {
                break;
            }
            self.measure(misses)?;
            out = build(self);
        }
        Ok(out)
    }

    /// Measures texts with probe text nodes in a hidden group: their
    /// rects are the sizes that the core lays them out at.
    pub(crate) fn measure(&mut self, probes: Vec<hud::Probe>) -> Result<(), ClientError> {
        const PROBE: &str = "construct-probe";
        let meta = BTreeMap::from([("probe".to_owned(), "1".to_owned())]);
        let mut commands = vec![create(
            PROBE,
            NodeKind::Group,
            NAME,
            PropsUpdate {
                opacity: Some(0.0),
                ..PropsUpdate::default()
            },
        )];
        let look = self.styled();
        commands.extend(probes.iter().enumerate().map(|(k, probe)| {
            create(
                &format!("{PROBE}-{k}"),
                NodeKind::Text,
                PROBE,
                PropsUpdate {
                    meta: Some(meta.clone()),
                    ..look.probe_props(probe)
                },
            )
        }));
        self.rt.conn.apply(commands)?;
        let nodes: Result<Vec<Value>, ClientError> = (self.rt.conn).call(
            "scene.query",
            Query::new(format!("owner:{NAME} meta:probe=1")),
        );
        self.rt.conn.apply(vec![Command::Remove {
            id: PROBE.into(),
            to: None,
        }])?;
        let sizes: BTreeMap<String, [f64; 2]> = (nodes?.iter())
            .filter_map(|n| {
                let r = n["rects"].as_object()?.values().next()?.as_array()?;
                let size = [r.get(2)?.as_f64()?, r.get(3)?.as_f64()?];
                Some((n["id"].as_str()?.to_owned(), size))
            })
            .collect();
        for (k, probe) in probes.into_iter().enumerate() {
            if let Some(size) = sizes.get(&format!("{PROBE}-{k}")) {
                self.metrics.insert(probe, *size);
            }
        }
        Ok(())
    }

    /// The elements anew in the style of the settings, which changed.
    pub(crate) fn restyle(&mut self) -> Result<(), ClientError> {
        if !self.active || self.output.is_none() {
            return Ok(());
        }
        let mut commands: Vec<Command> = [hud::LABEL, LIST]
            .map(|id| Command::Remove {
                id: id.into(),
                to: None,
            })
            .into();
        commands.extend(self.styled().groups(NAME));
        commands.extend(self.neighbours.keys().map(|k| Command::Remove {
            id: hud::neighbour_id(*k),
            to: None,
        }));
        self.rt.conn.try_apply(commands)?;
        self.neighbours.clear();
        self.labelled = None;
        self.label_drawn = false;
        self.start_card.up = false;
        self.face_card = None;
        self.face_place = None;
        self.doors.stale = true;
        if self.list.is_some() {
            self.draw_list(true)?;
        }
        self.draw_help(false)
    }

    /// Shows or hides the help; a new help starts without a search.
    pub(crate) fn toggle_help(&mut self) -> Result<(), ClientError> {
        let window = self.pane_window_has_keys();
        self.toggle_help_with(window)
    }

    /// Shows or hides the help, `window` saying whether the window of a
    /// pane has the keyboard as it opens: the key of the list flies out of
    /// the pane first, and the window had the keyboard before that.
    pub(crate) fn toggle_help_with(&mut self, window: bool) -> Result<(), ClientError> {
        self.help = !self.help;
        self.help_query.clear();
        self.help_sel = 0;
        if self.help {
            self.help_window = window;
            self.help_takes_keyboard()?;
            self.draw_help(true)?;
        } else {
            self.help_gives_keyboard()?;
            self.rt
                .conn
                .try_apply(vec![hud::fade(hud::HELP, 0.0, hud::FADE_OUT)])?;
        }
        self.regrab()?;
        let label = self.label_commands();
        self.rt.conn.apply(label)?;
        self.draw_modes()
    }

    /// Whether the window of a pane has the keyboard: the camera is in the
    /// pane (the key list flies out of it first, and the window gets the
    /// keyboard back when the list closes) or the core focuses it. The key
    /// list then names the keys that work there.
    pub(crate) fn pane_window_has_keys(&self) -> bool {
        self.keys_with_pane()
            || (self.core_focus.as_deref()).is_some_and(|window| self.own_window(window))
    }

    /// The help takes the keyboard from a window that has it in a face of
    /// the cube, in a pane (flown into, or pressed in the walk, also with
    /// the cube stood back) or while the cube stands back, where a window
    /// that came back to its face may hold it, so that Escape and the typed
    /// search reach the help and not the program (an XP Start menu took
    /// Escape); the window is noted for the close, which gives a window of
    /// a pane the keyboard back, so that the bar names the way into a face
    /// for it as before the help (rpc2-2).
    fn help_takes_keyboard(&mut self) -> Result<(), ClientError> {
        if self.cube.is_none() && !self.keys_with_pane() {
            return Ok(());
        }
        let window = self.focused_surface()?;
        match window.as_deref() {
            Some(surface) if !self.own_window(surface) => {
                if let Some(host) = &mut self.cube {
                    host.note_focus(window);
                }
            }
            _ => self.help_back = window,
        }
        self.walk_keys = true;
        self.rt.conn.apply(crate::modes::the_keyboard_to_the_look())
    }

    /// A window of a face took the keyboard from the open help (one that
    /// the face manager opened, or the Super+t of the help started): the
    /// help takes it back, so that Escape reaches it, and notes the window
    /// for the close, which gives it the keyboard again (co-78).
    pub(crate) fn help_retakes_keyboard(&mut self, window: &str) -> Result<(), ClientError> {
        if let Some(host) = &mut self.cube {
            host.note_focus(Some(window.into()));
        }
        self.walk_keys = true;
        self.rt.conn.apply(crate::modes::the_keyboard_to_the_look())
    }

    /// The help closed: the window that had the keyboard gets it back. The
    /// window of a pane that the key list stepped out of is only noted,
    /// for the step back to name the way into a face for it (sh-77b,
    /// rpc2-2); the keyboard stays with the walk.
    fn help_gives_keyboard(&mut self) -> Result<(), ClientError> {
        let left = self.help_left.take();
        let Some(surface) = self.help_back.take() else {
            if let (Some(host), Some(window)) = (&mut self.cube, left) {
                host.note_focus(Some(window));
                return Ok(());
            }
            let in_face = (self.cube.as_ref())
                .is_some_and(|c| c.view().mode() == chora_kit::modes::Mode::Use);
            if in_face {
                self.give_the_keyboard_back();
            }
            return Ok(());
        };
        let flown = self.flown.as_ref().is_some_and(|f| f.surface == surface);
        let shown = (self.panes.iter()).any(|p| p.window() == Some(&surface) && self.in_sight(p));
        if !(flown || shown) {
            if let Some(host) = &mut self.cube {
                host.note_focus(Some(surface));
            }
            return Ok(());
        }
        self.walk_keys = false;
        self.rt
            .conn
            .apply(vec![chora_kit::wm::focus::give(surface)])
    }

    /// The help anew, with the keys that work now, while it shows.
    #[allow(
        clippy::too_many_lines,
        reason = "the parts of the help, one after the other"
    )]
    pub(crate) fn draw_help(&mut self, fresh: bool) -> Result<(), ClientError> {
        use chora_kit::words::{Language, Word, say};
        if !self.help || !self.active {
            return Ok(());
        }
        let language = Language::of_session();
        let groups = self
            .settings
            .value
            .help_groups(self.cube.is_some(), self.help_window);
        let query = self.help_query.clone();
        let found: usize = crate::command::found(&groups, &query)
            .iter()
            .map(|(_, r)| r.len())
            .sum();
        self.help_sel = self.help_sel.min(found.saturating_sub(1));
        let footer = if query.is_empty() {
            vec![(
                vec!["Esc".to_owned()],
                Word::Close.text(language).to_owned(),
            )]
        } else {
            let count = found.to_string();
            vec![
                (
                    vec!["↑".to_owned(), "↓".to_owned()],
                    Word::MoveSelection.text(language).to_owned(),
                ),
                (
                    Vec::new(),
                    say(language, Word::KeysMatch, &[("count", &count)]),
                ),
                (
                    vec!["Esc".to_owned()],
                    Word::Clear.text(language).to_owned(),
                ),
            ]
        };
        let scope = if self.flown.is_some() {
            "Construct · in a pane"
        } else if self.cube.is_some() {
            "Construct · cube"
        } else {
            "Construct · walking"
        };
        let model = crate::command::HelpModel {
            groups: &groups,
            query: &query,
            sel: self.help_sel,
            scope: scope.into(),
            placeholder: Word::SearchKeys.text(language).to_owned(),
            every_look: Word::EveryLook.text(language).to_owned(),
            or: "or".into(),
            note: Word::OnlyNow.text(language).to_owned(),
            footer,
        };
        let out = [self.lens.w, self.lens.h];
        let mut commands = Vec::new();
        if !self.rt.conn.query(&format!("id:{}", hud::HELP))?.is_empty() {
            commands.push(Command::Remove {
                id: hud::HELP.into(),
                to: None,
            });
        }
        commands.extend(
            self.fitted(|s| crate::command::help(&s.styled(), &model, (hud::HELP, NAME), out))?,
        );
        if fresh {
            commands.push(crate::panes::update(
                hud::HELP,
                PropsUpdate {
                    opacity: Some(0.0),
                    ..PropsUpdate::default()
                },
            ));
            commands.push(hud::fade(hud::HELP, 1.0, hud::FADE_IN));
        }
        self.rt.conn.apply(commands)
    }
}

/// Where a point `delta` from the camera is for the person who looks along
/// `forward` on the ground: ahead, left, right or behind.
fn side([fx, fz]: [f64; 2], [dx, dz]: [f64; 2]) -> &'static str {
    let ahead = dx * fx + dz * fz;
    let right = dx * fz - dz * fx;
    if ahead <= 0.0 {
        "behind you"
    } else if right.abs() < ahead * 0.35 {
        "ahead"
    } else if right < 0.0 {
        "left"
    } else {
        "right"
    }
}

/// The count of the list: `5 windows`, or the words of the give menu.
fn rows_count(windows: usize, language: chora_kit::words::Language, giving: bool) -> String {
    use chora_kit::words::{Word, say};
    if giving {
        return "Give to".into();
    }
    if windows == 1 {
        return Word::WindowOne.text(language).to_owned();
    }
    let count = windows.to_string();
    say(language, Word::WindowCount, &[("count", &count)])
}

/// The word of Esc in a list: it clears a search, else it closes.
fn close_word(query: &str, language: chora_kit::words::Language) -> String {
    use chora_kit::words::Word;
    if query.is_empty() {
        Word::Close.text(language).to_owned()
    } else {
        Word::Clear.text(language).to_owned()
    }
}

impl Construct {
    /// When the time of the hints ends; never while the cube turns or a
    /// hand holds it, as the time stands still then.
    pub(crate) fn hint_deadline(&self) -> Option<Instant> {
        let turning = self.cube.as_ref().is_some_and(crate::cube::Host::turning);
        self.hints.until.filter(|_| !turning)
    }

    /// The window manager whose pane fills the screen; empty in the pane
    /// of a program and on the way into a pane.
    fn manager_on_screen(&self) -> &str {
        let pane = (self.flown.as_ref())
            .and_then(|flown| self.panes.iter().find(|p| p.source == flown.surface));
        match pane.map(|p| &p.content) {
            Some(crate::Content::Manager { manager }) => manager,
            _ => "",
        }
    }

    /// Notes where the camera stands, for [`Self::emit_view`]: in a pane, or
    /// in a face of the cube, from its arrival there until it leaves.
    fn look_around(&mut self) {
        let flown = self.in_pane();
        let face = if flown {
            self.manager_on_screen()
        } else {
            let in_face = |c: &&crate::cube::Host| {
                c.view().mode() == chora_kit::modes::Mode::Use && !c.steps()
            };
            (self.cube.as_ref().filter(in_face)).map_or("", |c| c.client())
        }
        .to_owned();
        if flown != self.hints.flown || face != self.hints.face {
            self.hints.announce = true;
        }
        (self.hints.flown, self.hints.face) = (flown, face);
    }

    /// The set of hints that applies now, and the hint of the pointer,
    /// none while a command surface, a question or a moving pane hides
    /// them. A change of the camera into or out of a pane starts the time
    /// of its hints. While the cube turns the time stands still: a held
    /// act reads the same pose twice and a screen-fixed capsule that
    /// rests between the two reads moves (I2).
    fn hint_set(&mut self) -> Option<crate::hints::Set> {
        use crate::hints::{FLOWN, Set, WALK};
        use chora_kit::modes::Mode;
        let now = Instant::now();
        let flown = self.in_pane();
        let in_face = (self.cube.as_ref()).is_some_and(|c| c.view().mode() == Mode::Use);
        let engaged = flown || in_face;
        self.hints.announce |= !self.hints.started;
        if !self.hints.started || engaged != self.hints.engaged {
            self.hints.started = true;
            self.hints.until = Some(now + if engaged { FLOWN } else { WALK });
        }
        self.hints.engaged = engaged;
        if self.hint_deadline().is_some_and(|t| t <= now) {
            self.hints.until = None;
        }
        let stood_back = self.cube.as_ref().is_some_and(|c| !c.view().forwards());
        let busy = self.shows_start()
            || self.list.is_some()
            || self.help
            || self.asked
            || self.moving.is_some()
            || (self.glide.is_some() && !self.flying_into())
            || self
                .cube
                .as_ref()
                .is_some_and(crate::cube::Host::hides_hints)
            || self.effects.animating();
        if busy || !self.active {
            return None;
        }
        if stood_back && !flown {
            return Some(Set::Cube);
        }
        if engaged {
            return None;
        }
        crate::hints::resting_set(crate::hints::Resting {
            engaged,
            has_cube: self.cube.is_some(),
            timed: self.hints.until.is_some(),
            low: self.hints.low,
        })
    }

    /// The caps of the key of an action: a one-letter key if it has one,
    /// else the shortest chord, so that `Super T` names the terminal and
    /// not `Super Return` (co-88).
    pub(crate) fn keys_of(&self, action: impl Into<crate::config::Action>) -> Vec<String> {
        let action = action.into();
        let bound = || (self.settings.value.common.bindings.iter()).filter(|(_, a)| **a == action);
        (bound().find(|(k, _)| k.chars().count() == 1))
            .or_else(|| bound().min_by_key(|(k, _)| k.chars().count()))
            .map_or_else(Vec::new, |(k, _)| crate::glass::chord(k))
    }

    /// The chord of the hint `All keys` in a face or a cube stood back: the
    /// bound key of the list that works there (`hints::keys_chord`).
    fn hint_keys_chord(&self) -> Vec<String> {
        crate::hints::keys_chord(&self.settings.value.common.bindings, |key| {
            self.rt.holds(key)
        })
    }

    /// The hints of a set, with the keys of the settings.
    fn hint_items(&self, set: crate::hints::Set) -> Vec<crate::hints::Item> {
        use crate::{
            glass::chord,
            hints::{HINT, Item, Set},
        };
        use chora_kit::words::{Language, Word};
        let language = Language::of_session();
        let item = |keys: Vec<String>, word: Word, hit: &str| Item {
            keys,
            word: word.text(language).to_owned(),
            keys_last: false,
            hit: format!("{HINT}{hit}"),
            chip: false,
        };
        match set {
            Set::Walk => self.walk_items(language),
            Set::Flown | Set::Rest => {
                let mut hints = vec![item(
                    chord(&self.settings.value.fly_out),
                    Word::StepBack,
                    "step-back",
                )];
                hints.extend(
                    self.put_in_hint(language)
                        .or_else(|| self.give_hint(language)),
                );
                hints.extend(self.pull_out_hint(language));
                hints.push(item(self.hint_keys_chord(), Word::AllKeys, "keys"));
                hints
            }
            Set::Cube => {
                let mut hints = self.cube_hints(language);
                hints.extend(self.pane_hints(language));
                hints.push(item(self.hint_keys_chord(), Word::AllKeys, "keys"));
                hints
            }
        }
    }

    /// The hints of the walk (`hints::walking`), with the keys of the
    /// settings.
    fn walk_items(&self, language: chora_kit::words::Language) -> Vec<crate::hints::Item> {
        use crate::{
            config::Own,
            hints::{HINT, Item, Walking},
        };
        use chora_kit::{actions::System, words::Word};
        let key = |action: Own| self.keys_of(action);
        let item = |keys: Vec<String>, word: Word, hit: &str| Item {
            keys,
            word: word.text(language).to_owned(),
            keys_last: false,
            hit: format!("{HINT}{hit}"),
            chip: false,
        };
        let walk: Vec<String> = [Own::Forward, Own::Left, Own::Back, Own::Right]
            .into_iter()
            .flat_map(key)
            .collect();
        let ahead = self.pane_ahead().is_some();
        let cube = self.cube_window().is_some();
        let beside = self.face_manager_elsewhere();
        crate::hints::walking(self.panes.len(), ahead, cube)
            .into_iter()
            .filter_map(|hint| {
                Some(match hint {
                    Walking::IntoFace if beside => return self.give_hint(language),
                    Walking::IntoFace => return self.put_in_hint(language),
                    Walking::Cube if beside => return None,
                    Walking::Walk => item(walk.clone(), Word::Walk, "walk"),
                    Walking::FlyIn => item(key(Own::FlyIn), Word::FlyIn, "fly-in"),
                    Walking::Windows => item(key(Own::Windows), Word::WindowsHint, "windows"),
                    Walking::Cube => item(key(Own::Cube), Word::Cube, "cube"),
                    Walking::Terminal => Item {
                        word: crate::hints::terminal_word(language).to_owned(),
                        ..item(self.keys_of(System::Terminal), Word::Walk, "terminal")
                    },
                    Walking::Keys => item(self.keys_of(System::Keys), Word::AllKeys, "keys"),
                })
            })
            .collect()
    }

    /// The hints of the cube stood back besides its own: the click that
    /// flies into a pane beside the cube (co-64), and the pull key, named
    /// wherever it acts, with or without a pane beside (co-70).
    fn pane_hints(&self, language: chora_kit::words::Language) -> Vec<crate::hints::Item> {
        use crate::hints::{HINT, Item, click_caps};
        let mut hints = Vec::new();
        if self.pane_beside() {
            hints.push(Item {
                keys: click_caps(language),
                word: chora_kit::words::Word::FlyIn.text(language).to_owned(),
                keys_last: false,
                hit: format!("{HINT}click-pane"),
                chip: false,
            });
        }
        hints.extend(self.put_in_hint(language));
        hints.extend(self.pull_out_hint(language));
        hints
    }

    /// The hint `Super Alt 2 Into face`, wherever the give key of the face
    /// manager puts the window of a pane into the face at the front
    /// (`pane_to_face`, co-79): the one key into a face out of a pane.
    fn put_in_hint(&self, language: chora_kit::words::Language) -> Option<crate::hints::Item> {
        use crate::hints::{HINT, Item, back_word, give_key_of, put_word};
        let window = self.pane_to_face()?;
        let key = give_key_of(&self.face_manager())?;
        let back = self.put_back_of(crate::pull::Back::Put) == Some(window.as_str());
        Some(Item {
            keys: crate::glass::chord(key),
            word: if back {
                back_word(language)
            } else {
                put_word(language)
            }
            .into(),
            keys_last: false,
            hit: format!("{HINT}put-in"),
            chip: false,
        })
    }

    /// The hint `Super Alt 2 To XP` while the face manager runs beside
    /// the construct with no cube (`pane_to_manager`, co-79 r8): the give
    /// key gives the window of the pane to it, where it runs.
    fn give_hint(&self, language: chora_kit::words::Language) -> Option<crate::hints::Item> {
        use crate::hints::{HINT, Item, give_key_of, give_word};
        self.pane_to_manager()?;
        let to = self.face_manager();
        let key = give_key_of(&to)?;
        Some(Item {
            keys: crate::glass::chord(key),
            word: give_word(language, &crate::names::manager_name(&to)),
            keys_last: false,
            hit: format!("{HINT}give-to"),
            chip: false,
        })
    }

    /// The window that the give key of the face manager puts into the
    /// face at the front: stood back, with every face up, the window with
    /// the keyboard, else the one noted at the step back, when it is the
    /// window of a pane, which the pull key cannot give (co-68). A pane is
    /// on no face, so its window stays noted after a turn (co-80c r10).
    /// The hint and the key ask the same (co-79).
    pub(crate) fn put_window(&self) -> Option<String> {
        let host = self.cube.as_ref()?;
        let stood_back = host.view().mode() == chora_kit::modes::Mode::Navigate;
        if !stood_back || !host.works() {
            return None;
        }
        let noted = host.noted_window().map(String::from);
        (self.core_focus.clone().or(noted)).filter(|window| self.own_window(window))
    }

    /// The window of a pane that the give key of the face manager puts
    /// into the face at the front (co-79 r7): stood back the one of
    /// `put_window`; in a pane its window; stepped out of a pane with no
    /// cube open the one of `cube_window`, for which the key opens the
    /// cube first. While a put waits, its window, so that the key keeps
    /// it (r8). None while the face manager runs beside the construct
    /// with no cube, as no cube can start then (`pane_to_manager`, r8).
    /// The hint and the key ask the same.
    pub(crate) fn pane_to_face(&self) -> Option<String> {
        if self.face_manager_elsewhere() {
            return None;
        }
        let waiting = || self.put_waiting();
        (waiting())
            .or_else(|| self.put_window())
            .or_else(|| self.pane_window())
    }

    /// The window of the put that waits (`put_pane`), out of the panes.
    pub(crate) fn put_waiting(&self) -> Option<String> {
        let put = self.cube.as_ref()?.put_later.as_ref()?;
        (!self.in_pane()).then(|| put.surface.clone())
    }

    /// The window of a pane that the give key of the face manager gives
    /// to it while it runs beside the construct with no cube, as a client
    /// of its own or in a manager pane (co-79 r8): the window of the pane
    /// the camera is in, or the one with the keyboard after a step out.
    /// The hint and the key ask the same.
    pub(crate) fn pane_to_manager(&self) -> Option<String> {
        self.face_manager_elsewhere().then(|| self.pane_window())?
    }

    /// The window of the pane the camera is in, else, with no cube open,
    /// the one of `cube_window`.
    fn pane_window(&self) -> Option<String> {
        let flown = (self.flown.as_ref()).map(|f| f.surface.clone());
        let flown = flown.filter(|window| self.own_window(window));
        flown.or_else(|| self.cube_window())
    }

    /// Whether the face manager runs with no cube open: in a manager pane
    /// or as a client that the construct did not start (`clients`). A cube
    /// cannot start beside it (`open_cube`), so the give key gives to it.
    pub(crate) fn face_manager_elsewhere(&self) -> bool {
        let manager = self.face_manager();
        self.cube.is_none() && (self.has_manager(&manager) || self.clients.contains(&manager))
    }

    /// The window that the key of the cube, `Super C Cube` in the walk,
    /// leads into a face: with no cube open and the camera out of the
    /// panes, the window of a pane that has the keyboard, as after
    /// `Alt+Escape` out of it. The cube that the key opens stands back with
    /// that window noted, so `put_window` names it there (co-79).
    pub(crate) fn cube_window(&self) -> Option<String> {
        if self.cube.is_some() || self.in_pane() {
            return None;
        }
        (self.core_focus.clone()).filter(|window| self.own_window(window))
    }

    /// The hint `Super Alt 4 Pull out`, in every set where the key acts
    /// (`pull_acts`): stood back (co-70) and stepped into a face with the
    /// keyboard in its window (co-79); never in a pane (co-68).
    fn pull_out_hint(&self, language: chora_kit::words::Language) -> Option<crate::hints::Item> {
        use crate::hints::{HINT, Item, back_word, pull_key, pull_word};
        let back = self.pull_back();
        self.pull_acts().then(|| Item {
            keys: crate::glass::chord(pull_key()),
            word: if back {
                back_word(language)
            } else {
                pull_word(language)
            }
            .into(),
            keys_last: false,
            hit: format!("{HINT}pull-out"),
            chip: false,
        })
    }

    /// Whether the pull key acts now: it gives the window with the
    /// keyboard, else the one noted at the step back, to the construct,
    /// and a pane window is the construct's already, so the key does
    /// nothing there; the hint is told only where it acts (co-68).
    pub(crate) fn pull_acts(&self) -> bool {
        self.pull_window().is_some()
    }

    /// The window that the pull key gives to the construct: the one with
    /// the keyboard, else the one noted at the step back, when it is no
    /// pane's (`pull_acts`).
    fn pull_window(&self) -> Option<String> {
        let noted = (self.cube.as_ref()).and_then(crate::cube::Host::noted_focus);
        (self.core_focus.clone().or(noted)).filter(|window| !self.own_window(window))
    }

    /// Whether the pull key puts back the window that the person just
    /// moved from a pane into a face (co-80b): its hint reads `Put back`.
    pub(crate) fn pull_back(&self) -> bool {
        let window = self.pull_window();
        window.is_some() && self.put_back_of(crate::pull::Back::Pull) == window.as_deref()
    }

    /// Whether the give key of the face manager puts back the window that
    /// the person just pulled out of a face (co-80b).
    fn put_back_told(&self) -> bool {
        let window = self.pane_to_face();
        window.is_some() && self.put_back_of(crate::pull::Back::Put) == window.as_deref()
    }

    /// The hints of the cube stood back: the turn keys, and Return, which
    /// steps in or, while the face ahead failed, tries again.
    fn cube_hints(&self, language: chora_kit::words::Language) -> Vec<crate::hints::Item> {
        use crate::{glass::chord, hints::Item};
        use chora_kit::words::Word;
        let chip = |keys: Vec<String>, word: Word, last: bool| Item {
            keys,
            word: word.text(language).to_owned(),
            keys_last: last,
            hit: crate::modes::chip_node(word),
            chip: true,
        };
        let failed = self
            .cube
            .as_ref()
            .is_some_and(crate::cube::Host::front_failed);
        let middle = Item {
            word: crate::hints::middle_word(language, failed),
            ..chip(chord("Return"), Word::StepIn, false)
        };
        vec![
            chip(chord("Ctrl+Alt+Left"), Word::TurnLeft, false),
            middle,
            chip(chord("Ctrl+Alt+Right"), Word::TurnRight, true),
        ]
    }

    /// What the hints of a set depend on besides the set: they are drawn
    /// anew when it changes.
    fn hint_stamp(&self, set: Option<crate::hints::Set>) -> usize {
        match set {
            Some(crate::hints::Set::Walk) => {
                ((self.panes.len().min(2) * 2 + usize::from(self.pane_ahead().is_some())) * 2
                    + usize::from(self.cube_window().is_some()))
                    * 2
                    + usize::from(self.face_manager_elsewhere())
            }
            _ => {
                ((((self.cube_stamp() * 2 + usize::from(self.pane_beside())) * 2
                    + usize::from(self.pull_acts()))
                    * 2
                    + usize::from(self.pane_to_face().is_some()))
                    * 2
                    + usize::from(self.pane_to_manager().is_some()))
                    * 4
                    + usize::from(self.pull_back()) * 2
                    + usize::from(self.put_back_told())
            }
        }
    }

    /// Tells `construct.view` with where the camera stands: in a pane, or
    /// in a face of the cube, and the window manager that fills the screen.
    fn emit_view(&mut self) {
        let view = chora_kit::hud::view_event(NAME, self.hints.flown, &self.hints.face);
        if let Err(err) = self.rt.conn.call::<_, Value>("events.emit", view) {
            crate::log::log_warn!("chora-construct: emit the view: {err}");
        }
    }

    /// Tells the view again to a HUD host that came up after the last
    /// change, from the hints of the last look at the camera.
    pub(crate) fn tell_view(&mut self) -> Result<(), ClientError> {
        self.draw_hints()?;
        self.emit_view();
        Ok(())
    }

    /// The hints anew when their set or the hint of the pointer changed.
    pub(crate) fn draw_hints(&mut self) -> Result<(), ClientError> {
        if self.output.is_none() {
            return Ok(());
        }
        self.draw_doors()?;
        self.draw_start()?;
        self.draw_face_card()?;
        let turning = self
            .cube
            .as_ref()
            .is_some_and(crate::cube::Host::hides_hints);
        self.look_around();
        let set = self.hint_set_at_rest(turning);
        self.hint_hover = self.hint_hover.take().filter(|_| set.is_some());
        if std::mem::take(&mut self.hints.announce) {
            self.emit_view();
        }
        let stamp = self.hint_stamp(set);
        let wanted = set.map(|s| (s, self.hovered_hint(), stamp));
        if wanted == self.hints.shown && !std::mem::take(&mut self.hints.stale) {
            self.follow_label()?;
            return self.turn_dots();
        }
        self.hints.label = None;
        let had = self.hints.shown.take();
        let mut commands = if had.is_some() {
            crate::hints::remove()
        } else {
            Vec::new()
        };
        if matches!(had, Some((crate::hints::Set::Cube, ..)))
            && set != Some(crate::hints::Set::Cube)
            && self.cube.is_some()
        {
            let language = chora_kit::words::Language::of_session();
            commands.extend(crate::hints::hide_chips(&self.cube_hints(language)));
        }
        if set != Some(crate::hints::Set::Cube)
            && !self.cube.as_ref().is_some_and(crate::cube::Host::turning)
        {
            self.hints.kept = None;
        }
        if let Some(set) = set {
            let out = [self.lens.w, self.lens.h];
            let (items, named) = self.capsule_items(set, turning);
            let hover = self.hovered_hint();
            commands.extend(self.hint_capsule(set, &items, hover.as_deref())?);
            if set == crate::hints::Set::Cube {
                let corner = crate::hints::origin(&self.styled(), &items, out);
                commands.extend(self.face_label(corner, named)?);
                commands.push(Command::Move {
                    id: crate::modes::MODES.into(),
                    parent: None,
                    index: None,
                });
            }
        }
        self.hints.shown = wanted;
        self.hints.weights.clear();
        self.rt.conn.apply(commands)?;
        self.turn_dots()
    }

    /// The set of the hint bar at this look: while the cube moves the
    /// set on the screen stays, so that a held turn or step leaves the
    /// bar on its pixel; at the rest the set of now stands.
    fn hint_set_at_rest(&mut self, turning: bool) -> Option<crate::hints::Set> {
        if turning {
            self.hints.shown.clone().map(|(shown, _, _)| shown)
        } else {
            self.hint_set()
        }
    }

    /// The words of the capsule of `set` at this look: while the cube
    /// moves the bar keeps its last words, at the rest the words of now
    /// stand and are kept for the next move.
    fn capsule_items(
        &mut self,
        set: crate::hints::Set,
        turning: bool,
    ) -> (Vec<crate::hints::Item>, usize) {
        if set == crate::hints::Set::Cube {
            return self.cube_draw_items(self.hint_items(set));
        }
        let items = self.hint_items(set);
        if turning {
            return (self.hints.rest_kept.clone().unwrap_or(items), 0);
        }
        self.hints.rest_kept = Some(items.clone());
        (items, 0)
    }

    /// The items and the named face of the cube hints: while the cube
    /// turns the draws keep the items of the rest, so that a held turn
    /// leaves the capsule on its pixel; the label names the face nearest
    /// to the front, where a release of the hand ends.
    fn cube_draw_items(
        &mut self,
        items: Vec<crate::hints::Item>,
    ) -> (Vec<crate::hints::Item>, usize) {
        let turning = self.cube.as_ref().is_some_and(crate::cube::Host::turning);
        let face = self.cube.as_ref().map_or(0, crate::cube::Host::label_face);
        let items = crate::hints::cube_draw(self.hints.kept.as_ref(), items, turning);
        if !turning {
            self.hints.kept = Some(items.clone());
        }
        (items, face)
    }

    /// The capsule of the hints of `set`: the glass, the hits and the
    /// words of the chips; over a program or a face the dark glass. The
    /// chip that rests over any face has the lifted tint, so its keycaps
    /// keep the contrast over a light face.
    fn hint_capsule(
        &mut self,
        set: crate::hints::Set,
        items: &[crate::hints::Item],
        hover: Option<&str>,
    ) -> Result<Vec<Command>, ClientError> {
        let over = matches!(set, crate::hints::Set::Flown | crate::hints::Set::Rest);
        let out = [
            self.lens.w,
            self.lens.h - if over { crate::hints::LIFT } else { 0.0 },
        ];
        self.fitted(|s| {
            let base = s.styled();
            let mut look = if over {
                crate::hints::over_content(&base)
            } else {
                base
            };
            if set == crate::hints::Set::Rest {
                look.glass.strong = look.glass.plain(true);
            }
            let mut commands = crate::hints::draw(&look, items, out, hover, over);
            let places = crate::hints::places(&look, items, out);
            for (item, at) in items.iter().zip(places).filter(|(i, _)| i.chip) {
                commands.push(crate::hints::chip_word(&look, item, at));
            }
            commands
        })
    }

    /// The hint with the hover fill: the one under the pointer, or Step
    /// in while the pointer lights the edge of a face.
    fn hovered_hint(&self) -> Option<String> {
        let lit = self
            .cube
            .as_ref()
            .is_some_and(crate::cube::Host::lights_edge);
        let step_in = crate::modes::chip_node(chora_kit::words::Word::StepIn);
        crate::hints::hovered(self.hint_hover.as_deref(), lit, &step_in)
    }

    /// The cube, unless the person looks at a cylinder.
    fn cube_ahead(&self) -> Option<&crate::cube::Host> {
        (self.cube.as_ref()).filter(|_| self.cylinder_ahead().is_none())
    }

    /// What the hints of the cube show of its face: the face that the
    /// label names, whether it failed, and whether the cube turns; nothing
    /// while the turn keys go to a cylinder.
    fn cube_stamp(&self) -> usize {
        let Some(host) = self.cube_ahead() else {
            return 1 << 16;
        };
        let face = host.label_face();
        let failed = matches!(host.health_of(face), crate::faces::Health::Failed(_));
        (face * 2 + usize::from(failed)) * 2 + usize::from(host.turning())
    }

    /// While the cube turns, the dots of the label fill with the turn:
    /// the dot of the face before the angle loses what the next one gains.
    fn turn_dots(&mut self) -> Result<(), ClientError> {
        let shown = matches!(self.hints.shown, Some((crate::hints::Set::Cube, ..)));
        let weights = (self.cube_ahead())
            .filter(|c| shown && c.turning() && c.works())
            .map(crate::cube::Host::dot_weights);
        let Some(weights) = weights else {
            self.hints.weights.clear();
            return Ok(());
        };
        if weights == self.hints.weights {
            return Ok(());
        }
        let commands = crate::hints::dot_updates(&self.styled().glass, &weights);
        self.hints.weights = weights;
        self.rt.conn.apply(commands)
    }

    /// Whether the start card shows: the floor is empty and nothing else
    /// takes the screen.
    pub(crate) fn shows_start(&self) -> bool {
        self.active
            && !self.overlay
            && self.output.is_some()
            && self.panes.is_empty()
            && self.cube.is_none()
            && self.list.is_none()
            && !self.help
            && !self.asked
            && self.launcher_window.is_none()
    }

    /// The start card made anew when it appears or its output changes,
    /// faded out when it stops showing.
    pub(crate) fn draw_start(&mut self) -> Result<(), ClientError> {
        use crate::{config::Own, start};
        use chora_kit::actions::System;
        use chora_kit::words::Language;
        let wanted = self.shows_start();
        let out = [self.lens.w, self.lens.h];
        if !wanted {
            self.start_card.hover = None;
            if std::mem::take(&mut self.start_card.up) {
                self.rt.conn.try_apply(start::hide())?;
            }
            return Ok(());
        }
        let same = (self.start_card.out.iter().zip(out)).all(|(a, b)| (a - b).abs() < 0.5);
        let again = std::mem::take(&mut self.start_card.stale) && self.start_card.up;
        if self.start_card.up && same && !again {
            return Ok(());
        }
        let words = start::words(Language::of_session());
        let keys = [
            self.keys_of(System::Terminal),
            self.keys_of(System::Launcher),
            self.keys_of(Own::Cube),
        ];
        let help = self.keys_of(System::Keys);
        let hovered = self.start_card.hover;
        let mut commands = Vec::new();
        if !self
            .rt
            .conn
            .query(&format!("id:{}", start::START))?
            .is_empty()
        {
            commands.push(Command::Remove {
                id: start::START.into(),
                to: None,
            });
        }
        commands.extend(self.fitted(|s| {
            let model = start::Model {
                words: &words,
                keys: keys.clone(),
                help: help.clone(),
                hovered,
            };
            start::draw(&s.styled(), &model, out)
        })?);
        if !again {
            commands.push(crate::panes::update(
                start::START,
                PropsUpdate {
                    opacity: Some(0.0),
                    ..PropsUpdate::default()
                },
            ));
            commands.push(hud::fade(start::START, 1.0, hud::FADE_IN));
        }
        self.rt.conn.apply(commands)?;
        self.start_card.up = true;
        self.start_card.out = out;
        Ok(())
    }

    /// The box of face `face` on the screen, if the core projects it.
    fn face_rect(&mut self, face: usize) -> Result<Option<[f64; 4]>, ClientError> {
        let node = crate::cube::face_id(face);
        let nodes: Vec<Value> = self
            .rt
            .conn
            .call("scene.query", Query::new(format!("id:{node}")))?;
        let rect = nodes
            .first()
            .and_then(|n| n["rects"].as_object()?.values().next()?.as_array().cloned());
        let sides: Vec<f64> = rect.iter().flatten().filter_map(Value::as_f64).collect();
        Ok(<[f64; 4]>::try_from(sides).ok())
    }

    /// The face label under the front face of the cube stood back: the
    /// face `named`, which the draws keep while the cube turns, and it
    /// hangs under the middle of the projected bottom edge of that face.
    /// Its capsule has room for the name of every face, so that a turn that
    /// names the next face leaves it on its pixel.
    pub(crate) fn face_label(
        &mut self,
        [hx, hy]: [f64; 2],
        named: usize,
    ) -> Result<Vec<Command>, ClientError> {
        use chora_kit::words::{Language, Word, say};
        let Some(host) = self.cube_ahead() else {
            return Ok(Vec::new());
        };
        let Some(anchor) = host.label_anchor(&self.lens, &self.pose) else {
            return Ok(Vec::new());
        };
        let faces = host.front_face().1;
        let language = Language::of_session();
        let manager = host.manager_name().to_owned();
        let failed = |i: usize| matches!(host.health_of(i), crate::faces::Health::Failed(_));
        let hollow: Vec<bool> = (0..faces).map(failed).collect();
        let (face, count) = ((named + 1).to_string(), faces.to_string());
        let words = if hollow.get(named) == Some(&true) {
            crate::faces::label_words(language).to_owned()
        } else {
            say(language, Word::Face, &[("face", &face), ("faces", &count)])
        };
        let at = [anchor[0] - hx, anchor[1] - hy];
        let (commands, width) = self.fitted(|s| {
            let look = s.styled();
            let title = crate::names::face_title(&manager, named, faces);
            let said = (title.as_str(), format!("\u{b7} {words}"));
            let own = crate::hints::face_label_width(&look, (said.0, &said.1), faces);
            let width = (0..faces)
                .map(|i| {
                    let title = crate::names::face_title(&manager, i, faces);
                    crate::hints::face_label_width(&look, (&title, &said.1), faces)
                })
                .fold(own, f64::max);
            let place = (at, width);
            let drawn =
                crate::hints::face_label(&look, (said.0, &said.1), (named, faces), place, &hollow);
            (drawn, width)
        })?;
        self.hints.label = Some(crate::hints::Label {
            width,
            corner: [hx, hy],
            at: crate::hints::face_label_place(width, at),
        });
        Ok(commands)
    }

    /// The face label follows the front face of the cube: where the face
    /// has gone since the label was drawn, it moves.
    fn follow_label(&mut self) -> Result<(), ClientError> {
        let (Some(label), Some(host)) = (self.hints.label, self.cube.as_ref()) else {
            return Ok(());
        };
        let Some(anchor) = host.label_anchor(&self.lens, &self.pose) else {
            return Ok(());
        };
        let at = crate::hints::face_label_place(
            label.width,
            [anchor[0] - label.corner[0], anchor[1] - label.corner[1]],
        );
        if at.iter().zip(label.at).all(|(a, b)| (a - b).abs() < 0.5) {
            return Ok(());
        }
        self.hints.label = Some(crate::hints::Label { at, ..label });
        self.rt.conn.apply(vec![crate::hints::face_label_move(at)])
    }

    /// The face whose card shows now: the face ahead while the cube
    /// rests and its window manager is not up, with its health, the name
    /// of its manager and whether another face works.
    fn card_wanted(&self) -> Option<(usize, crate::faces::Health, String)> {
        let hidden = !self.active
            || self.flown.is_some()
            || self.help
            || self.list.is_some()
            || self.asked
            || self.output.is_none();
        let host = (self.cube.as_ref()).filter(|c| !hidden && c.rests())?;
        let front = host.front_face().0;
        let health = host.health_of(front);
        (health != crate::faces::Health::Up)
            .then(|| (front, health, host.manager_name().to_owned()))
    }

    /// The card of the face ahead while its window manager starts or
    /// failed: flat, centred on the face, drawn anew when its words or
    /// its place change, faded out when it is not needed.
    fn draw_face_card(&mut self) -> Result<(), ClientError> {
        use crate::faces::{self, Health};
        use chora_kit::words::Language;
        let ahead = self.card_wanted();
        let out = [self.lens.w, self.lens.h];
        let stood_back = self.cube.as_ref().is_some_and(|c| !c.view().forwards());
        let placed = match ahead {
            Some((front, ref health, _)) => {
                let inputs = format!("{front}{health:?}{out:?}{stood_back}");
                let mut cache = self.face_place.take();
                let placed = faces::cached(&mut cache, &inputs, || self.face_rect(front));
                self.face_place = cache;
                placed?
            }
            None => None,
        };
        let (Some((front, health, name)), Some(rect)) = (ahead, placed) else {
            if self.face_card.take().is_some() {
                self.rt.conn.try_apply(faces::hide())?;
            }
            return Ok(());
        };
        let key = format!("{front}{health:?}{rect:?}{out:?}{stood_back}");
        if self.face_card.as_deref() == Some(&key) {
            return Ok(());
        }
        let words = faces::words(Language::of_session(), &name, &health);
        let centre = [rect[0] + rect[2] / 2.0, rect[1] + rect[3] / 2.0];
        let mut commands = Vec::new();
        if !self
            .rt
            .conn
            .query(&format!("id:{}", faces::CARD))?
            .is_empty()
        {
            commands.push(Command::Remove {
                id: faces::CARD.into(),
                to: None,
            });
        }
        commands.extend(self.fitted(|s| {
            faces::draw(&s.styled(), &words, health == Health::Starting, centre, out)
        })?);
        commands.push(crate::panes::update(
            faces::CARD,
            PropsUpdate {
                opacity: Some(0.0),
                ..PropsUpdate::default()
            },
        ));
        commands.push(hud::fade(faces::CARD, 1.0, hud::FADE_IN));
        self.rt.conn.apply(commands)?;
        self.face_card = Some(key);
        Ok(())
    }

    /// The pointer rests low or not: the hints of the walk follow it.
    pub(crate) fn hint_pointer(&mut self, y: f64) -> Result<(), ClientError> {
        let low = y >= self.lens.h - crate::hints::BOTTOM;
        if low == self.hints.low {
            return Ok(());
        }
        self.hints.low = low;
        if !low && self.hints.until.is_none() {
            self.hints.until = Some(Instant::now() + Duration::from_millis(300));
        }
        self.draw_hints()
    }

    /// A click on a hint does its act.
    pub(crate) fn hint_press(&mut self, node: &str) -> Result<bool, ClientError> {
        let Some(name) = node.strip_prefix(crate::hints::HINT) else {
            return Ok(false);
        };
        match name {
            "fly-in" => self.act(crate::config::Own::FlyIn),
            "terminal" => self.start_terminal(),
            "windows" => self.open_list()?,
            "keys" => self.toggle_help()?,
            "step-back" if self.flown.is_none() && self.cube.is_some() => {
                self.mode_act(chora_kit::modes::Act::StepBack, crate::modes::By::Person)?;
            }
            "step-back" => self.step_out()?,
            "cube" => self.cube_key(),
            "click-pane" => self.fly_in_beside()?,
            "pull-out" => self.give_key("construct")?,
            "put-in" => self.give_key(&self.face_manager())?,
            _ => {}
        }
        Ok(true)
    }

    /// The pointer came over a hint or left it.
    pub(crate) fn hint_hovered(&mut self, node: &str, over: bool) -> Result<bool, ClientError> {
        let hint = node.starts_with(crate::hints::HINT)
            || (self
                .hints
                .shown
                .as_ref()
                .is_some_and(|(s, _, _)| *s == crate::hints::Set::Cube)
                && crate::modes::is_chip(node));
        if !hint {
            return Ok(false);
        }
        let now = over.then(|| node.to_owned());
        if now == self.hint_hover || (!over && self.hint_hover.as_deref() != Some(node)) {
            return Ok(true);
        }
        self.hint_hover = now;
        self.draw_hints()?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_count_of_one_window_is_singular() {
        use chora_kit::words::Language;
        assert_eq!(super::rows_count(1, Language::En, false), "1 window");
        assert_eq!(super::rows_count(5, Language::En, false), "5 windows");
        assert_eq!(super::rows_count(1, Language::De, false), "1 Fenster");
    }

    #[test]
    fn a_pane_at_the_left_of_the_view_is_left() {
        let forward = crate::space::Pose {
            x: 0.0,
            z: 0.0,
            yaw: 0.0,
            pitch: 0.0,
        }
        .forward();
        assert_eq!(super::side(forward, [0.0, 1500.0]), "ahead");
        assert_eq!(super::side(forward, [-770.0, 1440.0]), "left");
        assert_eq!(super::side(forward, [770.0, 1440.0]), "right");
        assert_eq!(super::side(forward, [0.0, -500.0]), "behind you");
    }
}
