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

/// The person started a program with the token `t` so long ago, on the tag
/// that shows.
fn started(tiling: &mut Tiling, ago: Duration) {
    let home = tiling.wm.home().unwrap();
    let at = Instant::now().checked_sub(ago).unwrap();
    tiling.starts.note("t", at, home);
}

/// Starts a program that takes `took` to show its window `s2`, while the
/// person presses something else, or not when they `asked` for it.
fn comes(core: &FakeCore, tiling: &mut Tiling, took: Duration, asked: bool) {
    started(tiling, took);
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

/// The late program opens a second window, plain or a dialog of the first:
/// it brings no token, and leaves the keyboard too, until the person has
/// gone to a window of that program.
#[test]
fn a_second_window_of_a_late_program_leaves_the_keyboard_too() {
    for (tag, parent) in [("late-second", None), ("late-dialog", Some("s2"))] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, tag);
        open_with(&core, &mut tiling, "s1", &json!({"pid": 1}));
        tell(
            &mut tiling,
            json!({"event": "focus.changed", "surface": "s1"}),
        );
        started(&mut tiling, LATE);
        open_with(&core, &mut tiling, "s2", &json!({"token": "t", "pid": 2}));
        let second = json!({"pid": 2, "parent": parent});
        open_with(&core, &mut tiling, "s3", &second);
        assert_eq!(tiling.focus.core(), Some("s1"), "{tag}");
        assert_eq!(tiling.wm.focused(), Some("s1"), "{tag}");
        for surface in ["s2", "s1"] {
            tell(
                &mut tiling,
                json!({"event": "focus.changed", "surface": surface}),
            );
        }
        open_with(&core, &mut tiling, "s4", &second);
        assert_eq!(tiling.focus.core(), Some("s4"), "{tag}: they were there");
    }
}

/// Milan went to the first dialog of a late program and closed it: the
/// keyboard went to the program that they had typed in before, and the next
/// words with it. Another late program goes on waiting.
#[test]
fn who_goes_to_a_late_program_stays_in_it_as_a_window_closes() {
    for (tag, parent) in [("late-kin", None), ("late-kin-dialog", Some("s2"))] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, tag);
        open_with(&core, &mut tiling, "s1", &json!({"pid": 1}));
        let typing = json!({"event": "focus.changed", "surface": "s1"});
        tell(&mut tiling, typing);
        started(&mut tiling, LATE);
        open_with(&core, &mut tiling, "s2", &json!({"token": "t", "pid": 2}));
        let second = json!({"pid": 2, "parent": parent});
        open_with(&core, &mut tiling, "s3", &second);
        open_with(&core, &mut tiling, "s4", &json!({"pid": 2}));
        started(&mut tiling, LATE);
        open_with(&core, &mut tiling, "s5", &json!({"token": "t", "pid": 5}));
        assert_eq!(tiling.wm.focused(), Some("s1"), "{tag}: all wait");
        tiling.wm.focus("s3");
        let mut left = vec!["s3"];
        for next in ["s2", "s4", "s1", "s5"] {
            let gone = json!({"event": "surface.destroyed", "surface": left.pop()});
            tell(&mut tiling, gone);
            assert_eq!(tiling.wm.focused(), Some(next), "{tag}");
            left.push(next);
        }
    }
}

/// Inkscape shows a picture for half a second, closes it and opens its
/// window with the same token. The person had gone on to another tag: the
/// window opens on the tag of the start, and the word goes on.
#[test]
fn the_window_after_a_picture_goes_to_the_tag_of_its_start() {
    for (tag, token) in [("picture", Some("t")), ("picture-bare", None)] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, tag);
        tiling.starts_here("t");
        tiling.wm.act(&Own::ViewTag(2));
        open(&core, &mut tiling, "s1");
        open_with(&core, &mut tiling, "s2", &json!({"token": "t", "pid": 2}));
        tell(
            &mut tiling,
            json!({"event": "surface.destroyed", "surface": "s2"}),
        );
        open_with(&core, &mut tiling, "s3", &json!({"token": token, "pid": 2}));
        let tags = &tiling.wm.tags()[0].tags;
        assert!(tags[0].occupied && tags[1].shown, "{tag}: {tags:?}");
        let there = tiling.wm.arrange().into_iter().find(|p| p.id == "s3");
        assert!(there.is_none_or(|p| p.at.is_none()), "{tag}: not here");
        assert_eq!(tiling.focus.core(), Some("s1"), "{tag}");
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

fn tell(tiling: &mut Tiling, event: serde_json::Value) {
    tiling
        .handle(serde_json::from_value(event).unwrap())
        .unwrap();
}

/// GTK tells the bounds of a size, and the portal the parent, with the first
/// picture: the window floated and took the keyboard then.
#[test]
fn a_late_window_that_floats_with_its_picture_waits_too() {
    for (tag, facts) in [
        ("late-fixed", json!({"fixed": true})),
        ("late-parent", json!({"parent": "s1"})),
    ] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, tag);
        open(&core, &mut tiling, "s1");
        started(&mut tiling, LATE);
        open_with(&core, &mut tiling, "s2", &json!({"token": "t"}));
        let mut event = json!({"event": "surface.changed", "surface": "s2",
            "app_id": "slow", "title": null, "size": [300, 200]});
        for (key, value) in facts.as_object().unwrap() {
            event[key] = value.clone();
        }
        tell(&mut tiling, event);
        assert_eq!(tiling.wm.floats("s2"), Some(true), "{tag}");
        assert_eq!(tiling.focus.core(), Some("s1"), "{tag}");
    }
}

/// A game that starts in full screen covered the window with the keyboard.
#[test]
fn a_late_window_that_asks_for_the_screen_waits_too() {
    for fill in [
        None,
        Some(Own::ToggleFullscreen),
        Some(Own::ToggleMaximized),
    ] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, &format!("late-asks-{fill:?}"));
        open(&core, &mut tiling, "s1");
        if let Some(fill) = &fill {
            tiling.wm.act(fill);
        }
        comes(&core, &mut tiling, LATE, false);
        let asks = json!({"event": "surface.requested", "surface": "s2", "request": "fullscreen"});
        tell(&mut tiling, asks);
        let placed = tiling.wm.arrange();
        let shown: Vec<_> = placed.iter().filter(|p| p.at.is_some()).collect();
        assert_eq!(shown.last().unwrap().id, "s1", "{fill:?}");
        assert_eq!(tiling.focus.core(), Some("s1"), "{fill:?}");
    }
}

/// The layouts that show one window show the one in use, not the small one
/// that came.
#[test]
fn a_late_window_of_a_fixed_size_lies_below_the_shown_tile() {
    for layout in [Layout::Max, Layout::Fullscreen, Layout::Magnifier] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, &format!("late-small-{layout:?}"));
        open(&core, &mut tiling, "s1");
        tiling.wm.set_layout(layout);
        started(&mut tiling, LATE);
        open_with(
            &core,
            &mut tiling,
            "s2",
            &json!({"token": "t", "fixed": true}),
        );
        let top = |tiling: &Tiling| tiling.wm.arrange().last().unwrap().id.clone();
        assert_eq!(top(&tiling), "s1", "{layout:?}");
        tiling.wm.act(&Own::FocusUrgent);
        assert_eq!(top(&tiling), "s2", "{layout:?}: the key brings it");
    }
}

/// Only a window that waits leaves a maximized one alone, and not for good.
#[test]
fn a_maximized_window_makes_room_when_the_person_comes() {
    let maximized = |tiling: &Tiling| {
        let window = tiling.wm.windows.iter().find(|w| w.id == "s1").unwrap();
        window.maximized == (true, true)
    };
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "late-room");
    open(&core, &mut tiling, "s1");
    tiling.wm.act(&Own::ToggleMaximized);
    comes(&core, &mut tiling, LATE, false);
    assert!(maximized(&tiling));
    tiling.wm.focus("s2");
    tiling.relayout().unwrap();
    assert!(!maximized(&tiling), "it would lie half below the tile");

    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "late-room-later");
    open(&core, &mut tiling, "s1");
    comes(&core, &mut tiling, LATE, false);
    tiling.wm.act(&Own::ToggleMaximized);
    tiling.wm.focus("s2");
    tiling.relayout().unwrap();
    assert!(maximized(&tiling), "the person did that after it came");
}

/// On another tag nobody is disturbed: the person finds the window there as
/// one that came in time.
#[test]
fn a_window_that_comes_on_another_tag_does_not_wait() {
    for took in [Duration::ZERO, LATE] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, &format!("late-tag-{took:?}"));
        open(&core, &mut tiling, "s1");
        tiling.wm.act(&Own::ToggleMaximized);
        started(&mut tiling, took);
        tiling.wm.act(&Own::ViewTag(2));
        open(&core, &mut tiling, "s5");
        open_with(&core, &mut tiling, "s2", &json!({"token": "t"}));
        tell(
            &mut tiling,
            json!({"event": "surface.changed", "surface": "s2", "app_id": "slow",
                "title": null, "size": [300, 200]}),
        );
        tell(
            &mut tiling,
            json!({"event": "surface.requested", "surface": "s2", "request": "activate",
                "asked": false}),
        );
        assert_eq!(tiling.focus.core(), Some("s5"));
        tiling.wm.act(&Own::ViewTag(1));
        tiling.relayout().unwrap();
        assert_eq!(tiling.wm.focused(), Some("s2"), "{took:?}");
        let placed = tiling.wm.arrange();
        assert!(placed.iter().all(|p| !p.states.maximized), "{took:?}");
    }
}

/// The pointer brings the keyboard and raises nothing, so another window was
/// raised last: the late one still covers no word that the person types.
#[test]
fn a_late_window_stays_below_a_window_that_only_the_pointer_focused() {
    let placed_above = |tiling: &Tiling| {
        let shown = tiling.wm.arrange().into_iter().filter(|p| p.at.is_some());
        let ids: Vec<String> = shown.map(|p| p.id).collect();
        let at = |id: &str| ids.iter().position(|i| i == id).unwrap();
        at("s2") > at("s1")
    };
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "late-pointed-max");
    open(&core, &mut tiling, "s1");
    open(&core, &mut tiling, "s0");
    tiling.wm.pointer_focus("s1", false, true, false);
    comes(&core, &mut tiling, LATE, false);
    let asks = json!({"event": "surface.requested", "surface": "s2", "request": "maximize"});
    tell(&mut tiling, asks);
    assert_eq!(tiling.focus.core(), Some("s1"));
    assert!(!placed_above(&tiling), "it is maximized");

    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "late-pointed-fixed");
    open(&core, &mut tiling, "s1");
    tiling.wm.act(&Own::ToggleMaximized);
    open_with(&core, &mut tiling, "s0", &json!({"fixed": true}));
    tiling.wm.pointer_focus("s1", false, true, false);
    started(&mut tiling, LATE);
    open_with(
        &core,
        &mut tiling,
        "s2",
        &json!({"token": "t", "fixed": true}),
    );
    assert!(!placed_above(&tiling), "it floats");
    let kept = tiling.wm.windows.iter().find(|w| w.id == "s2").unwrap();
    let kept = serde_json::to_value(kept).unwrap();
    assert_eq!(kept["waits"], json!(true), "a restart knows it");
}

/// Rolf wrote a letter on the left, and a note that came took its place: the
/// letter jumped to the right under his words. Late tiles go behind all
/// others, in the order they come.
#[test]
fn a_late_window_takes_the_place_of_no_other_one() {
    use crate::config::NewWindow;
    for (tag, layout, new_window) in [
        ("place-tile", Layout::Tile, NewWindow::Master),
        ("place-left", Layout::TileLeft, NewWindow::Master),
        ("place-fair", Layout::Fair, NewWindow::Master),
        ("place-max", Layout::Max, NewWindow::Master),
        ("place-stack", Layout::Tile, NewWindow::Stack),
    ] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, tag);
        tiling.wm.config.new_window = new_window;
        tiling.wm.set_layout(layout);
        open(&core, &mut tiling, "s0");
        open(&core, &mut tiling, "s1");
        let before = tiling.wm.shown_windows();
        comes(&core, &mut tiling, LATE, false);
        started(&mut tiling, LATE);
        open_with(&core, &mut tiling, "s3", &json!({"token": "t"}));
        assert_eq!(tiling.wm.focused(), Some("s1"), "{tag}");
        let shown = tiling.wm.shown_windows();
        assert_eq!(shown, [&before[..], &["s2".into(), "s3".into()]].concat());
    }
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "place-waited");
    open(&core, &mut tiling, "s1");
    comes(&core, &mut tiling, LATE, true);
    assert_eq!(tiling.wm.shown_windows(), ["s2", "s1"], "waited for");
}

/// Floating windows without a place stand in steps by their order: a late
/// one moves none of them.
#[test]
fn a_late_window_that_floats_moves_no_other_one() {
    let at = |tiling: &Tiling| {
        let mut placed = tiling.wm.arrange();
        placed.retain(|p| p.id == "s1" || p.id == "s0");
        placed.sort_by(|a, b| a.id.cmp(&b.id));
        placed.iter().map(|p| p.at.unwrap()).collect::<Vec<_>>()
    };
    for (tag, layout) in [("step-tile", Layout::Tile), ("step-free", Layout::Floating)] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, tag);
        tiling.wm.set_layout(layout);
        for id in ["s0", "s1"] {
            open_with(&core, &mut tiling, id, &json!({"fixed": true}));
            tiling.wm.set_size(id, [100, 100]);
        }
        let before = at(&tiling);
        started(&mut tiling, LATE);
        open_with(&core, &mut tiling, "s2", &json!({"token": "t"}));
        assert_eq!(tiling.wm.focused(), Some("s1"), "{tag}");
        let sized = json!({"event": "surface.changed", "surface": "s2", "app_id": "slow",
            "title": null, "size": [100, 100], "fixed": true});
        tell(&mut tiling, sized);
        assert_eq!(at(&tiling), before, "{tag}");
    }
}
