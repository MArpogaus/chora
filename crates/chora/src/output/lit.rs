//! Which outputs stay lit when the monitors or the lid change: a session
//! without a screen is dead, so one output always stays on, and the panel
//! of a laptop goes out under a closed lid while a monitor is on.

use std::collections::BTreeSet;

use smithay::output::Output;

use super::{OutputChanges, OutputConfig, output_area};
use crate::state::State;

/// The connectors of the panel of a laptop.
const PANELS: [&str; 3] = ["eDP-", "LVDS-", "DSI-"];

/// The lid of a laptop.
#[derive(Default)]
pub struct Lid {
    closed: bool,
    /// The panels that went out because the lid closed, by name. They light
    /// again when it opens.
    out: BTreeSet<String>,
}

fn is_panel(output: &Output) -> bool {
    PANELS.iter().any(|p| output.name().starts_with(p))
}

impl State {
    /// The lid closed or opened.
    pub fn lid_moved(&mut self, closed: bool) {
        self.lid.closed = closed;
        self.settle_outputs();
    }

    /// A lid switch appeared, at the start or after a pause. A closed one
    /// says so next, an open one says nothing.
    pub fn lid_found(&mut self) {
        self.lid.closed = false;
    }

    /// Follows a change of the monitors. The backend calls it after it
    /// added and removed its outputs.
    pub fn settle_outputs(&mut self) {
        if !self.lid.closed {
            self.light_panels();
        } else if !self.outputs.iter().all(is_panel) {
            self.put_out_panels();
        }
        self.keep_an_output();
    }

    /// Turns the panels off, for as long as the lid is closed.
    fn put_out_panels(&mut self) {
        let lit = self.outputs.iter().filter(|o| is_panel(o)).cloned();
        for panel in lit.collect::<Vec<_>>() {
            if self.set_output(&panel, OutputConfig::Disabled) {
                self.lid.out.insert(panel.name());
            }
        }
    }

    /// Turns the panels on that went out with the lid.
    fn light_panels(&mut self) {
        let out = std::mem::take(&mut self.lid.out);
        for output in self.output_management.outputs() {
            if out.contains(&output.name()) && !self.outputs.contains(&output) {
                self.light(&output);
            }
        }
    }

    /// Turns an output on when the last one that was on went away and the
    /// others had been turned off.
    fn keep_an_output(&mut self) {
        for output in self.output_management.outputs() {
            if !self.outputs.is_empty() {
                return;
            }
            self.light(&output);
        }
    }

    /// Turns an output on at its old place, or right of the others when they
    /// changed: one of them lies there now, or none touches it any more.
    fn light(&mut self, output: &Output) {
        let area = output_area(output);
        let mut edge = area;
        edge.loc -= (1, 1).into();
        edge.size += (2, 2).into();
        let mut others = self.outputs.iter().map(output_area);
        let fits = others.clone().all(|o| !o.overlaps(area))
            && (self.outputs.is_empty() || others.any(|o| o.overlaps(edge)));
        let changes = OutputChanges {
            position: (!fits).then(|| (self.right_edge(), 0).into()),
            ..OutputChanges::default()
        };
        self.set_output(output, OutputConfig::Enabled(changes));
    }

    /// Configures one output. Returns whether that worked.
    fn set_output(&mut self, output: &Output, config: OutputConfig) -> bool {
        let done = self.configure_outputs(vec![(output.clone(), config)], true);
        match &done {
            Ok(()) => self.outputs_configured(),
            Err(err) => tracing::warn!(%err, "turning an output on or off failed"),
        }
        done.is_ok()
    }
}

#[cfg(test)]
mod tests {
    use smithay::output::Output;

    use super::*;
    use crate::testing::Core;

    fn turn_off(core: &mut Core, output: &Output) {
        let off = vec![(output.clone(), OutputConfig::Disabled)];
        core.state.configure_outputs(off, true).unwrap();
        core.state.outputs_configured();
    }

    fn lit(core: &Core) -> Vec<String> {
        core.state.outputs.iter().map(Output::name).collect()
    }

    /// The panel of the laptop is off at the desk, and the cable of the
    /// monitor goes: the panel is the only screen left.
    #[test]
    fn the_last_monitor_that_goes_turns_the_panel_on_again() {
        let mut core = Core::with_renderer();
        let panel = core.add_output("eDP-1", (64, 48));
        let monitor = core.add_output("DP-1", (64, 48));
        let mut wm = core.named("wm");
        turn_off(&mut core, &panel);
        core.state.remove_output(&monitor);
        core.state.settle_outputs();
        assert_eq!(lit(&core), ["eDP-1"]);
        let told = wm.ok(&mut core, "output.list", serde_json::json!({}));
        assert_eq!(told[0]["name"], "eDP-1");
    }

    #[test]
    fn an_output_that_the_person_turned_off_stays_off_beside_another() {
        let mut core = Core::with_renderer();
        let panel = core.add_output("eDP-1", (64, 48));
        core.add_output("DP-1", (64, 48));
        let third = core.add_output("DP-2", (64, 48));
        turn_off(&mut core, &panel);
        core.state.remove_output(&third);
        core.state.settle_outputs();
        assert_eq!(lit(&core), ["DP-1"]);
    }

    #[test]
    fn a_closed_lid_puts_the_panel_out_beside_a_monitor() {
        let mut core = Core::with_renderer();
        core.add_output("eDP-1", (64, 48));
        core.state.lid_moved(true);
        assert_eq!(lit(&core), ["eDP-1"], "no other screen");
        core.add_output("DP-1", (64, 48));
        core.state.settle_outputs();
        assert_eq!(lit(&core), ["DP-1"]);
        core.state.lid_moved(false);
        assert_eq!(lit(&core), ["DP-1", "eDP-1"]);
    }

    #[test]
    fn the_panel_under_a_closed_lid_is_lit_only_while_no_monitor_is() {
        let mut core = Core::with_renderer();
        core.add_output("eDP-1", (64, 48));
        let monitor = core.add_output("DP-1", (64, 48));
        core.state.lid_moved(true);
        core.state.remove_output(&monitor);
        core.state.settle_outputs();
        assert_eq!(lit(&core), ["eDP-1"]);
        core.add_output("DP-1", (64, 48));
        core.state.settle_outputs();
        assert_eq!(lit(&core), ["DP-1"]);
    }

    /// The monitor that came while the panel was off took its place.
    #[test]
    fn the_panel_comes_back_beside_the_monitor() {
        let mut core = Core::with_renderer();
        core.add_output("eDP-1", (64, 48));
        let monitor = core.add_output("DP-1", (64, 48));
        core.state.lid_moved(true);
        core.state.remove_output(&monitor);
        core.add_output("DP-2", (64, 48));
        core.state.lid_moved(false);
        let areas: Vec<_> = core.state.outputs.iter().map(output_area).collect();
        assert_eq!(lit(&core), ["DP-2", "eDP-1"]);
        assert!(!areas[0].overlaps(areas[1]), "{areas:?}");
    }

    /// The person switches to a text console with the lid closed, and opens
    /// it there: the switch is silent when the session comes back.
    #[test]
    fn a_lid_that_opened_during_a_pause_counts_as_open() {
        let mut core = Core::with_renderer();
        core.add_output("eDP-1", (64, 48));
        core.add_output("DP-1", (64, 48));
        core.state.lid_moved(true);
        core.state.lid_found();
        core.state.settle_outputs();
        assert_eq!(lit(&core), ["DP-1", "eDP-1"]);
    }

    /// The person scales the monitor while the lid is closed.
    #[test]
    fn the_panel_comes_back_without_a_gap() {
        let mut core = Core::with_renderer();
        let monitor = core.add_output("DP-1", (64, 48));
        core.add_output("eDP-1", (64, 48));
        core.state.lid_moved(true);
        let changes = OutputChanges {
            scale: Some(2.0),
            ..OutputChanges::default()
        };
        let config = vec![(monitor, OutputConfig::Enabled(changes))];
        core.state.configure_outputs(config, true).unwrap();
        core.state.lid_moved(false);
        let places = core.state.outputs.iter().map(|o| output_area(o).loc.x);
        assert_eq!(places.collect::<Vec<_>>(), [0, 32]);
    }

    /// The monitors change while the lid is closed: the panel gets other
    /// modes, so another output with its name.
    #[test]
    fn a_new_output_of_the_panel_lights_with_the_lid() {
        let mut core = Core::with_renderer();
        let panel = core.add_output("eDP-1", (64, 48));
        core.add_output("DP-1", (64, 48));
        core.state.lid_moved(true);
        let other = core.output("eDP-1", (32, 24));
        core.state.remove_output(&panel);
        core.state.add_output_off(&other);
        core.state.settle_outputs();
        assert_eq!(lit(&core), ["DP-1"]);
        core.state.lid_moved(false);
        assert_eq!(lit(&core), ["DP-1", "eDP-1"]);
        assert_eq!(core.state.outputs[1].modes(), other.modes());
    }

    #[test]
    fn an_open_lid_leaves_off_what_the_person_turned_off() {
        let mut core = Core::with_renderer();
        let panel = core.add_output("eDP-1", (64, 48));
        core.add_output("DP-1", (64, 48));
        turn_off(&mut core, &panel);
        core.state.lid_moved(true);
        core.state.lid_moved(false);
        assert_eq!(lit(&core), ["DP-1"]);
    }
}
