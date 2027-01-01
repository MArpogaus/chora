//! The life of a window of tiling on the fake core of the kit, whose scene is
//! the real one.

use chora_kit::testing::{FakeCore, Model};
use chora_scene::{Command, Event, NodeKind, OutputInfo, PropsUpdate, ROOT, SurfaceInfo};
use serde_json::{Value, json};

use crate::{NAME, Tiling, tests::tiling_on};

/// A tiling on the fake core of kit, with its group and the output
/// `A`, as after its start.
pub(crate) fn on_kit_core(core: &FakeCore, tag: &str) -> Tiling {
    let dir = chora_kit::testing::TempDir::new(&format!("chora-tiling-{tag}")).keep();
    std::fs::create_dir_all(&dir).unwrap();
    let mut tiling = tiling_on(core.runtime(NAME), &dir, &[]);
    let group = Command::Create {
        id: NAME.into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate::default(),
    };
    tiling.call_apply(vec![group]).unwrap();
    let output: OutputInfo = serde_json::from_value(json!({"name": "A",
        "size": [800, 600], "position": [0, 0], "scale": 1.0,
        "camera": chora_scene::Transform::default(),
        "work_area": [0, 0, 800, 600], "default_work_area": [0, 0, 800, 600]}))
    .unwrap();
    tiling.handle(Event::OutputChanged { output }).unwrap();
    tiling
}

/// A tiling that starts on the nodes that an earlier one left on the core.
fn on_kit_core_again(core: &FakeCore, tag: &str) -> Tiling {
    let dir = chora_kit::testing::TempDir::new(&format!("chora-tiling-{tag}")).keep();
    std::fs::create_dir_all(&dir).unwrap();
    let mut tiling = tiling_on(core.runtime(NAME), &dir, &[]);
    tiling.start().unwrap();
    (tiling.wm).set_output("A", [0, 0, 800, 600], [0, 0, 800, 600]);
    tiling
}

pub(crate) fn open(core: &FakeCore, tiling: &mut Tiling, id: &str) {
    open_from(core, tiling, id, None);
}

/// Opens a window whose xdg parent is `parent`.
fn open_from(core: &FakeCore, tiling: &mut Tiling, id: &str, parent: Option<&str>) {
    open_with(core, tiling, id, &json!({ "parent": parent }));
}

/// Opens a window with these facts of `surface.created`.
pub(crate) fn open_with(core: &FakeCore, tiling: &mut Tiling, id: &str, facts: &Value) {
    let info = SurfaceInfo {
        app_id: Some("probe".into()),
        ..SurfaceInfo::default()
    };
    core.model().lock().unwrap().scene.add_surface(id, info);
    let mut created = json!({"event": "surface.created",
        "surface": id, "app_id": "probe", "title": null});
    for (key, value) in facts.as_object().unwrap() {
        created[key] = value.clone();
    }
    tiling
        .handle(serde_json::from_value(created).unwrap())
        .unwrap();
}

/// Who draws the title bar is in the node of a window that tiling takes, and
/// a program can change it later.
#[test]
fn a_window_knows_whether_its_program_draws_a_title_bar() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "titled");
    let titled = |tiling: &Tiling| tiling.wm.arrange()[0].titled;
    let info = SurfaceInfo {
        decoration: Some(chora_scene::Decoration::Client),
        ..SurfaceInfo::default()
    };
    (core.model().lock().unwrap().scene).add_surface("s1", info);
    let created = json!({"event": "surface.created",
        "surface": "s1", "app_id": "probe", "title": null});
    tiling
        .handle(serde_json::from_value(created).unwrap())
        .unwrap();
    assert!(titled(&tiling));
    for (by, own) in [("server", false), ("client", true)] {
        let changed = json!({"event": "surface.changed", "surface": "s1",
            "app_id": "probe", "title": null, "size": [300, 200], "decoration": by});
        tiling
            .handle(serde_json::from_value(changed).unwrap())
            .unwrap();
        assert_eq!(titled(&tiling), own, "{by}");
    }
}

/// A program activates its window on its own while the person types in
/// another one: the keyboard stays. A window that they asked for, as with
/// a start of a program that runs already, gets it.
#[test]
fn only_a_window_that_the_person_asked_for_takes_the_focus() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "asked");
    for id in ["s1", "s2"] {
        open(&core, &mut tiling, id);
    }
    for (asked, focused) in [(false, "s2"), (true, "s1")] {
        let event = json!({"event": "surface.requested", "surface": "s1",
            "request": "activate", "asked": asked});
        tiling
            .handle(serde_json::from_value(event).unwrap())
            .unwrap();
        assert_eq!(tiling.wm.focused(), Some(focused), "asked {asked}");
    }
}

/// A window opens on the tag where the person started its program, and the
/// keyboard stays where they are now; one that tiling did not start opens
/// there.
#[test]
fn a_window_opens_on_the_tag_where_it_was_started() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "home");
    let minted =
        core.record(|method, params| (method == "activation.token").then(|| params.to_string()));
    core.respond(|method, _| (method == "activation.token").then(|| json!({"token": "t-1"})));
    open(&core, &mut tiling, "s1");
    tiling.wm.act(&crate::config::Own::ViewTag(2));
    tiling.launch("true");
    assert_eq!(minted.lock().unwrap().len(), 1);
    tiling.wm.act(&crate::config::Own::ViewTag(1));
    open_with(&core, &mut tiling, "s2", &json!({"token": "t-1"}));
    assert_eq!(tiling.wm.shown_windows(), ["s1"]);
    assert_eq!(tiling.wm.focused(), Some("s1"));
    open_with(&core, &mut tiling, "s3", &json!({"token": "other"}));
    assert_eq!(tiling.wm.focused(), Some("s3"));
    tiling.wm.act(&crate::config::Own::ViewTag(2));
    assert_eq!(tiling.wm.shown_windows(), ["s2"]);
    assert_eq!(tiling.wm.focused(), Some("s2"));
}

/// A dialog, as the one that asks for a file, floats over the window that
/// opened it, and that window keeps its tile.
#[test]
fn the_dialog_of_a_window_floats() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "dialog");
    open(&core, &mut tiling, "s1");
    let tile = tiling.sent["s1"].size;
    open_from(&core, &mut tiling, "s2", Some("s1"));
    assert_eq!(tiling.wm.floats("s2"), Some(true));
    assert_eq!(tiling.sent["s1"].size, tile, "the tile stays");
    assert_eq!(tiling.wm.focused(), Some("s2"));
    open_from(&core, &mut tiling, "s3", Some("s9"));
    assert_eq!(tiling.wm.floats("s3"), Some(false), "no such parent");
}

/// A click on a window that fills the screen, or that stays on top, raises
/// it, but never over the dialog that it waits for: the program looked
/// frozen, with its question out of sight.
#[test]
fn a_dialog_stays_over_the_window_that_opened_it() {
    use crate::config::Own;
    for fills in [
        Own::ToggleMaximized,
        Own::ToggleFullscreen,
        Own::ToggleOnTop,
    ] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, "dialog-over");
        open(&core, &mut tiling, "s1");
        open(&core, &mut tiling, "s2");
        tiling.wm.act(&fills);
        open_from(&core, &mut tiling, "s3", Some("s2"));
        open_from(&core, &mut tiling, "s4", Some("s3"));
        assert_eq!(tiling.order, ["s1", "s2", "s3", "s4"], "{fills:?} opened");
        tiling.wm.pointer_focus("s2", true, true, false);
        tiling.relayout().unwrap();
        assert_eq!(tiling.order, ["s1", "s2", "s3", "s4"], "{fills:?} clicked");
        assert_eq!(tiling.wm.focused(), Some("s2"));
    }
}

/// The desktop portal names the window that asks right after the first
/// commit of its dialog, before the first picture: the dialog floats. A
/// window that shows already stays a tile.
#[test]
fn a_dialog_that_gets_its_parent_before_it_shows_floats() {
    for (size, floats) in [([0, 0], true), ([300, 200], false)] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, &format!("late-{floats}"));
        for id in ["s1", "s2"] {
            open(&core, &mut tiling, id);
        }
        let mut told = |parent: Option<&str>| {
            let event = json!({"event": "surface.changed", "surface": "s2",
                "app_id": "portal", "title": null, "size": size, "parent": parent});
            tiling
                .handle(serde_json::from_value(event).unwrap())
                .unwrap();
            tiling.wm.floats("s2")
        };
        assert_eq!(told(None), Some(false));
        assert_eq!(told(Some("s1")), Some(floats), "{size:?}");
    }
}

/// A new tile lay with half its width over a maximized window, and the
/// other tiles stayed behind that one. Its dialog leaves it as it is.
#[test]
fn a_new_tile_brings_a_maximized_window_back_into_the_tiles() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "tile-over-max");
    let shows = |tiling: &mut Tiling, id: &str| {
        let event = json!({"event": "surface.changed", "surface": id,
            "app_id": "probe", "title": null, "size": [300, 200]});
        tiling
            .handle(serde_json::from_value(event).unwrap())
            .unwrap();
    };
    let maximized = |tiling: &Tiling| {
        let placed = tiling.wm.arrange().into_iter().find(|p| p.id == "s2");
        placed.unwrap().states.maximized
    };
    for id in ["s1", "s2"] {
        open(&core, &mut tiling, id);
        shows(&mut tiling, id);
    }
    tiling.wm.act(&crate::config::Own::ToggleMaximized);
    open_from(&core, &mut tiling, "s3", Some("s2"));
    shows(&mut tiling, "s3");
    assert!(maximized(&tiling), "under its dialog");
    open(&core, &mut tiling, "s4");
    assert!(maximized(&tiling), "it may become a dialog");
    shows(&mut tiling, "s4");
    let tiles = tiling.wm.arrange().into_iter().filter(|p| p.states.tiled);
    assert_eq!(tiles.count(), 3);
}

/// The parent of a dialog may come together with its first picture. The
/// dialog floats at its size, over a window that stays maximized.
#[test]
fn a_dialog_that_shows_as_it_gets_its_parent_keeps_its_size() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "late-with-size");
    open(&core, &mut tiling, "s1");
    tiling.wm.act(&crate::config::Own::ToggleMaximized);
    open(&core, &mut tiling, "s2");
    let event = json!({"event": "surface.changed", "surface": "s2",
        "app_id": "portal", "title": null, "size": [300, 200], "parent": "s1"});
    tiling
        .handle(serde_json::from_value(event).unwrap())
        .unwrap();
    assert_eq!(tiling.wm.floats("s2"), Some(true));
    assert_eq!(tiling.wm.committed("s2"), Some([300, 200]));
    let placed = tiling.wm.arrange();
    assert!(placed.iter().any(|p| p.id == "s1" && p.states.maximized));
    assert_eq!(placed.last().map(|p| p.id.as_str()), Some("s2"));
}

/// The program list names the token of the program that it starts.
#[test]
fn a_program_of_the_list_opens_on_the_tag_where_it_was_chosen() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "list-home");
    let told = tiling.run(
        chora_kit::launcher::STARTS_HERE,
        json!({"token": "from-the-list"}),
    );
    assert!(told.is_ok(), "{told:?}");
    tiling.wm.act(&crate::config::Own::ViewTag(3));
    open_with(&core, &mut tiling, "s1", &json!({"token": "from-the-list"}));
    assert_eq!(tiling.wm.shown_windows(), Vec::<String>::new());
    tiling.wm.act(&crate::config::Own::ViewTag(1));
    assert_eq!(tiling.wm.shown_windows(), ["s1"]);
}

/// Super+Alt+2 with no media center: the key is answered by the Looks door,
/// a program of the person, not by the log alone.
#[test]
fn a_give_key_without_its_look_opens_the_looks_door() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "no-look");
    let started = core.record(|method, _| (method == "activation.token").then(String::new));
    let failure = chora_kit::actions::perform::Failure::NotGiven {
        to: "mc".into(),
        why: "no such client".into(),
    };
    chora_kit::actions::perform::Host::failed(&mut tiling, failure).unwrap();
    assert_eq!(started.lock().unwrap().len(), 1);
}

fn phases(model: &Model) -> Vec<Value> {
    let core = model.lock().unwrap();
    (core.emits.iter())
        .filter(|e| e["event"] == "tiling.window")
        .map(|e| json!([e["data"]["surface"], e["data"]["phase"], e["data"]["node"]]))
        .collect()
}

fn props(model: &Model, id: &str) -> chora_scene::Props {
    model.lock().unwrap().scene.node(id).unwrap().props.clone()
}

#[test]
fn a_window_that_opens_and_closes_tells_its_phases() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "wm1-phases");
    open(&core, &mut tiling, "s1");
    assert!(tiling.wm.has("s1"));
    let destroyed = Event::SurfaceDestroyed {
        surface: "s1".into(),
    };
    tiling.handle(destroyed).unwrap();
    assert!(!tiling.wm.has("s1"));
    assert_eq!(
        phases(&core.model()),
        [
            json!(["s1", "opened", "tw-s1"]),
            json!(["s1", "closed", "tw-s1"])
        ]
    );
}

#[test]
fn a_foreign_look_passes_through_on_the_root_and_the_groups() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "wm1-d58");
    open(&core, &mut tiling, "s1");
    for node in [NAME, "tw-s1", "s1"] {
        let asked = Event::NodeRequested {
            node: node.into(),
            client: "effects".into(),
            action: "update".into(),
            args: json!({"opacity": 0.5, "meta": {"kept.1.window": "x", "window": "y", "role": "a"}}),
        };
        tiling.handle(asked).unwrap();
        let props = props(&core.model(), node);
        assert!((props.opacity - 0.5).abs() < 1e-9, "{node}: {props:?}");
        assert_eq!(
            props.meta.get("role").map(String::as_str),
            Some("a"),
            "{node}"
        );
        assert_ne!(
            props.meta.get("kept.1.window").map(String::as_str),
            Some("x"),
            "{node}"
        );
    }
}

#[test]
fn the_meta_of_a_restart_goes_under_the_versioned_key() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "wm1-kept");
    open(&core, &mut tiling, "s1");
    let window = props(&core.model(), "s1").meta;
    assert!(window.contains_key("kept.1.window"), "{window:?}");
    assert!(!window.contains_key("window"), "{window:?}");
    let root = props(&core.model(), NAME).meta;
    assert!(root.contains_key("kept.1.current"), "{root:?}");
    assert!(root.contains_key("kept.1.tags:A"), "{root:?}");
    assert!(!root.contains_key("current"), "{root:?}");
}

/// The meta that the binary of 29e2cd77 wrote: tag 2 of `A` shows,
/// in the layout `fair`; s2 has the focus.
fn today(window: &str, current: &str, tags: &str) -> Vec<Value> {
    let s = |tags: u16, at: usize, rank: usize| {
        json!([{"output": "A", "tags": tags, "floating": false, "fullscreen": false,
            "maximized": [false, false], "minimized": false, "on_top": false,
            "urgent": false, "size": null, "at": null}, at, rank, rank])
        .to_string()
    };
    vec![
        json!({"id": NAME, "kind": "group", "meta": {current: "A",
            tags: r#"[2,1,[["tile",0.5,1,1],["fair",0.5,1,1]]]"#}}),
        json!({"id": "tw-s1", "kind": "group"}),
        json!({"id": "s1", "kind": "surface", "meta": {window: s(2, 1, 0)}}),
        json!({"id": "s2", "kind": "surface", "meta": {window: s(2, 0, 1)}}),
    ]
}

fn restored(nodes: &[Value]) {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "wm1-restore");
    tiling.restore(nodes);
    let ids: Vec<&str> = tiling.wm.windows.iter().map(|w| w.id.as_str()).collect();
    assert_eq!(ids, ["s2", "s1"]);
    assert_eq!(tiling.wm.focused(), Some("s2"));
    assert_eq!(tiling.wm.current_tag_index(), 1);
    let layout = tiling.wm.current().map(|(layout, _)| layout);
    assert_eq!(layout, Some(crate::layout::Layout::Fair));
    assert!(tiling.groups.contains("s1"));
}

#[test]
fn a_restart_restores_from_the_keys_of_today() {
    restored(&today("window", "current", "tags:A"));
}

#[test]
fn a_restart_restores_from_the_versioned_key() {
    restored(&today("kept.1.window", "kept.1.current", "kept.1.tags:A"));
}

/// Tiling ends while the frame of a window that it gave away fades, with
/// its clip hidden. The window came back into that frame, out of sight.
#[test]
fn a_window_that_comes_back_after_a_crash_gets_a_new_frame() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "crash-given");
    let node = |id: &str, kind: &str, visible: bool| json!({"id": id, "kind": kind, "visible": visible, "owner": NAME});
    let model = core.model();
    let made = Command::Create {
        id: "tw-s1".into(),
        kind: NodeKind::Group,
        parent: NAME.into(),
        props: PropsUpdate::default(),
    };
    let clip = Command::Create {
        id: "tc-s1".into(),
        kind: NodeKind::Group,
        parent: "tw-s1".into(),
        props: PropsUpdate {
            visible: Some(false),
            ..PropsUpdate::default()
        },
    };
    tiling.call_apply(vec![made, clip]).unwrap();
    tiling.restore(&[
        node(NAME, "group", true),
        node("tw-s1", "group", true),
        node("tc-s1", "group", false),
    ]);
    open(&core, &mut tiling, "s1");
    assert!(props(&model, "tc-s1").visible);
}

/// Walk of 12-31: tiling crashed while the key list was open. The list
/// stayed over the windows, Escape did not reach it, and the next one was
/// refused, as was each hint after a crash with a hint.
#[test]
fn a_sheet_that_was_open_at_a_crash_goes_at_the_restart() {
    let core = FakeCore::start().selecting();
    let model = core.model();
    let there = |id: &str| model.lock().unwrap().scene.node(id).is_some();
    let sheets = [crate::keys::KEYS, crate::keys::CHIP];
    let show = |tiling: &mut Tiling| {
        tiling.toggle_keys().unwrap();
        tiling
            .show_words("Super+Q does nothing here.", crate::HINT_TIME)
            .unwrap();
    };
    let mut crashed = on_kit_core(&core, "crash-sheet");
    show(&mut crashed);
    assert!(sheets.iter().all(|id| there(id)));
    let mut tiling = on_kit_core_again(&core, "crash-sheet-again");
    assert!(!sheets.iter().any(|id| there(id)));
    show(&mut tiling);
    assert!(sheets.iter().all(|id| there(id)));
}

/// The person wrote in the construct on their first screen when tiling on
/// the second one crashed: tiling came back and gave the keyboard to its own
/// window, and the rest of their words went into it.
#[test]
fn a_restart_leaves_the_keyboard_with_another_look() {
    for theirs in [false, true] {
        let core = FakeCore::start().selecting();
        let mut crashed = on_kit_core(&core, "crash-keys");
        open(&core, &mut crashed, "s1");
        if theirs {
            chora_kit::testing::surface(&core.model(), "letter");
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
            (core.connect("construct").apply(vec![claim, attach, focus])).unwrap();
        }
        let mut tiling = on_kit_core_again(&core, "crash-keys-again");
        tiling.relayout().unwrap();
        let model = core.model();
        let model = model.lock().unwrap();
        let has = model.scene.focused_surface();
        assert_eq!(has, Some(if theirs { "letter" } else { "s1" }));
    }
}

/// The core takes the space between two tiles as a node below both.
#[test]
fn the_seam_lies_below_the_tiles() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "seam-below");
    open(&core, &mut tiling, "s1");
    open(&core, &mut tiling, "s2");
    let model = core.model();
    let children = |id: &str| {
        model
            .lock()
            .unwrap()
            .scene
            .node(id)
            .unwrap()
            .children
            .clone()
    };
    assert_eq!(children(NAME), ["tsg-A", "tw-s1", "tw-s2"]);
    assert_eq!(tiling.order, ["s1", "s2"], "the core refused nothing");
}

/// A player names the second screen for its full screen and goes there. One
/// that the person does not use stays, and takes the keyboard from no other
/// window; an output that is none of tiling changes nothing.
#[test]
fn a_full_screen_goes_to_the_output_that_it_names() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "full-named");
    let output: OutputInfo = serde_json::from_value(json!({"name": "B",
        "size": [800, 600], "position": [800, 0], "scale": 1.0,
        "camera": chora_scene::Transform::default(),
        "work_area": [800, 0, 800, 600], "default_work_area": [800, 0, 800, 600]}))
    .unwrap();
    tiling.handle(Event::OutputChanged { output }).unwrap();
    for id in ["s1", "s2"] {
        open(&core, &mut tiling, id);
    }
    assert_eq!(tiling.wm.focused(), Some("s2"));
    for (id, names, there) in [("s2", "C", "A"), ("s1", "B", "A"), ("s2", "B", "B")] {
        let request = json!({"event": "surface.requested", "surface": id,
            "request": "fullscreen", "output": names});
        tiling
            .handle(serde_json::from_value(request).unwrap())
            .unwrap();
        let (output, _) = tiling.wm.output_of(id).unwrap();
        assert_eq!(output, there, "{id} {names}");
        assert_eq!(tiling.wm.focused(), Some("s2"), "{id} {names}");
    }
}

/// A question of a program that names no window behind it, as the one that
/// asks for a password, filled a whole tile. A window that cannot change
/// its size floats, whether it says so at once or with its first picture;
/// one that shows already stays, and so does one that may grow later.
#[test]
fn a_window_of_a_fixed_size_floats() {
    for (created, picture, floats) in [
        (true, true, true),
        (false, true, true),
        (true, false, true),
        (false, false, false),
    ] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, &format!("fixed-{created}-{picture}"));
        open(&core, &mut tiling, "s1");
        open_with(&core, &mut tiling, "s2", &json!({ "fixed": created }));
        assert_eq!(tiling.wm.floats("s2"), Some(created));
        let mut told = |size: [i32; 2], fixed: bool| {
            let event = json!({"event": "surface.changed", "surface": "s2",
                "app_id": "agent", "title": null, "size": size, "fixed": fixed});
            tiling
                .handle(serde_json::from_value(event).unwrap())
                .unwrap();
            tiling.wm.floats("s2")
        };
        told([0, 0], created);
        assert_eq!(told([420, 180], picture), Some(floats));
        assert_eq!(told([421, 180], false), Some(floats), "it may grow now");
        assert_eq!(told([422, 180], true), Some(floats), "it shows already");
        assert_eq!(tiling.wm.focused(), Some("s2"));
        let placed = tiling.wm.arrange();
        let asked = placed.iter().find(|p| p.id == "s2").unwrap().size;
        assert_eq!(asked.is_none(), floats, "its own size: {asked:?}");
    }
}

/// It is asked for no other size as long as it has room.
#[test]
fn a_large_window_of_a_fixed_size_is_not_asked_for_less() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "fixed-large");
    open(&core, &mut tiling, "s1");
    let area = tiling.wm.free_area("s1");
    open_with(&core, &mut tiling, "s2", &json!({ "fixed": true }));
    let area = area.or(tiling.wm.free_area("s2")).unwrap();
    let event = json!({"event": "surface.changed", "surface": "s2", "app_id": "game",
        "title": null, "size": [300, area[3] * 9 / 10], "fixed": true});
    tiling
        .handle(serde_json::from_value(event).unwrap())
        .unwrap();
    let placed = tiling.wm.arrange();
    assert_eq!(placed.iter().find(|p| p.id == "s2").unwrap().size, None);
}

/// The button of a dialog lay on its main button also when the parent came
/// late on the floating layout or for a window of a fixed size, and when the
/// dialog was as wide as the screen.
#[test]
fn every_dialog_has_its_button_above_it() {
    use crate::{config::Own, layout::Layout};
    for (tag, layout, fixed) in [
        ("above-free", Layout::Floating, false),
        ("above-fixed", Layout::Tile, true),
        ("above-tile", Layout::Tile, false),
    ] {
        let core = FakeCore::start();
        let mut tiling = on_kit_core(&core, tag);
        open(&core, &mut tiling, "s1");
        tiling.wm.set_layout(layout);
        open_with(&core, &mut tiling, "s2", &json!({ "fixed": fixed }));
        let event = json!({"event": "surface.changed", "surface": "s2", "app_id": "portal",
            "title": null, "size": [300, 200], "parent": "s1", "fixed": fixed});
        tiling
            .handle(serde_json::from_value(event).unwrap())
            .unwrap();
        let room = |tiling: &Tiling| {
            let placed = tiling.wm.arrange();
            placed.into_iter().find(|p| p.id == "s2").unwrap().room
        };
        assert!(room(&tiling).is_some(), "{tag}");
        tiling.wm.act(&Own::ToggleMaximizedHorizontal);
        assert!(room(&tiling).is_some(), "{tag}: as wide as the screen");
        tiling.wm.act(&Own::ToggleMaximizedVertical);
        assert!(room(&tiling).is_none(), "{tag}: it fills the screen");
    }
}

/// The cross and the grip reached into a password window, over the end of
/// its text: a window that floats without a parent. They stay on the edge
/// only where there is no room above it.
#[test]
fn a_window_that_floats_by_itself_has_its_button_above_it() {
    let core = FakeCore::start();
    let mut tiling = on_kit_core(&core, "above-alone");
    open_with(&core, &mut tiling, "s1", &json!({ "fixed": true }));
    let event = json!({"event": "surface.changed", "surface": "s1", "app_id": "pinentry",
        "title": null, "size": [300, 200], "fixed": true});
    tiling
        .handle(serde_json::from_value(event).unwrap())
        .unwrap();
    let top = tiling.wm.outputs[0].area[1];
    let room = |tiling: &Tiling| tiling.wm.arrange()[0].room;
    assert!(room(&tiling).is_some(), "above it");
    for (y, above) in [(24, true), (23, false), (0, false)] {
        let to = [40, top + y];
        tiling.wm.place("s1", to, to.map(f64::from));
        assert_eq!(room(&tiling).is_some(), above, "{y} px of room");
    }
    tiling.wm.place("s1", [40, top + 30], [40.0, 40.0]);
    tiling.relayout().unwrap();
    assert!(tiling.sent["s1"].room.is_some());
    let system = &mut tiling.settings.value.common.system;
    system.appearance.text_size = Some(150);
    chora_kit::runtime::Plugin::system_changed(&mut tiling).unwrap();
    let room = tiling.sent["s1"].room;
    assert_eq!(room, None, "the larger button has no room above");
}

/// The screen of a tiling with `--output` goes, as a monitor sleeps, and
/// nobody takes its windows: they come back with the screen, except one that
/// another look waits for.
#[test]
fn the_windows_of_nobody_come_back_with_the_screen() {
    let core = FakeCore::start().selecting();
    let mut tiling = on_kit_core(&core, "screen-back");
    tiling.book = super::book(true);
    tiling.book.set_output("A");
    let all = ["s1", "s2", "s3"];
    for id in all {
        open(&core, &mut tiling, id);
    }
    let output = chora_kit::testing::output("A");
    let gone = Event::OutputRemoved { name: "A".into() };
    tiling.handle(gone).unwrap();
    assert_eq!(all.map(|id| tiling.wm.has(id)), [false; 3]);
    let model = core.model();
    (model.lock().unwrap().scene).reserve("s2", Some("construct"));
    tiling.handle(Event::OutputChanged { output }).unwrap();
    assert_eq!(all.map(|id| tiling.wm.has(id)), [true, false, true]);
    assert_eq!(tiling.wm.arrange().len(), 2);
}
