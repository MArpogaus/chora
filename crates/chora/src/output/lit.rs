//! Which outputs stay lit when the monitors change: a session without a
//! screen is dead, so one output always stays on.

use smithay::output::Output;

use super::{OutputChanges, OutputConfig};
use crate::state::State;

impl State {
    /// Follows a change of the monitors. The backend calls it after it
    /// added and removed its outputs.
    pub fn settle_outputs(&mut self) {
        self.keep_an_output();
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

    /// Turns an output on as it was.
    fn light(&mut self, output: &Output) {
        let config = OutputConfig::Enabled(OutputChanges::default());
        let config = vec![(output.clone(), config)];
        match self.configure_outputs(config, true) {
            Ok(()) => self.outputs_configured(),
            Err(err) => tracing::warn!(%err, "turning an output on failed"),
        }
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
}
