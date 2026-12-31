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
