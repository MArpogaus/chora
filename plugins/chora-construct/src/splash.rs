//! A program that opens a splash screen before its window: the camera and the
//! keyboard went to the splash, and go on to the window of the same process
//! that opens after it or beside it.

use super::{ClientError, Construct, Instant, LAUNCHED};
use chora_kit::wm::Created;

/// A window that the camera flew into because the person started it.
#[derive(Debug)]
pub(crate) struct Started {
    surface: String,
    pid: u32,
    at: Instant,
    closed: bool,
    /// Whether it has one size only, as a splash screen has.
    fixed: bool,
    /// A window of the same process that opened meanwhile.
    beside: Option<String>,
}

impl Construct {
    /// Flies into a window that the person started, and notes it.
    pub(crate) fn fly_into_started(&mut self, window: &Created) -> Result<(), ClientError> {
        let since = (self.started.as_ref()).filter(|s| Some(s.pid) == window.pid && s.closed);
        let at = since.map_or_else(Instant::now, |s| s.at);
        self.started = window.pid.map(|pid| Started {
            surface: window.surface.clone(),
            pid,
            at,
            closed: false,
            fixed: window.fixed,
            beside: None,
        });
        self.fly_into_window(&window.surface)
    }

    /// The window `surface` tells whether it has one size only, which its
    /// first picture shows.
    pub(crate) fn splash_shows(&mut self, surface: &str, fixed: bool) {
        if let Some(started) = self.started.as_mut().filter(|s| s.surface == surface) {
            started.fixed = fixed;
        }
    }

    /// Whether `surface` is the splash screen of a program that the person
    /// just started.
    pub(crate) fn is_splash(&self, surface: &str) -> bool {
        (self.started.as_ref())
            .is_some_and(|s| s.surface == surface && s.fixed && s.at.elapsed() < LAUNCHED)
    }

    /// Whether a new window comes in the place of a splash screen of its
    /// process that closed, while the person waits for it in the walk. One
    /// beside a splash that still shows is noted.
    pub(crate) fn follows_a_splash(&mut self, window: &Created) -> bool {
        let waits = self.window_in_use().is_none() && !self.is_elsewhere();
        let Some(started) = self.started.as_mut() else {
            return false;
        };
        if window.pid != Some(started.pid) || started.at.elapsed() >= LAUNCHED {
            return false;
        }
        if !started.closed {
            started.beside = Some(window.surface.clone());
        }
        started.closed && waits
    }

    /// The window `gone` closed: when it was the splash screen of a program
    /// whose window opened beside it, the camera goes on into that one.
    pub(crate) fn after_the_splash(&mut self, gone: &str) -> Result<(), ClientError> {
        let Some(started) = self.started.as_mut().filter(|s| s.surface == gone) else {
            return Ok(());
        };
        started.closed = true;
        let beside = started.beside.take();
        let fresh = started.at.elapsed() < LAUNCHED;
        let waits = fresh && self.window_in_use().is_none() && !self.is_elsewhere();
        match beside.filter(|_| waits) {
            Some(window) => {
                self.started = None;
                self.fly_into_window(&window)
            }
            None => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests;
