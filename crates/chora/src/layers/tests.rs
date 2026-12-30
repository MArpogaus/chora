//! Which output a layer surface that names none gets.

use serde_json::json;
use smithay::{
    backend::input::{ButtonState, InputTime, KeyState},
    desktop::layer_map_for_output,
    input::keyboard::Keycode,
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
}
