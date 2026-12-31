//! HUD glue: drawing the list and the help, styling, text measure and
//! restyle.

use super::{
    BTreeMap, ClientError, Command, Construct, LIST, LIST_ROWS, Look, NAME, NodeKind, PropsUpdate,
    Query, Value, create, hud,
};
use chora_kit::zoom;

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
        let found = rows.len();
        let first = (sel + 1).saturating_sub(LIST_ROWS);
        let shown: Vec<crate::command::WindowRow> =
            rows.into_iter().skip(first).take(LIST_ROWS).collect();
        let language = Language::of_session();
        let count = rows_count(found, language, giving);
        let need = crate::command::list_needs(shown.len());
        let zoom = zoom::fitting(self.zoom(), need, self.room(1.0));
        let out = self.room(zoom);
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
        let mut footer = vec![
            (
                vec!["↑".to_owned(), "↓".to_owned()],
                Word::Choose.text(language).to_owned(),
            ),
            (
                vec!["Enter".to_owned()],
                Word::FlyTo.text(language).to_owned(),
            ),
            (vec!["Esc".to_owned()], close_word(&query, language)),
        ];
        if found == 0 {
            footer.drain(..2);
        }
        let placeholder = Word::FindWindow.text(language).to_owned();
        commands.extend(self.fitted(|s| {
            let model = crate::command::ListModel {
                rows: &shown,
                sel: sel - first,
                hovered: hovered.and_then(|h| h.checked_sub(first)),
                query: &query,
                count: count.clone(),
                placeholder: placeholder.clone(),
                empty: Word::NoWindowFound.text(language),
                footer: &footer,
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
        zoom::enlarge(&mut commands, LIST, zoom);
        self.rt.conn.apply(commands)?;
        self.draw_modes()
    }

    /// The windows of the list that its search leaves, with their notes
    /// and the picture of each that has a pane, also of one behind the
    /// person; the window managers while it gives a window.
    pub(crate) fn window_rows(&mut self) -> Result<Vec<crate::command::WindowRow>, ClientError> {
        let rows = self.rows()?;
        let entries = self.windows_from(&self.target())?;
        Ok(rows
            .into_iter()
            .map(|row| {
                let entry = entries.iter().find(|e| e.surface == row.target);
                let thumb = (self.pane_size(&row.target))
                    .filter(|_| !self.glass.plain)
                    .map(|size| (row.target.clone(), size));
                crate::command::WindowRow {
                    name: row.label,
                    note: entry.map_or_else(|| row.note.clone(), |e| self.bearing(e)),
                    thumb,
                }
            })
            .collect())
    }

    /// The size of the pane of a window.
    fn pane_size(&self, surface: &str) -> Option<[f64; 2]> {
        (self.panes.iter())
            .find(|p| p.window() == Some(surface))
            .map(|p| p.size)
    }

    /// Where a window is from the place that the camera is at or on its way
    /// to: ahead, left, right, behind, on the cube or not in view. A
    /// window far away or past the edge of the screen has its side too.
    pub(crate) fn bearing(&self, entry: &crate::Entry) -> String {
        let faces = self.cube.as_ref().map(|_| self.face_manager());
        if entry.pane == "none" && faces.is_some() && entry.owner == faces {
            return "on the cube".into();
        }
        if entry.pane == "none" || entry.pane == "covered" {
            return "not in view".into();
        }
        let Some(pane) = self
            .panes
            .iter()
            .find(|p| p.window() == Some(entry.surface.as_str()))
        else {
            return String::new();
        };
        let pose = self.target();
        side(pose.forward(), [pane.at[0] - pose.x, pane.at[1] - pose.z]).into()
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

    /// How many times its own size the glass over the space shows, by the
    /// text size of the person. The names under the panes take it too.
    pub(crate) fn zoom(&self) -> f64 {
        self.settings.value.common.system.appearance.zoom()
    }

    /// The size of the output in the units of a glass that shows `zoom`
    /// times its own size.
    pub(crate) fn room(&self, zoom: f64) -> [f64; 2] {
        [self.lens.w / zoom, self.lens.h / zoom]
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
        let mut commands = vec![Command::Remove {
            id: LIST.into(),
            to: None,
        }];
        commands.extend(self.styled().groups(NAME));
        commands.extend(self.drop_labels());
        self.rt.conn.try_apply(commands)?;
        self.start_card.up = false;
        self.face_card = None;
        self.face_place = None;
        self.doors.stale = true;
        self.hints.stale = true;
        if self.cube.is_some() {
            self.draw_modes()?;
        }
        if self.list.is_some() {
            self.draw_list(true)?;
        }
        self.draw_sheet(false)
    }

    /// Shows or hides the help; a new help starts without a search.
    pub(crate) fn toggle_help(&mut self) -> Result<(), ClientError> {
        let window = self.a_window_has_keys();
        self.toggle_help_with(window)
    }

    /// Shows or hides the help, `window` saying whether the window of a
    /// pane has the keyboard as it opens: the key of the list flies out of
    /// the pane first, and the window had the keyboard before that.
    pub(crate) fn toggle_help_with(&mut self, window: bool) -> Result<(), ClientError> {
        self.toggle_sheet(false, window)
    }

    /// The group of the sheet that shows: the key list or the settings.
    pub(crate) fn sheet_id(&self) -> &'static str {
        if self.rows.is_some() {
            crate::card::CARD
        } else {
            hud::HELP
        }
    }

    /// Hides the key list, the settings and the window list, for the
    /// launcher or the chat that opens: one of them shows at a time.
    pub(crate) fn close_overlays(&mut self) -> Result<(), ClientError> {
        if self.list.is_some() {
            self.close_list()?;
        }
        self.close_sheet()
    }

    /// Hides the key list or the settings.
    pub(crate) fn close_sheet(&mut self) -> Result<(), ClientError> {
        if self.help {
            self.toggle_sheet(self.rows.is_some(), false)?;
        }
        Ok(())
    }

    /// Asks the HUD host to close the chat that shows, which would take the
    /// keyboard of the sheet or the list with it as it closes.
    pub(crate) fn close_chat(&mut self) {
        if self.chat.is_none() {
            return;
        }
        let conn = &mut self.rt.conn;
        if let Err(err) = conn.call_method::<Value>("assistant", "chat.hide", serde_json::json!({}))
        {
            crate::log::log_warn!("chora-construct: chat.hide: {err}");
        }
    }

    /// Shows or hides the key list, or the settings with `rows`; the one
    /// takes the place of the other, and of an open chat.
    pub(crate) fn toggle_sheet(&mut self, rows: bool, window: bool) -> Result<(), ClientError> {
        let shown = self.sheet_id();
        if self.help && self.rows.is_some() != rows {
            return self.other_sheet(rows);
        }
        self.help = !self.help;
        self.rows = (self.help && rows).then(|| chora_kit::rows::List::open(&mut self.rt.conn));
        self.help_query.clear();
        self.help_sel = 0;
        if self.help {
            self.close_chat();
            if self.list.is_some() {
                self.close_list()?;
            }
            self.help_now = crate::config::Now {
                window,
                screens: self.rests.screens(),
                gone: crate::config::Now::gone(&self.connected_clients()?),
                ..crate::config::Now::default()
            };
            self.help_takes_keyboard()?;
            self.draw_sheet(true)?;
        } else {
            self.help_gives_keyboard()?;
            self.rt
                .conn
                .try_apply(vec![hud::fade(shown, 0.0, hud::FADE_OUT)])?;
        }
        self.sheet_changed()
    }

    /// The settings show in the place of the open key list, or the list in
    /// theirs. The keyboard stays with the look: a window that got it back
    /// in between would close the new sheet.
    fn other_sheet(&mut self, rows: bool) -> Result<(), ClientError> {
        let shown = self.sheet_id();
        self.rows = rows.then(|| chora_kit::rows::List::open(&mut self.rt.conn));
        self.help_query.clear();
        self.help_sel = 0;
        self.rt
            .conn
            .try_apply(vec![hud::fade(shown, 0.0, hud::FADE_OUT)])?;
        self.draw_sheet(true)?;
        self.sheet_changed()
    }

    /// The key list or the settings came or went: the keys, the labels and
    /// the chips of the modes follow.
    fn sheet_changed(&mut self) -> Result<(), ClientError> {
        self.regrab()?;
        let label = self.label_commands();
        self.rt.conn.apply(label)?;
        self.draw_modes()
    }

    /// A window or another look took the keyboard: the window list, the key
    /// list or the settings go, as Escape reaches them no more, and leave
    /// the keyboard where it is.
    pub(crate) fn sheet_goes(&mut self) -> Result<(), ClientError> {
        self.close_list()?;
        if !self.help {
            return Ok(());
        }
        let shown = self.sheet_id();
        self.help = false;
        self.rows = None;
        self.help_query.clear();
        self.help_left = None;
        self.help_back = None;
        self.rt
            .conn
            .try_apply(vec![hud::fade(shown, 0.0, hud::FADE_OUT)])?;
        self.sheet_changed()
    }

    /// Whether a window has the keyboard and not the walk: the window of a
    /// pane, or one on the face that the person stepped into. The key list
    /// then names the keys that work there. After a step out the core may
    /// still name the window of the pane, while the keys walk.
    pub(crate) fn a_window_has_keys(&self) -> bool {
        self.keys_with_pane() || self.in_a_face()
    }

    /// The help takes the keyboard from a window that has it in a face of
    /// the cube, in a pane (flown into, or pressed in the walk, also with
    /// the cube stood back) or while the cube stands back, where a window
    /// that came back to its face may hold it, so that Escape and the typed
    /// search reach the help and not the program (an XP Start menu took
    /// Escape); the window is noted for the close, which gives a window of
    /// a pane the keyboard back, so that the bar names the way into a face
    /// for it as before the help (rpc2-2). Beside a cube the core still
    /// names the window of a pane that the person stepped out of: the walk
    /// had the keys then, and has them again. In a pane, or on the way into
    /// one, its window is noted, also before the core names it.
    fn help_takes_keyboard(&mut self) -> Result<(), ClientError> {
        if self.cube.is_none() && !self.keys_with_pane() {
            return Ok(());
        }
        let typed = self.keys_with_pane();
        let window = self.focused_surface()?;
        match window.as_deref() {
            _ if self.in_pane() => {
                let inside = self.inside().filter(|surface| self.own_window(surface));
                self.help_back = window.or(inside);
            }
            Some(surface) if !self.own_window(surface) => {
                if let Some(host) = &mut self.cube {
                    host.note_focus(window);
                }
            }
            _ if typed => self.help_back = window,
            _ => self.help_left = window,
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
    /// rpc2-2); the keyboard stays with the walk. Under a chat that opened
    /// every window is only noted: the chat has the keyboard until it
    /// closes.
    fn help_gives_keyboard(&mut self) -> Result<(), ClientError> {
        let left = self.help_left.take();
        let back = self.help_back.take();
        if self.chat.is_some() {
            if let (Some(host), Some(window)) = (&mut self.cube, left.or(back)) {
                host.note_focus(Some(window));
            }
            return Ok(());
        }
        let Some(surface) = back else {
            if let (Some(host), Some(window)) = (&mut self.cube, left) {
                host.note_focus(Some(window));
                return Ok(());
            }
            if self.cube_in_use() {
                self.give_the_keyboard_back();
            }
            return Ok(());
        };
        if self.in_pane() && !self.own_window(&surface) {
            if let Some(manager) = self.manager_of(&surface)? {
                self.activate_by(&manager, &surface);
            }
            return Ok(());
        }
        let flown = self.inside().is_some_and(|inside| inside == surface);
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

    /// The sheet that shows made anew.
    pub(crate) fn draw_sheet(&mut self, fresh: bool) -> Result<(), ClientError> {
        if self.rows.is_some() {
            return self.draw_card(fresh);
        }
        self.draw_help(fresh)
    }

    /// The help anew, with the keys that work now, while it shows.
    #[allow(
        clippy::too_many_lines,
        reason = "the parts of the help, one after the other"
    )]
    pub(crate) fn draw_help(&mut self, fresh: bool) -> Result<(), ClientError> {
        use chora_kit::words::{Language, Word, say};
        if !self.help || !self.active || self.rows.is_some() {
            return Ok(());
        }
        let language = Language::of_session();
        let groups = self.settings.value.help_groups(&crate::config::Now {
            cube: self.cube.is_some(),
            cylinder: self.cylinder_ahead().is_some(),
            ..self.help_now.clone()
        });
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
        let mut model = crate::command::HelpModel {
            groups: &groups,
            query: &query,
            sel: self.help_sel,
            scope: scope.into(),
            placeholder: Word::SearchKeys.text(language).to_owned(),
            every_look: Word::EveryLook.text(language).to_owned(),
            or: "or".into(),
            note: Word::OnlyNow.text(language).to_owned(),
            footer,
            row: crate::command::KEY_ROW,
        };
        let (wanted, whole) = (self.zoom(), self.room(1.0));
        let fitting = |s: &mut Self, model: &crate::command::HelpModel<'_>| {
            s.fitted(|s| {
                zoom::largest(wanted, |zoom| {
                    let out = whole.map(|side| side / zoom);
                    crate::command::help_fits(&s.styled(), model, out)
                })
            })
        };
        let mut zoom = fitting(self, &model)?;
        if zoom < wanted {
            model.row = crate::command::KEY_ROW_LEAST;
            zoom = fitting(self, &model)?;
        }
        let out = self.room(zoom);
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
        zoom::enlarge(&mut commands, hud::HELP, zoom);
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
    /// Whether the start card shows: the floor is empty, nothing else takes
    /// the screen, and no other client has a window, which the list of the
    /// windows would show (F11).
    pub(crate) fn shows_start(&self) -> bool {
        self.start_card.others == 0 && self.floor_is_empty()
    }

    /// Whether the floor is empty and nothing else takes the screen.
    fn floor_is_empty(&self) -> bool {
        self.active
            && !self.overlay
            && self.output.is_some()
            && self.panes.is_empty()
            && self.cube.is_none()
            && self.cylinders.is_empty()
            && self.list.is_none()
            && !self.help
            && !self.asked
            && self.launcher_window.is_none()
    }

    /// The command that removes the node `id`, if it is there.
    fn removal(&mut self, id: &str) -> Result<Vec<Command>, ClientError> {
        let there = !self.rt.conn.query(&format!("id:{id}"))?.is_empty();
        let to = None;
        let id = id.into();
        Ok(there
            .then_some(Command::Remove { id, to })
            .into_iter()
            .collect())
    }

    /// Counts the windows of other clients while the floor is empty, and
    /// answers whether the start card shows.
    fn start_wanted(&mut self) -> Result<bool, ClientError> {
        self.start_card.others = if self.floor_is_empty() {
            self.windows()?.len()
        } else {
            0
        };
        Ok(self.shows_start())
    }

    /// The start card made anew when it appears or its output changes,
    /// faded out when it stops showing. It stands in the middle of what an
    /// open chat leaves.
    pub(crate) fn draw_start(&mut self) -> Result<(), ClientError> {
        use crate::{config::Own, start};
        use chora_kit::actions::System;
        use chora_kit::words::Language;
        let wanted = self.start_wanted()?;
        let out = [self.chat.unwrap_or(self.lens.w), self.lens.h];
        let zoom = zoom::fitting(self.zoom(), start::NEEDS, out);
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
        let help = self.help_chord();
        let hovered = self.start_card.hover;
        let mut commands = self.removal(start::START)?;
        commands.extend(self.fitted(|s| {
            let model = start::Model {
                words: &words,
                keys: keys.clone(),
                help: help.clone(),
                hovered,
            };
            start::draw(&s.styled(), &model, out.map(|side| side / zoom))
        })?);
        zoom::enlarge(&mut commands, start::START, zoom);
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

    /// The face whose card shows now: the face ahead while the camera and
    /// the cube rest and its window manager has not drawn on it, with its health, the name
    /// of its manager and whether another face works.
    pub(crate) fn card_wanted(&self) -> Option<(usize, crate::faces::Health, String)> {
        let hidden = !self.active
            || self.flown.is_some()
            || self.glide.is_some()
            || self.help
            || self.list.is_some()
            || self.asked
            || self.output.is_none();
        let host = (self.cube.as_ref()).filter(|c| !hidden && c.rests())?;
        let front = host.front_face().0;
        let health = host.card_health(front);
        (health != crate::faces::Health::Up)
            .then(|| (front, health, host.manager_name().to_owned()))
    }

    /// The card of the face ahead while its window manager starts or
    /// failed: flat, centred on the face, drawn anew when its words or
    /// its place change, faded out when it is not needed.
    pub(crate) fn draw_face_card(&mut self) -> Result<(), ClientError> {
        use crate::faces::{self, Health};
        use chora_kit::words::Language;
        let ahead = self.card_wanted();
        let out = [self.lens.w, self.lens.h];
        let stood_back = self.cube.as_ref().is_some_and(|c| !c.view().forwards());
        let placed = match ahead {
            Some((front, ref health, _)) => {
                let inputs = format!("{front}{health:?}{out:?}{stood_back}{:?}", self.pose);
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
        let zoom = self.zoom();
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
            let [centre, out] = [centre, out].map(|at| at.map(|side| side / zoom));
            faces::draw(&s.styled(), &words, health == Health::Starting, centre, out)
        })?);
        zoom::enlarge(&mut commands, faces::CARD, zoom);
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
            y: 0.0,
        }
        .forward();
        assert_eq!(super::side(forward, [0.0, 1500.0]), "ahead");
        assert_eq!(super::side(forward, [-770.0, 1440.0]), "left");
        assert_eq!(super::side(forward, [770.0, 1440.0]), "right");
        assert_eq!(super::side(forward, [0.0, -500.0]), "behind you");
    }
}
