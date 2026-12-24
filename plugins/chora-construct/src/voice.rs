//! Voice glue: the questions of the voice agent, which hide the hints,
//! the tick of the hints, and the pane labels. The HUD host
//! draws the voice HUD and the questions.

use chora_kit::modes::Mode;

use super::{
    ClientError, Command, Construct, Look, PropsUpdate, Transform, Value, hud, space, update,
};

/// Whether a label `w` wide, cut when its pane was `made` wide, still serves a pane `cap` wide now: it is
/// never wider than its pane, and one that was cut is drawn again once its pane has grown by 16 px.
fn label_fits(w: f64, made: f64, cap: f64) -> bool {
    w <= cap.max(hud::LABEL_MIN) && (w < made - 0.5 || cap < made + 16.0)
}

/// Whether the pane label hides: it hides while any of `reasons` holds;
/// the last is an open cube, stood back or stepped into a face, where a
/// label would float over a face or the cube.
pub(crate) fn label_hidden(reasons: &[bool]) -> bool {
    reasons.iter().any(|r| *r)
}

/// Whether a pane whose box on the output is `[left, top, right, bottom]`
/// gets a label of its own in the walk: at least 40 % of its width is on
/// an output `width` wide (every pane has a label, the brief).
pub(crate) fn neighbour_shows([left, _, right, _]: [f64; 4], width: f64) -> bool {
    let all = right - left;
    let seen = right.min(width) - left.max(0.0);
    all > 0.0 && seen >= 0.4 * all
}

/// The room between the labels of the panes and the edge of the screen.
const LENS_EDGE: f64 = 8.0;

impl Construct {
    /// An event `voice.KIND` of the voice agent: an open question hides
    /// the hints.
    pub(crate) fn follow(&mut self, event: &str, data: &Value) -> Result<(), ClientError> {
        if event == "voice.confirm" {
            self.asked = data["done"] != true && data.get("prompt").is_some();
            self.draw_hints()?;
        }
        Ok(())
    }

    /// Whether the elements of the construct show.
    pub(crate) fn shows_hud(&self) -> bool {
        self.active && self.output.is_some()
    }

    /// The hints, at each turn of the loop.
    pub(crate) fn tick(&mut self) -> Result<(), ClientError> {
        self.draw_hints()
    }

    /// The pane label: the name of the pane under the pointer, else of the
    /// pane ahead, 8 below its bottom edge; hidden while flown in, while
    /// the list is open, and when the pane does not show. The text and the
    /// pill change only with the pane and with the glass of the theme.
    pub(crate) fn label_commands(&mut self) -> Vec<Command> {
        let away = [
            self.flown.is_some(),
            self.moving.is_some(),
            !self.lifts.is_empty(),
            self.cube.as_ref().is_some_and(crate::cube::Host::steps),
            self.effects.animating(),
            self.list.is_some(),
            self.help,
            self.glide.as_ref().is_some_and(|g| g.into.is_some()),
        ];
        let cube = self.cube.is_some();
        let stood_back = (self.cube.as_ref()).is_some_and(|c| c.view().mode() == Mode::Navigate);
        let hidden = label_hidden(&[away.iter().any(|a| *a), cube]);
        let pick = if hidden {
            None
        } else {
            self.focus().filter(|k| self.shows_whole(*k))
        };
        let glass = Some(self.glass_now());
        if self.label_glass != glass {
            self.label_glass = glass;
            self.label_text.clear();
            for (_, text, ..) in self.neighbours.values_mut() {
                text.clear();
            }
        }
        let mut commands = self.focus_label(pick);
        let beside_hidden = away.iter().any(|a| *a) || (cube && !stood_back);
        commands.extend(self.neighbour_labels(pick, beside_hidden, stood_back));
        commands
    }

    /// The labels of the other panes that show at least 40 % (every pane
    /// has a label, the brief), named at 60 % and 8 below their bottom
    /// edge. None while the label hides.
    pub(crate) fn neighbour_labels(
        &mut self,
        focus: Option<usize>,
        hidden: bool,
        stood_back: bool,
    ) -> Vec<Command> {
        let want: Vec<(usize, [f64; 4])> = if hidden || (focus.is_none() && !stood_back) {
            Vec::new()
        } else {
            (0..self.panes.len())
                .filter(|k| {
                    Some(*k) != focus
                        && !self.backs.contains(&self.panes[*k].name)
                        && self.shows_whole(*k)
                        && !self.foot_covered(*k)
                })
                .filter_map(|k| {
                    let p = &self.panes[k];
                    let b = space::screen_box(&self.lens, &self.pose, p.at, p.size, p.yaw)?;
                    neighbour_shows(b, self.lens.w).then_some((k, b))
                })
                .collect()
        };
        let mut commands = Vec::new();
        let mut order: Vec<(f64, f64, usize)> = want
            .iter()
            .map(|(k, b)| {
                let inside = |x: f64| x.round().clamp(LENS_EDGE, self.lens.w - LENS_EDGE);
                (inside(b[0]), inside(b[2]), *k)
            })
            .collect();
        order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        let pills = Self::row_pills(
            &order.iter().map(|e| e.0).collect::<Vec<f64>>(),
            &order.iter().map(|e| e.1).collect::<Vec<f64>>(),
        );
        let gone: Vec<usize> = self
            .neighbours
            .iter()
            .filter(|(k, (name, ..))| {
                (order.iter()).all(|(_, _, w)| *w != **k || self.panes[*w].name != *name)
            })
            .map(|(k, _)| *k)
            .collect();
        for k in gone {
            self.neighbours.remove(&k);
            commands.push(Command::Remove {
                id: hud::neighbour_id(k),
                to: None,
            });
        }
        for ((_, right, k), (left, width)) in order.iter().zip(&pills) {
            let row = Some((*left, *width));
            let drawn = self.neighbour_width(*k, (*right - *left).floor(), row, &mut commands);
            commands.push(self.place_neighbour(*k, drawn, row.map(|(l, _)| l)));
        }
        commands
    }

    /// The pills of the panes from `lefts` to `rights`, in order: each
    /// under its pane and as wide, but its start moves by half a unit of
    /// the guide at most, so that the gap to the pill before it is whole
    /// units and one at least, whatever the edges of the panes round to
    /// (D21).
    #[must_use]
    pub fn row_pills(lefts: &[f64], rights: &[f64]) -> Vec<(f64, f64)> {
        let unit = crate::hints::GAP;
        let mut out: Vec<(f64, f64)> = Vec::with_capacity(lefts.len());
        for (&left, &right) in lefts.iter().zip(rights) {
            let x = out.last().map_or(left, |(x, w)| {
                let end = x + w;
                end + ((left - end) / unit).round().max(1.0) * unit
            });
            out.push((x, (right - x).max(16.0)));
        }
        out
    }

    /// The width of the label of pane `k`, `cap` wide at most, drawn into `commands` when it is new or
    /// no longer serves; `row` is the left edge and the width of a pane of a laid row, whose pill takes
    /// the width of its pane.
    fn neighbour_width(
        &mut self,
        k: usize,
        cap: f64,
        row: Option<(f64, f64)>,
        commands: &mut Vec<Command>,
    ) -> f64 {
        let name = self.pane_title(k);
        let known = self.neighbours.get(&k);
        if let Some((_, text, w, made)) = known
            && *text == name
            && match row {
                Some((_, full)) => (*w - full).abs() < 0.5,
                None => label_fits(*w, *made, cap),
            }
        {
            return *w;
        }
        if known.is_some() {
            commands.push(Command::Remove {
                id: hud::neighbour_id(k),
                to: None,
            });
        }
        let draw = |s: &Self| match row {
            Some((_, full)) => s.styled().neighbour_label_of(k, &name, full),
            None => s.styled().neighbour_label(k, &name, cap),
        };
        let fitted = self.fitted(|s| draw(s));
        let (drawn, w) = fitted.unwrap_or_else(|err| {
            crate::log::log_warn!("chora-construct: measure the label: {err}");
            draw(self)
        });
        commands.extend(drawn);
        self.neighbours
            .insert(k, (self.panes[k].name.clone(), name, w, cap));
        w
    }

    /// Moves the label of pane `k` of `width` under the pane, inside the
    /// output, so that a pane cut by its edge keeps its name; the pill of a
    /// laid row (`left` is its left edge) hangs at the left edge of its pane.
    fn place_neighbour(&self, k: usize, width: f64, left: Option<f64>) -> Command {
        let pane = &self.panes[k];
        let matrix = space::pane_matrix(&self.lens, &self.pose, pane.at, pane.size, pane.yaw);
        let [x, y] = space::bottom_middle(&matrix, pane.size);
        let unit = self.settings.value.style.unit;
        let x = left.unwrap_or_else(|| (x - width / 2.0).round());
        let x = x.clamp(8.0, (self.lens.w - width - 8.0).max(8.0));
        update(
            &hud::neighbour_id(k),
            PropsUpdate {
                transform: Some(Transform::translate(x, (y + unit).round(), 0.0)),
                ..PropsUpdate::default()
            },
        )
    }

    fn focus_label(&mut self, pick: Option<usize>) -> Vec<Command> {
        let Some(k) = pick else {
            return match self.labelled.take() {
                Some(_) => Look::label_hide(),
                None => Vec::new(),
            };
        };
        let fresh = self.labelled.is_none();
        let drawn = self.label_drawn;
        let name = self.pane_title(k);
        let fitted = self.fitted(|s| s.styled().label(&name, fresh, drawn));
        let (label, pill) = fitted.unwrap_or_else(|err| {
            crate::log::log_warn!("chora-construct: measure the label: {err}");
            self.styled().label(&name, fresh, drawn)
        });
        let pane = &self.panes[k];
        let matrix = space::pane_matrix(&self.lens, &self.pose, pane.at, pane.size, pane.yaw);
        let [x, y] = space::bottom_middle(&matrix, pane.size);
        let unit = self.settings.value.style.unit;
        let place = Transform::translate((x - pill / 2.0).round(), (y + unit).round(), 0.0);
        let mut commands = vec![update(
            hud::LABEL,
            PropsUpdate {
                transform: Some(place),
                ..PropsUpdate::default()
            },
        )];
        if self.labelled.as_deref() != Some(pane.name.as_str()) || self.label_text != name {
            self.labelled = Some(pane.name.clone());
            self.label_text = name;
            self.label_drawn = true;
            commands.extend(label);
        }
        commands
    }

    /// The label text of a pane: the title of its window, or what
    /// `names::pane_label` makes of a window without one; the title of a
    /// note, the display name of a window manager, and the name of any
    /// other pane.
    pub(crate) fn pane_title(&mut self, k: usize) -> String {
        let pane = &self.panes[k];
        if let crate::Content::Note { title, .. } = &pane.content {
            return title.clone();
        }
        let fallback = match &pane.content {
            crate::Content::Manager { manager } => crate::names::manager_name(manager),
            _ => pane.name.clone(),
        };
        let Some(surface) = pane.window().map(str::to_owned) else {
            return fallback;
        };
        let command = match &pane.content {
            crate::Content::Window { command } => command.clone(),
            _ => None,
        };
        let label = self.window_label(&surface, command.as_deref());
        if label.is_empty() { fallback } else { label }
    }

    /// The label of the window `surface` that was started with `command`,
    /// from what the core knows of it now.
    pub(crate) fn window_label(&mut self, surface: &str, command: Option<&str>) -> String {
        let info = (self.rt.conn.query(&format!("id:{surface}")).ok())
            .and_then(|nodes| nodes.into_iter().next()?.surface)
            .unwrap_or_default();
        crate::names::pane_label(
            (info.title.as_deref(), info.app_id.as_deref()),
            (command, &self.settings.value.terminal),
            chora_kit::words::Language::of_session(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::label_hidden;

    /// The cube stands between the panes of the recording: the labels of
    /// the panes at its right were chained to those at its left and lay
    /// on the cube (0:56 of the take of 512e4e6f0).
    #[test]
    fn a_pill_stays_under_its_pane_across_a_gap() {
        let (lefts, rights) = ([32.0, 215.0, 917.0, 1097.0], [207.0, 364.0, 1089.0, 1271.0]);
        let pills = super::Construct::row_pills(&lefts, &rights);
        for ((x, w), (left, right)) in pills.iter().zip(lefts.iter().zip(rights)) {
            assert!((x - left).abs() <= 4.0, "a pill at {x} of a pane at {left}");
            assert!(
                (x + w - right).abs() <= 4.0,
                "a pill to {} of {right}",
                x + w
            );
        }
        for pair in pills.windows(2) {
            let gap = pair[1].0 - (pair[0].0 + pair[0].1);
            assert!(gap >= 8.0 && gap % 8.0 == 0.0, "a gap of {gap}");
        }
    }

    #[test]
    fn a_pane_label_hides_while_a_cube_is_open_stood_back_or_stepped_in() {
        assert!(!label_hidden(&[false; 7]), "walking shows the label");
        let mut with_cube = [false; 7];
        with_cube[6] = true;
        assert!(label_hidden(&with_cube), "no label over a face or the cube");
    }

    #[test]
    fn a_neighbour_pane_has_a_label_when_40_percent_of_it_is_on_screen() {
        use super::neighbour_shows;
        assert!(neighbour_shows([0.0, 0.0, 329.0, 340.0], 1280.0), "whole");
        assert!(neighbour_shows([-190.0, 0.0, 330.0, 340.0], 1280.0), "63 %");
        assert!(
            !neighbour_shows([-310.0, 0.0, 200.0, 340.0], 1280.0),
            "under 40 %"
        );
        assert!(
            neighbour_shows([1100.0, 0.0, 1400.0, 340.0], 1280.0),
            "60 %"
        );
        assert!(
            !neighbour_shows([1200.0, 0.0, 1600.0, 340.0], 1280.0),
            "20 %"
        );
        assert!(!neighbour_shows([5.0, 0.0, 5.0, 340.0], 1280.0), "no width");
    }
    /// The edges of two panes round to 100 and 201, and the next left
    /// edge to 208: the pills of the roundings stand 7 apart, the pills
    /// of the row stand 8.
    #[test]
    fn the_pill_of_a_row_leaves_the_whole_gap() {
        let pills = super::Construct::row_pills(&[100.0, 208.0], &[201.0, 300.0]);
        assert_eq!(pills[0], (100.0, 101.0));
        assert_eq!(pills[1].0 - (pills[0].0 + pills[0].1), 8.0);
    }
}
