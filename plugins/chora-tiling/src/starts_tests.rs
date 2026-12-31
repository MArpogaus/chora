//! A window that comes long after its start, on the fake core of the kit.

use std::time::{Duration, Instant};

use chora_kit::{testing::FakeCore, wm::LATE};
use serde_json::json;

use crate::{
    Tiling,
    config::Own,
    layout::Layout,
    lifecycle::tests::{on_kit_core, open, open_with},
};

/// Starts a program that takes `took` to show its window `s2`, while the
/// person presses something else, or not when they `asked` for it.
fn comes(core: &FakeCore, tiling: &mut Tiling, took: Duration, asked: bool) {
    tiling.starts_here("t");
    tiling.starts.0[0].at = Instant::now().checked_sub(took).unwrap();
    open_with(core, tiling, "s2", &json!({"token": "t", "asked": asked}));
    let event = json!({"event": "surface.changed", "surface": "s2", "app_id": "slow",
        "title": null, "size": [300, 200]});
    tiling
        .handle(serde_json::from_value(event).unwrap())
        .unwrap();
}

/// The words of a person went into the window of a program that they had
/// started 12 seconds before.
#[test]
fn a_late_window_leaves_the_keyboard_to_a_person_who_types() {
    let soon = LATE.checked_sub(Duration::from_millis(500)).unwrap();
    for (tag, took, asked, focused) in [
        ("late", LATE, false, "s1"),
        ("late-asked", LATE * 4, true, "s2"),
        ("late-soon", soon, false, "s2"),
    ] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, tag);
        open(&core, &mut tiling, "s1");
        comes(&core, &mut tiling, took, asked);
        assert_eq!(tiling.focus.core(), Some(focused), "{tag}");
        assert_eq!(tiling.wm.focused(), Some(focused), "{tag}");
        let shown = tiling
            .wm
            .arrange()
            .iter()
            .filter(|p| p.at.is_some())
            .count();
        assert_eq!(shown, 2, "{tag}: each at its place");
        assert_eq!(tiling.wm.tags()[0].tags[0].urgent, focused == "s1", "{tag}");
        tiling.wm.focus("s2");
        assert!(!tiling.wm.tags()[0].tags[0].urgent, "{tag}: seen");
    }
}

/// Nobody types: it has the keyboard, however long it took.
#[test]
fn a_late_window_without_another_in_use_takes_the_keyboard() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "late-alone");
    comes(&core, &mut tiling, LATE * 4, false);
    assert_eq!(tiling.focus.core(), Some("s2"));
}

/// The start of a program that nobody told of is not known to be late.
#[test]
fn a_window_without_a_known_start_takes_the_keyboard() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "late-unknown");
    open(&core, &mut tiling, "s1");
    open_with(&core, &mut tiling, "s2", &json!({"token": "other"}));
    assert_eq!(tiling.focus.core(), Some("s2"));
}

/// A window of another look has the keyboard and keeps it.
#[test]
fn a_late_window_takes_no_keyboard_from_another_look() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "late-foreign");
    open(&core, &mut tiling, "s1");
    let event = json!({"event": "focus.changed", "surface": "x9"});
    tiling
        .handle(serde_json::from_value(event).unwrap())
        .unwrap();
    comes(&core, &mut tiling, LATE, false);
    assert_eq!(tiling.focus.core(), Some("x9"));
}

/// The window in use stays whole, and a maximized one goes back into the
/// tiles only when the person comes to the new one.
#[test]
fn a_late_window_does_not_cover_a_window_that_fills_the_screen() {
    for (tag, fill) in [
        ("late-full", Some(Own::ToggleFullscreen)),
        ("late-maximized", Some(Own::ToggleMaximized)),
        ("late-max-layout", None),
    ] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, tag);
        open(&core, &mut tiling, "s1");
        match &fill {
            Some(act) => drop(tiling.wm.act(act)),
            None => tiling.wm.set_layout(Layout::Max),
        }
        tiling.relayout().unwrap();
        let before = tiling
            .wm
            .arrange()
            .into_iter()
            .find(|p| p.id == "s1")
            .unwrap();
        comes(&core, &mut tiling, LATE, false);
        let placed = tiling.wm.arrange();
        let shown: Vec<_> = placed.iter().filter(|p| p.at.is_some()).collect();
        let top = shown.last().unwrap();
        assert_eq!(
            (&*top.id, top.at, top.frame),
            ("s1", before.at, before.frame),
            "{tag}"
        );
        assert_eq!(top.states.maximized, before.states.maximized, "{tag}");
        assert_eq!(tiling.focus.core(), Some("s1"), "{tag}");
    }
}
