//! Tests of the actions of mc on the fake core: the drag of a window, the
//! looks that turn the scenes and the regions, and the host actions.

use chora_kit::actions::System;
use chora_kit::actions::perform::{Failure, Host};
use chora_kit::runtime::Plugin as _;
use chora_kit::testing::{FakeCore, created, owner, surface};
use chora_scene::{Command, NodeKind, PropsUpdate, ROOT};

use crate::config::Look;
use crate::keys::List;
use crate::region::Region;
use crate::testing;
use crate::{Action, Mc, NAME, PressState};

const DRAG: &str = "Super+BTN_LEFT";

/// Binds `binding` to `action` in the runtime of mc, as the grabs of the
/// settings do on the real core.
fn bind(mc: &mut Mc, binding: &str, action: Action) {
    mc.rt.grab(binding.parse().unwrap(), action).unwrap();
}

/// mc with the drag bound, as the default settings bind it.
fn dragging(dir: &str) -> (Mc, chora_kit::testing::Model) {
    let (mut mc, model) = testing::mc(dir, [1280, 800]);
    bind(&mut mc, DRAG, Action::System(System::Drag));
    (mc, model)
}

/// The list of all keys and the chat stand in the same column, so one
/// makes way for the other. The chat lost its place under the list and
/// opened over the page (round 2 of the simulated users, 12-25).
#[test]
fn the_list_of_all_keys_and_the_chat_make_way_for_each_other() {
    let (mut mc, model) = testing::mc("keys-over-chat", [1280, 800]);
    mc.show("agenda", true).unwrap();
    let chat = |open: bool| serde_json::json!({"output": "test", "open": open});
    mc.chat_drawer(&chat(true)).unwrap();
    model.lock().unwrap().called.clear();
    mc.perform(Action::System(System::Keys));
    let asked = format!("{:?}", model.lock().unwrap().called);
    assert!(
        asked.contains("chat.hide"),
        "the list closes the chat: {asked}"
    );
    mc.chat_drawer(&chat(false)).unwrap();
    assert_eq!(mc.keys, List::All);
    mc.chat_drawer(&chat(true)).unwrap();
    assert_eq!(mc.keys, List::Six, "the chat closes the list");
    assert!(mc.chat_slot().is_some(), "and has its place in the column");
}

/// A press on the drag binding takes the window that mc shows.
#[test]
fn a_press_on_the_drag_takes_the_shown_window() {
    let (mut mc, _model) = dragging("acts-press-shown");
    mc.show("agenda", false).unwrap();
    mc.windows.insert("agenda".into(), "s1".into());
    mc.drag(DRAG, PressState::Pressed, [10.0, 10.0], None);
    assert_eq!(mc.dragged.as_deref(), Some("s1"));
}

/// A press on a window of mc takes that window, not the shown one.
#[test]
fn a_press_on_a_window_of_mc_takes_that_window() {
    let (mut mc, _model) = dragging("acts-press-on");
    mc.windows.insert("agenda".into(), "s1".into());
    mc.windows.insert("mission".into(), "s2".into());
    mc.drag(DRAG, PressState::Pressed, [10.0, 10.0], Some("s2".into()));
    assert_eq!(mc.dragged.as_deref(), Some("s2"));
}

/// A press on a surface that mc does not hold takes nothing: mc moves no
/// window it does not own.
#[test]
fn a_press_on_a_foreign_surface_takes_nothing() {
    let (mut mc, _model) = dragging("acts-press-foreign");
    mc.windows.insert("agenda".into(), "s1".into());
    mc.drag(
        DRAG,
        PressState::Pressed,
        [10.0, 10.0],
        Some("other".into()),
    );
    assert_eq!(mc.dragged, None);
}

/// A press on a binding that is not the drag takes nothing.
#[test]
fn a_press_on_another_binding_takes_nothing() {
    let (mut mc, _model) = testing::mc("acts-press-other", [1280, 800]);
    mc.show("agenda", false).unwrap();
    mc.windows.insert("agenda".into(), "s1".into());
    mc.drag("Super+x", PressState::Pressed, [10.0, 10.0], None);
    assert_eq!(mc.dragged, None);
}

/// A release without a press gives nothing and keeps nothing.
#[test]
fn a_release_without_a_press_gives_nothing() {
    let (mut mc, model) = dragging("acts-release-none");
    mc.drag(DRAG, PressState::Released, [10.0, 10.0], None);
    assert_eq!(mc.dragged, None);
    assert!(
        !model
            .lock()
            .unwrap()
            .calls
            .iter()
            .any(|c| c == "window.give")
    );
}

/// A release on no claim of another window manager keeps the window with
/// mc and ends the drag.
#[test]
fn a_release_on_no_claim_keeps_the_window_and_ends_the_drag() {
    let (mut mc, model) = dragging("acts-release-keep");
    mc.show("agenda", false).unwrap();
    mc.windows.insert("agenda".into(), "s1".into());
    mc.drag(DRAG, PressState::Pressed, [10.0, 10.0], None);
    assert_eq!(mc.dragged.as_deref(), Some("s1"));
    mc.drag(DRAG, PressState::Released, [10.0, 10.0], None);
    assert_eq!(mc.dragged, None);
    assert!(
        !model
            .lock()
            .unwrap()
            .calls
            .iter()
            .any(|c| c == "window.give")
    );
    assert!(mc.windows.contains_key("agenda"));
}

/// Next and previous walk the order of the scenes and wrap at the ends.
#[test]
fn next_and_previous_walk_the_scenes_and_wrap() {
    let (mut mc, _model) = testing::mc("acts-turn-walk", [1280, 800]);
    let order = mc.order();
    assert!(order.len() > 2, "the built-in scenes: {order:?}");
    mc.show(&order[0], false).unwrap();
    mc.perform(Action::Look(Look::NextScene));
    assert_eq!(mc.current.as_deref(), Some(order[1].as_str()));
    mc.perform(Action::Look(Look::PreviousScene));
    assert_eq!(mc.current.as_deref(), Some(order[0].as_str()));
    mc.perform(Action::Look(Look::PreviousScene));
    assert_eq!(mc.current.as_deref(), order.last().map(String::as_str));
    mc.perform(Action::Look(Look::NextScene));
    assert_eq!(mc.current.as_deref(), Some(order[0].as_str()));
}

/// A scene look shows the named scene.
#[test]
fn a_scene_look_shows_the_named_scene() {
    let (mut mc, _model) = testing::mc("acts-turn-scene", [1280, 800]);
    mc.perform(Action::Look(Look::Scene("mission".into())));
    assert_eq!(mc.current.as_deref(), Some("mission"));
}

/// A scene look of a scene that does not exist keeps the current scene.
#[test]
fn a_scene_look_of_a_missing_scene_keeps_the_current_one() {
    let (mut mc, _model) = testing::mc("acts-turn-missing", [1280, 800]);
    mc.show("agenda", false).unwrap();
    mc.perform(Action::Look(Look::Scene("no-such-scene".into())));
    assert_eq!(mc.current.as_deref(), Some("agenda"));
}

/// A toggle of a region hides the region that the scene shows, and a second
/// toggle shows it again.
#[test]
fn a_toggle_hides_a_shown_region_and_a_second_one_shows_it() {
    let (mut mc, _model) = testing::mc("acts-turn-toggle", [1280, 800]);
    mc.show("agenda", false).unwrap();
    mc.perform(Action::Look(Look::Toggle(Region::Right)));
    assert_eq!(mc.toggled.get(&Region::Right), Some(&false));
    mc.perform(Action::Look(Look::Toggle(Region::Right)));
    assert_eq!(mc.toggled.get(&Region::Right), Some(&true));
}

/// A solo of a content takes the region, and a second solo of it gives the
/// region back.
#[test]
fn a_solo_takes_the_region_and_a_second_one_gives_it_back() {
    let (mut mc, _model) = testing::mc("acts-turn-solo", [1280, 800]);
    mc.show("agenda", false).unwrap();
    let solo = || {
        Action::Look(Look::Solo {
            content: "notes".into(),
            region: Region::Right,
        })
    };
    mc.perform(solo());
    assert!(mc.solo.is_some(), "the solo holds the region");
    mc.perform(solo());
    assert!(mc.solo.is_none(), "the second solo gives it back");
}

/// Round 1 of the simulated users (12-24): with the mouse no window of a
/// page could be closed, and its footer had no way on.
#[test]
fn a_page_with_a_window_has_a_door_that_closes_it() {
    let core = FakeCore::start();
    let mut mc = testing::mc_on(&core, "acts-close", [1280, 800]);
    let asked = core.record(|method, params| {
        let close = params["commands"][0]["close"]["surface"].as_str()?;
        (method == "scene.apply").then(|| close.to_owned())
    });
    let footer = |mc: &crate::Mc, scene: &str| {
        let (items, _) = &mc.items(scene)[&Region::Footer];
        let words = items.iter().filter_map(|i| i.props.text.clone());
        words.collect::<Vec<_>>()
    };
    mc.show("terminal", false).unwrap();
    assert!(!footer(&mc, "terminal").contains(&"Close window".into()));
    surface(&core.model(), "s1");
    mc.windows.insert("terminal".into(), "s1".into());
    let want = ["← 4  Mission Control", "Close window", "→ 6  Overview"];
    assert_eq!(footer(&mc, "terminal"), want);
    mc.close().unwrap();
    assert_eq!(asked.lock().unwrap().last().unwrap(), "s1");
}

/// The keys action flips the key list between its two states.
#[test]
fn the_keys_action_flips_the_key_list() {
    let (mut mc, _model) = testing::mc("acts-host-keys", [1280, 800]);
    let before = mc.keys;
    mc.keys().unwrap();
    assert_ne!(mc.keys, before);
    mc.keys().unwrap();
    assert_eq!(mc.keys, before);
}

/// The chat action asks the assistant to show its chat.
#[test]
fn the_chat_action_asks_the_assistant_to_show_its_chat() {
    let (mut mc, model) = testing::mc("acts-host-chat", [1280, 800]);
    mc.chat().unwrap();
    assert!(model.lock().unwrap().calls.iter().any(|c| c == "chat.show"));
}

/// A missing shared script is told in a notice of the notification server.
#[test]
fn a_missing_shared_script_is_told_in_a_notice() {
    let (mut mc, model) = testing::mc("acts-host-noscript", [1280, 800]);
    mc.failed(Failure::NoScript("agenda".into())).unwrap();
    assert!(
        model
            .lock()
            .unwrap()
            .calls
            .iter()
            .any(|c| c == "notify.show")
    );
}

/// A window that did not start is not told: the failure is silent in mc.
#[test]
fn a_window_that_did_not_start_is_not_told() {
    let (mut mc, model) = testing::mc("acts-host-notstarted", [1280, 800]);
    mc.failed(Failure::NotStarted("agenda".into())).unwrap();
    assert!(
        !model
            .lock()
            .unwrap()
            .calls
            .iter()
            .any(|c| c == "notify.show")
    );
}

/// The system action of a binding runs what the binding names.
#[test]
fn a_bound_system_action_runs_through_the_host() {
    let (mut mc, model) = testing::mc("acts-perform-chat", [1280, 800]);
    mc.perform(Action::System(System::Chat));
    assert!(model.lock().unwrap().calls.iter().any(|c| c == "chat.show"));
}

/// mc on a fake core that selects by any selector, with the drag bound and
/// one window of mc that the core knows as its own.
fn holding_a_window(dir: &str) -> (Mc, FakeCore) {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, dir, [1280, 800]);
    bind(&mut mc, DRAG, Action::System(System::Drag));
    surface(&core.model(), "s1");
    mc.event(created("s1", None)).unwrap();
    assert_eq!(
        owner(&core.model(), "s1").as_deref(),
        Some(NAME),
        "mc owns the window"
    );
    mc.windows.insert("agenda".into(), "s1".into());
    (mc, core)
}

/// Another window manager with a claim, which a window can go to.
fn other_manager(core: &FakeCore) -> chora_kit::conn::Conn {
    let mut manager = core.connect("wm-other");
    manager
        .apply(vec![Command::Create {
            id: "wm-other".into(),
            kind: NodeKind::Group,
            parent: ROOT.into(),
            props: PropsUpdate {
                claim: Some(Some([0.0, 0.0, 800.0, 600.0])),
                ..PropsUpdate::default()
            },
        }])
        .unwrap();
    manager
}

/// A release on the claim of another window manager hands the dragged
/// window to it: the core reserves the window for that manager.
#[test]
fn a_release_on_another_claim_hands_the_dragged_window_over() {
    let (mut mc, core) = holding_a_window("acts-handover");
    let _manager = other_manager(&core);
    mc.drag(DRAG, PressState::Pressed, [10.0, 10.0], Some("s1".into()));
    assert_eq!(
        mc.dragged.as_deref(),
        Some("s1"),
        "the press takes the window"
    );
    mc.drag(DRAG, PressState::Released, [10.0, 10.0], None);
    assert_eq!(mc.dragged, None, "the release ends the drag");
    let model = core.model();
    let node = model.lock().unwrap().scene.node("s1").cloned();
    let to = node.and_then(|n| n.to);
    assert_eq!(
        to.as_deref(),
        Some("wm-other"),
        "reserved for the other manager"
    );
}

/// A click on a line of the full key list closes the list, as a menu does,
/// and then acts: the door of the column shows what a line did to the
/// volume. The line of Escape does no more than close it.
#[test]
fn a_click_in_the_full_key_list_closes_it_and_acts() {
    let (mut mc, _) = testing::mc("acts-click-list", [1280, 800]);
    mc.manage_windows = true;
    mc.built = true;
    mc.grab_all().unwrap();
    mc.show("agenda", false).unwrap();
    mc.show("morning", true).unwrap();
    for (binding, page) in [
        ("XF86AudioMute", "morning"),
        ("XF86Back", "morning"),
        ("Super+Home", "agenda"),
    ] {
        mc.keys = crate::keys::List::All;
        mc.click_key(binding);
        assert_eq!(mc.keys, crate::keys::List::Six, "{binding}");
        assert_eq!(mc.current.as_deref(), Some(page), "{binding}");
    }
}

/// The lines of the lock and of the power menu only closed the list: the
/// file spells `Super+Shift+e`, and the core says `Shift+Super+e`.
#[test]
fn each_line_of_the_full_key_list_has_the_action_of_its_key() {
    let (mut mc, _) = testing::mc("acts-lines", [1280, 800]);
    mc.manage_windows = true;
    mc.built = true;
    mc.grab_all().unwrap();
    let rows = crate::keys::all(&mc.settings.value, crate::keys::Holder::Page);
    let bound: Vec<String> = rows.into_iter().filter_map(|row| row.binding).collect();
    assert!(bound.iter().any(|b| b == "Super+Shift+e"), "{bound:?}");
    for binding in bound {
        let action = mc.settings.value.common.bindings.get(&binding).cloned();
        assert_eq!(mc.action_of(&binding), action, "{binding}");
    }
}

/// The line of the settings only closed the list over a window: the list
/// gave the window the keyboard back, and a sheet goes as a window takes
/// the keyboard. The settings take the place of the list, and their end
/// gives the window the keyboard.
#[test]
fn a_click_on_the_settings_in_the_key_list_opens_them_over_a_window() {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "acts-settings", [1280, 800]);
    mc.manage_windows = true;
    mc.grab_all().unwrap();
    surface(&core.model(), "s1");
    mc.event(created("s1", None)).unwrap();
    let used = |mc: &mut Mc, surface| {
        let told = chora_kit::testing::focus_changed(surface);
        mc.event(told).unwrap();
    };
    used(&mut mc, Some("s1"));
    let focused = || {
        let model = core.model();
        let model = model.lock().unwrap();
        model.scene.focused_surface().map(str::to_owned)
    };
    mc.keys().unwrap();
    used(&mut mc, None);
    mc.click_key("Super+comma");
    if let Some(surface) = focused() {
        used(&mut mc, Some(&surface));
    }
    assert!(mc.rows.is_some() && mc.keys == List::Six);
    mc.rows_close().unwrap();
    assert_eq!(focused().as_deref(), Some("s1"));
}

/// mc with a window that has the keyboard under the open chat, whose field
/// has it now.
fn chatting(tag: &str) -> (Mc, FakeCore) {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, tag, [1280, 800]);
    mc.manage_windows = true;
    for id in ["s1", "s2"] {
        surface(&core.model(), id);
        mc.event(created(id, None)).unwrap();
    }
    mc.event(chora_kit::testing::focus_changed(Some("s2")))
        .unwrap();
    let chat = serde_json::json!({"output": "test", "open": true});
    mc.emitted("assistant.chat", "assistant", chat).unwrap();
    let on = serde_json::json!({"on": true});
    mc.emitted("assistant.chat.keyboard", "assistant", on)
        .unwrap();
    (mc, core)
}

fn focus_of(core: &FakeCore) -> [Option<String>; 2] {
    let model = core.model();
    let model = model.lock().unwrap();
    [model.scene.focused_surface(), model.scene.focused_node()].map(|id| id.map(str::to_owned))
}

/// The settings and the list of all keys closed the chat and left the
/// keyboard to the window: Escape and the arrows went there, or the sheet
/// closed at once. The sheet has the keys, and its end gives the window
/// them back.
#[test]
fn a_sheet_over_the_chat_has_the_keys_and_the_window_has_them_after() {
    let open: [fn(&mut Mc); 2] = [
        |mc| mc.rows_toggle().unwrap(),
        |mc| {
            let Ok(()) = mc.keys();
        },
    ];
    for (i, toggle) in open.into_iter().enumerate() {
        let (mut mc, core) = chatting(&format!("sheet-over-chat-{i}"));
        toggle(&mut mc);
        let closed = serde_json::json!({"output": "test", "open": false});
        mc.emitted("assistant.chat", "assistant", closed).unwrap();
        let [window, page] = focus_of(&core);
        assert_eq!(window, None, "{i}: no window has the keys");
        assert!(page.is_some(), "{i}: the page has them for the sheet");
        toggle(&mut mc);
        assert_eq!(focus_of(&core)[0].as_deref(), Some("s2"), "{i}");
    }
}

/// A person clicked on the next page while the chat was open: the page came
/// with its letter, and nothing had the keyboard that they saw.
#[test]
fn a_page_turned_by_a_click_beside_the_open_chat_has_the_keys() {
    let (mut mc, core) = chatting("turn-over-chat");
    let previous = format!("{}-hit", mc.region_id(Region::Footer));
    mc.press(&previous, [[0.0; 2]; 2], false).unwrap();
    mc.turn(Look::PreviousScene);
    let page = mc.current.clone().unwrap();
    assert_eq!(mc.windows[&page], "s1");
    assert_eq!(focus_of(&core)[0].as_deref(), Some("s1"));
}

/// Escape puts a content away that shows alone in a region, such as the
/// test overlay in the drawer, and leaves the page where it is.
#[test]
fn escape_puts_the_overlay_away_before_it_turns_the_page() {
    let (mut mc, _model) = crate::testing::mc("escape-overlay", [1280, 720]);
    mc.show("agenda", true).unwrap();
    mc.show("overview", true).unwrap();
    mc.solo("overlay", Region::Drawer, None, true).unwrap();
    mc.page_key("Escape", &[], false);
    assert!(mc.solo.is_none(), "the overlay stays");
    assert_eq!(mc.current.as_deref(), Some("overview"), "the page turned");
    mc.page_key("Escape", &[], false);
    assert_eq!(mc.current.as_deref(), Some("agenda"));
}

/// The keys reach a door of the column only while it shows: Return on a
/// hidden one would start what nobody sees.
#[test]
fn a_hidden_column_takes_the_keys_from_its_doors() {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "hidden-doors", [1280, 800]);
    mc.show("overview", true).unwrap();
    assert!(mc.door_key("Down"));
    assert_eq!(mc.door_hit().as_deref(), Some("door:programs"));
    mc.toggle(Region::Right, None, true).unwrap();
    assert!(!mc.door_key("Return"), "the page has the key");
    assert_eq!(mc.door_hit(), None);
    assert!(mc.door_start.is_none(), "no door opens");
}

/// Settings and a full key list that go with their column kept every key:
/// what the person typed went to nobody and changed settings out of sight.
#[test]
fn a_hidden_column_takes_the_sheets_along() {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "hidden-sheets", [1280, 800]);
    mc.show("agenda", true).unwrap();
    mc.windows.insert("agenda".into(), "s1".into());
    let open: [fn(&mut Mc); 2] = [
        |mc| mc.rows_toggle().unwrap(),
        |mc| {
            let Ok(()) = mc.keys();
        },
    ];
    let shut = |mc: &Mc| mc.rows.is_none() && mc.keys == List::Six;
    for (i, open) in open.into_iter().enumerate() {
        mc.core_focus = Some("s1".into());
        open(&mut mc);
        assert!(!shut(&mc) && mc.focus.surface.is_none(), "{i}: it is open");
        mc.toggle(Region::Right, None, true).unwrap();
        assert!(shut(&mc) && mc.column_box().is_none(), "{i}: both go");
        assert_eq!(mc.focus.surface.as_deref(), Some("s1"), "{i}: the keys");
        mc.core_focus = Some("s1".into());
        open(&mut mc);
        assert!(!shut(&mc), "{i}: it opens over a hidden column");
        assert!(mc.column_box().is_some(), "{i}: and brings it");
        open(&mut mc);
        assert!(shut(&mc) && mc.column_box().is_none(), "{i}: and takes it");
        mc.toggle(Region::Right, None, true).unwrap();
    }
}

/// On a screen that has no room for the column no sheet opens, as it would
/// take the keys out of sight.
#[test]
fn no_sheet_opens_where_the_column_has_no_room() {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "narrow-sheets", [600, 800]);
    mc.show("agenda", true).unwrap();
    assert!(mc.column_box().is_none(), "no room");
    mc.windows.insert("agenda".into(), "s1".into());
    mc.core_focus = Some("s1".into());
    mc.rows_toggle().unwrap();
    assert!(mc.rows.is_none());
    let Ok(()) = mc.keys();
    assert_eq!(mc.keys, List::Six);
    assert_eq!(mc.focus.surface.as_deref(), Some("s1"));
}

/// mc with the window `s1` on the page terminal and `s2` on the morning.
/// The chat field took the keyboard on the terminal, so that a turn of the
/// page leaves the focus of the core on `s1`.
fn turned_under_the_chat(dir: &str, page: &str) -> (Mc, FakeCore) {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, dir, [1280, 800]);
    for (scene, window) in [("terminal", "s1"), ("morning", "s2")] {
        surface(&core.model(), window);
        mc.event(created(window, None)).unwrap();
        mc.windows.retain(|_, shown| shown != window);
        mc.windows.insert(scene.into(), window.into());
    }
    mc.show("terminal", true).unwrap();
    mc.chat = crate::Chat {
        open: true,
        keys: true,
        waits: false,
    };
    mc.show(page, true).unwrap();
    let focused = mc.rt.conn.focused_surface().unwrap().map(|node| node.id);
    assert_eq!(focused.as_deref(), Some("s1"), "the core keeps the focus");
    (mc, core)
}

/// Super+x closes what the person sees: the program of a hidden page kept
/// the focus of the core while the chat had the keyboard, and closed.
#[test]
fn close_takes_the_window_in_sight_and_never_a_hidden_one() {
    for (page, want) in [("morning", Some("s2")), ("agenda", None)] {
        let (mut mc, core) = turned_under_the_chat(&format!("close-{page}"), page);
        let asked = core.record(|_, params| {
            let close = params["commands"][0]["close"]["surface"].as_str()?;
            Some(close.to_owned())
        });
        let Ok(()) = mc.close();
        let asked = asked.lock().unwrap().clone();
        assert_eq!(asked.first().map(String::as_str), want, "{page}");
    }
}

/// The give key hands over what the person sees, as the close does.
#[test]
fn give_takes_the_window_in_sight_and_never_a_hidden_one() {
    for (page, want) in [("morning", Some("s2")), ("agenda", None)] {
        let (mut mc, core) = turned_under_the_chat(&format!("give-{page}"), page);
        let _xp = other_manager(&core);
        let Ok(()) = Host::give(&mut mc, "wm-other");
        let model = core.model();
        let to = |id: &str| model.lock().unwrap().scene.node(id)?.to.clone();
        assert_eq!(to("s1"), None, "{page}: the hidden window stays");
        assert_eq!(to("s2").is_some(), want.is_some(), "{page}");
    }
}

/// A person who clicked a program while the chat was open gives it Escape
/// too, but the head of the chat still named that key for its end.
#[test]
fn the_head_of_the_chat_names_escape_while_it_closes_the_chat() {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "chat-escape", [1280, 800]);
    mc.show("agenda", true).unwrap();
    surface(&core.model(), "s1");
    mc.event(created("s1", None)).unwrap();
    let told = |event: &str, data| chora_scene::Event::Emitted {
        event: event.into(),
        client: "assistant".into(),
        data,
    };
    let output = serde_json::json!({"open": true, "output": "test"});
    mc.event(told("assistant.chat", output)).unwrap();
    let head = |mc: &Mc| {
        let page = mc.current.clone().unwrap();
        let items = mc.items(&page).into_values().flat_map(|(items, _)| items);
        let mut close = items.filter(|item| item.id.ends_with("-chat-close"));
        close.next().and_then(|item| item.props.text).unwrap()
    };
    let mut keys = |on: bool| {
        let data = serde_json::json!({ "on": on });
        mc.event(told("assistant.chat.keyboard", data)).unwrap();
        let drawn = mc.keys_plain.get();
        (head(&mc), drawn)
    };
    assert_eq!(keys(true), ("Esc  Close".into(), true));
    assert_eq!(keys(false), ("Close".into(), false), "the program has it");
    assert_eq!(keys(true), ("Esc  Close".into(), true));
    mc.focus.to_node(Some(mc.page_node("probe")));
    mc.chat.waits = true;
    assert_eq!(head(&mc), "Esc  Close", "a click on the page");
}

/// A page that leaves fades out over the one that comes and still has the
/// pointer: a turn of the wheel right after a turn of the page did nothing.
#[test]
fn the_wheel_right_after_a_turn_scrolls_the_page_that_comes() {
    let (mut mc, _model) = crate::testing::mc("wheel-turn", [1280, 720]);
    mc.show("agenda", true).unwrap();
    mc.show("mission", true).unwrap();
    mc.scroll_page(&crate::wheel_id("agenda"), 24.0).unwrap();
    assert!(mc.scroll["mission"] > 0.0, "it scrolls");
    assert!(!mc.scroll.contains_key("agenda"), "the one that left stays");
}

/// The drawer with a docked terminal went away over a page, by its key or as
/// the terminal ended, and nobody had the keyboard: the arrows of the page
/// did nothing until a click.
#[test]
fn the_page_has_the_keys_again_after_the_drawer() {
    for ends in [false, true] {
        let core = FakeCore::start().selecting();
        let mut mc = testing::mc_on(&core, &format!("drawer-{ends}"), [1280, 800]);
        mc.show("agenda", true).unwrap();
        let rule = serde_json::json!([{"content": "shell", "region": "drawer"}]);
        mc.settings.value.rules = serde_json::from_value(rule).unwrap();
        mc.toggle(Region::Drawer, Some(true), true).unwrap();
        surface(&core.model(), "s1");
        mc.adopt_dock("s1", "shell").unwrap();
        mc.fit("s1").unwrap();
        mc.focus(Some("s1".into())).unwrap();
        if ends {
            core.model().lock().unwrap().scene.remove_surface("s1");
            mc.forget("s1").unwrap();
        } else {
            assert!(!mc.toggle(Region::Drawer, None, true).unwrap());
        }
        let model = core.model();
        let node = model
            .lock()
            .unwrap()
            .scene
            .focused_node()
            .map(str::to_owned);
        assert_eq!(node, Some(crate::page_id("agenda")), "ends {ends}");
    }
}

/// A person with a full day saw the first entries of it and no sign of
/// the others: the page of the agenda ended where the screen did. It
/// scrolls to its last line, as the list of the pages does.
#[test]
fn a_page_of_one_long_list_scrolls_to_its_last_line() {
    for size in [[1366, 768], [1920, 1200]] {
        let (mut mc, _) = testing::mc(&format!("long-{}", size[0]), size);
        mc.show("agenda", true).unwrap();
        let few = mc.scroll_most("agenda");
        assert!(few.abs() < 1.0, "a short day fits");
        let lines: Vec<String> = (0..60).map(|n| format!("09:{n:02}\tCall {n}")).collect();
        let set = serde_json::json!({"scene": "agenda", "panel": "today", "lines": lines});
        mc.method("panel.set", set).unwrap();
        assert!(mc.scroll_most("agenda") > 100.0, "{size:?}");
        let panel = mc.scenes["agenda"].panels[0].clone();
        let [_, y, _, h] = mc.place("agenda", &panel).unwrap();
        let line = mc.ty("body", panel.style.as_ref()).line;
        assert!(
            mc.clip_height("agenda", &panel, [y, h]) > 5.0 * line,
            "the first lines show"
        );
        mc.scroll_current(1e6).unwrap();
        let end = y + mc.lines_whole("agenda", &panel).unwrap() - mc.scroll["agenda"];
        let geo = mc.geometry("agenda").unwrap();
        let foot = geo.text[1] + geo.text[3];
        assert!(
            end <= foot && foot - end < 60.0,
            "{size:?}: {end} of {foot}"
        );
    }
}
