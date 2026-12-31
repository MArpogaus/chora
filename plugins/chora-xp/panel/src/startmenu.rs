//! The start menu: XP's header with the user name, programs on the left,
//! places on the right, and Log Off and Turn Off Computer in the footer.
//! The geometry follows pictures of XP at 96 DPI: 380 pixels wide, a 66
//! pixel header, a 38 pixel footer, rows of 40 pixels on the left and 30
//! on the right.

use std::{
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use crate::{
    apps::{self, Node},
    cascade::{self, Cascade, Margins, Row},
    control::Setting,
    settings::{self, Place, Start},
    sheets,
    text::{Font, Text},
    theme::{Picture, Rect, Theme},
};
use chora_draw::menu::{Key, wrap};
use chora_kit::{clock, icons::Icons, launcher::HELPER_PROGRAM};
use chora_scene::{Command, NodeKind, PropsUpdate, text_meta};
use serde::{Deserialize, Serialize};

const WIDTH: i32 = 380;
const HEADER: i32 = 66;
const FOOTER: i32 = 38;
/// The frame around the columns.
const FRAME: i32 = 2;
const LEFT: i32 = 190;
const TILE: i32 = 48;
const TILE_X: i32 = 7;
const TILE_Y: i32 = (HEADER - TILE) / 2;
const PLACE_ROW: i32 = 30;
const SEPARATOR: i32 = 8;
const ALL_PROGRAMS: i32 = 26;
/// XP opens and closes cascades after the pointer rests this long: 400
/// milliseconds, on the label of a row as well as on its arrow.
const HOVER_DELAY: Duration = Duration::from_millis(400);
const GROUP: &str = "xp-menu";
const FRAME_ID: &str = "xp-menu-frame";
/// The side of the icons of the places and of the footer.
const LARGE_PLACE: i32 = 24;

/// What an entry does.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Action {
    /// Runs a shell command.
    Run(String),
    /// Opens the Log Off dialog.
    LogOff,
    /// Opens the Turn off computer dialog.
    TurnOff,
    /// Changes a setting of the Control Panel.
    Set(Setting),
    /// Opens Help and Support on its first topic.
    Help,
}

/// The column or the footer of an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Program,
    Place,
    AllPrograms,
    Footer,
}

/// One entry of the menu.
struct Entry {
    title: String,
    subtitle: Option<String>,
    icon: Option<PathBuf>,
    bold: bool,
    kind: Kind,
    action: Action,
    /// All Programs and the Control Panel open a cascade.
    cascade: bool,
    /// The side of the icon.
    side: i32,
    /// The rectangle in the menu.
    rect: Rect,
}

/// What went down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Press {
    /// An entry of the menu.
    Entry(usize),
    /// A row of a cascade: its level and index.
    Row(usize, usize),
}

/// An entry of the menu or a program of a cascade, for its context menu
/// and its Properties.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {
    /// The name.
    pub title: String,
    /// What Open does.
    pub action: Action,
    /// The icon.
    pub icon: Option<PathBuf>,
    /// The index of a program of the left column, which can leave it.
    pub program: Option<usize>,
}

/// The start menu, one for all outputs, with the cascades of All
/// Programs.
pub struct Menu {
    user: String,
    entries: Vec<Entry>,
    /// The left column ends with a separator and All Programs.
    separators: Vec<Rect>,
    height: i32,
    /// The output whose start button opened the menu.
    open: Option<String>,
    /// What is down.
    pressed: Option<Press>,
    /// The entry under the pointer.
    hovered: Option<usize>,
    /// The top-left corner in scene coordinates.
    origin: [i32; 2],
    /// The work area of the output, for the cascades.
    area: Rect,
    /// The node of the menu and of the cascades.
    parent: String,
    /// The contents of All Programs.
    programs: Vec<Node>,
    /// The contents of the Control Panel, made when the menu opens.
    control: Vec<Node>,
    /// The entry whose cascade is open, or was open last.
    root: usize,
    /// The open cascades, the one of the entry first.
    cascades: Vec<Cascade>,
    margins: Margins,
    /// An entry or a row that the pointer rests on, and when its cascade
    /// opens or closes.
    pending: Option<(Instant, Press)>,
    /// The entry or the row whose context menu is open: it stays lit.
    held: Option<Press>,
    /// The programs that it has room for, up to the number of the settings.
    count: usize,
    /// The cascades open when the pointer rests on their entry.
    open_on_hover: bool,
}

impl Menu {
    /// Lays out the menu.
    /// XP: 4 pixels from the column, 6 from its right and bottom.
    /// Without desktop files, All Programs runs the launcher.
    /// Above a taskbar, the menu is at most `height` pixels high.
    pub fn new(
        start: &Start,
        apps: Vec<Node>,
        theme: &Theme,
        icons: &mut Icons,
        height: i32,
    ) -> Self {
        let count = room(&start.settings, height);
        let pinned = rows_of(start.settings.icons).pinned;
        let places = places(start, icons);
        let mut pool = fill_pool(start, &apps, &apps::terminal_emulators());
        pool.truncate(count.saturating_sub(start.programs.len()));
        let mut entries = programs(start, icons, &pool, count);
        let body = body_height(&entries, &places);
        let height = HEADER + 1 + body + 1 + FOOTER;
        let top = HEADER + 1;
        let all = [
            FRAME + 4,
            top + body - 6 - ALL_PROGRAMS,
            LEFT - 10,
            ALL_PROGRAMS,
        ];
        let mut separators = vec![[FRAME + 2, all[1] - 2 - SEPARATOR, LEFT - 8, SEPARATOR]];
        if entries.len() > 2 {
            separators.push([FRAME + 2, top + 2 * pinned, LEFT - 8, SEPARATOR]);
        }
        separators.extend(place_separators(&places, top));
        entries.push(Entry {
            title: "All Programs".into(),
            subtitle: None,
            icon: None,
            bold: true,
            kind: Kind::AllPrograms,
            action: Action::Run(start.launcher.clone()),
            cascade: !apps.is_empty(),
            side: LARGE_PLACE,
            rect: all,
        });
        entries.extend(places);
        entries.extend(footer(theme, height));
        let root = entries
            .iter()
            .position(|e| e.kind == Kind::AllPrograms)
            .unwrap_or(0);
        Self {
            user: account_name(),
            entries,
            separators,
            height,
            open: None,
            pressed: None,
            hovered: None,
            origin: [0, 0],
            area: [0, 0, 1280, 770],
            parent: String::new(),
            programs: apps,
            control: Vec::new(),
            root,
            cascades: Vec::new(),
            margins: Margins::of(theme),
            pending: None,
            held: None,
            count,
            open_on_hover: start.settings.open_on_hover,
        }
    }

    /// How many programs the left column has room for.
    #[must_use]
    pub const fn count(&self) -> usize {
        self.count
    }

    /// Creates the hidden menu under a node: the frame, the header and
    /// one image per entry.
    pub fn create(&mut self, theme: &mut Theme, parent: &str) -> Vec<Command> {
        self.parent = parent.into();
        let mut commands = vec![
            Command::Create {
                id: GROUP.into(),
                kind: NodeKind::Group,
                parent: parent.into(),
                props: PropsUpdate {
                    visible: Some(false),
                    ..PropsUpdate::default()
                },
            },
            Command::Create {
                id: FRAME_ID.into(),
                kind: NodeKind::Image,
                parent: GROUP.into(),
                props: PropsUpdate {
                    image: Some(theme.render(&self.chrome(theme))),
                    ..PropsUpdate::default()
                },
            },
        ];
        for (i, entry) in self.entries.iter().enumerate() {
            commands.push(Command::Create {
                id: item_id(i),
                kind: NodeKind::Image,
                parent: GROUP.into(),
                props: PropsUpdate {
                    image: Some(theme.render(&picture(theme, entry, false))),
                    meta: Some(text_meta(entry.title.clone())),
                    ..PropsUpdate::at([entry.rect[0], entry.rect[1]])
                },
            });
        }
        commands
    }

    /// The header, the columns and the footer, with the user name.
    fn chrome(&self, theme: &Theme) -> Picture {
        let body = self.height - HEADER - FOOTER - 2;
        let header = theme
            .size(sheets::WINXP, "startmenu-header")
            .unwrap_or([WIDTH, 67]);
        let footer = theme
            .size(sheets::WINXP, "startmenu-footer")
            .unwrap_or([WIDTH, 41]);
        let face = chora_scene::paths::home().map(|h| h.join(".face"));
        let name = Text::new(
            &self.user,
            Font::Name,
            [255, 255, 255, 255],
            [67, 7, WIDTH - 77, 52],
        )
        .shadow([0, 0, 0, 100]);
        let mut picture = Picture::new(WIDTH, self.height)
            .element(
                sheets::WINXP,
                "startmenu-body",
                [0, header[1], WIDTH, body + HEADER + 1 - header[1] + 1],
            )
            .layers_of(
                header_art(theme, face.as_deref().filter(|f| f.is_file()), header[1]),
                [0, 0],
            )
            .element(
                sheets::WINXP,
                "startmenu-footer",
                [0, self.height - footer[1], WIDTH, footer[1]],
            )
            .text(name);
        for (i, rect) in self.separators.iter().enumerate() {
            picture = picture.svg(separator(i, *rect));
        }
        picture
    }

    /// The whole menu as one picture, as it opens.
    #[must_use]
    pub fn picture(&self, theme: &Theme) -> Picture {
        (self.entries.iter()).fold(self.chrome(theme), |menu, entry| {
            menu.layers_of(picture(theme, entry, false), [entry.rect[0], entry.rect[1]])
        })
    }

    /// Whether the menu shows.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.open.is_some()
    }

    /// Shows the menu above a start button, with the Control Panel of the
    /// output; its cascades stay in the work area.
    pub fn open(
        &mut self,
        output: &str,
        [x, bottom]: [i32; 2],
        area: Rect,
        control: Vec<Node>,
    ) -> Vec<Command> {
        self.open = Some(output.into());
        self.control = control;
        self.origin = [x, bottom - self.height];
        self.area = area;
        vec![
            Command::Update {
                id: GROUP.into(),
                props: PropsUpdate {
                    visible: Some(true),
                    ..PropsUpdate::at(self.origin)
                },
            },
            Command::Move {
                id: GROUP.into(),
                parent: None,
                index: None,
            },
        ]
    }

    /// The entry of the Control Panel, unless the settings hide it.
    fn control_entry(&self) -> Option<usize> {
        (self.entries.iter()).position(|e| e.cascade && e.kind != Kind::AllPrograms)
    }

    /// Whether the cascade of the Control Panel shows.
    #[must_use]
    pub fn shows_control(&self) -> bool {
        self.is_open() && !self.cascades.is_empty() && self.control_entry() == Some(self.root)
    }

    /// Opens the Control Panel beside the open menu with its first row lit,
    /// for the keys. None when the settings hide it.
    pub fn open_control(&mut self, theme: &mut Theme, icons: &mut Icons) -> Option<Vec<Command>> {
        let index = self.control_entry()?;
        self.pending = None;
        let mut commands = self.open_root(theme, icons, index);
        commands.extend(self.relight(theme, 0, |c| c.hovered = Some(0)));
        Some(commands)
    }

    /// Hides the menu and closes its cascades.
    pub fn close(&mut self, theme: &mut Theme) -> Vec<Command> {
        if self.open.take().is_none() {
            return Vec::new();
        }
        self.pending = None;
        self.pressed = None;
        let mut commands = self.close_from(theme, 0);
        if let Some(i) = self.hovered.take() {
            commands.push(self.look(theme, i));
        }
        commands.push(Command::Update {
            id: GROUP.into(),
            props: PropsUpdate {
                visible: Some(false),
                ..PropsUpdate::default()
            },
        });
        commands
    }

    /// Whether a node belongs to the menu or its cascades.
    #[must_use]
    pub fn owns(node: &str) -> bool {
        node.starts_with("xp-menu") || node.starts_with("xp-item-")
    }

    /// The full title of an entry whose title the row cuts with an ellipsis,
    /// and the row in the scene, for a tooltip.
    pub fn cut_title(&self, theme: &Theme, node: &str) -> Option<(String, Rect)> {
        let entry = self.entries.get(item_index(node)?)?;
        let font = if entry.bold { Font::UiBold } else { Font::Ui };
        let (_, width) = text_box(entry);
        if theme.text_width(&entry.title, font) <= f64::from(width) {
            return None;
        }
        let [x, y, w, h] = entry.rect;
        Some((
            entry.title.clone(),
            [self.origin[0] + x, self.origin[1] + y, w, h],
        ))
    }

    /// What a node of the menu is.
    fn part(&self, node: &str) -> Option<Press> {
        if let Some(i) = item_index(node).filter(|i| *i < self.entries.len()) {
            return Some(Press::Entry(i));
        }
        let (level, i) = cascade::row_of(node)?;
        (self.cascades.get(level)?.count > i).then_some(Press::Row(level, i))
    }

    /// The program or place that a node shows: an entry of the columns or
    /// a program of a cascade. `None` for All Programs, the Control Panel,
    /// the footer and the groups.
    pub fn item(&self, node: &str, icons: &mut Icons) -> Option<Item> {
        match self.part(node)? {
            Press::Entry(i) => {
                let e = &self.entries[i];
                let program = match e.kind {
                    Kind::Program => i.checked_sub(2),
                    Kind::Place if !e.cascade => None,
                    _ => return None,
                };
                Some(Item {
                    title: e.title.clone(),
                    action: e.action.clone(),
                    icon: e.icon.clone(),
                    program,
                })
            }
            Press::Row(level, i) => {
                let node = self.nodes(level).get(i)?;
                let apps::Kind::Run(command) = &node.kind else {
                    return None;
                };
                Some(Item {
                    title: node.title.clone(),
                    action: Action::Run(command.clone()),
                    icon: program_art(icons, &node.icon),
                    program: None,
                })
            }
        }
    }

    /// The name of the program that an entry starts: the one of All Programs,
    /// else the one in the left column.
    #[must_use]
    pub fn program_name(&self, action: &Action) -> Option<String> {
        let Action::Run(command) = action else {
            return None;
        };
        let in_the_column = || {
            let programs = self.entries.iter().filter(|e| e.kind == Kind::Program);
            (programs.into_iter().find(|e| e.action == *action)).map(|e| &e.title)
        };
        apps::name_of(&self.programs, command)
            .or_else(in_the_column)
            .cloned()
    }

    /// Another menu takes the place of this one, under its node.
    pub fn replace(&mut self, menu: Self, theme: &mut Theme) -> Vec<Command> {
        let parent = std::mem::take(&mut self.parent);
        *self = menu;
        let mut commands = vec![Command::Remove {
            id: GROUP.into(),
            to: None,
        }];
        commands.extend(self.create(theme, &parent));
        commands
    }

    /// Highlights the entry or the row under the pointer, as XP does, or
    /// ends the highlight when the pointer leaves it. Resting on it opens
    /// or closes cascades after a delay.
    /// The entry of an open context menu stays lit.
    pub fn hover(&mut self, theme: &mut Theme, node: &str, on: bool) -> Vec<Command> {
        let Some(part) = self.part(node) else {
            return Vec::new();
        };
        if !on && self.held == Some(part) {
            return Vec::new();
        }
        if on && self.open_on_hover {
            self.pending = Some((clock::now() + HOVER_DELAY, part));
        }
        match part {
            Press::Entry(index) => {
                if on {
                    self.hovered = Some(index);
                } else if self.hovered == Some(index) {
                    self.hovered = None;
                }
                vec![self.look(theme, index), self.look(theme, self.root)]
            }
            Press::Row(level, index) => self.relight(theme, level, |c| {
                if on {
                    c.hovered = Some(index);
                } else if c.hovered == Some(index) {
                    c.hovered = None;
                }
            }),
        }
    }

    /// The context menu of an entry or a row opens, and it stays lit, as
    /// on XP; with no node the menu closed, and the light goes.
    pub fn hold(&mut self, theme: &mut Theme, node: Option<&str>) -> Vec<Command> {
        if let Some(part) = node.and_then(|n| self.part(n)) {
            self.held = Some(part);
            return Vec::new();
        }
        match self.held.take() {
            Some(Press::Entry(i)) if self.hovered == Some(i) => {
                self.hovered = None;
                vec![self.look(theme, i)]
            }
            Some(Press::Row(level, i)) => self.relight(theme, level, |c| {
                if c.hovered == Some(i) {
                    c.hovered = None;
                }
            }),
            _ => Vec::new(),
        }
    }

    /// When the pointer has rested long enough for a cascade to open or
    /// close.
    #[must_use]
    pub fn due(&self) -> Option<Instant> {
        self.pending.map(|(at, _)| at)
    }

    /// Opens the cascade of the entry or row that the pointer rests on, or
    /// closes the cascades that it left.
    /// Only for what is still under the pointer, not for what it
    /// crossed on its way into a cascade.
    pub fn rest(&mut self, theme: &mut Theme, icons: &mut Icons, now: Instant) -> Vec<Command> {
        let Some((_, part)) = self.pending.filter(|(at, _)| now >= *at) else {
            return Vec::new();
        };
        self.pending = None;
        match part {
            Press::Entry(i) if self.hovered != Some(i) => Vec::new(),
            Press::Entry(i) if self.entries[i].cascade => self.open_root(theme, icons, i),
            Press::Entry(_) => self.close_from(theme, 0),
            Press::Row(level, i) if self.cascades[level].hovered != Some(i) => Vec::new(),
            Press::Row(level, i) => self.open_row(theme, icons, level, i),
        }
    }

    /// Highlights an entry that went down; a click on empty space of the
    /// menu closes the cascades.
    pub fn press(&mut self, theme: &mut Theme, node: &str) -> Vec<Command> {
        if node == FRAME_ID {
            return self.close_from(theme, 0);
        }
        let Some(part) = self.part(node) else {
            return Vec::new();
        };
        self.pressed = Some(part);
        match part {
            Press::Entry(index) => vec![self.look(theme, index)],
            Press::Row(..) => Vec::new(),
        }
    }

    /// The action of the entry or row that went down, if the pointer is
    /// still on it, and the commands that end the highlight or open a
    /// cascade.
    pub fn release(
        &mut self,
        theme: &mut Theme,
        icons: &mut Icons,
        position: [f64; 2],
    ) -> (Vec<Command>, Option<Action>) {
        match self.pressed.take() {
            Some(Press::Entry(index)) => {
                let [x, y, w, h] = self.entries[index].rect;
                let rect = [self.origin[0] + x, self.origin[1] + y, w, h];
                let mut commands = vec![self.look(theme, index)];
                if !inside(rect, position) {
                    return (commands, None);
                }
                if self.entries[index].cascade {
                    self.pending = None;
                    commands.extend(self.open_root(theme, icons, index));
                    return (commands, None);
                }
                (commands, Some(self.entries[index].action.clone()))
            }
            Some(Press::Row(level, index)) => {
                let on_row = self
                    .cascades
                    .get(level)
                    .is_some_and(|c| inside(c.row(index), position));
                if !on_row {
                    return (Vec::new(), None);
                }
                self.pending = None;
                match &self.nodes(level)[index].kind {
                    apps::Kind::Run(command) => (Vec::new(), Some(Action::Run(command.clone()))),
                    apps::Kind::Pick(setting) => (Vec::new(), Some(Action::Set(setting.clone()))),
                    apps::Kind::Group(_) => (self.open_row(theme, icons, level, index), None),
                }
            }
            None => (Vec::new(), None),
        }
    }

    /// A key while the menu is open, as on XP: Up and Down move the
    /// highlight in a column or a cascade, Left and Right go between the
    /// columns and into and out of the cascades, a letter goes to the next
    /// entry that begins with it, Return acts, and Escape
    /// closes the innermost cascade, then the menu.
    /// Back to the entry of the cascade.
    pub fn key(&mut self, theme: &mut Theme, icons: &mut Icons, key: &str) -> Key<Action> {
        let Some(level) = self.cascades.iter().rposition(|c| c.hovered.is_some()) else {
            return self.entry_key(theme, icons, key);
        };
        let count = self.cascades[level].count;
        let current = self.cascades[level].hovered.unwrap_or(0);
        match key {
            "Home" | "End" => {
                let row = if key == "Home" { 0 } else { count - 1 };
                Key::Commands(self.mark_row(theme, level, row))
            }
            "Down" | "Up" => {
                let next = wrap(current, key == "Down", count);
                Key::Commands(self.mark_row(theme, level, next))
            }
            "Right" | "Return" | "KP_Enter" | "space" => match &self.nodes(level)[current].kind {
                apps::Kind::Group(_) => {
                    let mut commands = self.open_row(theme, icons, level, current);
                    commands.extend(self.relight(theme, level + 1, |c| c.hovered = Some(0)));
                    Key::Commands(commands)
                }
                _ if key == "Right" => Key::Commands(Vec::new()),
                apps::Kind::Run(command) => Key::Act(Action::Run(command.clone())),
                apps::Kind::Pick(setting) => Key::Act(Action::Set(setting.clone())),
            },
            "Left" | "Escape" => {
                let mut commands = self.close_from(theme, level);
                if level == 0 {
                    let old = self.hovered.replace(self.root);
                    commands.extend(old.map(|i| self.look(theme, i)));
                    commands.push(self.look(theme, self.root));
                } else {
                    commands.extend(self.relight(theme, level - 1, |_| {}));
                }
                Key::Commands(commands)
            }
            _ => {
                let titles = self.nodes(level).iter().map(|n| n.title.as_str());
                let next = begins(titles, key, Some(current));
                let mark = |row| self.mark_row(theme, level, row);
                Key::Commands(next.map(mark).unwrap_or_default())
            }
        }
    }

    /// Marks a row by key. A cascade that the pointer opened beyond it
    /// closes: it belongs to another row.
    fn mark_row(&mut self, theme: &mut Theme, level: usize, row: usize) -> Vec<Command> {
        let mut commands = self.close_from(theme, level + 1);
        commands.extend(self.relight(theme, level, |c| c.hovered = Some(row)));
        commands
    }

    /// A key on the entries of the two columns.
    /// A cascade that the pointer opened closes first.
    /// &Log Off and T&urn Off Computer, as on XP: where an entry begins
    /// with the letter, the letter goes there.
    /// The entry of the other column nearest in height.
    fn entry_key(&mut self, theme: &mut Theme, icons: &mut Icons, key: &str) -> Key<Action> {
        let target = match (key, self.hovered) {
            ("Escape", _) => {
                return match self.cascades.len().checked_sub(1) {
                    Some(innermost) => Key::Commands(self.close_from(theme, innermost)),
                    None => Key::Close,
                };
            }
            ("Down" | "Up", None) => self.column(true).first().copied(),
            ("Home" | "End", Some(i)) => {
                let column = self.column(self.entries[i].rect[0] < LEFT);
                if key == "Home" {
                    column.first()
                } else {
                    column.last()
                }
                .copied()
            }
            ("Down" | "Up", Some(i)) => {
                let column = self.column(self.entries[i].rect[0] < LEFT);
                let at = column.iter().position(|&j| j == i).unwrap_or(0);
                Some(column[wrap(at, key == "Down", column.len())])
            }
            ("Right" | "Return" | "KP_Enter" | "space", Some(i)) if self.entries[i].cascade => {
                let mut commands = self.open_root(theme, icons, i);
                commands.extend(self.relight(theme, 0, |c| c.hovered = Some(0)));
                return Key::Commands(commands);
            }
            ("Return" | "KP_Enter" | "space", Some(i)) => {
                return Key::Act(self.entries[i].action.clone());
            }
            ("Left" | "Right", Some(i)) => {
                let [x, y, ..] = self.entries[i].rect;
                self.column(x >= LEFT)
                    .into_iter()
                    .min_by_key(|&j| (self.entries[j].rect[1] - y).abs())
            }
            _ => match (self.entry_that_begins(key), key) {
                (None, "l" | "L") => return Key::Act(Action::LogOff),
                (None, "u" | "U") => return Key::Act(Action::TurnOff),
                (found, _) => found,
            },
        };
        let Some(target) = target else {
            return Key::Commands(Vec::new());
        };
        let mut commands = self.close_from(theme, 0);
        let old = self.hovered.replace(target);
        commands.extend(old.map(|i| self.look(theme, i)));
        commands.push(self.look(theme, target));
        Key::Commands(commands)
    }

    /// The next entry after the highlight, down the left column and then
    /// the right one, that begins with the letter `key`.
    fn entry_that_begins(&self, key: &str) -> Option<usize> {
        let both = [self.column(true), self.column(false)].concat();
        let current = both.iter().position(|&i| Some(i) == self.hovered);
        let titles = both.iter().map(|&i| self.entries[i].title.as_str());
        begins(titles, key, current).map(|k| both[k])
    }

    /// The entries of the left or the right column, from the top, that the
    /// arrow keys walk: Log Off and Turn Off take no part, as on XP.
    fn column(&self, left: bool) -> Vec<usize> {
        let mut column: Vec<usize> = (0..self.entries.len())
            .filter(|&j| {
                let e = &self.entries[j];
                e.kind != Kind::Footer && (e.rect[0] < LEFT) == left
            })
            .collect();
        column.sort_by_key(|&j| self.entries[j].rect[1]);
        column
    }

    /// The entries of the cascade of a level.
    fn nodes(&self, level: usize) -> &[Node] {
        let mut nodes = if self.entries[self.root].kind == Kind::AllPrograms {
            &self.programs[..]
        } else {
            &self.control[..]
        };
        for cascade in &self.cascades[..level] {
            match cascade.open.map(|i| &nodes[i].kind) {
                Some(apps::Kind::Group(children)) => nodes = children,
                _ => return &[],
            }
        }
        nodes
    }

    /// Opens the cascade of All Programs or of the Control Panel, unless
    /// it is open, and closes the other one. All Programs grows up from its
    /// green arrow, over the right column, as on XP; the Control Panel opens
    /// beside the menu, level with its row, as if the menu had the shadow
    /// of a cascade.
    fn open_root(&mut self, theme: &mut Theme, icons: &mut Icons, index: usize) -> Vec<Command> {
        if self.root == index && !self.cascades.is_empty() {
            return Vec::new();
        }
        let mut commands = self.close_from(theme, 0);
        self.root = index;
        let [x, y, w, h] = self.entries[index].rect;
        let row = [self.origin[0] + x, self.origin[1] + y, w, h];
        let parent = (self.entries[index].kind != Kind::AllPrograms).then(|| {
            let shadow = self.margins.shadow();
            [self.origin[0], self.origin[1], WIDTH + shadow, self.height]
        });
        commands.extend(self.open_cascade(theme, icons, row, parent));
        commands.push(self.look(theme, index));
        commands
    }

    /// The pointer rests on a row or clicked it: a group opens its
    /// cascade, a program closes the cascades of other groups.
    fn open_row(
        &mut self,
        theme: &mut Theme,
        icons: &mut Icons,
        level: usize,
        index: usize,
    ) -> Vec<Command> {
        let group = matches!(self.nodes(level)[index].kind, apps::Kind::Group(_));
        if !group {
            return self.close_from(theme, level + 1);
        }
        if self.cascades[level].open == Some(index) {
            return Vec::new();
        }
        let mut commands = self.close_from(theme, level + 1);
        commands.extend(self.relight(theme, level, |c| c.open = Some(index)));
        let parent = &self.cascades[level];
        let (row, rect) = (parent.row(index), parent.rect);
        commands.extend(self.open_cascade(theme, icons, row, Some(rect)));
        commands
    }

    /// Opens the next cascade beside a row of the menu or of a cascade.
    fn open_cascade(
        &mut self,
        theme: &mut Theme,
        icons: &mut Icons,
        row: Rect,
        parent: Option<Rect>,
    ) -> Vec<Command> {
        let level = self.cascades.len();
        let nodes = self.nodes(level);
        let widths: Vec<f64> = nodes
            .iter()
            .map(|n| theme.text_width(&n.title, Font::Ui))
            .collect();
        let mut cascade = Cascade::new(level, &widths, self.margins, [row, self.area], parent);
        cascade.icons = nodes
            .iter()
            .map(|n| match n.kind {
                apps::Kind::Run(_) => program_art(icons, &n.icon),
                _ => icons.find(&n.icon),
            })
            .collect();
        let rows: Vec<Row<'_>> = nodes
            .iter()
            .zip(&cascade.icons)
            .map(|(n, icon)| row_of(n, icon.as_deref()))
            .collect();
        let commands = cascade.create(theme, &self.parent, &rows);
        self.cascades.push(cascade);
        commands
    }

    /// Closes the cascades from a level on.
    fn close_from(&mut self, theme: &mut Theme, level: usize) -> Vec<Command> {
        if self.cascades.len() <= level {
            return Vec::new();
        }
        let commands: Vec<Command> = self.cascades.drain(level..).map(|c| c.remove()).collect();
        if matches!(self.pressed, Some(Press::Row(l, _)) if l >= level) {
            self.pressed = None;
        }
        if matches!(self.pending, Some((_, Press::Row(l, _))) if l >= level) {
            self.pending = None;
        }
        let mut commands = commands;
        match level.checked_sub(1) {
            None => commands.push(self.look(theme, self.root)),
            Some(parent) => commands.extend(self.relight(theme, parent, |c| c.open = None)),
        }
        commands
    }

    /// Changes the pointer or the open row of a cascade, and updates the
    /// rows whose highlight changes.
    fn relight(
        &mut self,
        theme: &mut Theme,
        level: usize,
        change: impl FnOnce(&mut Cascade),
    ) -> Vec<Command> {
        let Some(cascade) = self.cascades.get_mut(level) else {
            return Vec::new();
        };
        let old = (cascade.hovered, cascade.open);
        change(cascade);
        let new = (cascade.hovered, cascade.open);
        let mut rows: Vec<usize> = [old.0, old.1, new.0, new.1].into_iter().flatten().collect();
        rows.sort_unstable();
        rows.dedup();
        let nodes = self.nodes(level);
        let cascade = &self.cascades[level];
        rows.into_iter()
            .filter(|i| cascade::lit(old.0, old.1, *i) != cascade.lit(*i))
            .map(|i| {
                let row = row_of(&nodes[i], cascade.icons[i].as_deref());
                cascade.relook(theme, i, &row)
            })
            .collect()
    }

    /// The look of an entry: highlighted under the pointer, while down,
    /// and while its cascade is open and the pointer is on no other entry.
    fn look(&self, theme: &mut Theme, index: usize) -> Command {
        let entry = &self.entries[index];
        let lit = self.hovered == Some(index)
            || self.pressed == Some(Press::Entry(index))
            || (self.root == index && !self.cascades.is_empty() && self.hovered.is_none());
        Command::Update {
            id: item_id(index),
            props: PropsUpdate {
                image: Some(theme.render(&picture(theme, entry, lit))),
                ..PropsUpdate::default()
            },
        }
    }
}

/// What a row of a cascade shows for an entry of All Programs.
fn row_of<'a>(node: &'a Node, icon: Option<&'a Path>) -> Row<'a> {
    Row {
        title: &node.title,
        icon,
        group: matches!(node.kind, apps::Kind::Group(_)),
    }
}

fn inside([x, y, w, h]: Rect, [px, py]: [f64; 2]) -> bool {
    (f64::from(x)..f64::from(x + w)).contains(&px) && (f64::from(y)..f64::from(y + h)).contains(&py)
}

/// The icon of a program, but only art that fills its square: a PNG file
/// whose ink is under 60 % of its side, or whose marks cover under 12 % of
/// it, is a fragment, and the program gets the generic icon of the theme
/// instead.
pub fn program_art(icons: &mut Icons, name: &str) -> Option<PathBuf> {
    let found = icons.program(name);
    if !found.as_deref().is_some_and(is_fragment) {
        return found;
    }
    icons.find("application-x-executable").or(found)
}

/// Whether a file is a PNG that is a fragment of an icon.
#[must_use]
pub fn is_fragment(path: &Path) -> bool {
    path.extension().is_some_and(|e| e == "png")
        && ink_of(path).is_some_and(|(side, marks)| side < 0.6 || marks < 0.12)
}

/// The larger side of the ink of a PNG file as a share of its larger side,
/// and the share of its pixels that are marks: not clear and not white (in
/// a premultiplied pixel white has all channels at its alpha).
fn ink_of(path: &Path) -> Option<(f64, f64)> {
    let image = resvg::tiny_skia::Pixmap::load_png(path).ok()?;
    let mut found: Option<[u32; 4]> = None;
    let mut marks = 0u32;
    for y in 0..image.height() {
        for x in 0..image.width() {
            let Some(p) = image.pixel(x, y).filter(|p| p.alpha() > 40) else {
                continue;
            };
            found = Some(found.map_or([x, y, x, y], |f| {
                [f[0].min(x), f[1].min(y), f[2].max(x), f[3].max(y)]
            }));
            if p.red().min(p.green()).min(p.blue()) < p.alpha().saturating_sub(20) {
                marks += 1;
            }
        }
    }
    let [x0, y0, x1, y1] = found?;
    let side = f64::from(image.width().max(image.height()));
    Some((
        f64::from((x1 - x0 + 1).max(y1 - y0 + 1)) / side,
        f64::from(marks) / (f64::from(image.width()) * f64::from(image.height())),
    ))
}

/// The programs of the left column, below each other: the terminal of
/// the settings first.
fn programs(start: &Start, icons: &mut Icons, extra: &[&Node], count: usize) -> Vec<Entry> {
    let top = HEADER + 1 + 5;
    let rows = rows_of(start.settings.icons);
    let pinned = [
        (
            "Terminal",
            "Type commands",
            start.terminal.clone(),
            icons.program("utilities-terminal"),
        ),
        (
            "Chat with a helper",
            "Ask in your words",
            HELPER_PROGRAM.to_owned(),
            icons
                .first_sized(
                    &[HELPER_PROGRAM, "user-available", "dialog-information"],
                    32,
                )
                .or_else(|| icons.program("")),
        ),
    ];
    let mut entries: Vec<Entry> = pinned
        .into_iter()
        .zip(0..)
        .map(|((title, subtitle, command, icon), i)| Entry {
            title: title.into(),
            subtitle: Some(subtitle.into()),
            icon,
            bold: true,
            kind: Kind::Program,
            action: Action::Run(command),
            cascade: false,
            side: rows.side,
            rect: [FRAME + 2, top + i * rows.pinned, LEFT - 4, rows.pinned],
        })
        .collect();
    let recent = top + 2 * rows.pinned + SEPARATOR;
    let listed = (start.programs.iter())
        .map(|p| (&p.title, &p.icon, p.command.clone()))
        .take(count);
    let filled = extra.iter().map(|node| {
        let command = match &node.kind {
            apps::Kind::Run(command) => command.clone(),
            _ => String::new(),
        };
        (&node.title, &node.icon, command)
    });
    let all = listed.chain(filled).zip(0..);
    entries.extend(all.map(|((title, icon, command), i)| Entry {
        title: title.clone(),
        subtitle: None,
        icon: program_art(icons, icon),
        bold: false,
        kind: Kind::Program,
        action: Action::Run(command),
        cascade: false,
        side: rows.side,
        rect: [FRAME + 2, recent + i * rows.program, LEFT - 4, rows.program],
    }));
    entries
}

/// The programs of the desktop files that fill the left column when the
/// settings list too few for it to reach the height of the right one:
/// Notepad, the plain text editor, then the first programs of All
/// Programs, none that the settings list.
fn fill_pool<'a>(start: &Start, apps: &'a [Node], emulators: &[String]) -> Vec<&'a Node> {
    fn flatten<'a>(nodes: &'a [Node], out: &mut Vec<&'a Node>) {
        for node in nodes {
            match &node.kind {
                apps::Kind::Group(inner) => flatten(inner, out),
                apps::Kind::Run(_) => out.push(node),
                apps::Kind::Pick(_) => {}
            }
        }
    }
    let mut pool = Vec::new();
    flatten(apps, &mut pool);
    pool.retain(|n| {
        !start.programs.iter().any(|p| p.title == n.title)
            && !emulators.contains(&n.title)
            && (n.title == apps::NOTEPAD || pinnable(n, &start.terminal))
    });
    pool.sort_by_key(|n| n.title != apps::NOTEPAD);
    pool
}

/// Whether a program of the desktop files fits the left column: it does
/// not run in the terminal (its command begins with that of the terminal) and its
/// title has no raw suffix, a setting such as "(color depth=q16)"; a
/// title with a plain bracket, "Calculator (GNOME)", fits.
fn pinnable(node: &Node, terminal: &str) -> bool {
    use chora_kit::desktop_entry::without_folder;
    let in_terminal = chora_kit::terminal::running(terminal, "");
    let runs_in_terminal = matches!(&node.kind, apps::Kind::Run(c)
        if without_folder(c).starts_with(&in_terminal));
    let raw = node
        .title
        .rsplit_once('(')
        .is_some_and(|(_, suffix)| suffix.contains('='));
    !runs_in_terminal && !raw
}

/// The name that the header shows: the full name of the account, else its
/// login name.
fn account_name() -> String {
    let login = std::env::var("USER")
        .or_else(|_| std::env::var("LOGNAME"))
        .unwrap_or_else(|_| "User".into());
    let passwd = std::fs::read_to_string("/etc/passwd").unwrap_or_default();
    full_name(&passwd, &login).unwrap_or(login)
}

/// The first field of the comment of an account in the text of
/// `/etc/passwd`, when it is not empty.
fn full_name(passwd: &str, login: &str) -> Option<String> {
    let line = passwd
        .lines()
        .find(|l| l.split(':').next() == Some(login))?;
    let gecos = line.split(':').nth(4)?;
    let name = gecos.split(',').next()?.trim();
    (!name.is_empty()).then(|| name.to_string())
}

/// The places of the right column that the settings show; `None` is a
/// separator, drawn between two places only.
///
/// The user directories, else the folders of XP's names in the home
/// directory.
///
/// A cascade, as with XP's "Display as a menu".
fn places(start: &Start, icons: &mut Icons) -> Vec<Entry> {
    let open = |dir: &Path| Action::Run(chora_kit::shared::open_with(&start.file_manager, dir));
    let home = chora_scene::paths::home().unwrap_or_else(|| "/".into());
    let folder = |var: &str, name: &str| {
        open(&chora_kit::xdg::user_dir(var).unwrap_or_else(|| home.join(name)))
    };
    let run = |command: &str| Action::Run(command.into());
    let control = Action::Set(Setting::Panel);
    let list = [
        Some((
            Place::Documents,
            folder("DOCUMENTS", ""),
            "folder-documents",
            true,
        )),
        Some((
            Place::Pictures,
            folder("PICTURES", "Pictures"),
            "folder-pictures",
            true,
        )),
        Some((Place::Music, folder("MUSIC", "Music"), "folder-music", true)),
        Some((Place::Computer, open(Path::new("/")), "computer", true)),
        None,
        Some((Place::ControlPanel, control, "preferences-system", false)),
        None,
        Some((Place::Help, Action::Help, "help-browser", false)),
        Some((Place::Search, open(&home), "system-search", false)),
        Some((Place::Run, run(&start.launcher), "system-run", false)),
    ];
    let mut y = HEADER + 1 + 5;
    let mut entries = Vec::new();
    let mut gap = 0;
    for item in list {
        let Some((place, action, icon, bold)) = item else {
            gap = if entries.is_empty() { 0 } else { SEPARATOR };
            continue;
        };
        if start.settings.hidden.contains(&place) {
            continue;
        }
        y += std::mem::take(&mut gap);
        entries.push(Entry {
            title: place.title().into(),
            subtitle: None,
            icon: icons.find(icon),
            bold,
            kind: Kind::Place,
            action,
            cascade: place == Place::ControlPanel && start.settings.control_menu(),
            side: LARGE_PLACE,
            rect: [
                FRAME + LEFT + 1 + 2,
                y,
                WIDTH - LEFT - 2 * FRAME - 5,
                PLACE_ROW,
            ],
        });
        y += PLACE_ROW;
    }
    entries
}

/// The separators of the right column: where a row of places skips a
/// separator's height.
fn place_separators(places: &[Entry], top: i32) -> Vec<Rect> {
    let mut y = top + 5;
    let mut out = Vec::new();
    for entry in places {
        if entry.rect[1] > y {
            out.push([
                FRAME + LEFT + 1 + 2,
                y,
                WIDTH - LEFT - 2 * FRAME - 5,
                SEPARATOR,
            ]);
        }
        y = entry.rect[1] + entry.rect[3];
    }
    out
}

/// The line of XP in the middle of the separator `rect`: over the whole
/// width of its column, fading out to both ends.
fn separator(index: usize, [x, y, w, h]: Rect) -> String {
    let color = if x < LEFT { "#c8c5bd" } else { "#87b3e2" };
    let y = y + h / 2;
    format!(
        r#"<linearGradient id="line{index}"><stop offset="0" stop-color="{color}" stop-opacity="0"/><stop offset="0.25" stop-color="{color}"/><stop offset="0.75" stop-color="{color}"/><stop offset="1" stop-color="{color}" stop-opacity="0"/></linearGradient><rect x="{x}" y="{y}" width="{w}" height="1" fill="url(#line{index})"/>"#
    )
}

/// The height of the columns: the higher of both.
fn body_height(programs: &[Entry], places: &[Entry]) -> i32 {
    left_height(programs).max(right_height(places))
}

fn bottom(entries: &[Entry]) -> i32 {
    entries
        .iter()
        .map(|e| e.rect[1] + e.rect[3])
        .max()
        .unwrap_or(0)
        - HEADER
        - 1
}

/// The left column ends with a separator and All Programs.
fn left_height(programs: &[Entry]) -> i32 {
    bottom(programs) + SEPARATOR + 2 + ALL_PROGRAMS + 6
}

fn right_height(places: &[Entry]) -> i32 {
    bottom(places) + 6
}

/// Log Off and Turn Off Computer at the right of the footer, as XP SP2 has them.
fn footer(theme: &Theme, height: i32) -> Vec<Entry> {
    let y = height - FOOTER + 4;
    let mut right = WIDTH - 5;
    let mut button = |title: &str, icon: &str, action| {
        let (pad, side) = (icon_pad(Kind::Footer), LARGE_PLACE);
        let text = theme.text_pixels(title, Font::Ui);
        let w = pad + side + 6 + text + 6;
        right -= w;
        let rect = [right, y, w, 30];
        right -= 4;
        Entry {
            title: title.into(),
            subtitle: None,
            icon: Some(theme.path(icon)),
            bold: false,
            kind: Kind::Footer,
            action,
            cascade: false,
            side,
            rect,
        }
    };
    let turn_off = button("Turn Off Computer", "winxp/turn-off.svg", Action::TurnOff);
    let log_off = button("Log Off", "winxp/log-off.svg", Action::LogOff);
    vec![log_off, turn_off]
}

/// The header of the menu: XP's blue band with the picture of the user in
/// a square tile of 48 pixels, a ring of 2 pixels white all round.
fn header_art(theme: &Theme, face: Option<&Path>, height: i32) -> Picture {
    let picture = Picture::new(WIDTH, height).element(
        sheets::WINXP,
        "startmenu-header",
        [0, 0, WIDTH, height],
    );
    match face {
        None => picture.file(&theme.path("winxp/user.svg"), [TILE_X, TILE_Y, TILE, TILE]),
        Some(face) => picture
            .file(face, [TILE_X + 2, TILE_Y + 2, TILE - 4, TILE - 4])
            .svg(format!(
                r##"<rect x="{}" y="{}" width="{}" height="{}" rx="4" fill="none" stroke="#ffffff" stroke-width="2"/>"##,
                TILE_X + 1,
                TILE_Y + 1,
                TILE - 2,
                TILE - 2
            )),
    }
}

/// The picture of an entry, normal or highlighted.
fn picture(theme: &Theme, entry: &Entry, down: bool) -> Picture {
    let [_, _, _, h] = entry.rect;
    let mut picture = background(entry, down);
    if entry.kind == Kind::AllPrograms {
        return all_programs(theme, picture, entry, down);
    }
    let (pad, icon_size) = (icon_pad(entry.kind), entry.side);
    if let Some(icon) = &entry.icon {
        picture = picture.file(icon, [pad, (h - icon_size) / 2, icon_size, icon_size]);
    }
    let (x, width) = text_box(entry);
    if entry.cascade {
        picture = cascade::arrow(theme, picture, down);
    }
    let color = text_color(entry.kind, down);
    let font = if entry.bold { Font::UiBold } else { Font::Ui };
    match &entry.subtitle {
        Some(sub) => picture
            .text(Text::new(&entry.title, font, color, [x, 2, width, h / 2]))
            .text(Text::new(
                sub,
                Font::Ui,
                subtitle_color(down),
                [x, h / 2 - 2, width, h / 2],
            )),
        None => picture.text(Text::new(&entry.title, font, color, [x, 0, width, h])),
    }
}

/// The left pad of the icon of an entry.
const fn icon_pad(kind: Kind) -> i32 {
    match kind {
        Kind::Program => 3,
        Kind::Place | Kind::AllPrograms | Kind::Footer => 5,
    }
}

/// The rows of the left column for a size of the icons.
struct Rows {
    /// The height of a program.
    program: i32,
    /// The height of the terminal and of the chat, with two lines.
    pinned: i32,
    /// The side of an icon.
    side: i32,
}

const fn rows_of(icons: settings::Icons) -> Rows {
    match icons {
        settings::Icons::Large => Rows {
            program: 40,
            pinned: 40,
            side: 32,
        },
        settings::Icons::Small => Rows {
            program: 22,
            pinned: 30,
            side: 16,
        },
    }
}

/// How many programs a menu of a height has room for, up to the number of
/// the settings.
#[must_use]
pub fn room(settings: &settings::Settings, height: i32) -> usize {
    let rows = rows_of(settings.icons);
    let pinned = 5 + 2 * rows.pinned + SEPARATOR;
    let rest = HEADER + 1 + pinned + SEPARATOR + 2 + ALL_PROGRAMS + 6 + 1 + FOOTER;
    let fit = (height - rest).max(0) / rows.program;
    usize::try_from(settings.count.min(fit.unsigned_abs())).unwrap_or(0)
}

/// Where the text of an entry starts and how wide the row leaves it.
fn text_box(entry: &Entry) -> (i32, i32) {
    let (pad, icon_size) = (icon_pad(entry.kind), entry.side);
    let x = pad + icon_size + if entry.kind == Kind::Footer { 6 } else { 3 };
    let arrow = if entry.cascade { 12 } else { 0 };
    (x, entry.rect[2] - x - 4 - arrow)
}

/// An empty entry, or its highlight.
fn background(entry: &Entry, down: bool) -> Picture {
    let [_, _, w, h] = entry.rect;
    let picture = Picture::new(w, h);
    match (down, entry.kind) {
        (false, _) => picture,
        (true, Kind::Footer) => {
            picture.frame(sheets::WINXP, "startmenu-footer-pressed", [0, 0, w, h])
        }
        (true, _) => picture.frame(sheets::WINXP, "menu-highlight", [0, 0, w, h]),
    }
}

/// "All Programs" and XP's green arrow, centered together, 18 pixels
/// apart.
fn all_programs(theme: &Theme, picture: Picture, entry: &Entry, down: bool) -> Picture {
    let [_, _, w, h] = entry.rect;
    let arrow = theme
        .size(sheets::WINXP, "startmenu-allprograms-arrow")
        .unwrap_or([17, 22]);
    let label = theme.text_pixels(&entry.title, Font::UiBold);
    let x = (w - label - 18 - arrow[0]) / 2;
    let color = text_color(entry.kind, down);
    picture
        .text(Text::new(
            &entry.title,
            Font::UiBold,
            color,
            [x, 0, label + 2, h],
        ))
        .element(
            sheets::WINXP,
            "startmenu-allprograms-arrow",
            [x + label + 18, (h - arrow[1]) / 2, arrow[0], arrow[1]],
        )
}

fn text_color(kind: Kind, down: bool) -> [u8; 4] {
    match (kind, down) {
        (Kind::Footer, _) | (_, true) => [255, 255, 255, 255],
        (Kind::Program | Kind::AllPrograms, false) => [0, 0, 0, 255],
        (Kind::Place, false) => [0, 19, 107, 255],
    }
}

fn subtitle_color(down: bool) -> [u8; 4] {
    if down {
        [255, 255, 255, 255]
    } else {
        [112, 112, 112, 255]
    }
}

fn item_id(index: usize) -> String {
    format!("xp-item-{index}")
}

fn item_index(node: &str) -> Option<usize> {
    node.strip_prefix("xp-item-")?.parse().ok()
}

/// The next of `titles` after `current`, round to the first again, that
/// begins with the letter `key`; none for a key that is no letter.
fn begins<'a>(
    titles: impl Iterator<Item = &'a str>,
    key: &str,
    current: Option<usize>,
) -> Option<usize> {
    let mut letters = key.chars().flat_map(char::to_lowercase);
    let (letter, None) = (letters.next()?, letters.next()) else {
        return None;
    };
    let begin = |title: &str| title.chars().flat_map(char::to_lowercase).next() == Some(letter);
    let found: Vec<usize> = (titles.enumerate())
        .filter_map(|(i, title)| begin(title).then_some(i))
        .collect();
    let after = |i: &&usize| current.is_some_and(|c| **i > c);
    (found.iter().find(after)).or(found.first()).copied()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Program;

    /// The settings of XP without a program.
    fn config() -> Start {
        Start {
            programs: Vec::new(),
            settings: settings::Settings {
                icons: settings::Icons::Large,
                count: 6,
                open_on_hover: true,
                control_panel: crate::settings::Shape::Menu,
                hidden: [].into(),
            },
            terminal: "kitty".into(),
            launcher: "fuzzel".into(),
            file_manager: "thunar".into(),
            editor: None,
        }
    }

    #[test]
    fn the_columns_have_the_height_of_xp() {
        let mut icons = sheets::tests::icons();
        let programs = programs(&config(), &mut icons, &[], 6);
        assert_eq!(programs[0].action, Action::Run("kitty".into()));
        let places = places(&config(), &mut icons);
        assert!(body_height(&programs, &places) < 330);
        assert_eq!(place_separators(&places, HEADER + 1).len(), 2);
        let cascades: Vec<&str> = places
            .iter()
            .filter(|e| e.cascade)
            .map(|e| e.title.as_str())
            .collect();
        assert_eq!(cascades, ["Control Panel"]);
    }

    const WHITE: [u8; 3] = [255, 255, 255];
    const FIGURE: [u8; 3] = [0x3b, 0x6f, 0xd0];

    fn near(a: [u8; 3], b: [u8; 3]) -> bool {
        a.iter().zip(b).all(|(x, y)| x.abs_diff(y) < 24)
    }

    #[test]
    fn the_user_tile_is_one_square_with_an_equal_ring_and_a_centred_figure() {
        let (mut theme, cache) = crate::sheets::tests::theme("tile");
        let art = header_art(&theme, None, 57);
        let image = crate::sheets::tests::draw(&mut theme, &art);
        let at = |x, y| crate::sheets::tests::rgb(&image, x, y);
        for y in 4..50 {
            for x in TILE_X + TILE + 2..TILE_X + TILE + 14 {
                assert!(
                    near(at(x, y), at(120, y)),
                    "{x},{y} beside the tile is {:?}, the band is {:?}",
                    at(x, y),
                    at(120, y)
                );
            }
        }
        let mid = TILE_Y + TILE / 2;
        let left = (TILE_X..TILE_X + 6)
            .filter(|x| near(at(*x, mid), WHITE))
            .count();
        let right = (TILE_X + TILE - 6..TILE_X + TILE)
            .filter(|x| near(at(*x, mid), WHITE))
            .count();
        let col = TILE_X + TILE / 2;
        let top = (TILE_Y..TILE_Y + 6)
            .filter(|y| near(at(col, *y), WHITE))
            .count();
        let bottom = (TILE_Y + TILE - 6..TILE_Y + TILE)
            .filter(|y| near(at(col, *y), WHITE))
            .count();
        assert_eq!([left, right, top, bottom], [2, 2, 2, 2]);
        let ink: Vec<[i32; 2]> = (TILE_Y + 2..TILE_Y + TILE - 2)
            .flat_map(|y| (TILE_X + 2..TILE_X + TILE - 2).map(move |x| [x, y]))
            .filter(|[x, y]| near(at(*x, *y), FIGURE))
            .collect();
        let min_x = ink.iter().map(|p| p[0]).min().expect("a figure");
        let max_x = ink.iter().map(|p| p[0]).max().expect("a figure");
        let min_y = ink.iter().map(|p| p[1]).min().expect("a figure");
        assert!(
            ((min_x - TILE_X - 2) - (TILE_X + TILE - 3 - max_x)).abs() <= 1,
            "the figure is off centre: {min_x}..{max_x}"
        );
        assert!(
            min_y - TILE_Y - 2 >= 5,
            "the head is {} px from the ring",
            min_y - TILE_Y - 2
        );
        let _ = std::fs::remove_dir_all(cache);
    }

    fn with_programs(n: usize) -> Start {
        let mut config = config();
        config.programs = (0..n)
            .map(|i| Program {
                title: format!("Notes {i}"),
                command: format!("chora-notes-{i}"),
                icon: String::new(),
            })
            .collect();
        config
    }

    #[test]
    fn the_pinned_rows_have_plain_subtitles_and_the_recent_rows_none() {
        let mut icons = sheets::tests::icons();
        let config = with_programs(3);
        let programs = programs(&config, &mut icons, &[], 6);
        assert_eq!(programs[0].title, "Terminal");
        assert_eq!(programs[1].title, "Chat with a helper");
        assert_eq!(programs[1].action, Action::Run(HELPER_PROGRAM.into()));
        let commands: Vec<String> = programs
            .iter()
            .filter_map(|e| match &e.action {
                Action::Run(c) => Some(c.clone()),
                _ => None,
            })
            .collect();
        for entry in &programs {
            if let Some(sub) = &entry.subtitle {
                assert!(!commands.contains(sub), "{sub} is a command");
                assert_eq!(entry.rect[3], 40);
            }
        }
        assert!(
            programs[2..]
                .iter()
                .all(|e| e.subtitle.is_none() && !e.bold)
        );
        assert!(programs[2..].iter().all(|e| e.rect[3] == 40));
    }

    #[test]
    fn the_menu_has_no_filler_when_the_left_column_is_the_taller() {
        let mut icons = sheets::tests::icons();
        let config = with_programs(4);
        let programs = programs(&config, &mut icons, &[], 6);
        let places = places(&config, &mut icons);
        let top = HEADER + 1;
        let body = body_height(&programs, &places);
        let last = programs
            .iter()
            .map(|e| e.rect[1] + e.rect[3])
            .max()
            .unwrap();
        let all = top + body - 6 - ALL_PROGRAMS;
        assert!(all - last <= SEPARATOR + 2 + 12, "{} px", all - last);
    }

    fn app(title: &str) -> Node {
        Node {
            title: title.into(),
            icon: String::new(),
            kind: apps::Kind::Run(format!("run-{title}")),
        }
    }

    #[test]
    fn notepad_is_the_first_program_below_the_pinned_rows() {
        let (theme, cache) = crate::sheets::tests::theme("startmenu-notepad");
        let mut icons = sheets::tests::icons();
        let apps: Vec<Node> = vec![
            Node {
                title: "Accessories".into(),
                icon: String::new(),
                kind: apps::Kind::Group(vec![app("Calc"), app(apps::NOTEPAD), app("Zip")]),
            },
            app("Loose"),
        ];
        let menu = Menu::new(&config(), apps, &theme, &mut icons, 770);
        assert_eq!(menu.entries[2].title, "Notepad");
        assert_eq!(menu.entries[2].kind, Kind::Program);
        assert_eq!(menu.entries[2].action, Action::Run("run-Notepad".into()));
        let named = |command: &str| menu.program_name(&Action::Run(command.into()));
        assert_eq!(named("run-Calc").as_deref(), Some("Calc"));
        assert_eq!(named("fuzzel"), None, "Run... is no program");
        assert_eq!(menu.entries[3].title, "Calc");
        let _ = std::fs::remove_dir_all(cache);
    }

    /// DB8: only a program that the terminal runs is left out (not one
    /// whose command starts with the same letters), and only a raw suffix
    /// (a setting, as in "(color depth=q16)") is, not every bracket.
    #[test]
    fn the_fill_leaves_out_what_is_raw_and_nothing_else() {
        let run = |title: &str, command: &str| Node {
            title: title.into(),
            icon: String::new(),
            kind: apps::Kind::Run(command.into()),
        };
        let apps: Vec<Node> = vec![
            run("Kittycad", "kittycad"),
            run("Calculator (GNOME)", "gnome-calculator"),
            run("Vim", "kitty -e vim"),
            run("ImageMagick (color depth=q16)", "display-im6.q16"),
        ];
        let titles: Vec<&str> = fill_pool(&config(), &apps, &[])
            .iter()
            .map(|n| n.title.as_str())
            .collect();
        assert_eq!(titles, ["Kittycad", "Calculator (GNOME)"]);
    }

    #[test]
    fn the_fill_does_not_pin_terminal_programs_or_raw_entries_next_to_notepad() {
        let apps: Vec<Node> = vec![
            app(apps::NOTEPAD),
            app("Calc"),
            Node {
                title: "Vim".into(),
                icon: String::new(),
                kind: apps::Kind::Run("kitty -e vim".into()),
            },
            app("ImageMagick (color depth=q16)"),
        ];
        let titles: Vec<&str> = fill_pool(&config(), &apps, &[])
            .iter()
            .map(|n| n.title.as_str())
            .collect();
        assert_eq!(titles, ["Notepad", "Calc"]);
    }

    /// dj1-17: the left column has the pinned Terminal; the other terminal emulators of the desktop files ("Foot", "Foot Client")
    /// are not pinned under it as raw program names.
    #[test]
    fn the_fill_does_not_pin_another_terminal_emulator_under_the_terminal() {
        let apps: Vec<Node> = vec![app("Foot"), app("Foot Client"), app("Calc")];
        let emulators = vec!["Foot".to_owned(), "Foot Client".to_owned()];
        let titles: Vec<&str> = fill_pool(&config(), &apps, &emulators)
            .iter()
            .map(|n| n.title.as_str())
            .collect();
        assert_eq!(titles, ["Calc"]);
    }

    #[test]
    fn few_programs_are_filled_from_the_desktop_files_so_the_left_column_has_no_gap() {
        let (theme, cache) = crate::sheets::tests::theme("startmenu-fill");
        let mut icons = sheets::tests::icons();
        let apps: Vec<Node> = vec![
            Node {
                title: "Accessories".into(),
                icon: String::new(),
                kind: apps::Kind::Group((0..12).map(|i| app(&format!("App {i}"))).collect()),
            },
            app("Loose"),
        ];
        let menu = Menu::new(&config(), apps, &theme, &mut icons, 770);
        let programs: Vec<&Entry> = menu
            .entries
            .iter()
            .filter(|e| e.kind == Kind::Program)
            .collect();
        assert!(programs.len() > 2, "{} rows", programs.len());
        assert!(programs[2..].iter().all(|e| e.subtitle.is_none()));
        let last = programs
            .iter()
            .map(|e| e.rect[1] + e.rect[3])
            .max()
            .unwrap();
        let all = menu
            .entries
            .iter()
            .find(|e| e.kind == Kind::AllPrograms)
            .unwrap();
        assert!(
            all.rect[1] - last <= SEPARATOR + 2 + 12,
            "{} px",
            all.rect[1] - last
        );
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_first_rows_of_both_columns_stand_a_gap_under_the_header() {
        let (theme, cache) = crate::sheets::tests::theme("startmenu-gap");
        let mut icons = sheets::tests::icons();
        let menu = Menu::new(&with_programs(3), Vec::new(), &theme, &mut icons, 770);
        let header = theme.size(sheets::WINXP, "startmenu-header").unwrap()[1];
        for kind in [Kind::Program, Kind::Place] {
            let first = menu
                .entries
                .iter()
                .filter(|e| e.kind == kind)
                .map(|e| e.rect[1])
                .min()
                .unwrap();
            assert!(
                first >= header + 4,
                "{kind:?} starts at {first}, header {header}"
            );
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn no_entry_of_the_menu_has_a_clipped_text_or_an_icon_of_another_size() {
        let (theme, cache) = crate::sheets::tests::theme("startmenu-audit");
        let mut icons = sheets::tests::icons();
        let menu = Menu::new(&with_programs(6), Vec::new(), &theme, &mut icons, 770);
        let mut found = Vec::new();
        for entry in &menu.entries {
            for down in [false, true] {
                let picture = picture(&theme, entry, down);
                for finding in sheets::tests::icon_size_findings(&picture)
                    .into_iter()
                    .chain(sheets::tests::clipped_text_findings(&theme, &picture))
                {
                    found.push(format!("{}: {finding}", entry.title));
                }
            }
        }
        found.sort();
        found.dedup();
        assert_eq!(found, Vec::<String>::new());
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn a_long_title_ends_inside_its_row_with_an_ellipsis() {
        let (mut theme, cache) = crate::sheets::tests::theme("startmenu-long");
        let mut icons = sheets::tests::icons();
        let mut config = with_programs(3);
        config.programs[0].title = "ImageMagick (color depth and other settings)".into();
        let menu = Menu::new(&config, Vec::new(), &theme, &mut icons, 770);
        let entry = menu
            .entries
            .iter()
            .find(|e| e.title.starts_with("ImageMagick"))
            .expect("the long program");
        let drawn = picture(&theme, entry, false);
        let image = sheets::tests::draw(&mut theme, &drawn);
        let width = image.width();
        let right = (0..image.height())
            .flat_map(|y| (width - 4..width).map(move |x| (x, y)))
            .filter(|(x, y)| image.pixel(*x, *y).is_some_and(|p| p.alpha() > 0))
            .count();
        assert_eq!(right, 0, "ink in the last 4 columns of the row");
        let _ = std::fs::remove_dir_all(cache);
    }

    /// xp-15: a name that the row cuts with an ellipsis has its full name
    /// in a tooltip over the row; a name that fits has none.
    #[test]
    fn a_cut_title_has_its_full_name_for_a_tooltip() {
        let (theme, cache) = crate::sheets::tests::theme("startmenu-cut");
        let mut icons = sheets::tests::icons();
        let mut config = with_programs(3);
        config.programs[0].title = "ImageMagick (color depth=q16) and other settings".into();
        let menu = Menu::new(&config, Vec::new(), &theme, &mut icons, 770);
        let node = |prefix: &str| {
            let i = menu
                .entries
                .iter()
                .position(|e| e.title.starts_with(prefix))
                .unwrap_or_else(|| panic!("no entry {prefix}"));
            format!("xp-item-{i}")
        };
        let (full, row) = menu
            .cut_title(&theme, &node("ImageMagick"))
            .expect("the long name has a tooltip");
        assert_eq!(full, "ImageMagick (color depth=q16) and other settings");
        assert!(row[2] > 0 && row[3] > 0, "{row:?}");
        let short = menu
            .entries
            .iter()
            .position(|e| !e.title.starts_with("ImageMagick"));
        let short = format!("xp-item-{}", short.expect("a short entry"));
        assert_eq!(menu.cut_title(&theme, &short), None, "a name that fits");
        let _ = std::fs::remove_dir_all(cache);
    }

    /// dj2-10, do-6: the footer of XP SP2 has Log Off and Turn Off Computer, nothing else.
    #[test]
    fn the_footer_has_log_off_and_turn_off_computer_only() {
        let (theme, cache) = crate::sheets::tests::theme("startfooter-xp");
        let titles: Vec<String> = footer(&theme, 400).into_iter().map(|e| e.title).collect();
        assert_eq!(titles, ["Log Off", "Turn Off Computer"]);
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The film of 12-23: the buttons of the footer stood in the middle of
    /// it, in boxes far wider than their texts. XP has them at the right.
    #[test]
    fn the_footer_buttons_end_at_the_right_and_are_as_wide_as_their_texts() {
        let (theme, cache) = crate::sheets::tests::theme("startfooter-right");
        let buttons = footer(&theme, 400);
        let [log_off, turn_off] = [&buttons[0].rect, &buttons[1].rect];
        assert_eq!(turn_off[0] + turn_off[2], WIDTH - 5);
        assert_eq!(turn_off[0] - (log_off[0] + log_off[2]), 4);
        for button in &buttons {
            let (_, width) = text_box(button);
            let text = theme.text_width(&button.title, Font::Ui);
            let spare = f64::from(width) - text;
            assert!((0.0..4.0).contains(&spare), "{}: {spare}", button.title);
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The film of 12-23: Search had no icon, and the others were those of a
    /// flat theme. Every row of the menu and the desktop has an icon that
    /// the look draws, where no icon theme of XP is installed.
    #[test]
    fn every_place_has_an_icon_that_the_look_draws() {
        let mut icons = sheets::tests::icons();
        for place in places(&config(), &mut icons) {
            assert!(place.icon.is_some_and(|i| i.is_file()), "{}", place.title);
        }
        for name in ["user-trash", "user-trash-full", "application-x-executable"] {
            assert!(icons.find(name).is_some(), "{name}");
        }
    }

    /// dj2-10: the right column of XP SP2 as far as the plugin has the function: the places, Control
    /// Panel, Help and Support, Search, Run. No Screenshot (Print Screen is a key), no invented entry.
    #[test]
    fn the_right_column_lists_the_entries_of_xp_in_its_order() {
        let mut icons = sheets::tests::icons();
        let titles: Vec<String> = places(&config(), &mut icons)
            .into_iter()
            .map(|e| e.title)
            .collect();
        assert_eq!(
            titles,
            [
                "My Documents",
                "My Pictures",
                "My Music",
                "My Computer",
                "Control Panel",
                "Help and Support",
                "Search",
                "Run...",
            ]
        );
    }

    /// The Control Panel is a link to its window, or a menu of the dialogs.
    #[test]
    fn the_control_panel_is_a_link_or_a_menu() {
        let mut icons = sheets::tests::icons();
        let mut start = config();
        for (shape, menu) in [
            (settings::Shape::Link, false),
            (settings::Shape::Menu, true),
        ] {
            start.settings.control_panel = shape;
            let places = places(&start, &mut icons);
            let entry = places.iter().find(|e| e.title == "Control Panel").unwrap();
            assert_eq!(entry.cascade, menu, "{shape:?}");
            assert_eq!(entry.action, Action::Set(Setting::Panel));
        }
    }

    #[test]
    fn the_right_column_has_help_and_support_above_run() {
        let mut icons = sheets::tests::icons();
        let places = places(&config(), &mut icons);
        let titles: Vec<&str> = places.iter().map(|e| e.title.as_str()).collect();
        let help = titles
            .iter()
            .position(|t| *t == "Help and Support")
            .unwrap();
        assert_eq!(titles[help + 2], "Run...");
        assert_eq!(places[help].action, Action::Help);
    }

    #[test]
    fn the_header_shows_the_full_name_of_the_account() {
        let passwd = "root:x:0:0:root:/root:/bin/bash\nerika:x:1000:1000:Erika Muster,,,:/home/erika:/bin/sh\nplain:x:1001:1001:::/home/plain:/bin/sh\n";
        assert_eq!(full_name(passwd, "erika").as_deref(), Some("Erika Muster"));
        assert_eq!(full_name(passwd, "plain"), None);
        assert_eq!(full_name(passwd, "nobody"), None);
    }

    #[test]
    fn resting_on_the_label_of_the_control_panel_opens_its_cascade_after_400_ms() {
        let (mut theme, cache) = crate::sheets::tests::theme("rest");
        let mut icons = sheets::tests::icons();
        let mut menu = Menu::new(&config(), Vec::new(), &theme, &mut icons, 770);
        menu.control = vec![Node {
            title: "Display".into(),
            icon: String::new(),
            kind: apps::Kind::Run("true".into()),
        }];
        let index = menu
            .entries
            .iter()
            .position(|e| e.title == "Control Panel")
            .unwrap();
        let start = Instant::now();
        menu.hover(&mut theme, &item_id(index), true);
        let due = menu.due().expect("a cascade waits");
        assert!(
            due >= start + Duration::from_millis(400),
            "{:?}",
            due - start
        );
        assert_eq!(menu.rest(&mut theme, &mut icons, start).len(), 0);
        assert!(menu.cascades.is_empty());
        menu.rest(&mut theme, &mut icons, due);
        assert_eq!(menu.cascades.len(), 1);
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn items_parse_their_index() {
        assert_eq!(item_index(&item_id(7)), Some(7));
        assert_eq!(item_index("xp-menu-frame"), None);
        assert!(Menu::owns("xp-item-0") && Menu::owns("xp-menu-frame"));
    }

    fn down_to_all_programs(menu: &mut Menu, theme: &mut Theme, icons: &mut Icons) {
        while menu.entries[menu.hovered.unwrap()].kind != Kind::AllPrograms {
            menu.key(theme, icons, "Down");
        }
    }

    /// Escape closes the cascades one by one, then the menu.
    #[test]
    fn the_keys_walk_the_columns_and_the_cascades() {
        let (mut theme, cache) = crate::sheets::tests::theme("startkeys");
        let mut icons = sheets::tests::icons();
        let run = |title: &str| Node {
            title: title.into(),
            icon: String::new(),
            kind: apps::Kind::Run(title.into()),
        };
        let apps = vec![Node {
            title: "Accessories".into(),
            icon: String::new(),
            kind: apps::Kind::Group(vec![run("calc")]),
        }];
        let mut menu = Menu::new(&config(), apps, &theme, &mut icons, 770);
        let mut key = |menu: &mut Menu, k: &str| menu.key(&mut theme, &mut icons, k);
        key(&mut menu, "Down");
        assert_eq!(menu.entries[menu.hovered.unwrap()].title, "Terminal");
        key(&mut menu, "Down");
        assert_eq!(
            menu.entries[menu.hovered.unwrap()].title,
            "Chat with a helper"
        );
        down_to_all_programs(&mut menu, &mut theme, &mut icons);
        let mut key = |menu: &mut Menu, k: &str| menu.key(&mut theme, &mut icons, k);
        key(&mut menu, "Right");
        key(&mut menu, "Right");
        assert_eq!(menu.cascades.len(), 2);
        assert!(matches!(key(&mut menu, "Return"), Key::Act(Action::Run(c)) if c == "calc"));
        key(&mut menu, "Escape");
        key(&mut menu, "Escape");
        assert!(menu.cascades.is_empty());
        assert!(matches!(key(&mut menu, "Escape"), Key::Close));
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The menu with one group, Office, of the programs `titles`.
    fn with_office(titles: &[&str], theme: &Theme, icons: &mut Icons) -> Menu {
        let run = |title: &&str| Node {
            title: (*title).into(),
            icon: String::new(),
            kind: apps::Kind::Run((*title).into()),
        };
        let office = Node {
            title: "Office".into(),
            icon: String::new(),
            kind: apps::Kind::Group(titles.iter().map(run).collect()),
        };
        Menu::new(&config(), vec![office], theme, icons, 770)
    }

    /// A letter goes to the next entry that begins with it. Log Off has the
    /// letter L only while no entry begins with it.
    #[test]
    fn a_letter_goes_to_the_entry_that_begins_with_it() {
        let (mut theme, cache) = crate::sheets::tests::theme("startletters");
        let mut icons = sheets::tests::icons();
        let mut menu = with_office(&["Writer"], &theme, &mut icons);
        let mut press = |menu: &mut Menu, k: &str| menu.key(&mut theme, &mut icons, k);
        let lit = |menu: &Menu| menu.entries[menu.hovered.unwrap()].title.clone();
        press(&mut menu, "m");
        let first = lit(&menu);
        press(&mut menu, "M");
        let next = lit(&menu);
        assert!(first.starts_with("My ") && next.starts_with("My ") && first != next);
        assert!(matches!(press(&mut menu, "l"), Key::Act(Action::LogOff)));
        menu.entries[menu.hovered.unwrap()].title = "LibreOffice".into();
        assert!(matches!(press(&mut menu, "l"), Key::Commands(_)));
        assert_eq!(lit(&menu), "LibreOffice");
        let _ = std::fs::remove_dir_all(cache);
    }

    /// In a cascade a letter goes round its rows.
    #[test]
    fn a_letter_goes_round_the_rows_of_a_cascade() {
        let (mut theme, cache) = crate::sheets::tests::theme("startrows");
        let mut icons = sheets::tests::icons();
        let mut menu = with_office(&["Writer", "Calc", "Chart"], &theme, &mut icons);
        let mut row_after = |k: &str| {
            menu.key(&mut theme, &mut icons, k);
            menu.cascades.get(1).and_then(|c| c.hovered)
        };
        let rows = ["a", "Right", "Right", "c", "c", "c", "Tab"].map(&mut row_after);
        let wanted = [None, None, Some(0), Some(1), Some(2), Some(1), Some(1)];
        assert_eq!(rows, wanted);
        let _ = std::fs::remove_dir_all(cache);
    }

    /// A cascade that the pointer opened goes when a key marks another
    /// row or entry: the open cascade is always that of the mark.
    #[test]
    fn a_key_closes_the_cascade_of_another_row() {
        let (mut theme, cache) = crate::sheets::tests::theme("startstale");
        let mut icons = sheets::tests::icons();
        let mut menu = with_office(&["Writer"], &theme, &mut icons);
        let mut other = menu.programs[0].clone();
        other.title = "System".into();
        menu.programs.push(other);
        menu.open_root(&mut theme, &mut icons, menu.root);
        menu.hover(&mut theme, "xp-menu-row-0-0", true);
        menu.open_row(&mut theme, &mut icons, 0, 0);
        assert_eq!(menu.cascades.len(), 2, "Office is open by the pointer");
        menu.key(&mut theme, &mut icons, "s");
        assert_eq!(menu.cascades[0].hovered, Some(1), "System is marked");
        assert_eq!(menu.cascades.len(), 1, "Office is closed");
        menu.hover(&mut theme, "xp-menu-row-0-1", false);
        menu.key(&mut theme, &mut icons, "Down");
        assert!(menu.cascades.is_empty(), "the mark left All Programs");
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn a_hover_that_is_pending_when_its_cascade_closes_does_not_panic() {
        let (mut theme, cache) = crate::sheets::tests::theme("pendingrow");
        let mut icons = sheets::tests::icons();
        let run = |title: &str| Node {
            title: title.into(),
            icon: String::new(),
            kind: apps::Kind::Run(title.into()),
        };
        let apps = vec![Node {
            title: "Accessories".into(),
            icon: String::new(),
            kind: apps::Kind::Group(vec![run("calc")]),
        }];
        let mut menu = Menu::new(&config(), apps, &theme, &mut icons, 770);
        menu.key(&mut theme, &mut icons, "Down");
        down_to_all_programs(&mut menu, &mut theme, &mut icons);
        menu.key(&mut theme, &mut icons, "Right");
        assert_eq!(menu.cascades.len(), 1);
        menu.hover(&mut theme, "xp-menu-row-0-0", true);
        let due = menu.due().expect("a row waits");
        menu.key(&mut theme, &mut icons, "Escape");
        assert!(menu.cascades.is_empty());
        menu.rest(&mut theme, &mut icons, due);
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The film of 12-24, 84.4 s: the list of All Programs opened far from its button, on the other side
    /// of the right column. On XP it opens at the green arrow and grows up from there.
    #[test]
    fn all_programs_opens_at_its_arrow() {
        let (mut theme, cache) = crate::sheets::tests::theme("arrow");
        let mut icons = sheets::tests::icons();
        let program = Node {
            title: "Calculator".into(),
            icon: String::new(),
            kind: apps::Kind::Run("calc".into()),
        };
        let mut menu = Menu::new(&config(), vec![program], &theme, &mut icons, 770);
        menu.open("VIRTUAL-5", [0, 740], [0, 0, 1280, 740], Vec::new());
        let all = (menu.entries.iter())
            .position(|e| e.kind == Kind::AllPrograms)
            .unwrap();
        menu.hover(&mut theme, &item_id(all), true);
        let due = menu.due().expect("a list waits");
        menu.rest(&mut theme, &mut icons, due);
        let [x, y, w, h] = menu.entries[all].rect;
        let list = &menu.cascades[0];
        let end = list.row(list.count - 1);
        assert_eq!(list.rect[0], menu.origin[0] + x + w);
        assert_eq!(end[1] + end[3], menu.origin[1] + y + h);
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_keys_leave_out_log_off_and_turn_off() {
        let (mut theme, cache) = crate::sheets::tests::theme("startfooter");
        let mut icons = sheets::tests::icons();
        let mut menu = Menu::new(&config(), Vec::new(), &theme, &mut icons, 770);
        for key in [
            "Down", "Down", "Down", "Right", "Down", "Down", "Left", "Up",
        ] {
            menu.key(&mut theme, &mut icons, key);
            let hovered = menu.hovered.map(|i| menu.entries[i].kind);
            assert!(hovered != Some(Kind::Footer), "{key} lit a footer button");
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn art_that_is_a_fragment_is_told_from_art_that_fills_its_square() {
        let dir = chora_kit::testing::TempDir::new("chora-panel-art");
        std::fs::create_dir_all(&dir).expect("a folder");
        let draw = |name: &str, side: u32, ink: u32| {
            let mut image = resvg::tiny_skia::Pixmap::new(side, side).expect("a pixmap");
            for y in 0..ink {
                for x in 0..ink {
                    image.pixels_mut()[(y * side + x) as usize] =
                        resvg::tiny_skia::PremultipliedColorU8::from_rgba(200, 0, 0, 255)
                            .expect("a colour");
                }
            }
            image.save_png(dir.join(name)).expect("a file");
            dir.join(name)
        };
        let fragment = draw("fragment.png", 48, 12);
        let whole = draw("whole.png", 48, 44);
        assert!(is_fragment(&fragment));
        assert!(!is_fragment(&whole));
        assert!(!is_fragment(&dir.join("missing.png")));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn art_of_a_white_page_with_a_few_marks_is_a_fragment() {
        let dir = chora_kit::testing::TempDir::new("chora-panel-page");
        std::fs::create_dir_all(&dir).expect("a folder");
        let draw = |name: &str, every: u32| {
            let mut image = resvg::tiny_skia::Pixmap::new(64, 64).expect("a pixmap");
            for (i, pixel) in (0u32..).zip(image.pixels_mut()) {
                let marked = i % 64 % every == 0 && i / 64 % every == 0;
                let green = if marked { 0 } else { 255 };
                *pixel = resvg::tiny_skia::PremultipliedColorU8::from_rgba(255, green, green, 255)
                    .expect("a colour");
            }
            image.save_png(dir.join(name)).expect("a file");
            dir.join(name)
        };
        assert!(is_fragment(&draw("dots.png", 8)), "dots on white");
        assert!(!is_fragment(&draw("solid.png", 1)), "a filled square");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// Customize Start Menu: small icons, the number of the programs and
    /// the places that show. No separator stands beside nothing.
    #[test]
    fn the_menu_follows_its_settings() {
        let (theme, cache) = crate::sheets::tests::theme("customized");
        let mut icons = sheets::tests::icons();
        let mut config = with_programs(6);
        config.settings.icons = settings::Icons::Small;
        config.settings.count = 4;
        config.settings.hidden = [
            Place::Documents,
            Place::Pictures,
            Place::Music,
            Place::Computer,
            Place::Run,
        ]
        .into();
        let menu = Menu::new(&config, Vec::new(), &theme, &mut icons, 770);
        let of = |kind| menu.entries.iter().filter(move |e| e.kind == kind);
        assert_eq!(of(Kind::Program).count(), 2 + 4);
        assert!(of(Kind::Program).all(|e| e.side == 16 && e.rect[3] <= 30));
        let places: Vec<&str> = of(Kind::Place).map(|e| e.title.as_str()).collect();
        assert_eq!(places, ["Control Panel", "Help and Support", "Search"]);
        let right = menu.separators.iter().filter(|r| r[0] > LEFT).count();
        assert_eq!(right, 1, "one between the Control Panel and Help");
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The programs that do not fit above the taskbar stay in All Programs:
    /// the header of a menu of 30 would lie above the screen.
    #[test]
    fn the_menu_never_grows_past_the_work_area() {
        let (theme, cache) = crate::sheets::tests::theme("room");
        let mut icons = sheets::tests::icons();
        for size in [settings::Icons::Large, settings::Icons::Small] {
            for height in [480, 690, 770] {
                let mut config = with_programs(30);
                config.settings.icons = size;
                config.settings.count = 30;
                let menu = Menu::new(&config, Vec::new(), &theme, &mut icons, height);
                assert!(menu.height <= height, "{} in {height}", menu.height);
                assert!(menu.height + rows_of(size).program > height || menu.count == 30);
            }
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    /// Without "Open submenus when I pause on them" only a click opens one.
    #[test]
    fn a_pause_opens_nothing_when_the_setting_is_off() {
        let (mut theme, cache) = crate::sheets::tests::theme("no-pause");
        let mut icons = sheets::tests::icons();
        let mut config = config();
        for on in [true, false] {
            config.settings.open_on_hover = on;
            let mut menu = Menu::new(&config, Vec::new(), &theme, &mut icons, 770);
            menu.hover(&mut theme, "xp-item-0", true);
            assert_eq!(menu.due().is_some(), on);
        }
        let _ = std::fs::remove_dir_all(cache);
    }
}
