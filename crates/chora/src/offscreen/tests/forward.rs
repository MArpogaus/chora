//! A shader node with `forward` passes the pointer into the virtual
//! output that it reads: the pointer is where the pane says it is.

use super::{Faced, PANE, SIDE, SLOT_1, face_shader, faced};
use crate::{
    input,
    testing::{Client, wayland::PointerEvent},
};

use serde_json::{Value, json};
use smithay::{
    backend::input::{ButtonState, InputTime, KeyState},
    input::keyboard::Keycode,
};

const LEFT: u32 = 272;
const SUPER: u32 = 125;
/// The pane shows the face at twice its size.
const ZOOM: i32 = 2;

/// A face behind a pane of twice its size, which forwards or not.
fn paned(forward: bool) -> Faced {
    let mut faced = faced();
    let side = SIDE * ZOOM;
    let props = json!({"size": [side, side], "shader": face_shader(&faced.dir),
        "uniforms": {"face": {"output": "VIRTUAL-1"}}, "forward": forward,
        "transform": {"translate": [PANE.0, PANE.1]}});
    let create = json!({"id": "pane", "kind": "shader", "parent": "root", "props": props});
    let commands = json!({"commands": [{"create": create}]});
    faced.construct.ok(&mut faced.core, "scene.apply", commands);
    faced.frames(2);
    faced
}

/// Moves the pointer to a point of the face, through the pane.
fn point_at(faced: &mut Faced, x: i32, y: i32) {
    let on_screen = (f64::from(PANE.0 + x * ZOOM), f64::from(PANE.1 + y * ZOOM));
    input::move_pointer(&mut faced.core.state, on_screen.into(), InputTime::now());
}

fn button(faced: &mut Faced, state: ButtonState, injected: bool) {
    let time = InputTime::now();
    input::press_button(&mut faced.core.state, LEFT, state, time, injected);
}

fn click(faced: &mut Faced) {
    button(faced, ButtonState::Pressed, false);
    button(faced, ButtonState::Released, false);
}

fn events_of(client: &mut Client, faced: &mut Faced, name: &str) -> Vec<Value> {
    let events = client.events_now(&mut faced.core).into_iter();
    events
        .map(|e| e["params"].clone())
        .filter(|e| e["event"] == name)
        .collect()
}

fn subscribe(client: &mut Client, faced: &mut Faced, events: &[&str]) {
    let subscribe = json!({"events": events});
    client.ok(&mut faced.core, "events.subscribe", subscribe);
}

#[test]
fn a_click_on_a_scaled_pane_reaches_the_window_at_the_mapped_point() {
    let mut faced = paned(true);
    point_at(&mut faced, 10, 20);
    click(&mut faced);
    faced.wayland.roundtrip(&mut faced.core);
    let events = faced.wayland.take_pointer_events();
    let [enter, press, release, after @ ..] = &events[..] else {
        panic!("an enter, a press and a release: {events:?}");
    };
    let in_place = PointerEvent::Motion { at: (10.0, 20.0) };
    assert!(after.iter().all(|e| *e == in_place), "{after:?}");
    let at_the_face = PointerEvent::Enter {
        surface: wayland_client::Proxy::id(&faced.window.surface),
        at: (10.0, 20.0),
    };
    assert_eq!(*enter, at_the_face);
    assert!(matches!(press, PointerEvent::Button { pressed: true, .. }));
    assert!(matches!(
        release,
        PointerEvent::Button { pressed: false, .. }
    ));
}

#[test]
fn the_pointer_hovers_a_node_on_the_virtual_output() {
    let mut faced = paned(true);
    let mut construct = faced.core.named("construct");
    subscribe(&mut construct, &mut faced, &["pointer.entered"]);
    point_at(&mut faced, 2, 2);
    let entered = events_of(&mut construct, &mut faced, "pointer.entered");
    assert_eq!(entered.len(), 1, "{entered:?}");
    assert_eq!(entered[0]["node"], "corner");
}

#[test]
fn a_grabbed_button_carries_the_virtual_output() {
    let mut faced = paned(true);
    let mut xp = faced.core.named("xp");
    let grab = json!({"binding": "Super+BTN_LEFT"});
    xp.ok(&mut faced.core, "input.grab", grab);
    point_at(&mut faced, 10, 20);
    let code = Keycode::new(SUPER + 8);
    let time = InputTime::now();
    input::key(&mut faced.core.state, code, KeyState::Pressed, time, false);
    button(&mut faced, ButtonState::Pressed, false);
    let pressed = events_of(&mut xp, &mut faced, "input.button");
    let at = [f64::from(SLOT_1) + 10.0, f64::from(SLOT_1) + 20.0];
    assert_eq!(pressed.len(), 1, "{pressed:?}");
    assert_eq!(pressed[0]["output"], "VIRTUAL-1");
    assert_eq!(pressed[0]["local"], json!([10.0, 20.0]));
    assert_eq!(pressed[0]["position"], json!(at));
}

#[test]
fn a_pane_without_forward_gives_the_press_to_its_owner() {
    let mut faced = paned(false);
    let mut construct = faced.core.named("construct");
    subscribe(&mut construct, &mut faced, &["pointer.pressed"]);
    point_at(&mut faced, 10, 20);
    click(&mut faced);
    let pressed = events_of(&mut construct, &mut faced, "pointer.pressed");
    assert_eq!(pressed.len(), 1, "{pressed:?}");
    assert_eq!(pressed[0]["node"], "pane");
    assert_eq!(pressed[0]["local"], json!([20.0, 40.0]));
    faced.wayland.roundtrip(&mut faced.core);
    assert_eq!(faced.wayland.take_pointer_events(), [], "the window");
}

fn spot_output(faced: &Faced) -> String {
    let state = &faced.core.state;
    let spot = state.spot(state.pointer_layout).expect("a spot");
    spot.output.name()
}

#[test]
fn a_locked_session_forwards_nothing() {
    let mut faced = paned(true);
    point_at(&mut faced, 10, 20);
    assert_eq!(spot_output(&faced), "VIRTUAL-1");
    let _lock = faced.wayland.lock(&mut faced.core);
    assert_eq!(spot_output(&faced), "screen");
}

/// The pointer of an injected event and the mark of the injection stay
/// on the screen.
#[test]
fn the_screen_spot_stays_on_the_screen() {
    let mut faced = paned(true);
    point_at(&mut faced, 10, 20);
    let state = &faced.core.state;
    let spot = state.screen_spot(state.pointer_layout).expect("a spot");
    assert_eq!(spot.output.name(), "screen");
}

#[test]
fn a_pane_of_another_client_forwards_nothing() {
    let mut faced = paned(true);
    let remove = json!({"output": "VIRTUAL-1"});
    faced.construct.ok(&mut faced.core, "output.remove", remove);
    let mut other = faced.core.named("xp");
    let add = json!({"spec": "32x32", "virtual": true});
    other.ok(&mut faced.core, "output.add", add);
    point_at(&mut faced, 10, 20);
    assert_eq!(spot_output(&faced), "screen");
}

#[test]
fn a_new_toplevel_under_a_pane_goes_to_the_manager_on_the_virtual_output() {
    let mut faced = paned(true);
    let claims = [
        ("desk", [0, 0, 128, 96]),
        ("xp", [SLOT_1, SLOT_1, SIDE, SIDE]),
    ];
    let _managers: Vec<Client> = claims
        .into_iter()
        .map(|(name, claim)| {
            let mut manager = faced.core.named(name);
            let group = json!({"commands": [{"create": {"id": name, "kind": "group",
                "parent": "root", "props": {"claim": claim}}}]});
            manager.ok(&mut faced.core, "scene.apply", group);
            manager
        })
        .collect();
    point_at(&mut faced, 10, 20);
    faced.wayland.toplevel(&mut faced.core, "probe");
    let scene = &faced.core.state.scene;
    let to = scene.node("s2").and_then(|n| n.to.clone());
    assert_eq!(to.as_deref(), Some("xp"));
}

/// A host shows window managers in panes and has the keyboard itself, as
/// the construct does while the person walks: a new toplevel under one
/// of its panes goes to the manager on that output, and one beside the
/// panes to the host.
#[test]
fn a_host_with_the_keyboard_passes_a_new_toplevel_under_its_pane_to_the_manager() {
    let mut faced = paned(true);
    let look = json!({"commands": [
        {"create": {"id": "look", "kind": "rect", "parent": "root",
            "props": {"size": [1, 1], "claim": [0, 0, 128, 96]}}},
        {"focus_node": {"node": "look"}},
    ]});
    faced.construct.ok(&mut faced.core, "scene.apply", look);
    let mut xp = faced.core.named("xp");
    let claim = json!({"commands": [{"create": {"id": "xp", "kind": "group",
        "parent": "root", "props": {"claim": [SLOT_1, SLOT_1, SIDE, SIDE]}}}]});
    xp.ok(&mut faced.core, "scene.apply", claim);
    let reserved = |faced: &Faced, surface: &str| {
        let scene = &faced.core.state.scene;
        scene.node(surface).and_then(|n| n.to.clone())
    };
    point_at(&mut faced, 10, 20);
    faced.wayland.toplevel(&mut faced.core, "under-the-pane");
    assert_eq!(reserved(&faced, "s2").as_deref(), Some("xp"));
    input::move_pointer(&mut faced.core.state, (4.0, 4.0).into(), InputTime::now());
    faced.wayland.toplevel(&mut faced.core, "beside-the-pane");
    assert_eq!(reserved(&faced, "s3").as_deref(), Some("construct"));
}

/// The host holds a claim over the screen, xp one on the virtual output,
/// and `focus` gives the keyboard to someone, perhaps a client that it
/// connects; then a new toplevel opens with the pointer under the pane
/// of xp. Answers the manager it is for.
fn opened_under_the_pane(focus: impl FnOnce(&mut Faced) -> Option<Client>) -> Option<String> {
    let mut faced = paned(true);
    let look = json!({"commands": [{"create": {"id": "look", "kind": "rect",
        "parent": "root", "props": {"size": [1, 1], "claim": [0, 0, 128, 96]}}}]});
    faced.construct.ok(&mut faced.core, "scene.apply", look);
    let mut xp = faced.core.named("xp");
    let claim = json!({"commands": [{"create": {"id": "xp", "kind": "group",
        "parent": "root", "props": {"claim": [SLOT_1, SLOT_1, SIDE, SIDE]}}}]});
    xp.ok(&mut faced.core, "scene.apply", claim);
    let _focused = focus(&mut faced);
    point_at(&mut faced, 10, 20);
    faced.wayland.toplevel(&mut faced.core, "under-the-pane");
    let scene = &faced.core.state.scene;
    scene.node("s2").and_then(|n| n.to.clone())
}

/// A window of the host has the keyboard, not a node of it: the new
/// toplevel goes to the host, as rule 3 says, and not through the pane.
#[test]
fn a_focused_window_of_the_host_keeps_a_new_toplevel_under_its_pane() {
    let to = opened_under_the_pane(|faced| {
        let focus = json!({"commands": [{"focus": {"surface": "s1"}}]});
        faced.construct.ok(&mut faced.core, "scene.apply", focus);
        None
    });
    assert_eq!(to.as_deref(), Some("construct"));
}

/// A third client has the keyboard while the pointer is over the pane of
/// xp: the new toplevel stays with that client.
#[test]
fn a_third_client_with_the_keyboard_keeps_a_new_toplevel_under_the_pane() {
    let to = opened_under_the_pane(|faced| {
        let mut client = faced.core.named("desk");
        let focus = json!({"commands": [
            {"create": {"id": "desk", "kind": "rect", "parent": "root",
                "props": {"size": [1, 1], "claim": [0, 0, 128, 96]}}},
            {"focus_node": {"node": "desk"}},
        ]});
        client.ok(&mut faced.core, "scene.apply", focus);
        Some(client)
    });
    assert_eq!(to.as_deref(), Some("desk"));
}

#[test]
fn a_node_press_through_a_pane_stamps_an_act_and_an_injected_one_does_not() {
    let mut faced = paned(true);
    point_at(&mut faced, 2, 2);
    button(&mut faced, ButtonState::Pressed, true);
    button(&mut faced, ButtonState::Released, true);
    assert!(faced.core.state.last_act.is_none(), "an injected press");
    click(&mut faced);
    assert!(faced.core.state.last_act.is_some(), "the press of a person");
}

/// A press on a node of the virtual output, dragged off the pane: the
/// moves stay on the virtual output, and the release tells where the
/// pointer is on the screen, for the window manager under it.
#[test]
fn a_node_drag_stays_pinned_and_its_release_reports_the_screen_point() {
    let mut faced = paned(true);
    let mut construct = faced.core.named("construct");
    let wanted = ["pointer.pressed", "pointer.moved", "pointer.released"];
    subscribe(&mut construct, &mut faced, &wanted);
    point_at(&mut faced, 2, 2);
    button(&mut faced, ButtonState::Pressed, false);
    input::move_pointer(&mut faced.core.state, (4.0, 90.0).into(), InputTime::now());
    button(&mut faced, ButtonState::Released, false);
    let events = construct.events_now(&mut faced.core);
    let of = |name: &str| {
        let found = events.iter().find(|e| e["params"]["event"] == name);
        found.unwrap_or_else(|| panic!("{name}: {events:?}"))["params"].clone()
    };
    assert_eq!(of("pointer.pressed")["node"], "corner");
    let off_the_pane = f64::from(PANE.0 - 4) / f64::from(ZOOM);
    let below = f64::from(90 - PANE.1) / f64::from(ZOOM);
    let on_the_face = [f64::from(SLOT_1) - off_the_pane, f64::from(SLOT_1) + below];
    assert_eq!(of("pointer.moved")["position"], json!(on_the_face));
    assert_eq!(of("pointer.released")["position"], json!([4.0, 90.0]));
    assert_eq!(
        of("pointer.released")["local"],
        of("pointer.moved")["local"],
        "the point on the node stays the last one of the drag"
    );
    assert_eq!(spot_output(&faced), "screen", "the press ended");
}

/// A press that starts on the screen stays there while it crosses a pane.
#[test]
fn a_drag_from_the_screen_does_not_enter_a_pane() {
    let mut faced = paned(true);
    input::move_pointer(&mut faced.core.state, (4.0, 4.0).into(), InputTime::now());
    button(&mut faced, ButtonState::Pressed, false);
    point_at(&mut faced, 10, 20);
    assert_eq!(spot_output(&faced), "screen", "while the button is down");
    button(&mut faced, ButtonState::Released, false);
    assert_eq!(spot_output(&faced), "VIRTUAL-1", "after the release");
}

#[test]
fn a_point_far_off_the_pane_stays_in_the_gap_of_the_slot() {
    let mut faced = paned(true);
    let small = json!({"commands": [{"update": {"id": "pane", "props": {"size": [8, 8]}}}]});
    faced.construct.ok(&mut faced.core, "scene.apply", small);
    let on_the_pane = (f64::from(PANE.0 + 2), f64::from(PANE.1 + 2));
    input::move_pointer(&mut faced.core.state, on_the_pane.into(), InputTime::now());
    button(&mut faced, ButtonState::Pressed, false);
    let state = &faced.core.state;
    let side = f64::from(SIDE);
    for (corner, clamped) in [((0.0, 0.0), -side), ((127.0, 95.0), 2.0 * side)] {
        let spot = state.spot(corner.into()).expect("a spot");
        assert_eq!(spot.output.name(), "VIRTUAL-1");
        assert_eq!((spot.local.x, spot.local.y), (clamped, clamped));
    }
}

fn off_the_pane(faced: &mut Faced) {
    input::move_pointer(&mut faced.core.state, (4.0, 4.0).into(), InputTime::now());
}

/// A real press through the pane, which holds the pointer behind it.
fn held(forward: bool) -> Faced {
    let mut faced = paned(forward);
    point_at(&mut faced, 10, 20);
    button(&mut faced, ButtonState::Pressed, false);
    off_the_pane(&mut faced);
    assert_eq!(spot_output(&faced), "VIRTUAL-1", "the press holds");
    faced
}

#[test]
fn an_injected_hold_pins_no_real_click() {
    let mut faced = paned(true);
    point_at(&mut faced, 10, 20);
    button(&mut faced, ButtonState::Pressed, true);
    off_the_pane(&mut faced);
    assert_eq!(
        spot_output(&faced),
        "screen",
        "an injected press holds nothing"
    );
    click(&mut faced);
    assert_eq!(spot_output(&faced), "screen", "after a real click");
}

/// The film of 12-24, 151.3 s: the Notepad on its way from the cube to the
/// cylinder crossed the pane of mc, the recorded drag went on behind that
/// pane, and the window flew out of the space. Where an injected press counts
/// as one of the person, it stays on the screen as theirs does.
#[test]
fn an_injected_drag_that_counts_as_real_does_not_enter_a_pane() {
    let mut faced = paned(true);
    faced.core.state.injected_press_is_real = true;
    off_the_pane(&mut faced);
    button(&mut faced, ButtonState::Pressed, true);
    point_at(&mut faced, 10, 20);
    assert_eq!(spot_output(&faced), "screen", "while the button is down");
    button(&mut faced, ButtonState::Released, true);
    assert_eq!(spot_output(&faced), "VIRTUAL-1", "after the release");
}

#[test]
fn an_injected_release_ends_no_real_drag() {
    let mut faced = held(true);
    button(&mut faced, ButtonState::Released, true);
    assert_eq!(spot_output(&faced), "VIRTUAL-1");
}

#[test]
fn a_button_that_went_down_twice_needs_one_release() {
    let mut faced = held(true);
    button(&mut faced, ButtonState::Pressed, false);
    button(&mut faced, ButtonState::Released, false);
    assert_eq!(spot_output(&faced), "screen");
}

#[test]
fn a_lock_ends_the_press() {
    let mut faced = held(true);
    let _lock = faced.wayland.lock(&mut faced.core);
    assert!(faced.core.state.press_via.is_none());
}

#[test]
fn the_end_of_the_output_ends_the_press() {
    let mut faced = held(true);
    let remove = json!({"output": "VIRTUAL-1"});
    faced.construct.ok(&mut faced.core, "output.remove", remove);
    assert!(faced.core.state.press_via.is_none());
}

#[test]
fn the_end_of_another_output_keeps_the_press() {
    let mut faced = held(true);
    let add = json!({"spec": "8x8", "virtual": true});
    let other = faced.construct.ok(&mut faced.core, "output.add", add);
    let remove = json!({"output": other["name"]});
    faced.construct.ok(&mut faced.core, "output.remove", remove);
    assert_eq!(spot_output(&faced), "VIRTUAL-1");
}

#[test]
fn a_removed_input_device_ends_the_press() {
    let mut faced = held(true);
    faced.core.state.device_removed("event1");
    assert!(faced.core.state.press_via.is_none());
}

#[test]
fn the_reset_ends_the_press() {
    let mut faced = held(true);
    faced.core.state.reset();
    assert!(faced.core.state.press_via.is_none());
}

/// A press whose pane left the scene has no spot: the screen spot would
/// send the drag from the virtual output to the screen, far away.
#[test]
fn a_press_whose_pane_went_has_no_spot() {
    let mut faced = held(true);
    let remove = json!({"commands": [{"remove": {"id": "pane"}}]});
    faced.construct.ok(&mut faced.core, "scene.apply", remove);
    let state = &faced.core.state;
    assert!(state.spot(state.pointer_layout).is_none());
    button(&mut faced, ButtonState::Released, false);
    assert_eq!(spot_output(&faced), "screen", "the release ends it");
}

#[test]
fn a_pane_maps_to_the_logical_size_of_a_scaled_output() {
    let mut core = crate::testing::Core::new();
    core.add_output("screen", (128, 96));
    let mut construct = core.named("construct");
    let add = json!({"spec": "64x64@2", "virtual": true});
    construct.ok(&mut core, "output.add", add);
    let props = json!({"size": [64, 64], "shader": "/face.frag", "forward": true,
        "uniforms": {"face": {"output": "VIRTUAL-1"}},
        "transform": {"translate": [PANE.0, PANE.1]}});
    let create = json!({"id": "pane", "kind": "shader", "parent": "root", "props": props});
    construct.ok(
        &mut core,
        "scene.apply",
        json!({"commands": [{"create": create}]}),
    );
    let on_the_pane = (f64::from(PANE.0 + 20), f64::from(PANE.1 + 40));
    let spot = core.state.spot(on_the_pane.into()).expect("a spot");
    assert_eq!(spot.output.name(), "VIRTUAL-1");
    assert_eq!((spot.local.x, spot.local.y), (10.0, 20.0));
}

#[test]
fn forward_needs_exactly_one_output_uniform() {
    let mut faced = paned(true);
    let shader = face_shader(&faced.dir);
    let mut create = |id: &str, uniforms: Value| {
        let props = json!({"size": [8, 8], "shader": shader, "forward": true,
            "uniforms": uniforms});
        let node = json!({"id": id, "kind": "shader", "parent": "root", "props": props});
        let commands = json!({"commands": [{"create": node}]});
        faced
            .construct
            .fails(&mut faced.core, "scene.apply", commands)
            .1
    };
    let none = create("none", json!({}));
    assert!(none.contains("forward"), "{none}");
    let face = json!({"output": "VIRTUAL-1"});
    let two = create("two", json!({"a": face, "b": face}));
    assert!(two.contains("forward"), "{two}");
    let drop = json!({"commands": [{"update": {"id": "pane", "props": {"uniforms": {}}}}]});
    let (_, kept) = faced.construct.fails(&mut faced.core, "scene.apply", drop);
    assert!(kept.contains("forward"), "{kept}");
}
