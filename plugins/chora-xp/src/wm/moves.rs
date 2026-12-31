//! The moves that a window asks for itself (`xdg_toplevel.move`), as a
//! program that draws its own title bar does: the core sends the press,
//! the moves and the release with the binding `move`, and they drag the
//! window as its title bar of xp would. So does a drag that another
//! window manager hands over with its window.

use chora_kit::give;
use chora_scene::{Binding, GivenGrab, ipc::PressState};

use super::{Command, Wm, screen};
use crate::theme::pixel;

/// The binding of the moves that a window asks for.
#[expect(clippy::expect_used, reason = "a binding of the kit parses")]
pub(super) fn binding() -> Binding {
    give::MOVE.parse().expect("move is a binding")
}

impl Wm {
    /// The press or the release of `move`.
    pub(super) fn client_drag(
        &mut self,
        surface: Option<&str>,
        state: PressState,
        position: [f64; 2],
        grab: Option<GivenGrab>,
    ) -> Vec<Command> {
        if state == PressState::Released {
            return if self.drag.is_some() {
                self.released("", position)
            } else {
                Vec::new()
            };
        }
        let Some(surface) = surface else {
            return Vec::new();
        };
        let mut commands = self.activate(surface);
        let Some(i) = self.index(surface) else {
            return commands;
        };
        let loose = grab.is_none() && self.windows[i].maximized();
        if self.windows[i].fullscreen.is_some() {
            return commands;
        }
        if let Some(grab) = &grab {
            let [w, h] = self.windows[i].outer().map(f64::from);
            let point = [grab.point[0].clamp(0.0, w), grab.point[1].clamp(0.0, h)];
            self.windows[i].pos = pixel([position[0] - point[0], position[1] - point[1]]);
            commands.push(self.windows[i].place());
        } else if loose {
            commands.extend(self.restore_under(i, position));
        }
        commands.extend(self.start_drag(surface, position));
        if let Some(drag) = &mut self.drag {
            drag.loose = loose;
        }
        if let Some(springs) = grab.and_then(|grab| grab.wobble) {
            let origin = self.windows[i].origin();
            (self.effects.driver).take_springs(surface, origin, &springs);
        }
        commands
    }

    /// A maximized window that its title bar pulls off comes back in its
    /// size of before, with the pointer at the same part of its width.
    fn restore_under(&mut self, i: usize, position: [f64; 2]) -> Vec<Command> {
        let active = self.is_active(&self.windows[i].surface);
        let w = &mut self.windows[i];
        let ([x, y, full, _], [px, _]) = (w.rect(), pixel(position));
        let mut commands = Vec::from_iter(w.unmaximize(active));
        let width = w.size.map_or(full / 2, |_| w.outer()[0]);
        w.pos = [px - (px - x) * width / full.max(1), y];
        w.placeless = false;
        if w.size.is_some() {
            commands.extend(w.style(&mut self.theme, active));
        }
        commands
    }

    /// A maximized window that a drag pulled off keeps its size of before,
    /// unless the screen at `point`, where it lands, has no room for it.
    pub(super) fn fit_loose(&mut self, surface: &str, point: [i32; 2]) -> Vec<Command> {
        let area = screen::usable(self.screens.iter().find(|s| s.contains(point)));
        let larger = |i: &usize| {
            let [w, h] = self.windows[*i].outer();
            w > area[2] || h > area[3]
        };
        match self.index(surface).filter(larger) {
            Some(i) => self.keep_inside(&[i], area),
            None => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests;
