//! The names of the panes (docs/construct-style.md, rules 10 and 11): one
//! line of bare text on the floor under each pane that shows. The pane
//! ahead, or under the pointer, has its name in full strength, the others
//! a quieter one. The setting `labels` hides them.

mod resting;

use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use super::{
    ClientError, Command, Construct, PropsUpdate, Value,
    hud::{self, Role},
    space, update,
};
use crate::view::Mode;
use chora_kit::zoom;
use chora_kit::{glass::Type, runtime};
use chora_scene::{InputMode, NodeKind, ipc::RpcError};

const ROLE: Role = Role::Face(Type::Small, 500);
/// A name while the camera sees all windows at once, which stand small
/// then, and the least room that it is cut to.
const LARGE: Role = Role::Face(Type::Text, 500);
pub(crate) const LARGE_ROOM: f64 = 160.0;
/// The line of a name, which shows in the text size of the person.
pub(crate) const HEIGHT: f64 = 20.0;
/// The widest name; a longer one ends with an ellipsis.
pub(crate) const WIDEST: f64 = 320.0;
/// The room between a name and the edge of the screen or anything else on
/// it. A name that hid for want of it comes back at twice the room.
pub(crate) const CLEAR: f64 = 8.0;
/// How much wider its pane grows before a cut name is cut anew.
const REGROW: f64 = 16.0;
/// How long the pointer rests on a pane before a hidden name shows.
const REST: Duration = Duration::from_millis(400);

/// The name of a pane as it is drawn.
#[derive(Debug)]
pub(crate) struct Label {
    /// The pane; its index may pass to another one.
    pane: String,
    name: String,
    /// The part of the name that is drawn.
    shown: String,
    pub(crate) width: f64,
    /// The room that the name was cut to, and its role.
    cap: f64,
    role: Role,
    /// The factor of the text size in which it shows.
    zoom: f64,
    /// The opacity; 0 while it hides.
    pub(crate) level: f64,
    /// The box where it shows on the screen.
    pub(crate) place: [f64; 4],
}

impl Label {
    /// Whether it still serves its pane, called `name` and `cap` wide now.
    fn serves(&self, name: &str, cap: f64, zoom: f64) -> bool {
        let grew = self.shown != self.name && cap >= self.cap + REGROW;
        let sized = (self.zoom - zoom).abs() < f64::EPSILON;
        sized && self.name == name && self.width <= cap && !grew
    }
}

/// The pane under the pointer while the names are hidden.
#[derive(Debug)]
pub(crate) struct Rest {
    pane: String,
    since: Instant,
    told: bool,
}

/// The group that carries the name of pane `k`; its text node fades.
#[must_use]
pub(crate) fn id(k: usize) -> String {
    format!("construct-label-{k}")
}

fn text_id(k: usize) -> String {
    format!("construct-label-{k}-text")
}

/// The meta of a text that stands bare on the floor: the layout audit
/// holds it to touch no surface.
#[must_use]
pub(crate) fn on_floor() -> BTreeMap<String, String> {
    BTreeMap::from([("on".to_owned(), "floor".into())])
}

/// The opacity of a quiet name in the colour `ink`: 4.5 to 1 or more on
/// the darkest shadow of the light floor and on the brightest mirror image
/// of the dark one.
#[must_use]
pub(crate) fn quiet(ink: [f64; 4]) -> f64 {
    if ink[0] > 0.5 { 0.85 } else { 0.75 }
}

/// Whether a pane whose box on the output is `[left, top, right, bottom]`
/// has a name: at least 40 % of its width is on an output `width` wide.
fn enough_shows([left, _, right, _]: [f64; 4], width: f64) -> bool {
    let all = right - left;
    let seen = right.min(width) - left.max(0.0);
    all > 0.0 && seen >= 0.4 * all
}

/// The box `b` with `room` around it.
fn wider(b: [f64; 4], room: f64) -> [f64; 4] {
    [b[0] - room, b[1] - room, b[2] + room, b[3] + room]
}

/// The top-left corner of a name `width` wide under the bottom edge from
/// `a` to `b` on a screen `screen` wide: in the middle of the part of the
/// edge that shows, `CLEAR` under the lowest point of it over the name.
fn under_edge(a: [f64; 2], b: [f64; 2], width: f64, screen: f64) -> [f64; 2] {
    let (left, right) = if a[0] <= b[0] { (a, b) } else { (b, a) };
    let inside = |x: f64| x.clamp(CLEAR, screen - CLEAR);
    let middle = f64::midpoint(inside(left[0]), inside(right[0]));
    let x = (middle - width / 2.0).clamp(CLEAR, (screen - width - CLEAR).max(CLEAR));
    let slope = (right[1] - left[1]) / (right[0] - left[0]).max(1.0);
    let foot = |x: f64| left[1] + (x.clamp(left[0], right[0]) - left[0]) * slope;
    [x.round(), (foot(x).max(foot(x + width)) + CLEAR).round()]
}

impl Construct {
    /// The names of the panes: none while the camera is in a pane, while
    /// something is held or flies, and under the list and the key list.
    pub(crate) fn label_commands(&mut self) -> Vec<Command> {
        let mut commands = self.forget_labels();
        commands.extend(self.ink_labels());
        let focus = self.focus();
        let quiet = quiet(self.glass_now().text);
        let named = self.panes_to_name(focus);
        let mut placed: Vec<[f64; 4]> = Vec::new();
        for &k in &named {
            commands.extend(self.write_label(k));
            let Some(at) = self.free_place(k, &placed) else {
                commands.extend(self.fade_label(k, 0.0));
                continue;
            };
            placed.push(at);
            if let Some(label) = self.labels.get_mut(&k) {
                label.place = at;
            }
            let place = PropsUpdate {
                transform: Some(zoom::at([at[0], at[1]], self.zoom())),
                ..PropsUpdate::default()
            };
            commands.push(update(&id(k), place));
            let level = if focus == Some(k) { 1.0 } else { quiet };
            commands.extend(self.fade_label(k, level));
        }
        let others: Vec<usize> = (self.labels.keys().copied())
            .filter(|k| !named.contains(k))
            .collect();
        for k in others {
            commands.extend(self.fade_label(k, 0.0));
        }
        commands
    }

    /// The pane whose name shows at a point of the screen. The name is the
    /// handle of its pane: a drag on it moves the pane.
    pub(crate) fn name_at(&self, [x, y]: [f64; 2]) -> Option<usize> {
        let hit = |label: &Label| {
            let [left, top, right, bottom] = label.place;
            label.level > 0.0 && (left..right).contains(&x) && (top..bottom).contains(&y)
        };
        let mut labels = self.labels.iter();
        labels.find_map(|(k, label)| hit(label).then_some(*k))
    }

    /// The title of a window changed, as after a save: the name under its
    /// pane and the open window list say the new one.
    pub(crate) fn name_follows(&mut self, surface: &str) -> Result<(), ClientError> {
        let named = |p: &crate::Pane| p.window() == Some(surface);
        if let Some(k) = self.panes.iter().position(named) {
            let before = self.labels.get(&k).map(|label| label.name.clone());
            if before.is_some_and(|name| name != self.pane_title(k)) {
                let commands = self.label_commands();
                self.rt.conn.try_apply(commands)?;
            }
            self.draw_rests()?;
        }
        self.list_follows()
    }

    /// Takes the names away whose pane has gone or has another index.
    fn forget_labels(&mut self) -> Vec<Command> {
        let panes = &self.panes;
        let gone: Vec<usize> = (self.labels.iter())
            .filter(|(k, label)| panes.get(**k).is_none_or(|p| p.name != label.pane))
            .map(|(k, _)| *k)
            .collect();
        gone.into_iter().map(|k| self.drop_label(k)).collect()
    }

    fn drop_label(&mut self, k: usize) -> Command {
        self.labels.remove(&k);
        Command::Remove {
            id: id(k),
            to: None,
        }
    }

    /// Takes every name away, for a space that is drawn anew.
    pub(crate) fn drop_labels(&mut self) -> Vec<Command> {
        let all: Vec<usize> = self.labels.keys().copied().collect();
        all.into_iter().map(|k| self.drop_label(k)).collect()
    }

    /// The names in the colour of the theme, which changes with each frame
    /// while the space cross-fades.
    fn ink_labels(&mut self) -> Vec<Command> {
        let ink = self.glass_now().text;
        if self.label_ink.replace(ink) == Some(ink) {
            return Vec::new();
        }
        (self.labels.iter())
            .map(|(k, label)| {
                let props = PropsUpdate {
                    color: Some(ink),
                    opacity: Some(label.level),
                    ..PropsUpdate::default()
                };
                update(&text_id(*k), props)
            })
            .collect()
    }

    /// The panes that get a name, the one in `focus` first, then from near
    /// to far: a name that finds no room gives way to those before it.
    fn panes_to_name(&mut self, focus: Option<usize>) -> Vec<usize> {
        let rested = self.rested_pane();
        if self.labels_give_way() {
            return Vec::new();
        }
        if !self.settings.value.labels && !self.asked && self.overview.is_none() {
            return rested.into_iter().collect();
        }
        let mut panes: Vec<(bool, f64, usize)> = (0..self.panes.len())
            .filter(|k| !self.backs.contains(&self.panes[*k].name) && self.shows_whole(*k))
            .filter(|k| {
                let b = self.screen_box_of(&self.panes[*k]);
                enough_shows(b, self.lens.w)
            })
            .map(|k| {
                let far = space::depth(&self.pose, self.panes[k].at);
                (focus != Some(k), far, k)
            })
            .filter(|(_, far, _)| *far > 0.0)
            .collect();
        panes.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
        panes.into_iter().map(|(.., k)| k).collect()
    }

    /// Whether no name shows now: on the way into a pane or in it, in a
    /// drag, in a step or a turn of the cube, and under the lists.
    fn labels_give_way(&self) -> bool {
        let in_the_cube =
            (self.cube.as_ref()).is_some_and(|c| c.steps() || c.view().mode() != Mode::Navigate);
        in_the_cube
            || self.flown.is_some()
            || self.moving.is_some()
            || !self.lifts.is_empty()
            || self.effects.animating()
            || self.list.is_some()
            || self.help
            || self.glide.as_ref().is_some_and(|g| g.into.is_some())
    }

    /// Draws the name of pane `k` when it is new, or no longer serves.
    fn write_label(&mut self, k: usize) -> Vec<Command> {
        let name = self.pane_title(k);
        let b = self.screen_box_of(&self.panes[k]);
        let seen = b[2].min(self.lens.w) - b[0].max(0.0);
        let (role, least) = if self.overview.is_some() {
            (LARGE, LARGE_ROOM)
        } else {
            (ROLE, 0.0)
        };
        let zoom = self.zoom();
        let cap = (seen - 2.0 * CLEAR)
            .clamp(least * zoom, WIDEST * zoom)
            .floor();
        let known = self.labels.get(&k);
        if known.is_some_and(|label| label.role == role && label.serves(&name, cap, zoom)) {
            return Vec::new();
        }
        let level = known.map(|label| label.level);
        let (shown, width) = self.cut_name(&name, role, cap);
        let ink = self.glass_now().text;
        let props = PropsUpdate {
            color: Some(ink),
            opacity: Some(level.unwrap_or(0.0)),
            input: Some(InputMode::Pass),
            meta: Some(on_floor()),
            ..(self.styled()).text_props(role, &shown, crate::glass::rgb(ink))
        };
        let label = Label {
            pane: self.panes[k].name.clone(),
            name,
            shown,
            width,
            cap,
            role,
            zoom,
            level: level.unwrap_or(0.0),
            place: [0.0; 4],
        };
        self.labels.insert(k, label);
        if level.is_some() {
            return vec![update(&text_id(k), props)];
        }
        let group = PropsUpdate {
            input: Some(InputMode::Pass),
            ..PropsUpdate::default()
        };
        vec![
            hud::create(&id(k), NodeKind::Group, crate::NAME, group),
            hud::create(&text_id(k), NodeKind::Text, &id(k), props),
        ]
    }

    /// The start of `name` that fits `cap` in `role`, and its width, in the
    /// text size of the person.
    fn cut_name(&mut self, name: &str, role: Role, cap: f64) -> (String, f64) {
        let zoom = self.zoom();
        let cut = |s: &Self| {
            let look = s.styled();
            let shown = look.one_line(role, name, cap / zoom);
            let width = (look.size(role, &shown, None)[0].ceil() * zoom).ceil();
            (shown, width)
        };
        self.fitted(|s| cut(s)).unwrap_or_else(|err| {
            crate::log::log_warn!("chora-construct: measure the name: {err}");
            cut(self)
        })
    }

    /// The width of the name of pane `k`, for the slots beside the cube.
    pub(crate) fn label_width(&mut self, k: usize) -> f64 {
        let name = self.pane_title(k);
        self.cut_name(&name, ROLE, WIDEST * self.zoom()).1
    }

    /// The box of the name of pane `k`; none where it would tell nothing,
    /// or lie on something: another pane or its name, the cube, a
    /// cylinder, the label of the face and the hints.
    fn free_place(&self, index: usize, placed: &[[f64; 4]]) -> Option<[f64; 4]> {
        let label = self.labels.get(&index)?;
        if !hud::names(&label.name, &label.shown) {
            return None;
        }
        let large = label.role == LARGE;
        let pane = &self.panes[index];
        let [under, over] = self.name_boxes(&self.pose, pane, label.width, large);
        let room = if label.level > 0.0 {
            CLEAR
        } else {
            2.0 * CLEAR
        };
        let bar = self.hints_top();
        let zoom = self.zoom();
        let hint = (self.hints.label).map(|label| label.rect().map(|side| side * zoom));
        let shapes = if large {
            Vec::new()
        } else {
            self.shapes_before(index)
        };
        let free = |mine: &[f64; 4]| {
            mine[3] <= bar
                && !(large && self.lies_on_a_pane(&self.pose, index, *mine))
                && !(placed.iter().copied())
                    .chain(hint)
                    .chain(shapes.iter().copied())
                    .any(|other| crate::frame::overlaps(wider(*mine, room), other))
        };
        let above = large.then_some(over);
        Some(under).filter(free).or_else(|| above.filter(free))
    }

    /// The boxes of a name `width` wide under a pane and over it, for a
    /// camera at `pose`.
    pub(crate) fn name_boxes(
        &self,
        pose: &super::Pose,
        pane: &super::Pane,
        width: f64,
        large: bool,
    ) -> [[f64; 4]; 2] {
        let matrix = space::pane_matrix(&self.lens, pose, pane.at, pane.size, pane.yaw);
        let [wide, high] = pane.size;
        let edge = |v: f64| {
            let [near, far] = [0.0, wide].map(|u| space::project(&matrix, u, v));
            (near, far)
        };
        let line = if large {
            Type::Text.face().line
        } else {
            HEIGHT
        } * self.zoom();
        let (near, far) = edge(high);
        let [left, top] = under_edge(near, far, width, self.lens.w);
        let under = [left, top, left + width, top + line];
        let (near, far) = edge(0.0);
        let [left, _] = under_edge(near, far, width, self.lens.w);
        let bottom = (near[1].min(far[1]) - CLEAR).round();
        [under, [left, bottom - line, left + width, bottom]]
    }

    /// The boxes of the panes, the cube and the cylinders that stand before
    /// the pane `k`: its name does not lie on them.
    pub(crate) fn shapes_before(&self, k: usize) -> Vec<[f64; 4]> {
        let pane = &self.panes[k];
        let deep = space::depth(&self.pose, pane.at);
        let panes = (self.panes.iter().enumerate())
            .filter(|(i, _)| *i != k && self.shows_whole(*i))
            .filter_map(|(_, p)| {
                let b = space::screen_box(&self.lens, &self.pose, p.at, p.size, p.yaw)?;
                Some((b, space::depth(&self.pose, p.at)))
            });
        self.solids(&pane.name)
            .into_iter()
            .chain(panes)
            .filter(|(_, nearest)| *nearest < deep)
            .map(|(b, _)| b)
            .collect()
    }

    /// Fades the name of pane `k` to `level`.
    fn fade_label(&mut self, k: usize, level: f64) -> Vec<Command> {
        let Some(label) = self.labels.get_mut(&k) else {
            return Vec::new();
        };
        let before = std::mem::replace(&mut label.level, level);
        if (before - level).abs() < f64::EPSILON {
            return Vec::new();
        }
        let ms = if level > 0.0 {
            hud::FADE_IN
        } else {
            hud::FADE_OUT
        };
        let shown = PropsUpdate {
            visible: Some(true),
            ..PropsUpdate::default()
        };
        let node = text_id(k);
        let comes = (before <= 0.0).then(|| update(&node, shown));
        (comes.into_iter())
            .chain([hud::fade(&node, level, ms)])
            .collect()
    }

    /// The pane that the pointer has rested on for `REST` while the names
    /// are hidden.
    fn rested_pane(&mut self) -> Option<usize> {
        let window = |s: &str| self.panes.iter().position(|p| p.window() == Some(s));
        let under = (self.hovered.as_deref().and_then(window))
            .or_else(|| self.pointer.and_then(|p| self.pane_at(p)))
            .filter(|_| !self.settings.value.labels);
        let Some(k) = under else {
            self.label_rest = None;
            return None;
        };
        let (pane, now) = (&self.panes[k].name, chora_kit::clock::now());
        let rest = (self.label_rest.take())
            .filter(|rest| rest.pane == *pane)
            .unwrap_or_else(|| Rest {
                pane: pane.clone(),
                since: now,
                told: false,
            });
        let told = now >= rest.since + REST;
        self.label_rest = Some(Rest { told, ..rest });
        told.then_some(k)
    }

    /// When the name of the pane under the pointer is due.
    pub(crate) fn label_deadline(&self) -> Option<Instant> {
        (self.label_rest.as_ref())
            .filter(|rest| !rest.told)
            .map(|rest| rest.since + REST)
    }

    /// Shows the name of the pane under the pointer once it is due.
    pub(crate) fn name_the_rested(&mut self) -> Result<(), ClientError> {
        if (self.label_deadline()).is_none_or(|due| chora_kit::clock::now() < due) {
            return Ok(());
        }
        let commands = self.label_commands();
        self.rt.conn.apply(commands)
    }

    /// Hides the names, or shows them again, and saves the choice; hiding
    /// tells the key that brings them back.
    pub(crate) fn toggle_labels(&mut self) -> Result<Value, RpcError> {
        use crate::config::Own;
        use chora_kit::words::Word;
        let shown = !self.settings.value.labels;
        runtime::set_settings(self, serde_json::json!({ "labels": shown }))?;
        if !shown {
            self.tell_with_key(
                Some(Own::Labels),
                [Word::NamesHidden, Word::NamesHiddenBare],
            );
        }
        Ok(serde_json::json!({ "shown": shown }))
    }

    /// [`Self::toggle_labels`] for a key and a click, which have no answer
    /// to give an error to: a notice says that the names come back.
    pub(crate) fn labels_key(&mut self) {
        let saved = self.toggle_labels();
        chora_kit::settings::tell_unsaved(&mut self.rt, &saved);
        if let Err(err) = saved {
            crate::log::log_warn!("chora-construct: the names: {}", err.message);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pane_has_a_name_when_40_percent_of_it_is_on_screen() {
        for (left, right, shows) in [
            (0.0, 329.0, true),
            (-190.0, 330.0, true),
            (-310.0, 200.0, false),
            (1100.0, 1400.0, true),
            (1200.0, 1600.0, false),
            (5.0, 5.0, false),
        ] {
            let b = [left, 0.0, right, 340.0];
            assert_eq!(enough_shows(b, 1280.0), shows, "{left} to {right}");
        }
    }

    /// The label of a turned pane hung from the middle of its foot and
    /// covered the lower corner (12-24).
    #[test]
    fn a_name_hangs_clear_of_a_slanted_edge() {
        let level = under_edge([100.0, 500.0], [500.0, 500.0], 100.0, 1280.0);
        assert_eq!(level, [250.0, 508.0]);
        let [x, y] = under_edge([100.0, 500.0], [500.0, 540.0], 100.0, 1280.0);
        assert_eq!([x, y], [250.0, 533.0], "under the edge at its right end");
        let [_, y] = under_edge([500.0, 540.0], [100.0, 500.0], 100.0, 1280.0);
        assert_eq!(y, 533.0, "a pane seen from its other side");
    }

    /// The name under a window stayed "Untitled 1" after a save, until the
    /// camera moved.
    #[test]
    fn the_name_under_a_window_follows_its_title() {
        let core = chora_kit::testing::FakeCore::start();
        let mut construct = crate::lifecycle::tests::flavor(&core, "renamed");
        let titled = |title: &str| {
            let info = chora_scene::SurfaceInfo {
                title: Some(title.into()),
                ..Default::default()
            };
            let model = core.model();
            model.lock().unwrap().scene.set_surface_info("s1", info);
        };
        chora_kit::testing::surface(&core.model(), "s1");
        titled("Untitled 1");
        let window = chora_kit::testing::created("s1", None);
        chora_kit::runtime::Plugin::event(&mut construct, window).unwrap();
        construct.settings.value.labels = true;
        let changed = || chora_scene::Event::SurfaceChanged {
            surface: "s1".into(),
            app_id: None,
            title: None,
            size: Some([800, 600]),
            decoration: None,
            parent: None,
            fixed: false,
        };
        chora_kit::runtime::Plugin::event(&mut construct, changed()).unwrap();
        construct.comes.clear();
        construct.label_commands();
        assert_eq!(construct.labels[&0].name, "Untitled 1");
        titled("Letter");
        chora_kit::runtime::Plugin::event(&mut construct, changed()).unwrap();
        assert_eq!(construct.labels[&0].name, "Letter");
    }

    #[test]
    fn a_name_stands_under_the_part_of_its_pane_that_shows() {
        let [x, _] = under_edge([-300.0, 500.0], [300.0, 500.0], 100.0, 1280.0);
        assert_eq!(x, 104.0);
        let [x, _] = under_edge([-300.0, 500.0], [40.0, 500.0], 100.0, 1280.0);
        assert_eq!(x, CLEAR, "never past the edge of the screen");
    }

    /// Bare text reads on the floor alone: the darkest shadow of the light
    /// floor and the mirror image of a white pane on the dark one, as
    /// sampled from the space on 12-24.
    #[test]
    fn every_name_reads_on_the_floor() {
        for (dark, ground) in [(false, 189.0), (true, 94.0)] {
            let ink = chora_kit::glass::Material::of(dark).text;
            let ground = [ground / 255.0; 3];
            for level in [1.0, quiet(ink)] {
                let words: [f64; 3] =
                    std::array::from_fn(|i| ink[i] * level + ground[i] * (1.0 - level));
                let ratio = chora_kit::wcag::contrast(words, ground);
                assert!(ratio >= 4.5, "dark {dark}, at {level}: {ratio:.2} to 1");
            }
        }
    }

    #[test]
    fn a_cut_name_is_cut_anew_once_its_pane_has_grown() {
        let label = |shown: &str| Label {
            zoom: 1.0,
            pane: "p".into(),
            name: "Index of /home".into(),
            shown: shown.into(),
            width: 80.0,
            cap: 84.0,
            role: ROLE,
            level: 1.0,
            place: [0.0; 4],
        };
        let (cut, whole) = (label("Index of\u{2026}"), label("Index of /home"));
        assert!(cut.serves("Index of /home", 90.0, 1.0));
        assert!(!cut.serves("Index of /home", 100.0, 1.0), "room for more");
        assert!(whole.serves("Index of /home", 300.0, 1.0));
        assert!(!whole.serves("Index of /home", 300.0, 1.5), "a new size");
        assert!(!whole.serves("Index of /home", 79.0, 1.0), "too wide now");
        assert!(!whole.serves("Index of /tmp", 90.0, 1.0), "another title");
    }
}
