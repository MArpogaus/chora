//! The room of the panel while the panel is away for a moment: a new theme
//! starts waybar again. The windows keep their places meanwhile, so none
//! slides under the strip and back.

use crate::{Tiling, bar_watch::BarWatch, full_area, layout::Rect};
use chora_scene::{OutputInfo, ipc::ClientError};

use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

/// How long a panel that was told to start again or to show may stay away
/// before the windows take its room.
const AWAY: Duration = Duration::from_secs(3);

/// The larger areas of the outputs that tiling did not take yet.
#[derive(Default)]
pub struct BarRoom {
    back_by: Option<Instant>,
    held: BTreeMap<String, (Rect, Rect)>,
    /// The screens that came and may lack the panel.
    pub watch: BarWatch,
}

impl BarRoom {
    /// The panel leaves now and is expected back.
    pub fn leaves(&mut self) {
        self.back_by = Some(Instant::now() + AWAY);
    }

    /// When the wait for the panel ends, while an area waits, or a look at
    /// a screen that came is due.
    pub fn wake(&self) -> Option<Instant> {
        let back = self.back_by.filter(|_| !self.held.is_empty());
        back.into_iter().chain(self.watch.wake()).min()
    }

    /// An output went: its area waits no more.
    pub fn forget(&mut self, name: &str) {
        self.held.remove(name);
        self.watch.goes(name);
    }

    fn waits(&self, now: Instant) -> bool {
        self.back_by.is_some_and(|at| now < at)
    }
}

/// Whether `new` holds all of `old` and more.
fn grows(old: Rect, new: Rect) -> bool {
    let ends = |[x, y, w, h]: Rect| [x + w, y + h];
    let inside = new[0] <= old[0] && new[1] <= old[1];
    inside && ends(new)[0] >= ends(old)[0] && ends(new)[1] >= ends(old)[1] && new != old
}

impl Tiling {
    /// Takes the areas of an output; a larger one waits while the panel is
    /// away for a moment.
    pub(crate) fn take_area(&mut self, output: &OutputInfo) {
        let (area, full) = (output.layout_area(), full_area(output));
        let away = self.bar_room.waits(Instant::now());
        let mut known = self.wm.outputs.iter();
        let grew = known.any(|o| o.name == output.name && o.full == full && grows(o.area, area));
        if away && grew {
            self.bar_room.held.insert(output.name.clone(), (area, full));
        } else {
            self.bar_room.held.remove(&output.name);
            self.wm.set_output(&output.name, area, full);
        }
    }

    /// Gives the windows the room of a panel that did not come back.
    pub(crate) fn end_bar_room(&mut self, now: Instant) -> Result<(), ClientError> {
        let room = &mut self.bar_room;
        if room.held.is_empty() || room.waits(now) {
            return Ok(());
        }
        room.back_by = None;
        for (name, (area, full)) in std::mem::take(&mut room.held) {
            self.wm.set_output(&name, area, full);
        }
        self.relayout()
    }
}

#[cfg(test)]
mod tests {
    use chora_kit::testing::{FakeCore, TempDir};
    use chora_scene::{Event, OutputInfo};

    use super::{AWAY, Instant};
    use crate::{NAME, Tiling, tests::tiling_on};

    fn output(top: i32) -> Event {
        let area = [0, top, 800, 600 - top];
        let output: OutputInfo = serde_json::from_value(serde_json::json!({"name": "A",
            "size": [800, 600], "position": [0, 0], "scale": 1.0,
            "camera": chora_scene::Transform::default(),
            "work_area": area, "default_work_area": area}))
        .unwrap();
        Event::OutputChanged { output }
    }

    fn top(tiling: &Tiling) -> i32 {
        tiling.wm.outputs[0].area[1]
    }

    /// Round 1 of the simulated users (12-24): with a new theme the panel
    /// starts again, and four windows slid under its strip and back.
    #[test]
    fn the_windows_keep_their_places_while_the_panel_starts_again() {
        let core = FakeCore::start();
        let dir = TempDir::new("chora-tiling-bar-room").keep();
        std::fs::create_dir_all(&dir).unwrap();
        let mut tiling = tiling_on(core.runtime(NAME), &dir, &[]);
        tiling.handle(output(40)).unwrap();
        tiling.handle(output(0)).unwrap();
        assert_eq!(top(&tiling), 0, "a panel that went for good");
        tiling.handle(output(40)).unwrap();

        tiling.bar_room.leaves();
        let start = std::time::Instant::now();
        tiling.handle(output(0)).unwrap();
        assert_eq!(top(&tiling), 40, "the panel starts again");
        assert!(tiling.bar_room.wake().is_some(), "the wait has an end");
        tiling.handle(output(48)).unwrap();
        assert_eq!(top(&tiling), 48, "the panel is back");

        tiling.handle(output(0)).unwrap();
        tiling.end_bar_room(start).unwrap();
        assert_eq!(top(&tiling), 48, "it still waits");
        tiling.end_bar_room(start + 2 * AWAY).unwrap();
        assert_eq!(top(&tiling), 0, "the panel did not come back");

        tiling.handle(output(40)).unwrap();
        tiling.bar_room.leaves();
        tiling.handle(output(0)).unwrap();
        let gone = Event::OutputRemoved { name: "A".into() };
        tiling.handle(gone).unwrap();
        tiling.end_bar_room(Instant::now() + 2 * AWAY).unwrap();
        assert!(
            tiling.wm.outputs.is_empty(),
            "an output that went stays away"
        );
    }
}
