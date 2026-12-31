//! The window under the pointer, and the focus that follows it.

use crate::{NAME, Tiling, inside};
use chora_scene::Event;

impl Tiling {
    /// The topmost shown window at a point in scene coordinates.
    pub(crate) fn window_at(&self, [px, py]: [f64; 2]) -> Option<String> {
        let rect = |id: &String| {
            let placement = self.sent.get(id)?;
            let window = self.wm.windows.iter().find(|w| &w.id == id)?;
            let [x, y] = placement.at?;
            let [w, h] = placement.size.or(window.size)?;
            Some([x, y, w, h].map(f64::from))
        };
        let hit = |id: &&String| rect(id).is_some_and(|r| inside(r, [px, py]));
        self.order.iter().rev().find(hit).cloned()
    }

    /// The pointer came over a window or pressed one, or pressed anywhere
    /// on an output: whether that changes what is current. None for any
    /// other event.
    pub(crate) fn follow_pointer(&mut self, event: &Event) -> Option<bool> {
        Some(match event {
            Event::PointerEntered { node, moved, .. } => self.pointer_focus(node, false, *moved), // injected: hears drops it
            Event::PointerPressed { node, .. } => self.pointer_focus(node, true, true), // injected: hears drops it
            Event::OutputPressed { output, .. } => self.wm.press_output(output), // injected: hears drops it
            _ => return None,
        })
    }

    /// Focuses a window under the pointer. While another window manager
    /// has the focus, the focused window of tiling takes it again.
    pub(crate) fn pointer_focus(&mut self, node: &str, clicked: bool, moved: bool) -> bool {
        let lost = self.focus.lost_to_other(NAME);
        let took = self.wm.pointer_focus(node, clicked, moved, lost);
        if took && lost {
            self.focus.reclaim();
        }
        took
    }
}
