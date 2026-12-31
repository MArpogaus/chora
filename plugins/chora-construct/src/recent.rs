//! Alt+Tab: the windows of the panes, the most recent first. In the room
//! the camera flies to the chosen one; in a face the window manager of the
//! face switches between its own.

use chora_kit::{
    switch::{self, Step, Switch, Walk},
    wm::focus,
};
use chora_scene::ipc::ClientError;
use serde_json::Value;

use super::Construct;

/// The windows that had the keyboard, the latest first, and the walk of
/// Alt+Tab through them.
#[derive(Default)]
pub(crate) struct Recent {
    order: Vec<String>,
    walk: Walk,
    /// The window that closed last, unless a helper closed it.
    closed: Option<String>,
    /// The window that a helper asked to close last.
    asked: Option<String>,
}

impl Recent {
    /// `surface` got the keyboard; during a walk only its end counts.
    pub(crate) fn noted(&mut self, surface: &str) {
        if self.walk.chosen().is_none() {
            self.order.retain(|s| s != surface);
            self.order.insert(0, surface.to_owned());
        }
    }

    /// The window that had the keyboard before the latest one.
    pub(crate) fn before(&self) -> Option<&str> {
        self.order.get(1).map(String::as_str)
    }

    /// The window `surface` closed.
    pub(crate) fn gone(&mut self, surface: &str) {
        self.order.retain(|s| s != surface);
        self.walk.gone(surface);
        let helper = self.asked.take_if(|s| s == surface).is_some();
        self.closed = (!helper).then(|| surface.to_owned());
    }

    /// A helper asks the window `surface` to close.
    pub(crate) fn a_helper_closes(&mut self, surface: &str) {
        self.asked = Some(surface.to_owned());
    }

    /// The window `by` steps after the one that the person is in, `at`, or
    /// after the one of the last press. Those of the `open` ones that never
    /// had the keyboard come last.
    fn step(&mut self, open: &[String], at: Option<&str>, by: isize) -> Option<String> {
        let latest = || {
            let mut all: Vec<String> = at.map(str::to_owned).into_iter().collect();
            for surface in self.order.iter().chain(open) {
                if open.contains(surface) && !all.contains(surface) {
                    all.push(surface.clone());
                }
            }
            all
        };
        (self.walk.step(latest, at.is_some(), by)).map(str::to_owned)
    }

    /// Alt went up: the chosen window is the latest.
    fn settle(&mut self) {
        for surface in self.walk.settle().iter().rev() {
            self.noted(surface);
        }
    }
}

impl Construct {
    /// The window that the person goes on in as `gone` closes: the one used
    /// before it. None unless they are in `gone` and closed it, or its
    /// program did; none after a splash screen, whose program still comes,
    /// and in a face, which has them again.
    pub(crate) fn goes_on_in(&mut self, gone: &str) -> Option<String> {
        let closed = self.recent.closed.take_if(|s| s == gone).is_some();
        let there = self.inside().as_deref() == Some(gone);
        if !closed || !there || self.cube_in_use() || self.is_elsewhere() || self.is_splash(gone) {
            return None;
        }
        let shows = |s: &&String| {
            !self.vanished.contains(*s) && self.panes.iter().any(|p| p.window() == Some(s))
        };
        self.recent.order.iter().find(shows).cloned()
    }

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
        if self.goes_to_its_screen(&next)? {
            return Ok(());
        }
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
