//! Which output a layer surface that names none gets.

use serde_json::json;
use smithay::{
    backend::input::{ButtonState, InputTime, KeyState},
    desktop::layer_map_for_output,
    input::keyboard::Keycode,
};

use wayland_protocols_wlr::layer_shell::v1::client::{
    zwlr_layer_shell_v1::Layer, zwlr_layer_surface_v1::KeyboardInteractivity,
};

use crate::testing::{Core, wayland::Wayland};

/// The output where a launcher that starts now shows; it ends again.
fn launcher_output(core: &mut Core, wayland: &mut Wayland) -> Option<String> {
    let launcher = wayland.launcher(core);
    let shows = |output: &&_| layer_map_for_output(output).layers().next().is_some();
    let name = core
        .state
        .outputs
        .iter()
        .find(shows)
        .map(smithay::output::Output::name);
    wayland.destroy_layer(core, &launcher);
    name
}

fn click(core: &mut Core, at: (f64, f64)) {
    crate::input::move_pointer(&mut core.state, at.into(), InputTime::now());
    for state in [ButtonState::Pressed, ButtonState::Released] {
        crate::input::press_button(&mut core.state, 272, state, InputTime::now(), false);
    }
}

fn tap(core: &mut Core) {
    for state in [KeyState::Pressed, KeyState::Released] {
        crate::input::key(
            &mut core.state,
            Keycode::new(38),
            state,
            InputTime::now(),
            false,
        );
    }
}

/// A simulated user on two screens: the launcher came up on the laptop
/// while the person typed on the monitor.
#[test]
fn a_launcher_shows_where_the_person_works() {
    let mut core = Core::new();
    let mut wayland = Wayland::connect(&mut core);
    for name in ["laptop", "monitor"] {
        core.add_output(name, (800, 600));
    }
    let window = wayland.toplevel(&mut core, "window");
    wayland.attach(&mut core, &window, (300, 200));
    let mut wm = core.named("wm");
    let far = json!({"translate": [900, 100]});
    let commands = json!([
        {"create": {"id": "far", "kind": "group", "parent": "root", "props": {"transform": far}}},
        {"attach": {"surface": "s1", "parent": "far"}},
        {"focus": {"surface": "s1"}},
    ]);
    wm.ok(&mut core, "scene.apply", json!({ "commands": commands }));

    click(&mut core, (100.0, 500.0));
    core.state.focus(Some("s1"));
    let on = |name: &str| Some(name.to_owned());
    assert_eq!(launcher_output(&mut core, &mut wayland), on("laptop"));
    tap(&mut core);
    assert_eq!(launcher_output(&mut core, &mut wayland), on("monitor"));

    core.state.focus(None);
    tap(&mut core);
    assert_eq!(launcher_output(&mut core, &mut wayland), on("laptop"));
    click(&mut core, (1500.0, 500.0));
    assert_eq!(launcher_output(&mut core, &mut wayland), on("monitor"));
    let listed = wm.ok(&mut core, "output.list", json!(null));
    let used = |o: &serde_json::Value| (o["name"].clone(), o["in_use"].clone());
    let listed: Vec<_> = listed.as_array().unwrap().iter().map(used).collect();
    let expected = [("laptop", false), ("monitor", true)].map(|(n, on)| (json!(n), json!(on)));
    assert_eq!(listed, expected);
}

/// A window covers a panel of the bottom layer, as a full-screen window
/// does, but not the calendar that the person opened from that panel.
#[test]
fn a_popup_of_a_panel_below_the_windows_shows_above_them() {
    let mut core = Core::new();
    let mut wayland = Wayland::connect(&mut core);
    let output = core.add_output("HDMI-1", (800, 600));
    let window = wayland.toplevel(&mut core, "window");
    wayland.attach(&mut core, &window, (800, 600));
    let mut wm = core.named("wm");
    let attach = json!({"commands": [{"attach": {"surface": "s1", "parent": "root"}}]});
    wm.ok(&mut core, "scene.apply", attach);
    let panel = wayland.layer(&mut core, Layer::Bottom, KeyboardInteractivity::None);
    wayland.attach_layer(&mut core, &panel, (100, 30));
    let place = {
        let map = layer_map_for_output(&output);
        let layer = map.layers().next().expect("the panel");
        map.layer_geometry(layer).expect("a place").loc.to_f64()
    };
    let (x, y) = (place.x, place.y);
    let under = |core: &Core, dx: f64, dy: f64| {
        let spot = core.state.spot((x + dx, y + dy).into()).expect("a spot");
        crate::render::surface_under(&core.state, &spot).is_some_and(|under| under.node.is_none())
    };
    assert!(!under(&core, 5.0, 5.0), "the window covers the panel");

    let calendar = wayland.layer_popup(&mut core, &panel, None);
    wayland.attach_popup(&mut core, &calendar, (50, 50));
    let [left, top, ..] = wayland
        .popup_geometry(&calendar)
        .expect("a place")
        .map(f64::from);
    assert!(under(&core, left + 5.0, top + 5.0), "the calendar is above");
    let spot = core.state.spot((x + left + 5.0, y + top + 5.0).into());
    let node = crate::render::node_under(&core.state, &spot.expect("a spot"));
    assert_eq!(node, None, "no press through the calendar");
    assert!(!under(&core, 90.0, 25.0), "beside it the window");
}
