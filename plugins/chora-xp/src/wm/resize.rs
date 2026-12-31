//! The resize of a window from the edges and corners of its frame: the
//! drag asks for the new size once per frame of the effects, and the
//! opposite edges stay where they are ([`chora_kit::wm::resize`]).

use chora_kit::wm::resize::{Edges, Resize};
use chora_scene::Command;

use super::Wm;
use crate::theme::Rect;

impl Wm {
    /// A press on the border of a window starts a resize. A window that
    /// still wobbles stops: it does not wobble while it resizes.
    pub(super) fn start_resize(
        &mut self,
        surface: &str,
        edges: Edges,
        from: Rect,
        start: [f64; 2],
    ) -> Vec<Command> {
        let mut commands = Vec::new();
        let wobbles = self.effects.driver.cancel_wobble(surface);
        if let Some(i) = self.index(surface) {
            commands.extend(wobbles.then(|| self.windows[i].unmesh()));
        }
        self.resize = Some(Resize::new(surface, edges, from, start));
        commands
    }

    /// The pointer moved while it holds a border. False without a resize.
    pub(super) fn pull_resize(&mut self, position: [f64; 2]) -> bool {
        let Some(mut resize) = self.resize.take_if(|r| r.pulls()) else {
            return false;
        };
        let min = (self.index(&resize.surface)).map_or([1, 1], |i| {
            self.windows[i].away = None;
            self.windows[i].min_frame()
        });
        resize.pull(position, min);
        self.resize = Some(resize);
        true
    }

    /// The release of the button ends a resize at the last frame that
    /// the pointer wants; `None` without a resize.
    pub(super) fn release_resize(&mut self, position: [f64; 2]) -> Option<Vec<Command>> {
        if !self.pull_resize(position) {
            return None;
        }
        if let Some(resize) = &mut self.resize {
            resize.release();
        }
        let commands = self.resize_frame();
        if let Some(i) = self.resize.as_ref().and_then(|r| self.index(&r.surface)) {
            self.anchor(i);
        }
        Some(commands)
    }

    /// Whether a resize waits for its next frame.
    pub(super) fn resize_due(&self) -> bool {
        self.resize.as_ref().is_some_and(Resize::due)
    }

    /// Asks for the frame that the pointer wants: a configure to the
    /// client.
    pub(super) fn resize_frame(&mut self) -> Vec<Command> {
        let Some(rect) = self.resize.as_mut().and_then(Resize::take) else {
            return Vec::new();
        };
        let window = self.resize.as_ref().and_then(|r| self.index(&r.surface));
        let Some(i) = window else {
            return Vec::new();
        };
        let active = self.is_active(&self.windows[i].surface);
        let configure = self.windows[i].resize_to(rect, active);
        let asked = match (&configure, &mut self.resize) {
            (Command::Configure { size: Some(s), .. }, Some(resize)) => resize.ask(*s),
            _ => false,
        };
        if asked { vec![configure] } else { Vec::new() }
    }

    /// A client committed a size during or right after a resize: its
    /// frame keeps the edges that the drag does not move. The resize ends
    /// with the commit of the last size it asked for, or once something
    /// else placed the window.
    pub(super) fn anchor(&mut self, i: usize) {
        let win = &mut self.windows[i];
        let Some(resize) = (self.resize.as_mut()).filter(|r| r.surface == win.surface) else {
            return;
        };
        let to = (resize.follow(win.pos, win.outer())).filter(|_| !win.fills());
        win.pos = to.unwrap_or(win.pos);
        if to.is_none() || resize.ends_with(win.size) {
            self.resize = None;
        }
    }
}
