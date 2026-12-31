//! A floating window that the pointer resizes: the binding of `resize`
//! held on it moves the corner next to the pointer ([`Resize`]).

use crate::{
    Tiling,
    commands::configure,
    config::{Action, Own},
};
use chora_kit::wm::resize::{Edges, Resize};
use chora_scene::{
    Event,
    ipc::{ClientError, PressState},
};

/// The smallest size that the pointer gives a window.
const MIN: [i32; 2] = [64, 48];

impl Tiling {
    /// The events of a resize: its button, the pointer while the button is
    /// down, and the commits of the window. `None` for any other event.
    pub(super) fn resize_event(&mut self, event: &Event) -> Option<Result<(), ClientError>> {
        match event {
            Event::InputButton {
                binding,
                state,
                position,
                .. // injected: hears drops an injected event unless tiling accepts them
            } if self.resizes(binding) => Some(self.resize_button(*state, *position)),
            Event::InputMoved {
                binding, position, .. // injected: hears drops an injected event unless tiling accepts them
            } if self.resizes(binding) => Some(self.resize_to(*position)),
            Event::SurfaceChanged {
                surface,
                size: Some(size),
                ..
            } if self.follow_resize(surface, *size) => {
                Some(self.relayout_still())
            }
            _ => None,
        }
    }

    /// Whether a binding resizes.
    fn resizes(&self, binding: &str) -> bool {
        matches!(self.rt.action(binding), Some(Action::Look(Own::Resize)))
    }

    /// The button of a resize: the press takes the floating window under
    /// the pointer, the release asks for the last size.
    fn resize_button(&mut self, state: PressState, point: [f64; 2]) -> Result<(), ClientError> {
        if state == PressState::Released {
            self.resize_to(point)?;
            if let Some(resize) = &mut self.resize {
                resize.release();
            }
            return Ok(());
        }
        let Some(id) = self.window_at(point) else {
            return Ok(());
        };
        let place = self
            .wm
            .free_area(&id)
            .and(self.sent.get(&id))
            .and_then(|p| p.at);
        self.resize = place.zip(self.wm.committed(&id)).map(|([x, y], [w, h])| {
            let from = [x, y, w, h];
            Resize::new(&id, Edges::nearest(from, point), from, point)
        });
        self.wm.focus(&id);
        self.relayout()
    }

    /// The pointer moved while it resizes a window: its client is asked for
    /// the new size, no further than the work area. The window follows what
    /// the client commits ([`Self::follow_resize`]).
    fn resize_to(&mut self, point: [f64; 2]) -> Result<(), ClientError> {
        let Some(resize) = self.resize.as_mut().filter(|r| r.pulls()) else {
            return Ok(());
        };
        resize.pull(point, MIN);
        let area = self.wm.free_area(&resize.surface);
        let (Some([x, y, w, h]), Some([ax, ay, aw, ah])) = (resize.take(), area) else {
            return Ok(());
        };
        let size = [
            (x + w).min(ax + aw) - x.max(ax),
            (y + h).min(ay + ah) - y.max(ay),
        ];
        if !resize.ask(size) {
            return Ok(());
        }
        let id = resize.surface.clone();
        let states = self.sent.get(&id).map(|p| p.states).unwrap_or_default();
        self.apply(vec![configure(&id, Some(size), states)])
    }

    /// The client of the resized window committed a size: the corner across
    /// from the pointer stays where it is, at once and without a slide. That
    /// size counts as asked, so no old step goes out after the newest one.
    fn follow_resize(&mut self, id: &str, size: [i32; 2]) -> bool {
        let Some(mut resize) = self.resize.take_if(|r| r.surface == id) else {
            return false;
        };
        let at = self.sent.get(id).and_then(|p| p.at);
        let free = self.wm.free_area(id).is_some();
        let Some(to) = at.filter(|_| free).and_then(|at| resize.follow(at, size)) else {
            return false;
        };
        let middle = [0, 1].map(|axis| f64::from(to[axis]) + f64::from(size[axis]) / 2.0);
        self.wm.set_size(id, size);
        if let Some(asked) = self.sent.get_mut(id).and_then(|sent| sent.size.as_mut()) {
            *asked = size;
        }
        self.wm.place(id, to, middle);
        if !resize.ends_with(Some(size)) {
            self.resize = Some(resize);
        }
        true
    }
}

#[cfg(test)]
#[path = "resize_tests.rs"]
mod tests;
