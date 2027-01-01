//! The size of a floating window, which it has again after it filled the
//! screen: its client is asked for it until it commits a size that does
//! not fill the screen. Without a place of their own the floating windows
//! stand in steps from the centre.

use super::{Layout, NewWindow, Output, Placement, States, Window, Wm, placement};
use crate::closer;

/// How far the next floating window stands from the last one, right and
/// down, and after how many the steps begin again.
const STEP: i32 = 32;
const STEPS: usize = 8;

impl Window {
    /// Whether the window fills its output, or a side of it.
    pub(super) fn fills(&self) -> bool {
        self.fullscreen || self.maximized != (false, false)
    }
}

impl Wm {
    /// Changes the states of a window. One that floats and fills the screen
    /// from now on keeps its size for later; a tile needs none.
    pub(super) fn change(&mut self, id: &str, change: impl FnOnce(&mut Window)) {
        let floats = self.window(id).is_some_and(|w| !self.tiles(w));
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let free = window.size.filter(|_| floats && !window.fills());
        let full = window.fullscreen;
        change(window);
        let turned = window.fullscreen != full;
        if window.fills() {
            window.free = window.free.or(free);
        }
        if let Some(desk) = self.desk.as_mut().filter(|_| turned) {
            desk.full.retain(|known| known != id);
        }
        let tiles = self.window(id).is_some_and(|w| self.tiles(w));
        if let Some(window) = self.window_mut(id).filter(|_| tiles) {
            window.free = None;
        }
    }

    /// The placement of a window that does not tile. One that floats and
    /// that nobody placed stands a step from the centre for each one that
    /// floated on its tags before, inside the work area. Its button lies
    /// above it; without the room for that on its edge, or nowhere on a dialog.
    pub(super) fn stepped(&self, window: &Window, output: &Output, activated: bool) -> Placement {
        let style = &self.config.look;
        let look = (self.config.gaps().0, style.radius, style.border);
        let mut placed = float(window, output, activated, look);
        let [ax, ay, aw, ah] = output.area;
        let above = closer::headroom(self.config.common.system.appearance.zoom());
        let fills = window.fullscreen || window.maximized == (true, true);
        let room = |at: Option<[i32; 2]>| {
            let room = at.filter(|_| !fills).map(|[_, y]| y - ay);
            room.filter(|room| window.parent.is_some() || f64::from(*room) >= above)
        };
        placed.room = room(placed.at);
        let Some([x, y]) = placed.at.filter(|_| window.at.is_none() && !window.fills()) else {
            return placed;
        };
        let free = |w: &&Window| {
            let layout = self.layout_of(w) == Some(Layout::Floating);
            w.output == window.output && w.tags & window.tags != 0 && (w.floating || layout)
        };
        let mut before: Vec<&str> = (self.windows.iter().filter(free))
            .map(|w| w.id.as_str())
            .collect();
        if self.config.new_window == NewWindow::Master {
            before.reverse();
        }
        let nth = before.iter().position(|id| *id == window.id).unwrap_or(0);
        let step = i32::try_from(nth % STEPS).map_or(0, |n| n * STEP);
        let [w, h] = placed.frame;
        placed.at = Some([
            (x + step).min(ax + aw - w).max(x),
            (y + step).min(ay + ah - h).max(y),
        ]);
        placed.room = room(placed.at);
        placed
    }

    /// Whether a size reaches over the work area of the output of a window,
    /// beside the open helper panel.
    pub(super) fn fills_area(&self, id: &str, [w, h]: [i32; 2]) -> bool {
        let name = self.window(id).map(|w| &w.output);
        let output = self.outputs.iter().find(|o| Some(&o.name) == name);
        output.is_some_and(|o| {
            let [.., aw, ah] = o.beside_panel();
            w >= aw || h >= ah
        })
    }
}

/// The placement of a window that does not tile: the whole output for a
/// fullscreen one, else inside the work area, and a maximized one beside the
/// open helper panel, as the tiles; a window as large as the room of the tiles or
/// larger is asked to fit there, and one that does not obey is at the top
/// left of that room.
fn float(
    window: &Window,
    output: &Output,
    activated: bool,
    (gap, radius, border): (i32, u16, u16),
) -> Placement {
    if window.fullscreen {
        let [x, y, w, h] = output.full;
        let states = States {
            fullscreen: true,
            activated,
            ..States::default()
        };
        return placement(window, [x, y], Some([w, h]), states);
    }
    let (radius, border) = if window.maximized == (true, true) {
        (0, 0)
    } else {
        (radius, border)
    };
    let [ax, ay, aw, ah] = if window.fills() {
        output.beside_panel()
    } else {
        output.area
    };
    let [sw, sh] = window.free.or(window.size).unwrap_or([aw / 2, ah / 2]);
    let (mx, my) = window.maximized;
    let (rw, rh) = (aw - 2 * gap, ah - 2 * gap);
    let asks = mx || my || sw >= rw || sh >= rh || window.free.is_some();
    let (w, h) = (
        if mx { aw } else { sw.min(rw) },
        if my { ah } else { sh.min(rh) },
    );
    let at = match window.at {
        Some([x, y]) if !(mx || my) => [
            (ax + x).min(ax + aw - w).max(ax),
            (ay + y).min(ay + ah - h).max(ay),
        ],
        _ => [ax + (aw - w) / 2, ay + (ah - h) / 2],
    };
    let states = States {
        maximized: mx && my,
        activated,
        ..States::default()
    };
    let mut placed = placement(window, at, asks.then_some([w, h]), states);
    placed.radius = radius;
    placed.border = border;
    placed
}

#[cfg(test)]
mod tests;
