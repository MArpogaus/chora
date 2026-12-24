//! The icons on the desktop, as on XP: My Documents, My Computer and the
//! files of the Desktop folder in columns from the top left, and the
//! Recycle Bin at the bottom right. Each icon is an image node with the
//! 32-pixel icon and its label in white with a black shadow below it. A
//! click selects an icon, a double click opens it, a drag moves it to
//! another cell of the grid. A drag on the empty desktop draws XP's
//! selection rectangle and selects the icons it touches; a drag of one of
//! them moves them all.

use std::{
    collections::HashMap,
    fmt::Write as _,
    fs,
    os::unix::fs::PermissionsExt as _,
    path::{Path, PathBuf},
    time::{Duration, Instant},
};

use crate::{
    text::{Font, Text},
    theme::{Picture, Rect, Theme},
};
use chora_kit::{clock, desktop_entry, icons::Icons};
use chora_scene::{Command, InputMode, NodeKind, PropsUpdate, Transform};

/// The group of the icons, between the wallpapers and the windows.
pub const GROUP: &str = "xp-icons";
const PREFIX: &str = "xp-icon-";
/// A cell of the grid, 80 by 88 pixels, from 8 pixels inside the work
/// area.
const CELL_W: i32 = 80;
const CELL_H: i32 = 88;
const MARGIN: i32 = 8;
const ICON: i32 = 32;
/// The icon in its cell: centered, 2 pixels below the top.
const ICON_X: i32 = (CELL_W - ICON) / 2;
const ICON_TOP: i32 = 2;
/// The top of the label box in the cell, measured on XP.
const LABEL_TOP: i32 = 40;
const LINE: i32 = 13;
/// The widest line of a label.
const LABEL_PX: i32 = 72;
const LABEL_WIDTH: f64 = LABEL_PX as f64;
/// The Recycle Bin from the bottom right of the work area: its cell is 8
/// pixels from the right edge, on the centre line of the paperclip, and
/// 16 pixels above the paperclip, which is 104 pixels high and 8 pixels
/// above the taskbar: the tail of a balloon passes under its label. The balloons of the paperclip and the notices keep
/// to the left of that column (`margin` of the chat of the xp folder, and
/// of its notices), so none of them covers the bin.
const BIN_FROM_RIGHT: i32 = MARGIN + CELL_W;
/// The column of the paperclip at the right edge, 80 pixels wide and 8
/// from the edge.
pub const HELPER_COLUMN: i32 = MARGIN + 80;
const BIN_FROM_BOTTOM: i32 = MARGIN + PAPERCLIP + 2 * MARGIN + CELL_H;
const PAPERCLIP: i32 = 104;
/// A press moves this far before it drags the icon.
const DRAG_START: f64 = 4.0;
const WHITE: [u8; 4] = [255, 255, 255, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];

/// What a double click on an icon does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Open {
    /// A folder: My Documents or a folder of the Desktop folder.
    Folder(PathBuf),
    /// My Computer.
    Computer,
    /// The Recycle Bin.
    Trash,
    /// A desktop file: its command.
    Run(String),
    /// Any other file.
    File(PathBuf),
}

/// An icon on the desktop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// What it stands for: a path, or a name for My Computer and the
    /// Recycle Bin. Moved icons keep their place by it.
    pub key: String,
    /// The label.
    pub title: String,
    /// The icon name, or the path of an icon file.
    pub icon: String,
    /// What a double click does.
    pub open: Open,
}

/// The icon under the pointer while the left button is down, with the
/// other selected icons that move along.
struct Press {
    key: String,
    /// The pointer at the press.
    start: [f64; 2],
    /// The selected icons and their cells at the press.
    origins: Vec<(String, [i32; 2])>,
    /// The pointer went far enough to drag the icons.
    moving: bool,
}

/// When [`DesktopIcons::show`] shows the icons.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Show {
    /// Only when the icons or the work area changed.
    Changed,
    /// Also when nothing changed.
    Again,
    /// In the columns again.
    Arranged,
}

/// The id of XP's selection rectangle.
const BAND: &str = "xp-band";
/// Its fill: XP's selection blue, translucent, and its border.
const BAND_FILL: [f64; 4] = [49.0 / 255.0, 106.0 / 255.0, 197.0 / 255.0, 0.3];
const BAND_BORDER: [f64; 4] = [49.0 / 255.0, 106.0 / 255.0, 197.0 / 255.0, 1.0];

/// The icons on the desktop of the first output.
pub struct DesktopIcons {
    /// Runs the desktop files that need a terminal.
    pub terminal: String,
    items: Vec<Item>,
    /// The work area above the taskbar.
    area: Rect,
    /// The places of the icons that the user moved, for the session.
    moved: HashMap<String, [i32; 2]>,
    /// The current place of each icon.
    places: Vec<[i32; 2]>,
    selected: Vec<String>,
    /// The desktop has the focus: no window has it.
    focused: bool,
    last_press: Option<(String, Instant)>,
    press: Option<Press>,
    /// The corner of the selection rectangle where the drag began.
    band: Option<[f64; 2]>,
    /// Arrange Icons By Type, else by name.
    by_type: bool,
}

impl DesktopIcons {
    /// The icons of the desktop; `terminal` runs desktop files that need
    /// one.
    pub fn new(terminal: &str) -> Self {
        Self {
            terminal: terminal.into(),
            items: Vec::new(),
            area: [0, 0, 0, 0],
            moved: HashMap::new(),
            places: Vec::new(),
            selected: Vec::new(),
            focused: true,
            last_press: None,
            press: None,
            band: None,
            by_type: false,
        }
    }

    /// How far the icons reach from the left edge of a work area: the
    /// right edge of the last column of cells, 0 on any other area than
    /// the one that shows the icons. New windows start right of it.
    pub fn strip(&self, area: Rect) -> i32 {
        if area != self.area {
            return 0;
        }
        let (cells, _) = layout(self.items.len(), area);
        cells
            .iter()
            .map(|c| c[0] + CELL_W - area[0])
            .max()
            .unwrap_or(0)
    }

    /// Whether a node is a desktop icon.
    pub fn owns(node: &str) -> bool {
        node.starts_with(PREFIX)
    }

    fn id(i: usize) -> String {
        format!("{PREFIX}{i}")
    }

    fn index(node: &str) -> Option<usize> {
        node.strip_prefix(PREFIX)?.parse().ok()
    }

    /// Looks at the Desktop folder and the trash again, and lays the
    /// icons out on a work area. Returns the commands that show them if
    /// anything changed.
    pub fn refresh(&mut self, theme: &mut Theme, icons: &mut Icons, area: Rect) -> Vec<Command> {
        self.show(theme, icons, area, Show::Changed)
    }

    /// Shows the icons as `how` says. On the same work area, the icons
    /// that stay keep their cells. New icons take free cells.
    fn show(
        &mut self,
        theme: &mut Theme,
        icons: &mut Icons,
        area: Rect,
        how: Show,
    ) -> Vec<Command> {
        let mut items = items(&self.terminal, icons);
        if self.by_type {
            by_type(&mut items);
        }
        if items == self.items && area == self.area && how == Show::Changed {
            return Vec::new();
        }
        let mut commands: Vec<Command> = (0..self.items.len())
            .map(|i| Command::Remove {
                id: Self::id(i),
                to: None,
            })
            .collect();
        let kept = if area == self.area && how != Show::Arranged {
            self.cells()
        } else {
            HashMap::new()
        };
        self.items = items;
        self.area = area;
        self.places = self.place(&kept);
        if self
            .press
            .as_ref()
            .is_some_and(|p| self.find(&p.key).is_none())
        {
            self.press = None;
        }
        for i in 0..self.items.len() {
            commands.push(Command::Create {
                id: Self::id(i),
                kind: NodeKind::Image,
                parent: GROUP.into(),
                props: PropsUpdate {
                    input: Some(InputMode::Accept),
                    ..PropsUpdate::default()
                },
            });
            commands.push(self.look(theme, icons, i));
        }
        commands
    }

    /// Arrange Icons By Name or Type: the moved icons go back into the
    /// columns, in the new order.
    pub fn arrange(&mut self, theme: &mut Theme, icons: &mut Icons, by_type: bool) -> Vec<Command> {
        self.by_type = by_type;
        self.moved.clear();
        self.show(theme, icons, self.area, Show::Arranged)
    }

    /// Refresh: shows the icons again, also when nothing changed.
    pub fn reload(&mut self, theme: &mut Theme, icons: &mut Icons) -> Vec<Command> {
        self.show(theme, icons, self.area, Show::Again)
    }

    /// The cell of each icon, by its key.
    fn cells(&self) -> HashMap<String, [i32; 2]> {
        self.items
            .iter()
            .map(|item| item.key.clone())
            .zip(self.places.iter().copied())
            .collect()
    }

    fn find(&self, key: &str) -> Option<usize> {
        self.items.iter().position(|item| item.key == key)
    }

    /// Where each icon goes: its moved place, else the cell it kept, else
    /// the next free cell of the columns, and the Recycle Bin at the
    /// bottom right.
    /// Enough cells for the new icons beside the kept ones.
    fn place(&self, kept: &HashMap<String, [i32; 2]>) -> Vec<[i32; 2]> {
        let (grid, bin) = layout(self.items.len() + kept.len(), self.area);
        let fixed = |item: &Item| {
            if item.open == Open::Trash {
                return Some(bin);
            }
            self.moved
                .get(&item.key)
                .or_else(|| kept.get(&item.key))
                .copied()
        };
        let taken: Vec<[i32; 2]> = self.items.iter().filter_map(fixed).collect();
        let mut free = grid.into_iter().filter(|c| !taken.contains(c));
        self.items
            .iter()
            .map(|item| fixed(item).unwrap_or_else(|| free.next().unwrap_or(bin)))
            .collect()
    }

    /// The picture of an icon and its place.
    fn look(&self, theme: &mut Theme, icons: &mut Icons, i: usize) -> Command {
        let selected = self.selected.contains(&self.items[i].key);
        let picture = picture(theme, icons, &self.items[i], selected, self.focused);
        let [x, y] = self.places[i].map(f64::from);
        Command::Update {
            id: Self::id(i),
            props: PropsUpdate {
                image: Some(theme.render(&picture)),
                transform: Some(Transform::translate(x, y, 0.0)),
                ..PropsUpdate::default()
            },
        }
    }

    /// Where the icons lie, for the tests.
    #[cfg(test)]
    pub fn places(&self) -> &[[i32; 2]] {
        &self.places
    }

    /// The desktop gains or loses the focus: the selected labels show the
    /// dotted focus rectangle only while it has it.
    pub fn focus(&mut self, theme: &mut Theme, icons: &mut Icons, focused: bool) -> Vec<Command> {
        if self.focused == focused {
            return Vec::new();
        }
        self.focused = focused;
        let keys = self.selected.clone();
        keys.iter()
            .filter_map(|key| self.find(key))
            .map(|i| self.look(theme, icons, i))
            .collect()
    }

    /// The right button on an icon: it alone is selected, unless it is
    /// part of the selection, which stays, as on XP.
    pub fn select_for_menu(
        &mut self,
        theme: &mut Theme,
        icons: &mut Icons,
        key: String,
    ) -> Vec<Command> {
        if self.selected.contains(&key) {
            return Vec::new();
        }
        self.set_selection(theme, icons, vec![key])
    }

    /// Selects some icons, and shows those whose look changed.
    /// A selected label shows whole, above the icons below it, as on XP.
    fn set_selection(
        &mut self,
        theme: &mut Theme,
        icons: &mut Icons,
        keys: Vec<String>,
    ) -> Vec<Command> {
        let old = std::mem::replace(&mut self.selected, keys);
        let changed: Vec<usize> = (0..self.items.len())
            .filter(|&i| {
                let key = &self.items[i].key;
                old.contains(key) != self.selected.contains(key)
            })
            .collect();
        let mut commands: Vec<Command> = changed
            .iter()
            .map(|&i| self.look(theme, icons, i))
            .collect();
        commands.extend(
            changed
                .into_iter()
                .filter(|&i| self.selected.contains(&self.items[i].key))
                .map(|i| Command::Move {
                    id: Self::id(i),
                    parent: None,
                    index: None,
                }),
        );
        commands
    }

    /// Whether a point of the scene is on the Recycle Bin, as the target
    /// of a drop.
    pub fn on_trash(&self, [px, py]: [i32; 2]) -> bool {
        self.items.iter().zip(&self.places).any(|(item, [x, y])| {
            item.open == Open::Trash
                && (*x..x + CELL_W).contains(&px)
                && (*y..y + CELL_H).contains(&py)
        })
    }

    /// The node of the first selected icon and the middle of its picture
    /// in the scene, for a menu that the keyboard opens.
    pub fn selected_node(&self) -> Option<(String, [i32; 2])> {
        let i = self.find(self.selected.first()?)?;
        let [x, y] = self.places[i];
        Some((Self::id(i), [x + CELL_W / 2, y + CELL_H / 2]))
    }

    /// The icon that a node shows.
    pub fn item(&self, node: &str) -> Option<Item> {
        self.items.get(Self::index(node)?).cloned()
    }

    /// A press of the left button on an icon selects it, unless it is one
    /// of the selected icons; the second press of a double click returns
    /// what to open.
    pub fn press(
        &mut self,
        theme: &mut Theme,
        icons: &mut Icons,
        node: &str,
        position: [f64; 2],
    ) -> (Vec<Command>, Option<Open>) {
        let Some(i) = Self::index(node).filter(|i| *i < self.items.len()) else {
            return (Vec::new(), None);
        };
        let key = self.items[i].key.clone();
        let now = clock::now();
        let commands = if self.selected.contains(&key) {
            Vec::new()
        } else {
            self.set_selection(theme, icons, vec![key.clone()])
        };
        if is_double(self.last_press.take(), &key, now) {
            return (commands, Some(self.items[i].open.clone()));
        }
        self.last_press = Some((key.clone(), now));
        let origins = self
            .selected
            .iter()
            .filter_map(|k| Some((k.clone(), self.places[self.find(k)?])))
            .collect();
        self.press = Some(Press {
            key,
            start: position,
            origins,
            moving: false,
        });
        (commands, None)
    }

    /// A press on the empty desktop: the selection goes, and a drag draws
    /// the selection rectangle from here.
    pub fn press_empty(
        &mut self,
        theme: &mut Theme,
        icons: &mut Icons,
        position: [f64; 2],
    ) -> Vec<Command> {
        self.band = Some(position);
        let mut commands = vec![Command::Create {
            id: BAND.into(),
            kind: NodeKind::Rect,
            parent: GROUP.into(),
            props: PropsUpdate {
                visible: Some(false),
                color: Some(BAND_FILL),
                border: Some(Some(chora_scene::Border {
                    width: 1.0,
                    color: BAND_BORDER,
                })),
                input: Some(InputMode::Pass),
                ..PropsUpdate::default()
            },
        }];
        commands.extend(self.set_selection(theme, icons, Vec::new()));
        commands
    }

    /// Whether the left button is down on an icon or the empty desktop.
    pub fn pressed(&self) -> bool {
        self.press.is_some() || self.band.is_some()
    }

    /// The pointer moved while the button is down: the selection
    /// rectangle follows it and selects the icons it touches, or the
    /// icons follow it once it went a few pixels.
    pub fn drag(
        &mut self,
        theme: &mut Theme,
        icons: &mut Icons,
        [px, py]: [f64; 2],
    ) -> Vec<Command> {
        if let Some(start) = self.band {
            return self.drag_band(theme, icons, band_rect(start, [px, py]));
        }
        let Some(press) = &mut self.press else {
            return Vec::new();
        };
        let [dx, dy] = [px - press.start[0], py - press.start[1]];
        press.moving |= dx.hypot(dy) >= DRAG_START;
        if !press.moving {
            return Vec::new();
        }
        let origins = press.origins.clone();
        origins
            .iter()
            .filter_map(|(key, origin)| {
                let [x, y] = origin.map(f64::from);
                Some(Command::Update {
                    id: Self::id(self.find(key)?),
                    props: PropsUpdate {
                        transform: Some(Transform::translate(x + dx, y + dy, 0.0)),
                        ..PropsUpdate::default()
                    },
                })
            })
            .collect()
    }

    /// The selection rectangle at a rectangle of the scene, and the icons
    /// it touches selected.
    fn drag_band(&mut self, theme: &mut Theme, icons: &mut Icons, rect: Rect) -> Vec<Command> {
        let [x, y, w, h] = rect.map(f64::from);
        let mut commands = vec![Command::Update {
            id: BAND.into(),
            props: PropsUpdate {
                transform: Some(Transform::translate(x, y, 0.0)),
                size: Some([w.max(1.0), h.max(1.0)]),
                visible: Some(true),
                ..PropsUpdate::default()
            },
        }];
        let touched = self
            .items
            .iter()
            .zip(&self.places)
            .filter(|(_, place)| touches(rect, **place))
            .map(|(item, _)| item.key.clone())
            .collect();
        commands.extend(self.set_selection(theme, icons, touched));
        commands
    }

    /// The release of the button: the selection rectangle goes, or the
    /// dragged icons snap to the nearest cells. If a cell is taken by an
    /// icon that stays, or by two of them, they all go back. A click
    /// without a drag on one of several selected icons selects it alone.
    /// The icons of a drag end on a window or on the Recycle Bin: the
    /// commands that put the icons back. `None` without a drag.
    pub fn drop_out(&mut self) -> Option<Vec<Command>> {
        let press = self.press.take_if(|p| p.moving)?;
        let mut commands = Vec::new();
        for (key, _) in &press.origins {
            let Some(i) = self.find(key) else { continue };
            let [x, y] = self.places[i].map(f64::from);
            commands.push(Command::Update {
                id: Self::id(i),
                props: PropsUpdate {
                    transform: Some(Transform::translate(x, y, 0.0)),
                    ..PropsUpdate::default()
                },
            });
        }
        Some(commands)
    }

    /// ponytail: all or nothing; XP finds the nearest free cell for each.
    pub fn release(
        &mut self,
        theme: &mut Theme,
        icons: &mut Icons,
        [px, py]: [f64; 2],
    ) -> Vec<Command> {
        if self.band.take().is_some() {
            return vec![Command::Remove {
                id: BAND.into(),
                to: None,
            }];
        }
        let Some(press) = self.press.take() else {
            return Vec::new();
        };
        if !press.moving {
            return self.set_selection(theme, icons, vec![press.key]);
        }
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a rounded pointer delta in pixels"
        )]
        let d = [
            (px - press.start[0]).round() as i32,
            (py - press.start[1]).round() as i32,
        ];
        let moved: Vec<(usize, [i32; 2])> = press
            .origins
            .iter()
            .filter_map(|(key, [x, y])| {
                Some((self.find(key)?, snap([x + d[0], y + d[1]], self.area)))
            })
            .collect();
        let staying: Vec<[i32; 2]> = (0..self.places.len())
            .filter(|j| moved.iter().all(|(i, _)| i != j))
            .map(|j| self.places[j])
            .collect();
        let cells: Vec<[i32; 2]> = moved.iter().map(|(_, c)| *c).collect();
        if fits(&cells, &staying) {
            for (i, cell) in &moved {
                self.places[*i] = *cell;
                self.moved.insert(self.items[*i].key.clone(), *cell);
            }
        }
        moved
            .iter()
            .map(|(i, _)| {
                let [x, y] = self.places[*i].map(f64::from);
                Command::Update {
                    id: Self::id(*i),
                    props: PropsUpdate {
                        transform: Some(Transform::translate(x, y, 0.0)),
                        ..PropsUpdate::default()
                    },
                }
            })
            .collect()
    }
}

/// The rectangle between two corners, in whole pixels.
#[expect(
    clippy::cast_possible_truncation,
    reason = "pointer positions in pixels, floored"
)]
fn band_rect([ax, ay]: [f64; 2], [bx, by]: [f64; 2]) -> Rect {
    let [x, y] = [ax.min(bx).floor() as i32, ay.min(by).floor() as i32];
    let [r, b] = [ax.max(bx).floor() as i32, ay.max(by).floor() as i32];
    [x, y, r - x, b - y]
}

/// Whether a selection rectangle touches the icon of a cell: the icon
/// itself or the first line of its label.
fn touches([x, y, w, h]: Rect, [cx, cy]: [i32; 2]) -> bool {
    let [ix, iy, iw, ih] = [
        cx + (CELL_W - LABEL_PX) / 2,
        cy + ICON_TOP,
        LABEL_PX,
        LABEL_TOP - ICON_TOP + LINE,
    ];
    x <= ix + iw && ix <= x + w && y <= iy + ih && iy <= y + h
}

/// Whether moved icons fit into their cells: no two in one cell, and
/// none on an icon that stays.
fn fits(cells: &[[i32; 2]], staying: &[[i32; 2]]) -> bool {
    let near =
        |a: [i32; 2], b: [i32; 2]| (a[0] - b[0]).abs() < CELL_W && (a[1] - b[1]).abs() < CELL_H;
    cells.iter().enumerate().all(|(i, c)| {
        cells[i + 1..].iter().all(|o| !near(*c, *o)) && staying.iter().all(|s| !near(*c, *s))
    })
}

/// The picture of an icon: the icon centered at the top of a cell and
/// the label below it, in at most two lines unless it is selected. A
/// selected label is white on XP's dark blue, with a dotted focus
/// rectangle while the desktop has the focus.
///
/// The box as on XP: 1 pixel of room left of the ink, 2 right of it.
fn picture(
    theme: &mut Theme,
    icons: &mut Icons,
    item: &Item,
    selected: bool,
    focused: bool,
) -> Picture {
    let width = |s: &str| theme.text_width(s, Font::Ui);
    let lines = label(&item.title, if selected { usize::MAX } else { 2 }, width);
    let widths: Vec<f64> = lines.iter().map(|l| width(l).min(LABEL_WIDTH)).collect();
    #[expect(clippy::cast_possible_truncation, reason = "a text width in pixels")]
    let text = widths.iter().copied().fold(0.0, f64::max).ceil() as i32;
    let rows = i32::try_from(lines.len()).unwrap_or(1);
    let boxed = [
        (CELL_W - text - 2) / 2,
        LABEL_TOP,
        text + 3,
        rows * LINE + 2,
    ];
    let mut picture = Picture::new(CELL_W, LABEL_TOP + boxed[3]);
    if let Some(file) = icons.find(&item.icon) {
        picture = picture.file(&file, [ICON_X, ICON_TOP, ICON, ICON]);
    }
    if selected {
        let [_, _, w, h] = boxed;
        let svg = label_box([w, h], focused);
        let name = format!("label-{w}x{h}-{focused}.svg");
        if let Ok(file) = theme.cache_file(&name, &svg) {
            picture = picture.file(&file, boxed);
        }
    }
    for ((line, w), row) in lines.iter().zip(&widths).zip(0..) {
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a pixel offset inside a cell"
        )]
        let x = ((f64::from(CELL_W) - w) / 2.0).round() as i32;
        let rect = [x, LABEL_TOP + 1 + row * LINE, LABEL_PX, LINE];
        let mut text = Text::new(line, Font::Ui, WHITE, rect);
        if !selected {
            text = text.shadow(BLACK);
        }
        picture = picture.text(text);
    }
    picture
}

/// XP's selected label: dark blue, and the focus rectangle as every
/// other pixel of the edge in the inverse color.
fn label_box([w, h]: [i32; 2], focused: bool) -> String {
    let mut dots = String::new();
    if focused {
        for y in 0..h {
            for x in 0..w {
                let edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
                if edge && (x + y) % 2 == 0 {
                    let _ = write!(dots, "M{x} {y}h1v1h-1z");
                }
            }
        }
    }
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" shape-rendering="crispEdges"><rect width="{w}" height="{h}" fill="#004E98"/><path d="{dots}" fill="#FFB167"/></svg>"##
    )
}

/// The lines of a label, wrapped at XP's width: at most `max`, and the
/// last one takes the rest of the text, to end with an ellipsis.
fn label(title: &str, max: usize, width: impl Fn(&str) -> f64) -> Vec<String> {
    let mut lines = crate::text::wrap(title, LABEL_WIDTH, width);
    if lines.len() > max {
        let rest = lines.split_off(max - 1).join(" ");
        lines.push(rest);
    }
    lines
}

/// The files of the Desktop folder by type: folders first, then by the
/// extension, and by name within a type. My Documents and My Computer
/// stay first, the Recycle Bin last.
fn by_type(items: &mut [Item]) {
    let end = items.len().saturating_sub(1);
    if let Some(files) = items.get_mut(2..end) {
        files.sort_by_cached_key(|item| {
            let folder = matches!(item.open, Open::Folder(_));
            let extension = Path::new(&item.key)
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase());
            (!folder, extension)
        });
    }
}

/// The cells of `count` icons in columns from the top left of a work
/// area, and the cell of the Recycle Bin at its bottom right; the columns
/// skip the cell of the bin.
fn layout(count: usize, [x, y, w, h]: Rect) -> (Vec<[i32; 2]>, [i32; 2]) {
    let bin = [x + w - BIN_FROM_RIGHT, y + h - BIN_FROM_BOTTOM];
    let rows = ((h - MARGIN - LABEL_TOP - 2 * LINE - 2) / CELL_H + 1).max(1);
    let cells = (0..)
        .map(|n| {
            [
                x + MARGIN + n / rows * CELL_W,
                y + MARGIN + n % rows * CELL_H,
            ]
        })
        .filter(|c| (c[0] - bin[0]).abs() >= CELL_W || (c[1] - bin[1]).abs() >= CELL_H)
        .take(count)
        .collect();
    (cells, bin)
}

/// The cell of the grid nearest to a place, inside the work area.
fn snap([px, py]: [i32; 2], [x, y, w, h]: Rect) -> [i32; 2] {
    let cell = |p: i32, origin: i32, room: i32, size: i32| {
        let origin = origin + MARGIN;
        let last = ((room - MARGIN - size) / size).max(0);
        origin + ((p - origin + size / 2).div_euclid(size)).clamp(0, last) * size
    };
    [cell(px, x, w, CELL_W), cell(py, y, h, CELL_H)]
}

/// Two presses on the same icon within XP's double-click time.
fn is_double(last: Option<(String, Instant)>, key: &str, now: Instant) -> bool {
    const DOUBLE_CLICK: Duration = Duration::from_millis(500);
    last.is_some_and(|(k, at)| k == key && now.duration_since(at) < DOUBLE_CLICK)
}

/// The icons of the desktop: My Documents, My Computer, the files of the
/// Desktop folder by name, folders first, and the Recycle Bin. My Network
/// Places is left out: without a network browser it opens nothing.
fn items(terminal: &str, icons: &mut Icons) -> Vec<Item> {
    let home = chora_scene::paths::home().unwrap_or_else(|| PathBuf::from("/"));
    let documents = user_dir("DOCUMENTS").unwrap_or_else(|| home.clone());
    let mut items = vec![
        Item {
            key: documents.to_string_lossy().into_owned(),
            title: "My Documents".into(),
            icon: "folder-documents".into(),
            open: Open::Folder(documents),
        },
        Item {
            key: "computer".into(),
            title: "My Computer".into(),
            icon: "computer".into(),
            open: Open::Computer,
        },
    ];
    let desktop = user_dir("DESKTOP").unwrap_or_else(|| home.join("Desktop"));
    if desktop != home {
        items.extend(scan(&desktop, terminal, icons));
    }
    let full = trash_dir().is_some_and(|d| trash_full(&d));
    items.push(Item {
        key: "trash".into(),
        title: "Recycle Bin".into(),
        icon: if full {
            "user-trash-full"
        } else {
            "user-trash"
        }
        .into(),
        open: Open::Trash,
    });
    items
}

/// The files and folders of a directory as icons, without the hidden
/// ones: folders first, then by name. A desktop file with the executable
/// bit shows its name and icon, or XP's icon of a program, and runs its
/// program; without the bit it is a plain file. A file shows the icon of
/// its type, found here once.
fn scan(dir: &Path, terminal: &str, icons: &mut Icons) -> Vec<Item> {
    let mut paths: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .is_some_and(|n| !n.to_string_lossy().starts_with('.'))
        })
        .collect();
    paths.sort_by_cached_key(|p| (!p.is_dir(), p.to_string_lossy().to_lowercase()));
    paths
        .into_iter()
        .map(|path| {
            let key = path.to_string_lossy().into_owned();
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            if path.is_dir() {
                return Item {
                    key,
                    title: name,
                    icon: "folder".into(),
                    open: Open::Folder(path),
                };
            }
            let executable = fs::metadata(&path).is_ok_and(|m| m.permissions().mode() & 0o111 != 0);
            if path.extension().is_some_and(|e| e == "desktop")
                && executable
                && let Some(launcher) = desktop_entry::launcher(&path, terminal)
            {
                return Item {
                    key,
                    title: launcher.name,
                    icon: found(icons.program_sized(&launcher.icon, SIZE)),
                    open: Open::Run(launcher.command),
                };
            }
            Item {
                key,
                icon: found(icons.first_sized(file_icons(&name, executable), SIZE)),
                title: name,
                open: Open::File(path),
            }
        })
        .collect()
}

/// The icon names of a file by its extension, the most fitting first;
/// `executable` for a file with the mode bits to run it.
fn file_icons(name: &str, executable: bool) -> &'static [&'static str] {
    let ext = match name.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() => ext.to_lowercase(),
        _ => String::new(),
    };
    match ext.as_str() {
        "txt" | "md" | "log" | "rs" | "py" | "c" | "h" | "cpp" | "toml" | "yaml" | "yml"
        | "json" | "xml" | "html" | "css" | "js" | "ini" | "conf" | "cfg" | "csv" | "org"
        | "tex" => &["text-x-generic"],
        "png" | "jpg" | "jpeg" | "gif" | "bmp" | "svg" | "webp" | "tif" | "tiff" | "ico" => {
            &["image-x-generic", "text-x-generic"]
        }
        "mp3" | "wav" | "ogg" | "oga" | "flac" | "opus" | "m4a" | "wma" | "mid" => {
            &["audio-x-generic", "text-x-generic"]
        }
        "mp4" | "mkv" | "avi" | "webm" | "mov" | "mpg" | "mpeg" | "wmv" | "ogv" => {
            &["video-x-generic", "text-x-generic"]
        }
        "zip" | "tar" | "gz" | "tgz" | "bz2" | "xz" | "zst" | "7z" | "rar" | "rpm" | "deb" => &[
            "package-x-generic",
            "application-x-archive",
            "text-x-generic",
        ],
        "exe" | "sh" | "appimage" | "run" | "bin" => EXECUTABLE,
        _ if executable => EXECUTABLE,
        _ => &["application-x-generic", "unknown", "text-x-generic"],
    }
}

const EXECUTABLE: &[&str] = &[
    "application-x-executable",
    "application-x-generic",
    "text-x-generic",
];

/// The size of the icons in pixels.
const SIZE: u32 = ICON.unsigned_abs();

/// The path of a found icon file as the icon of an item, else nothing.
fn found(file: Option<PathBuf>) -> String {
    file.map(|f| f.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// A user directory of `user-dirs.dirs`, such as `DESKTOP`: from the
/// environment variable `XDG_DESKTOP_DIR` first, then from the file.
pub fn user_dir(name: &str) -> Option<PathBuf> {
    let var = format!("XDG_{name}_DIR");
    if let Some(dir) = std::env::var_os(&var) {
        return Some(dir.into());
    }
    let home = chora_scene::paths::home()?;
    let file = chora_scene::paths::config_home()?.join("user-dirs.dirs");
    let text = chora_kit::read_text(&file, chora_kit::MAX_TEXT).ok()?;
    parse_user_dir(&text, &var, &home.to_string_lossy())
}

/// The value of a line `XDG_DESKTOP_DIR="$HOME/Desktop"`.
fn parse_user_dir(text: &str, var: &str, home: &str) -> Option<PathBuf> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix(var)?.strip_prefix('='))
        .map(|v| v.trim().trim_matches('"').replace("$HOME", home))
        .next_back()
        .map(PathBuf::from)
}

/// The files of the trash: `Trash/files` of `$XDG_DATA_HOME`; none
/// without a data home.
fn trash_dir() -> Option<PathBuf> {
    chora_scene::paths::data_home().map(|d| d.join("Trash/files"))
}

/// The folder that the Recycle Bin opens: the trash, made when it is
/// missing, else the home directory.
pub fn trash_to_open() -> PathBuf {
    trash_dir()
        .filter(|d| fs::create_dir_all(d).is_ok())
        .or_else(chora_scene::paths::home)
        .unwrap_or_else(|| "/".into())
}

fn trash_full(dir: &Path) -> bool {
    fs::read_dir(dir).is_ok_and(|mut d| d.next().is_some())
}

/// The shell command that opens a file with the program of its type.
pub fn xdg_open(path: &Path) -> String {
    open_with("xdg-open", path)
}

/// The shell command that runs a command on a path.
pub fn open_with(command: &str, path: &Path) -> String {
    format!("{command} {}", quote(&path.to_string_lossy()))
}

/// Quotes a word for the shell.
fn quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', r"'\''"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arrange_by_type_keeps_the_special_icons_in_place() {
        let item = |key: &str, open: Open| Item {
            key: key.into(),
            title: key.into(),
            icon: String::new(),
            open,
        };
        let file = |key: &str| item(key, Open::File(key.into()));
        let mut items = vec![
            item("docs", Open::Computer),
            item("computer", Open::Computer),
            file("/d/a.txt"),
            file("/d/b.png"),
            item("/d/c", Open::Folder("/d/c".into())),
            file("/d/d.png"),
            item("trash", Open::Trash),
        ];
        by_type(&mut items);
        let keys: Vec<&str> = items.iter().map(|i| i.key.as_str()).collect();
        assert_eq!(
            keys,
            [
                "docs", "computer", "/d/c", "/d/b.png", "/d/d.png", "/d/a.txt", "trash"
            ]
        );
    }

    fn mono(s: &str) -> f64 {
        5.0 * f64::from(u16::try_from(s.chars().count()).unwrap_or(u16::MAX))
    }

    #[test]
    fn icons_fill_columns_and_the_bin_sits_bottom_right() {
        let (cells, bin) = layout(9, [0, 0, 800, 570]);
        assert_eq!(bin, [712, 354]);
        assert_eq!(cells[..2], [[8, 8], [8, 96]]);
        assert_eq!(cells[6], [88, 8]);
        let (cells, bin) = layout(5, [0, 0, 200, 260]);
        assert_eq!(bin, [112, 44]);
        assert_eq!(cells, [[8, 8], [8, 96], [8, 184], [88, 184], [168, 184]]);
    }

    #[test]
    fn the_strip_of_icons_ends_at_the_right_edge_of_the_placed_icons() {
        let mut desk = DesktopIcons::new("foot");
        desk.items = vec![
            Item {
                key: String::new(),
                title: String::new(),
                icon: String::new(),
                open: Open::Computer,
            };
            9
        ];
        desk.area = [0, 0, 800, 570];
        assert_eq!(desk.strip([0, 0, 800, 570]), 168);
        assert_eq!(desk.strip([800, 0, 800, 570]), 0);
        desk.items.truncate(3);
        assert_eq!(desk.strip([0, 0, 800, 570]), 88);
    }

    /// From any corner to the opposite one.
    #[test]
    fn the_selection_rectangle_touches_icons_and_labels() {
        assert_eq!(band_rect([50.4, 90.0], [10.0, 20.7]), [10, 20, 40, 70]);
        let cell = [0, 88];
        assert!(touches([60, 60, 20, 40], cell));
        assert!(touches([70, 130, 30, 30], cell));
        assert!(!touches([77, 60, 20, 40], cell));
        assert!(!touches([0, 142, 80, 20], cell));
        assert!(!touches([0, 40, 80, 36], cell));
    }

    /// A band from the empty desktop over the first two icons.
    /// A drag of one of them moves both by two cells to the right.
    /// The right button on one of them keeps both selected.
    /// A click on the empty desktop clears the selection.
    #[test]
    fn a_band_selects_and_a_drag_moves_the_selected_icons_together() {
        let (mut theme, cache) = crate::dialog::tests::theme("band");
        let mut icons = crate::sheets::tests::icons();
        let mut desk = DesktopIcons::new("foot");
        let item = |key: &str| Item {
            key: key.into(),
            title: key.into(),
            icon: String::new(),
            open: Open::File(key.into()),
        };
        desk.items = vec![item("a"), item("b"), item("c")];
        desk.places = vec![[8, 8], [8, 96], [300, 300]];
        desk.area = [0, 0, 800, 570];
        desk.press_empty(&mut theme, &mut icons, [100.0, 10.0]);
        assert_eq!(desk.band, Some([100.0, 10.0]));
        desk.drag(&mut theme, &mut icons, [20.0, 100.0]);
        assert_eq!(desk.selected, ["a", "b"]);
        desk.release(&mut theme, &mut icons, [20.0, 100.0]);
        assert_eq!(desk.band, None);
        desk.press(&mut theme, &mut icons, "xp-icon-1", [37.0, 100.0]);
        assert_eq!(desk.drag(&mut theme, &mut icons, [187.0, 104.0]).len(), 2);
        desk.release(&mut theme, &mut icons, [187.0, 104.0]);
        assert_eq!(desk.places, [[168, 8], [168, 96], [300, 300]]);
        desk.select_for_menu(&mut theme, &mut icons, "a".into());
        assert_eq!(desk.selected, ["a", "b"]);
        desk.press_empty(&mut theme, &mut icons, [600.0, 10.0]);
        desk.release(&mut theme, &mut icons, [600.0, 10.0]);
        assert_eq!(desk.selected, Vec::<String>::new());
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn moved_icons_fit_into_free_cells_only() {
        let staying = [[0, 0], [0, 88]];
        assert!(fits(&[[80, 0], [80, 88]], &staying));
        assert!(!fits(&[[80, 0], [0, 88]], &staying));
        assert!(!fits(&[[160, 0], [160, 0]], &staying));
        assert!(fits(&[], &staying));
    }

    #[test]
    fn a_drop_snaps_to_the_nearest_cell_inside_the_area() {
        let area = [100, 0, 800, 570];
        assert_eq!(snap([140, 30], area), [108, 8]);
        assert_eq!(snap([120, 120], area), [108, 96]);
        assert_eq!(snap([-500, 9000], area), [108, 448]);
    }

    #[test]
    fn labels_wrap_to_two_lines_unless_selected() {
        assert_eq!(label("My Documents", 2, mono), ["My Documents"]);
        assert_eq!(
            label("My Network Places", 2, mono),
            ["My Network", "Places"]
        );
        let long = "a very long name of a text file";
        assert_eq!(label(long, 2, mono), ["a very long", "name of a text file"]);
        assert_eq!(label(long, usize::MAX, mono).len(), 3);
    }

    #[test]
    fn double_clicks_are_quick_and_on_one_icon() {
        let now = Instant::now();
        let at = |ms| {
            Some((
                "a".to_string(),
                now.checked_sub(Duration::from_millis(ms)).unwrap(),
            ))
        };
        assert!(is_double(at(200), "a", now));
        assert!(!is_double(at(600), "a", now));
        assert!(!is_double(at(200), "b", now));
        assert!(!is_double(None, "a", now));
    }

    #[test]
    fn the_desktop_folder_lists_folders_first_and_runs_desktop_files() {
        let dir = chora_kit::testing::TempDir::unmade("chora-xp-desk");
        fs::create_dir_all(dir.join("zeta")).unwrap();
        fs::write(dir.join("Alpha.txt"), "").unwrap();
        fs::write(dir.join(".hidden"), "").unwrap();
        fs::write(
            dir.join("app.desktop"),
            "[Desktop Entry]\nType=Application\nName=Editor\nExec=edit %F\nIcon=ed\n",
        )
        .unwrap();
        fs::set_permissions(dir.join("app.desktop"), fs::Permissions::from_mode(0o755)).unwrap();
        fs::write(
            dir.join("noexec.desktop"),
            "[Desktop Entry]\nType=Application\nName=NoEditor\nExec=nope\n",
        )
        .unwrap();
        let items = scan(&dir, "foot", &mut crate::sheets::tests::icons());
        let titles: Vec<&str> = items.iter().map(|i| i.title.as_str()).collect();
        assert_eq!(titles, ["zeta", "Alpha.txt", "Editor", "noexec.desktop"]);
        assert_eq!(items[0].open, Open::Folder(dir.join("zeta")));
        assert_eq!(items[2].open, Open::Run("edit".into()));
        assert_eq!(items[3].open, Open::File(dir.join("noexec.desktop")));
        assert!(!trash_full(&dir.join("zeta")));
        assert!(trash_full(&dir));
        assert!(!trash_full(&dir.join("missing")));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn user_dirs_come_from_their_file() {
        let text =
            "# comment\nXDG_DESKTOP_DIR=\"$HOME/Schreibtisch\"\nXDG_DOCUMENTS_DIR=\"/data/docs\"\n";
        let dir = |var| parse_user_dir(text, var, "/home/u");
        assert_eq!(dir("XDG_DESKTOP_DIR"), Some("/home/u/Schreibtisch".into()));
        assert_eq!(dir("XDG_DOCUMENTS_DIR"), Some("/data/docs".into()));
        assert_eq!(dir("XDG_MUSIC_DIR"), None);
    }

    #[test]
    fn paths_are_quoted_for_the_shell() {
        assert_eq!(
            xdg_open(Path::new("/tmp/it's here")),
            r"xdg-open '/tmp/it'\''s here'"
        );
    }

    /// b goes to the trash: c stays where it is.
    /// A new icon takes the free cell of b.
    #[test]
    fn icons_keep_their_cells_and_new_ones_take_free_cells() {
        let mut desk = DesktopIcons::new("foot");
        let item = |key: &str| Item {
            key: key.into(),
            title: key.into(),
            icon: String::new(),
            open: Open::File(key.into()),
        };
        desk.area = [0, 0, 800, 570];
        desk.items = vec![item("a"), item("b"), item("c")];
        desk.places = desk.place(&HashMap::new());
        assert_eq!(desk.places, [[8, 8], [8, 96], [8, 184]]);
        let kept = desk.cells();
        desk.items = vec![item("a"), item("c")];
        assert_eq!(desk.place(&kept), [[8, 8], [8, 184]]);
        desk.items = vec![item("a"), item("aa"), item("c")];
        assert_eq!(desk.place(&kept), [[8, 8], [8, 96], [8, 184]]);
    }

    /// The windows of the desktop land right of the icons: neither the
    /// first one that opens nor one dropped onto a label may cover an
    /// icon label, as invariant I5 of the demo checks.
    #[test]
    fn no_window_lands_over_a_desktop_icon_label() {
        let area = [0, 0, 800, 570];
        let item = |key: &str, open| Item {
            key: key.into(),
            title: key.into(),
            icon: String::new(),
            open,
        };
        let mut desk = DesktopIcons::new("foot");
        desk.items = vec![
            item("My Documents", Open::Computer),
            item("My Computer", Open::Computer),
            item("trash", Open::Trash),
        ];
        desk.area = area;
        desk.places = desk.place(&HashMap::new());
        let icons = desk.strip(area);
        assert_eq!(icons, 88);

        let mut places = crate::window::Places::default();
        let turn = places.turn();
        let opened = places.place(turn, [568, 383], area, icons);
        assert_eq!(opened, [112, 24]);
        let [lx, ly] = desk.places[0];
        let at = [lx + CELL_W / 2, ly + LABEL_TOP + 1 + LINE / 2];
        let dropped = crate::wm::dropped_at(area, 568, at, icons);
        assert_eq!(dropped, [88, 43]);

        let hits = |a: Rect, b: Rect| {
            a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
        };
        for pos in [opened, dropped] {
            for [x, y] in &desk.places {
                let label = [
                    x + (CELL_W - LABEL_PX) / 2,
                    y + LABEL_TOP + 1,
                    LABEL_PX,
                    LINE,
                ];
                let title = [pos[0], pos[1], 568, crate::decoration::TITLE];
                assert!(
                    !hits(title, label),
                    "the title bar at {title:?} covers the label at {label:?}"
                );
            }
        }
    }
}
