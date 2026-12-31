//! The panel on a screen that comes: waybar can hang when a screen goes
//! (0.15.0), its unit takes a hung one for one that runs, and the next
//! screen has no panel. Tiling looks a moment after each screen that comes,
//! and has the panel start again when it is missing there.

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
        let Some(panel) = theme::companion("panel", "waybar.sh") else {
            self.bar_room.watch = BarWatch::default();
            return Ok(());
        };
        if self.misses_bar(now, theme::companion_age("waybar", "waybar"))? {
            crate::log::log_warn!("chora-tiling: a screen has no panel; the panel starts again");
            self.bar_room.leaves();
            theme::signal(panel, "RTMIN+6");
        }
        Ok(())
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
mod tests {
    use chora_kit::testing::{FakeCore, TempDir};
    use chora_scene::{Event, OutputInfo};

    use super::{Duration, Instant, SHOWS, STARTS};
    use crate::{NAME, Tiling, tests::tiling_on};

    fn screen(name: &str) -> Event {
        let output: OutputInfo = serde_json::from_value(serde_json::json!({"name": name,
            "size": [800, 600], "position": [0, 0], "scale": 1.0,
            "camera": chora_scene::Transform::default(),
            "work_area": [0, 0, 800, 600], "default_work_area": [0, 0, 800, 600]}))
        .unwrap();
        Event::OutputChanged { output }
    }

    fn comes(tiling: &mut Tiling, name: &str) {
        tiling.handle(screen(name)).unwrap();
    }

    /// A core whose screens `with` have a panel and whose screens `without`
    /// have none.
    fn shows(core: &FakeCore, with: &[&str], without: &[&str]) {
        let bar = serde_json::json!([{"namespace": "waybar", "layer": "top",
            "rect": [0, 0, 800, 40], "opaque": false}]);
        let screen = |boxes| serde_json::json!({"size": [800, 600], "boxes": boxes});
        let none = serde_json::json!([]);
        let boxes: serde_json::Map<_, _> = (with.iter().map(|n| (*n, &bar)))
            .chain(without.iter().map(|n| (*n, &none)))
            .map(|(name, boxes)| (name.to_owned(), screen(boxes.clone())))
            .collect();
        core.respond(move |method, _| (method == "scene.boxes").then(|| boxes.clone().into()));
    }

    fn tiling(core: &FakeCore) -> Tiling {
        let dir = TempDir::new("chora-tiling-bar-watch").keep();
        std::fs::create_dir_all(&dir).unwrap();
        tiling_on(core.runtime(NAME), &dir, &[])
    }

    const LONG: Option<Duration> = Some(Duration::from_secs(60));

    /// Walk of 12-30: waybar hung when a screen went, and the next screen
    /// had no panel for good.
    #[test]
    fn a_screen_that_comes_without_a_panel_asks_for_one_once() {
        let core = FakeCore::start();
        shows(&core, &["A"], &["B"]);
        let mut tiling = tiling(&core);
        comes(&mut tiling, "B");
        let due = tiling.bar_room.watch.wake().expect("a look at the screen");
        assert!(due > Instant::now(), "the panel gets a moment");
        assert!(!tiling.misses_bar(Instant::now(), LONG).unwrap());
        assert!(tiling.misses_bar(due, LONG).unwrap());
        assert_eq!(
            tiling.bar_room.watch.wake(),
            None,
            "one look for each screen"
        );
        comes(&mut tiling, "B");
        assert_eq!(tiling.bar_room.watch.wake(), None, "a screen that stays");
    }

    #[test]
    fn a_screen_with_its_panel_or_that_went_asks_for_none() {
        let core = FakeCore::start();
        shows(&core, &["A", "B"], &["C"]);
        let mut tiling = tiling(&core);
        comes(&mut tiling, "B");
        comes(&mut tiling, "C");
        tiling
            .handle(Event::OutputRemoved { name: "C".into() })
            .unwrap();
        let later = Instant::now() + 2 * SHOWS;
        assert!(!tiling.misses_bar(later, LONG).unwrap());
    }

    /// `waybar.sh` leaves out the screens that `get_tags` does not name: one
    /// of another look has no panel on purpose.
    #[test]
    fn a_screen_of_another_look_is_not_looked_at() {
        let core = FakeCore::start();
        let mut tiling = tiling(&core);
        tiling.rt.set_outputs(vec!["A".into()]);
        tiling.hear(screen("B")).unwrap();
        assert_eq!(tiling.bar_room.watch.wake(), None);
        assert!(tiling.wm.tags().is_empty(), "no screen for `get_tags`");
        tiling.hear(screen("A")).unwrap();
        assert!(tiling.bar_room.watch.wake().is_some());
        assert_eq!(tiling.wm.tags()[0].name, "A");
    }

    #[test]
    fn a_panel_that_just_started_gets_its_time() {
        let core = FakeCore::start();
        shows(&core, &[], &["B"]);
        let mut tiling = tiling(&core);
        comes(&mut tiling, "B");
        let now = Instant::now() + SHOWS;
        for age in [None, Some(Duration::from_secs(3))] {
            assert!(!tiling.misses_bar(now, age).unwrap(), "{age:?}");
        }
        let next = tiling.bar_room.watch.wake().expect("another look");
        assert!(next > now && next <= now + STARTS);
    }
}
