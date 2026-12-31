use chora_kit::{runtime::Plugin as _, testing::FakeCore};
use chora_scene::Event;
use serde_json::{Value, json};

use crate::{Mc, region::Region, testing};

fn hear(mc: &mut Mc, event: &str, data: Value) {
    mc.event(Event::Emitted {
        event: event.into(),
        client: super::SERVER.into(),
        data,
    })
    .unwrap();
}

fn show(mc: &mut Mc, notices: &[(u32, &str, bool)]) {
    let notices: Vec<Value> = notices
        .iter()
        .map(|(id, summary, urgent)| {
            json!({"id": id, "summary": summary, "body": "the text", "urgent": urgent})
        })
        .collect();
    hear(
        mc,
        "notify.changed",
        json!({"view": "mc", "notices": notices}),
    );
}

/// The words of the column whose ids hold `part`.
fn words(mc: &Mc, part: &str) -> Vec<String> {
    let name = mc.current.clone().unwrap();
    let (items, _) = mc.items(&name).remove(&Region::Right).unwrap();
    (items.iter().filter(|i| i.id.contains(part)))
        .filter_map(|i| i.props.text.clone())
        .collect()
}

fn sent(core: &FakeCore, method: &str) -> Vec<Value> {
    (core.model().lock().unwrap().called.iter())
        .filter(|c| c["client"] == "notify" && c["method"] == method)
        .map(|c| c["params"].clone())
        .collect()
}

/// The owner on 12-24: "mc had notifications in the side border before".
#[test]
fn the_notices_stand_in_the_margin_urgent_ones_first() {
    let core = FakeCore::start();
    let mut mc = testing::mc_on(&core, "printed", [1280, 720]);
    mc.show("agenda", false).unwrap();
    hear(&mut mc, "notify.ready", json!({}));
    let said = sent(&core, "notify.print");
    assert_eq!(
        said.last(),
        Some(&json!({"view": "mc", "on": true, "folded": false}))
    );
    assert_eq!(words(&mc, "-notices"), Vec::<String>::new());
    show(
        &mut mc,
        &[
            (1, "Mail", false),
            (2, "Urgent: Disk", true),
            (3, "Rain", false),
        ],
    );
    assert_eq!(words(&mc, "-name"), ["Urgent: Disk", "Rain", "Mail"]);
    assert_eq!(words(&mc, "-notices-title"), ["NOTICES  3"]);
}

/// A click on a notice runs its action, `Clear` takes away all.
#[test]
fn a_click_presses_the_notice_and_clear_closes_all() {
    let core = FakeCore::start();
    let mut mc = testing::mc_on(&core, "printed-click", [1280, 720]);
    mc.show("agenda", false).unwrap();
    show(&mut mc, &[(1, "Mail", false), (3, "Rain", false)]);
    let id = mc.region_id(Region::Right);
    assert!(mc.click_hit(&format!("{id}-notices-1-name-hit")));
    assert_eq!(sent(&core, "notify.press"), [json!({"id": 1})]);
    assert!(mc.click_hit(&format!("{id}-notices-clear-hit")));
    let closed = sent(&core, "notify.close");
    assert_eq!(closed, [json!({"id": 1}), json!({"id": 3})]);
}

/// While the chat is open one line under its head counts them.
#[test]
fn an_open_chat_folds_the_notices_into_a_line() {
    let core = FakeCore::start();
    let mut mc = testing::mc_on(&core, "printed-chat", [1280, 720]);
    mc.show("agenda", false).unwrap();
    show(&mut mc, &[(1, "Mail", false), (3, "Rain", false)]);
    mc.chat.open = true;
    assert_eq!(words(&mc, "-notices"), ["2 notices", "Show"]);
    mc.render().unwrap();
    let folded = |core: &FakeCore| sent(core, "notify.print").last().unwrap()["folded"].clone();
    assert_eq!(folded(&core), true, "nobody sees them: their time stands");
    mc.chat.open = false;
    mc.render().unwrap();
    assert_eq!(folded(&core), false, "Show");
}

/// Without the column the server shows its card.
#[test]
fn a_hidden_column_leaves_the_notices_to_the_card() {
    let core = FakeCore::start();
    let mut mc = testing::mc_on(&core, "printed-hidden", [1280, 720]);
    mc.show("agenda", false).unwrap();
    hear(&mut mc, "notify.ready", json!({}));
    mc.toggled.insert(Region::Right, false);
    mc.render().unwrap();
    let said = sent(&core, "notify.print");
    assert_eq!(
        said.last(),
        Some(&json!({"view": "mc", "on": false, "folded": false}))
    );
}

#[test]
fn a_long_text_ends_after_about_two_lines() {
    let text = super::cut(&"word ".repeat(100));
    assert!(text.chars().count() <= super::LETTERS + 1 && text.ends_with('…'));
    assert_eq!(super::cut("one\n two"), "one two");
}

/// A long title wraps before the time at the right end of its line.
#[test]
fn a_long_title_leaves_room_for_its_time() {
    let core = FakeCore::start();
    let mut mc = testing::mc_on(&core, "title-room", [1280, 720]);
    mc.show("agenda", false).unwrap();
    show(
        &mut mc,
        &[(1, "Starting LibreOffice Writer (Word Processor)", false)],
    );
    let (items, _) = mc.items("agenda").remove(&Region::Right).unwrap();
    let of = |part: &str| items.iter().find(|i| i.id.ends_with(part)).unwrap();
    let column = mc.boxes_of("agenda")[&Region::Right][2];
    let time = mc.ty("margin", None).width("00:00");
    let wraps = |id: &str| {
        let model = core.model();
        let core = model.lock().unwrap();
        core.scene.node(id).and_then(|n| n.props.max_width)
    };
    let title = wraps(&of("-name").id).expect("the title wraps");
    assert!(title + time < column, "{title} and {time} in {column}");
    assert_eq!(
        wraps(&of("-0-text").id),
        Some(column),
        "the text has it all"
    );
}
