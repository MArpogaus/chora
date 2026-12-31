//! Tests of the panel on the fake core of the kit, with a window manager
//! that the fake core answers for.

use std::sync::{Arc, Mutex};

use chora_kit::testing::{FakeCore, TempDir, has};
use chora_panel::{
    settings::{Icons as Sizes, Place, Settings as StartSettings, Start},
    talk::Tips,
    taskbar::{Icons as TrayIcons, Settings, Speaker, Task},
};

use super::*;

const MANAGER: &str = "manager";
const START: &str = "xp-start-X";

fn bar(output: &str, x: i32) -> Bar {
    Bar {
        output: output.into(),
        area: [x, 0, 1280, 800],
        is_virtual: false,
        settings: Settings {
            locked: true,
            auto_hide: false,
            on_top: true,
            pager: true,
            clock: true,
            speaker: true,
        },
        pager: true,
        desktop: 0,
        tasks: Vec::new(),
        hidden: false,
        covered: false,
    }
}

fn state() -> State {
    State {
        bars: vec![bar("X", 0)],
        visible: true,
        on_top: true,
        clock: "6:46 AM".into(),
        icons: TrayIcons {
            speaker: Speaker::On(40),
            mic_off: false,
        },
        tips: Tips {
            clock: "Friday".into(),
            speaker: "Volume 40%".into(),
            helper: "No helper".into(),
        },
        start: Start {
            programs: Vec::new(),
            settings: StartSettings {
                icons: Sizes::Large,
                count: 6,
                open_on_hover: true,
                control_panel: chora_panel::settings::Shape::Menu,
                hidden: [].into(),
            },
            terminal: "foot".into(),
            launcher: "fuzzel".into(),
            file_manager: "thunar".into(),
            editor: None,
        },
        menu: None,
        scale: 1.0,
        zoom: 1.0,
        behind: Behind::Nothing,
        injected: false,
    }
}

fn open(output: &str) -> State {
    State {
        menu: Some(Open {
            number: 1,
            output: output.into(),
            held: None,
        }),
        ..state()
    }
}

/// What the panel said to its window manager.
type Said = Arc<Mutex<Vec<Say>>>;

/// A core whose window manager answers `ready` with the state.
fn core() -> (FakeCore, Said) {
    let core = FakeCore::start().selecting();
    let said = Said::default();
    let log = said.clone();
    core.respond(move |method, params| {
        if method != "methods.call" || params["client"] != json!(MANAGER) {
            return None;
        }
        let say: Say = serde_json::from_value(params["params"].clone()).expect("a call of talk");
        let answer = match &say {
            Say::Ready => json!(state()),
            _ => Value::Null,
        };
        log.lock().unwrap().push(say);
        Some(answer)
    });
    (core, said)
}

fn panel(core: &FakeCore, tag: &str) -> Panel {
    let cache = TempDir::new(&format!("chora-panel-{tag}")).keep();
    let theme = Theme::load(
        &chora_draw::testing::xp_theme(),
        &cache,
        &chora_panel::sheets::ALL,
        "sans-serif",
    )
    .expect("the theme loads");
    Panel::on(core.runtime(TOPIC), MANAGER, theme).expect("the panel starts")
}

fn told(panel: &mut Panel, order: &Told) {
    let event = Event::Emitted {
        event: panel.link.event(),
        client: MANAGER.into(),
        data: json!(order),
    };
    block::give(panel, event).expect("the panel hears it");
}

fn show(panel: &mut Panel, state: State) {
    told(panel, &Told::Show(Box::new(state)));
}

fn wire(panel: &mut Panel, event: Value) {
    let event = serde_json::from_value(event).expect("an event of the core");
    block::give(panel, event).expect("the panel hears it");
}

fn enter(panel: &mut Panel, node: &str) {
    let event = json!({"event": "pointer.entered", "node": node, "moved": true});
    wire(panel, event);
}

fn press(panel: &mut Panel, node: &str, button: u32) {
    let at = [10.0, 10.0];
    let event = json!({"event": "pointer.pressed", "node": node, "button": button,
        "position": at, "local": at, "modifiers": []});
    wire(panel, event);
}

fn release(panel: &mut Panel, node: &str, at: [f64; 2]) {
    let event = json!({"event": "pointer.released", "node": node, "button": LEFT_BUTTON,
        "position": at, "local": at});
    wire(panel, event);
}

/// A property of a node of the scene.
fn of<T>(core: &FakeCore, id: &str, read: impl Fn(&chora_scene::Node) -> T) -> T {
    let model = core.model();
    let model = model.lock().unwrap();
    read(model.scene.node(id).expect("the node"))
}

fn shows(core: &FakeCore, id: &str) -> bool {
    of(core, id, |node| node.props.visible)
}

/// The node and the middle of an entry of the start menu.
fn entry(core: &FakeCore, title: &str, panel: &Panel) -> (String, [f64; 2]) {
    let runs = panel.theme.texts();
    let run = (runs.iter())
        .find(|run| run.run.text == title && run.node.starts_with("xp-item-"))
        .unwrap_or_else(|| panic!("no entry {title}"));
    let node = run.node.clone();
    let place = |id: &str| of(core, id, |n| *n.props.transform.matrix());
    let (menu, entry) = (place("xp-menu"), place(&node));
    (
        node,
        [menu[12] + entry[12] + 8.0, menu[13] + entry[13] + 8.0],
    )
}

#[test]
fn it_shows_the_taskbars_that_the_window_manager_says() {
    let (core, said) = core();
    let mut panel = panel(&core, "bars");
    assert_eq!(*said.lock().unwrap(), [Say::Ready]);
    for id in [BARS, FRONT, "xp-bar-X", START, "xp-tray-X"] {
        assert!(has(&core.model(), id), "{id} is missing");
    }
    let mut next = state();
    next.bars = vec![bar("Y", 1280)];
    next.bars[0].tasks.push(Task {
        surface: "s1".into(),
        title: "foot".into(),
        icon: None,
        active: true,
        minimized: false,
        wants: false,
    });
    next.visible = false;
    show(&mut panel, next);
    assert!(has(&core.model(), "xp-task-s1-Y"));
    assert!(!has(&core.model(), "xp-bar-X"));
    assert!(!shows(&core, BARS), "they wait for the desktop");
    told(&mut panel, &Told::Leave);
    assert!(panel.done);
    assert!(!has(&core.model(), BARS), "the nodes go with it");
    assert!(!has(&core.model(), FRONT));
}

/// Without its window manager the panel asks again with each tick, and
/// again when a window manager of that name connects.
#[test]
fn it_asks_again_until_a_window_manager_answers() {
    let core = FakeCore::start().selecting();
    core.refuse_next("methods.call");
    let mut panel = panel(&core, "again");
    assert!(panel.shown.is_none(), "nobody answers");
    core.answer_with(TOPIC, json!(state()));
    panel.tick().unwrap();
    assert!(panel.shown.is_some(), "the tick asks again");
    wire(
        &mut panel,
        json!({"event": "client.connected", "name": MANAGER}),
    );
    assert!(panel.shown.is_none(), "a new window manager");
    assert!(has(&core.model(), START), "the taskbar stays");
    panel.tick().unwrap();
    assert!(panel.shown.is_some());
}

#[test]
fn a_taskbar_that_is_not_on_top_lies_below_the_windows() {
    let (core, _said) = core();
    let mut panel = panel(&core, "layer");
    let order = || of(&core, BARS, |node| node.props.order);
    assert_eq!(order(), Order::Overlay);
    show(
        &mut panel,
        State {
            on_top: false,
            ..state()
        },
    );
    assert_eq!(order(), Order::Normal);
    show(&mut panel, state());
    assert_eq!(order(), Order::Overlay);
}

/// The start menu opens and shuts with the state, and a click on an entry
/// tells the window manager what to start, with the token of the click.
#[test]
fn a_click_on_an_entry_of_the_start_menu_acts() {
    let (core, said) = core();
    core.mint_tokens();
    let mut panel = panel(&core, "act");
    assert!(!shows(&core, "xp-menu"));
    show(&mut panel, open("X"));
    assert!(shows(&core, "xp-menu"));
    let (node, at) = entry(&core, "Run...", &panel);
    enter(&mut panel, &node);
    press(&mut panel, &node, LEFT_BUTTON);
    release(&mut panel, &node, at);
    let last = said.lock().unwrap().last().cloned();
    let Some(Say::Act { action, token, .. }) = last else {
        panic!("nothing acts: {last:?}");
    };
    assert_eq!(action, Action::Run("fuzzel".into()));
    assert!(token.is_some(), "the token of the click");
    assert!(!shows(&core, "xp-menu"), "it shuts before the entry acts");
    show(&mut panel, open("X"));
    assert!(!shows(&core, "xp-menu"), "an old state does not open it");
    show(&mut panel, state());
    let mut next = open("X");
    next.menu.as_mut().unwrap().number = 2;
    show(&mut panel, next);
    assert!(shows(&core, "xp-menu"), "the next one opens");
}

/// A program that was installed while the menu was shut is in it when it
/// opens.
#[test]
fn the_start_menu_looks_for_new_programs_when_it_opens() {
    let (core, _said) = core();
    let mut panel = panel(&core, "installed");
    let now = desktop_entry::installed_at();
    assert_eq!(panel.installed, now);
    panel.installed = vec![None, None];
    show(&mut panel, state());
    assert_ne!(panel.installed, now, "a shut menu waits");
    show(&mut panel, open("X"));
    assert_eq!(panel.installed, now);
}

/// The right button names the entry, which stays lit while its context menu
/// is open.
#[test]
fn the_right_button_asks_for_the_menu_of_an_entry() {
    let (core, said) = core();
    let mut panel = panel(&core, "item");
    show(&mut panel, open("X"));
    let (node, _) = entry(&core, "Terminal", &panel);
    let picture = || of(&core, &node, |n| n.props.image.clone());
    let plain = picture();
    enter(&mut panel, &node);
    let lit = picture();
    assert_ne!(plain, lit);
    press(&mut panel, &node, RIGHT_BUTTON);
    let last = said.lock().unwrap().last().cloned();
    assert!(matches!(last, Some(Say::Item { node: n, .. }) if n == node));
    let mut held = open("X");
    held.menu.as_mut().unwrap().held = Some(node.clone());
    show(&mut panel, held);
    wire(&mut panel, json!({"event": "pointer.left", "node": node}));
    assert_eq!(picture(), lit, "it stays lit");
    show(&mut panel, open("X"));
    assert_eq!(picture(), plain);
}

/// The window manager has the keyboard and tells the keys: the key of the
/// Control Panel opens it with its first row lit, Return acts and Escape
/// shuts first the cascade and then the menu.
#[test]
fn the_keys_work_the_start_menu() {
    let (core, said) = core();
    let mut panel = panel(&core, "keys");
    show(&mut panel, open("X"));
    let shut = || {
        said.lock()
            .unwrap()
            .iter()
            .filter(|s| **s == Say::Shut)
            .count()
    };
    told(&mut panel, &Told::Control);
    assert!(
        panel
            .shown
            .as_ref()
            .is_some_and(|(_, menu)| menu.shows_control())
    );
    told(&mut panel, &Told::Key("Return".into()));
    let last = said.lock().unwrap().last().cloned();
    let act = Say::Act {
        action: Action::Set(control::Setting::DateTime),
        token: None,
        name: None,
    };
    assert_eq!(last, Some(act));
    show(&mut panel, state());
    let mut next = open("X");
    next.menu.as_mut().unwrap().number = 2;
    show(&mut panel, next);
    told(&mut panel, &Told::Control);
    told(&mut panel, &Told::Key("Escape".into()));
    assert_eq!(shut(), 0, "the cascade goes first");
    told(&mut panel, &Told::Key("Escape".into()));
    assert_eq!(shut(), 1);
    told(&mut panel, &Told::Control);
    told(&mut panel, &Told::Control);
    assert_eq!(shut(), 2, "the key shuts what it opened");
}

/// Settings without the Control Panel, and a lower output, make the menu
/// again.
#[test]
fn the_start_menu_follows_the_settings_and_the_output() {
    let (core, _said) = core();
    let mut panel = panel(&core, "fit");
    let mut next = open("X");
    next.start.settings.count = 30;
    show(&mut panel, next.clone());
    let count = |panel: &Panel| panel.shown.as_ref().map(|(_, menu)| menu.count());
    let high = count(&panel);
    next.bars[0].area = [0, 0, 800, 480];
    show(&mut panel, next.clone());
    assert!(count(&panel) < high);
    assert!(shows(&core, "xp-menu"), "it stays open");
    next.start.settings.hidden.insert(Place::ControlPanel);
    show(&mut panel, next);
    told(&mut panel, &Told::Control);
    assert!(
        !panel
            .shown
            .as_ref()
            .is_some_and(|(_, menu)| menu.shows_control())
    );
}

/// The pointer rests on the speaker: its tooltip comes after the delay of
/// the clock of the animations, which a recording steps (the film of
/// 12-24, 84.4 s), and follows the level.
#[test]
fn a_tooltip_comes_after_a_rest_and_follows_its_words() {
    let (core, _said) = core();
    let mut panel = panel(&core, "tip");
    let step = |panel: &mut Panel, ms: f64| {
        panel
            .method(clock::METHOD, json!({ "ms": ms }))
            .expect("a step");
    };
    step(&mut panel, 0.0);
    enter(&mut panel, "xp-speaker-X");
    step(&mut panel, 170.0);
    assert!(!has(&core.model(), "xp-tooltip"), "it waits");
    step(&mut panel, 5000.0);
    let words = || of(&core, "xp-tooltip", |node| node.props.meta["text"].clone());
    assert_eq!(words(), "Volume 40%");
    let mut louder = state();
    louder.tips.speaker = "Volume 45%".into();
    show(&mut panel, louder);
    step(&mut panel, 5100.0);
    assert_eq!(words(), "Volume 45%");
    wire(
        &mut panel,
        json!({"event": "pointer.left", "node": "xp-speaker-X"}),
    );
    assert!(!has(&core.model(), "xp-tooltip"));
    clock::set(None);
}

/// A dialog that asks for an answer takes the presses, and the panel is
/// gray behind it.
#[test]
fn behind_a_dialog_the_panel_is_gray_and_takes_no_press() {
    let (core, said) = core();
    let mut panel = panel(&core, "gray");
    press(&mut panel, "xp-helper-X", LEFT_BUTTON);
    let helped = || {
        let said = said.lock().unwrap();
        said.iter()
            .filter(|s| matches!(s, Say::Helper { .. }))
            .count()
    };
    assert_eq!(helped(), 1);
    let behind = State {
        behind: Behind::Gray,
        ..state()
    };
    show(&mut panel, behind);
    press(&mut panel, "xp-helper-X", LEFT_BUTTON);
    assert_eq!(helped(), 1);
    assert!(panel.moves(), "the fade runs");
    panel.frame().unwrap();
    let effects = |id| of(&core, id, |node| node.props.effects.len());
    assert_eq!((effects(BARS), effects(FRONT)), (1, 1));
    show(&mut panel, state());
    assert_eq!((effects(BARS), effects(FRONT)), (0, 0));
}

/// The power key opens Turn Off while the button is down on an entry: the
/// release behind the dialog does nothing.
#[test]
fn an_entry_behind_a_dialog_does_not_act() {
    let (core, said) = core();
    let mut panel = panel(&core, "behind");
    show(&mut panel, open("X"));
    let (node, at) = entry(&core, "Run...", &panel);
    enter(&mut panel, &node);
    press(&mut panel, &node, LEFT_BUTTON);
    let behind = State {
        behind: Behind::Dialog,
        ..open("X")
    };
    show(&mut panel, behind);
    release(&mut panel, &node, at);
    let said = said.lock().unwrap();
    assert!(!said.iter().any(|s| matches!(s, Say::Act { .. })));
}

/// A taskbar that hides itself slides away and back.
#[test]
fn a_hidden_taskbar_slides_away() {
    let (core, _said) = core();
    let mut panel = panel(&core, "slide");
    let top = || of(&core, "xp-bar-X", |node| node.props.transform.matrix()[13]);
    assert!((top() - 770.0).abs() < 1e-9);
    let mut hidden = state();
    hidden.bars[0].hidden = true;
    show(&mut panel, hidden);
    assert!(panel.moves());
    for _ in 0..10 {
        panel.slid =
            (clock::now().checked_sub(std::time::Duration::from_millis(50))).expect("a time");
        panel.frame().unwrap();
    }
    assert!(!panel.moves());
    assert!((top() - 798.0).abs() < 1e-9, "its strip shows");
}

/// A window on the full screen lies over the taskbar of its output: it
/// shows no pixel and takes no press, and comes back in its place.
#[test]
fn a_covered_taskbar_does_not_show() {
    let (core, _said) = core();
    let mut panel = panel(&core, "covered");
    assert!(shows(&core, "xp-bar-X"));
    let mut covered = state();
    covered.bars[0].covered = true;
    show(&mut panel, covered);
    assert!(!shows(&core, "xp-bar-X"));
    show(&mut panel, state());
    assert!(shows(&core, "xp-bar-X"));
}
