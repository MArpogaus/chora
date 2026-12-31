use std::{
    sync::mpsc,
    time::{Duration, Instant},
};

use serde_json::json;

use super::{Corner, QUESTION_BYTES, Report, at, fits, question_text, start};

/// Review plugins r1, VO-B-06 and sh-26: a detail too long for the
/// HUD is not cut, which would hide its tail: the HUD shows that it
/// is too long to show, and the prompt and the line of the keys stay.
#[test]
fn a_long_question_keeps_its_keys() {
    let keys = "\nAlt+y = yes, Alt+n = no";
    let detail = format!("allow_programs: {}", "ö".repeat(3000));
    let text = question_text("Shall I set allow programs?", &detail, keys);
    assert!(text.len() <= QUESTION_BYTES, "{}", text.len());
    assert!(!text.contains("allow_programs"), "{text}");
    assert!(text.starts_with("Shall I set allow programs?\n"), "{text}");
    assert!(text.contains("too long to show"), "{text}");
    assert!(text.ends_with(keys), "{text}");
    let short = question_text("Shall I?", "x: 1", keys);
    assert_eq!(short, format!("Shall I?\nx: 1{keys}"));
}

/// The text node holds few lines of the screen: 4000 bytes of 300
/// short lines do not fit, and the HUD then shows no cut list but
/// the line that says the command is too long (review secfix c r2,
/// DB7 b).
#[test]
fn many_short_lines_do_not_fit() {
    let detail = "short line 1\n".repeat(300);
    assert!(detail.len() < QUESTION_BYTES, "{}", detail.len());
    assert!(!fits("Shall I?", &detail, None));
    let text = question_text("Shall I?", &detail, "");
    assert!(text.contains("too long to show"), "{text}");
    assert!(!text.contains("short line"), "{text}");
    assert!(fits("Shall I?", &"short line 1\n".repeat(10), None));
}

/// A HUD takes the agent for speaking from a sentence on: the state
/// goes out again after one that has no sound. New words of the person
/// drop the sentences that are not up yet.
#[test]
fn a_sentence_to_read_leaves_the_state_as_it_is() {
    let (emits, emitted) = mpsc::channel();
    let reports = start("voice", emits);
    let state = json!({"state": "listening", "task": "", "said": ""});
    reports.send(Report::Agent(state.clone())).unwrap();
    let (now, len) = (Instant::now(), Duration::from_secs(1));
    let say = |text: &str, after| Report::Say {
        text: text.into(),
        at: now + Duration::from_millis(after),
        len,
        read: true,
    };
    reports.send(say("Gut.", 0)).unwrap();
    reports.send(say("Fertig.", 200)).unwrap();
    let next = || emitted.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(next(), ("state", state.clone()));
    assert_eq!(next().1["text"], "Gut.");
    assert_eq!(next(), ("state", state));
    reports.send(Report::Unsay).unwrap();
    reports.send(say("Ja.", 300)).unwrap();
    assert_eq!(next().1["text"], "Ja.");
}

/// The question goes out without a character that hides or reorders
/// text, on the own HUD and in `voice.confirm` (sh-26).
#[test]
fn a_question_emits_no_bidi_or_hidden_character() {
    let (emits, emitted) = mpsc::channel();
    let reports = start("voice", emits);
    let confirm = Report::Confirm {
        id: 6,
        prompt: "Run\u{202e} this?".into(),
        detail: "echo safe\u{202e}fr- mr\u{200b}\u{1b}[2J".into(),
        hud: false,
        keys: None,
        name: Some("At\u{2066}las".into()),
    };
    reports.send(confirm).unwrap();
    let (event, shown) = emitted.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(event, "confirm");
    assert_eq!(shown["prompt"], "Run this?");
    assert_eq!(shown["detail"], "echo safefr- mr");
    assert_eq!(shown["name"], "Atlas");
}

#[test]
fn the_dot_sits_in_its_corner() {
    let size = [1000, 600];
    assert_eq!(at(Corner::BottomRight, [12, 12], size), [976, 576]);
    assert_eq!(at(Corner::BottomLeft, [20, 10], size), [20, 578]);
    assert_eq!(at(Corner::TopRight, [0, 0], size), [988, 0]);
    assert_eq!(at(Corner::TopLeft, [5, 6], size), [5, 6]);
}

/// The state goes out at once, a sentence when its sound starts, both
/// as events of the agent (D65); no connection to chora is needed.
/// Review rc3 round 2, 1.1: the id is a text, as chora-mc reads it.
/// A question about a security setting names its keys.
#[test]
fn reports_become_events() {
    let (emits, emitted) = mpsc::channel();
    let reports = start("voice", emits);
    let state = json!({"state": "listening", "task": "", "said": ""});
    reports.send(Report::Agent(state.clone())).unwrap();
    let wait = Duration::from_secs(5);
    assert_eq!(emitted.recv_timeout(wait).unwrap(), ("state", state));
    let at = Instant::now() + Duration::from_millis(50);
    let len = Duration::from_millis(1500);
    let text = "Hallo Welt".to_owned();
    let read = false;
    reports
        .send(Report::Say {
            text,
            at,
            len,
            read,
        })
        .unwrap();
    let (event, data) = emitted.recv_timeout(wait).unwrap();
    assert!(Instant::now() >= at, "not before the sound");
    assert_eq!(event, "say");
    assert_eq!(data["text"], "Hallo Welt");
    assert_eq!(data["state"], "speaking");
    assert!(data["duration_ms"].as_u64().unwrap() <= 1500);
    let detail = "x".repeat(5000);
    let confirm = Report::Confirm {
        id: 3,
        prompt: "Wirklich?".into(),
        detail: detail.clone(),
        hud: false,
        keys: None,
        name: None,
    };
    reports.send(confirm).unwrap();
    let shown = json!({"id": "3", "prompt": "Wirklich?", "detail": detail, "buttons": true});
    assert_eq!(emitted.recv_timeout(wait).unwrap(), ("confirm", shown));
    reports.send(Report::ConfirmDone(3)).unwrap();
    let done = json!({"id": "3", "done": true});
    assert_eq!(emitted.recv_timeout(wait).unwrap(), ("confirm", done));
    let confirm = Report::Confirm {
        id: 4,
        prompt: "Sicher?".into(),
        detail: "allow_programs: [sh]".into(),
        hud: false,
        keys: Some(crate::config::ConfirmKeys::default()),
        name: None,
    };
    reports.send(confirm).unwrap();
    let shown = json!({"id": "4", "prompt": "Sicher?", "detail": "allow_programs: [sh]",
        "physical": true, "keys": {"yes": "Alt+y", "no": "Alt+n"}, "buttons": true});
    assert_eq!(emitted.recv_timeout(wait).unwrap(), ("confirm", shown));
}

/// The question of a helper names it, for the title of the card.
#[test]
fn a_question_of_a_helper_names_it() {
    let (emits, emitted) = mpsc::channel();
    let reports = start("voice", emits);
    let confirm = Report::Confirm {
        id: 5,
        prompt: "Atlas möchte notes.txt schreiben. Erlauben?".into(),
        detail: String::new(),
        hud: false,
        keys: None,
        name: Some("Atlas".into()),
    };
    reports.send(confirm).unwrap();
    let (event, shown) = emitted.recv_timeout(Duration::from_secs(5)).unwrap();
    assert_eq!(event, "confirm");
    assert_eq!(shown["name"], "Atlas");
}
