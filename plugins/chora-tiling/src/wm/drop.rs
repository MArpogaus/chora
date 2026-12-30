//! A window in the hand: where it lies during a drag and where it goes.

use super::{Placement, Wm, nonzero};

impl Placement {
    /// Whether the slot holds a point in scene coordinates.
    fn covers(&self, point: [f64; 2]) -> bool {
        self.at.zip(self.size).is_some_and(|(at, size)| {
            (0..2).all(|i| (f64::from(at[i])..f64::from(at[i] + size[i])).contains(&point[i]))
        })
    }
}

impl Wm {
    /// Puts a window that does not tile at a point in scene coordinates,
    /// for a drag: the output of tiling under the `pointer` takes it, else
    /// it stays on its own. False for a window that tiles, and without a
    /// change.
    pub fn place(&mut self, id: &str, [x, y]: [i32; 2], pointer: [f64; 2]) -> bool {
        let Some(window) = self.window(id).filter(|w| !self.tiles(w)) else {
            return false;
        };
        let own = self.outputs.iter().position(|o| o.name == window.output);
        let Some(output) = self.output_at(pointer).or(own).map(|i| &self.outputs[i]) else {
            return false;
        };
        let (name, tags, [ax, ay, ..]) = (output.name.clone(), output.selected, output.area);
        let Some(window) = self.window_mut(id) else {
            return false;
        };
        let at = Some([x - ax, y - ay]);
        let same = window.output == name;
        if same && window.at == at {
            return false;
        }
        window.at = at;
        if !same {
            (window.output, window.tags) = (name, nonzero(tags));
            self.focus(id);
        }
        true
    }

    /// Brings a window to the output of tiling under a point in scene
    /// coordinates. False on its own output and outside of all.
    pub fn bring_to(&mut self, id: &str, point: [f64; 2]) -> bool {
        (self.output_at(point)).is_some_and(|index| self.move_to_output(id, index))
    }

    /// Lets a window go at a point in scene coordinates: it goes to the
    /// output of tiling there, and a tile takes the slot under the point.
    pub fn drop_at(&mut self, id: &str, point: [f64; 2]) {
        self.bring_to(id, point);
        let tiles = |id: &str| self.window(id).is_some_and(|w| self.tiles(w));
        if !tiles(id) {
            return;
        }
        let under: Vec<String> = (self.arrange().into_iter())
            .filter(|p| tiles(&p.id) && p.covers(point))
            .map(|p| p.id)
            .collect();
        if let Some(under) = under.first().filter(|_| !under.iter().any(|u| u == id)) {
            self.swap_windows(id, under);
        }
    }

    /// The slot that a tile gets when it is let go at a point, as `x, y, w,
    /// h` in scene coordinates. None for the one that it has, and for a
    /// window that does not tile there.
    pub fn landing(&self, id: &str, point: [f64; 2]) -> Option<[f64; 4]> {
        let slot = |wm: &Self| {
            let places = wm.arrange();
            let place = places.iter().find(|p| p.id == id)?;
            let ([x, y], [w, h]) = place.at.zip(place.size)?;
            Some([x, y, w, h].map(f64::from))
        };
        self.window(id).filter(|w| self.tiles(w))?;
        let mut later = self.clone();
        later.drop_at(id, point);
        later.window(id).filter(|w| later.tiles(w))?;
        slot(&later).filter(|there| slot(self).as_ref() != Some(there))
    }
}
