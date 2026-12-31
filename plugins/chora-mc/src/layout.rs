use super::{
    BAR_SPACE, ClientError, Command, Filter, Geometry, HEAD, HashMap, Ink, Layout, MAX_HIT_PANELS,
    Mc, NAME, NodeKind, Panel, PropsUpdate, Query, Scene, ShaderEffect, Shaders, Type, Uniform,
    Value, chapter_id, create, manage, move_to, page_id, panel_id, panels_id, region, scene,
    title_of, translate, wheel_id,
};

/// The mark at the foot of a page that more follows; its hit scrolls on.
pub(crate) fn more_id(name: &str) -> String {
    format!("{}-more", super::scene_id(name))
}

/// The room beside the mark that a click on it may miss by.
const MORE_ROOM: f64 = 8.0;

/// The room under a baseline for the descenders of a line.
const DESCENT: f64 = 8.0;

/// How far a text may reach under the page edge before the page takes it
/// off and shows the down mark: one tolerance for both, so that a panel the
/// edge takes always has the mark (rmm6-3).
const EDGE_SLACK: f64 = 0.5;

/// The rect of a node in an answer of `scene.query`, on the first output
/// that shows it.
fn laid(node: &Value) -> Option<[f64; 4]> {
    let rect = node["rects"].as_object()?.values().next()?.as_array()?;
    let sides: Vec<f64> = rect.iter().filter_map(Value::as_f64).collect();
    sides.try_into().ok()
}

impl Mc {
    /// Builds the pages of the main screen anew, after a side took or gave
    /// back its room, so that the text takes the room that is free.
    pub(crate) fn rebuild_pages(&mut self) -> Result<(), ClientError> {
        let names: Vec<String> = (self.scenes.keys())
            .filter(|name| self.at_home_on_main(name))
            .cloned()
            .collect();
        let before = self.text_rects()?;
        let mut commands = Vec::new();
        for name in &names {
            let most = self.scroll_most(name);
            if let Some(scroll) = self.scroll.get_mut(name) {
                *scroll = scroll.min(most);
            }
            commands.extend(self.page_anew(name, self.align_commands(name, &before)));
        }
        self.apply(commands)?;
        match self.main_page().cloned() {
            Some(name) => self.align(&name),
            None => Ok(()),
        }
    }

    /// Where the page ends: over the footer line, or over the card of the
    /// notice server with its margin while one shows at the foot, on the
    /// line of the grid whose letters keep their descenders, so that the
    /// edge never cuts through a line (rpx1-11, rpx1-12, rv9ka-1).
    fn page_bottom(&self, name: &str, h: f64) -> f64 {
        let main = self.at_home_on_main(name);
        let foot = if main {
            self.card_room()
        } else {
            self.foot_room()
        };
        let (b, phase) = (self.settings.value.scale().baseline, self.phase());
        let room = h - foot - DESCENT;
        phase + b * ((room - phase) / b).floor() + DESCENT
    }

    /// Where the parts of the page of a scene go on the output.
    pub(crate) fn geometry(&self, name: &str) -> Option<Geometry> {
        self.geometry_of(name, self.scenes.get(name)?)
    }

    /// Where the parts of a page go on the output, with the sides of the
    /// scene `name` beside it. The text stays centered, with room for the
    /// sides, so that it never moves when one shows: centered where it
    /// fits, else beside the sides. The margin column of the right keeps
    /// one gutter at the edge and one beside the text, whatever its width.
    pub(crate) fn geometry_of(&self, name: &str, scene: &Scene) -> Option<Geometry> {
        let [w, h] = self.home(name)?.size.map(f64::from);
        let config = &self.settings.value;
        let (em, b) = (config.scale().base, config.scale().baseline);
        let page = &config.page;
        let (note, gap) = (page.margin * em, (page.gap * em).floor());
        let cols = f64::from(scene.grid()[0]);
        let want = cols * page.measure * em + (cols - 1.0) * (note + 2.0 * gap);
        let [left, right] = self.side_widths(name);
        let need = |side: f64| if side > 0.0 { side + gap } else { 0.0 };
        let lneed = note + gap + need(left);
        let (x, width) = if right > 0.0 {
            let x = (2.0 * b + lneed).round();
            (x, want.min(w - x - right - 4.0 * b).max(b))
        } else {
            let rneed = note + gap;
            let width = want.min(w - lneed - rneed - 4.0 * b).max(b);
            let centered = ((w - width) / 2.0).round();
            let x = centered
                .min(w - 2.0 * b - rneed - width)
                .max(2.0 * b + lneed)
                .round();
            (x, width)
        };
        let top = if Self::has_chapter(scene) {
            HEAD * b + self.chapter_height(scene)
        } else {
            HEAD * b
        };
        let bottom = self.page_bottom(name, h);
        Some(Geometry {
            text: [x, top, width, (bottom - top).max(b)],
            note,
            gap,
            baseline: b,
        })
    }

    /// The head of a scene: its number, its title and the running head,
    /// as `chapter.layout` sets.
    /// The bar and the title follow the number; `align` moves
    /// them there once the core knows its width.
    pub(crate) fn chapter(&self, name: &str, scene: &Scene) -> Vec<Command> {
        let Some(geo) = self.geometry(name).filter(|_| Self::has_chapter(scene)) else {
            return Vec::new();
        };
        let [x, _, _, _] = geo.text;
        let chapter = &scene.chapter;
        let number = self.number(name);
        let title = chapter.title.clone().unwrap_or_else(|| title_of(name));
        let mut commands = Vec::new();
        match self.layout(scene) {
            Layout::Number => {
                let [number_ty, title_ty] = self.head_types(name, scene);
                let y = self.head_y(&title_ty);
                let chars: f64 = number.chars().map(|_| 1.0).sum();
                let guess = x + 0.6 * number_ty.size * chars;
                commands.push(region::rect(
                    &chapter_id(name, "bar"),
                    &panels_id(name),
                    self.bar(&title_ty, guess),
                    number_ty.color,
                ));
                let parts = [
                    ("number", number_ty, number, x),
                    ("title", title_ty, title, guess),
                ];
                for (part, ty, text, x) in parts {
                    let props = PropsUpdate {
                        transform: Some(translate(x, y)),
                        ..ty.props(&text)
                    };
                    commands.push(create(
                        &chapter_id(name, part),
                        NodeKind::Text,
                        &panels_id(name),
                        props,
                    ));
                }
                commands.extend(self.head_hit(name));
            }
            Layout::None => {}
        }
        commands
    }

    /// The types of the number and the title of the head of a page: smaller
    /// than their own where the head has no room before the column at the
    /// right, or before the edge of the output.
    pub(crate) fn head_types(&self, name: &str, scene: &Scene) -> [Type; 2] {
        let types = ["chapter_number", "chapter"].map(|style| self.ty(style, None));
        let Some((geo, output)) = self.geometry_of(name, scene).zip(self.home(name)) else {
            return types;
        };
        let title = scene.chapter.title.clone();
        let words = [self.number(name), title.unwrap_or_else(|| title_of(name))];
        let wide = |i: usize| {
            let text = types[i].props(&words[i]).text.unwrap_or_default();
            types[i].width(&text)
        };
        let head = wide(0) + 2.0 * BAR_SPACE * types[1].size + wide(1);
        let column = match self.side_widths(name)[1] {
            right if right > 0.0 => right + 2.0 * geo.baseline,
            _ => 0.0,
        };
        let room = f64::from(output.size[0]) - column - 2.0 * geo.baseline - geo.text[0];
        let fits = (room / head.max(1.0)).min(1.0);
        types.map(|ty| ty.times(fits, 1.0))
    }

    /// The pointer hit of the head of a page, which opens the page list;
    /// the overview itself has none.
    pub(crate) fn head_hit(&self, name: &str) -> Vec<Command> {
        if name == manage::OVERVIEW {
            return Vec::new();
        }
        let ink = (self.settings.value.colors().get("text").copied()).unwrap_or([0.0; 4]);
        region::hit_nodes(&chapter_id(name, "head"), &panels_id(name), ink, false).to_vec()
    }

    /// Moves the bar and the title of the head after the number, which is
    /// `width` wide, and sizes the hit of the head to the three. The bar
    /// stands in the middle between the ink of the number and that of
    /// the title.
    pub(crate) fn align_head(
        &self,
        name: &str,
        scene: &Scene,
        geo: &Geometry,
        rect: &dyn Fn(&str) -> Option<[f64; 4]>,
    ) -> Vec<Command> {
        let Some([_, _, width, _]) = rect(&chapter_id(name, "number")) else {
            return Vec::new();
        };
        if !Self::has_chapter(scene) || self.layout(scene) != Layout::Number {
            return Vec::new();
        }
        let title = rect(&chapter_id(name, "title"));
        let [number_ty, title_ty] = self.head_types(name, scene);
        let space = BAR_SPACE * title_ty.size;
        let words = scene
            .chapter
            .title
            .clone()
            .unwrap_or_else(|| title_of(name));
        let after = Self::bearings(&number_ty, &self.number(name))[1];
        let before = Self::bearings(&title_ty, &words)[0];
        let bar = self.bar(&title_ty, (geo.text[0] + width - after + space).round());
        let x = bar[0] + bar[2] + space.round() - before;
        let mut commands = vec![
            move_to(chapter_id(name, "bar"), bar[0], bar[1]),
            move_to(chapter_id(name, "title"), x, self.head_y(&title_ty)),
        ];
        commands.extend(self.head_hit_place((name, &title_ty), geo, x, title));
        commands
    }

    /// Sizes the hit of the head to the number, the bar and the title,
    /// whose title now stands at `x` and measures `title`.
    fn head_hit_place(
        &self,
        (name, ty): (&str, &Type),
        geo: &Geometry,
        x: f64,
        title: Option<[f64; 4]>,
    ) -> Vec<Command> {
        let Some([_, _, width, height]) = title.filter(|_| name != manage::OVERVIEW) else {
            return Vec::new();
        };
        let left = geo.text[0];
        let at = [left, self.head_y(ty), x + width - left, height];
        region::hit_place(&chapter_id(name, "head"), at, left, ty.ink()).to_vec()
    }

    /// The box of a panel on the screen, without its margin.
    /// As many columns as fit at the least width of a panel; the panels
    /// wrap into new rows, which keep at least the least height. An empty
    /// panel takes no room, unless it says why it is empty: then it takes
    /// one short row for its words, so that every such message shows on a
    /// small output. The helpers share the page: one column for each, as
    /// many as fit.
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a few columns"
    )]
    fn cell_place(&self, name: &str, panel: &Panel) -> Option<[f64; 4]> {
        let scene = self.scenes.get(name)?;
        let geo = self.geometry(name)?;
        let config = &self.settings.value;
        let [min_w, min_h] = config.min_panel.map(|m| m * config.scale().base);
        let gap = [geo.columns(), geo.baseline];
        let [x, y, w, h] = geo.text;
        let [cols, rows] = scene.grid();
        let fit = ((w + gap[0]) / (min_w + gap[0])).floor().max(1.0) as u32;
        if fit >= cols {
            let row = ((h - gap[1] * f64::from(rows - 1)) / f64::from(rows)).max(min_h);
            let shown = f64::from(rows);
            let height = row * shown + gap[1] * (shown - 1.0);
            return Some(scene::place(
                panel.cell,
                [cols, rows],
                [x, y, w, height],
                gap,
            ));
        }
        let helpers = (scene.panels.first()).map_or(cols, |p| cols / p.cell[2].max(1));
        let fit = if name == crate::agent::SCENE {
            fit.min(helpers.max(1))
        } else {
            fit
        };
        let cells: Vec<_> = (scene.panels.iter())
            .map(|p| {
                let [x, y, w, rows] = p.cell;
                let w = if name == crate::agent::SCENE { 1 } else { w };
                let rows = match (p.is_empty(), p.empty.is_empty()) {
                    (false, _) => rows,
                    (true, true) => 0,
                    (true, false) => 1,
                };
                [x, y, w, rows]
            })
            .collect();
        let (flowed, flowed_rows) = scene::flow(&cells, fit);
        let at = scene.panels.iter().position(|p| p.id == panel.id)?;
        let [cx, cy, cw, ch] = flowed[at];
        let heights = self.row_heights(scene, &flowed, flowed_rows, (h, gap[1], min_h));
        let [bx, _, bw, _] = scene::place([cx, 0, cw, 1], [fit, 1], [x, y, w, 1.0], gap);
        if ch == 0 {
            let rows = f64::from(panel.cell[3].max(1));
            let by = y + heights.iter().sum::<f64>();
            return Some([bx, by, bw, min_h * rows + gap[1] * (rows - 1.0)]);
        }
        let above: f64 = heights.iter().take(cy as usize).sum();
        let spanned: f64 = heights.iter().skip(cy as usize).take(ch as usize).sum();
        let by = y + above + gap[1] * f64::from(cy);
        Some([bx, by, bw, spanned + gap[1] * f64::from(ch - 1)])
    }

    /// The heights of the rows of a page that wrapped: a row that holds
    /// only panels with their words of emptiness is as high as those
    /// words; the other rows share the rest of the height, and none is
    /// lower than the least height.
    pub(crate) fn row_heights(
        &self,
        scene: &Scene,
        flowed: &[[u32; 4]],
        rows: u32,
        (height, gap, min_h): (f64, f64, f64),
    ) -> Vec<f64> {
        let words = |p: &Panel| p.is_empty() && !p.empty.is_empty();
        let mut short: Vec<Option<f64>> = vec![None; rows as usize];
        let mut full = vec![false; rows as usize];
        for (p, [_, y, _, h]) in scene.panels.iter().zip(flowed) {
            let own = (*y as usize)..((y + h) as usize).min(short.len());
            if own.is_empty() {
                continue;
            }
            if !words(p) {
                full[own].fill(true);
                continue;
            }
            let line = self.ty("body", p.style.as_ref()).line;
            let height = self.lines_top(p) + 2.0 * line;
            for most in &mut short[own] {
                *most = Some(most.map_or(height, |m| m.max(height)));
            }
        }
        for (most, full) in short.iter_mut().zip(full) {
            *most = most.filter(|_| !full);
        }
        let taken: f64 = short.iter().flatten().sum();
        let tall = u32::try_from(short.iter().filter(|s| s.is_none()).count()).unwrap_or(1);
        let gaps = gap * f64::from(rows.saturating_sub(1));
        let share = if tall == 0 {
            0.0
        } else {
            ((height - gaps - taken) / f64::from(tall)).max(min_h)
        };
        short.into_iter().map(|s| s.unwrap_or(share)).collect()
    }

    /// The height that the title and the lines of a panel take at the
    /// width `w`, each wrapped as the core wraps them.
    pub(crate) fn text_height(&self, panel: &Panel, w: f64) -> f64 {
        let body = self.ty("body", panel.style.as_ref());
        let mut top = self.lines_top(panel);
        if !panel.title.is_empty() {
            let local = (panel.title_style.as_ref()).filter(|_| !panel.lines.is_empty());
            let title = self.ty("heading", local);
            let more = title.lines_at(&panel.title, w).saturating_sub(1);
            top += f64::from(u32::try_from(more).unwrap_or(u32::MAX)) * title.line;
        }
        let lines: usize = match panel.columns() {
            Some(rows) => rows.iter().map(|(_, line)| body.lines_at(line, w)).sum(),
            None if !panel.lines.is_empty() => body.lines_at(&panel.text(), w),
            None if !panel.empty.is_empty() => body.lines_at(&panel.empty, w),
            None => 0,
        };
        top + f64::from(u32::try_from(lines).unwrap_or(u32::MAX)) * body.line
    }

    /// The top of the lines of a panel, below its title.
    pub(crate) fn lines_top(&self, panel: &Panel) -> f64 {
        if panel.title.is_empty() {
            return 0.0;
        }
        let title = self.ty("heading", panel.title_style.as_ref()).line;
        title + self.settings.value.scale().baseline
    }

    /// The height of a panel cut to whole lines of its text, so that its
    /// clip never cuts through a line.
    pub(crate) fn whole_lines(&self, panel: &Panel, h: f64) -> f64 {
        let (top, line) = (
            self.lines_top(panel),
            self.ty("body", panel.style.as_ref()).line,
        );
        (top + ((h - top) / line).floor() * line).clamp(0.0, h)
    }

    /// The box of a panel: that of its cells. One that stands alone on its
    /// page is as high as its lines when they need more, so that the page
    /// scrolls to the last one.
    pub(crate) fn place(&self, name: &str, panel: &Panel) -> Option<[f64; 4]> {
        let [x, y, w, h] = self.cell_place(name, panel)?;
        let alone = self.scenes.get(name)?.panels.len() == 1;
        let need = if alone {
            self.lines_need(panel, [y, w])
        } else {
            0.0
        };
        Some([x, y, w, h.max(need)])
    }

    /// The height that the lines of a panel at `y` with the width `w` take,
    /// the lift of the first baseline included.
    fn lines_need(&self, panel: &Panel, [y, w]: [f64; 2]) -> f64 {
        let body = self.ty("body", panel.style.as_ref());
        let top = self.lines_top(panel);
        self.lift(y, top, &body) + self.text_height(panel, w) - top
    }

    /// How far the content of a panel reaches down from the top of its
    /// box: its lines and their lift, at most the height of the box.
    fn extent(&self, name: &str, panel: &Panel) -> Option<f64> {
        let [_, _, w, h] = self.place(name, panel)?;
        let whole = self.lines_whole(name, panel);
        Some(h.min(whole.unwrap_or_else(|| self.text_height(panel, w))))
    }

    /// The height that the lines of a panel take from the top of its box,
    /// the lift of the first baseline included, or none for a panel with
    /// no lines.
    pub(crate) fn lines_whole(&self, name: &str, panel: &Panel) -> Option<f64> {
        let [_, y, w, _] = self
            .place(name, panel)
            .filter(|_| !panel.lines.is_empty())?;
        Some(self.lines_need(panel, [y, w]))
    }

    /// The height of the clip of a panel at `y` with the height `h`: whole
    /// lines. The lines of a panel start a lift below its top, and the page
    /// clips what lies under its edge, so a panel with lines counts its
    /// lines from where they start, from the room that the page leaves
    /// it: the edge never shows a part of a line (rv9ka-1, rtr3-1). A panel
    /// whose box holds all its lines shows them all or none: when the edge
    /// leaves less room, the panel waits until the page scrolls (mc-63).
    pub(crate) fn clip_height(&self, name: &str, panel: &Panel, [y, h]: [f64; 2]) -> f64 {
        let (Some(geo), false) = (self.geometry(name), panel.lines.is_empty()) else {
            return self.whole_lines(panel, h);
        };
        let scroll = self.scroll.get(name).copied().unwrap_or_default();
        let room = h.min(geo.text[1] + geo.text[3] - (y - scroll));
        if self.edge_takes(name, panel, [y, h]) {
            return 0.0;
        }
        let body = self.ty("body", panel.style.as_ref());
        let top = self.lift(y, self.lines_top(panel), &body);
        (top + ((room - top) / body.line).floor() * body.line).clamp(0.0, h)
    }

    /// How far the group of a panel reaches above its box: the baseline grid
    /// lifts a text by up to half a line, and the clip of the group, which
    /// starts at its top, never cuts what the lift raised (dj1-12).
    pub(crate) fn clip_pad(&self) -> f64 {
        (self.settings.value.scale().baseline / 2.0).ceil()
    }

    /// The height of the group of a panel: its clip and the pad above; none
    /// where the page edge takes the panel whole.
    pub(crate) fn group_height(&self, name: &str, panel: &Panel, at: [f64; 2]) -> f64 {
        match self.clip_height(name, panel, at) {
            0.0 => 0.0,
            clip => clip + self.clip_pad(),
        }
    }

    /// Whether the page edge takes a panel whole: its box holds all its
    /// lines and the room above the edge does not (mc-63). The box of its cells
    /// counts, not one that grew with its lines.
    pub(crate) fn edge_takes(&self, name: &str, panel: &Panel, [y, h]: [f64; 2]) -> bool {
        let (Some(geo), Some(whole)) = (self.geometry(name), self.lines_whole(name, panel)) else {
            return false;
        };
        let cell = self
            .cell_place(name, panel)
            .map_or(h, |[_, _, _, cell]| cell);
        let scroll = self.scroll.get(name).copied().unwrap_or_default();
        let room = geo.text[1] + geo.text[3] - (y - scroll);
        whole <= h.min(cell) && room + EDGE_SLACK < whole
    }

    /// Sets the clip of every panel of the current page again: the page
    /// edge lies elsewhere for them once the page scrolled.
    fn clip_panels(&self, name: &str) -> Vec<Command> {
        let (Some(scene), Some(geo)) = (self.scenes.get(name), self.geometry(name)) else {
            return Vec::new();
        };
        let indent = geo.note + geo.gap;
        let rule_of = |p: &Panel| match self.rule(name, p)? {
            Command::Create { id, props, .. } => Some(Command::Update {
                id,
                props: PropsUpdate {
                    color: props.color,
                    ..PropsUpdate::default()
                },
            }),
            _ => None,
        };
        (scene.panels.iter())
            .flat_map(|p| {
                let clip = self.place(name, p).map(|[_, y, w, h]| {
                    let size = [w + indent, self.group_height(name, p, [y, h])];
                    let props = PropsUpdate {
                        size: Some(size),
                        ..PropsUpdate::default()
                    };
                    Command::Update {
                        id: panel_id(name, &p.id),
                        props,
                    }
                });
                clip.into_iter().chain(rule_of(p))
            })
            .collect()
    }

    /// Creates one panel: a group with a clip, its title and its lines,
    /// and the notes in the margin left of it.
    /// One node per row, so that a row wraps and its note stays on
    /// its first line, flush right to the margin; `align` corrects both
    /// by what the core lays out.
    pub(crate) fn panel(&self, name: &str, panel: &Panel) -> Vec<Command> {
        let (Some([x, y, w, h]), Some(geo)) = (self.place(name, panel), self.geometry(name)) else {
            return Vec::new();
        };
        let at = Spot {
            name,
            id: panel_id(name, &panel.id),
            indent: geo.note + geo.gap,
            y,
            w,
            h,
            pad: self.clip_pad(),
        };
        let mut commands = vec![create(
            &at.id,
            NodeKind::Group,
            &panels_id(name),
            PropsUpdate {
                transform: Some(translate(x - at.indent, y - at.pad)),
                size: Some([w + at.indent, self.group_height(name, panel, [y, h])]),
                clip: Some(Some(chora_scene::Clip { radius: 0.0 })),
                opacity: panel.opacity,
                effects: self.blur_effect(panel).map(|e| vec![e]),
                ..PropsUpdate::default()
            },
        )];
        commands.extend(self.panel_title(&at, panel));
        commands.extend(self.panel_body(&at, panel));
        commands
    }

    /// The title node of a panel, if it has a title.
    fn panel_title(&self, at: &Spot, panel: &Panel) -> Option<Command> {
        if panel.title.is_empty() {
            return None;
        }
        let local = panel
            .title_style
            .as_ref()
            .filter(|_| !panel.lines.is_empty());
        let title = self.ty("heading", local);
        let y = self.lift(at.y, 0.0, &title);
        Some(at.add("title", at.text(&title, &panel.title, y, true)))
    }

    /// The rows, the lines or the empty text of a panel.
    fn panel_body(&self, at: &Spot, panel: &Panel) -> Vec<Command> {
        let top = self.lines_top(panel);
        let body = self.ty("body", panel.style.as_ref());
        if let Some(rows) = panel.columns() {
            self.panel_rows(at, panel, &rows)
        } else if !panel.lines.is_empty() {
            self.panel_lines(at, panel, top, &body)
        } else if !panel.empty.is_empty() {
            self.panel_empty(at, panel, top)
        } else {
            Vec::new()
        }
    }

    fn panel_rows(&self, at: &Spot, panel: &Panel, rows: &[(&str, &str)]) -> Vec<Command> {
        let top = self.lines_top(panel);
        let body = &self.ty("body", panel.style.as_ref());
        let mut commands = Vec::new();
        let note = self.ty("margin", panel.note_style.as_ref());
        let shown = lines_shown(at.h - top, body.line);
        let (mut above, margin) = (0, self.geometry(at.name).map_or(0.0, |geo| geo.note));
        for (i, (time, line)) in rows.iter().take(shown).enumerate() {
            let row = row_top(top, above, body.line);
            above += body.lines_at(line, at.w);
            let y = self.lift(at.y, row, body);
            let hit = ([at.indent, y + at.pad, at.w, body.line], body.ink());
            commands.extend(self.row_hit(at.name, &at.id, i, hit));
            let words = at.text(body, line, y, true);
            commands.push(at.add(&format!("line-{i}"), words));
            if !time.is_empty() {
                let y = self.lift(at.y, row, &note);
                let x = (margin - note.width(time)).max(0.0);
                let props = at.text_at(&note, time, [x, y], false);
                commands.push(at.add(&format!("note-{i}"), props));
            }
        }
        commands
    }

    fn panel_lines(&self, at: &Spot, panel: &Panel, top: f64, body: &Type) -> Vec<Command> {
        let mut commands = Vec::new();
        if at.name == manage::OVERVIEW {
            let hit = [at.indent, top + at.pad, at.w, body.line];
            commands.extend(self.overview_hits(at.name, &at.id, panel, hit));
        }
        let props = at.text(body, &panel.text(), self.lift(at.y, top, body), true);
        commands.push(at.add("lines", props));
        commands
    }

    fn panel_empty(&self, at: &Spot, panel: &Panel, top: f64) -> Vec<Command> {
        let plain = panel
            .style
            .clone()
            .map(|s| crate::config::Style { base: None, ..s });
        let quiet = self.quiet(&self.ty("body", plain.as_ref()));
        let props = at.text(&quiet, &panel.empty, self.lift(at.y, top, &quiet), true);
        vec![at.add("empty", props)]
    }

    /// The hit of each line of the overview.
    pub(crate) fn overview_hits(
        &self,
        name: &str,
        id: &str,
        panel: &Panel,
        [x, top, w, line]: [f64; 4],
    ) -> Vec<Command> {
        let ink = self.ty("body", panel.style.as_ref()).ink();
        let rows = (0..panel.lines.len()).map(|i| {
            let y = row_top(top, i, line);
            self.row_hit(name, id, i, ([x, y, w, line], ink))
        });
        rows.flatten().collect()
    }

    /// A type in `muted`: the words of an empty panel stay quiet.
    pub(crate) fn quiet(&self, ty: &Type) -> Type {
        let muted = self.settings.value.colors().get("muted").copied();
        let mut quiet = ty.clone();
        quiet.color = muted.unwrap_or(ty.color);
        quiet
    }

    /// Whether the rows of a scene take the pointer: not those of a scene
    /// with very many panels, which would build slowly.
    pub(crate) fn has_hits(&self, scene: &str) -> bool {
        (self.scenes.get(scene)).is_some_and(|s| s.panels.len() <= MAX_HIT_PANELS)
    }

    /// The hit and the focus mark of row `i` of a panel, at a box of the
    /// panel group: the hit spans the margin and the text.
    pub(crate) fn row_hit(
        &self,
        scene: &str,
        panel: &str,
        row: usize,
        (at, caps): ([f64; 4], Ink),
    ) -> Vec<Command> {
        if !self.has_hits(scene) {
            return Vec::new();
        }
        let [x, y, w, h] = at;
        let ink = (self.settings.value.colors().get("text").copied()).unwrap_or([0.0; 4]);
        let base = format!("{panel}-row-{row}");
        let mut commands = region::hit_nodes(&base, panel, ink, false).to_vec();
        commands.extend(region::hit_place(&base, [0.0, y, x + w, h], x, caps));
        commands
    }

    /// Moves what the core lays out to its place: the title of the head
    /// after the number, the notes of the panels of a scene flush right to
    /// the margin. One query reads the rects of all texts that show.
    /// A title that wraps pushes the lines down by its extra lines.
    /// below the panel
    pub(crate) fn align(&mut self, name: &str) -> Result<(), ClientError> {
        let rects = self.text_rects()?;
        let commands = self.align_commands(name, &rects);
        if commands.is_empty() {
            return Ok(());
        }
        self.apply(commands)
    }

    /// The moves of [`Self::align`] for the rects `rects` that the core
    /// gave the texts; none for a scene without a page or geometry.
    pub(crate) fn align_commands(
        &self,
        name: &str,
        rects: &HashMap<String, [f64; 4]>,
    ) -> Vec<Command> {
        let Some(scene) = self.scenes.get(name).cloned() else {
            return Vec::new();
        };
        let Some(geo) = self.geometry(name) else {
            return Vec::new();
        };
        let rect = |id: &str| rects.get(id).copied();
        let indent = geo.note + geo.gap;
        let pad = self.clip_pad();
        let mut commands = Vec::new();
        commands.extend(self.more_update(name, rects));
        commands.extend(self.align_head(name, &scene, &geo, &|id| rect(id)));
        for panel in &scene.panels {
            let id = panel_id(name, &panel.id);
            let mut y = self.lines_top(panel);
            if !panel.title.is_empty()
                && let Some([_, _, _, height]) = rect(&format!("{id}-title"))
            {
                let line = self.ty("heading", panel.title_style.as_ref()).line;
                y += (height - line).max(0.0);
            }
            let top_of_panel = self.place(name, panel).map_or(0.0, |p| p[1]);
            let Some(rows) = panel.columns() else {
                if !panel.lines.is_empty() && y > self.lines_top(panel) {
                    let body = self.ty("body", panel.style.as_ref());
                    let at = self.lift(top_of_panel, y, &body);
                    commands.push(move_to(format!("{id}-lines"), indent, at + pad));
                }
                continue;
            };
            let body = self.ty("body", panel.style.as_ref());
            let note = self.ty("margin", panel.note_style.as_ref());
            let wide = self.place(name, panel).map_or(0.0, |p| p[2] + indent);
            for (i, (time, _)) in rows.iter().enumerate() {
                let Some([_, _, _, height]) = rect(&format!("{id}-line-{i}")) else {
                    break;
                };
                let at = self.lift(top_of_panel, y, &body);
                commands.push(move_to(format!("{id}-line-{i}"), indent, at + pad));
                let hit = region::hit_place(
                    &format!("{id}-row-{i}"),
                    [0.0, at + pad, wide, height.max(body.line)],
                    indent,
                    body.ink(),
                );
                commands.extend(hit);
                let note_id = format!("{id}-note-{i}");
                if !time.is_empty()
                    && let Some([_, _, width, _]) = rect(&note_id)
                {
                    let x = (geo.note - width).max(0.0);
                    let at = self.lift(top_of_panel, y, &note);
                    commands.push(move_to(note_id, x, at + pad));
                }
                y += height.max(body.line);
            }
        }
        commands
    }

    /// Scrolls the page of the screen with the node `node` by `dy`, from its
    /// top to its last panel at the bottom of the text block, and aligns the
    /// texts that came up: the core lays out no text below the edge. The node
    /// is of the page that shows, or of one that still fades out over it.
    pub(crate) fn scroll_page(&mut self, node: &str, dy: f64) -> Result<(), ClientError> {
        let over =
            |n: &&String| wheel_id(n) == node || node.starts_with(&format!("{}-", panels_id(n)));
        let screen = (self.scenes.keys().find(over))
            .and_then(|page| self.home(page))
            .map(|output| &output.name);
        let shown = (self.screens())
            .find(|(output, _)| Some(&output.name) == screen)
            .and_then(|(_, page)| page.cloned());
        let Some(name) = shown else {
            return Ok(());
        };
        let most = self.scroll_most(&name);
        let old = self.scroll.get(&name).copied().unwrap_or_default();
        let new = (old + dy).clamp(0.0, most);
        if (new - old).abs() < f64::EPSILON {
            return Ok(());
        }
        self.end_writes()?;
        self.scroll.insert(name.clone(), new);
        let b = self.settings.value.scale().baseline;
        let mut commands = vec![move_to(panels_id(&name), 0.0, -2.0 * b - new)];
        commands.extend(self.clip_panels(&name));
        self.apply(commands)?;
        self.align(&name)
    }

    /// Scrolls the page that shows by `dy`, as the keys of a remote and of
    /// a keyboard do on a page that is longer than its room (rv9ka-1).
    pub(crate) fn scroll_current(&mut self, dy: f64) -> Result<(), ClientError> {
        let Some(name) = self.current.clone() else {
            return Ok(());
        };
        self.scroll_page(&wheel_id(&name), dy)
    }

    /// How far the page of a scene can scroll: from its top to the end of
    /// the lines of its last panel at the foot of the text block; none when
    /// its lines fit, so a page that fits again shows whole (rv9ka-1).
    /// Whole steps of the grid, so that the header cuts no line in half.
    pub(crate) fn scroll_most(&self, name: &str) -> f64 {
        let (Some(scene), Some(geo)) = (self.scenes.get(name), self.geometry(name)) else {
            return 0.0;
        };
        let bottom = (scene.panels.iter())
            .filter_map(|p| {
                let [_, y, _, _] = self.place(name, p)?;
                Some(y + self.extent(name, p)?)
            })
            .fold(0.0, f64::max);
        let b = self.settings.value.scale().baseline;
        ((bottom - geo.text[1] - geo.text[3]) / b).ceil().max(0.0) * b
    }

    /// The mark at the foot of the page, beside its text block, that says
    /// that more follows below (rmm1-4); it stays hidden until `align` or
    /// a scroll finds text under the edge of the page. A click on it scrolls
    /// to the next screen.
    pub(crate) fn more_mark(&self, name: &str) -> Vec<Command> {
        let Some(geo) = self.geometry(name) else {
            return Vec::new();
        };
        let b = self.settings.value.scale().baseline;
        let mut ty = self.ty("data", None);
        ty.color = (self.settings.value.colors().get("muted").copied()).unwrap_or(ty.color);
        let x = geo.text[0] + geo.text[2] + 4.0;
        let y = geo.text[1] + geo.text[3] - ty.line - 2.0 * b;
        let id = more_id(name);
        let place = PropsUpdate {
            transform: Some(translate(x, y)),
            visible: Some(false),
            ..PropsUpdate::default()
        };
        let area = [-MORE_ROOM, 0.0, 2.0 * MORE_ROOM + ty.size, ty.line];
        vec![
            create(&id, NodeKind::Group, &page_id(name), place),
            create(&format!("{id}-text"), NodeKind::Text, &id, ty.props("↓")),
            region::rect(&format!("{id}-hit"), &id, area, [0.0; 4]),
        ]
    }

    /// Shows the mark of the page when a text of its panels reaches under
    /// the edge of the page, so that a page that does not fit never
    /// looks as if it ended. The page clips its texts, so a text counts by
    /// where the lines of its panel end (rv9ka-1), and by its rect.
    pub(crate) fn more_update(
        &self,
        name: &str,
        rects: &HashMap<String, [f64; 4]>,
    ) -> Option<Command> {
        let (scene, geo) = (self.scenes.get(name)?, self.geometry(name)?);
        let edge = geo.text[1] + geo.text[3];
        let scroll = self.scroll.get(name).copied().unwrap_or_default();
        let below = scene.panels.iter().filter(|p| !p.is_empty()).any(|panel| {
            let prefix = format!("{}-", panel_id(name, &panel.id));
            let mut known = rects.iter().filter(|(id, _)| id.starts_with(&prefix));
            let lines_end = self.place(name, panel).is_some_and(|[_, y, _, _]| {
                let end = y - scroll + self.extent(name, panel).unwrap_or_default();
                end > edge + EDGE_SLACK
            });
            lines_end || known.any(|(_, [_, y, _, h])| y + h > edge + EDGE_SLACK)
        });
        Some(Command::Update {
            id: more_id(name),
            props: PropsUpdate {
                visible: Some(below),
                ..PropsUpdate::default()
            },
        })
    }

    /// The rect that the core lays out a node at: x, y, width, height.
    pub(crate) fn rect(&mut self, id: &str) -> Result<Option<[f64; 4]>, ClientError> {
        Ok(self.rects(std::iter::once(id.to_owned()))?.remove(id))
    }

    /// The rects that the core lays out nodes at, by node, in one round
    /// trip: each trip waits behind a frame that the core draws. A node
    /// that the core laid out nowhere yet has none.
    pub(crate) fn rects(
        &mut self,
        ids: impl Iterator<Item = String>,
    ) -> Result<HashMap<String, [f64; 4]>, ClientError> {
        let ids: Vec<String> = ids.collect();
        let calls = (ids.iter())
            .map(|id| {
                let query = serde_json::to_value(Query::new(format!("id:{id}")))?;
                Ok(("scene.query", query))
            })
            .collect::<Result<Vec<_>, ClientError>>()?;
        let mut rects = HashMap::new();
        for (id, answer) in ids.into_iter().zip(self.rt.conn.call_all(&calls)?) {
            if let Some(rect) = answer?.get(0).and_then(laid) {
                rects.insert(id, rect);
            }
        }
        Ok(rects)
    }

    /// The rects that the core lays out the visible texts of the plugin
    /// at, by node, with one query: each query costs the core a walk
    /// over the scene.
    pub(crate) fn text_rects(&mut self) -> Result<HashMap<String, [f64; 4]>, ClientError> {
        let query = Query {
            selector: format!("owner:{NAME} kind:text"),
            filter: Some(Filter {
                visible: true,
                ..Filter::default()
            }),
        };
        let nodes: Vec<Value> = self.rt.conn.call("scene.query", query)?;
        let rects = (nodes.iter()).filter_map(|n| Some((n["id"].as_str()?.to_owned(), laid(n)?)));
        Ok(rects.collect())
    }

    /// The effect of the blur of a panel, if it has one and the watchdog
    /// of the core did not drop the effects.
    pub(crate) fn blur_effect(&self, panel: &Panel) -> Option<ShaderEffect> {
        let radius = (panel.blur).filter(|r| *r > 0.0 && self.shaders == Shaders::On)?;
        Some(ShaderEffect {
            shader: self.blur.to_string_lossy().into_owned(),
            uniforms: [("radius".into(), Uniform::Float(radius))].into(),
        })
    }
}

/// How many lines of a height are shown, the last one cut off as well.
fn lines_shown(height: f64, line: f64) -> usize {
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a non-negative line count of the body"
    )]
    let shown = (height / line).ceil().max(0.0) as usize;
    shown
}

/// The top of row `i` of lines that are `line` high, from `top`.
fn row_top(top: f64, i: usize, line: f64) -> f64 {
    #[expect(clippy::cast_precision_loss, reason = "rows of one screen")]
    let rows = i as f64;
    top + rows * line
}

/// Where one panel sits: its id, margin indent and box.
struct Spot<'a> {
    name: &'a str,
    id: String,
    indent: f64,
    y: f64,
    w: f64,
    h: f64,
    pad: f64,
}

impl Spot<'_> {
    /// A text node of the panel at the indent.
    fn text(&self, ty: &Type, text: &str, y: f64, wrap: bool) -> PropsUpdate {
        self.text_at(ty, text, [self.indent, y], wrap)
    }

    fn text_at(&self, ty: &Type, text: &str, [x, y]: [f64; 2], wrap: bool) -> PropsUpdate {
        PropsUpdate {
            transform: Some(translate(x, y + self.pad)),
            max_width: wrap.then_some(self.w),
            ..ty.props(text)
        }
    }

    /// A child text node `part` of the panel group.
    fn add(&self, part: &str, props: PropsUpdate) -> Command {
        create(
            &format!("{}-{part}", self.id),
            NodeKind::Text,
            &self.id,
            props,
        )
    }
}

#[cfg(test)]
mod tests {
    use chora_kit::runtime::Plugin as _;
    use serde_json::json;

    use super::{Command, NodeKind};

    /// The demo's "Overnight" panel, as demo/services.py sets it.
    fn overnight() -> serde_json::Value {
        json!({"scene": "morning", "panel": "overnight", "title": "Overnight",
            "lines": ["Coder: tidied the notes for Friday.", "Coder: nothing needs you before the standup."]})
    }

    /// The top of every text of every panel of a page in the box of its
    /// group, whose clip starts at 0: what is above it is cut.
    fn tops(mc: &crate::Mc, scene: &str) -> Vec<(String, f64)> {
        let texts = |command: Command| match command {
            Command::Create {
                id,
                kind: NodeKind::Text,
                props,
                ..
            } => props.transform.map(|t| (id, t.matrix()[13])),
            _ => None,
        };
        let panels = &mc.scenes[scene].panels;
        let made = panels.iter().flat_map(|p| mc.panel(scene, p));
        made.filter_map(texts).collect()
    }

    /// The rows stand below each other and the notes flush right to the
    /// margin before the core lays them out: it lays out no text below the
    /// edge of a page, where they lay on each other and at the left.
    #[test]
    fn the_rows_of_a_panel_have_their_places_from_the_start() {
        let core = chora_kit::testing::FakeCore::start().selecting();
        core.answer_with("state.get", json!({"shown": []}));
        let mut mc = crate::testing::mc_on(&core, "rows-from-the-start", [1280, 720]);
        let lines = ["9:30\tOne\nTwo\nThree", "14:00\tFour"];
        let day = json!({"scene": "morning", "panel": "day", "lines": lines});
        mc.method("panel.set", day).unwrap();
        let place = |part: &str| {
            let id = format!("{}-{part}", crate::panel_id("morning", "day"));
            let panel = mc.scenes["morning"].panels.iter().find(|p| p.id == "day");
            let made = mc.panel("morning", panel.unwrap());
            let matrix = made.into_iter().find_map(|command| match command {
                Command::Create {
                    id: made, props, ..
                } if made == id => props.transform,
                _ => None,
            });
            let m = *matrix.unwrap().matrix();
            [m[12], m[13]]
        };
        let line = mc.ty("body", None).line;
        assert_eq!(place("line-1")[1] - place("line-0")[1], 3.0 * line);
        let note = mc.ty("margin", None);
        let ends =
            [("note-0", "9:30"), ("note-1", "14:00")].map(|(n, t)| place(n)[0] + note.width(t));
        assert!((ends[0] - ends[1]).abs() < 0.01, "{ends:?}");
    }

    /// The heading of a panel is never cut by the clip of its panel (dj1-12):
    /// the baseline grid lifts a text by up to half a line, and the lift of
    /// the title of "Overnight" went above the clip of its group, so that the
    /// panel above it hid half the heading. Every size of the demo and
    /// both looks.
    #[test]
    fn no_text_of_a_panel_starts_above_the_clip_of_its_panel() {
        for (i, dark) in [false, true].into_iter().enumerate() {
            for size in [
                [1920, 1080],
                [1280, 720],
                [1440, 900],
                [1366, 768],
                [2560, 1440],
            ] {
                let core = chora_kit::testing::FakeCore::start().selecting();
                core.answer_with("state.get", json!({"shown": []}));
                let dir = format!("clip-top-{i}-{}x{}", size[0], size[1]);
                let mut mc = crate::testing::mc_on(&core, &dir, size);
                mc.settings.value.common.system.appearance.dark = Some(dark);
                mc.method("panel.set", overnight()).unwrap();
                let cut: Vec<_> = tops(&mc, "morning")
                    .into_iter()
                    .filter(|(_, y)| *y < 0.0)
                    .map(|(id, y)| format!("{id} at {y}"))
                    .collect();
                assert!(
                    cut.is_empty(),
                    "dark {dark} at {size:?}: above its clip: {}",
                    cut.join(", ")
                );
            }
        }
    }

    /// The title of a page in a large text size lay over the column at the
    /// right: the head shows as large as it has room, and at its own size
    /// nothing gives way.
    #[test]
    fn the_head_of_a_page_ends_before_the_column() {
        for (size, percent) in [([1366, 768], 100), ([1366, 768], 150), ([1920, 1200], 150)] {
            let (mut mc, model) = crate::testing::mc(&format!("head-{}-{percent}", size[0]), size);
            let file = mc.settings.file().to_owned();
            chora_kit::testing::set_system(&mut mc, &file, "appearance.text_size", percent);
            let pages: Vec<String> = mc.scenes.keys().cloned().collect();
            for page in pages {
                mc.show(&page, false).unwrap();
                let scene = mc.scenes[&page].clone();
                if !crate::Mc::has_chapter(&scene) {
                    continue;
                }
                let [number, title] = mc.head_types(&page, &scene);
                let words = scene
                    .chapter
                    .title
                    .clone()
                    .unwrap_or_else(|| crate::title_of(&page));
                let wide = |ty: &crate::config::Type, text: &str| {
                    ty.width(ty.props(text).text.as_deref().unwrap())
                };
                let widths = [wide(&number, &mc.number(&page)), wide(&title, &words)];
                let geo = mc.geometry(&page).unwrap();
                let moved = mc.align_head(&page, &scene, &geo, &|id| {
                    let width = widths[usize::from(id.ends_with("-title"))];
                    Some([0.0, 0.0, width, title.line])
                });
                mc.apply(moved).unwrap();
                let model = model.lock().unwrap();
                let node = model
                    .scene
                    .node(&super::chapter_id(&page, "title"))
                    .unwrap();
                let end = node.props.transform.translation_2d().0 + widths[1];
                let right = mc
                    .boxes_of(&page)
                    .get(&crate::region::Region::Right)
                    .copied();
                let right = right.map_or(f64::from(size[0]), |column| column[0]);
                assert!(end < right, "{page} at {percent}: {end} after {right}");
                assert_eq!(node.props.font_size, Some(title.size));
                let own = mc.ty("chapter", None).size;
                assert!(percent > 100 || title.size >= own, "{page} at its own size");
            }
        }
    }
}
