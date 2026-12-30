//! Regions around the page, after the Emacs package auto-side-windows: a
//! header and a footer line, a left and a right side, and a drawer at the
//! bottom. Each holds contents in slots: the context of the scene, the
//! clock, the state and the words of the agent, lines of text such as
//! notes, or a docked app. Rules decide which content goes to which region
//! and slot, by content, by kind and by scene; the first rule that matches
//! wins.

use std::collections::BTreeMap;

use crate::{
    Mc,
    config::{Look, Style, Type},
    create,
    fonts::{self, Ink},
    move_to,
    scene::{MAX_TEXT, Scene, check_name},
    title_of,
};
use chora_kit::{actions::System, clock::wall};
use chora_scene::{
    Command, Easing, NodeKind, PropsUpdate, ToplevelState, Transform, ipc::ClientError,
};

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

mod fit;
mod hits;
mod items;

pub(crate) use fit::lines_of;
use fit::{clock_gives_way, fit, park, props_ink, shed_updates, shorten, trailing};
pub use fit::{column_width, place, rect};
use hits::{close_nodes, close_place, lead, left_of};
pub use hits::{hit_nodes, hit_place, mark_shown};
pub(crate) use items::FULL_LIST_WORDS;
pub use items::{DOORS, Item, Plan, Put};

/// The group of all regions, over the scenes. It holds the parked apps and
/// the regions of the last two renders, which cross-fade.
pub const REGIONS: &str = "mc-regions";
/// A hidden group for the docked apps whose region does not show, and for
/// a new docked app until its first size fits. Its empty animation times
/// the wait for that size.
pub const PARKED: &str = "mc-parked";
/// A hidden group of copies of the items, to measure their new texts.
const PROBE: &str = "mc-probe";

/// The id of the hidden copy of an item.
pub fn probe(id: &str) -> String {
    format!("{id}-probe")
}

/// The width that a text of a side wraps at: what is left of the side
/// right of the item and before what ends its line, as for the item and for
/// its probe alike.
fn room(item: &Item, width: f64) -> f64 {
    (width - item.x - item.end - lead(item)).max(1.0)
}

/// How long a new docked app waits for a size that fits, in milliseconds.
pub const FIT_MS: f64 = 1000.0;
/// The most lines that `content.add` keeps.
pub const MAX_LINES: usize = 12;

/// A region around the page.
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, Serialize, JsonSchema,
)]
#[serde(rename_all = "snake_case")]
pub enum Region {
    Header,
    Footer,
    Left,
    Right,
    Drawer,
}

impl Region {
    pub const ALL: [Self; 5] = [
        Self::Header,
        Self::Footer,
        Self::Left,
        Self::Right,
        Self::Drawer,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Header => "header",
            Self::Footer => "footer",
            Self::Left => "left",
            Self::Right => "right",
            Self::Drawer => "drawer",
        }
    }

    /// A line across the page, its contents side by side.
    pub fn is_line(self) -> bool {
        matches!(self, Self::Header | Self::Footer)
    }
}

/// One region: whether it shows, and its size: lines of the baseline grid
/// for the header, the footer and the drawer, em of `scale.base` for the
/// sides.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub shown: bool,
    pub size: f64,
}

/// The five regions.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Regions {
    pub header: Area,
    pub footer: Area,
    pub left: Area,
    pub right: Area,
    pub drawer: Area,
}

impl Regions {
    pub fn get(&self, region: Region) -> Area {
        match region {
            Region::Header => self.header,
            Region::Footer => self.footer,
            Region::Left => self.left,
            Region::Right => self.right,
            Region::Drawer => self.drawer,
        }
    }
}

/// What a content shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    /// The context of the scene: the running head of its chapter, or its
    /// number and title; the name of an app.
    Head,
    /// The time, as `date` formats it, each minute anew.
    Clock,
    /// The state of the agent, from `hud.set` and `hud.say`.
    State,
    /// The words of the agent, from `hud.set` and `hud.say`.
    Hud,
    /// The sign and the name of each agent of `agent.set`, in the color
    /// of its state.
    Agents,
    /// Lines that `content.set` and `content.add` change, such as notes.
    Text,
    /// An app docked in a side or the drawer; it starts when its region
    /// shows the first time.
    App,
    /// The keys of the bindings, each a key and its words, pinned to the
    /// foot of a side; the key Super+F1 shows all of them.
    Keys,
    /// The chat of the HUD host in a side: a door that opens it while it
    /// is closed, and its box while it is open.
    Chat,
    /// The doors of the actions that have a key: the launcher, the lock,
    /// the power menu, the screenshot and the volume, in two lines at the
    /// foot of a side.
    Doors,
    /// The task card "Record a chora screencast" in a side: its title, the
    /// state of the recording, and the door Start or Stop. Start asks a
    /// helper, which asks the person before it records.
    Screencast,
    /// The notices of the notification server in a side, those that stay
    /// until a click first; a click on one does its action.
    Notices,
}

/// A content of the regions.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Content {
    pub kind: Kind,
    /// The title over the lines of a text in a side or the drawer.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub title: String,
    /// The lines of a text at the start.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub lines: Vec<String>,
    /// The shell command of an app; `{NAME}` is the color NAME of the
    /// theme as RRGGBB.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub command: String,
    /// The format of a clock, as `date` takes it.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub format: String,
    /// A text shows `Nothing new.` while it has no lines, in the language
    /// of the session, under its title.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub empty: bool,
    /// A text in a side folds into its title and the count of its lines,
    /// with `Show` flush right, while the chat is open.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub folds: bool,
    /// The style of the text: `running_head` without a base for the head,
    /// the clock and the state, `hud` for the HUD, `margin` for a text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style: Option<Style>,
}

/// Where a content goes.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Rule {
    /// The content by its name; without it, every content of `kind`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub content: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<Kind>,
    /// The scenes of the rule by name, `@app` for each scene of an app and
    /// `@page` for each scene of panels; all scenes without.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub scenes: Vec<String>,
    pub region: Region,
    /// The place in the region, lowest first. In the header and the footer
    /// a slot below 0 goes left, 0 in the middle, above 0 right.
    #[serde(default)]
    pub slot: i32,
}

impl Rule {
    fn matches(&self, name: &str, content: &Content, scene: &str, app: bool) -> bool {
        let kind = if app { "@app" } else { "@page" };
        self.content.as_deref().is_none_or(|c| c == name)
            && self.kind.is_none_or(|k| k == content.kind)
            && (self.scenes.is_empty() || self.scenes.iter().any(|s| s == scene || s == kind))
    }
}

/// An arrangement of the regions: which show, and the rules; without
/// them, those of the settings.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields)]
pub struct Preset {
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub shown: BTreeMap<Region, bool>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<Rule>,
}

/// The contents of each region of a scene, by slot.
///
/// An app has no place in a line.
pub fn layout<'a>(
    rules: &[Rule],
    contents: &'a BTreeMap<String, Content>,
    scene: &str,
    app: bool,
) -> BTreeMap<Region, Vec<(i32, &'a str)>> {
    let mut out: BTreeMap<Region, Vec<(i32, &str)>> = BTreeMap::new();
    for (name, content) in contents {
        let rule = rules.iter().find(|r| r.matches(name, content, scene, app));
        if let Some(rule) = rule.filter(|r| !(r.region.is_line() && content.kind == Kind::App)) {
            out.entry(rule.region)
                .or_default()
                .push((rule.slot, name.as_str()));
        }
    }
    for slots in out.values_mut() {
        slots.sort_by_key(|(slot, _)| *slot);
    }
    out
}

/// Checks the regions, the contents and the rules of the settings.
pub fn check(
    regions: &Regions,
    contents: &BTreeMap<String, Content>,
    rules: &[Rule],
    (preset, presets): (&str, &BTreeMap<String, Preset>),
) -> Result<(), String> {
    if !presets.contains_key(preset) {
        return Err(format!("preset: no preset {preset}"));
    }
    for (name, preset) in presets {
        check_rules(contents, &preset.rules).map_err(|e| format!("presets.{name}: {e}"))?;
    }
    for region in Region::ALL {
        let size = regions.get(region).size;
        if !(1.0..=60.0).contains(&size) {
            return Err(format!("regions.{}: a size from 1 to 60", region.name()));
        }
    }
    for (name, content) in contents {
        check_name(name).map_err(|e| format!("contents.{name}: {e}"))?;
        let empty = match content.kind {
            Kind::App => content.command.trim().is_empty(),
            Kind::Clock => content.format.trim().is_empty(),
            _ => false,
        };
        if empty {
            return Err(format!(
                "contents.{name}: an app needs a command, a clock a format"
            ));
        }
        if content.title.len() + content.lines.join("\n").len() > MAX_TEXT {
            return Err(format!("contents.{name}: more than 4 KiB of text"));
        }
    }
    check_rules(contents, rules)
}

/// Checks rules against the contents.
fn check_rules(contents: &BTreeMap<String, Content>, rules: &[Rule]) -> Result<(), String> {
    for rule in rules {
        if rule.content.is_none() && rule.kind.is_none() {
            return Err("rules: each rule names a content or a kind".into());
        }
        if let Some(name) = &rule.content {
            let content = contents
                .get(name)
                .ok_or_else(|| format!("rules: no content {name}"))?;
            put_check(content, rule.region).map_err(|e| format!("rules: {name}: {e}"))?;
        }
    }
    Ok(())
}

/// Whether a content can go to a region.
pub fn put_check(content: &Content, region: Region) -> Result<(), String> {
    if content.kind == Kind::App && region.is_line() {
        return Err(format!("an app cannot go to the {}", region.name()));
    }
    if content.kind == Kind::Screencast && region.is_line() {
        return Err(format!("a task card cannot go to the {}", region.name()));
    }
    if content.kind == Kind::Notices && region.is_line() {
        return Err(format!("notices cannot go to the {}", region.name()));
    }
    Ok(())
}

/// The command of an app with the colors of the theme in it: `{section}` fills with the name of the
/// foot section the theme fills, `{name}` with the color of that name.
pub fn command(command: &str, colors: &BTreeMap<String, [f64; 4]>, section: &str) -> String {
    let command = command.replace("{section}", section);
    colors.iter().fold(command, |text, (name, rgba)| {
        text.replace(&format!("{{{name}}}"), &chora_kit::menu::hex(*rgba)[..6])
    })
}

/// The command of a content of kind app, with the colors of the theme; the
/// terminal that the person chose takes the place of a terminal.
pub fn app_command(config: &crate::config::Config, content: &Content) -> String {
    let own = command(&content.command, config.colors(), config.section());
    config.common.system.shell(&own)
}

/// The terminal of mc: the command of the first content that starts one,
/// with its letters and colors, else the one that the person chose.
pub fn terminal(config: &crate::config::Config) -> String {
    let apps = config.contents.values().filter(|c| c.kind == Kind::App);
    (apps.map(|content| app_command(config, content)))
        .find(|command| chora_kit::terminal::of(command).is_some())
        .unwrap_or_else(|| config.common.system.terminal("foot"))
}

/// The milliseconds to the next full minute, and a little more, never
/// above the longest duration of the core.
pub fn to_next_minute() -> f64 {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis();
    next_minute_after(now)
}

/// `to_next_minute` at `now` milliseconds since the epoch.
fn next_minute_after(now: u128) -> f64 {
    #[allow(clippy::cast_precision_loss, reason = "below 60000")]
    let ms = (60_000 - now % 60_000) as f64;
    (ms + 50.0).min(chora_scene::MAX_DURATION)
}

/// The boxes of the regions and of the window of an app scene, x, y,
/// width and height on the output.
struct Boxes {
    regions: BTreeMap<Region, [f64; 4]>,
    window: [f64; 4],
}

/// The group of the regions in the root group of a screen.
pub fn regions_id(root: &str) -> String {
    if root == crate::NAME {
        return REGIONS.into();
    }
    format!("{root}-regions")
}

/// The group of the regions of a render: 0 or 1 on the main screen, in
/// turns, and two more for each other screen.
fn set_id(set: u8) -> String {
    format!("{REGIONS}-{set}")
}

/// The box of a docked app in a region of a width and a height: under the
/// text items, if there are any.
fn dock_box(width: f64, height: f64, items: bool, baseline: f64) -> [f64; 4] {
    let below = if items { baseline * 2.0 } else { 0.0 };
    [0.0, below, width, (height - below).max(1.0)]
}

/// What a region shows, to compare two renders: its box, its items
/// without their ids, and its docked app.
fn signature((items, dock): &(Vec<Item>, Option<String>), area: [f64; 4]) -> String {
    let items: Vec<_> = (items.iter())
        .map(|i| (i.slot, i.first, &i.props))
        .collect();
    format!("{area:?} {items:?} {dock:?}")
}

impl Mc {
    /// The id of the group of a region in the current set: a line has one on
    /// each screen, the others only the main one.
    pub fn region_id(&self, region: Region) -> String {
        let set = if region.is_line() {
            self.set
        } else {
            self.main_set()
        };
        format!("mc-r{set}-{}", region.name())
    }

    /// The rules of the session first, then those of the preset or of the
    /// settings.
    fn rules(&self) -> Vec<Rule> {
        let config = &self.settings.value;
        let preset = config.presets.get(&config.preset);
        let settings = (preset.map(|p| &p.rules))
            .filter(|r| !r.is_empty())
            .unwrap_or(&config.rules);
        self.put.iter().chain(settings).cloned().collect()
    }

    /// Whether a scene is one of an app, or has no panels.
    pub fn is_app(&self, name: &str) -> bool {
        (self.scenes.get(name)).is_none_or(|s| s.app.is_some() || s.panels.is_empty())
    }

    /// The contents of each region of a scene, by slot; a solo content
    /// is alone in its region. A screen beside the main one has only the
    /// header and the footer.
    pub fn placed(&self, name: &str) -> BTreeMap<Region, Vec<(i32, String)>> {
        let contents = &self.settings.value.contents;
        let mut placed: BTreeMap<Region, Vec<(i32, String)>> =
            layout(&self.rules(), contents, name, self.is_app(name))
                .into_iter()
                .map(|(r, v)| (r, v.into_iter().map(|(s, n)| (s, n.into())).collect()))
                .collect();
        if let Some(solo) = &self.solo {
            for slots in placed.values_mut() {
                slots.retain(|(_, c)| *c != solo.content);
            }
            placed.insert(solo.region, vec![(0, solo.content.clone())]);
            placed.retain(|_, slots| !slots.is_empty());
        }
        if !self.at_home_on_main(name) {
            placed.retain(|region, _| region.is_line());
        }
        placed
    }

    /// Shows a content alone in a region, or hides it again: the region
    /// then shows as before. Answers whether it shows. Only for the user
    /// the keyboard leaves a docked app that the solo hides.
    /// A docked app of the region waits hidden: the keyboard goes
    /// back to the scene.
    pub fn solo(
        &mut self,
        content: &str,
        region: Region,
        shown: Option<bool>,
        user: bool,
    ) -> Result<bool, ClientError> {
        let on = (self.solo.as_ref()).is_some_and(|s| s.content == content && s.region == region);
        let new = shown.unwrap_or(!on);
        if let Some(old) = self.solo.take() {
            match old.before {
                Some(before) => self.toggled.insert(old.region, before),
                None => self.toggled.remove(&old.region),
            };
        }
        if new {
            self.solo = Some(crate::Solo {
                content: content.into(),
                region,
                before: self.toggled.get(&region).copied(),
            });
            self.toggled.insert(region, true);
            if user && self.focused_dock().is_some() {
                let name = self.current.clone().unwrap_or_default();
                let window = self.windows.get(&name).cloned();
                self.focus(window)?;
            }
        }
        self.render()?;
        Ok(new)
    }

    /// The widths of the left and the right side of a scene, 0 for a side
    /// without contents, and both 0 when the sides would leave the text
    /// less than three quarters of the measure of a column.
    /// One column of text, since the columns of the grid wrap where
    /// they do not fit; all of them hid the sides below 1900 pixels.
    pub fn side_widths(&self, name: &str) -> [f64; 2] {
        let Some(output) = self.home(name) else {
            return [0.0, 0.0];
        };
        let config = &self.settings.value;
        let (em, b) = (config.scale().base, config.scale().baseline);
        let page = &config.page;
        let gap = page.gap * em;
        let room = f64::from(output.size[0]) - 4.0 * b - 2.0 * (page.margin * em + gap);
        let placed = self.placed(name);
        let output_w = f64::from(output.size[0]);
        let sides = [Region::Left, Region::Right].map(|region| {
            if !placed.contains_key(&region) || !self.shown(region, name) {
                return 0.0;
            }
            let size = config.regions.get(region).size;
            if region == Region::Right {
                column_width(size, b, output_w)
            } else {
                size * b
            }
        });
        let need: f64 = sides.iter().filter(|w| **w > 0.0).map(|w| w + gap).sum();
        if room - need < 0.75 * page.measure * em {
            [0.0, 0.0]
        } else {
            sides
        }
    }

    /// The header and the footer over an app, each as its left edge and
    /// its width: a line ends where the column begins, and the header also
    /// where the host draws the state word (`word`), which is the first line
    /// of that column, shown or not.
    fn app_lines(&self, width: f64, word: bool, column: bool) -> [(f64, f64); 2] {
        let config = &self.settings.value;
        let b = config.scale().baseline;
        let beside = column_width(config.regions.get(Region::Right).size, b, width) + 2.0 * b;
        [word, column].map(|ends| {
            let end = if ends { beside } else { 0.0 };
            (2.0 * b, (width - 4.0 * b - end).max(b))
        })
    }

    /// The left edge and the width of the drawer from the edges of the
    /// page: it ends at the column, which has the settings and the doors.
    fn drawer_across(&self, name: &str, column: bool, [left, end]: [f64; 2]) -> [f64; 2] {
        let beside = self.side_widths(name)[1];
        if !column || beside == 0.0 {
            return [left, end - left];
        }
        let free = beside + 4.0 * self.settings.value.scale().baseline;
        [left, end.min(self.width_of(name) - free) - left]
    }

    /// The boxes of the regions that show in a scene, and of its window,
    /// which fills the output while it has the full screen.
    fn boxes(&self, name: &str, visible: &[Region]) -> Option<Boxes> {
        let boxes = self.page_boxes(name, visible)?;
        let window = if self.is_full(name) {
            self.full_box(
                name,
                visible.contains(&Region::Right),
                boxes.regions[&Region::Right],
            )
        } else {
            boxes.window
        };
        Some(Boxes { window, ..boxes })
    }

    /// The boxes of the regions that show in a scene, and of its window
    /// among them.
    /// The header and the footer stand over the text of a page, else
    /// over the app.
    /// A scene without a head, such as of a window that no scene
    /// started: the text block of an empty page, so that the lines
    /// stay where they are between scenes.
    /// Each side has a box, also one that fades out.
    /// The window of an app scene fills its text block, above the
    /// drawer.
    fn page_boxes(&self, name: &str, visible: &[Region]) -> Option<Boxes> {
        let [w, h] = self.home(name)?.size.map(f64::from);
        let config = &self.settings.value;
        let b = config.scale().baseline;
        let size = |region: Region| config.regions.get(region).size;
        let on = |region: Region| visible.contains(&region);
        let line = |region: Region| if on(region) { size(region) * b } else { 0.0 };
        let (head, foot) = (line(Region::Header), line(Region::Footer));
        let drawer = if on(Region::Drawer) {
            (size(Region::Drawer) * b).min(((h - head - foot) / 2.0).max(b))
        } else {
            0.0
        };
        let headless = (self.scenes.get(name)).is_none_or(|s| !Self::has_chapter(s));
        let geo = if headless {
            self.geometry_of(name, &Scene::default())?
        } else {
            self.geometry(name)?
        };
        let [x, top, width, _] = geo.text;
        let (note, gap) = (geo.note, geo.gap);
        let mut regions = BTreeMap::new();
        let column = on(Region::Right);
        let end = self.header_end(name, w) - x;
        let [header, footer] = if headless {
            self.app_lines(w, self.at_home_on_main(name), column)
        } else {
            [(x, width.min(end).max(b)), (x, width)]
        };
        regions.insert(Region::Header, [header.0, 0.0, header.1, head]);
        regions.insert(Region::Footer, [footer.0, h - foot, footer.1, foot]);
        let across = self.drawer_across(name, column, [x - note - gap, x + width + note + gap]);
        let drawer_top = h - foot - drawer;
        regions.insert(Region::Drawer, [across[0], drawer_top, across[1], drawer]);
        let [lw, rw] = self.side_widths(name);
        let side_top = if headless { head + b } else { top };
        let side_h = (drawer_top - b - side_top).max(b);
        let column_top = b;
        let column_end = (h / b).floor() * b;
        let column = [
            w - 2.0 * b - rw,
            column_top,
            rw,
            (column_end - column_top).max(b),
        ];
        let mut window = [0.0, head, w, (drawer_top - head).max(b)];
        if headless {
            regions.insert(Region::Left, [b, side_top, lw, side_h]);
            regions.insert(Region::Right, column);
            window[0] = 2.0 * b + if on(Region::Left) { lw } else { 0.0 };
            let right = 2.0 * b + if on(Region::Right) { rw + 2.0 * b } else { 0.0 };
            window[2] = (w - window[0] - right).max(b);
        } else {
            let [_, _, _, height] = geo.text;
            window = [x, top, width, height.min(drawer_top - b - top).max(b)];
            let left = x - note - 2.0 * gap - lw;
            regions.insert(Region::Left, [left, side_top, lw, side_h]);
            regions.insert(Region::Right, column);
        }
        Some(Boxes { regions, window })
    }

    /// The width of the screen that a page is built for.
    fn width_of(&self, name: &str) -> f64 {
        self.home(name).map_or(0.0, |o| f64::from(o.size[0]))
    }

    /// The boxes of the regions of a scene, as they show now.
    #[cfg(test)]
    pub fn boxes_of(&self, name: &str) -> BTreeMap<Region, [f64; 4]> {
        let visible = self.visible_in(name, &self.items(name));
        self.boxes(name, &visible)
            .map(|b| b.regions)
            .unwrap_or_default()
    }

    /// The box of the margin column on the main screen, while it shows.
    pub(crate) fn column_box(&self) -> Option<[f64; 4]> {
        let name = self.main_page().cloned()?;
        let visible = self.visible_in(&name, &self.items(&name));
        let boxes = self.boxes(&name, &visible)?;
        visible
            .contains(&Region::Right)
            .then(|| boxes.regions.get(&Region::Right).copied())?
    }

    /// The box of the chat in the margin column, while it is open, or of
    /// the card of a question, and the column shows.
    pub fn chat_slot(&self) -> Option<[f64; 4]> {
        self.slot.filter(|_| self.chat.open || self.asked.is_some())
    }

    /// Tells the HUD host where the chat goes, when the box or the output
    /// changed since the host was told last. A failed emit is tried again
    /// at the next layout.
    pub fn send_slot(&mut self) -> Result<(), ClientError> {
        let rect = self.chat_slot();
        let Some(output) = self.main_output().map(|o| o.name.clone()) else {
            return Ok(());
        };
        let told = self.slot_sent.as_ref();
        let unchanged = match told {
            Some((sent, sent_rect)) => *sent == output && *sent_rect == rect,
            None => rect.is_none(),
        };
        if unchanged && self.asked.as_ref().is_none_or(|asked| asked.told) {
            return Ok(());
        }
        let emit =
            serde_json::json!({"event": "mc.chat.slot", "data": {"output": output, "rect": rect}});
        self.rt
            .conn
            .call::<_, serde_json::Value>("events.emit", emit)?;
        self.slot_sent = Some((output, rect));
        if let Some(asked) = self.asked.as_mut() {
            asked.told = true;
        }
        Ok(())
    }

    /// The regions with `items` that show in a scene.
    fn visible_in(&self, name: &str, items: &Plan) -> Vec<Region> {
        (items.keys().copied())
            .filter(|r| self.shown(*r, name) && self.has_place(*r, name))
            .collect()
    }

    /// The box of the window of an app scene: below its head, free of
    /// the regions that show in it.
    pub fn window_box(&self, name: &str) -> Option<[f64; 4]> {
        let visible = self.visible_in(name, &self.items(name));
        Some(self.boxes(name, &visible)?.window)
    }

    /// Draws the regions of the page of each screen anew.
    pub fn render(&mut self) -> Result<(), ClientError> {
        self.each_screen(|mc| {
            let commands = mc.regions()?;
            mc.apply(commands)
        })?;
        self.level_sync()?;
        self.tell_printer();
        self.send_line()?;
        self.send_slot()?;
        self.sheet_in_sight()
    }

    /// The box of a spoken line: the text block of the page, down to the
    /// line of the grid where the links of the footer begin. The words
    /// start where the text of the page does and stand on its lines, so
    /// that they cut none of them, and the links stay (12-24).
    fn line_slot(&self) -> Option<[f64; 4]> {
        let name = self.main_page().cloned()?;
        let text = self.geometry(&name)?.text;
        let visible = self.visible_in(&name, &self.items(&name));
        let footer = self.boxes(&name, &visible)?.regions[&Region::Footer];
        let baseline = self.settings.value.scale().baseline;
        let foot = (footer[1] / baseline).ceil() * baseline;
        Some([text[0], text[1], text[2], foot - text[1]])
    }

    /// Tells the HUD host where a spoken line goes, when it changed.
    pub(crate) fn send_line(&mut self) -> Result<(), ClientError> {
        let output = self.main_output().map(|o| o.name.clone());
        let Some(told) = output.zip(self.line_slot()) else {
            return Ok(());
        };
        if self.line_sent.as_ref() == Some(&told) {
            return Ok(());
        }
        let data = serde_json::json!({"output": told.0, "rect": told.1});
        let emit = serde_json::json!({"event": "mc.line.slot", "data": data});
        self.rt
            .conn
            .call::<_, serde_json::Value>("events.emit", emit)?;
        self.line_sent = Some(told);
        Ok(())
    }

    /// The regions of the current scene: what goes into the transaction
    /// that shows them, so that a scene switch can take them along. The
    /// same regions with the same contents only change their text. Else
    /// the new set of regions waits invisible until the core has laid it
    /// out, and then cross-fades with the old one: a region that changed
    /// fades in over it, one that stayed the same shows at once.
    /// The ids without the set, which alternates with each new set.
    /// The window of an app scene leaves the regions free; also when
    /// the regions stay, since it may have come after them.
    /// A docked app whose region hides fades out with the old set.
    pub fn regions(&mut self) -> Result<Vec<Command>, ClientError> {
        let Some(name) = self.current.clone() else {
            return Ok(Vec::new());
        };
        if !self.built {
            return Ok(Vec::new());
        }
        self.keys_plain.set(self.page_keys_work());
        let mut items = self.items(&name);
        let visible = self.visible_in(&name, &items);
        let Some(boxes) = self.boxes(&name, &visible) else {
            return Ok(Vec::new());
        };
        items.retain(|r, _| visible.contains(r));
        let set = format!("mc-r{}-", self.set);
        let key: Vec<String> = std::iter::once(name.clone())
            .chain(visible.iter().map(|r| r.name().into()))
            .chain(items.values().flat_map(|(i, d)| {
                (i.iter().map(|i| i.id.replacen(&set, "", 1))).chain(d.iter().cloned())
            }))
            .collect();
        let sigs: BTreeMap<Region, String> = (items.iter())
            .map(|(r, plan)| (*r, signature(plan, boxes.regions[r])))
            .collect();
        let window = (self.windows.get(&name)).map(|s| self.window_at(s, boxes.window));
        if self.rendered.as_ref() == Some(&key) {
            self.sigs = sigs;
            let mut commands = self.update(&items, &boxes)?;
            commands.extend(window.into_iter().flatten());
            commands.extend(self.stand(&name));
            return Ok(commands);
        }
        let old = self.rendered.is_some().then(|| set_id(self.set));
        let items = self.prepare(&name, &visible, &boxes, &sigs)?;
        let (mut commands, placed) = self.switch(&items, &boxes, &sigs)?;
        let left: Vec<String> = (self.docks.values())
            .filter(|s| self.at_main() && !placed.contains(s))
            .cloned()
            .collect();
        if let Some(old) = &old {
            commands.push(Command::Animate {
                id: old.clone(),
                props: PropsUpdate {
                    opacity: Some(0.0),
                    visible: Some(false),
                    ..PropsUpdate::default()
                },
                duration: self.fade,
                easing: Easing::EaseInOut,
            });
        }
        self.left = old.is_some().then_some(left);
        self.sigs = sigs;
        self.rendered = Some(key);
        commands.extend(window.into_iter().flatten());
        commands.extend(self.stand(&name));
        Ok(commands)
    }

    /// The same items with new texts: measured on hidden copies first, so
    /// that their texts change and they move in one transaction, without
    /// a fade.
    /// In a transaction of its own: the caller's may be refused.
    fn update(&mut self, items: &Plan, boxes: &Boxes) -> Result<Vec<Command>, ClientError> {
        let hidden = PropsUpdate {
            opacity: Some(0.0),
            ..PropsUpdate::default()
        };
        let regions = regions_id(&self.root_at_hand());
        let mut probes = vec![create(PROBE, NodeKind::Group, &regions, hidden)];
        let mut updates = Vec::new();
        for (region, (region_items, _)) in items {
            let width = boxes.regions[region][2];
            for item in region_items {
                let props = PropsUpdate {
                    max_width: (!region.is_line()).then(|| room(item, width)),
                    ..item.props.clone()
                };
                probes.push(create(&probe(&item.id), NodeKind::Text, PROBE, props));
                updates.push(Command::Update {
                    id: item.id.clone(),
                    props: item.props.clone(),
                });
            }
        }
        self.apply(probes)?;
        let moves = self.arrange(items, boxes, true);
        self.apply(vec![Command::Remove {
            id: PROBE.into(),
            to: None,
        }])?;
        updates.extend(moves?);
        Ok(updates)
    }

    /// Creates the new set of the regions, invisible, so that the core
    /// lays it out; the set before the last one goes, with the docked apps
    /// that faded out in it. Answers the items of the new set.
    /// A refused transaction changed nothing: the last set stays.
    fn prepare(
        &mut self,
        name: &str,
        visible: &[Region],
        boxes: &Boxes,
        sigs: &BTreeMap<Region, String>,
    ) -> Result<Plan, ClientError> {
        self.set ^= 1;
        let mut items = self.items(name);
        items.retain(|r, _| visible.contains(r));
        let new = set_id(self.set);
        let mut commands = Vec::new();
        if let Some(left) = &self.left {
            let docks: Vec<&String> = self.docks.values().collect();
            let parks = (left.iter()).filter(|s| docks.contains(s));
            commands.extend(parks.map(|s| park(s, PARKED)));
            commands.push(Command::Remove {
                id: new.clone(),
                to: None,
            });
        }
        let hidden = PropsUpdate {
            opacity: Some(0.0),
            ..PropsUpdate::default()
        };
        let regions = regions_id(&self.root_at_hand());
        commands.push(create(&new, NodeKind::Group, &regions, hidden));
        for (region, plan) in &items {
            let same = self.sigs.get(region) == sigs.get(region);
            commands.extend(self.region(*region, plan, boxes, same));
        }
        if let Err(err) = self.apply(commands) {
            self.set ^= 1;
            return Err(err);
        }
        self.left = None;
        Ok(items)
    }

    /// Shows the new set, laid out now: the items go to their places, the
    /// regions that changed fade in and the docked apps move in. Answers
    /// the commands and the docked apps that it placed.
    fn switch(
        &mut self,
        items: &Plan,
        boxes: &Boxes,
        sigs: &BTreeMap<Region, String>,
    ) -> Result<(Vec<Command>, Vec<String>), ClientError> {
        let mut commands = self.arrange(items, boxes, false)?;
        commands.push(Command::Update {
            id: set_id(self.set),
            props: PropsUpdate {
                opacity: Some(1.0),
                ..PropsUpdate::default()
            },
        });
        let baseline = self.settings.value.scale().baseline;
        let mut placed = Vec::new();
        for (region, (region_items, dock)) in items {
            let id = self.region_id(*region);
            if self.sigs.get(region) != sigs.get(region) {
                commands.push(Command::Animate {
                    id: id.clone(),
                    props: PropsUpdate {
                        opacity: Some(1.0),
                        ..PropsUpdate::default()
                    },
                    duration: self.fade,
                    easing: Easing::EaseInOut,
                });
            }
            if let Some(surface) = dock.as_ref().and_then(|d| self.docks.get(d)) {
                let [_, _, width, height] = boxes.regions[region];
                let window = dock_box(width, height, !region_items.is_empty(), baseline);
                commands.push(park(surface, &id));
                commands.extend(place(surface, window, self.states(surface)));
                placed.push(surface.clone());
            }
        }
        Ok((commands, placed))
    }

    /// The size of a docked app that starts, in its region on the main
    /// screen, which then shows.
    pub fn dock_size(&self, content: &str) -> Option<[i32; 2]> {
        let name = self.main_page().cloned()?;
        let placed = self.placed(&name);
        let (region, _) = (placed.iter()).find(|(_, s)| s.iter().any(|(_, c)| c == content))?;
        let items = self.items(&name);
        let mut visible = self.visible_in(&name, &items);
        visible.push(*region);
        let boxes = self.boxes(&name, &visible)?;
        let [_, _, width, height] = boxes.regions[region];
        let text = items.get(region).is_some_and(|(i, _)| !i.is_empty());
        let [_, _, w, h] = dock_box(width, height, text, self.settings.value.scale().baseline);
        #[allow(clippy::cast_possible_truncation, reason = "pixels of a screen")]
        Some([w.round() as i32, h.round() as i32])
    }

    fn output_size(&self) -> [i32; 2] {
        self.output.as_ref().map_or([0, 0], |o| o.size)
    }

    /// The sheet of the drawer over the page, up to the column, and the
    /// hairline above it.
    fn drawer_sheet(&self, id: &str, [left, _, width, height]: [f64; 4]) -> [Command; 2] {
        let config = &self.settings.value;
        let (b, ground) = (config.scale().baseline, config.background());
        let screen = f64::from(self.output_size()[0]);
        let end = (self.column_box().filter(|column| column[2] > 0.0))
            .map_or(screen, |column| column[0] - b);
        let sheet = [-left, -b, end, height + b];
        let faint = config.colors().get("faint").copied().unwrap_or(ground);
        let rule = [0.0, -(b / 2.0).round(), width, 1.0];
        [
            rect(&format!("{id}-sheet"), id, sheet, ground),
            rect(&format!("{id}-rule"), id, rule, faint),
        ]
    }

    /// Creates a region with its items, in the new set: at once when it
    /// shows the same as in the old set, else transparent until it fades
    /// in. Its docked app comes with the switch.
    /// A sheet of the page over the text under it, and a hairline.
    fn region(
        &self,
        region: Region,
        (items, _): &(Vec<Item>, Option<String>),
        boxes: &Boxes,
        same: bool,
    ) -> Vec<Command> {
        let [left, top, width, height] = boxes.regions[&region];
        let id = self.region_id(region);
        let mut commands = vec![create(
            &id,
            NodeKind::Group,
            &set_id(self.set),
            PropsUpdate {
                transform: Some(crate::translate(left, top)),
                opacity: Some(if same { 1.0 } else { 0.0 }),
                ..PropsUpdate::default()
            },
        )];
        let config = &self.settings.value;
        let colors = config.colors();
        if region == Region::Right {
            let baseline = config.scale().baseline;
            let faint = colors.get("faint").copied().unwrap_or(config.background());
            let caps = self.ty("margin", None).ink().height;
            let first = self.phase() - caps;
            let last = height - (baseline - self.phase());
            let edge = [-baseline, first, 1.0, (last - first).max(1.0)];
            commands.push(rect(&format!("{id}-edge"), &id, edge, faint));
        }
        if region == Region::Drawer {
            commands.extend(self.drawer_sheet(&id, boxes.regions[&region]));
        }
        let faint = colors.get("faint").copied().unwrap_or(config.background());
        for item in items {
            let props = PropsUpdate {
                max_width: (!region.is_line()).then(|| room(item, width)),
                ..item.props.clone()
            };
            commands.push(create(&item.id, NodeKind::Text, &id, props));
            commands.extend(close_nodes(item, &id, faint));
            if item.bar.is_some() {
                commands.extend(crate::level::bar_nodes(&item.id, &id, faint));
            }
            if item.hit.is_some() {
                let ink = colors.get("text").copied().unwrap_or(faint);
                let marked = [self.door_hit(), self.rows_hit()].contains(&item.hit);
                commands.extend(hit_nodes(&item.id, &id, ink, marked));
            }
            if item.put == Put::FootRule {
                let rule = [0.0, 0.0, width, 1.0];
                commands.push(rect(&format!("{}-rule", item.id), &id, rule, faint));
            }
        }
        commands
    }

    /// Moves the items of the regions to their places, as the core lays
    /// them out: side by side in a line, else one under the other. The
    /// hidden copies of the items tell the places when `probed`.
    fn arrange(
        &mut self,
        items: &Plan,
        boxes: &Boxes,
        probed: bool,
    ) -> Result<Vec<Command>, ClientError> {
        let name = |item: &Item| {
            if probed {
                probe(&item.id)
            } else {
                item.id.clone()
            }
        };
        let ids: Vec<String> = (items.values())
            .flat_map(|(i, _)| i.iter().map(name))
            .collect();
        let rects = self.rects(ids.into_iter())?;
        let measure = |item: &Item| rects.get(&name(item)).copied();
        let mut commands = Vec::new();
        if self.at_main() {
            self.slot = None;
        }
        for (region, (items, _)) in items {
            let [left, top, width, height] = boxes.regions[region];
            if region.is_line() {
                let sizes = line_sizes(items, probed, measure);
                commands.extend(
                    sizes
                        .map(|s| self.line(&s, [top, width, height]))
                        .into_iter()
                        .flatten(),
                );
                continue;
            }
            let measures = self.measure_side(items, width, measure);
            commands.extend(self.stack(items, [left, top, width, height], measures));
        }
        Ok(commands)
    }

    /// Places the items of a side: one under the other from the top, the
    /// items of the foot above the lower edge, a row beside its first item.
    fn stack(
        &mut self,
        items: &[Item],
        [left, top, width, height]: [f64; 4],
        Measures {
            heights,
            widths,
            lefts,
        }: Measures,
    ) -> Vec<Command> {
        let baseline = self.settings.value.scale().baseline;
        let keep = fit(items, &heights, height, baseline);
        let (flow, end) = lines_of(items, &heights, false, baseline, &keep);
        let (foot, foot_end) = lines_of(items, &heights, true, baseline, &keep);
        let foot_top = (height - foot_end).max(end);
        let mut commands = shed_updates(items, &keep);
        if let Some(at) = items.iter().position(|i| i.put == Put::Slot)
            && let Some((_, y)) = flow.iter().find(|(i, _)| *i == at)
        {
            let end = if foot.is_empty() {
                height
            } else {
                foot_top - baseline
            };
            self.slot = Some([left, top + y, width, (end - y).max(baseline)]);
        }
        for (item, y) in flow
            .into_iter()
            .chain(foot.into_iter().map(|(i, y)| (i, y + foot_top)))
        {
            let side = Side {
                top,
                width,
                heights: &heights,
                widths: &widths,
                lefts: &lefts,
            };
            commands.extend(self.stack_item(items, item, y, &side));
        }
        commands
    }

    /// The heights, widths and left edges of the items of a side.
    fn measure_side(
        &self,
        items: &[Item],
        width: f64,
        measure: impl Fn(&Item) -> Option<[f64; 4]>,
    ) -> Measures {
        let baseline = self.settings.value.scale().baseline;
        let gap = self.settings.value.page.gap * self.settings.value.scale().base;
        let (mut heights, mut widths, mut lefts) = (Vec::new(), Vec::new(), Vec::new());
        for item in items {
            let [_, _, w, h] = measure(item).unwrap_or_default();
            heights.push(h.max(baseline * item.line));
            widths.push(w);
            let after = lefts.last().zip(widths.last()).map(|(l, w)| l + w + gap);
            let at = left_of(item, width - w + trailing(&item.props), after);
            lefts.push(at);
        }
        Measures {
            heights,
            widths,
            lefts,
        }
    }

    /// The commands that put item `idx` of a side at `y`.
    fn stack_item(&self, items: &[Item], idx: usize, y: f64, side: &Side) -> Vec<Command> {
        let baseline = self.settings.value.scale().baseline;
        let Side {
            top,
            width,
            heights,
            widths,
            lefts,
        } = *side;
        let item = &items[idx];
        let ink = props_ink(&item.props);
        let shift = if item.line < 1.0 {
            y.round() - y
        } else {
            self.to_grid(top + y + ink.top + ink.height)
        };
        let mut commands = vec![move_to(item.id.clone(), lefts[idx] + lead(item), y + shift)];
        let centre = y + shift + ink.top + ink.height / 2.0;
        commands.extend(close_place(item, [lefts[idx], centre]));
        if item.hit.is_some() {
            let [x, w] = if item.put.own_width() {
                [
                    lefts[idx],
                    item.bar.map_or(widths[idx], |_| self.rows_track()),
                ]
            } else {
                [0.0, width]
            };
            let at = if item.put.at_left() { x } else { item.x };
            let ink = Ink {
                top: ink.top + shift,
                ..ink
            };
            let beside = items[idx + 1..]
                .iter()
                .zip(&heights[idx + 1..])
                .take_while(|(i, _)| i.put == Put::FootRow && i.hit.is_none())
                .map(|(_, h)| *h)
                .fold(heights[idx], f64::max);
            commands.extend(hit_place(&item.id, [x, y, w, beside], at, ink));
        }
        if let Some(bar) = item.bar {
            let place = [lefts[idx], y + heights[idx] / 2.0, self.rows_track()];
            commands.extend(crate::level::bar_place(&item.id, place, self.bar_look(bar)));
        }
        if item.put == Put::FootRule {
            let y = y - (baseline / 2.0).round();
            commands.push(move_to(format!("{}-rule", item.id), 0.0, y));
            commands.push(Command::Update {
                id: format!("{}-rule", item.id),
                props: PropsUpdate {
                    size: Some([width, 1.0]),
                    ..PropsUpdate::default()
                },
            });
        }
        commands
    }

    /// What a click on a door does: the action of its key.
    pub(crate) fn door(&mut self, what: &str) {
        let action = match what {
            "programs" => System::Run("fuzzel".into()).into(),
            "lock" => System::Lock.into(),
            "power" => System::Power.into(),
            "screenshot" => System::Screenshot.into(),
            "volume" => return self.level_toggle(),
            "settings" => System::Settings.into(),
            _ => return,
        };
        self.perform(action);
    }

    /// Places the items of a line: the end keeps its place, the start ends
    /// before it, and the middle sits between them; what does not fit is
    /// cut.
    fn line(&self, sizes: &[(&Item, f64, f64)], [top, width, height]: [f64; 3]) -> Vec<Command> {
        let config = &self.settings.value;
        let crate::config::Scale { baseline, base, .. } = config.scale();
        let gap = config.page.gap * base;
        let group = |pick: fn(i32) -> bool| -> Vec<(&Item, f64, f64)> {
            (sizes.iter())
                .filter(|(i, _, _)| pick(i.slot))
                .copied()
                .collect()
        };
        let span = |g: &[(&Item, f64, f64)]| -> f64 {
            #[allow(clippy::cast_precision_loss, reason = "a few items")]
            let gaps = g.len().saturating_sub(1) as f64 * gap;
            g.iter().map(|(_, w, _)| w).sum::<f64>() + gaps
        };
        let (start, middle, mut end) = (group(|s| s < 0), group(|s| s == 0), group(|s| s > 0));
        let taken = [&start, &middle].map(|g| if g.is_empty() { 0.0 } else { span(g) + gap });
        let over = span(&end) - (width - taken.iter().sum::<f64>());
        let mut commands = clock_gives_way(&mut end, over);
        let end_x = (width - span(&end)).max(0.0);
        let high = if end.is_empty() { end_x } else { end_x - gap };
        let low = if start.is_empty() {
            0.0
        } else {
            span(&start).min(high) + gap
        };
        let mid_x = ((width - span(&middle)) / 2.0)
            .round()
            .min(high - span(&middle))
            .max(low);
        for (group, x0, room, flush) in [
            (start, 0.0, high, false),
            (middle, mid_x, high - mid_x, false),
            (end, end_x, width - end_x, true),
        ] {
            let mut next = x0;
            let last = group.len().saturating_sub(1);
            for (i, (item, w, h)) in group.into_iter().enumerate() {
                let left = x0 + room - next;
                let lead = lead(item);
                let x = if flush && i == last {
                    next + trailing(&item.props)
                } else {
                    next
                };
                if w > left + 0.5 {
                    commands.push(shorten(item, left / w));
                }
                let y = ((height - h.max(baseline)) / 2.0).round();
                let ink = props_ink(&item.props);
                let y = y + self.to_grid(top + y + ink.top + ink.height);
                commands.push(move_to(item.id.clone(), x + lead, y));
                commands.extend(close_place(item, [x, y + ink.top + ink.height / 2.0]));
                if item.hit.is_some() {
                    let at = [x, y, w.min(left), h.max(baseline)];
                    commands.extend(hit_place(&item.id, at, x, props_ink(&item.props)));
                }
                next += w.min(left) + gap;
            }
        }
        commands
    }

    /// Shows or hides a region, by key or by method. Without `shown`, a
    /// region whose docked app has no focus takes it first; a second
    /// press hides it. Answers whether it shows. Only a toggle of the
    /// user moves the keyboard.
    pub fn toggle(
        &mut self,
        region: Region,
        shown: Option<bool>,
        user: bool,
    ) -> Result<bool, ClientError> {
        let name = self.main_page().cloned().unwrap_or_default();
        let items = self.items(&name);
        let visible = self.visible_in(&name, &items).contains(&region);
        let app = self.placed(&name).get(&region).and_then(|slots| {
            let contents = &self.settings.value.contents;
            (slots.iter())
                .find(|(_, c)| contents[c].kind == Kind::App)
                .map(|(_, c)| c.clone())
        });
        let surface = app.as_ref().and_then(|a| self.docks.get(a)).cloned();
        if user
            && shown.is_none()
            && visible
            && let Some(surface) = &surface
            && self.focus.surface.as_ref() != Some(surface)
        {
            self.focus(Some(surface.clone()))?;
            return Ok(true);
        }
        let new = shown.unwrap_or(!visible);
        self.toggled.insert(region, new);
        if new && let Some(app) = &app {
            match &surface {
                Some(surface) if user => self.focus(Some(surface.clone()))?,
                Some(_) => {}
                None => {
                    self.start_dock(app);
                    if user {
                        self.dock_focus = Some(app.clone());
                    }
                }
            }
        }
        if user && !new && surface.is_some() && self.focus.surface == surface {
            let page = self.current.as_ref();
            let window = page.and_then(|page| self.windows.get(page)).cloned();
            self.focus(window)?;
        }
        self.render()?;
        if matches!(region, Region::Left | Region::Right) {
            self.rebuild_pages()?;
        }
        Ok(new)
    }

    /// Starts the docked apps of the regions that show in the current
    /// scene; a build calls it, so a failing command does not repeat.
    pub fn autostart(&mut self) {
        let name = self.main_page().cloned().unwrap_or_default();
        let contents = &self.settings.value.contents;
        let apps: Vec<String> = (self.placed(&name).into_iter())
            .filter(|(region, _)| self.shown(*region, &name))
            .flat_map(|(_, slots)| slots.into_iter().map(|(_, c)| c))
            .filter(|c| contents[c].kind == Kind::App && !self.docks.contains_key(c))
            .collect();
        for app in apps {
            self.start_dock(&app);
        }
    }

    /// Starts the app of a content, once.
    fn start_dock(&mut self, app: &str) {
        let waiting = (self.starting.values()).any(|t| *t == crate::Target::Dock(app.into()));
        if waiting {
            return;
        }
        let config = &self.settings.value;
        let command = app_command(config, &config.contents[app]);
        let mint = self.rt.conn.activation_token();
        if let Some((token, _)) = crate::launch::start(&command, mint.as_deref()) {
            self.starting.insert(token, crate::Target::Dock(app.into()));
        }
    }

    /// Gives the keyboard to a surface, or to none.
    pub fn focus(&mut self, surface: Option<String>) -> Result<(), ClientError> {
        let focus = self.focus.to(surface);
        self.apply(vec![focus])
    }

    /// The time of day for a line that says when something came.
    pub(crate) fn time(&self) -> String {
        wall(&self.settings.value.common.system.clock.format("%H:%M"))
    }

    /// The clocks anew, and a tick at the next minute.
    pub fn tick_clocks(&mut self) -> Vec<Command> {
        let contents = &self.settings.value.contents;
        let clock = &self.settings.value.common.system.clock;
        self.clocks = (contents.iter())
            .filter(|(_, c)| c.kind == Kind::Clock)
            .map(|(name, c)| (name.clone(), wall(&clock.format(&c.format))))
            .collect();
        vec![Command::Animate {
            id: crate::CLOCK.into(),
            props: PropsUpdate::default(),
            duration: to_next_minute(),
            easing: Easing::Linear,
        }]
    }

    /// What `region.list` answers.
    pub fn list(&self) -> serde_json::Value {
        let name = self.main_page().cloned().unwrap_or_default();
        let placed = self.placed(&name);
        let items = self.items(&name);
        let visible = self.visible_in(&name, &items);
        let regions: serde_json::Map<String, serde_json::Value> = Region::ALL
            .iter()
            .map(|r| {
                let contents: Vec<&String> = placed
                    .get(r)
                    .into_iter()
                    .flatten()
                    .map(|(_, c)| c)
                    .collect();
                let value = serde_json::json!({
                    "shown": self.shown(*r, &name),
                    "visible": visible.contains(r),
                    "contents": contents,
                });
                (r.name().to_owned(), value)
            })
            .collect();
        let contents: serde_json::Map<String, serde_json::Value> = (self.settings.value.contents)
            .iter()
            .map(|(n, c)| {
                let (title, text) = self.content_text(n, c, &name);
                let value = serde_json::json!({
                    "kind": c.kind,
                    "title": title,
                    "text": text,
                    "running": self.docks.contains_key(n),
                });
                (n.clone(), value)
            })
            .collect();
        serde_json::json!({"scene": name, "regions": regions, "contents": contents})
    }
}

#[cfg(test)]
mod tests {
    use chora_kit::settings::parse;

    use super::*;
    use crate::config::{Config, DEFAULT};

    /// The clock never asks for more than the core allows, also in the
    /// first milliseconds of a minute.
    #[test]
    fn the_clock_duration_stays_in_range_at_a_minute_boundary() {
        for now in [0, 1, 49, 50, 59_999, 60_000, 120_000, 120_049] {
            let ms = next_minute_after(now);
            assert!(
                (0.0..=chora_scene::MAX_DURATION).contains(&ms),
                "{now}: {ms}"
            );
        }
        assert_eq!(next_minute_after(59_000), 1_050.0);
    }

    fn names(placed: &BTreeMap<Region, Vec<(i32, &str)>>, region: Region) -> Vec<String> {
        placed[&region]
            .iter()
            .map(|(_, n)| (*n).to_owned())
            .collect()
    }

    #[test]
    fn the_first_rule_wins_by_content_kind_and_scene() {
        let config = parse::<Config>(DEFAULT).unwrap();
        let page = layout(&config.rules, &config.contents, "agenda", false);
        let app = layout(&config.rules, &config.contents, "foot", true);
        assert_eq!(names(&page, Region::Header), ["head", "clock"]);
        assert_eq!(
            names(&page, Region::Footer),
            ["prev", "hud", "next", "column"]
        );
        assert_eq!(
            names(&page, Region::Right),
            [
                "state", "agents", "notes", "chat", "notices", "keys", "doors"
            ]
        );
        assert!(!page.contains_key(&Region::Drawer), "no drawer by default");
        assert_eq!(names(&app, Region::Header), ["head", "hud", "clock"]);
        assert_eq!(
            names(&app, Region::Footer),
            ["prev", "close", "next", "column"],
            "the way back and on stand under a window too (mc-74)"
        );
        assert_eq!(
            names(&app, Region::Right)[..3],
            ["state", "agents", "notes"],
            "the helpers keep their place beside a window (12-24)"
        );
    }

    /// The settings and the doors stand in the column: a drawer over it
    /// opened them out of sight.
    #[test]
    fn the_drawer_leaves_the_column_free() {
        let (mut mc, model) = crate::testing::mc("drawer-column", [1280, 720]);
        mc.show("agenda", false).unwrap();
        mc.solo("overlay", Region::Drawer, Some(true), false)
            .unwrap();
        let boxes = mc.boxes_of("agenda");
        let ([left, _, width, _], column) = (boxes[&Region::Drawer], boxes[&Region::Right]);
        assert!(left + width < column[0], "{left} + {width}, {column:?}");
        let sheet = format!("{}-sheet", mc.region_id(Region::Drawer));
        let covered = {
            let core = model.lock().unwrap();
            let drawn = core.scene.node(&sheet).unwrap();
            drawn.props.size.unwrap()[0]
        };
        assert!(covered < column[0], "covers {covered} of {column:?}");
        mc.toggle(Region::Right, Some(false), false).unwrap();
        let wide = mc.boxes_of("agenda")[&Region::Drawer][2];
        assert!(wide > width, "{wide} without the column, {width} beside it");
    }

    #[test]
    fn a_rule_of_the_session_goes_first_and_one_by_kind_catches_the_rest() {
        let config = parse::<Config>(DEFAULT).unwrap();
        let mut rules = vec![Rule {
            content: None,
            kind: Some(Kind::Text),
            scenes: vec!["agenda".into()],
            region: Region::Left,
            slot: 3,
        }];
        rules.extend(config.rules.clone());
        let moved = layout(&rules, &config.contents, "agenda", false);
        assert_eq!(
            names(&moved, Region::Left),
            [
                "close", "column", "next", "notes", "outline", "overlay", "prev"
            ]
        );
        assert_eq!(
            names(&moved, Region::Right),
            ["state", "agents", "chat", "notices", "keys", "doors"]
        );
        let other = layout(&rules, &config.contents, "mail", false);
        assert_eq!(
            names(&other, Region::Right),
            [
                "state", "agents", "notes", "chat", "notices", "keys", "doors"
            ]
        );
    }
    #[test]
    fn mistakes_fail() {
        let config = parse::<Config>(DEFAULT).unwrap();
        let mut rules = config.rules.clone();
        rules.push(Rule {
            content: Some("shell".into()),
            kind: None,
            scenes: Vec::new(),
            region: Region::Header,
            slot: 0,
        });
        assert!(
            check(
                &config.regions,
                &config.contents,
                &rules,
                (&config.preset, &config.presets)
            )
            .is_err()
        );
        let gone = DEFAULT.replace("content: notes,", "content: nothing,");
        assert!(parse::<Config>(&gone).unwrap_err().contains("no content"));
        let mut regions = config.regions.clone();
        regions.drawer.size = 0.0;
        assert!(
            check(
                &regions,
                &config.contents,
                &config.rules,
                (&config.preset, &config.presets)
            )
            .is_err()
        );
    }

    /// A page whose grid is wider than the room beside the column takes
    /// the room of the column when it hides, and gives it back when it
    /// shows again.
    #[test]
    fn the_page_widens_when_the_column_hides() {
        let (mut mc, _model) = crate::testing::mc("wide", [1280, 720]);
        mc.show("morning", true).unwrap();
        let with = mc.geometry("morning").unwrap().text;
        mc.toggle(Region::Right, Some(false), true).unwrap();
        let without = mc.geometry("morning").unwrap().text;
        assert!(without[2] > with[2], "{with:?} and {without:?}");
        mc.toggle(Region::Right, Some(true), true).unwrap();
        assert_eq!(mc.geometry("morning").unwrap().text, with);
    }

    /// The column that came back after Super+n shows no head over a text
    /// that has no lines, as it did not before.
    #[test]
    fn a_column_that_came_back_shows_no_empty_head() {
        let (mut mc, _model) = crate::testing::mc("empty-head", [1280, 720]);
        mc.show("agenda", true).unwrap();
        let heads = |mc: &crate::Mc| -> Vec<String> {
            let (items, _) = mc.items("agenda").remove(&Region::Right).unwrap();
            (items.into_iter())
                .map(|item| item.id)
                .filter(|id| id.ends_with("-title"))
                .collect()
        };
        let before = heads(&mc);
        mc.toggle(Region::Right, Some(false), true).unwrap();
        mc.toggle(Region::Right, Some(true), true).unwrap();
        assert_eq!(heads(&mc), before);
    }

    /// Live at 1156 logical pixels (scale 1.5): the right side showed
    /// as open but drew nothing, since the sides had to leave room for
    /// all four columns of the grid, which wrap there anyway.
    /// A side that does not leave a column of text still hides.
    #[test]
    fn the_sides_show_on_a_narrow_output() {
        let (mut mc, model) = crate::testing::mc("narrow", [1156, 1115]);
        mc.show("agenda", true).unwrap();
        mc.set_text("notes", None, |_| vec!["Call Lena".into()])
            .unwrap();
        let id = format!("{}-notes", mc.region_id(Region::Right));
        assert!(crate::testing::has(&model, &id), "{id}");
        assert!(mc.side_widths("agenda")[1] > 0.0);
        let (mc, _) = crate::testing::mc("tiny", [700, 700]);
        assert_eq!(mc.side_widths("agenda"), [0.0, 0.0]);
    }

    /// The probe of an update whose transaction the caller drops, as
    /// the core refuses it, must not stay: every later update failed with
    /// Exists.
    #[test]
    fn the_probe_goes_also_when_the_update_is_dropped() {
        let (mut mc, model) = crate::testing::mc("probe", [1920, 1080]);
        mc.show("agenda", true).unwrap();
        let dropped = mc.regions().unwrap();
        assert!(!dropped.is_empty(), "an update of the same regions");
        assert!(!crate::testing::has(&model, PROBE));
    }

    /// How a core that wraps lays out a text: its width, its lines and the
    /// height of a line. A letter is 0.6 em wide, a line 1.2 em high.
    fn wrapped(props: &chora_scene::Props) -> (f64, f64, f64) {
        let size = props.font_size.unwrap_or(16.0);
        let letters = f64::from(u16::try_from(props.text.as_deref().map_or(0, str::len)).unwrap());
        let natural = letters * 0.6 * size;
        let room = props.max_width.unwrap_or(natural).max(1.0);
        let line = size * props.line_height.unwrap_or(1.2);
        (natural.min(room), (natural / room).ceil().max(1.0), line)
    }

    /// A core whose texts are as wide and as high as `wrapped` says.
    fn core_that_wraps() -> chora_kit::testing::FakeCore {
        let core = chora_kit::testing::FakeCore::start();
        let seen = core.model();
        core.respond(move |method, params| {
            let id = params["selector"].as_str()?.strip_prefix("id:")?;
            let model = seen.lock().unwrap();
            let (width, lines, line) = wrapped(&model.scene.node(id)?.props);
            let rect = [0.0, 0.0, width, lines * line];
            (method == "scene.query").then(|| serde_json::json!([{"rects": {"test": rect}}]))
        });
        core
    }

    /// The film of 12-24, 19 s: the task of a helper took six lines of the
    /// column, the rule over the keys struck through the door of the chat
    /// and the doors at the foot left the screen. A row tells the start of
    /// a task, and the keys give way from the last one.
    #[test]
    fn a_full_column_keeps_its_chat_and_its_doors_on_the_screen() {
        const TASK: &str = "Please record a screencast of the screen: ask me first, then start \
             it with the screencast tool of mc and tell me the file. I stop it with the key \
             Super+Shift+Print or by voice.";
        for (helpers, all_keys) in [(1, true), (4, false)] {
            let core = core_that_wraps();
            let tag = format!("full-column-{helpers}");
            let mut mc = crate::testing::mc_on(&core, &tag, [1280, 720]);
            mc.show("morning", true).unwrap();
            for name in ["coder", "atlas", "writer", "scout"].iter().take(helpers) {
                let state = serde_json::json!({"name": name, "state": "done", "task": TASK});
                mc.follow("voice.state", "voice", state).unwrap();
            }
            mc.render().unwrap();
            let id = |part: &str| format!("{}-{part}", mc.region_id(Region::Right));
            let model = core.model();
            let model = model.lock().unwrap();
            let node = |part: &str| {
                model
                    .scene
                    .node(&id(part))
                    .unwrap_or_else(|| panic!("{part}"))
            };
            let top = |part: &str| node(part).props.transform.translation_2d().1;
            let shown = |row: usize| node(&format!("keys-{row}-key")).props.visible;
            assert!(
                top("chat-door") + 28.0 <= top("keys-title-rule"),
                "{helpers}"
            );
            assert!(top("doors-volume") + 28.0 <= 720.0, "{helpers}");
            assert!(shown(0), "the way to all keys stays");
            assert_eq!(shown(4), all_keys, "{helpers} helpers");
        }
    }

    /// Live at 1280 x 800 (net3-m1): the words of a row of the key column
    /// that wrap ("Start a program or run a command") ran over the row
    /// below, when the items only changed their texts. The probe that
    /// measures the new texts must wrap where the item itself wraps.
    #[test]
    fn a_wrapped_row_of_the_key_column_leaves_room_for_the_next_row() {
        let core = core_that_wraps();
        let mut mc = crate::testing::mc_on(&core, "wrapped-keys", [1280, 800]);
        mc.show("agenda", true).unwrap();
        let moves = mc.regions().unwrap();
        let id =
            |row: usize, part: &str| format!("{}-keys-{row}-{part}", mc.region_id(Region::Right));
        let top = |id: &str| {
            moves.iter().find_map(|command| match command {
                Command::Update { id: at, props } if at == id => {
                    (props.transform.as_ref()).map(|t| t.translation_2d().1)
                }
                _ => None,
            })
        };
        let model = core.model();
        let mut wraps = 0;
        for row in 0..5 {
            let words = id(row, "words");
            let props = model
                .lock()
                .unwrap()
                .scene
                .node(&words)
                .unwrap()
                .props
                .clone();
            let (_, lines, line) = wrapped(&props);
            wraps += usize::from(lines > 1.0);
            let (this, next) = (top(&words).unwrap(), top(&id(row + 1, "key")).unwrap());
            assert!(
                this + lines * line <= next,
                "row {row} ({:?}, {lines} lines) ends at {} over the next row at {next}",
                props.text,
                this + lines * line
            );
        }
        assert!(
            wraps > 0,
            "no row of the key column wraps: the test sees nothing"
        );
    }

    type Pill = std::sync::Arc<std::sync::Mutex<crate::HashMap<String, f64>>>;

    /// mc on a core whose HUD nodes stand at the left edges of `pill`; the
    /// chat node lies on the output of mc ("test"), the others on "T".
    fn mc_with_pill(size: [i32; 2], pill: &Pill) -> crate::Mc {
        let core = chora_kit::testing::FakeCore::start().selecting();
        let seen = std::sync::Arc::clone(pill);
        core.respond(move |method, params| {
            let id = params["selector"].as_str()?.strip_prefix("id:")?;
            let x = *seen.lock().unwrap().get(id)?;
            let output = if id == "hud-chat" { "test" } else { "T" };
            let rects = serde_json::json!({output: [x, 27.0, 40.0, 32.0]});
            (method == "scene.query").then(|| serde_json::json!([{"id": id, "rects": rects}]))
        });
        crate::testing::mc_on(&core, "header-chat", size)
    }

    /// Super+a with the chat opening: the host moves the word of the pill
    /// into the chat for a moment, and the header end and the date stay
    /// where they are, with the column shown and hidden (Super+n), the
    /// pill alone and with the badge of a muted mic, at 1280x720 and
    /// 1024x768 (rmmr1-1, rpm2-5 a); also as the badge goes with the pill
    /// or appears there, where the host lets it cover no text.
    #[test]
    fn the_header_end_stays_while_the_chat_opens_over_the_pill() {
        let cases = [[1280, 720], [1024, 768]]
            .into_iter()
            .flat_map(|size| [false, true].map(|badge| (size, badge)))
            .flat_map(|(size, badge)| [false, true].map(|shown| (size, badge, shown)));
        for (size, badge, shown) in cases {
            let right = f64::from(size[0]) - 160.0;
            let pill = Pill::default();
            pill.lock().unwrap().insert("hud-word".into(), right);
            if badge {
                (pill.lock().unwrap()).insert("hud-badge".into(), right - 173.0);
            }
            let mut mc = mc_with_pill(size, &pill);
            mc.learn_rooms().unwrap();
            mc.toggled.insert(Region::Right, shown);
            let case = format!("{size:?} badge {badge} column shown {shown}");
            let before = mc.boxes_of("agenda")[&Region::Header];
            mc.chat.open = true;
            pill.lock().unwrap().insert("hud-word".into(), 764.0);
            mc.learn_rooms().unwrap();
            let open = mc.boxes_of("agenda")[&Region::Header];
            assert_eq!(open, before, "Super+a moves the date: {case}");
            pill.lock().unwrap().insert("hud-badge".into(), 300.0);
            mc.learn_rooms().unwrap();
            let open = mc.boxes_of("agenda")[&Region::Header];
            assert_eq!(open, before, "the badge moves the date: {case}");
        }
    }

    /// The host draws the chat and moves the word of the pill in one
    /// transaction, and tells mc by `assistant.chat` only after it: a round
    /// of the rooms that reads in between sees the moved word while mc
    /// still counts the chat as closed. The chat that stands on the output
    /// is a chat that is open, whatever the event says yet, so the header
    /// end stays (sh-50: the clock moved from 612 to 430 as the chat opened).
    #[test]
    fn a_chat_that_mc_has_not_heard_of_yet_does_not_move_the_header_end_sh_50() {
        let pill = Pill::default();
        pill.lock().unwrap().insert("hud-word".into(), 1120.0);
        let mut mc = mc_with_pill([1280, 720], &pill);
        mc.learn_rooms().unwrap();
        let before = mc.boxes_of("agenda")[&Region::Header];
        assert!(!mc.chat.open, "no event has come");
        pill.lock().unwrap().insert("hud-chat".into(), 860.0);
        pill.lock().unwrap().insert("hud-word".into(), 764.0);
        mc.learn_rooms().unwrap();
        assert_eq!(
            mc.boxes_of("agenda")[&Region::Header],
            before,
            "the header end follows the word into the chat"
        );
        let open = serde_json::json!({"output": "test", "open": true});
        mc.chat_drawer(&open).unwrap();
        let closed = serde_json::json!({"output": "test", "open": false});
        pill.lock().unwrap().remove("hud-chat");
        pill.lock().unwrap().insert("hud-word".into(), 1120.0);
        mc.chat_drawer(&closed).unwrap();
        assert_eq!(mc.boxes_of("agenda")[&Region::Header], before);
    }

    /// The clock lay under a wider word until the next round of the rooms
    /// (12-24): the header ends before it as soon as the host tells it.
    #[test]
    fn the_header_ends_before_a_new_word_at_once() {
        let pill = Pill::default();
        pill.lock().unwrap().insert("hud-word".into(), 1120.0);
        let mut mc = mc_with_pill([1280, 720], &pill);
        mc.learn_rooms().unwrap();
        mc.toggled.insert(Region::Right, false);
        let before = mc.boxes_of("agenda")[&Region::Header][2];
        pill.lock().unwrap().insert("hud-word".into(), 1040.0);
        let data = serde_json::json!({"word": "Listening", "muted": false});
        mc.emitted("assistant.word", "assistant", data).unwrap();
        let after = mc.boxes_of("agenda")[&Region::Header][2];
        assert!((before - after - 80.0).abs() < 0.5, "{before} then {after}");
    }

    /// The word of the pill changes its width while the chat is open
    /// (Working, then Idle): the edge counts as the chat closes, not at the
    /// next round of the rooms (rmmr2-3).
    #[test]
    fn a_pill_that_changed_while_the_chat_was_open_counts_as_it_closes() {
        let pill = Pill::default();
        pill.lock().unwrap().insert("hud-word".into(), 1000.0);
        let mut mc = mc_with_pill([1280, 720], &pill);
        mc.learn_rooms().unwrap();
        let open = serde_json::json!({"output": "test", "open": true});
        mc.chat_drawer(&open).unwrap();
        pill.lock().unwrap().insert("hud-word".into(), 940.0);
        mc.learn_rooms().unwrap();
        assert_eq!(mc.rooms.pill_left, Some(1000.0), "kept while open");
        let closed = serde_json::json!({"output": "test", "open": false});
        mc.chat_drawer(&closed).unwrap();
        assert_eq!(mc.rooms.pill_left, Some(940.0), "read as the chat closed");
    }

    /// How many items of the header an update of the regions moves.
    fn header_moves(mc: &mut crate::Mc) -> usize {
        let header = mc.region_id(Region::Header);
        let commands = mc.regions().unwrap();
        let places = |c: &&Command| {
            matches!(c, Command::Update { id, props }
                if id.starts_with(&header) && props.transform.is_some())
        };
        commands.iter().filter(places).count()
    }

    /// A header item whose probe the core did not lay out yet counts no
    /// 0 wide: the header keeps its places for that update, and the clock
    /// does not jump by its width and gap (rmmr1-2).
    #[test]
    fn a_probe_without_a_rect_keeps_the_places_of_the_header() {
        let core = chora_kit::testing::FakeCore::start();
        let seen = core.model();
        let lost: std::sync::Arc<std::sync::Mutex<Option<String>>> = std::sync::Arc::default();
        let missing = std::sync::Arc::clone(&lost);
        core.respond(move |method, params| {
            let id = params["selector"].as_str()?.strip_prefix("id:")?;
            if missing.lock().unwrap().as_deref() == Some(id) {
                return None;
            }
            let model = seen.lock().unwrap();
            let (width, lines, line) = wrapped(&model.scene.node(id)?.props);
            let rect = [0.0, 0.0, width, lines * line];
            (method == "scene.query").then(|| serde_json::json!([{"rects": {"test": rect}}]))
        });
        let mut mc = crate::testing::mc_on(&core, "probe-no-rect", [1280, 720]);
        mc.show("agenda", true).unwrap();
        assert!(header_moves(&mut mc) > 0, "the control: the header moves");
        let items = mc.items("agenda");
        let end = items[&Region::Header]
            .0
            .iter()
            .find(|i| i.slot > 0)
            .unwrap();
        *lost.lock().unwrap() = Some(probe(&end.id));
        assert_eq!(header_moves(&mut mc), 0, "{} has no rect", end.id);
    }

    #[test]
    fn a_window_that_no_scene_started_keeps_off_the_edge() {
        let (mc, _) = crate::testing::mc("window-inset", [1280, 720]);
        let b = mc.settings.value.scale().baseline;
        let window = mc.window_box("window-without-scene").unwrap();
        assert!(window[0] >= 2.0 * b, "the window starts at x {}", window[0]);
    }

    #[test]
    fn colors_go_into_the_command() {
        let colors = [("background".to_owned(), [1.0, 0.5, 0.0, 1.0])].into();
        assert_eq!(
            command(
                "foot -o {section}.bg={background} {x}",
                &colors,
                "colors-dark"
            ),
            "foot -o colors-dark.bg=ff8000 {x}"
        );
    }

    /// The terminal that the person chose starts in the drawer and in the
    /// scene of the terminal; an app that is no terminal stays.
    #[test]
    fn the_chosen_terminal_takes_the_place_of_foot() {
        let (mut mc, _model) = crate::testing::mc("chosen-terminal", [1280, 720]);
        let config = &mut mc.settings.value;
        let own = terminal(config);
        assert!(own.starts_with("foot -o pad=0x0"), "of the look: {own}");
        config.common.system.programs.terminal = Some("kitty".into());
        assert_eq!(app_command(config, &config.contents["shell"]), "kitty");
        assert_eq!(terminal(config), "kitty");
        let mut news = config.contents["shell"].clone();
        news.command = "news --all".into();
        assert_eq!(app_command(config, &news), "news --all");
    }
}

/// The width with its lead and the height of each item of a line. A probe
/// of a shown item that the core did not lay out yet leaves the line where
/// it is, not measured as 0 wide (rmmr1-2): then there are none.
fn line_sizes(
    items: &[Item],
    probed: bool,
    measure: impl Fn(&Item) -> Option<[f64; 4]>,
) -> Option<Vec<(&Item, f64, f64)>> {
    let size = |item| match measure(item) {
        Some([_, _, w, h]) => Some((item, w + lead(item), h)),
        None if probed && item.props.visible != Some(false) => None,
        None => Some((item, lead(item), 0.0)),
    };
    items.iter().map(size).collect()
}

/// The heights, widths and left edges of the items of a side.
struct Measures {
    heights: Vec<f64>,
    widths: Vec<f64>,
    lefts: Vec<f64>,
}

/// The measures of the items of a side, borrowed.
#[derive(Clone, Copy)]
struct Side<'a> {
    top: f64,
    width: f64,
    heights: &'a [f64],
    widths: &'a [f64],
    lefts: &'a [f64],
}
