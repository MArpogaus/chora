//! Alt+Tab: the windows of the panes, the most recent first. In the room
//! the camera flies to the chosen one; in a face the window manager of the
//! face switches between its own.

use chora_kit::{
    switch::{self, Step, Switch},
    wm::focus,
};
use chora_scene::ipc::ClientError;
use serde_json::Value;

use super::Construct;

/// The windows that had the keyboard, the latest first.
#[derive(Default)]
pub(crate) struct Recent {
    order: Vec<String>,
    /// The window that Tab chose while Alt is still down: the order stays
    /// until the release, so that each Tab goes one window further back.
    chosen: Option<String>,
}

impl Recent {
    /// `surface` got the keyboard.
    pub(crate) fn noted(&mut self, surface: &str) {
        if self.chosen.is_none() {
            self.front(surface.to_owned());
        }
    }

    /// The window that had the keyboard before the latest one.
    pub(crate) fn before(&self) -> Option<&str> {
        self.order.get(1).map(String::as_str)
    }

    /// The window `surface` closed.
    pub(crate) fn gone(&mut self, surface: &str) {
        self.order.retain(|s| s != surface);
        self.chosen.take_if(|s| s == surface);
    }

    fn front(&mut self, surface: String) {
        self.order.retain(|s| *s != surface);
        self.order.insert(0, surface);
    }

    /// The window `by` steps after the chosen one, else after `at`, the one
    /// that the person is in, among the `open` ones. From outside of any
    /// window the first step goes to the latest.
    fn step(&mut self, open: &[String], at: Option<&str>, by: isize) -> Option<String> {
        self.order.retain(|s| open.contains(s));
        let unseen = open.iter().filter(|s| !self.order.contains(s));
        let all: Vec<&String> = self.order.iter().chain(unseen).collect();
        let from = self.chosen.as_deref().or(at);
        let place = from.and_then(|f| all.iter().position(|s| *s == f));
        let count = isize::try_from(all.len()).ok().filter(|n| *n > 0)?;
        let place = place.and_then(|p| isize::try_from(p).ok());
        let outside = if by > 0 { -1 } else { 0 };
        let next = (place.unwrap_or(outside) + by).rem_euclid(count);
        let next = usize::try_from(next).ok().and_then(|i| all.get(i))?;
        self.chosen = Some((*next).clone());
        self.chosen.clone()
    }

    /// Alt went up: the chosen window is the latest.
    fn settle(&mut self) {
        if let Some(chosen) = self.chosen.take() {
            self.front(chosen);
        }
    }
}

impl Construct {
    /// Alt+Tab, `by` one window on or back.
    pub(crate) fn switch_window(&mut self, by: isize) -> Result<(), ClientError> {
        if self.in_a_face() {
            self.switch_in_face(if by > 0 { Step::Next } else { Step::Previous });
            return Ok(());
        }
        let _ = chora_kit::menu::dismiss();
        self.close_list()?;
        let open: Vec<String> = (self.panes.iter())
            .filter_map(|p| p.window().map(str::to_owned))
            .collect();
        let at = self.window_in_use();
        let stays = !self.in_pane() && at.is_some();
        let next = self.recent.step(&open, at.as_deref(), by);
        let Some(next) = next.filter(|n| at.as_ref() != Some(n)) else {
            return Ok(());
        };
        let Some(i) = (self.panes.iter()).position(|p| p.window() == Some(&next)) else {
            return Ok(());
        };
        if stays && self.in_sight(&self.panes[i]) {
            self.walk_keys = false;
            return self.rt.conn.apply(vec![focus::give(next)]);
        }
        self.fly_in(i)?;
        self.step_back_before_it();
        Ok(())
    }

    /// The release of Alt.
    pub(crate) fn switch_done(&mut self) {
        if self.in_a_face() {
            self.switch_in_face(Step::Choose);
        }
        self.recent.settle();
    }

    /// The window that the person is in, or types into from the room.
    pub(crate) fn window_in_use(&self) -> Option<String> {
        let gliding = self.glide.as_ref().and_then(|g| g.into.as_ref());
        let flown = self.flown.as_ref().or(gliding).map(|f| f.surface.clone());
        flown.or_else(|| {
            let pane = &self.panes[self.typed_into()?];
            pane.window().map(str::to_owned)
        })
    }

    fn switch_in_face(&mut self, step: Step) {
        let Some(manager) = self.cube.as_ref().map(|host| host.client().to_owned()) else {
            return;
        };
        let called = (self.rt.conn).call_method::<Value>(&manager, switch::METHOD, Switch { step });
        if let Err(err) = called {
            crate::log::log_warn!("chora-construct: {manager} {}: {err}", switch::METHOD);
        }
    }
}

#[cfg(test)]
#[path = "recent_tests.rs"]
mod tests;
