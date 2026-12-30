//! Tests of the desktop on the fake core of the kit, with a window manager
//! that the fake core answers for.

use std::sync::{Arc, Mutex};

use chora_desk::{
    talk::Output,
    wallpaper::{Position, Source, Wallpaper},
};
use chora_kit::testing::{FakeCore, TempDir, has};
use serde_json::json;

use super::*;

const MANAGER: &str = "manager";

fn output(name: &str, x: i32) -> Output {
    Output {
        name: name.into(),
        area: [x, 0, 1280, 800],
    }
}

fn state() -> State {
    State {
        outputs: vec![output("X", 0)],
        icons: Some([0, 0, 1280, 770]),
        scale: 1.0,
        zoom: 1.0,
        wallpaper: Wallpaper {
            picture: Source::Default,
            position: Position::Fill,
            color: wallpaper::DESKTOP_BLUE,
        },
        terminal: "foot".into(),
        focused: true,
        gray: false,
        injected: false,
    }
}

/// What the desktop said to its window manager.
type Said = Arc<Mutex<Vec<Say>>>;

/// A core whose window manager answers `ready` with the state and
/// everything else with `yes`.
fn core_with(yes: bool) -> (FakeCore, Said) {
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
            Say::Press { .. } | Say::Drop { .. } => json!(yes),
            _ => Value::Null,
        };
        log.lock().unwrap().push(say);
        Some(answer)
    });
    (core, said)
}

fn desk(core: &FakeCore, tag: &str) -> Desk {
    let cache = TempDir::new(&format!("chora-desk-{tag}")).keep();
    let theme = Theme::load(&chora_draw::testing::xp_theme(), &cache, &[], "sans-serif")
        .expect("the theme loads");
    Desk::on(core.runtime(TOPIC), MANAGER, theme).expect("the desktop starts")
}

fn told(desk: &mut Desk, order: &Told) {
    block::give(
        desk,
        Event::Emitted {
            event: desk.link.event(),
            client: MANAGER.into(),
            data: json!(order),
        },
    )
    .expect("the desktop hears it");
}

fn show(desk: &mut Desk, state: State) {
    told(desk, &Told::Show(Box::new(state)));
}

fn wire(event: Value) -> Event {
    serde_json::from_value(event).expect("an event of the core")
}

fn press(desk: &mut Desk, node: &str, button: u32, at: [f64; 2]) {
    let event = json!({"event": "pointer.pressed", "node": node, "button": button,
        "position": at, "local": at, "modifiers": []});
    block::give(desk, wire(event)).unwrap();
}

fn moved(desk: &mut Desk, node: &str, at: [f64; 2]) {
    let event = json!({"event": "pointer.moved", "node": node, "position": at, "local": at});
    block::give(desk, wire(event)).unwrap();
}

fn release(desk: &mut Desk, node: &str, at: [f64; 2]) {
    let event = json!({"event": "pointer.released", "node": node, "button": LEFT_BUTTON,
        "position": at, "local": at});
    block::give(desk, wire(event)).unwrap();
}

/// The middle of the first icon.
fn first(desk: &Desk) -> [f64; 2] {
    let [x, y] = desk.icons.places()[0];
    [f64::from(x + 20), f64::from(y + 20)]
}

#[test]
fn it_shows_what_the_window_manager_says_and_tells_how_the_icons_stand() {
    let (core, said) = core_with(true);
    let desk = desk(&core, "ready");
    for id in [DESKTOP, WALLPAPERS, GROUP, "xp-wall-X", "xp-icon-0"] {
        assert!(has(&core.model(), id), "{id} is missing");
    }
    let said = said.lock().unwrap();
    assert_eq!(said[0], Say::Ready);
    assert_eq!(said[1..], [Say::Icons(desk.icons.stand())]);
    assert!(desk.told.strip > 0, "the icons take a strip");
}

/// Without its window manager the desktop asks again with each tick, and
/// again when a window manager of that name connects.
#[test]
fn it_asks_again_until_a_window_manager_answers() {
    let core = FakeCore::start().selecting();
    core.refuse_next("methods.call");
    let mut desk = desk(&core, "again");
    assert!(desk.state.is_none(), "nobody answers");
    core.answer_with(TOPIC, json!(state()));
    desk.tick().unwrap();
    assert!(desk.state.is_some(), "the tick asks again");
    block::give(
        &mut desk,
        Event::ClientConnected {
            name: MANAGER.into(),
        },
    )
    .unwrap();
    assert!(desk.state.is_none(), "a new window manager");
    assert!(has(&core.model(), "xp-wall-X"), "the picture stays");
    desk.tick().unwrap();
    assert!(desk.state.is_some());
}

#[test]
fn the_wallpapers_come_and_go_with_the_outputs() {
    let (core, _said) = core_with(true);
    let mut desk = desk(&core, "outputs");
    let mut next = state();
    next.outputs = vec![output("Y", 1280)];
    show(&mut desk, next);
    assert!(has(&core.model(), "xp-wall-Y"));
    assert!(!has(&core.model(), "xp-wall-X"));
    told(&mut desk, &Told::Leave);
    assert!(desk.done);
    assert!(!has(&core.model(), DESKTOP), "the nodes go with it");
}

/// rcf-8: the icons lie on the work area that the window manager names,
/// that of the face at the front of a hosted cube.
#[test]
fn the_icons_follow_their_work_area() {
    let (core, said) = core_with(true);
    let mut desk = desk(&core, "area");
    let mut next = state();
    next.icons = Some([2000, 0, 1280, 770]);
    show(&mut desk, next);
    assert!(desk.icons.places().iter().all(|p| p[0] >= 2000));
    let last = said.lock().unwrap().last().cloned();
    let Some(Say::Icons(layout)) = last else {
        panic!("the window manager does not know: {last:?}");
    };
    assert_eq!(layout.area, [2000, 0, 1280, 770]);
}

#[test]
fn a_press_on_the_desktop_selects_and_the_release_ends_it() {
    let (core, _said) = core_with(true);
    let mut desk = desk(&core, "select");
    press(&mut desk, "xp-wall-X", LEFT_BUTTON, [600.0, 400.0]);
    moved(&mut desk, "xp-wall-X", [650.0, 450.0]);
    assert!(desk.icons.pressed(), "the selection is drawn");
    release(&mut desk, "xp-wall-X", [650.0, 450.0]);
    assert!(!desk.icons.pressed(), "the release ends the press");
}

/// A press that the window manager refuses, as in the claim of another
/// look, does nothing here; so does an injected one.
#[test]
fn a_press_that_the_window_manager_keeps_does_nothing() {
    let (core, said) = core_with(false);
    let mut desk = desk(&core, "kept");
    let at = first(&desk);
    press(&mut desk, "xp-icon-0", LEFT_BUTTON, at);
    assert!(!desk.icons.pressed());
    desk.rt.pin_accepts_injected(false);
    let before = said.lock().unwrap().len();
    let event = json!({"event": "pointer.pressed", "node": "xp-icon-0", "button": LEFT_BUTTON,
        "position": at, "local": at, "modifiers": [], "injected": true});
    block::give(&mut desk, wire(event)).unwrap();
    assert_eq!(said.lock().unwrap().len(), before, "injected");
}

/// The clock stands: on a busy machine the pictures between the two
/// presses take longer than a double click may.
#[test]
fn a_double_click_opens_the_icon_with_the_token_of_the_press() {
    let (core, said) = core_with(true);
    core.mint_tokens();
    let mut desk = desk(&core, "open");
    let at = first(&desk);
    let key = desk.icons.item("xp-icon-0").expect("an icon").key;
    chora_kit::clock::set(Some(0.0));
    for _ in 0..2 {
        press(&mut desk, "xp-icon-0", LEFT_BUTTON, at);
        release(&mut desk, "xp-icon-0", at);
    }
    let said = said.lock().unwrap();
    let opened: Vec<_> = (said.iter())
        .filter_map(|say| match say {
            Say::Open { icon, token } => Some((icon.clone(), token.is_some())),
            _ => None,
        })
        .collect();
    assert_eq!(opened, [(key, true)]);
}

/// Icons dropped where a window lies go back to their places.
#[test]
fn icons_dropped_on_a_window_go_back() {
    let (core, said) = core_with(true);
    let mut desk = desk(&core, "drop");
    let at = first(&desk);
    let places = desk.icons.places().to_vec();
    let to = [at[0] + 400.0, at[1] + 200.0];
    press(&mut desk, "xp-icon-0", LEFT_BUTTON, at);
    moved(&mut desk, "xp-icon-0", to);
    release(&mut desk, "xp-icon-0", to);
    assert_ne!(desk.icons.places(), places, "a free cell takes the icon");
    assert!(said.lock().unwrap().contains(&Say::Drop { at: to }));

    let (core, _said) = core_with(false);
    let mut desk = self::desk(&core, "drop-window");
    desk.icons
        .press(&mut desk.theme, &mut desk.images, "xp-icon-0", at);
    moved(&mut desk, "xp-icon-0", to);
    release(&mut desk, "xp-icon-0", to);
    assert_eq!(desk.icons.places(), places, "the icon went under a window");
}

#[test]
fn it_turns_gray_with_the_dialog_of_the_window_manager() {
    let (core, _said) = core_with(true);
    let mut desk = desk(&core, "gray");
    let mut gray = state();
    gray.gray = true;
    show(&mut desk, gray);
    assert!(desk.fades(), "the fade runs");
    desk.frame().unwrap();
    let effects = |id: &str| {
        let model = core.model();
        let model = model.lock().unwrap();
        let node = model.scene.node(id).expect("the node");
        node.props.effects.len()
    };
    assert_eq!(effects(DESKTOP), 1);
    show(&mut desk, state());
    assert!(!desk.fades());
    assert_eq!(effects(DESKTOP), 0, "the colors are back");
}

/// The icons show in the text size of the person, and the window manager
/// hears their places in pixels. The wallpaper was drawn for the text size
/// too, and its last column was dark at 125 percent.
#[test]
fn the_icons_take_the_text_size_and_the_wallpaper_does_not() {
    let (core, _) = core_with(true);
    let mut desk = desk(&core, "size");
    let image = |id: &str| {
        let model = core.model();
        let model = model.lock().unwrap();
        model.scene.node(id).unwrap().props.image.clone()
    };
    let before = (image("xp-wall-X"), image("xp-icon-0"));
    let strip = desk.told.strip;
    show(
        &mut desk,
        State {
            scale: 1.25,
            zoom: 1.25,
            ..state()
        },
    );
    assert_eq!(image("xp-wall-X"), before.0, "the wallpaper stays");
    assert_ne!(image("xp-icon-0"), before.1, "the icons are sharp");
    assert_eq!(desk.told.area, [0, 0, 1280, 770]);
    assert!(desk.told.strip > strip, "in pixels: {}", desk.told.strip);
}
