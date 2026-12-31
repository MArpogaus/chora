//! The panel on a screen that comes: waybar can hang when a screen goes
//! (0.15.0), its unit takes a hung one for one that runs, and the next
//! screen has no panel. The bar of a screen that stays hangs with it, so the
//! panel starts again as a screen goes. Tiling looks a moment after each
//! screen that comes too, and has the panel start again when it is missing
//! there.
//!
//! Where waybar 0.15.0 hangs: `Client::handleDeferredMonitorRemoval`,
//! `Bar::~Bar`, `Custom::~Custom`, `std::thread::join`; the thread of the
//! module waits in `__malloc_arena_thread_freeres`, `_int_free_chunk`,
//! `__lll_lock_wait_private` of glibc for a lock that nobody gives back.

use crate::{Tiling, theme};
use chora_scene::{boxes::Boxes, ipc::ClientError};

use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

/// How long the panel may take to show on a screen that comes.
const SHOWS: Duration = Duration::from_secs(4);

/// How long a waybar that starts may take to show on every screen.
const STARTS: Duration = Duration::from_secs(10);

/// The namespace of the layer surfaces of waybar.
const WAYBAR: &str = "waybar";

/// The screens that came, each with the time of the look at it.
#[derive(Default)]
pub struct BarWatch(BTreeMap<String, Instant>);

impl BarWatch {
    /// A screen came: the panel should show on it soon.
    pub fn comes(&mut self, name: &str) {
        let look = Instant::now() + SHOWS;
        self.0.insert(name.to_owned(), look);
    }

    /// A screen went: nothing shows on it any more.
    pub fn goes(&mut self, name: &str) {
        self.0.remove(name);
    }

    /// When the next look is due.
    pub fn wake(&self) -> Option<Instant> {
        self.0.values().min().copied()
    }

    /// The screens whose look is due, each of them once.
    fn due(&mut self, now: Instant) -> Vec<String> {
        let all = std::mem::take(&mut self.0).into_iter();
        let (due, later): (Vec<_>, _) = all.partition(|(_, at)| *at <= now);
        self.0 = later.into_iter().collect();
        due.into_iter().map(|(name, _)| name).collect()
    }
}

impl Tiling {
    /// Has the panel start again when a screen that came has none. A
    /// session whose panel does not run, as when the person took it away,
    /// keeps none.
    pub(crate) fn watch_bar(&mut self, now: Instant) -> Result<(), ClientError> {
        if self.bar_room.watch.wake().is_none_or(|at| now < at) {
            return Ok(());
        }
        if theme::companion("panel", "waybar.sh").is_none() {
            self.bar_room.watch = BarWatch::default();
            return Ok(());
        }
        if self.misses_bar(now, theme::companion_age("waybar", "waybar"))? {
            crate::log::log_warn!("chora-tiling: a screen has no panel; the panel starts again");
            self.renew_bar();
        }
        Ok(())
    }

    /// Has the panel start again, one that hangs too.
    pub(crate) fn renew_bar(&mut self) {
        if let Some(panel) = theme::companion("panel", "waybar.sh") {
            self.bar_room.leaves();
            theme::signal(panel, "RTMIN+6");
        }
    }

    /// Whether a screen that is due has no panel of a waybar that runs for
    /// `age`. While waybar still starts, or is none for a moment, the look
    /// waits.
    fn misses_bar(&mut self, now: Instant, age: Option<Duration>) -> Result<bool, ClientError> {
        let due = self.bar_room.watch.due(now);
        let left = STARTS.saturating_sub(age.unwrap_or_default());
        if !left.is_zero() {
            let later = due.into_iter().map(|name| (name, now + left));
            self.bar_room.watch.0.extend(later);
            return Ok(false);
        }
        let boxes: Boxes = self.rt.conn.call("scene.boxes", serde_json::json!({}))?;
        let bare = |name: &String| {
            boxes.get(name).is_some_and(|output| {
                let mut spaces = output.boxes.iter().map(|b| b.namespace.as_deref());
                !spaces.any(|space| space == Some(WAYBAR))
            })
        };
        Ok(due.iter().any(bare))
    }
}

#[cfg(test)]
mod tests;
