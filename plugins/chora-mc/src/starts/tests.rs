//! Tests of the windows that come late, on the fake core.

use std::time::{Duration, Instant};

use chora_kit::{
    runtime::Plugin as _,
    testing::{FakeCore, created, created_asked, focus_changed, surface},
};
use chora_scene::{Event, SurfaceRequest};
use serde_json::json;

use crate::{Mc, testing};

/// mc with a letter that has the keyboard, and a program with the token
/// `t1` that the list started `ago` seconds ago.
fn typing(tag: &str, ago: u64) -> (Mc, FakeCore) {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, tag, [1280, 800]);
    mc.show("agenda", true).unwrap();
    surface(&core.model(), "letter");
    mc.event(created("letter", None)).unwrap();
    mc.event(focus_changed(Some("letter"))).unwrap();
    let start = Instant::now()
        .checked_sub(Duration::from_secs(ago))
        .unwrap();
    mc.method(chora_kit::launcher::STARTS_HERE, json!({"token": "t1"}))
        .unwrap();
    mc.starts.note("t1", start, ());
    surface(&core.model(), "slow");
    (mc, core)
}

fn has_keys(core: &FakeCore, id: &str) -> bool {
    let model = core.model();
    let model = model.lock().unwrap();
    model.scene.focused_surface() == Some(id)
}

/// A program of the list needed 12 s for its window. The person had turned
/// to a letter and typed: the page turned in the middle of a sentence, and
/// four words stood in the new window. Now it waits in the list of pages. A
/// window that comes soon, or that the person waited for, shows at once.
#[test]
fn a_window_that_comes_late_leaves_the_letter_its_page_and_its_keys() {
    for (tag, ago, waited, shows) in [
        ("late", 12, false, false),
        ("late-soon", 1, false, true),
        ("late-waited", 12, true, true),
    ] {
        let (mut mc, core) = typing(tag, ago);
        let letter = mc.current.clone();
        let new = if waited { created_asked } else { created };
        mc.event(new("slow", None)).unwrap();
        let page = mc.windows.iter().find(|(_, s)| *s == "slow").unwrap().0;
        let page = page.clone();
        assert_eq!(mc.current.as_ref() == Some(&page), shows, "{tag}");
        assert_eq!(mc.current == letter, !shows, "{tag}");
        assert_eq!(has_keys(&core, "slow"), shows, "{tag}");
        let model = core.model();
        let said: Vec<String> = (model.lock().unwrap().called.iter())
            .filter(|call| call["method"] == chora_kit::notice::SHOW)
            .map(|call| call["params"]["body"].to_string())
            .collect();
        assert_eq!(said.len(), usize::from(!shows), "{tag}: {said:?}");
        let number = mc.number(&page);
        assert!(
            said.iter().all(|body| body.contains(&number)),
            "{tag}: {said:?}"
        );
        mc.show(&page, true).unwrap();
        assert!(has_keys(&core, "slow"), "{tag}: its page gives it the keys");
    }
}

/// The late program opens a second window, plain or a dialog of the first:
/// it brings no token, and leaves the page and the keys too, until the
/// person has gone to a window of that program.
#[test]
fn a_second_window_of_a_late_program_waits_too() {
    for (tag, parent) in [("late-second", None), ("late-dialog", Some("slow"))] {
        let (mut mc, core) = typing(tag, 12);
        let letter = mc.current.clone();
        let comes = |mc: &mut Mc, id: &str, first: bool| {
            if !first {
                surface(&core.model(), id);
            }
            let mut event = created(id, None);
            if let Event::SurfaceCreated {
                pid,
                token,
                parent: of,
                ..
            } = &mut event
            {
                *pid = Some(2);
                if !first {
                    (*token, *of) = (None, parent.map(Into::into));
                }
            }
            mc.event(event).unwrap();
        };
        comes(&mut mc, "slow", true);
        comes(&mut mc, "second", false);
        assert_eq!(mc.current, letter, "{tag}");
        assert!(!has_keys(&core, "second"), "{tag}");
        mc.event(focus_changed(Some("slow"))).unwrap();
        mc.event(focus_changed(Some("letter"))).unwrap();
        comes(&mut mc, "third", false);
        assert!(has_keys(&core, "third"), "{tag}: they were there");
    }
}

/// Nobody types in a window: the window shows, however late it comes. So
/// does one of a start that mc does not know.
#[test]
fn a_late_window_shows_when_no_window_is_in_use() {
    for (tag, known) in [("late-page", true), ("late-unknown", false)] {
        let (mut mc, core) = typing(tag, 12);
        if known {
            mc.event(focus_changed(None)).unwrap();
        } else {
            mc.starts = chora_kit::wm::Starts::default();
        }
        mc.event(created("slow", None)).unwrap();
        assert!(has_keys(&core, "slow"), "{tag}");
    }
}

/// What a late window asks for right after it came moves neither the page
/// nor the keyboard: the full screen, also on a named screen, and the
/// parent, the size and the name that some programs tell only with their
/// first picture.
#[test]
fn a_late_window_that_asks_for_more_still_waits() {
    let changed = |size, parent: Option<&str>| Event::SurfaceChanged {
        surface: "slow".into(),
        app_id: Some("film".into()),
        title: None,
        size: Some(size),
        decoration: None,
        parent: parent.map(Into::into),
        fixed: true,
    };
    let requested = |request, output: Option<&str>| Event::SurfaceRequested {
        surface: "slow".into(),
        request,
        output: output.map(Into::into),
        asked: false,
    };
    let full = SurfaceRequest::Fullscreen;
    for (tag, after) in [
        ("late-full", vec![requested(full, None)]),
        ("late-full-on", vec![requested(full, Some("test"))]),
        ("late-asks", vec![requested(SurfaceRequest::Activate, None)]),
        ("late-fixed", vec![changed([400, 200], None)]),
        (
            "late-parent",
            vec![
                changed([0, 0], Some("letter")),
                changed([400, 200], Some("letter")),
            ],
        ),
    ] {
        let (mut mc, core) = typing(tag, 12);
        let letter = mc.current.clone();
        mc.event(created("slow", None)).unwrap();
        for event in after {
            mc.event(event).unwrap();
        }
        assert_eq!(mc.current, letter, "{tag}");
        assert!(!has_keys(&core, "slow"), "{tag}");
    }
}
