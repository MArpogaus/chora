//! The size of a floating window, which it has again after it filled the
//! screen: its client is asked for it until it commits a size that does
//! not fill the screen. Without a place of their own the floating windows
//! stand in steps from the centre.

use super::{Layout, NewWindow, Output, Placement, States, Window, Wm, placement, shown};

/// How far the next floating window stands from the last one, right and
/// down, and after how many the steps begin again.
const STEP: i32 = 32;
const STEPS: usize = 8;

/// The share of the work area that a window gets at most when it starts to
/// float, a numerator and a denominator, so that the desk stays in sight.
const DESK: [i32; 2] = [4, 5];

impl Window {
    /// Whether the window fills its output, or a side of it.
    pub(super) fn fills(&self) -> bool {
        self.fullscreen || self.maximized != (false, false)
    }
}

impl Wm {
    /// Changes the states of a window. One that floats and fills the screen
    /// from now on keeps its size for later; a tile needs none. A tile that
    /// starts to float may choose a size, unless it still owes the one of
    /// its cell, which would pass for its choice.
    pub(super) fn change(&mut self, id: &str, change: impl FnOnce(&mut Window)) {
        let floats = self.window(id).is_some_and(|w| !self.tiles(w));
        let cell = self.arrange().into_iter().find(|p| p.id == id);
        let cell = cell.and_then(|p| p.size).filter(|_| !floats);
        let Some(window) = self.window_mut(id) else {
            return;
        };
        let free = window.size.filter(|_| floats && !window.fills());
        change(window);
        if window.fills() {
            window.free = window.free.or(free);
        }
        let tiles = self.window(id).is_some_and(|w| self.tiles(w));
        let Some(window) = self.window_mut(id) else {
            return;
        };
        if tiles {
            window.free = None;
        }
        if tiles || !floats {
            window.less = None;
            window.loose = !tiles && cell.is_some() && cell == window.size;
        }
    }

    /// The placement of a window that does not tile. One that floats and
    /// that nobody placed stands a step from the centre for each one that
    /// floated on its tags before, inside the work area.
    pub(super) fn stepped(&self, window: &Window, output: &Output, activated: bool) -> Placement {
        let style = &self.config.look;
        let look = (self.config.gaps().0, style.radius, style.border);
        let mut placed = float(window, output, activated, look);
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
        let [ax, ay, aw, ah] = output.area;
        let [w, h] = placed.frame;
        placed.at = Some([
            (x + step).min(ax + aw - w).max(x),
            (y + step).min(ay + ah - h).max(y),
        ]);
        placed
    }

    /// Notes a new size of a window that `floats` or tiles. The first one
    /// that it chose as a floating window is asked to leave some of the desk
    /// in sight, but a dialog keeps its size. Once it did so the size that it
    /// has is the one that it is asked for: without one it would go back to
    /// its own.
    pub(super) fn chose_size(
        &mut self,
        id: &str,
        before: Option<[i32; 2]>,
        size: [i32; 2],
        floats: bool,
    ) {
        let shows = self.window(id).is_some_and(|w| self.shows(w));
        let name = self.window(id).map(|w| &w.output);
        let output = self.outputs.iter().find(|o| Some(&o.name) == name);
        let area = output.map(|o| [o.area[2], o.area[3]]);
        let Some(window) = (self.window_mut(id)).filter(|w| shows && shown(size) && !w.fills())
        else {
            return;
        };
        let first = std::mem::take(&mut window.loose);
        if !floats {
            window.less = None;
        } else if let Some(less) = window.less {
            if before == Some(less) || (size[0] <= less[0] && size[1] <= less[1]) {
                window.less = Some(size);
            }
        } else if let Some([aw, ah]) = area.filter(|_| first && window.parent.is_none()) {
            let [part, whole] = DESK;
            let less = [
                size[0].min(aw * part / whole),
                size[1].min(ah * part / whole),
            ];
            window.less = Some(less).filter(|less| *less != size);
        }
    }

    /// Lets a window float that cannot change its size: nobody asks it for
    /// another one.
    pub fn float_fixed(&mut self, id: &str) {
        self.set_floating(id, true);
        self.held_by_hand(id);
    }

    /// A person decides on the size of a window from now on.
    pub fn held_by_hand(&mut self, id: &str) {
        if let Some(window) = self.window_mut(id) {
            window.loose = false;
            window.less = window.less.and(window.size);
        }
    }

    /// The size that a window counts as asked for, since it was asked for
    /// less and answered with another one: its commit is no reason to ask
    /// again. One that grew by itself past the room of the tiles is asked to
    /// fit there, and one that a person made so large is not.
    pub fn settled(&self, id: &str, by_hand: bool) -> Option<[i32; 2]> {
        let window = self.window(id).filter(|w| w.less == w.size && !w.fills())?;
        let placed = self.arrange().into_iter().find(|p| p.id == window.id)?;
        (window.less.and(placed.size)).filter(|size| by_hand || Some(*size) == window.size)
    }

    /// Whether a size reaches over the work area of the output of a window.
    pub(super) fn fills_area(&self, id: &str, [w, h]: [i32; 2]) -> bool {
        let name = self.window(id).map(|w| &w.output);
        let output = self.outputs.iter().find(|o| Some(&o.name) == name);
        output.is_some_and(|o| w >= o.area[2] || h >= o.area[3])
    }
}

/// The placement of a window that does not tile: the whole output for a
/// fullscreen one, else inside the work area; a window as large as the room of the tiles or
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
    let [ax, ay, aw, ah] = output.area;
    let [sw, sh] = window.free.or(window.size).unwrap_or([aw / 2, ah / 2]);
    let (mx, my) = window.maximized;
    let (rw, rh) = (aw - 2 * gap, ah - 2 * gap);
    let asks = mx || my || sw >= rw || sh >= rh || window.free.or(window.less).is_some();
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
    let less = window.less.filter(|_| !mx && !my && window.free.is_none());
    let size = less.map_or([w, h], |[w, h]| [w.min(rw), h.min(rh)]);
    let mut placed = placement(window, at, asks.then_some(size), states);
    placed.frame = [w, h];
    placed.radius = radius;
    placed.border = border;
    placed
}

#[cfg(test)]
mod tests;
