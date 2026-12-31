//! Unit tests of the splash screens, on a fake core.

use super::*;
use crate::lifecycle::tests::flavor;
use chora_kit::{
    runtime::Plugin,
    testing::{FakeCore, created, focus_changed, surface},
};
use chora_scene::Event;
use serde_json::json;

/// A window `id` of the process 7.
fn of_seven(core: &FakeCore, id: &str) -> Event {
    surface(&core.model(), id);
    let mut event = serde_json::to_value(created(id, None)).unwrap();
    event["pid"] = 7.into();
    serde_json::from_value(event).unwrap()
}

fn closes(construct: &mut Construct, id: &str) {
    construct.event(focus_changed(None)).unwrap();
    let surface = id.to_owned();
    construct
        .event(Event::SurfaceDestroyed { surface })
        .unwrap();
}

/// `LibreOffice` and GIMP: the splash screen used up the launch, the window
/// stood aside, and what the person typed walked the camera.
#[test]
fn the_window_after_a_splash_takes_its_place() {
    for beside in [false, true] {
        let core = FakeCore::start();
        let mut construct = flavor(&core, &format!("splash-{beside}"));
        construct.launched = Some(Instant::now());
        let splash = of_seven(&core, "s1");
        construct.event(splash).unwrap();
        assert_eq!(construct.inside().as_deref(), Some("s1"));
        if !beside {
            closes(&mut construct, "s1");
        }
        let window = of_seven(&core, "s2");
        construct.event(window).unwrap();
        if beside {
            assert_eq!(construct.inside().as_deref(), Some("s1"));
            closes(&mut construct, "s1");
        }
        assert_eq!(
            construct.inside().as_deref(),
            Some("s2"),
            "beside: {beside}"
        );
    }
}

/// The person went into another window meanwhile: they stay there.
#[test]
fn the_window_after_a_splash_takes_nobody_out_of_another_one() {
    let core = FakeCore::start();
    let mut construct = flavor(&core, "splash-elsewhere");
    surface(&core.model(), "s0");
    construct.event(created("s0", None)).unwrap();
    construct.launched = Some(Instant::now());
    let splash = of_seven(&core, "s1");
    construct.event(splash).unwrap();
    closes(&mut construct, "s1");
    construct.fly_in(0).unwrap();
    let window = of_seven(&core, "s2");
    construct.event(window).unwrap();
    assert_eq!(construct.inside().as_deref(), Some("s0"));
}

/// `LibreOffice` shows a picture and then its document from another process,
/// which names no start. The person types on in their window: the camera goes
/// back into it, and the document takes it from nobody who pressed a key since
/// the picture came. A person who waits gets it.
#[test]
fn the_window_after_a_picture_takes_nobody_who_types() {
    for types in [true, false] {
        let core = FakeCore::start();
        let mut construct = flavor(&core, &format!("picture-{types}"));
        surface(&core.model(), "s0");
        construct.event(created("s0", None)).unwrap();
        construct.fly_into_window("s0").unwrap();
        construct.event(focus_changed(Some("s0"))).unwrap();
        construct.starts.note("t", Instant::now(), ());
        let of = |id: &str, says: serde_json::Value| {
            surface(&core.model(), id);
            let mut event = serde_json::to_value(created(id, None)).unwrap();
            (event.as_object_mut().unwrap()).extend(says.as_object().unwrap().clone());
            serde_json::from_value::<Event>(event).unwrap()
        };
        let picture = of("s1", json!({"pid": 7, "token": "t", "asked": true}));
        construct.event(picture).unwrap();
        assert_eq!(construct.inside().as_deref(), Some("s1"));
        construct.event(focus_changed(Some("s1"))).unwrap();
        closes(&mut construct, "s1");
        assert_eq!(construct.inside().as_deref(), Some("s0"), "goes back");
        let pressed = if types { 0 } else { 60_000 };
        let document = of(
            "s2",
            json!({"pid": 8, "token": null, "pressed_ms": pressed}),
        );
        construct.event(document).unwrap();
        let there = if types { "s0" } else { "s2" };
        assert_eq!(construct.inside().as_deref(), Some(there), "types: {types}");
        let told = construct.called.as_ref().is_some_and(|(w, _)| w == "s2");
        assert_eq!(told, types);
    }
}

/// The person types a search into the open window list, or the program ran
/// for long before its first window closed: the camera stays.
#[test]
fn a_late_splash_or_an_open_list_moves_nobody() {
    for late in [false, true] {
        let core = FakeCore::start();
        let mut construct = flavor(&core, &format!("splash-late-{late}"));
        construct.launched = Some(Instant::now());
        for id in ["s1", "s2"] {
            let window = of_seven(&core, id);
            construct.event(window).unwrap();
        }
        if late {
            construct.started.as_mut().unwrap().at -= LAUNCHED;
        }
        construct.event(focus_changed(None)).unwrap();
        construct.fly_out().unwrap();
        construct.glide = None;
        if !late {
            construct.open_list().unwrap();
        }
        closes(&mut construct, "s1");
        assert_eq!(construct.inside(), None, "late: {late}");
    }
}
