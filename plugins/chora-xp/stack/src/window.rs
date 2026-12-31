//! One window: a surface in a group with its decoration, and the commands
//! that place, style, minimize and restore it.

use std::path::PathBuf;

use crate::{
    decoration::{self, Button, Frame, Look, SHADOW, Sized},
    theme::{Rect, Theme, pixel},
};
use chora_kit::wm::{lodging::Lodging, resize::Edges};
use chora_scene::{Command, Mesh, PropsUpdate, ToplevelState, Transform};

use serde::{Deserialize, Serialize};

/// How far beyond its frame a window still takes a press on an edge, the
/// only grip of a window that draws its own frame.
pub const GRIP: i32 = 6;
/// How far a corner reaches along its two edges, as on XP.
const CORNER: i32 = 16;
/// The least width of a frame: XP keeps the buttons and a bit of the title.
const MIN_WIDTH: i32 = 112;

/// The edges under a point of the scene: within `inside` pixels inside a
/// frame or [`GRIP`] pixels outside it. Near a corner both of its edges
/// move. `None` when the point is not on the border.
#[must_use]
pub fn edges_at([x, y, w, h]: Rect, inside: i32, point: [f64; 2]) -> Option<Edges> {
    let [px, py] = pixel(point);
    let near = |p: i32, from: i32, to: i32| (from - GRIP..to + GRIP).contains(&p);
    if !near(px, x, x + w) || !near(py, y, y + h) {
        return None;
    }
    let mut found = Edges {
        left: px < x + inside,
        right: px >= x + w - inside,
        top: py < y + inside,
        bottom: py >= y + h - inside,
    };
    if found.left || found.right {
        found.top |= py < y + CORNER;
        found.bottom |= py >= y + h - CORNER;
    }
    if found.top || found.bottom {
        found.left |= px < x + CORNER;
        found.right |= px >= x + w - CORNER;
    }
    (found != Edges::default()).then_some(found)
}

/// The full screen of a window.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Fullscreen {
    /// The output that it fills.
    area: Rect,
    /// The window before: x, y, width and height of the client, 0 for a
    /// size that the client chooses.
    pub back: Rect,
}

/// The place of a window on a screen.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
pub struct Seat {
    /// The name of the output.
    pub screen: String,
    /// The part of the output for windows.
    pub area: Rect,
    pos: [i32; 2],
    size: Option<[i32; 2]>,
    given: Option<[i32; 2]>,
    restore: Option<Rect>,
    fullscreen: Option<Fullscreen>,
}

/// What tells that the person moved a window: its corner, and whether it is
/// maximized or on the full screen.
pub type Spot = ([i32; 2], bool, bool);

/// A window that the plugin manages.
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent states of a window"
)]
pub struct Window {
    /// The surface node.
    pub surface: String,
    /// The title, or the application id while there is none.
    pub title: String,
    /// The application id.
    pub app_id: Option<String>,
    /// The window that opened this one as its dialog.
    pub parent: Option<String>,
    /// The icon of the application.
    pub icon: Option<PathBuf>,
    /// The top-left corner of the frame, in scene coordinates.
    pub pos: [i32; 2],
    /// The size of the client, once the client told it.
    pub size: Option<[i32; 2]>,
    /// The size that the client keeps outside the maximized state: the one
    /// that xp gave it, or what the client made of it. None while the
    /// client chooses alone.
    pub given: Option<[i32; 2]>,
    /// The size of the last commit.
    committed: Option<[i32; 2]>,
    /// The frame before maximizing: x, y, width and height of the client.
    pub restore: Option<Rect>,
    /// The window fills its whole output, without its frame.
    pub fullscreen: Option<Fullscreen>,
    /// The window is minimized.
    pub minimized: bool,
    /// The window asked for the person, who was not there since.
    pub wants: bool,
    /// The desktop of the window.
    pub desktop: usize,
    /// An effect moves the group: the magic lamp.
    pub held: bool,
    /// The plugin draws the frame; false for a client that draws its own.
    pub framed: bool,
    /// The window shows: it has a size and a place.
    pub shown: bool,
    /// The window has no place: it never had a size outside the maximized
    /// state or the full screen, and gets its place with its first one.
    pub placeless: bool,
    /// The turn of the window among the new windows, for its place.
    pub turn: i32,
    /// The place that the turn gave the window, until it names the window
    /// that opened it.
    pub cascaded: Option<[i32; 2]>,
    /// The button of the title bar that is down.
    pub pressed: Option<Button>,
    /// The button of the title bar under the pointer.
    pub hovered: Option<Button>,
    /// The text size of its caption, in percent.
    pub percent: i32,
    /// The seat of the window on its screen, which went.
    pub away: Option<Lodging<Seat, Spot>>,
}

impl Window {
    /// A new window, hidden until it has a size.
    #[must_use]
    pub fn new(surface: &str, app_id: Option<String>, title: Option<&str>) -> Self {
        Self {
            surface: surface.into(),
            title: title_of(title, app_id.as_deref()),
            app_id,
            parent: None,
            icon: None,
            pos: [0, 0],
            size: None,
            given: None,
            committed: None,
            restore: None,
            fullscreen: None,
            minimized: false,
            wants: false,
            desktop: 0,
            held: false,
            framed: true,
            shown: false,
            placeless: false,
            turn: 0,
            cascaded: None,
            pressed: None,
            hovered: None,
            percent: 100,
            away: None,
        }
    }

    /// The seat of the window on a screen with an area for windows.
    #[must_use]
    pub fn seat(&self, screen: &str, area: Rect) -> Seat {
        Seat {
            screen: screen.into(),
            area,
            pos: self.pos,
            size: self.size,
            given: self.given,
            restore: self.restore,
            fullscreen: self.fullscreen,
        }
    }

    /// Takes a seat again whose screen lies `by` pixels from where it was.
    pub fn sit(&mut self, seat: &Seat, by: [i32; 2]) {
        let moved = |[x, y, w, h]: Rect| [x + by[0], y + by[1], w, h];
        self.pos = [seat.pos[0] + by[0], seat.pos[1] + by[1]];
        (self.size, self.given) = (seat.size, seat.given);
        self.restore = seat.restore.map(moved);
        self.fullscreen = seat.fullscreen.map(|full| Fullscreen {
            area: moved(full.area),
            back: moved(full.back),
        });
    }

    /// Where the window is now.
    #[must_use]
    pub fn spot(&self) -> Spot {
        (self.pos, self.maximized(), self.fullscreen.is_some())
    }

    /// Whether the window is maximized.
    #[must_use]
    pub fn maximized(&self) -> bool {
        self.restore.is_some()
    }

    /// Whether the window fills an area, maximized or on the full screen:
    /// it has no place and no size of its own.
    #[must_use]
    pub fn fills(&self) -> bool {
        self.maximized() || self.fullscreen.is_some()
    }

    /// Whether the frame of XP shows around the window.
    fn has_frame(&self) -> bool {
        self.framed && self.fullscreen.is_none()
    }

    /// The kind of its frame.
    #[must_use]
    pub fn frame(&self) -> Sized {
        Frame::of(self.maximized()).sized(self.percent)
    }

    /// The width and height of the frame.
    #[must_use]
    pub fn outer(&self) -> [i32; 2] {
        let size = self.size.unwrap_or([1, 1]);
        if self.has_frame() {
            self.frame().outer(size)
        } else {
            size
        }
    }

    /// The frame in scene coordinates.
    #[must_use]
    pub fn rect(&self) -> Rect {
        let [w, h] = self.outer();
        [self.pos[0], self.pos[1], w, h]
    }

    /// The look of the decoration.
    #[must_use]
    pub fn look(&self, active: bool) -> Look<'_> {
        Look {
            title: &self.title,
            icon: self.icon.as_deref(),
            size: self.size.unwrap_or([1, 1]),
            active,
            maximized: self.fills(),
            pressed: self.pressed,
            hovered: self.hovered,
            percent: self.percent,
            framed: self.has_frame(),
        }
    }

    /// The configure command: the focus, the maximized state and the full
    /// screen, and the size of a window that has one of them or that xp gave
    /// a size. Other windows choose theirs.
    #[must_use]
    pub fn configure(&self, active: bool) -> Command {
        let mut states = Vec::new();
        if active {
            states.push(ToplevelState::Activated);
        }
        let size = if self.maximized() {
            states.push(ToplevelState::Maximized);
            self.size
        } else {
            self.given
        };
        let size = self.fullscreen.map_or(size, |full| {
            states.push(ToplevelState::Fullscreen);
            Some([full.area[2], full.area[3]])
        });
        Command::Configure {
            surface: self.surface.clone(),
            size,
            states,
        }
    }

    /// The decoration in its look and the group at its place. Nothing for
    /// a window that does not show yet.
    pub fn style(&self, theme: &mut Theme, active: bool) -> Vec<Command> {
        if !self.shown {
            return Vec::new();
        }
        let mut commands = decoration::update(theme, &self.surface, &self.look(active));
        if !self.minimized && !self.held {
            commands.push(self.place());
        }
        commands
    }

    /// Moves the group flat to the position of the window.
    #[must_use]
    pub fn place(&self) -> Command {
        Command::Update {
            id: decoration::group_id(&self.surface),
            props: PropsUpdate {
                transform: Some(self.transform()),
                visible: Some(self.shown && !self.minimized),
                size: Some(self.area()),
                ..PropsUpdate::default()
            },
        }
    }

    /// Removes the mesh of the group, at the end of an effect.
    #[must_use]
    pub fn unmesh(&self) -> Command {
        Command::Update {
            id: decoration::group_id(&self.surface),
            props: PropsUpdate {
                mesh: Some(Mesh {
                    cols: 1,
                    rows: 1,
                    points: Vec::new(),
                    depth: Vec::new(),
                }),
                ..PropsUpdate::default()
            },
        }
    }

    /// The top-left corner of the group: the corner of the shadow.
    #[must_use]
    pub fn origin(&self) -> [f64; 2] {
        [
            f64::from(self.pos[0] - SHADOW),
            f64::from(self.pos[1] - SHADOW),
        ]
    }

    /// The size of the group, the frame with its shadow.
    #[must_use]
    pub fn area(&self) -> [f64; 2] {
        decoration::area(self.outer())
    }

    /// The group in scene coordinates: x, y, width and height.
    #[must_use]
    pub fn bounds(&self) -> [f64; 4] {
        let ([x, y], [w, h]) = (self.origin(), self.area());
        [x, y, w, h]
    }

    /// The flat transform of the group.
    #[must_use]
    pub fn transform(&self) -> Transform {
        let [x, y] = self.origin();
        Transform::translate(x, y, 0.0)
    }

    /// The client says its size. A new one is what it made of the size that
    /// it was given, as a terminal does with whole cells, or its own wish;
    /// the old one again, as with a new title, says nothing about that.
    pub fn commit(&mut self, size: [i32; 2]) {
        self.size = Some(size);
        if self.committed.replace(size) != Some(size) {
            self.given = self.given.map(|_| size);
        }
    }

    /// Fills an area, keeping the old frame to restore it.
    /// Before its first commit a window has no size yet; it restores
    /// to the size that it picks (0 in a configure).
    pub fn maximize(&mut self, area: Rect) {
        if self.restore.is_none() {
            let [w, h] = self.size.unwrap_or([0, 0]);
            self.restore = Some([self.pos[0], self.pos[1], w, h]);
        }
        let [x, y, w, h] = area;
        self.pos = [x, y];
        self.size = Some(if self.framed {
            Frame::Maximized.sized(self.percent).inner([w, h])
        } else {
            [w, h]
        });
    }

    /// Ends the maximized state; returns the configure with the old size.
    pub fn unmaximize(&mut self, active: bool) -> Option<Command> {
        let [x, y, w, h] = self.restore.take()?;
        self.pos = [x, y];
        let size = (w > 0 && h > 0).then_some([w, h]);
        (self.size, self.given) = (size, size);
        self.placeless = size.is_none();
        let states = if active {
            vec![ToplevelState::Activated]
        } else {
            Vec::new()
        };
        Some(Command::Configure {
            surface: self.surface.clone(),
            size,
            states,
        })
    }

    /// Fills an output on the full screen, keeping what it was before.
    pub fn fill(&mut self, area: Rect) {
        let [w, h] = self.size.unwrap_or([0, 0]);
        let before = [self.pos[0], self.pos[1], w, h];
        let back = self.fullscreen.map_or(before, |full| full.back);
        self.fullscreen = Some(Fullscreen { area, back });
        self.pos = [area[0], area[1]];
        self.size = Some([area[2], area[3]]);
    }

    /// Ends the full screen, a maximized window in the area `usable`: the
    /// configure with the size of before.
    pub fn end_fullscreen(&mut self, usable: Rect, active: bool) -> Option<Command> {
        let [x, y, w, h] = self.fullscreen.take()?.back;
        self.pos = [x, y];
        self.size = (w > 0 && h > 0).then_some([w, h]);
        self.given = self.size;
        self.placeless = self.size.is_none();
        if self.maximized() {
            self.maximize(usable);
        }
        let mut command = self.configure(active);
        if let Command::Configure { size, .. } = &mut command {
            *size = self.size;
        }
        Some(command)
    }

    /// Puts the frame into a rectangle, unmaximized: the configure with
    /// the new client size.
    pub fn fit(&mut self, [x, y, w, h]: Rect, active: bool) -> Command {
        self.restore = None;
        self.pos = [x, y];
        let size = if self.framed {
            Frame::Window.sized(self.percent).inner([w, h])
        } else {
            [w, h]
        };
        (self.size, self.given) = (Some(size), Some(size));
        let states = if active {
            vec![ToplevelState::Activated]
        } else {
            Vec::new()
        };
        Command::Configure {
            surface: self.surface.clone(),
            size: Some(size),
            states,
        }
    }

    /// Whether a point in scene coordinates is on the icon of the title
    /// bar.
    #[must_use]
    pub fn on_icon(&self, [px, py]: [f64; 2]) -> bool {
        let [ix, iy, iw, ih] = self.frame().icon();
        let (x, y) = (f64::from(self.pos[0] + ix), f64::from(self.pos[1] + iy));
        self.framed
            && self.icon.is_some()
            && (x..x + f64::from(iw)).contains(&px)
            && (y..y + f64::from(ih)).contains(&py)
    }

    /// Whether a point in scene coordinates is on a button.
    #[must_use]
    pub fn on_button(&self, button: Button, [px, py]: [f64; 2]) -> bool {
        let [bx, by, bw, bh] = self.frame().button(self.outer()[0], button);
        let (x, y) = (f64::from(self.pos[0] + bx), f64::from(self.pos[1] + by));
        (x..x + f64::from(bw)).contains(&px) && (y..y + f64::from(bh)).contains(&py)
    }
}

impl Window {
    /// The edges of the border under a point, for a resize; never for a
    /// window that fills an area. A window that draws its own frame has only
    /// the grip outside it.
    #[must_use]
    pub fn edges(&self, point: [f64; 2]) -> Option<Edges> {
        if self.fills() || !self.shown || self.minimized {
            return None;
        }
        let inside = if self.framed {
            Frame::Window.border()
        } else {
            0
        };
        edges_at(self.rect(), inside, point)
    }

    /// The smallest frame, for a resize.
    #[must_use]
    pub fn min_frame(&self) -> [i32; 2] {
        if !self.framed {
            return [1, 1];
        }
        let frame = Frame::Window.sized(self.percent);
        [frame.pixels(MIN_WIDTH), frame.outer([0, 1])[1]]
    }

    /// Asks for a new frame during a resize: the client gets a configure
    /// and its frame follows its commit.
    #[must_use]
    pub fn resize_to(&mut self, [_, _, w, h]: Rect, active: bool) -> Command {
        let size = if self.framed {
            Frame::Window.sized(self.percent).inner([w, h])
        } else {
            [w, h]
        };
        self.given = Some(size);
        let states = if active {
            vec![ToplevelState::Activated]
        } else {
            Vec::new()
        };
        Command::Configure {
            surface: self.surface.clone(),
            size: Some(size),
            states,
        }
    }
}

/// A frame moved into an area, and shrunk to it where it does not fit.
#[must_use]
pub fn inside([x, y, w, h]: Rect, [ax, ay, aw, ah]: Rect) -> Rect {
    let [w, h] = [w.min(aw), h.min(ah)];
    [x.clamp(ax, ax + aw - w), y.clamp(ay, ay + ah - h), w, h]
}

/// The place of a frame of a size in the middle of another frame, moved
/// into an area.
#[must_use]
pub fn amid([w, h]: [i32; 2], [x, y, ow, oh]: Rect, area: Rect) -> [i32; 2] {
    let [x, y, ..] = inside([x + (ow - w) / 2, y + (oh - h) / 2, w, h], area);
    [x, y]
}

/// The title of a window: its title, else its application id.
#[must_use]
pub fn title_of(title: Option<&str>, app_id: Option<&str>) -> String {
    title
        .filter(|t| !t.trim().is_empty())
        .or(app_id)
        .unwrap_or("Window")
        .to_string()
}

/// The places of new windows: cascaded from the top-left corner of an
/// area, right of the desktop icons, 30 pixels per window, back at the
/// corner when a window would leave the area. A window that leaves no
/// room for a step down steps to the right alone, and the other way round.
#[derive(Default)]
pub struct Places {
    next: i32,
    corner: i32,
}

impl Places {
    /// The turn of a new window, taken when the window comes.
    pub fn turn(&mut self) -> i32 {
        self.next += 1;
        self.next - 1
    }

    /// The place of the window of a turn, once the window has a size:
    /// the windows cascade in the order of their turns, also when a
    /// later one has its size first. `icons` is how far the desktop icons
    /// reach into the area (0 with none), and `step` the height of a title
    /// bar, so that each title shows above the next window. A window larger
    /// than the area starts at its corner.
    pub fn place(
        &mut self,
        turn: i32,
        [w, h]: [i32; 2],
        [ax, ay, aw, ah]: Rect,
        [icons, step]: [i32; 2],
    ) -> [i32; 2] {
        let steps = [icons + 24 + step + w <= aw, 24 + step + h <= ah];
        let at = |n: i32| {
            let [right, down] = steps.map(|on| if on { step * n } else { 0 });
            [ax + icons + 24 + right, ay + 24 + down]
        };
        let mut pos = at((turn - self.corner).max(0));
        if (steps[0] && pos[0] + w > ax + aw) || (steps[1] && pos[1] + h > ay + ah) {
            self.corner = turn;
            pos = at(0);
        }
        [
            pos[0].min(ax + aw - w).max(ax),
            pos[1].min(ay + ah - h).max(ay),
        ]
    }
}

/// The frames of `count` windows tiled over an area: in rows one above
/// the other, or in columns side by side. The last one takes the pixels
/// that the division leaves.
/// ponytail: strips only; XP tiles four and more windows in a grid.
#[allow(clippy::many_single_char_names, reason = "coordinates")]
#[must_use]
pub fn tile(count: usize, [x, y, w, h]: Rect, columns: bool) -> Vec<Rect> {
    let n = i32::try_from(count.max(1)).unwrap_or(i32::MAX);
    (0..n)
        .map(|i| {
            let (along, start) = if columns { (w, x) } else { (h, y) };
            let step = along / n;
            let from = start + i * step;
            let size = if i == n - 1 {
                start + along - from
            } else {
                step
            };
            if columns {
                [from, y, size, h]
            } else {
                [x, from, w, size]
            }
        })
        .take(count)
        .collect()
}

#[cfg(test)]
mod tests;
