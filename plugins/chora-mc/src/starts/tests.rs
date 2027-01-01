//! Tests of the windows that come late, on the fake core.

use std::time::{Duration, Instant};

use chora_kit::{
    runtime::Plugin as _,
    testing::{FakeCore, created, created_asked, created_child, focus_changed, surface},
};
use chora_scene::{Event, SurfaceRequest, ipc::PressState};
use serde_json::json;

use crate::{Mc, config::Look, testing};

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
    mc.starts.note("t1", start, start);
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
        ("late", 1, false, false),
        ("late-soon", 0, false, true),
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
            let (token, parent) = if first {
                (Some("t1"), None)
            } else {
                (None, parent)
            };
            let event = json!({"event": "surface.created", "surface": id, "app_id": "probe",
                "pid": 2, "token": token, "parent": parent});
            let event = serde_json::from_value(event).unwrap();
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

/// `LibreOffice` closes its picture, and its document comes before the letter
/// has the keyboard again: the person who typed on keeps their page, and one
/// who waits gets the document.
#[test]
fn a_document_right_after_its_picture_leaves_a_person_who_types() {
    for (tag, pressed) in [("late-gap", 0), ("late-gap-waits", 60_000)] {
        let (mut mc, core) = typing(tag, 0);
        let mut hear = |event: serde_json::Value| {
            mc.event(serde_json::from_value(event).unwrap()).unwrap();
        };
        for id in ["own", "document"] {
            surface(&core.model(), id);
        }
        let created = |id: &str, pid: u32| json!({"event": "surface.created", "surface": id, "app_id": "probe", "pid": pid});
        hear(created("own", 1));
        hear(json!({"event": "focus.changed", "surface": "own"}));
        let mut picture = created("slow", 2);
        picture["token"] = "t1".into();
        picture["asked"] = true.into();
        hear(picture);
        hear(json!({"event": "focus.changed", "surface": "slow"}));
        hear(json!({"event": "focus.changed", "surface": null}));
        hear(json!({"event": "surface.destroyed", "surface": "slow"}));
        let mut document = created("document", 3);
        document["pressed_ms"] = pressed.into();
        hear(document);
        assert_eq!(sees(&mc) == "document", pressed != 0, "{tag}");
        assert_eq!(has_keys(&core, "document"), pressed != 0, "{tag}");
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

/// The window that the person sees.
fn sees(mc: &Mc) -> String {
    let page = mc.current.as_ref().unwrap();
    mc.windows.get(page).cloned().unwrap_or_default()
}

/// A letter program that came late, with the box that blocks its letter.
fn blocked(tag: &str) -> (Mc, FakeCore) {
    let (mut mc, core) = typing(tag, 12);
    core.answer_call("notify", chora_kit::notice::SHOW, json!({"id": 4}));
    mc.event(created("slow", None)).unwrap();
    surface(&core.model(), "box");
    mc.event(created_child("box", "slow")).unwrap();
    assert_eq!(sees(&mc), "letter", "both wait");
    (mc, core)
}

/// The person went to the letter that had come late, clicked and typed, and
/// nothing appeared: its welcome box, on the page behind, blocked it. They
/// come to the box, as if they had waited, and its end leads to the letter.
#[test]
fn a_person_comes_to_the_box_that_blocks_the_window() {
    let (mut mc, core) = blocked("lead-close");
    mc.turn(Look::NextScene);
    assert_eq!(sees(&mc), "box");
    assert!(has_keys(&core, "box"));
    let surface = "box".into();
    mc.event(Event::SurfaceDestroyed { surface }).unwrap();
    assert_eq!(sees(&mc), "slow");
    assert!(has_keys(&core, "slow"));
}

/// Who turns from the box to its letter wants the letter, as with a box to
/// find words that stays open: it shows, now and when they come back.
#[test]
fn a_person_who_turned_from_the_box_to_its_window_stays_there() {
    let (mut mc, _core) = blocked("lead-left");
    let mut turns = |look, want: &str| {
        mc.turn(look);
        assert_eq!(sees(&mc), want);
    };
    turns(Look::NextScene, "box");
    turns(Look::PreviousScene, "slow");
    turns(Look::PreviousScene, "letter");
    turns(Look::NextScene, "slow");
    turns(Look::NextScene, "box");
}

/// A click on the notice of a late window took it away and went nowhere.
#[test]
fn a_click_on_the_notice_of_a_late_window_goes_there() {
    let (mut mc, _core) = blocked("late-click");
    let notice = json!({"id": 4, "summary": "Slow", "body": "", "urgent": false});
    let told = json!({"view": "mc", "notices": [notice]});
    mc.emitted("notify.changed", "notify", told).unwrap();
    mc.click_notice("4");
    assert_eq!(sees(&mc), "box");
}

/// One start said twice that it is open.
#[test]
fn one_notice_tells_of_a_late_window_and_its_box() {
    let (_mc, core) = blocked("late-notice");
    let shown = || {
        let model = core.model();
        let model = model.lock().unwrap();
        let of = |call: &&serde_json::Value| call["method"] == chora_kit::notice::SHOW;
        model.called.iter().filter(of).cloned().collect::<Vec<_>>()
    };
    assert_eq!(shown().len(), 1, "{:?}", shown());
}

/// The picture that an office program shows while it loads came late and
/// went, and its notice said on that it is open on page 7.
#[test]
fn the_notice_of_a_window_goes_with_the_window() {
    let (mut mc, core) = blocked("late-picture");
    let surface = "slow".into();
    mc.event(Event::SurfaceDestroyed { surface }).unwrap();
    let model = core.model();
    let model = model.lock().unwrap();
    let closed = (model.called.iter()).find(|c| c["method"] == chora_kit::notice::CLOSE);
    assert_eq!(closed.unwrap()["params"]["id"], 4);
}

/// A person had turned from their letter to the list of the pages and wrote
/// on. The rent book came in the middle of a word: a space answered its
/// question, the next one pressed its button to save, and the rents were
/// gone. Words on a page keep the page. The keys that mc acts on are no
/// words, also those with a text, and a word from before the start says
/// nothing of this one.
#[test]
fn a_late_window_leaves_the_page_where_the_person_types() {
    for (tag, key, text, shows) in [
        ("page-words", "r", Some("r"), false),
        ("page-capital", "T", Some("T"), false),
        ("page-before", "r", Some("r"), true),
        ("page-scrolls", "Down", None, true),
        ("page-return", "Return", Some("\r"), true),
        ("page-settings", "space", Some(" "), true),
    ] {
        let (mut mc, core) = typing(tag, 12);
        mc.turn(Look::Scene("overview".into()));
        mc.event(focus_changed(None)).unwrap();
        if tag == "page-settings" {
            mc.rows_toggle().unwrap();
        }
        mc.event(Event::NodeKey {
            node: crate::page_id("overview"),
            key: key.into(),
            code: 0,
            state: PressState::Pressed,
            modifiers: (key == "T").then(|| "Shift".into()).into_iter().collect(),
            text: text.map(Into::into),
            injected: false,
        })
        .unwrap();
        if tag == "page-before" {
            let long = Duration::from_secs(13);
            mc.typed = mc.typed.and_then(|typed| typed.checked_sub(long));
        }
        mc.event(created("slow", None)).unwrap();
        assert_eq!(has_keys(&core, "slow"), shows, "{tag}");
        let page = mc.current.as_deref();
        assert_eq!(page != Some("overview"), shows, "{tag}: {page:?}");
    }
}
