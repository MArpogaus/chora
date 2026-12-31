//! An output that a client turns off and on again.

use serde_json::json;

use crate::{
    output::{OutputChanges, OutputConfig},
    testing::{Core, wayland::Wayland},
};

/// A bar hears of a screen that comes back only by a new global: its
/// surface closed when the screen went.
#[test]
fn an_output_that_turns_off_and_on_is_a_new_one_for_the_clients() {
    let mut core = Core::with_renderer();
    let mut wm = core.named("wm");
    wm.ok(&mut core, "output.add", json!({"spec": "64x48"}));
    wm.ok(&mut core, "output.add", json!({"spec": "64x48"}));
    let mut bar = Wayland::connect(&mut core);
    let before = bar.outputs().to_vec();
    let second = core.state.outputs[1].clone();
    let turn = |core: &mut Core, config| {
        let config = vec![(second.clone(), config)];
        core.state.configure_outputs(config, true).unwrap();
        core.state.outputs_configured();
    };
    turn(&mut core, OutputConfig::Disabled);
    bar.roundtrip(&mut core);
    assert_eq!(bar.outputs(), &before[..1]);
    turn(&mut core, OutputConfig::Enabled(OutputChanges::default()));
    bar.roundtrip(&mut core);
    assert_eq!(bar.outputs().len(), 2);
    assert!(!before.contains(&bar.outputs()[1]), "a new global");
}

/// mpv drops the object of a screen that went without a release, and died
/// when its window entered the screen again by that object.
#[test]
fn a_window_enters_a_screen_that_comes_back_by_its_new_global_only() {
    let mut core = Core::with_renderer();
    let mut wm = core.named("wm");
    wm.ok(&mut core, "output.add", json!({"spec": "64x48"}));
    wm.ok(&mut core, "output.add", json!({"spec": "64x48@2+64+0"}));
    let mut player = Wayland::connect(&mut core);
    let window = player.toplevel(&mut core, "player");
    player.attach(&mut core, &window, (20, 20));
    let place = json!([{"attach": {"surface": "s1", "parent": "root"}},
        {"update": {"id": "s1", "props": {"transform": {"translate": [66, 2]}}}}]);
    wm.ok(&mut core, "scene.apply", json!({"commands": place}));
    let mut turns = |core: &mut Core, config| {
        let second = core.state.output_management.outputs().pop().unwrap();
        let config = vec![(second, config)];
        core.state.configure_outputs(config, true).unwrap();
        core.state.outputs_configured();
        super::render_all(&mut core.state);
        player.roundtrip(core);
        player.roundtrip(core);
        (player.entered(), player.outputs().to_vec())
    };
    let on = || OutputConfig::Enabled(OutputChanges::default());
    let (entered, screens) = turns(&mut core, on());
    assert_eq!(entered, screens[1..], "the window shows on the second");
    let before = core.state.output_info();
    for turn in 0..2 {
        turns(&mut core, OutputConfig::Disabled);
        let (entered, screens) = turns(&mut core, on());
        assert_eq!(entered, screens[1..], "turn {turn}: only the new global");
        assert_eq!(core.state.output_info(), before, "place, scale and mode");
    }
}

/// A look knows a monitor by its serial number, on every connector.
#[test]
fn the_list_of_the_outputs_names_the_monitors() {
    let mut core = Core::with_renderer();
    let mut wm = core.named("wm");
    wm.ok(&mut core, "output.add", json!({"spec": "64x48"}));
    wm.ok(&mut core, "output.add", json!({"spec": "64x48+64+0#desk"}));
    let listed = wm.ok(&mut core, "output.list", json!({}));
    assert_eq!(listed[0]["monitor"], json!(null), "no serial number");
    assert_eq!(listed[1]["monitor"], "chora headless desk");
}
