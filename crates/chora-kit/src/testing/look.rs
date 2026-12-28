//! The rules that every look keeps, as tests that a look runs on itself:
//! the word of its helper and the spelling of the shared actions. The
//! rules live here once, so that a look in a repository of its own keeps
//! them too.

use std::fmt::Display;

use super::FakeCore;
use crate::{helper, runtime::Plugin, settings::Common};

use chora_scene::Event;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

/// A binding of each `System` action, as a person writes them.
pub const SYSTEM_BINDINGS: &str = include_str!("../../testdata/system-bindings.yaml");

/// The table of [`SYSTEM_BINDINGS`]: a line per key with its action.
pub const SYSTEM_TABLE: &str = include_str!("../../testdata/system-bindings.table");

/// An event of voice.
fn said(event: &str, data: Value) -> Event {
    Event::Emitted {
        event: event.into(),
        client: "voice".into(),
        data,
    }
}

/// The word of the helper in the state of the look.
fn word(look: &impl Plugin) -> Value {
    look.state().unwrap()["helper"].clone()
}

/// `helper` is the word of the kit machine: `no_helper` until a helper
/// exists, its state while it does, `no_helper` again when voice goes.
pub fn the_helper_follows_voice(look: &mut impl Plugin) {
    assert_eq!(word(look), "no_helper");
    let atlas = json!({"name": "atlas", "state": "working"});
    let gone = json!({"event": "client.disconnected", "name": "voice"});
    for (event, says) in [
        (said("voice.state", json!({"state": "idle"})), "no_helper"),
        (said("voice.state", atlas.clone()), "working"),
        (said("voice.remove", json!({"name": "atlas"})), "no_helper"),
        (said("voice.state", atlas), "working"),
        (serde_json::from_value(gone).unwrap(), "no_helper"),
    ] {
        look.event(event.clone()).unwrap();
        assert_eq!(word(look), says, "after {event:?}");
    }
}

/// A look on `core` that hears voice connect asks voice for its state, and
/// it hears every event of the helper machine among its `events`, so that
/// it says what the presenter says (rw-4).
pub fn the_helper_is_seeded_from_voice(look: &mut impl Plugin, core: &FakeCore, events: &[&str]) {
    assert_eq!(helper::unheard(events), Vec::<&str>::new());
    core.answer_call(
        "voice",
        "state",
        json!({"state": "listening", "agents": [{"name": "coder", "state": "idle"}]}),
    );
    look.event(Event::ClientConnected {
        name: "voice".into(),
    })
    .unwrap();
    assert_eq!(word(look), "listening");
    let hi = json!({"state": "speaking", "text": "Hi"});
    look.event(said("voice.say", hi)).unwrap();
    assert_eq!(word(look), "answered");
}

/// The settings that `open` shows follow the microphone when another door
/// switches it: the look draws the row of the microphone again.
pub fn the_open_settings_follow_the_microphone<P: Plugin>(
    look: &mut P,
    core: &FakeCore,
    open: impl Fn(&mut P),
) {
    let mic = |off: bool| {
        let state = json!({"state": "listening", "muted": {"mic": off, "speaker": false}});
        core.answer_call("voice", "state", state.clone());
        said("voice.state", state)
    };
    look.event(mic(false)).unwrap();
    open(look);
    let row = crate::rows::Row::Hears.id();
    let drawn = core.record(move |method, params| {
        let text = params.to_string();
        (method == "scene.apply" && text.contains(row)).then_some(text)
    });
    for off in [true, false] {
        look.event(mic(off)).unwrap();
        let seen = std::mem::take(&mut *drawn.lock().unwrap());
        assert!(!seen.is_empty(), "the microphone is off: {off}");
    }
}

/// A line per row: the key, a tab and the action.
#[must_use]
pub fn table(rows: impl IntoIterator<Item = (impl Display, impl Display)>) -> String {
    let lines: Vec<String> = (rows.into_iter())
        .map(|(key, action)| format!("{key}\t{action}\n"))
        .collect();
    lines.concat()
}

/// The [`table`] of the bindings, each action as JSON.
#[must_use]
pub fn table_of<A: Serialize>(common: &Common<A>) -> String {
    table((common.bindings.iter()).map(|(key, a)| (key, serde_json::to_string(a).unwrap())))
}

/// One YAML binding gives one `System` action in every look, whatever the
/// actions `A` of its own.
pub fn one_binding_gives_the_same_system_action<A: DeserializeOwned + Serialize>() {
    let common: Common<A> = serde_saphyr::from_str(SYSTEM_BINDINGS).unwrap();
    assert_eq!(table_of(&common), SYSTEM_TABLE);
}

/// `table` is the one in the file `golden`; `CHORA_BLESS=1` writes it.
pub fn matches_golden(table: &str, golden: &std::path::Path) {
    if std::env::var_os("CHORA_BLESS").is_some() {
        std::fs::write(golden, table).unwrap();
    }
    let name = golden.display();
    assert_eq!(table, std::fs::read_to_string(golden).unwrap(), "{name}");
}
