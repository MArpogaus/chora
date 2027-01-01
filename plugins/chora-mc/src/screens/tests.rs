//! Tests of mc on two screens, on the fake core: `test`, the main one, and
//! `side` beside it.

use std::sync::{Arc, Mutex};

use chora_kit::{
    runtime::Plugin as _,
    testing::{FakeCore, created, focus_changed, surface},
};
use chora_scene::{Command, Event, NodeKind, OutputInfo, PropsUpdate, ROOT, ipc::PressState};
use serde_json::{Value, json};

use crate::{Mc, NAME, config::Look, page_id, region::Region, scene_id, testing};

/// The outputs of the fake core, and the one that the person uses.
#[derive(Clone, Default)]
struct Desk(Arc<Mutex<(Vec<OutputInfo>, String)>>);

impl Desk {
    fn uses(&self, name: &str) {
        name.clone_into(&mut self.0.lock().unwrap().1);
    }

    fn listed(&self) -> Value {
        let (outputs, used) = &*self.0.lock().unwrap();
        let with_use = |output: &OutputInfo| {
            let mut value = serde_json::to_value(output).unwrap();
            value["in_use"] = json!(output.name == *used);
            value
        };
        outputs.iter().map(with_use).collect()
    }

    /// An output is plugged in, and mc hears of it.
    fn plug(&self, mc: &mut Mc, output: OutputInfo) {
        self.0.lock().unwrap().0.push(output.clone());
        mc.event(Event::OutputChanged { output }).unwrap();
    }

    fn unplug(&self, mc: &mut Mc, name: &str) {
        self.0.lock().unwrap().0.retain(|o| o.name != name);
        mc.event(Event::OutputRemoved { name: name.into() })
            .unwrap();
    }
}

fn side() -> OutputInfo {
    let mut output = chora_kit::testing::output("side");
    output.position = [1280, 0];
    output.size = [1000, 700];
    output
}

/// mc as a window manager with the agenda on `test` and the first free page
/// on `side`; the person uses `test`.
fn two(dir: &str) -> (Mc, FakeCore, Desk) {
    let core = FakeCore::start().selecting();
    let desk = Desk::default();
    let told = desk.clone();
    core.outputs_by(move || told.listed());
    let mut mc = testing::mc_on(&core, dir, [1280, 800]);
    mc.manage_windows = true;
    mc.build().unwrap();
    mc.show("agenda", true).unwrap();
    desk.0.lock().unwrap().0.push(mc.output.clone().unwrap());
    desk.uses("test");
    desk.plug(&mut mc, side());
    (mc, core, desk)
}

fn pages(mc: &Mc) -> [Option<&str>; 2] {
    ["test", "side"].map(|name| {
        let found = mc.screens().find(|(output, _)| output.name == name)?;
        found.1.map(String::as_str)
    })
}

fn parent(core: &FakeCore, id: &str) -> Option<String> {
    let model = core.model();
    let model = model.lock().unwrap();
    model.scene.node(id)?.parent.clone()
}

fn focused(core: &FakeCore) -> Option<String> {
    let model = core.model();
    let model = model.lock().unwrap();
    let found = (model.scene.focused_surface()).or(model.scene.focused_node());
    found.map(str::to_owned)
}

fn key(mc: &mut Mc, key: &str) {
    mc.event(Event::NodeKey {
        node: page_id("agenda"),
        key: key.into(),
        code: 0,
        state: PressState::Pressed,
        modifiers: Vec::new(),
        text: None,
        injected: false,
    })
    .unwrap();
}

/// A new window of the app `app`.
fn opens(mc: &mut Mc, core: &FakeCore, id: &str) {
    surface(&core.model(), id);
    mc.event(created(id, None)).unwrap();
}

/// The second screen stayed black. It shows a page of its own from the same
/// list, with a header and a footer, and the column stays on the main one.
#[test]
fn a_second_screen_shows_a_page_of_its_own() {
    let (mc, core, _desk) = two("screens-two");
    assert_eq!(pages(&mc), [Some("agenda"), Some("morning")]);
    assert_eq!(
        parent(&core, &scene_id("morning")).as_deref(),
        Some("mc-screen-side")
    );
    assert_eq!(parent(&core, &scene_id("agenda")).as_deref(), Some(NAME));
    let regions: Vec<Region> = mc.items("morning").into_keys().collect();
    assert_eq!(regions, [Region::Header, Region::Footer]);
    assert!(mc.items("agenda").contains_key(&Region::Right));
    let model = core.model();
    let claims = |id: &str| model.lock().unwrap().scene.node(id)?.props.claim;
    assert_eq!(
        claims("mc-screen-side").unwrap()[0].to_bits(),
        1280_f64.to_bits()
    );
    assert!(claims(NAME).is_some());
    assert_eq!(
        focused(&core),
        Some(page_id("agenda")),
        "the keyboard stays"
    );
}

/// A plugin that shows the scenes of mc in a pane, and mc beside another
/// look with `--output`, have one screen as before.
#[test]
fn mc_without_windows_fills_one_screen() {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "screens-pane", [1280, 800]);
    core.outputs(json!([mc.output.clone().unwrap(), side()]));
    mc.show("agenda", true).unwrap();
    mc.event(Event::OutputChanged { output: side() }).unwrap();
    assert_eq!(pages(&mc), [Some("agenda"), None]);
}

/// A page stands on one screen: a turn skips the one that the other shows,
/// and the footer names the page that the turn shows.
#[test]
fn a_turn_skips_the_page_of_the_other_screen() {
    let (mut mc, _core, _desk) = two("screens-turn");
    let order = mc.order();
    let line = mc.next_page_line("agenda").unwrap();
    mc.turn(Look::NextScene);
    assert_eq!(pages(&mc), [Some(order[2].as_str()), Some("morning")]);
    assert!(line.contains(&mc.number(&order[2])), "{line}");
    mc.turn(Look::PreviousScene);
    assert_eq!(pages(&mc), [Some("agenda"), Some("morning")]);
}

/// A direct way to a page that the other screen shows moves the keyboard
/// there and no page.
#[test]
fn a_way_to_a_page_that_shows_goes_to_its_screen() {
    let (mut mc, core, _desk) = two("screens-go");
    mc.show("morning", true).unwrap();
    assert_eq!(pages(&mc), [Some("agenda"), Some("morning")]);
    assert_eq!(focused(&core), Some(page_id("morning")));
    assert!(!mc.at_main());
    mc.show("agenda", false).unwrap();
    assert!(!mc.at_main(), "an agent moves no keyboard");
}

/// The keys act on the screen that the person uses, and each screen has a
/// trail of its own for Escape.
#[test]
fn the_keys_turn_the_page_of_the_screen_in_use() {
    let (mut mc, _core, desk) = two("screens-keys");
    let order = mc.order();
    desk.uses("side");
    key(&mut mc, "Right");
    assert_eq!(pages(&mc), [Some("agenda"), Some(order[2].as_str())]);
    desk.uses("test");
    key(&mut mc, "Right");
    assert_eq!(pages(&mc), [Some("morning"), Some(order[2].as_str())]);
    key(&mut mc, "Escape");
    assert_eq!(pages(&mc), [Some("agenda"), Some(order[2].as_str())]);
    desk.uses("side");
    key(&mut mc, "Escape");
    assert_eq!(pages(&mc), [Some("agenda"), Some("morning")]);
}

/// A press on the page of the other screen gives that page the keyboard.
#[test]
fn a_press_takes_the_keyboard_to_the_other_screen() {
    let (mut mc, core, desk) = two("screens-press");
    desk.uses("side");
    let wheel = crate::wheel_id("morning");
    mc.press(&wheel, [[1500.0, 300.0], [0.0; 2]], false)
        .unwrap();
    assert_eq!(focused(&core), Some(page_id("morning")));
    desk.uses("test");
    let door = format!("{}-doors-volume-hit", mc.region_id(Region::Right));
    mc.press(&door, [[1200.0, 700.0], [0.0; 2]], false).unwrap();
    assert_eq!(
        focused(&core),
        Some(page_id("morning")),
        "a door takes none"
    );
}

/// A new window opens on the screen that the person uses, in the size of
/// that screen, and the page before comes back there as it closes.
#[test]
fn a_window_opens_and_closes_on_the_screen_in_use() {
    let (mut mc, core, desk) = two("screens-window");
    desk.uses("side");
    opens(&mut mc, &core, "s1");
    let page = mc.windows.keys().next().unwrap().clone();
    assert_eq!(pages(&mc), [Some("agenda"), Some(page.as_str())]);
    assert_eq!(parent(&core, "s1"), Some(scene_id(&page)));
    assert_eq!(
        parent(&core, &scene_id(&page)).as_deref(),
        Some("mc-screen-side")
    );
    let state = mc.state().unwrap();
    assert_eq!(state["windows"][0]["output"], "side");
    assert_eq!(state["windows"][0]["shown"], true);
    let wide = mc.window_box(&page).unwrap();
    assert!(wide[0] + wide[2] <= 1000.0, "{wide:?}");
    desk.uses("test");
    key(&mut mc, "Right");
    mc.event(Event::SurfaceDestroyed {
        surface: "s1".into(),
    })
    .unwrap();
    assert_eq!(pages(&mc)[1], Some("agenda"), "the first free page");
    assert!(mc.at_main(), "the keyboard stays where the person is");
}

/// A page that turns up on the other screen takes its window along.
#[test]
fn a_window_goes_with_its_page_to_the_other_screen() {
    let (mut mc, core, desk) = two("screens-move");
    opens(&mut mc, &core, "s1");
    let page = mc.windows.keys().next().unwrap().clone();
    mc.show("agenda", true).unwrap();
    desk.uses("side");
    mc.follow_person().unwrap();
    mc.show(&page, true).unwrap();
    assert_eq!(pages(&mc), [Some("agenda"), Some(page.as_str())]);
    assert_eq!(parent(&core, "s1"), Some(scene_id(&page)));
    assert_eq!(focused(&core).as_deref(), Some("s1"));
}

/// The screen that goes leaves its page and its window in the list, the
/// keyboard goes to the other one, and it shows the page again as it comes.
#[test]
fn a_screen_that_goes_keeps_its_page_in_the_list() {
    let (mut mc, core, desk) = two("screens-gone");
    desk.uses("side");
    opens(&mut mc, &core, "s1");
    let page = mc.windows.keys().next().unwrap().clone();
    desk.uses("test");
    desk.unplug(&mut mc, "side");
    assert_eq!(pages(&mc), [Some("agenda"), None]);
    assert_eq!(focused(&core), Some(page_id("agenda")));
    assert_eq!(parent(&core, "s1"), Some(scene_id(&page)), "it runs on");
    assert_eq!(parent(&core, &scene_id(&page)).as_deref(), Some(NAME));
    assert!(!testing::has(&core.model(), "mc-screen-side"));
    desk.plug(&mut mc, side());
    assert_eq!(pages(&mc), [Some("agenda"), Some(page.as_str())]);
    desk.unplug(&mut mc, "side");
    key(&mut mc, "Escape");
    assert_ne!(pages(&mc)[0], Some("agenda"), "Escape goes on from there");
}

/// The nodes of a page that is being written go with its screen, and the
/// core tells no end of it: mc stayed busy for ever.
#[test]
fn a_screen_that_goes_in_the_midst_of_a_write_leaves_mc_quiet() {
    let (mut mc, _core, desk) = two("screens-write");
    mc.shader = "/write.frag".into();
    mc.method("scene.show", json!({"name": "agents", "output": "side"}))
        .unwrap();
    let busy = |mc: &Mc| mc.state().unwrap()["busy"].to_string();
    assert_eq!(pages(&mc)[1], Some("agents"));
    assert!(busy(&mc).contains("write:mc-s-agents"), "{}", busy(&mc));
    desk.unplug(&mut mc, "side");
    assert!(!busy(&mc).contains("mc-s-agents"), "{}", busy(&mc));
}

/// The main screen goes, as a lid that closes: the other one keeps its page
/// and gets the column, until the main one is back.
#[test]
fn the_column_goes_to_the_screen_that_stays_and_comes_back() {
    let (mut mc, core, desk) = two("screens-lid");
    let main = mc.output.clone().unwrap();
    desk.uses("side");
    desk.unplug(&mut mc, "test");
    assert_eq!(pages(&mc), [None, Some("morning")]);
    assert!(mc.at_main() && mc.column_box().is_some());
    assert_eq!(focused(&core), Some(page_id("morning")));
    assert_eq!(parent(&core, &scene_id("morning")).as_deref(), Some(NAME));
    desk.plug(&mut mc, main);
    assert_eq!(pages(&mc), [Some("agenda"), Some("morning")]);
    assert_eq!(mc.main_output().unwrap().name, "test");
    assert_eq!(parent(&core, &scene_id("agenda")).as_deref(), Some(NAME));
    assert_eq!(
        parent(&core, &scene_id("morning")).as_deref(),
        Some("mc-screen-side")
    );
    assert_eq!(focused(&core), Some(page_id("morning")), "nothing jumps");
}

/// The ids of the nodes of mc, with their parents, but for the turns of the
/// regions.
fn nodes(core: &FakeCore) -> std::collections::BTreeSet<String> {
    let model = core.model();
    let model = model.lock().unwrap();
    let nodes = model.scene.nodes().filter(|n| n.id.starts_with("mc"));
    nodes
        .map(|n| format!("{} in {:?}", n.id, n.parent))
        .map(|line| {
            line.replace("mc-r1", "mc-r0")
                .replace("regions-1", "regions-0")
        })
        .collect()
}

/// A page that stands on another screen is not built again as a screen comes,
/// changes or goes, and after it the nodes are those of one screen.
#[test]
fn a_screen_that_comes_and_goes_leaves_the_other_pages_alone() {
    let (mut mc, core, desk) = two("screens-alone");
    desk.unplug(&mut mc, "side");
    let before = nodes(&core);
    assert!(before.iter().all(|line| !line.contains("mc-screen")));
    let built = core.record(|_, params| {
        let commands = params["commands"].as_array()?;
        let id = |c: &Value, what: &str| c[what]["id"].as_str().map(str::to_owned);
        let touched = |c: &Value| id(c, "create").or_else(|| id(c, "remove"));
        let agenda = commands.iter().filter_map(touched);
        let mut agenda = agenda.filter(|id| id.starts_with("mc-s-agenda") || id == NAME);
        agenda.next()
    });
    desk.plug(&mut mc, side());
    let mut larger = side();
    larger.size = [1600, 900];
    mc.event(Event::OutputChanged { output: larger }).unwrap();
    assert_eq!(pages(&mc), [Some("agenda"), Some("morning")]);
    let wide = mc.geometry("morning").unwrap().text;
    assert!(wide[0] + wide[2] > 1000.0, "it has the new size: {wide:?}");
    desk.unplug(&mut mc, "side");
    assert_eq!(*built.lock().unwrap(), [] as [String; 0]);
    assert_eq!(nodes(&core), before);
}

/// A change of the main screen builds no page of the other one.
#[test]
fn a_change_of_the_main_screen_leaves_the_other_one_alone() {
    let (mut mc, core, _desk) = two("screens-main-change");
    let built = core.record(|_, params| {
        let text = params["commands"].to_string();
        let touched = text.contains(r#"{"remove":{"id":"mc-screen-side"#)
            || text.contains(r#"{"create":{"id":"mc-s-morning""#);
        touched.then_some(text)
    });
    let mut output = mc.output.clone().unwrap();
    output.size = [1440, 900];
    mc.event(Event::OutputChanged { output }).unwrap();
    assert_eq!(*built.lock().unwrap(), [] as [String; 0]);
    assert_eq!(
        parent(&core, &scene_id("morning")).as_deref(),
        Some("mc-screen-side")
    );
}

/// The question of a helper and the chat stand once, in the column, also
/// when the person works on the other screen.
#[test]
fn a_question_and_the_chat_stand_once() {
    let (mut mc, _core, desk) = two("screens-once");
    desk.uses("side");
    mc.follow_person().unwrap();
    let ask = json!({"id": "3", "prompt": "Delete the file?"});
    mc.follow("voice.confirm", "voice", ask).unwrap();
    let slot = mc.chat_slot().expect("a place for the card");
    assert_eq!(mc.slot_sent, Some(("test".into(), Some(slot))));
    let slots = |mc: &Mc, page: &str| {
        let items = mc.items(page).into_values().flat_map(|(items, _)| items);
        items.filter(|i| i.id.ends_with("-chat-slot")).count()
    };
    assert_eq!([slots(&mc, "agenda"), slots(&mc, "morning")], [1, 0]);
}

/// A window on the full screen fills the screen that shows it, and the
/// column stays on the main one.
#[test]
fn a_full_screen_fills_the_screen_of_its_page() {
    let (mut mc, core, desk) = two("screens-full");
    desk.uses("side");
    opens(&mut mc, &core, "s1");
    let page = mc.windows.keys().next().unwrap().clone();
    let request = chora_scene::SurfaceRequest::Fullscreen;
    mc.requested("s1", request, None).unwrap();
    assert_eq!(mc.window_box(&page), Some([0.0, 0.0, 1000.0, 700.0]));
    assert!(mc.column_box().is_some());
    desk.uses("test");
    key(&mut mc, "Right");
    assert!(mc.is_full(&page), "a turn on the main screen ends it not");
}

/// Another look that claims the second screen gets it, and mc takes it
/// again as that look goes.
#[test]
fn a_screen_that_another_look_claims_is_left_to_it() {
    let (mut mc, core, _desk) = two("screens-claimed");
    let mut other = core.connect("tiling");
    let claim = Command::Create {
        id: "tiling".into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            claim: Some(Some([1280.0, 0.0, 1000.0, 700.0])),
            ..PropsUpdate::default()
        },
    };
    let name = || String::from("tiling");
    mc.event(Event::ClientConnected { name: name() }).unwrap();
    other.apply(vec![claim]).unwrap();
    mc.watch_claims().unwrap();
    assert_eq!(pages(&mc), [Some("agenda"), None]);
    other
        .apply(vec![Command::Remove {
            id: "tiling".into(),
            to: None,
        }])
        .unwrap();
    mc.event(Event::ClientDisconnected { name: name() })
        .unwrap();
    mc.watch_claims().unwrap();
    assert_eq!(pages(&mc), [Some("agenda"), Some("morning")]);
}

/// The settings that a key opens over a window on the second screen stand
/// in the column of the main one; the window has its keyboard back after.
#[test]
fn the_settings_borrow_the_keyboard_of_the_other_screen() {
    let (mut mc, core, desk) = two("screens-settings");
    desk.uses("side");
    opens(&mut mc, &core, "s1");
    mc.core_focus = Some("s1".into());
    mc.rows_toggle().unwrap();
    assert!(mc.rows.is_some() && mc.column_box().is_some());
    mc.rows_close().unwrap();
    assert_eq!(focused(&core).as_deref(), Some("s1"), "it has them back");
    mc.core_focus = Some("s1".into());
    mc.rows_toggle().unwrap();
    desk.uses("test");
    mc.press(crate::HUD, [[10.0, 10.0], [0.0; 2]], false)
        .unwrap();
    assert!(mc.rows.is_none(), "a press beside them closes them");
    assert_eq!(pages(&mc)[0], Some("agenda"));
    assert!(mc.at_main(), "the press was on the main screen");
}

/// An agent shows a page on the screen that it names, without the keyboard.
#[test]
fn a_page_shows_on_the_screen_that_an_agent_names() {
    let (mut mc, core, _desk) = two("screens-agent");
    let on = |name: &str, output: &str| json!({"name": name, "output": output});
    mc.method("scene.show", on("overview", "side")).unwrap();
    assert_eq!(pages(&mc), [Some("agenda"), Some("overview")]);
    assert_eq!(focused(&core), Some(page_id("agenda")));
    assert!(mc.method("scene.show", on("morning", "none")).is_err());
    let list = mc.method("scene.list", Value::Null).unwrap();
    assert_eq!(
        list["screens"],
        json!({"test": "agenda", "side": "overview"})
    );
    assert_eq!(list["current"], "agenda");
}

/// A press on a door of the column, over a program on the main screen, takes
/// neither the keyboard nor the screen at hand from the page beside it, and a
/// press on the page of the main screen takes both.
#[test]
fn a_door_leaves_the_keyboard_on_the_other_screen() {
    let (mut mc, core, desk) = two("screens-door");
    opens(&mut mc, &core, "s1");
    desk.uses("side");
    mc.press(
        &crate::wheel_id("morning"),
        [[1500.0, 300.0], [0.0; 2]],
        false,
    )
    .unwrap();
    assert_eq!(focused(&core), Some(page_id("morning")));
    desk.uses("test");
    let door = format!("{}-doors-volume-hit", mc.region_id(Region::Right));
    mc.press(&door, [[1200.0, 700.0], [0.0; 2]], false).unwrap();
    assert_eq!(focused(&core), Some(page_id("morning")));
    assert!(!mc.at_main());
    assert!(
        mc.hit_token(&door).is_some(),
        "the door is found all the same"
    );
    mc.press(crate::HUD, [[100.0, 300.0], [0.0; 2]], false)
        .unwrap();
    assert_eq!(focused(&core).as_deref(), Some("s1"));
}

/// Another look claims the screen that the person types on: the program
/// there runs on out of sight, and must not get the keys.
#[test]
fn a_screen_that_is_claimed_gives_its_keyboard_back() {
    let (mut mc, core, desk) = two("screens-claimed-keys");
    desk.uses("side");
    opens(&mut mc, &core, "s1");
    assert_eq!(focused(&core).as_deref(), Some("s1"));
    let mut other = core.connect("tiling");
    let claim = Command::Create {
        id: "tiling".into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            claim: Some(Some([1280.0, 0.0, 1000.0, 700.0])),
            ..PropsUpdate::default()
        },
    };
    other.apply(vec![claim]).unwrap();
    mc.sync_screens().unwrap();
    assert_eq!(focused(&core), Some(page_id("agenda")));
}

/// A page that turns on another screen by itself leaves the settings open,
/// with the keyboard that they borrowed.
#[test]
fn a_page_on_another_screen_leaves_the_settings_open() {
    let (mut mc, core, _desk) = two("screens-sheet");
    opens(&mut mc, &core, "s1");
    mc.core_focus = Some("s1".into());
    mc.rows_toggle().unwrap();
    mc.show_on("overview", Some("side")).unwrap();
    assert!(mc.rows.is_some());
    mc.rows_close().unwrap();
    assert_eq!(focused(&core).as_deref(), Some("s1"));
}

/// Both screens go, as monitors that sleep: each shows its page again, also
/// one that has another name now.
#[test]
fn screens_that_all_went_show_their_pages_again() {
    let (mut mc, _core, desk) = two("screens-both");
    let main = mc.output.clone().unwrap();
    desk.unplug(&mut mc, "test");
    desk.unplug(&mut mc, "side");
    mc.rename_in_memory("morning", "dawn");
    desk.plug(&mut mc, main);
    assert_eq!(pages(&mc), [Some("agenda"), None]);
    desk.plug(&mut mc, side());
    assert_eq!(pages(&mc), [Some("agenda"), Some("dawn")]);
}

/// Each of three screens has region sets of its own.
#[test]
fn a_third_screen_has_its_own_regions() {
    let (mut mc, _core, desk) = two("screens-three");
    desk.uses("side");
    key(&mut mc, "Right");
    key(&mut mc, "Right");
    assert_eq!(mc.set & 1, 1, "the set of the screen at hand has turned");
    let mut third = chora_kit::testing::output("third");
    third.position = [2280, 0];
    desk.plug(&mut mc, third);
    let sets = |mc: &mut Mc| {
        let mut sets = Vec::new();
        mc.each_screen(|mc| {
            sets.push(mc.set >> 1);
            Ok(())
        })
        .unwrap();
        sets.sort_unstable();
        sets
    };
    assert_eq!(sets(&mut mc), [0, 1, 2]);
}

/// Another look that starts together with mc claims its screen a moment
/// later, and mc heard nothing of it: two looks held one screen.
#[test]
fn a_look_that_starts_with_mc_gets_its_screen() {
    let core = FakeCore::start().selecting();
    let desk = Desk::default();
    let told = desk.clone();
    core.outputs_by(move || told.listed());
    let mut mc = testing::unbuilt_on(&core, "screens-start", [1280, 800]);
    mc.manage_windows = true;
    let first = mc.output.clone().unwrap();
    desk.0.lock().unwrap().0.extend([first, side()]);
    mc.start(Vec::new()).unwrap();
    assert_eq!(pages(&mc), [Some("agenda"), Some("morning")]);
    let mut other = core.connect("tiling");
    let claim = PropsUpdate {
        claim: Some(Some([1280.0, 0.0, 1000.0, 700.0])),
        ..PropsUpdate::default()
    };
    other
        .apply(vec![crate::create("tiling", NodeKind::Group, ROOT, claim)])
        .unwrap();
    mc.volume_tick().unwrap();
    assert_eq!(pages(&mc)[1], None);
}

/// All screens have one text size, which has room on the narrowest: it is
/// measured again as a screen comes, changes and goes, and both are built
/// again.
#[test]
fn the_narrowest_screen_measures_the_text_size() {
    let (mut mc, core, desk) = two("screens-text-size");
    let file = mc.settings.file().to_owned();
    chora_kit::testing::set_system(&mut mc, &file, "appearance.text_size", 150);
    let narrow = mc.settings.value.zoom();
    let mut wide = side();
    wide.size = [2560, 1440];
    mc.event(Event::OutputChanged { output: wide }).unwrap();
    let grown = mc.settings.value.zoom();
    assert!(grown > narrow, "{grown} after {narrow}");
    mc.event(Event::OutputChanged { output: side() }).unwrap();
    assert_eq!(mc.settings.value.zoom(), narrow, "it is narrow again");
    desk.unplug(&mut mc, "side");
    assert_eq!(mc.settings.value.zoom(), grown, "it went");
    assert_eq!(pages(&mc), [Some("agenda"), None]);
    desk.plug(&mut mc, side());
    assert_eq!(mc.settings.value.zoom(), narrow, "it came");
    assert!(testing::has(&core.model(), "mc-screen-side"));
    assert_eq!(pages(&mc), [Some("agenda"), Some("morning")]);
}

/// A player names the second screen for its full screen: its page goes
/// there and fills it, and the first screen shows another page. A screen
/// that is none of mc changes nothing.
#[test]
fn a_full_screen_goes_to_the_screen_that_it_names() {
    let (mut mc, core, _desk) = two("full-named");
    opens(&mut mc, &core, "s1");
    let page = mc.current.clone().unwrap();
    assert_eq!(pages(&mc)[0], Some(page.as_str()));
    let mut asks = |output: &str| {
        mc.event(Event::SurfaceRequested {
            surface: "s1".into(),
            request: chora_scene::SurfaceRequest::Fullscreen,
            output: Some(output.into()),
            asked: false,
        })
        .unwrap();
        let [test, side] = pages(&mc).map(|p| p.map(str::to_owned));
        (test, side, mc.window_box(&page))
    };
    let (test, _, at) = asks("projector");
    assert_eq!(test.as_ref(), Some(&page));
    assert_eq!(at, Some([0.0, 0.0, 1280.0, 800.0]));
    let (test, side, at) = asks("side");
    assert_eq!(side.as_ref(), Some(&page));
    assert!(test.is_some_and(|test| test != page), "another page");
    assert_eq!(at, Some([0.0, 0.0, 1000.0, 700.0]));
    assert_eq!(focused(&core).as_deref(), Some("s1"));
}

/// The person types on the second screen while a player on the first one
/// asks for the full screen there: it stays where it is.
#[test]
fn a_full_screen_covers_no_window_in_use_on_another_screen() {
    let (mut mc, core, desk) = two("full-unused");
    opens(&mut mc, &core, "s1");
    let player = mc.current.clone().unwrap();
    desk.uses("side");
    opens(&mut mc, &core, "s2");
    let before = pages(&mc).map(|p| p.map(str::to_owned));
    assert_eq!(before[0].as_ref(), Some(&player));
    mc.event(Event::SurfaceRequested {
        surface: "s1".into(),
        request: chora_scene::SurfaceRequest::Fullscreen,
        output: Some("side".into()),
        asked: false,
    })
    .unwrap();
    assert_eq!(pages(&mc).map(|p| p.map(str::to_owned)), before);
    assert_eq!(focused(&core).as_deref(), Some("s2"));
}

/// A person dragged a letter by its title to the second screen, as they had
/// done for years, and nothing happened. It goes there with the keyboard,
/// and its first screen shows another page. A drop on its own screen leaves
/// it where it is.
#[test]
fn a_window_dragged_to_the_other_screen_goes_there() {
    for (tag, binding) in [("drag-title", "move"), ("drag-super", "Super+BTN_LEFT")] {
        let (mut mc, core, desk) = two(tag);
        mc.grab_claimed().unwrap();
        opens(&mut mc, &core, "s1");
        let letter = mc.current.clone();
        let drags = |mc: &mut Mc, state, position| {
            mc.event(Event::InputButton {
                binding: binding.into(),
                state,
                position,
                output: String::new(),
                local: position,
                surface: Some("s1".into()),
                grab: None,
                injected: false,
            })
            .unwrap();
        };
        for (to, screen) in [([200.0, 200.0], 0), ([1500.0, 200.0], 1)] {
            drags(&mut mc, PressState::Pressed, [100.0, 100.0]);
            desk.uses(["test", "side"][screen]);
            drags(&mut mc, PressState::Released, to);
            assert_eq!(pages(&mc)[screen], letter.as_deref(), "{tag} {to:?}");
            assert_ne!(pages(&mc)[1 - screen], letter.as_deref(), "{tag} {to:?}");
            assert_eq!(focused(&core).as_deref(), Some("s1"), "{tag}");
        }
    }
}

/// A player that the person starts from a terminal goes to the second
/// screen: the first one shows the terminal again, not the agenda.
#[test]
fn a_full_screen_on_another_screen_leaves_the_page_from_before() {
    let (mut mc, core, _desk) = two("full-before");
    opens(&mut mc, &core, "s1");
    let terminal = mc.current.clone();
    opens(&mut mc, &core, "s2");
    mc.event(Event::SurfaceRequested {
        surface: "s2".into(),
        request: chora_scene::SurfaceRequest::Fullscreen,
        output: Some("side".into()),
        asked: false,
    })
    .unwrap();
    assert_eq!(pages(&mc)[0], terminal.as_deref());
    assert_eq!(focused(&core).as_deref(), Some("s2"));
}

/// A person closed the film on the other screen and typed on: the words went
/// to a page without a program, while the letter was in front of them. One
/// who worked on a page there before the film goes back to that page.
#[test]
fn a_program_that_ends_gives_the_keys_back_to_the_window_before_it() {
    for (tag, letter_before) in [("back-letter", true), ("back-page", false)] {
        let (mut mc, core, desk) = two(tag);
        surface(&core.model(), "letter");
        mc.event(created("letter", None)).unwrap();
        desk.uses("side");
        mc.follow_person().unwrap();
        surface(&core.model(), "film");
        mc.event(created("film", None)).unwrap();
        let mut used = |surface| mc.event(focus_changed(surface)).unwrap();
        used(Some("letter"));
        if !letter_before {
            used(None);
        }
        used(Some("film"));
        used(None);
        mc.event(Event::SurfaceDestroyed {
            surface: "film".into(),
        })
        .unwrap();
        let has = mc.focus.surface.as_deref() == Some("letter");
        assert_eq!(has, letter_before, "{tag}: {:?}", mc.focus.surface);
    }
}

/// After a crash of mc the terminal of one screen came back on the other,
/// and the first one showed another page: every screen shows again what it
/// showed, and the person goes on where they were.
#[test]
fn a_restart_shows_each_screen_its_page_again() {
    for used in ["test", "side"] {
        let (mut first, core, desk) = two(&format!("again-{used}"));
        for (id, screen) in [
            ("s1", "test"),
            ("s2", "side"),
            ("s3", "side"),
            ("s4", "test"),
        ] {
            desk.uses(screen);
            opens(&mut first, &core, id);
        }
        let on = |mc: &Mc, id: &str| {
            let page = mc.windows.iter().find(|(_, s)| *s == id).unwrap().0;
            mc.screen_of(page)
        };
        let seen = ["s1", "s2", "s3", "s4"].map(|id| on(&first, id));
        let want = [None, None, Some("side".into()), Some("test".into())];
        assert_eq!(seen, want, "before");
        let held = if used == "test" { "s4" } else { "s3" };
        desk.uses(used);
        let focus = first.focus.to(Some(held.into()));
        first.apply(vec![focus]).unwrap();
        drop(first);
        let mut again = testing::unbuilt_on(&core, &format!("again-{used}-2"), [1280, 800]);
        again.manage_windows = true;
        again.start(Vec::new()).unwrap();
        assert_eq!(["s1", "s2", "s3", "s4"].map(|id| on(&again, id)), want);
        let hand = again.output.as_ref().map(|o| o.name.as_str());
        assert_eq!(hand, Some(used), "the screen in use");
        assert_eq!(focused(&core).as_deref(), Some(held));
    }
}

/// A page without a program shows again too, and has the keys.
#[test]
fn a_restart_shows_the_page_in_front_of_a_hidden_program() {
    let (mut first, core, desk) = two("again-page");
    opens(&mut first, &core, "s1");
    first.show("agents", true).unwrap();
    let before = pages(&first).map(|page| page.map(str::to_owned));
    drop(first);
    desk.uses("test");
    let mut again = testing::unbuilt_on(&core, "again-page-2", [1280, 800]);
    again.manage_windows = true;
    again.start(Vec::new()).unwrap();
    assert_eq!(pages(&again).map(|page| page.map(str::to_owned)), before);
    assert_eq!(focused(&core), Some(page_id("agents")), "it has the keys");
}

/// The person had turned to a page on the second screen, and after a restart
/// the words went to the terminal on the first one: the core still names the
/// terminal as focused while a page has the keys, and as mc goes it takes
/// the screen of the terminal for the one in use.
#[test]
fn a_restart_gives_the_keys_back_to_the_page_and_to_no_program_elsewhere() {
    let (mut first, core, desk) = two("again-keys");
    opens(&mut first, &core, "s1");
    let commands = vec![first.focus.to(Some("s1".into()))];
    first.apply(commands).unwrap();
    desk.uses("side");
    first.follow_person().unwrap();
    first.show("agents", true).unwrap();
    let node = first.focus.node().map(str::to_owned);
    assert_eq!(node, Some(page_id("agents")));
    let owner = Some(NAME.to_owned());
    first.event(Event::FocusNode { node, owner }).unwrap();
    let before = pages(&first).map(|page| page.map(str::to_owned));
    drop(first);
    core.model().lock().unwrap().scene.unfocus_node();
    let focus = chora_kit::wm::focus::give("s1");
    core.connect(NAME).apply(vec![focus]).unwrap();
    desk.uses("test");
    let mut again = testing::unbuilt_on(&core, "again-keys-2", [1280, 800]);
    again.manage_windows = true;
    again.start(Vec::new()).unwrap();
    assert_eq!(pages(&again).map(|page| page.map(str::to_owned)), before);
    let hand = again.output.as_ref().map(|o| o.name.as_str());
    assert_eq!(hand, Some("side"));
    let model = core.model();
    let model = model.lock().unwrap();
    let page = page_id("agents");
    assert_eq!(model.scene.focused_node(), Some(page.as_str()));
}

/// The screen of an mc beside the construct went, and another one came to
/// its place. mc still claimed that place: the new screen stayed black, and
/// its windows would have gone to mc. mc claims its screen again when it is
/// back.
#[test]
fn an_mc_of_one_screen_claims_nothing_without_it() {
    let (mut mc, core, desk) = two("claim-gone");
    desk.unplug(&mut mc, "side");
    mc.rt.set_outputs(vec!["test".into()]);
    let claims = || {
        let model = core.model();
        let model = model.lock().unwrap();
        model
            .scene
            .node(NAME)
            .is_some_and(|n| n.props.claim.is_some())
    };
    assert!(claims());
    let own = mc.output.clone().unwrap();
    desk.unplug(&mut mc, "test");
    assert!(!claims(), "its screen went");
    desk.plug(&mut mc, own);
    assert!(claims(), "it is back");
}

/// The windows were on the screen of an mc beside the construct as its cable
/// was pulled: mc kept them with the keyboard, and they showed nowhere. They
/// are free now for the look that has a screen, and come back with the screen
/// of mc when nobody took them.
#[test]
fn an_mc_of_one_screen_lets_its_windows_go_with_it() {
    for certain in [true, false] {
        let (mut mc, core, desk) = two(&format!("windows-gone-{certain}"));
        desk.unplug(&mut mc, "side");
        if certain {
            mc.rt.set_outputs(vec!["test".into()]);
            mc.book = chora_kit::wm::Book::new(NAME, true);
            mc.book.set_output("test");
        }
        let all = ["s1", "s2", "s3"];
        for id in all {
            opens(&mut mc, &core, id);
        }
        let has = |mc: &Mc| all.map(|id| mc.windows.values().any(|s| s == id));
        let own = mc.output.clone().unwrap();
        desk.unplug(&mut mc, "test");
        let model = core.model();
        let owner = |id: &str| {
            let node = model.lock().unwrap().scene.node(id).cloned();
            node.unwrap().owner
        };
        assert_eq!(all.map(|s| owner(s).is_none()), [certain; 3]);
        assert_eq!(has(&mc), [!certain; 3]);
        let keys = model.lock().unwrap().scene.focused_node().is_some();
        assert!(!certain || !keys, "mc holds the keyboard");
        if certain {
            let mut model = model.lock().unwrap();
            model.scene.reserve("s2", Some("construct"));
        }
        desk.plug(&mut mc, own);
        assert_eq!(has(&mc), [true, !certain, true], "its screen is back");
        assert!(mc.current.is_some(), "a page shows");
    }
}

/// The person wrote in the construct on their first screen when mc on the
/// second one crashed: mc came back and took the keyboard, and the rest of
/// their words went nowhere.
#[test]
fn a_restart_leaves_the_keyboard_with_another_look() {
    let (mut first, core, desk) = two("again-other");
    opens(&mut first, &core, "s1");
    drop(first);
    surface(&core.model(), "letter");
    let mut other = core.connect("construct");
    let attach = Command::Attach {
        surface: "letter".into(),
        parent: ROOT.into(),
    };
    let focus = chora_kit::wm::focus::give("letter");
    let claim = Command::Create {
        id: "construct".into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            claim: Some(Some([0.0, 0.0, 800.0, 600.0])),
            ..PropsUpdate::default()
        },
    };
    other.apply(vec![claim, attach, focus]).unwrap();
    desk.uses("test");
    let mut again = testing::unbuilt_on(&core, "again-other-2", [1280, 800]);
    again.manage_windows = true;
    again.start(Vec::new()).unwrap();
    assert_eq!(focused(&core).as_deref(), Some("letter"));
    assert_eq!(core.model().lock().unwrap().scene.focused_node(), None);
}

/// Another look took the second screen, and the person asked for the page
/// that stood there before mc looked for the claim: mc went to that screen
/// and lost it a moment later, and the page never came. The key looks first.
/// As that look goes, the next key finds the screen again.
#[test]
fn a_page_asked_for_as_its_screen_goes_comes_to_the_one_that_stays() {
    let (mut mc, core, desk) = two("claim-key");
    let asked = pages(&mc)[1].unwrap().to_owned();
    mc.show("overview", true).unwrap();
    let mut other = core.connect("tiling");
    let name = || "tiling".to_owned();
    mc.event(Event::ClientConnected { name: name() }).unwrap();
    let claim = PropsUpdate {
        claim: Some(Some([1280.0, 0.0, 1000.0, 700.0])),
        ..PropsUpdate::default()
    };
    let group = crate::create("tiling", NodeKind::Group, ROOT, claim);
    other.apply(vec![group]).unwrap();
    desk.uses("side");
    mc.follow_person().unwrap();
    mc.show(&asked, true).unwrap();
    mc.volume_tick().unwrap();
    assert_eq!(pages(&mc), [Some(asked.as_str()), None]);
    let gone = Command::Remove {
        id: "tiling".into(),
        to: None,
    };
    other.apply(vec![gone]).unwrap();
    mc.event(Event::ClientDisconnected { name: name() })
        .unwrap();
    mc.follow_person().unwrap();
    assert_eq!(pages(&mc)[0], Some(asked.as_str()), "it stays");
    assert!(pages(&mc)[1].is_some(), "the free screen has a page");
}

/// The core keeps the claim of a look that ended for ten seconds, and mc
/// looked for it for just as long: the screen stayed empty for ever.
#[test]
fn the_screen_of_a_look_that_ended_has_a_page_again() {
    let (mut mc, core, _desk) = two("claim-grace");
    let mut other = core.connect("tiling");
    let claim = PropsUpdate {
        claim: Some(Some([1280.0, 0.0, 1000.0, 700.0])),
        ..PropsUpdate::default()
    };
    let group = crate::create("tiling", NodeKind::Group, ROOT, claim);
    other.apply(vec![group]).unwrap();
    let name = "tiling".to_owned();
    mc.event(Event::ClientDisconnected { name }).unwrap();
    let ticks_of_ten_seconds = 20;
    for _ in 0..=ticks_of_ten_seconds {
        mc.volume_tick().unwrap();
    }
    assert_eq!(pages(&mc)[1], None, "the claim is still there");
    let gone = Command::Remove {
        id: "tiling".into(),
        to: None,
    };
    other.apply(vec![gone]).unwrap();
    mc.volume_tick().unwrap();
    assert!(pages(&mc)[1].is_some(), "mc fills it");
}
