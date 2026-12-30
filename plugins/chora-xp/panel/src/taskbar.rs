//! The taskbar at the bottom of the work area of each output, drawn as
//! image nodes: XP's blue bar, the green start button, one button per
//! window and the notification area with the clock.

use std::{collections::HashMap, fmt::Write as _, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
    sheets,
    text::{Font, Text},
    theme::{Picture, Rect, Theme},
};
use chora_kit::zoom;
use chora_scene::{Command, NodeKind, PropsUpdate, text_meta};

/// The number of desktops, one per button of the pager.
pub const DESKTOPS: usize = 4;

/// The height of the taskbar.
pub const HEIGHT: i32 = 30;
const START_WIDTH: i32 = 99;
/// The left edge of the first task button.
const TASKS_LEFT: i32 = 105;
const TASK_TOP: i32 = 3;
/// The rows of XP's taskbar at its own height of 30 pixels, top first, as
/// Luna draws it: a light edge, then the blue that the task buttons stand
/// out from. A taller taskbar repeats rows of the blue between the light
/// edge and the dark one.
const LUNA_ROWS: [&str; 30] = [
    "3168d5", "3888e9", "4993e6", "307be5", "286add", "245dd7", "2359d6", "2257d5", "2257d5",
    "2257d6", "2157d7", "2259d7", "225ad9", "235bd9", "235cdb", "245ddb", "245edc", "245ddb",
    "245edc", "255fdc", "2660dd", "2661dd", "2662df", "2662df", "2663e0", "2663e0", "2561de",
    "235bd9", "1e50c4", "1941a5",
];
const TASK_HEIGHT: i32 = 24;
/// The width of a task button in the previews of the dialog.
const PREVIEW_TASK: i32 = 104;
const TASK_GAP: i32 = 2;
const TASK_WIDTH: i32 = 160;
const TRAY_WIDTH: i32 = 72;
/// The notification area without the clock.
const TRAY_EMPTY: i32 = 8;
/// The helper of the notification area, at its left: 12 pixels of room
/// before the 16 pixel icon and 4 after. A click opens the chat.
pub const HELPER: i32 = 32;
/// The helper, a small paperclip, drawn on a grid of 16 pixels.
const HELPER_SHAPE: &str = r##"<path d="M6.5 5.5V10.5a1.75 1.75 0 0 0 3.5 0V4.25a3.5 3.5 0 0 0-7 0V10a5 5 0 0 0 10 0V5" stroke="#ffffff" fill="none" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round"/>"##;
/// The speaker of the notification area, left of the clock: 4 pixels
/// of room before the 16 pixel icon and 4 after, so that the icons stand
/// 8 pixels apart. A click mutes or unmutes. It keeps its width: a bar
/// right of the cone rises with the level, and the tooltip says it in words.
pub const SPEAKER: i32 = 24;
/// The speaker on a grid of 16 pixels.
const SPEAKER_SHAPE: &str = r##"<path d="M1.5 5.75H5L9 2.25v11.5L5 10.25H1.5z" fill="#ffffff"/>"##;
/// The level of a speaker that plays: a bar right of the cone on the
/// grid of 16 pixels that rises from 1 to 12 pixels with the percent.
fn level_bar(percent: u32) -> String {
    let height = 1.0 + 11.0 * f64::from(percent.min(100)) / 100.0;
    format!(
        r##"<rect x="11" y="{}" width="3" height="{height}" fill="#ffffff"/>"##,
        14.0 - height
    )
}
/// The red no-sign over a speaker that is muted or has no output, round
/// the middle of its grid of 16 pixels.
const NO_SIGN: &str = r##"<circle cx="8" cy="8" r="6.5" fill="none" stroke="#D8321F" stroke-width="2"/><path d="M3.4 3.4L12.6 12.6" stroke="#D8321F" stroke-width="2"/>"##;
/// The red no-sign as a badge at the lower right corner of a speaker, so
/// that its cone stays whole.
const NO_BADGE: &str = r##"<circle cx="12" cy="10.8" r="3.2" fill="none" stroke="#D8321F" stroke-width="1.6"/><path d="M9.8 8.6L14.2 13" stroke="#D8321F" stroke-width="1.6"/>"##;
/// The room before the first icon of the notification area and after the
/// clock.
const TRAY_PAD: i32 = 12;
/// How far the measured width of the clock runs beyond its last column of
/// ink.
const CLOCK_BEARING: i32 = 2;
/// The side of an icon of the notification area.
const TRAY_ICON: i32 = 16;
/// What shows of a taskbar that hides itself, as on XP.
pub const HIDDEN_STRIP: i32 = 2;
/// How long the taskbar takes to slide away or back.
const SLIDE_TIME: f64 = 0.15;
/// The buttons of the desktops, left of the tray, as in the virtual
/// desktop manager of the power toys for XP.
const PAGER_BUTTON: i32 = 22;
const PAGER_TOP: i32 = (HEIGHT - PAGER_BUTTON) / 2;
const PAGER_GAP: i32 = 2;
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    reason = "four"
)]
const PAGER_WIDTH: i32 = DESKTOPS as i32 * PAGER_BUTTON + (DESKTOPS as i32 - 1) * PAGER_GAP + 6;
const WHITE: [u8; 4] = [255, 255, 255, 255];

/// The fill and the edge of a workspace button: the blue of the Luna tray
/// (#0D8DEA) darkened until a white digit reads on it at 4.5:1, also when
/// Turn off computer takes the color from the screen. The one in use is
/// pressed, a deep navy at 3:1 and more from the others, the one under the
/// pointer lighter.
fn pager_colors(current: bool, hovered: bool) -> (&'static str, &'static str) {
    match (current, hovered) {
        (true, true) => ("#0A2A5C", "#041634"),
        (true, false) => ("#06204A", "#041634"),
        (false, true) => ("#0B76CD", "#0A4F96"),
        (false, false) => ("#0A74CA", "#0A4F96"),
    }
}

/// The light line along the top of a workspace button that is not in use,
/// the one of the Luna tray.
const PAGER_LIGHT: &str = "#3AA9F0";

/// The settings of Taskbar and Start Menu Properties.
#[allow(clippy::struct_excessive_bools, reason = "independent check boxes")]
#[derive(
    Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize, schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    /// Lock the taskbar: only a check mark, since nothing moves
    /// or sizes the taskbar.
    pub locked: bool,
    /// The taskbar slides away until the pointer touches the bottom edge.
    pub auto_hide: bool,
    /// Windows cannot cover the taskbar.
    pub on_top: bool,
    /// The buttons of the desktops next to the tray; XP has none.
    #[serde(default = "pager_on")]
    pub pager: bool,
    /// The clock in the notification area.
    pub clock: bool,
    /// The speaker in the notification area.
    #[serde(default = "speaker_on")]
    pub speaker: bool,
}

fn speaker_on() -> bool {
    true
}

fn pager_on() -> bool {
    true
}

/// A window as its task button shows it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Task {
    /// The surface node.
    pub surface: String,
    /// The window title.
    pub title: String,
    /// The icon of the application.
    pub icon: Option<PathBuf>,
    /// The window has the focus.
    pub active: bool,
    /// The window is minimized.
    pub minimized: bool,
    /// The window asks for the person: its button is lit until they come.
    #[serde(default)]
    pub wants: bool,
}

/// A node of a taskbar, by its id.
#[derive(Debug, PartialEq, Eq)]
pub enum Part {
    /// The start button of an output.
    Start(String),
    /// The task button of a surface.
    Task(String),
    /// The button of a desktop.
    Pager(usize),
    /// The speaker of the notification area of an output.
    Speaker(String),
    /// The helper of the notification area of an output.
    Helper(String),
}

/// What the icons of the notification area show: the speaker and the
/// helper, which shows the red no-sign while the microphone is off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Icons {
    /// The speaker.
    pub speaker: Speaker,
    /// The microphone of the helper is off.
    pub mic_off: bool,
}

/// What the speaker of the notification area shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Speaker {
    /// Sound plays at this percent.
    On(u32),
    /// Muted, or no output device: the red no-sign.
    Off,
}

impl Part {
    /// The part that a node id names.
    pub fn of(node: &str) -> Option<Self> {
        if let Some(output) = node.strip_prefix("xp-start-") {
            return Some(Self::Start(output.into()));
        }
        if let Some(output) = node.strip_prefix("xp-speaker-") {
            return Some(Self::Speaker(output.into()));
        }
        if let Some(output) = node.strip_prefix("xp-helper-") {
            return Some(Self::Helper(output.into()));
        }
        if let Some(rest) = node.strip_prefix("xp-pager-") {
            let (desktop, _output) = rest.split_once('-')?;
            return desktop.parse().ok().map(Self::Pager);
        }
        let rest = node.strip_prefix("xp-task-")?;
        let (surface, _output) = rest.split_once('-')?;
        Some(Self::Task(surface.into()))
    }
}

/// The taskbar of one output, as the window manager says it: both sides
/// know from it where each part lies.
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent states of a taskbar"
)]
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Bar {
    /// The output name.
    pub output: String,
    /// The work area of the output, with the taskbar, in the units of the
    /// text size of the person.
    pub area: Rect,
    /// A client shows the output, as the face of a cube.
    pub is_virtual: bool,
    /// The settings.
    pub settings: Settings,
    /// The buttons of the desktops show: on a screen, and on the faces of
    /// a cube that another client hosts.
    pub pager: bool,
    /// The desktop that the output shows.
    pub desktop: usize,
    /// The windows with a button, from the left.
    pub tasks: Vec<Task>,
    /// The taskbar slid away until the pointer comes.
    pub hidden: bool,
    /// A window on the full screen lies over the taskbar.
    pub covered: bool,
}

impl Bar {
    /// Whether a node belongs to the taskbar.
    #[must_use]
    pub fn owns(&self, node: &str) -> bool {
        [
            "xp-panel-",
            "xp-start-",
            "xp-tray-",
            "xp-speaker-",
            "xp-helper-",
            "xp-task-",
            "xp-pager-",
        ]
        .iter()
        .any(|p| node.starts_with(p))
            && node.ends_with(&format!("-{}", self.output))
    }

    /// The height that the taskbar takes from the windows: its own, or that
    /// of its strip when it hides itself.
    #[must_use]
    pub fn edge(&self) -> i32 {
        edge(self.settings)
    }

    /// The work area that the taskbar leaves to the windows.
    #[must_use]
    pub fn usable(&self) -> Rect {
        let [x, y, w, h] = self.area;
        [x, y, w, h - self.edge()]
    }

    /// The height that the taskbar reserves at the bottom of its output:
    /// its own, its strip while it is hidden, none on a virtual output.
    #[must_use]
    pub fn reserve(&self) -> i32 {
        match (self.is_virtual, self.hidden) {
            (true, _) => 0,
            (false, true) => HIDDEN_STRIP,
            (false, false) => HEIGHT,
        }
    }

    /// The top-left corner of the taskbar in scene coordinates.
    #[must_use]
    pub fn origin(&self) -> [i32; 2] {
        let [x, y, _, h] = self.area;
        [x, y + h - HEIGHT]
    }

    /// The width of the notification area.
    fn tray_width(&self) -> i32 {
        tray_width(self.settings.clock, self.settings.speaker)
    }

    /// The button of a desktop in scene coordinates.
    #[must_use]
    pub fn pager_rect(&self, desktop: usize) -> Rect {
        let [left, top, width, height] = self.area;
        let first = left + width - self.tray_width() - PAGER_WIDTH;
        let nth = i32::try_from(desktop).unwrap_or(0);
        [
            first + nth * (PAGER_BUTTON + PAGER_GAP),
            top + height - HEIGHT + PAGER_TOP,
            PAGER_BUTTON,
            PAGER_BUTTON,
        ]
    }

    /// The clock in scene coordinates, while it shows: a double click
    /// there opens Date and Time.
    #[must_use]
    pub fn clock_rect(&self) -> Option<Rect> {
        let [x, y, w, h] = self.area;
        self.settings
            .clock
            .then(|| [x + w - TRAY_WIDTH, y + h - HEIGHT, TRAY_WIDTH, HEIGHT])
    }

    /// The speaker in scene coordinates, while it shows: a click there opens
    /// the volume control.
    #[must_use]
    pub fn speaker_rect(&self) -> Option<Rect> {
        let [x, y, w, h] = self.area;
        let left = x + w - self.tray_width() + HELPER;
        (self.settings.speaker).then_some([left, y + h - HEIGHT, SPEAKER, HEIGHT])
    }

    /// The helper in scene coordinates: a click there opens the chat.
    #[must_use]
    pub fn helper_rect(&self) -> Rect {
        let [x, y, w, h] = self.area;
        [x + w - self.tray_width(), y + h - HEIGHT, HELPER, HEIGHT]
    }

    /// The rectangle of the n-th task button in the taskbar.
    fn task_rect(&self, index: usize) -> Rect {
        let n = i32::try_from(self.tasks.len().max(1)).unwrap_or(i32::MAX);
        let i = i32::try_from(index).unwrap_or(0);
        let pager = if self.pager { PAGER_WIDTH } else { 0 };
        let room = self.area[2] - self.tray_width() - pager - 6 - TASKS_LEFT;
        let width = ((room - (n - 1) * TASK_GAP) / n).clamp(24, TASK_WIDTH);
        [
            TASKS_LEFT + i * (width + TASK_GAP),
            TASK_TOP,
            width,
            TASK_HEIGHT,
        ]
    }

    /// The task button of a surface in scene coordinates.
    #[must_use]
    pub fn task_target(&self, surface: &str) -> Option<[f64; 4]> {
        let index = self.tasks.iter().position(|t| t.surface == surface)?;
        let [x, y, w, h] = self.task_rect(index);
        let [ox, oy] = self.origin();
        Some([ox + x, oy + y, w, h].map(f64::from))
    }
}

/// The width of the notification area with or without its clock and its
/// speaker.
fn tray_width(clock: bool, speaker: bool) -> i32 {
    let speaker = if speaker { SPEAKER } else { 0 };
    HELPER + speaker + if clock { TRAY_WIDTH } else { TRAY_EMPTY }
}

/// The height that a taskbar takes from the windows under some settings.
#[must_use]
pub fn edge(settings: Settings) -> i32 {
    if settings.auto_hide {
        HIDDEN_STRIP
    } else {
        HEIGHT
    }
}

/// The pixels at the bottom of the work area `area` of an output that
/// `height` units there cover in a text size.
#[must_use]
pub fn covered(area: Rect, height: i32, zoom: f64) -> i32 {
    let [_, top, _, all] = zoom::around(area, zoom);
    let [_, edge, ..] = zoom::pixels([0, top + all - height, 0, 0], zoom);
    if height == 0 {
        0
    } else {
        area[1] + area[3] - edge
    }
}

/// What every taskbar shows beside its own.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    /// The time in the notification area.
    pub clock: &'a str,
    /// Its icons.
    pub icons: Icons,
    /// The node under the pointer.
    pub hover: Option<&'a str>,
    /// The output whose start menu is open.
    pub open: Option<&'a str>,
}

/// The taskbar of one output as the scene has it.
pub struct Strip {
    bar: Bar,
    /// How far the taskbar slid down.
    offset: f64,
    /// The last update of each node, to skip repeats.
    shown: HashMap<String, Command>,
}

impl Strip {
    /// The nodes of a taskbar under a parent, still without pictures.
    #[must_use]
    pub fn create(bar: Bar, parent: &str) -> (Self, Vec<Command>) {
        let output = &bar.output;
        let mut commands = vec![Command::Create {
            id: group(output),
            kind: NodeKind::Group,
            parent: parent.into(),
            props: PropsUpdate::default(),
        }];
        let parts = ["panel", "start", "tray", "speaker", "helper"];
        commands.extend(parts.map(|part| image(output, part)));
        commands.extend((0..DESKTOPS).map(|d| image(output, &format!("pager-{d}"))));
        commands.extend((bar.tasks.iter()).map(|t| image(output, &task_part(&t.surface))));
        let offset = if bar.hidden { slid() } else { 0.0 };
        let strip = Self {
            bar,
            offset,
            shown: HashMap::new(),
        };
        (strip, commands)
    }

    /// The taskbar as it was said last.
    #[must_use]
    pub const fn bar(&self) -> &Bar {
        &self.bar
    }

    /// The taskbar as it is said now: new task buttons for new windows, none
    /// for closed ones, and every part in its look and place.
    pub fn follow(&mut self, theme: &mut Theme, bar: &Bar, look: Look<'_>) -> Vec<Command> {
        let old = std::mem::replace(&mut self.bar, bar.clone());
        let has = |list: &[Task], surface: &str| list.iter().any(|t| t.surface == surface);
        let mut commands = Vec::new();
        for gone in old.tasks.iter().filter(|t| !has(&bar.tasks, &t.surface)) {
            let id = id(&bar.output, &task_part(&gone.surface));
            self.shown.remove(&id);
            commands.push(Command::Remove { id, to: None });
        }
        let new = bar.tasks.iter().filter(|t| !has(&old.tasks, &t.surface));
        commands.extend(new.map(|t| image(&bar.output, &task_part(&t.surface))));
        commands.extend(self.draw(theme, look));
        commands
    }

    /// Every part whose look or place changed.
    pub fn draw(&mut self, theme: &mut Theme, look: Look<'_>) -> Vec<Command> {
        let mut updates = vec![
            self.place(),
            self.background(theme),
            self.start(theme, look),
        ];
        updates.extend(self.tray(theme, look));
        updates.extend(self.pager(theme, look.hover));
        let tasks = self.bar.tasks.iter().enumerate();
        updates.extend(tasks.map(|(i, task)| self.task(theme, i, task, look.hover)));
        updates.retain(|update| {
            let Command::Update { id, .. } = update else {
                return true;
            };
            let new = self.shown.get(id) != Some(update);
            if new {
                self.shown.insert(id.clone(), update.clone());
            }
            new
        });
        updates
    }

    /// Forgets what shows, so that [`Self::draw`] shows everything again, as
    /// at another scale.
    pub fn forget(&mut self) {
        self.shown.clear();
    }

    fn target(&self) -> f64 {
        if self.bar.hidden { slid() } else { 0.0 }
    }

    /// Whether the taskbar slides.
    #[must_use]
    pub fn sliding(&self) -> bool {
        (self.offset - self.target()).abs() > f64::EPSILON
    }

    /// The next step of the slide after `dt` seconds.
    pub fn slide(&mut self, dt: f64) -> Option<Command> {
        if !self.sliding() {
            return None;
        }
        let step = f64::from(HEIGHT) * dt / SLIDE_TIME;
        self.offset = if self.offset < self.target() {
            (self.offset + step).min(self.target())
        } else {
            (self.offset - step).max(self.target())
        };
        let place = self.place();
        self.shown.insert(group(&self.bar.output), place.clone());
        Some(place)
    }

    /// The group at the bottom of the work area.
    fn place(&self) -> Command {
        let [x, y] = self.bar.origin().map(f64::from);
        update(
            group(&self.bar.output),
            PropsUpdate {
                visible: Some(!self.bar.covered),
                ..PropsUpdate::at([x, y + self.offset])
            },
        )
    }

    /// The background over the width of the output, XP's rows of blue.
    fn background(&self, theme: &mut Theme) -> Command {
        let picture = Picture::new(32, HEIGHT).svg(rows(32, 0));
        self.part(
            "panel",
            PropsUpdate {
                image: Some(theme.render_flat(&picture)),
                size: Some([f64::from(self.bar.area[2]), f64::from(HEIGHT)]),
                slice: Some([0.0; 4]),
                ..PropsUpdate::default()
            },
        )
    }

    /// The start button: down while its menu is open, lit under the
    /// pointer.
    fn start(&self, theme: &mut Theme, look: Look<'_>) -> Command {
        let state = if look.open == Some(self.bar.output.as_str()) {
            "pressed"
        } else if look.hover == Some(id(&self.bar.output, "start").as_str()) {
            "hover"
        } else {
            "normal"
        };
        let picture = start_button(theme, state);
        self.part(
            "start",
            PropsUpdate {
                image: Some(theme.render(&picture)),
                ..PropsUpdate::default()
            },
        )
    }

    /// The buttons of the desktops, the current one down, and one maybe
    /// under the pointer.
    fn pager(&self, theme: &mut Theme, hover: Option<&str>) -> Vec<Command> {
        let current = self.bar.desktop;
        let hovered = match hover.and_then(Part::of) {
            Some(Part::Pager(desktop)) => Some(desktop),
            _ => None,
        };
        (0..DESKTOPS)
            .zip(1..)
            .map(|(desktop, number)| {
                let picture = pager_button(number, desktop == current, hovered == Some(desktop));
                let left = self.bar.pager_rect(desktop)[0] - self.bar.area[0];
                self.part(
                    &format!("pager-{desktop}"),
                    PropsUpdate {
                        image: Some(theme.render(&picture)),
                        visible: Some(self.bar.pager),
                        ..PropsUpdate::at([left, PAGER_TOP])
                    },
                )
            })
            .collect()
    }

    /// The notification area with the speaker and the clock, at the right
    /// edge.
    fn tray(&self, theme: &mut Theme, look: Look<'_>) -> [Command; 3] {
        let settings = self.bar.settings;
        let width = self.bar.tray_width();
        let clock = settings.clock.then_some(look.clock);
        let speaker = settings.speaker.then_some(look.icons.speaker);
        let picture = tray(theme, width, clock, (speaker, look.icons.mic_off));
        let blank = Picture::new(SPEAKER, HEIGHT);
        let helper = Picture::new(HELPER, HEIGHT);
        let left = self.bar.area[2] - width;
        let text = clock.unwrap_or_default().to_owned();
        [
            self.part(
                "tray",
                PropsUpdate {
                    image: Some(theme.render(&picture)),
                    meta: Some(text_meta(text)),
                    ..PropsUpdate::at([left, 0])
                },
            ),
            self.part(
                "speaker",
                PropsUpdate {
                    image: Some(theme.render(&blank)),
                    visible: Some(settings.speaker),
                    ..PropsUpdate::at([left + HELPER, 0])
                },
            ),
            self.part(
                "helper",
                PropsUpdate {
                    image: Some(theme.render(&helper)),
                    ..PropsUpdate::at([left, 0])
                },
            ),
        ]
    }

    fn task(&self, theme: &mut Theme, index: usize, task: &Task, hover: Option<&str>) -> Command {
        let hovered = matches!(hover.and_then(Part::of), Some(Part::Task(s)) if s == task.surface);
        let [x, _, w, _] = self.bar.task_rect(index);
        let picture = task_picture(w, task, hovered);
        self.part(
            &task_part(&task.surface),
            PropsUpdate {
                image: Some(theme.render(&picture)),
                ..PropsUpdate::at([x, TASK_TOP])
            },
        )
    }

    fn part(&self, part: &str, props: PropsUpdate) -> Command {
        update(id(&self.bar.output, part), props)
    }

    /// Removes the taskbar.
    #[must_use]
    pub fn remove(&self) -> Command {
        Command::Remove {
            id: group(&self.bar.output),
            to: None,
        }
    }
}

/// How far down a taskbar that is away lies.
fn slid() -> f64 {
    f64::from(HEIGHT - HIDDEN_STRIP)
}

fn group(output: &str) -> String {
    id(output, "bar")
}

/// The id of a part of the taskbar of an output, as [`Part::of`] reads it.
fn id(output: &str, part: &str) -> String {
    format!("xp-{part}-{output}")
}

fn task_part(surface: &str) -> String {
    format!("task-{surface}")
}

fn image(output: &str, part: &str) -> Command {
    Command::Create {
        id: id(output, part),
        kind: NodeKind::Image,
        parent: group(output),
        props: PropsUpdate::default(),
    }
}

/// The button of a desktop with its number.
fn pager_button(number: usize, current: bool, hovered: bool) -> Picture {
    let (fill, edge) = pager_colors(current, hovered);
    let label = Text::new(
        &number.to_string(),
        Font::UiBold,
        WHITE,
        [0, 0, PAGER_BUTTON, PAGER_BUTTON],
    )
    .centered();
    let size = f64::from(PAGER_BUTTON) - 1.0;
    let light = if current {
        String::new()
    } else {
        format!(
            r#"<path d="M3.5 1.5H{}" stroke="{PAGER_LIGHT}" stroke-opacity="0.7"/>"#,
            size - 2.5
        )
    };
    Picture::new(PAGER_BUTTON, PAGER_BUTTON)
        .svg(format!(
            r#"<rect x="0.5" y="0.5" width="{size}" height="{size}" rx="3" fill="{fill}" stroke="{edge}"/>{light}"#
        ))
        .text(label)
}

/// The notification area of a width, with the helper and the speaker at the
/// left and the clock at the right: 12 pixels at both ends, 8 between the
/// icons and the clock.
fn tray(
    theme: &Theme,
    width: i32,
    clock: Option<&str>,
    (speaker, mic_off): (Option<Speaker>, bool),
) -> Picture {
    let mut picture = Picture::new(width, HEIGHT)
        .element(sheets::WINXP, "tray-left", [0, 0, 2, HEIGHT])
        .element(sheets::WINXP, "tray-center", [2, 0, width - 2, HEIGHT]);
    let speaker = match speaker {
        Some(Speaker::On(percent)) => format!("{SPEAKER_SHAPE}{}", level_bar(percent)),
        Some(Speaker::Off) => format!("{SPEAKER_SHAPE}{NO_BADGE}"),
        None => String::new(),
    };
    let helper = if mic_off {
        format!("{HELPER_SHAPE}{NO_SIGN}")
    } else {
        HELPER_SHAPE.to_owned()
    };
    let top = (HEIGHT - TRAY_ICON) / 2;
    let speaker_left = HELPER + (SPEAKER - TRAY_ICON) / 2;
    picture = picture.svg(format!(
        r#"<g transform="translate({TRAY_PAD} {top})">{helper}</g><g transform="translate({speaker_left} {top})">{speaker}</g>"#
    ));
    if let Some(clock) = clock {
        let ink = theme.text_pixels(clock, Font::Ui);
        let left = width - TRAY_PAD - ink + CLOCK_BEARING;
        picture = picture.text(Text::new(
            clock,
            Font::Ui,
            WHITE,
            [left, 0, ink + 2, HEIGHT],
        ));
    }
    picture
}

/// The glyph of a task button whose app has no icon of the theme: a page
/// in the icon slot, so that no button leaves the slot empty.
fn task_fallback(x: i32, y: i32) -> String {
    format!(
        r##"<rect x="{rx}.5" y="{ry}.5" width="9" height="12" fill="#ffffff" stroke="#7F9DB9"/><path d="M{lx} {y1} h6 M{lx} {y2} h6 M{lx} {y3} h4" stroke="#7F9DB9"/>"##,
        rx = x + 3,
        ry = y + 1,
        lx = x + 5,
        y1 = y + 4,
        y2 = y + 7,
        y3 = y + 10,
    )
}

/// The picture of a task button of a width: the frame of its look, the
/// icon and the title on one centre line. It goes on without a pixel to the
/// edge of the screen, so that the button takes a click on the last row.
fn task_picture(w: i32, task: &Task, hovered: bool) -> Picture {
    let prefix = match (task.active && !task.minimized, task.minimized, hovered) {
        (false, _, false) if task.wants => "attention",
        (true, _, true) => "focus-hover",
        (true, _, false) => "focus",
        (false, _, true) => "hover",
        (false, true, false) => "minimized",
        (false, false, false) => "normal",
    };
    let shift = i32::from(task.active && !task.minimized);
    let mut picture =
        Picture::new(w, HEIGHT - TASK_TOP).frame(sheets::TASKS, prefix, [0, 0, w, TASK_HEIGHT]);
    let left = 25;
    match &task.icon {
        Some(icon) => {
            picture = picture.file(icon, [5 + shift, (TASK_HEIGHT - 16) / 2 + shift, 16, 16]);
        }
        None => {
            picture = picture.svg(task_fallback(5 + shift, (TASK_HEIGHT - 16) / 2 + shift));
        }
    }
    picture.text(Text::new(
        &task.title,
        Font::Ui,
        WHITE,
        [left + shift, shift, w - left - 6, TASK_HEIGHT],
    ))
}

/// The start button in a look: `normal`, `hover` or `pressed`.
fn start_button(theme: &Theme, look: &str) -> Picture {
    let shift = i32::from(look == "pressed");
    Picture::new(START_WIDTH, HEIGHT)
        .element(
            sheets::WINXP,
            &format!("startbutton-{look}"),
            [0, 0, START_WIDTH, HEIGHT],
        )
        .file(&start_mark(theme), [9, 5 + shift, 20, 20])
        .text(
            Text::new("start", Font::Start, WHITE, [33, shift, 64, HEIGHT]).shadow([0, 20, 0, 180]),
        )
}

/// The previews of Taskbar and Start Menu Properties, as on XP: a piece
/// of a `desktop` with the taskbar over its end, drawn from the same parts.
/// `windows` lists the titles of task buttons, the first one active; the
/// taskbar shows only its strip when `hidden`, and a window covers part
/// of it when it is not `on_top`.
///
/// A window with XP's blue frame over the taskbar.
pub fn preview(
    theme: &Theme,
    desktop: Picture,
    windows: &[&str],
    [hidden, on_top]: [bool; 2],
    clock: Option<&str>,
) -> Picture {
    let [w, h] = desktop.size;
    let bar_y = if hidden { h - HIDDEN_STRIP } else { h - HEIGHT };
    let mut picture = desktop.svg(rows(w, bar_y));
    if hidden {
        return picture;
    }
    match clock {
        None => {
            picture = picture.layers_of(start_button(theme, "normal"), [0, bar_y]);
            let mut x = TASKS_LEFT;
            for (i, title) in windows.iter().enumerate() {
                let look = if i == 0 { "focus" } else { "normal" };
                let label = Text::new(
                    title,
                    Font::Ui,
                    WHITE,
                    [x + 8, bar_y + TASK_TOP, PREVIEW_TASK - 14, TASK_HEIGHT],
                );
                picture = picture
                    .frame(
                        sheets::TASKS,
                        look,
                        [x, bar_y + TASK_TOP, PREVIEW_TASK, TASK_HEIGHT],
                    )
                    .text(label);
                x += PREVIEW_TASK + TASK_GAP;
            }
        }
        Some(clock) => {
            let width = tray_width(!clock.is_empty(), true);
            let clock = (!clock.is_empty()).then_some(clock);
            let tray = tray(theme, width, clock, (Some(Speaker::On(40)), false));
            picture = picture.layers_of(tray, [w - width, bar_y]);
        }
    }
    if !on_top {
        let x = w * 2 / 5;
        picture = picture.svg(format!(
            r##"<rect x="{x}.5" y="2.5" width="{}" height="{}" fill="#fff" stroke="#0831D9" stroke-width="5"/>"##,
            w / 2,
            h - 4
        ));
    }
    picture
}

/// The mark of the start button: the imported mark when the assets folder
/// has one, else the own mark of chora, one color.
fn start_mark(theme: &Theme) -> PathBuf {
    chora_kit::xdg::xp_assets()
        .map(|d| d.join("start-mark.png"))
        .filter(|p| p.is_file())
        .unwrap_or_else(|| theme.path("winxp/start-mark.svg"))
}

fn update(id: String, props: PropsUpdate) -> Command {
    Command::Update { id, props }
}

/// The rows of the taskbar at its height: the five light rows at the top
/// and the two dark ones at the bottom of Luna's 30, and the blue between
/// them stretched over the rest.
fn luna_rows() -> Vec<&'static str> {
    let (top, bottom) = (5, 2);
    let middle = LUNA_ROWS.len() - top - bottom;
    let room = usize::try_from(HEIGHT).unwrap_or(0) - top - bottom;
    (0..usize::try_from(HEIGHT).unwrap_or(0))
        .map(|y| match y {
            y if y < top => LUNA_ROWS[y],
            y if y >= top + room => LUNA_ROWS[LUNA_ROWS.len() - (top + room + bottom - y)],
            y => LUNA_ROWS[top + (y - top) * middle / room],
        })
        .collect()
}

/// XP's rows of the taskbar as SVG, `width` wide from `top` down.
fn rows(width: i32, top: i32) -> String {
    luna_rows()
        .into_iter()
        .zip(top..)
        .fold(String::new(), |mut out, (color, y)| {
            let _ = write!(
                out,
                r##"<rect y="{y}" width="{width}" height="1" fill="#{color}"/>"##
            );
            out
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_task_button_without_an_icon_draws_the_fallback_glyph() {
        use crate::theme::Layer;
        let picture = task_picture(200, &task(1), false);
        assert!(
            picture.layers.iter().any(|l| matches!(l, Layer::Svg(_))),
            "a button without an icon leaves the slot empty"
        );
    }

    fn task(n: usize) -> Task {
        Task {
            surface: format!("s{n}"),
            title: "foot".into(),
            icon: None,
            active: false,
            minimized: false,
            wants: false,
        }
    }

    fn bar(tasks: usize) -> Bar {
        Bar {
            output: "DP-1".into(),
            area: [0, 0, 1280, 800],
            is_virtual: false,
            settings: SHOWN,
            pager: true,
            desktop: 0,
            tasks: (0..tasks).map(task).collect(),
            hidden: false,
            covered: false,
        }
    }

    /// The lowest rows of the taskbar take a click for the button above
    /// them, and they show the taskbar as before.
    #[test]
    fn a_task_button_reaches_the_edge_of_the_screen() {
        let picture = task_picture(160, &task(1), false);
        assert_eq!(TASK_TOP + picture.size[1], HEIGHT);
        let drawn = |layer: &chora_draw::theme::Layer| match layer {
            chora_draw::theme::Layer::Frame { rect, .. } => rect[3],
            _ => 0,
        };
        assert_eq!(picture.layers.iter().map(drawn).max(), Some(TASK_HEIGHT));
    }

    #[test]
    fn the_icon_and_the_title_of_a_task_button_share_a_centre_line() {
        for (active, minimized) in [(false, false), (true, false), (false, true)] {
            let task = Task {
                icon: Some("/i/terminal.png".into()),
                active,
                minimized,
                ..task(1)
            };
            let picture = task_picture(180, &task, false);
            let mut centres = Vec::new();
            for layer in &picture.layers {
                match layer {
                    chora_draw::theme::Layer::File { rect, .. } => {
                        centres.push(rect[1] * 2 + rect[3]);
                        assert!(
                            sheets::tests::ICON_SIZES.contains(&rect[2]),
                            "icon slot {rect:?}"
                        );
                    }
                    chora_draw::theme::Layer::Text(text) => {
                        centres.push(text.rect[1] * 2 + text.rect[3]);
                    }
                    _ => {}
                }
            }
            assert_eq!(centres.len(), 2);
            assert_eq!(
                centres[0], centres[1],
                "active {active} minimized {minimized}"
            );
        }
    }

    #[test]
    fn the_start_button_draws_no_flag() {
        let (theme, cache) = sheets::tests::theme("start");
        for look in ["normal", "hover", "pressed"] {
            let picture = start_button(&theme, look);
            for layer in &picture.layers {
                if let chora_draw::theme::Layer::File { path, .. } = layer {
                    let path = path.to_string_lossy().to_lowercase();
                    assert!(!path.contains("flag"), "{look}: {path}");
                }
            }
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn no_flag_asset_ships_with_the_xp_flavor() {
        let root = sheets::tests::theme_dir().join("..");
        let mut dirs = vec![root];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).unwrap().flatten() {
                let path = entry.path();
                let name = entry.file_name().to_string_lossy().to_lowercase();
                assert!(!name.contains("flag"), "{}", path.display());
                if path.is_dir() {
                    dirs.push(path);
                }
            }
        }
    }

    #[test]
    fn the_sources_of_the_plugin_name_no_flag_asset() {
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        for entry in std::fs::read_dir(src).unwrap().flatten() {
            let Ok(text) = std::fs::read_to_string(entry.path()) else {
                continue;
            };
            for pattern in ["start-", "start_"] {
                let pattern = format!("{pattern}{}", "flag");
                let hits = text
                    .lines()
                    .filter(|l| !l.trim_start().starts_with("//") && l.contains(&pattern));
                assert_eq!(
                    hits.count(),
                    0,
                    "{} names {pattern}",
                    entry.path().display()
                );
            }
        }
    }

    #[test]
    fn node_ids_name_their_part() {
        assert_eq!(Part::of("xp-start-DP-1"), Some(Part::Start("DP-1".into())));
        assert_eq!(Part::of("xp-task-s4-DP-1"), Some(Part::Task("s4".into())));
        assert_eq!(Part::of("xp-tray-DP-1"), None);
        assert_eq!(Part::of("xp-pager-2-DP-1"), Some(Part::Pager(2)));
    }

    #[test]
    fn task_buttons_share_the_room() {
        assert_eq!(bar(2).task_rect(1), [105 + 162, 3, 160, 24]);
        let crowded = bar(40);
        let [x, _, w, _] = crowded.task_rect(39);
        assert!(
            x + w <= 1280 - TRAY_WIDTH - PAGER_WIDTH || w == 24,
            "{x} {w}"
        );
        assert_eq!(bar(1).task_target("s0"), Some([105.0, 773.0, 160.0, 24.0]));
    }

    /// It slides down until its strip of 2 pixels shows, in 0.15 s, and
    /// back.
    #[test]
    fn a_taskbar_that_hides_itself_leaves_the_work_area_to_the_windows() {
        let mut bar = bar(0);
        assert_eq!((bar.edge(), bar.reserve()), (HEIGHT, HEIGHT));
        bar.settings.auto_hide = true;
        bar.hidden = true;
        assert_eq!((bar.edge(), bar.reserve()), (HIDDEN_STRIP, HIDDEN_STRIP));
        bar.is_virtual = true;
        assert_eq!(bar.reserve(), 0, "a face of a cube");
        bar.hidden = false;
        let (mut strip, _) = Strip::create(bar, "root");
        assert!(!strip.sliding());
        strip.bar.hidden = true;
        strip.slide(0.1);
        assert!(strip.sliding());
        strip.slide(0.1);
        assert!(!strip.sliding());
        assert!((strip.offset - 28.0).abs() < 1e-9);
        strip.bar.hidden = false;
        strip.slide(0.2);
        assert!(strip.offset.abs() < 1e-9);
    }

    /// A taskbar shows again only what changed, and a window that opens or
    /// closes brings and takes its button.
    #[test]
    fn a_taskbar_repeats_nothing() {
        let (mut theme, cache) = crate::sheets::tests::theme("taskbar-follow");
        let look = Look {
            clock: "6:46 AM",
            icons: Icons {
                speaker: Speaker::On(40),
                mic_off: false,
            },
            hover: None,
            open: None,
        };
        let (mut strip, _) = Strip::create(bar(1), "root");
        assert_ne!(strip.draw(&mut theme, look), []);
        assert_eq!(strip.follow(&mut theme, &bar(1), look), []);
        let ids = |commands: Vec<Command>| -> Vec<String> {
            let id = |command: Command| match command {
                Command::Create { id, .. } => format!("+{id}"),
                Command::Remove { id, .. } => format!("-{id}"),
                Command::Update { id, .. } => id,
                other => format!("{other:?}"),
            };
            commands.into_iter().map(id).collect()
        };
        let grown = ids(strip.follow(&mut theme, &bar(2), look));
        assert_eq!(grown, ["+xp-task-s1-DP-1", "xp-task-s1-DP-1"]);
        let shrunk = ids(strip.follow(&mut theme, &bar(1), look));
        assert_eq!(shrunk, ["-xp-task-s1-DP-1"]);
        let hover = Some("xp-start-DP-1");
        let lit = ids(strip.draw(&mut theme, Look { hover, ..look }));
        assert_eq!(lit, ["xp-start-DP-1"]);
        let open = Some("DP-1");
        let down = ids(strip.draw(&mut theme, Look { open, ..look }));
        assert_eq!(down, ["xp-start-DP-1"]);
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The settings of XP: every part shows.
    const SHOWN: Settings = Settings {
        locked: true,
        auto_hide: false,
        on_top: true,
        pager: true,
        clock: true,
        speaker: true,
    };

    fn icons(speaker: Speaker, mic_off: bool) -> (Option<Speaker>, bool) {
        (Some(speaker), mic_off)
    }

    fn texts(picture: &Picture) -> Vec<String> {
        picture
            .layers
            .iter()
            .filter_map(|l| match l {
                chora_draw::theme::Layer::Text(t) => Some(t.line.clone()),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_tray_has_an_icon_for_the_speaker_and_a_clock() {
        let (theme, cache) = crate::sheets::tests::theme("tray-texts");
        let width = tray_width(true, true);
        assert_eq!(
            texts(&tray(
                &theme,
                width,
                Some("6:46 AM"),
                icons(Speaker::On(40), false)
            )),
            ["6:46 AM"]
        );
        assert_eq!(
            texts(&tray(
                &theme,
                tray_width(false, true),
                None,
                icons(Speaker::Off, false)
            ))
            .len(),
            0
        );
        let _ = std::fs::remove_dir_all(cache);
    }

    fn light(c: [u8; 3]) -> bool {
        c.iter().all(|v| *v > 120)
    }

    fn red(c: [u8; 3]) -> bool {
        c[0] > 140 && c[1] < 120 && c[2] < 120
    }

    fn tray_runs(
        clock: &str,
        icons: (Option<Speaker>, bool),
        step: i32,
    ) -> (Vec<crate::sheets::tests::Ink>, i32) {
        let (mut theme, cache) = crate::sheets::tests::theme(&format!("tray-ink-{step}"));
        theme.set_scale(f64::from(step));
        let width = tray_width(true, true);
        let picture = tray(&theme, width, Some(clock), icons);
        let image = crate::sheets::tests::draw(&mut theme, &picture);
        let found = crate::sheets::tests::runs(&image, 7 * step, |c| light(c) || red(c));
        let _ = std::fs::remove_dir_all(cache);
        (
            found
                .into_iter()
                .map(|r| crate::sheets::tests::Ink {
                    left: r.left / step,
                    top: r.top / step,
                    right: (r.right + step - 1) / step,
                    bottom: (r.bottom + step - 1) / step,
                    count: r.count / (step * step),
                })
                .collect(),
            width,
        )
    }

    fn check_tray_grid(clock: &str, step: i32) {
        let (runs, width) = tray_runs(clock, icons(Speaker::On(40), false), step);
        assert_eq!(runs.len(), 3, "{runs:?} at scale {step}");
        let [helper, speaker, text] = [runs[0], runs[1], runs[2]];
        for icon in [helper, speaker] {
            assert!(icon.width() <= 16 && icon.height() <= 16, "{icon:?}");
            assert!(
                (icon.top + icon.bottom - HEIGHT).abs() <= 1,
                "{icon:?} is not on the middle of the bar"
            );
        }
        assert!(
            (helper.left + helper.right - 2 * TRAY_PAD - 16).abs() <= 1,
            "{helper:?}"
        );
        assert!(
            ((speaker.left + speaker.right) - (helper.left + helper.right) - 48).abs() <= 2,
            "{helper:?} {speaker:?}"
        );
        assert!(text.left - speaker.right >= 8, "{speaker:?} {text:?}");
        assert!(
            (width - TRAY_PAD - text.right).abs() <= 1,
            "the clock ends {} px from the edge at scale {step}",
            width - text.right
        );
    }

    #[test]
    fn the_tray_icons_sit_on_a_grid_of_16_with_12_pixels_at_the_ends_and_8_between() {
        for step in [1, 2] {
            for clock in ["3:26 AM", "12:59 PM"] {
                check_tray_grid(clock, step);
            }
        }
    }

    #[test]
    fn the_speaker_has_ink_and_the_no_sign_is_the_palette_red() {
        let (runs, _) = tray_runs("3:26 AM", icons(Speaker::On(40), false), 1);
        let speaker = runs[1];
        assert!(
            speaker.count * 10 >= speaker.width() * speaker.height() * 3,
            "{speaker:?} is a stub"
        );
        assert!(speaker.width() >= 12, "{speaker:?}");
        let (runs, _) = tray_runs("3:26 AM", icons(Speaker::Off, true), 1);
        for (icon, middle, slack) in [(runs[0], TRAY_PAD + 8, 1), (runs[1], HELPER + 12, 3)] {
            assert!((14..=16).contains(&icon.width()), "{icon:?}");
            assert!((12..=16).contains(&icon.height()), "{icon:?}");
            assert!(
                (icon.left + icon.right - 2 * middle).abs() <= slack,
                "{icon:?}"
            );
            assert!((icon.top + icon.bottom - HEIGHT).abs() <= slack, "{icon:?}");
        }
        let (mut theme, cache) = crate::sheets::tests::theme("tray-red");
        let picture = tray(
            &theme,
            tray_width(true, true),
            None,
            icons(Speaker::Off, false),
        );
        let image = crate::sheets::tests::draw(&mut theme, &picture);
        let reds: Vec<[u8; 3]> = (0..i32::try_from(image.width()).expect("w"))
            .flat_map(|x| (0..HEIGHT).map(move |y| [x, y]))
            .map(|[x, y]| crate::sheets::tests::rgb(&image, x, y))
            .filter(|c| red(*c))
            .collect();
        let purest = reds.iter().min_by_key(|c| c[1]).expect("a red");
        let palette = [0xD8, 0x32, 0x1F];
        assert!(
            purest.iter().zip(palette).all(|(a, b)| a.abs_diff(b) <= 12),
            "the red of the no-sign is {purest:?}, not #D8321F"
        );
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_speaker_shows_the_level_in_ink_at_1x() {
        let ink = |percent| {
            let (mut theme, cache) = crate::sheets::tests::theme("tray-level");
            let picture = tray(
                &theme,
                tray_width(true, true),
                None,
                icons(Speaker::On(percent), false),
            );
            let image = crate::sheets::tests::draw(&mut theme, &picture);
            let left = HELPER + (SPEAKER - TRAY_ICON) / 2 + 9;
            let top = (HEIGHT - TRAY_ICON) / 2;
            let count = (left..left + 7)
                .flat_map(|x| (top..top + TRAY_ICON).map(move |y| [x, y]))
                .filter(|[x, y]| light(crate::sheets::tests::rgb(&image, *x, *y)))
                .count();
            let _ = std::fs::remove_dir_all(cache);
            count
        };
        let levels = [ink(0), ink(25), ink(50), ink(75), ink(100)];
        assert!(
            levels.windows(2).all(|pair| pair[0] < pair[1]),
            "the ink right of the cone does not grow with the level: {levels:?}"
        );
    }

    #[test]
    fn a_muted_speaker_keeps_its_cone_and_wears_the_no_sign_as_a_badge() {
        let (mut theme, cache) = crate::sheets::tests::theme("tray-cone");
        let mut cone = |speaker| {
            let picture = tray(&theme, tray_width(true, true), None, icons(speaker, false));
            let image = crate::sheets::tests::draw(&mut theme, &picture);
            let left = HELPER + (SPEAKER - TRAY_ICON) / 2;
            let top = (HEIGHT - TRAY_ICON) / 2;
            (left..left + 9)
                .flat_map(|x| (top..top + TRAY_ICON).map(move |y| [x, y]))
                .filter(|[x, y]| {
                    let [r, g, b] = crate::sheets::tests::rgb(&image, *x, *y);
                    r > 235 && g > 235 && b > 235
                })
                .count()
        };
        let (on, off) = (cone(Speaker::On(40)), cone(Speaker::Off));
        let _ = std::fs::remove_dir_all(cache);
        assert!(on >= 40, "the cone has {on} white pixels");
        assert!(
            off * 10 >= on * 8,
            "the no-sign cuts the cone: {off} of {on}"
        );
    }

    #[test]
    fn the_tray_has_the_same_width_muted_or_not() {
        let (theme, cache) = crate::sheets::tests::theme("tray-width");
        let width = tray_width(true, true);
        let on = tray(
            &theme,
            width,
            Some("6:46 AM"),
            icons(Speaker::On(40), false),
        );
        let off = tray(&theme, width, Some("6:46 AM"), icons(Speaker::Off, true));
        let _ = std::fs::remove_dir_all(cache);
        assert_eq!(on.size, off.size);
        let bar = bar(0);
        let [x, y, w, h] = bar.speaker_rect().expect("a speaker");
        assert_eq!([y, h, w], [800 - HEIGHT, HEIGHT, SPEAKER]);
        assert_eq!(x + w, bar.clock_rect().expect("a clock")[0]);
        assert!(w >= 24, "a click target of 24 px");
    }

    #[test]
    fn the_helper_stands_left_of_the_speaker_in_the_tray_with_12_px_of_room() {
        let bar = bar(0);
        let [hx, hy, hw, hh] = bar.helper_rect();
        let [sx, sy, sw, sh] = bar.speaker_rect().expect("a speaker");
        assert_eq!([hy, hh, hw], [800 - HEIGHT, HEIGHT, HELPER]);
        assert_eq!(hx + hw, sx);
        assert_eq!([sy, sh, sw], [hy, hh, SPEAKER]);
        assert!(hw >= 24, "a click target of 24 px");
        assert_eq!(hx, 1280 - bar.tray_width());
        assert_eq!(
            Part::of("xp-helper-DP-1"),
            Some(Part::Helper("DP-1".into()))
        );
    }

    #[test]
    fn the_helper_shows_the_red_no_sign_while_the_microphone_is_off_at_the_same_width() {
        let (theme, cache) = crate::sheets::tests::theme("tray-mic");
        let width = tray_width(true, true);
        let on = tray(
            &theme,
            width,
            Some("6:46 AM"),
            icons(Speaker::On(40), false),
        );
        let off = tray(&theme, width, Some("6:46 AM"), icons(Speaker::On(40), true));
        let _ = std::fs::remove_dir_all(cache);
        assert_eq!(on.size, off.size);
        assert_ne!(on, off);
    }

    #[test]
    fn the_desktop_buttons_are_22_by_22_two_apart() {
        let bar = bar(0);
        let rects: Vec<Rect> = (0..DESKTOPS).map(|d| bar.pager_rect(d)).collect();
        for [_, y, w, h] in &rects {
            assert_eq!([*w, *h], [22, 22]);
            assert_eq!(*y, 800 - HEIGHT + 4);
        }
        for pair in rects.windows(2) {
            assert_eq!(pair[0][0] + 22 + 2, pair[1][0]);
        }
        assert!(rects[DESKTOPS - 1][0] + 22 <= 1280 - bar.tray_width());
    }

    /// The WCAG 2 contrast of two `#RRGGBB` colors.
    fn ratio(a: &str, b: &str) -> f64 {
        let channels = |hex: &str| {
            std::array::from_fn(|i| {
                f64::from(u8::from_str_radix(&hex[1 + 2 * i..3 + 2 * i], 16).unwrap()) / 255.0
            })
        };
        chora_kit::wcag::contrast(channels(a), channels(b))
    }

    #[test]
    fn the_current_desktop_button_differs_from_the_others_by_3_to_1_rv9j_1() {
        for hovered in [false, true] {
            let current = pager_colors(true, false).0;
            let other = pager_colors(false, hovered).0;
            assert!(
                ratio(current, other) >= 3.0,
                "current {current} on {other} (hovered {hovered}): {:.2}:1",
                ratio(current, other)
            );
        }
    }

    /// The tray of Luna is #0D8DEA (13, 141, 234) at its middle row; a button
    /// is that hue darkened for the white digit, not a blue square of its own.
    #[test]
    fn the_desktop_buttons_keep_the_tray_tone_and_a_readable_digit_xp_19() {
        for hovered in [false, true] {
            let fill = pager_colors(false, hovered).0;
            assert!(
                ratio(fill, "#FFFFFF") >= 4.5,
                "{fill} under the white digit"
            );
            let [r, g, b] = [1, 3, 5].map(|i| i32::from_str_radix(&fill[i..i + 2], 16).unwrap());
            assert!(b > g && g > r + 60, "{fill} is not of the tray hue");
        }
        assert!(ratio(pager_colors(true, false).0, "#FFFFFF") >= 4.5);
    }

    #[test]
    fn a_minimized_window_never_has_the_pressed_look_of_the_active_one() {
        let (mut theme, cache) = crate::sheets::tests::theme("taskbar-minimized");
        let (strip, _) = Strip::create(bar(1), "root");
        let task = |active, minimized| Task {
            active,
            minimized,
            ..task(0)
        };
        let mut image = |t: Task| match strip.task(&mut theme, 0, &t, None) {
            Command::Update { props, .. } => props.image,
            other => panic!("{other:?}"),
        };
        assert_eq!(image(task(true, true)), image(task(false, true)));
        assert_ne!(image(task(true, false)), image(task(false, false)));
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The orange button of Windows XP, also while the window is minimized,
    /// and not on the window that the person is in.
    #[test]
    fn the_button_of_a_window_that_asks_for_the_person_is_lit() {
        let frame = |active, minimized| {
            let task = Task {
                active,
                minimized,
                wants: true,
                ..task(0)
            };
            format!("{:?}", task_picture(160, &task, false).layers[0])
        };
        assert!(frame(false, false).contains("attention"));
        assert!(frame(false, true).contains("attention"));
        assert!(!frame(true, false).contains("attention"));
    }

    #[test]
    fn the_taskbar_is_30_high_with_24_high_task_buttons_160_wide_and_2_apart() {
        assert_eq!(HEIGHT, 30);
        let bar = bar(2);
        let [x0, y0, w0, h0] = bar.task_rect(0);
        let [x1, ..] = bar.task_rect(1);
        assert_eq!([y0, w0, h0], [3, 160, 24]);
        assert_eq!(x1, x0 + w0 + 2);
        assert_eq!(luna_rows().len(), 30);
        assert_eq!(luna_rows()[0], LUNA_ROWS[0]);
        assert_eq!(luna_rows()[29], LUNA_ROWS[29]);
        assert_eq!(luna_rows()[28], LUNA_ROWS[28]);
    }

    #[test]
    fn no_buttons_of_desktops_when_the_setting_is_off() {
        let mut bar = bar(12);
        let right = |bar: &Bar| {
            let [x, _, w, _] = bar.task_rect(11);
            x + w
        };
        assert!(right(&bar) <= 1280 - TRAY_WIDTH - PAGER_WIDTH);
        bar.pager = false;
        assert!(
            right(&bar) > 1280 - TRAY_WIDTH - PAGER_WIDTH,
            "the tasks use the room"
        );
    }

    #[test]
    fn without_the_clock_the_tray_shrinks() {
        let mut bar = bar(0);
        assert!(bar.clock_rect().is_some());
        bar.settings.clock = false;
        assert_eq!(bar.tray_width(), TRAY_EMPTY + SPEAKER + HELPER);
        assert_eq!(bar.clock_rect(), None);
    }
}
