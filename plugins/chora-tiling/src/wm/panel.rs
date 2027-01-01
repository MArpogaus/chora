//! The open helper panel at a side of an output: the tiles, a maximized
//! window and the settings keep clear of it.

use super::{Output, Rect, Wm, layout};

impl Output {
    /// The work area without the width of the open helper panel, which tells
    /// its place on its output.
    pub(super) fn beside_panel(&self) -> Rect {
        let [left, top, ..] = self.full;
        let panel = self.panel.map(|[x, y, w, h]| [x + left, y + top, w, h]);
        layout::beside(self.area, panel)
    }
}

impl Wm {
    /// Reserves the width of the helper panel `rect` on the output `name`
    /// (none gives it back); whether anything changed.
    pub fn set_panel(&mut self, name: &str, rect: Option<Rect>) -> bool {
        let mut changed = false;
        for output in &mut self.outputs {
            let wanted = if output.name == name { rect } else { None };
            changed |= output.panel != wanted;
            output.panel = wanted;
        }
        changed
    }

    /// Where the room beside the open helper panel starts on the current
    /// output, and how wide it is.
    pub fn beside_panel(&self) -> Option<[f64; 2]> {
        let output = self.outputs.get(self.current)?;
        let ([x, _, w, _], [left, _, wide, _]) = (output.area, output.full);
        let [from, _, free, _] = output.beside_panel();
        let start = if from == x { 0 } else { from - left };
        let end = if from + free == x + w {
            wide
        } else {
            from + free - left
        };
        Some([f64::from(start), f64::from(end - start)])
    }
}
