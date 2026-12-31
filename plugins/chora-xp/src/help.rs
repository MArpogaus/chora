//! Help and Support: an ordinary window of the plugin with a blue task pane
//! of topics on the left and a white page on the right. The page
//! "Keyboard shortcuts" lists the live bindings of the plugin, grouped,
//! one key cap per chord.

#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_possible_wrap,
    reason = "rows and pixels of a small page"
)]

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::{
    config::{KeyAction, Look},
    dialog::{Click, Control, Dialog, Hit, Page, SCROLL, Stroke, bar_click, scroll_bar, thumb},
    text::{Font, Text},
    theme::{Picture, Rect, Theme},
    wm::fallback,
};
use chora_kit::{
    actions::{Step, System, Turn},
    give, keysheet, volume,
    words::Language,
};

/// The client area: the pane and the page.
pub const SIZE: [i32; 2] = [776, 600];
/// The title of the window, also on its task button and in Alt+Tab.
pub const TITLE: &str = "Help and Support";
const PANE: i32 = 220;
const LINK_ROW: i32 = 24;
const NAVY: [u8; 4] = [0, 60, 116, 255];
const LINK: [u8; 4] = [33, 93, 198, 255];
const INK: [u8; 4] = [0, 0, 0, 255];
const GREY: [u8; 4] = [77, 77, 77, 255];
const CAP_HEIGHT: i32 = 22;
const ROW: i32 = 32;
const TABLE_TOP: i32 = 100;
const GROUP_GAP: i32 = 8;
/// The width of the word between two chords of one binding.
const OR_WIDTH: i32 = 16;
const GROUP_ROW: i32 = 22;
const BOTTOM: i32 = 16;
const MIN_ROW: i32 = 22;
const PAGE_LEFT: i32 = PANE + 24;
const PAGE_WIDTH: i32 = SIZE[0] - PANE - 48;

/// The topics of the task pane, in order. The last is the page that
/// Super+F1 opens.
pub const TOPICS: [&str; 5] = [
    "Start a program",
    "Find a window",
    "Chat with a helper",
    "Change the volume",
    "Keyboard shortcuts",
];

/// The topic that Super+F1 opens.
pub const KEYBOARD: usize = 4;

/// The groups of the table of keys, in order.
pub const GROUPS: [&str; 4] = ["Start and find", "The helper", "Windows", "The computer"];

/// One line of the table: the chords that do one thing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The group.
    pub group: &'static str,
    /// The chords, in the words of the help.
    pub keys: Vec<String>,
    /// What they do.
    pub text: String,
}

/// A binding as the table names it: the two Super keys alone are one
/// `Super`.
fn plain(binding: &str) -> &str {
    if binding.ends_with("+Super_L") || binding.ends_with("+Super_R") {
        "Super"
    } else {
        binding
    }
}

/// The words of an action of xp; none for the action that has no row of
/// its own (the Alt+Shift+Tab that goes back shares the key of the row
/// that goes forward).
fn own_words(look: Look) -> Option<String> {
    Some(
        match look {
            Look::Start | Look::Tap => "Open or close the Start menu",
            Look::Desktop => "Show the desktop; press again for the windows",
            Look::Cube => "Drag to the next desktop with the pointer",
            Look::Switch(Step::Next) => "Switch between windows",
            Look::Switch(Step::Previous) | Look::Swallow => return None,
            Look::Files => "Open the file manager",
            Look::Carry(Turn::Left) => "Carry the window to the left",
            Look::Carry(Turn::Right) => "Carry the window to the right",
        }
        .to_owned(),
    )
}

/// The words of a turn key: a turn shows the desktop beside, as the
/// desktops of xp lie flat.
const fn desk_words(turn: Turn) -> &'static str {
    match turn {
        Turn::Left => "Show the previous desktop",
        Turn::Right => "Show the next desktop",
    }
}

/// The costume of a row: its group and its place in the group.
const fn place(action: &KeyAction) -> (&'static str, u8) {
    match action {
        KeyAction::Look(Look::Start | Look::Tap) => (GROUPS[0], 0),
        KeyAction::Look(Look::Desktop) => (GROUPS[0], 1),
        KeyAction::System(System::Launcher) => (GROUPS[0], 2),
        KeyAction::System(System::Keys) => (GROUPS[0], 3),
        KeyAction::System(System::Settings) => (GROUPS[0], 4),
        KeyAction::Look(Look::Switch(_)) => (GROUPS[0], 9),
        KeyAction::Look(Look::Files) => (GROUPS[0], 10),
        KeyAction::System(System::Run(_) | System::Terminal) => (GROUPS[0], 20),
        KeyAction::System(System::Chat) => (GROUPS[1], 11),
        KeyAction::Look(Look::Cube) => (GROUPS[2], 7),
        KeyAction::System(System::Close) => (GROUPS[2], 8),
        KeyAction::System(System::Cube(Turn::Left)) => (GROUPS[2], 15),
        KeyAction::System(System::Cube(Turn::Right)) => (GROUPS[2], 16),
        KeyAction::Look(Look::Carry(Turn::Left)) => (GROUPS[2], 17),
        KeyAction::Look(Look::Carry(Turn::Right)) => (GROUPS[2], 18),
        KeyAction::Look(Look::Swallow)
        | KeyAction::System(System::Give(_) | System::Drag | System::Desk(_)) => (GROUPS[2], 20),
        KeyAction::System(System::Lock) => (GROUPS[3], 4),
        KeyAction::System(System::Power) => (GROUPS[3], 5),
        KeyAction::System(System::Screenshot) => (GROUPS[3], 6),
        KeyAction::System(System::Volume(volume::Change::Up)) => (GROUPS[3], 12),
        KeyAction::System(System::Volume(volume::Change::Down)) => (GROUPS[3], 13),
        KeyAction::System(System::Volume(volume::Change::Mute)) => (GROUPS[3], 14),
        KeyAction::System(
            System::Screencast
            | System::Volume(volume::Change::Set(_))
            | System::Microphone
            | System::Brightness(_),
        ) => (GROUPS[3], 20),
    }
}

/// Whether the table leaves a key out: one whose picture on the keyboard
/// tells enough, here also the key of the microphone. The table fills its
/// window, and the notification area has the switch too.
fn pictured(binding: &str, action: &KeyAction) -> bool {
    let mic = matches!(action, KeyAction::System(System::Microphone));
    keysheet::is_pictured(binding, action) || (mic && binding.starts_with("XF86"))
}

/// The rows of the table in their order: the rows of `kit::keysheet` for
/// the bindings of the settings that the plugin holds, in the groups of
/// xp. `held` tells whether a binding is held; a binding of the cube that
/// another client holds shows its stand-in. A key that the keyboard itself
/// pictures ([`pictured`]) has no row.
pub fn rows(bindings: &BTreeMap<String, KeyAction>, held: impl Fn(&str) -> bool) -> Vec<Row> {
    let told = (bindings.iter()).filter(|(binding, action)| !pictured(binding, action));
    let shown = told.filter_map(|(binding, action)| {
        let shown = [Some(binding.as_str()), fallback(binding, action)]
            .into_iter()
            .flatten()
            .find(|b| held(b))?;
        Some((plain(shown).to_owned(), action))
    });
    let sheet = keysheet::rows(shown, Language::En, |_, action| match action {
        KeyAction::Look(look) => own_words(*look),
        KeyAction::System(System::Cube(turn)) => Some(desk_words(*turn).to_owned()),
        KeyAction::System(_) => None,
    });
    let mut rows: Vec<(u8, Row)> = sheet
        .into_iter()
        .map(|row| {
            let (group, at) = place(&row.action);
            let mut keys: Vec<String> = Vec::new();
            for chord in row.chords {
                if !keys.contains(&chord) {
                    keys.push(chord);
                }
            }
            (
                at,
                Row {
                    group,
                    keys,
                    text: row.words,
                },
            )
        })
        .collect();
    if give::KEYS.iter().any(|(binding, _)| held(binding)) {
        let (keys, text) = keysheet::give_row(Language::En);
        rows.push((
            30,
            Row {
                group: GROUPS[2],
                keys: vec![keys],
                text,
            },
        ));
    }
    rows.sort_by_key(|(at, row)| (GROUPS.iter().position(|g| *g == row.group), *at));
    rows.into_iter().map(|(_, row)| row).collect()
}

/// What a page of the help shows besides the keys.
fn lines(topic: usize) -> &'static [&'static str] {
    match topic {
        0 => &[
            "Click Start in the bottom left corner and click a program.",
            "More programs are listed below the two pinned ones.",
            "All Programs lists every program that is installed.",
        ],
        1 => &[
            "Every open window has a button on the taskbar. Click it to bring the window",
            "forward, or click it again to put the window away.",
            "Alt+Tab shows all windows and takes you to the one you pick.",
            "With the mouse, click the button of the window on the taskbar.",
        ],
        2 => &[
            "The paperclip in the bottom right corner is your helper. Click it to open the",
            "chat, type what you want in your own words and press Enter.",
            "When the helper needs your permission, a question appears in the chat.",
            "Click Yes or No to answer.",
        ],
        3 => &[
            "Click the speaker in the notification area to change the volume or to mute it.",
            "The volume keys of your keyboard do the same.",
        ],
        _ => &[],
    }
}

/// The room over the heading of a group; none when the rows are as low
/// as they get.
const fn gap(row: i32) -> i32 {
    if row > MIN_ROW { GROUP_GAP } else { 0 }
}

/// The y at which the table of `rows` ends, with rows `height` high.
fn table_end(rows: &[Row], height: i32) -> i32 {
    let mut y = TABLE_TOP;
    let mut group_now = "";
    for line in rows {
        if line.group != group_now {
            group_now = line.group;
            y += gap(height) + GROUP_ROW;
        }
        y += height;
    }
    y
}

/// The client area for a table of `rows` in a work area: high enough for
/// every row, within the work area, and the height of one row.
fn fit(rows: &[Row], area: Rect) -> ([i32; 2], i32) {
    let room = area[3] - (crate::dialog::outer([0, 0])[1]) - BOTTOM;
    let height = (table_end(rows, ROW) + BOTTOM).max(SIZE[1]).min(room);
    let groups = rows
        .iter()
        .map(|r| r.group)
        .collect::<std::collections::BTreeSet<_>>();
    let extra = TABLE_TOP + groups.len() as i32 * (GROUP_GAP + GROUP_ROW);
    let row = ((height - BOTTOM - extra) / rows.len().max(1) as i32).clamp(MIN_ROW, ROW);
    ([SIZE[0], height], row)
}

/// A line of the table of keys: the heading of a group or a row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Group(&'static str),
    Row(usize),
}

/// The lines of the table of `rows`: each group opens with its heading.
fn items(rows: &[Row]) -> Vec<Item> {
    let mut items = Vec::new();
    let mut group_now = "";
    for (i, row) in rows.iter().enumerate() {
        if row.group != group_now {
            group_now = row.group;
            items.push(Item::Group(row.group));
        }
        items.push(Item::Row(i));
    }
    items
}

/// The open help.
pub struct HelpDialog {
    /// The window.
    pub dialog: Dialog,
    topic: usize,
    rows: Vec<Row>,
    size: [i32; 2],
    row: i32,
    /// The first line of the table that shows, when the table is higher
    /// than the window.
    top: usize,
    /// The first line that showed as the button went down on the scroll
    /// bar, and whether the thumb was pulled since.
    pulled: (usize, bool),
}

impl HelpDialog {
    /// The help on a topic, in the middle of a work area, with the rows of
    /// the table of keys.
    pub fn new(topic: usize, rows: Vec<Row>, area: Rect) -> Self {
        let (size, row) = fit(&rows, area);
        Self {
            dialog: Dialog::new("help", TITLE, size, area),
            topic: topic.min(TOPICS.len() - 1),
            rows,
            size,
            row,
            top: 0,
            pulled: (0, false),
        }
    }

    /// Takes the height for another work area, as when the scale of the
    /// output grows: every row stays in reach above the taskbar.
    pub fn refit(&mut self, theme: &mut Theme, zoom: f64, area: Rect) -> Vec<chora_scene::Command> {
        let [x, y, w, h] = area;
        let units = |side| chora_kit::zoom::units(side, zoom);
        let fitted = fit(&self.rows, [x, y, units(w), units(h)]);
        if fitted == (self.size, self.row) {
            return Vec::new();
        }
        (self.size, self.row) = fitted;
        self.top = self.top.min(self.max_top());
        let page = self.page(theme);
        self.dialog.resize(theme, self.size, page, (zoom, area))
    }

    fn height_of(&self, item: Item) -> i32 {
        match item {
            Item::Group(_) => gap(self.row) + GROUP_ROW,
            Item::Row(_) => self.row,
        }
    }

    /// The height of the window for the table.
    const fn room(&self) -> i32 {
        self.size[1] - BOTTOM - TABLE_TOP
    }

    /// How many lines of the table from `top` fit in the window.
    fn shown(&self, top: usize) -> usize {
        let mut y = 0;
        items(&self.rows)
            .into_iter()
            .skip(top)
            .take_while(|item| {
                y += self.height_of(*item);
                y <= self.room()
            })
            .count()
    }

    /// The first line that shows when the table is at its end.
    fn max_top(&self) -> usize {
        let all = items(&self.rows).len();
        (0..all)
            .find(|top| self.shown(*top) == all - top)
            .unwrap_or(0)
    }

    /// Scrolls the table by lines, within its ends; whether it moved.
    pub fn scroll(&mut self, lines: i64) -> bool {
        let top = i64::try_from(self.top).unwrap_or(0).saturating_add(lines);
        let top = usize::try_from(top.max(0)).unwrap_or(0).min(self.max_top());
        std::mem::replace(&mut self.top, top) != top
    }

    /// The wheel: a line for every row of height that it scrolled.
    pub fn wheel(&mut self, dy: f64) -> bool {
        if self.topic != KEYBOARD || dy == 0.0 {
            return false;
        }
        let lines = (dy / f64::from(self.row)).round().clamp(-1000.0, 1000.0) as i64;
        self.scroll(if lines == 0 {
            dy.signum() as i64
        } else {
            lines
        })
    }

    /// A click on the scroll bar: a line at an arrow, a page in the track.
    /// The release of a pulled thumb is no click.
    fn click_bar(&mut self, y: i32) {
        if std::mem::take(&mut self.pulled.1) {
            return;
        }
        let page = i64::try_from(self.shown(self.top)).unwrap_or(1).max(1);
        let lines = bar_click(y, self.track(), self.grip(self.top), page);
        self.scroll(lines);
    }

    /// The height between the arrows of the scroll bar.
    const fn track(&self) -> i32 {
        self.room() - 2 * SCROLL
    }

    /// The top and the height of the thumb in the track, with the line `top`
    /// first in the table.
    fn grip(&self, top: usize) -> (i32, i32) {
        let int = |n: usize| i32::try_from(n).unwrap_or(0);
        let all = int(items(&self.rows).len());
        thumb(self.track(), int(self.shown(top)), all, int(top))
    }

    /// The button goes down: the thumb is pulled from where it is now.
    pub const fn hold(&mut self) {
        self.pulled = (self.top, false);
    }

    /// The button went down at a height `from` of the scroll bar and the
    /// pointer is at `to` now: the thumb follows it, when it was under the
    /// press. Whether the table moved.
    pub fn pull(&mut self, [from, to]: [i32; 2]) -> bool {
        if from == to && !self.pulled.1 {
            return false;
        }
        let (grip, size) = self.grip(self.pulled.0);
        if !(grip..grip + size).contains(&(from - SCROLL)) {
            return false;
        }
        self.pulled.1 = true;
        let way = i64::from((self.track() - size).max(1));
        let last = i64::try_from(self.max_top()).unwrap_or(0);
        let line = (i64::from(grip + to - from).clamp(0, way) * last + way / 2) / way;
        self.scroll(line - i64::try_from(self.top).unwrap_or(0))
    }

    /// The scroll bar of the table, when the table does not fit.
    fn bar(&self) -> Option<Control> {
        if self.topic != KEYBOARD || self.max_top() == 0 {
            return None;
        }
        let height = self.room();
        let grip = self.grip(self.top);
        let mut picture = Picture::new(SCROLL, height);
        for (rect, part) in scroll_bar([SCROLL, height], grip) {
            picture = picture.layers_of(part, [rect[0], rect[1]]);
        }
        Some(Control::area(
            "scroll",
            [self.size[0] - SCROLL - 4, TABLE_TOP, SCROLL, height],
            picture,
        ))
    }

    /// Shows a topic.
    pub fn show_topic(&mut self, topic: usize) {
        self.topic = topic.min(TOPICS.len() - 1);
    }

    /// A click: a topic of the pane opens, the close button closes.
    pub fn click(&mut self, hit: &Hit) -> Click<()> {
        let (name, at) = match hit {
            Hit::Close => return Click::Close,
            Hit::Key(name, key) => return self.key(name, *key),
            Hit::Control(name, at) => (name, at),
        };
        if name == "scroll" {
            self.click_bar(at[1]);
            return Click::Redraw;
        }
        if let Some(i) = name
            .strip_prefix("topic-")
            .and_then(|i| i.parse::<usize>().ok())
        {
            self.show_topic(i);
            return Click::Redraw;
        }
        match name.as_str() {
            "helper" => Click::Own(()),
            _ => Click::Redraw,
        }
    }

    /// A key on a topic, on the helper or on the scroll bar.
    fn key(&mut self, name: &str, key: Stroke) -> Click<()> {
        match key {
            Stroke::Press if name != "scroll" => self.click(&Hit::Control(name.into(), [0, 0])),
            _ => {
                self.scroll(key.step());
                Click::Redraw
            }
        }
    }

    /// The page: the face, the pane, the topic.
    pub fn page(&self, theme: &Theme) -> Page {
        let [w, h] = self.size;
        let mut canvas = Canvas {
            svg: format!(
                r##"<defs><linearGradient id="pane" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#7BA2E7"/><stop offset="1" stop-color="#6375D6"/></linearGradient><linearGradient id="head" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#C6D3F7"/></linearGradient><linearGradient id="rule" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#3C6FD6"/><stop offset="1" stop-color="#FFFFFF"/></linearGradient><linearGradient id="cap" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FFFFFF"/><stop offset="1" stop-color="#E3E1D7"/></linearGradient></defs><rect width="{w}" height="{h}" fill="#FFFFFF"/><rect width="{PANE}" height="{h}" fill="url(#pane)"/>"##
            ),
            texts: Vec::new(),
        };
        let mut controls = self.pane(&mut canvas);
        controls.extend(self.bar());
        self.heading(&mut canvas);
        if self.topic == KEYBOARD {
            self.table(theme, &mut canvas);
        } else {
            for (i, line) in lines(self.topic).iter().enumerate() {
                let y = 100 + i as i32 * 24;
                canvas.text(line, Font::Body, INK, [PAGE_LEFT, y, PAGE_WIDTH, 24]);
            }
        }
        let mut picture = Picture::new(w, h).svg(canvas.svg);
        for text in canvas.texts {
            picture = picture.text(text);
        }
        Page {
            body: Some(picture),
            controls,
        }
    }

    fn pane(&self, canvas: &mut Canvas) -> Vec<Control> {
        let mut controls = Vec::new();
        let link = |name: &str, label: &str, rect: Rect, selected: bool| {
            let picture = Picture::new(rect[2], rect[3]).text(Text::new(
                label,
                if selected { Font::BodyBold } else { Font::Body },
                if selected { NAVY } else { LINK },
                [12, 0, rect[2] - 12, rect[3]],
            ));
            Control::area(name, rect, picture)
        };
        let topics_h = 28 + TOPICS.len() as i32 * LINK_ROW + 12;
        group(&mut canvas.svg, [12, 12, PANE - 24, topics_h]);
        canvas.text("Help topics", Font::BodyBold, LINK, [24, 12, 170, 28]);
        for (i, topic) in TOPICS.iter().enumerate() {
            let rect = [12, 40 + i as i32 * LINK_ROW, PANE - 24, LINK_ROW];
            controls.push(link(&format!("topic-{i}"), topic, rect, i == self.topic));
        }
        let see_y = 12 + topics_h + 12;
        group(&mut canvas.svg, [12, see_y, PANE - 24, 28 + LINK_ROW + 12]);
        canvas.text("See also", Font::BodyBold, LINK, [24, see_y, 170, 28]);
        let rect = [12, see_y + 28, PANE - 24, LINK_ROW];
        controls.push(link("helper", "Ask the helper", rect, false));
        controls
    }

    fn heading(&self, canvas: &mut Canvas) {
        let _ = write!(
            canvas.svg,
            r##"<text x="{PAGE_LEFT}" y="42" font-family="Tahoma" font-size="18" font-weight="bold" fill="#003C74">{}</text><rect x="{PAGE_LEFT}" y="82" width="{PAGE_WIDTH}" height="2" fill="url(#rule)"/>"##,
            TOPICS[self.topic]
        );
        let subtitle = if self.topic == KEYBOARD {
            "Each of these also works with the mouse. Super is the key between Ctrl and Alt."
        } else {
            "Everything here also works with the mouse."
        };
        canvas.text(subtitle, Font::Body, GREY, [PAGE_LEFT, 52, PAGE_WIDTH, 24]);
    }

    fn table(&self, theme: &Theme, canvas: &mut Canvas) {
        let mut y = TABLE_TOP;
        for item in items(&self.rows).into_iter().skip(self.top) {
            if y + self.height_of(item) > TABLE_TOP + self.room() {
                break;
            }
            match item {
                Item::Group(group) => {
                    y += gap(self.row);
                    canvas.text(
                        group,
                        Font::BodyBold,
                        NAVY,
                        [PAGE_LEFT, y, PAGE_WIDTH, GROUP_ROW],
                    );
                    y += GROUP_ROW;
                    canvas.rule(y, "#7F9DB9");
                }
                Item::Row(i) => {
                    self.line(theme, canvas, &self.rows[i], y);
                    y += self.row;
                    canvas.rule(y - 1, "#E6E4DB");
                }
            }
        }
    }

    fn line(&self, theme: &Theme, canvas: &mut Canvas, row: &Row, y: i32) {
        let mut x = PAGE_LEFT;
        for chord in &row.keys {
            let width = theme.text_pixels(chord, Font::Body) + 16;
            canvas.cap(
                chord,
                [x, y + (self.row - CAP_HEIGHT) / 2 + 1, width, CAP_HEIGHT],
            );
            x += width + 8;
            if chord != row.keys.last().unwrap_or(chord) {
                canvas.text("or", Font::Body, GREY, [x, y, OR_WIDTH, self.row]);
                x += OR_WIDTH + 8;
            }
        }
        let rect = [PAGE_LEFT + 214, y, PAGE_WIDTH - 214, self.row];
        canvas.text(&row.text, Font::Body, INK, rect);
    }
}

/// The picture of a page: its vector shapes and its lines of text.
struct Canvas {
    svg: String,
    texts: Vec<Text>,
}

impl Canvas {
    fn text(&mut self, line: &str, font: Font, color: [u8; 4], rect: Rect) {
        self.texts.push(Text::new(line, font, color, rect));
    }

    fn rule(&mut self, y: i32, color: &str) {
        let _ = write!(
            self.svg,
            r#"<rect x="{PAGE_LEFT}" y="{y}" width="{PAGE_WIDTH}" height="1" fill="{color}"/>"#
        );
    }

    fn cap(&mut self, chord: &str, [x, y, w, h]: Rect) {
        let _ = write!(
            self.svg,
            r##"<rect x="{}" y="{}" width="{}" height="{}" rx="3" fill="url(#cap)" stroke="#8C8A7F"/><rect x="{}" y="{}" width="{}" height="2" fill="#8C8A7F"/>"##,
            f64::from(x) + 0.5,
            f64::from(y) + 0.5,
            w - 1,
            h - 3,
            x + 2,
            y + h - 3,
            w - 4
        );
        self.texts
            .push(Text::new(chord, Font::Body, INK, [x, y - 1, w, h]).centered());
    }
}

fn group(svg: &mut String, [x, y, w, h]: Rect) {
    let _ = write!(
        svg,
        r##"<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="4" fill="#D6DFF7"/><path d="M{x} {}V{}a4 4 0 0 1 4 -4h{}a4 4 0 0 1 4 4V{}z" fill="url(#head)"/>"##,
        y + 28,
        y + 4,
        w - 8,
        y + 28
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn name(binding: &str) -> String {
        keysheet::chord(plain(binding))
    }

    fn all(_: &str) -> bool {
        true
    }

    fn defaults() -> BTreeMap<String, KeyAction> {
        crate::config::defaults().common.bindings
    }

    /// xp-53: the page that promises the mouse for everything names the
    /// taskbar button, the mouse way, with the line that gives Alt+Tab.
    #[test]
    fn a_line_with_alt_tab_names_the_mouse_way() {
        for topic in 0..TOPICS.len() {
            let page = lines(topic).join(" ");
            if page.contains("Alt+Tab") {
                assert!(
                    page.contains("With the mouse") && page.contains("taskbar"),
                    "topic {topic} gives Alt+Tab with no mouse way: {page}"
                );
            }
        }
    }

    #[test]
    fn two_chords_of_one_binding_stand_apart_by_the_word_or() {
        let (theme, cache) = crate::sheets::tests::theme("help-or");
        let all_rows = rows(&defaults(), all);
        let pairs = all_rows.iter().filter(|r| r.keys.len() > 1).count();
        let dialog = HelpDialog::new(KEYBOARD, all_rows, [0, 0, 1280, 800]);
        let page = dialog.page(&theme).body.expect("a page");
        let ors = page
            .layers
            .iter()
            .filter(|layer| matches!(layer, chora_draw::theme::Layer::Text(t) if t.line == "or"))
            .count();
        let _ = std::fs::remove_dir_all(cache);
        assert!(pairs > 0, "no binding has two chords");
        assert!(ors >= pairs, "{ors} words 'or' for {pairs} bindings");
    }

    /// A screen of 1366x768 at the scale 1.25: the last rows and the lower
    /// arrow of the scroll bar lay under the taskbar.
    #[test]
    fn help_is_no_higher_than_a_low_screen() {
        let area = [0, 0, 1093, 584];
        let mut low = HelpDialog::new(KEYBOARD, rows(&defaults(), all), area);
        let [_, y, _, h] = low.dialog.frame();
        assert!(y >= 0 && y + h <= 584, "{y} {h}");
        assert!(low.bar().is_some());
        low.scroll(1000);
        assert_eq!(low.shown(low.top), items(&low.rows).len() - low.top);
    }

    #[test]
    fn a_table_that_fits_has_no_scroll_bar() {
        let tall = HelpDialog::new(KEYBOARD, rows(&defaults(), all), [0, 0, 1280, 800]);
        assert_eq!(tall.max_top(), 0, "the table fits at 800");
        let wide = HelpDialog::new(KEYBOARD, rows(&defaults(), all), [0, 0, 1280, 1024]);
        assert_eq!(wide.max_top(), 0, "the table fits at 1024");
        assert!(wide.bar().is_none());
        assert!(tall.bar().is_none());
    }

    #[test]
    fn a_table_higher_than_a_short_output_scrolls_to_its_last_row() {
        let rows = rows(&defaults(), all);
        let lines = items(&rows).len();
        let mut short = HelpDialog::new(KEYBOARD, rows, [0, 0, 1280, 690]);
        assert!(short.max_top() > 0, "the table overflows at 690");
        assert!(short.bar().is_some());
        assert!(short.scroll(1000));
        assert_eq!(short.shown(short.top), lines - short.top);
        assert!(!short.scroll(1), "no line below the last");
        assert!(short.scroll(-1000) && short.top == 0);
        assert!(short.wheel(100.0) && short.top > 0, "the wheel scrolls");
    }

    /// The thumb of the scroll bar follows the pointer from end to end, and
    /// its release is no click in the track.
    #[test]
    fn the_thumb_of_the_scroll_bar_is_pulled() {
        let mut short = HelpDialog::new(KEYBOARD, rows(&defaults(), all), [0, 0, 1280, 690]);
        let last = short.max_top();
        assert!(last > 1, "the table overflows at 690");
        let from = SCROLL + 3;
        let to_the_end = from + short.track();
        short.hold();
        assert!(!short.pull([from, from]), "a press alone moves nothing");
        assert!(short.pull([from, to_the_end]) && short.top == last);
        assert!(short.pull([from, from + 1]) && short.top == 0);
        short.pull([from, to_the_end]);
        short.click(&Hit::Control("scroll".into(), [3, to_the_end]));
        assert_eq!(short.top, last, "the release");
        short.hold();
        assert!(!short.pull([from, to_the_end]), "the track has no thumb");
        short.click(&Hit::Control("scroll".into(), [3, from]));
        assert!(short.top < last, "a click in the track");
    }

    #[test]
    fn a_sideways_wheel_does_not_scroll_the_table() {
        let rows = rows(&defaults(), all);
        let mut short = HelpDialog::new(KEYBOARD, rows, [0, 0, 1280, 690]);
        assert!(short.max_top() > 0);
        assert!(!short.wheel(0.0) && short.top == 0, "dy 0 stays put");
    }

    #[test]
    fn every_bound_key_is_in_the_table() {
        let rows = rows(&defaults(), all);
        let shown: Vec<String> = rows.iter().flat_map(|r| r.keys.clone()).collect();
        for (binding, action) in defaults() {
            let has_row = match &action {
                KeyAction::Look(look) => own_words(*look).is_some(),
                KeyAction::System(System::Keys) => binding == "Super+question",
                KeyAction::System(_) => !pictured(&binding, &action),
            };
            if has_row {
                assert!(
                    shown.contains(&name(&binding)),
                    "{binding} is bound but not in the table: {shown:?}"
                );
            }
        }
        for alias in ["F1", "Super+F1", "Super+/"] {
            assert!(!shown.iter().any(|k| k == alias), "{alias}: {shown:?}");
        }
        assert!(shown.iter().any(|k| k == "Super+Alt+1-4"), "{shown:?}");
    }

    #[test]
    fn a_key_that_is_not_held_is_not_listed() {
        let rows = rows(&defaults(), |b| b != "Super+a");
        assert!(
            rows.iter()
                .all(|r| !r.keys.contains(&"Super+A".to_string()))
        );
    }

    /// The stand-in of a cube key shows only while the key keeps its
    /// default action (rw-2): `Ctrl+Alt+Left: close` shows no stand-in.
    #[test]
    fn a_moved_cube_key_shows_no_stand_in() {
        let mut bindings = defaults();
        bindings.insert("Ctrl+Alt+Left".into(), KeyAction::System(System::Close));
        let rows = rows(&bindings, |b| b == "Super+Ctrl+Left");
        let shown: Vec<String> = rows.iter().flat_map(|r| r.keys.clone()).collect();
        assert!(!shown.iter().any(|k| k.contains("Left")), "{shown:?}");
    }

    #[test]
    fn the_rows_follow_the_groups() {
        let rows = rows(&defaults(), all);
        let order: Vec<usize> = rows
            .iter()
            .map(|r| GROUPS.iter().position(|g| *g == r.group).unwrap())
            .collect();
        assert!(order.windows(2).all(|w| w[0] <= w[1]), "{order:?}");
    }

    #[test]
    fn the_last_row_of_the_table_is_inside_the_window() {
        let rows = rows(&defaults(), all);
        for area in [[0, 0, 1280, 764], [0, 0, 1024, 728]] {
            let (size, row) = fit(&rows, area);
            let end = table_end(&rows, row);
            assert!(
                end <= size[1],
                "{area:?}: the table ends at {end}, the page at {}",
                size[1]
            );
            let outer = crate::dialog::outer(size);
            assert!(outer[1] <= area[3], "{area:?}: the window is {outer:?}");
        }
    }

    /// KIT3: the table is the rows of `kit::keysheet` for the bindings,
    /// not a table of its own: a binding of any action of the system that
    /// xp acts on has a row with the words of kit, one the shipped file
    /// does not bind too. The turn keys have words of their own.
    #[test]
    fn every_action_of_the_system_has_a_row_with_the_words_of_the_keysheet() {
        let mut bindings = defaults();
        bindings.insert(
            "Super+v".into(),
            KeyAction::System(System::Volume(volume::Change::Set(30))),
        );
        bindings.insert("Super+m".into(), KeyAction::System(System::Microphone));
        let rows = rows(&bindings, all);
        for (binding, action) in &bindings {
            let KeyAction::System(system) = action else {
                continue;
            };
            let alias = *system == System::Keys && binding != "Super+question";
            if alias || pictured(binding, action) {
                continue;
            }
            let words = match system {
                System::Cube(turn) => desk_words(*turn).to_owned(),
                _ => keysheet::words(system, Language::En).expect("words"),
            };
            assert!(
                rows.iter()
                    .any(|r| r.text == words && r.keys.contains(&name(binding))),
                "{binding}: no row says {words:?} for it in {rows:?}"
            );
        }
    }

    /// The desktops of xp lie flat, and on the face of a cube xp holds no
    /// turn key: no row speaks of a cube.
    #[test]
    fn the_turn_keys_show_the_next_desktop_and_no_cube() {
        let rows = rows(&defaults(), all);
        let text = |key: &str| {
            let row = rows.iter().find(|r| r.keys.contains(&name(key)));
            row.map(|r| r.text.as_str())
        };
        assert_eq!(text("Ctrl+Alt+Left"), Some("Show the previous desktop"));
        assert_eq!(text("Ctrl+Alt+Right"), Some("Show the next desktop"));
        assert!(rows.iter().all(|r| !r.text.contains("cube")), "{rows:?}");
    }

    /// One give key held by another client still leaves the row of the
    /// others (rk-2).
    #[test]
    fn the_give_row_shows_while_any_give_key_is_held() {
        let first = give::KEYS[0].0;
        let rows = rows(&defaults(), |b| b == first);
        assert!(
            rows.iter()
                .any(|r| r.keys == [keysheet::give_row(Language::En).0]),
            "{rows:?}"
        );
    }

    #[test]
    fn chords_read_as_key_caps() {
        assert_eq!(name("Super+e"), "Super+E");
        assert_eq!(name("Ctrl+Escape"), "Ctrl+Esc");
        assert_eq!(name("Alt+F4"), "Alt+F4");
        assert_eq!(name("Super+F1"), "Super+F1");
        assert_eq!(name("Super+Shift+e"), "Super+Shift+E");
    }

    /// The words and the spelling of `kit::keysheet`, as every look draws
    /// them (tests/keysheet/words.table, which the acts of the other three
    /// looks read too): xp draws its page as pixels, so the lines of the
    /// page stand for the drawn rows here.
    #[test]
    fn the_key_list_speaks_the_keysheet() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/keysheet/words.table");
        let table = std::fs::read_to_string(path).expect("the table of the keysheet");
        let fields: Vec<Vec<&str>> = (table.lines())
            .filter(|l| !l.starts_with('#'))
            .map(|l| l.split('\t').collect())
            .collect();
        let (theme, cache) = crate::sheets::tests::theme("help-keysheet");
        let dialog = HelpDialog::new(KEYBOARD, rows(&defaults(), all), [0, 0, 1280, 800]);
        let page = dialog.page(&theme).body.expect("a page");
        let _ = std::fs::remove_dir_all(cache);
        let lines: Vec<String> = page
            .layers
            .iter()
            .filter_map(|layer| match layer {
                chora_draw::theme::Layer::Text(t) => Some(t.line.clone()),
                _ => None,
            })
            .collect();
        let every_look = [
            "keys",
            "chat",
            "lock",
            "power",
            "screenshot",
            "volume:up",
            "volume:down",
            "volume:mute",
            "launcher",
        ];
        let mut breaches = Vec::new();
        for want in every_look {
            let line = fields
                .iter()
                .find(|f| f[0] == "words" && f[1] == want)
                .unwrap();
            if !lines.iter().any(|l| l == line[2]) {
                breaches.push(format!("no line says {:?} for {want}", line[2]));
            }
        }
        let raw: Vec<&str> = (fields.iter())
            .filter(|f| f[0] == "cap" && f[1].len() > 1 && f[1] != f[2])
            .map(|f| f[1])
            .chain(["Enter"])
            .collect();
        for line in &lines {
            let parts: Vec<&str> = line.split('+').collect();
            for part in parts.iter().filter(|p| raw.contains(p)) {
                if parts.len() > 1 || raw.contains(&line.as_str()) {
                    breaches.push(format!("{part:?} is not spelled as its cap in {line:?}"));
                }
            }
        }
        assert!(breaches.is_empty(), "{breaches:#?}");
    }
}
