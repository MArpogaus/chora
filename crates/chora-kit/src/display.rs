//! The scale that the person chose for each screen, `display.scales` of
//! the settings of the system ([`crate::system`]). The core forgets it when
//! a monitor goes and when the session ends, so each look gives it to a
//! screen again: to those that are there at its start, with [`start`], and
//! to one that comes later, in [`crate::runtime::dispatch`]. A scale that a
//! program gives a screen after that stays.

use chora_scene::{
    Event, OutputInfo,
    ipc::{ClientError, OutputConfigure},
};

use serde_json::Value;

use crate::{
    runtime::{self, Plugin, Runtime},
    settings::Store,
};

/// The key of the scales in the settings of the system, in percent by the
/// name of the output.
pub const KEY: &str = "display.scales";

/// Gives the screens of a look the scales that the person chose. A look
/// calls it at its start, before it builds its scene.
///
/// # Errors
///
/// The socket fails.
pub fn start<P: Plugin>(look: &mut P) -> Result<(), ClientError> {
    let outputs = look.runtime().outputs()?;
    for output in outputs {
        scale(look, &output);
    }
    Ok(())
}

/// Scales a screen that came, or those with a new choice.
pub(crate) fn follow<P: Plugin>(look: &mut P, event: &Event) -> Result<(), ClientError> {
    match event {
        Event::OutputChanged { output } => {
            if !look.runtime().screens.contains_key(&output.name) {
                scale(look, output);
            }
        }
        Event::OutputRemoved { name } => {
            look.runtime().screens.remove(name);
        }
        Event::Emitted { data, .. } if crate::system::changed(event) && data["key"] == KEY => {
            start(look)?;
        }
        _ => {}
    }
    Ok(())
}

/// Gives a screen the scale that the person chose for it, once for each
/// choice.
fn scale<P: Plugin>(look: &mut P, output: &OutputInfo) {
    let chosen = (look.settings().and_then(Store::system))
        .and_then(|system| system.display.scales.get(&output.name).copied());
    let rt = look.runtime();
    if rt.screens.insert(output.name.clone(), chosen) == Some(chosen) {
        return;
    }
    let Some(percent) = chosen.filter(|p| !is(output.scale, *p)) else {
        return;
    };
    if let Err(err) = set(rt, Some(output.name.clone()), percent) {
        runtime::report(&rt.name, &err);
    }
}

/// Whether the scale of a screen is so many percent.
fn is(scale: f64, percent: u32) -> bool {
    (scale * 100.0 - f64::from(percent)).abs() < 0.5
}

/// Gives a screen, or the first one, a scale in percent.
///
/// # Errors
///
/// The socket fails, or the core refuses the scale.
pub fn set<A>(
    rt: &mut Runtime<A>,
    output: Option<String>,
    percent: u32,
) -> Result<(), ClientError> {
    let params = OutputConfigure {
        output,
        scale: Some(f64::from(percent) / 100.0),
        transform: None,
    };
    rt.conn
        .call::<_, Value>("output.configure", params)
        .map(drop)
}

#[cfg(test)]
mod tests {
    use chora_scene::ipc::RpcError;
    use serde_json::json;

    use super::*;
    use crate::{
        settings::{Common, File, Settings},
        system::System,
        testing::{FakeCore, Log, TempDir, set_system, write_system},
    };

    #[derive(serde::Deserialize, serde::Serialize, schemars::JsonSchema)]
    struct Config(Common<()>);

    impl Settings for Config {
        fn check(&self) -> Result<(), String> {
            Ok(())
        }

        fn system_mut(&mut self) -> Option<&mut System> {
            Some(&mut self.0.system)
        }
    }

    struct Look {
        rt: Runtime<()>,
        settings: File<Config>,
    }

    impl Plugin for Look {
        type Action = ();

        fn runtime(&mut self) -> &mut Runtime<()> {
            &mut self.rt
        }

        fn event(&mut self, _: Event) -> Result<(), ClientError> {
            Ok(())
        }

        fn method(&mut self, method: &str, _: Value) -> Result<Value, RpcError> {
            Err(RpcError::method_not_found(method))
        }

        fn settings(&mut self) -> Option<&mut dyn Store> {
            Some(&mut self.settings)
        }
    }

    fn output(name: &str, scale: f64) -> OutputInfo {
        OutputInfo {
            scale,
            ..crate::testing::output(name)
        }
    }

    fn came(look: &mut Look, name: &str, scale: f64) {
        let output = output(name, scale);
        runtime::dispatch(look, Event::OutputChanged { output }).unwrap();
    }

    /// A look on a core with the screen eDP-1 at 100 %, whose person chose
    /// 150 % for eDP-1 and 125 % for DP-1, and the scales that it sets.
    fn look(dir: &TempDir) -> (Look, Log) {
        let core = FakeCore::start();
        core.outputs(json!([output("eDP-1", 1.0)]));
        let set = core.record(|method, params| {
            let to = || format!("{} {}", params["output"].as_str().unwrap(), params["scale"]);
            (method == "output.configure").then(to)
        });
        let file = dir.join("look.yaml");
        write_system(&file, KEY, json!({"eDP-1": 150, "DP-1": 125}));
        let look = Look {
            rt: core.runtime("look"),
            settings: File::load(file, "bindings: {}").unwrap(),
        };
        (look, set)
    }

    #[test]
    fn a_screen_has_the_chosen_scale_at_the_start_and_when_it_comes_again() {
        let dir = TempDir::new("display-scales");
        let (mut look, set) = look(&dir);
        start(&mut look).unwrap();
        assert_eq!(*set.lock().unwrap(), ["eDP-1 1.5"]);
        came(&mut look, "DP-1", 1.0);
        let gone = Event::OutputRemoved {
            name: "DP-1".into(),
        };
        runtime::dispatch(&mut look, gone).unwrap();
        came(&mut look, "DP-1", 1.0);
        came(&mut look, "DP-2", 1.0);
        assert_eq!(
            *set.lock().unwrap(),
            ["eDP-1 1.5", "DP-1 1.25", "DP-1 1.25"]
        );
    }

    /// `wlr-randr` or kanshi scaled a screen that is there.
    #[test]
    fn a_scale_that_a_program_gave_later_stays() {
        let dir = TempDir::new("display-programs");
        let (mut look, set) = look(&dir);
        start(&mut look).unwrap();
        came(&mut look, "eDP-1", 2.0);
        assert_eq!(set.lock().unwrap().len(), 1);
    }

    #[test]
    fn a_choice_for_one_screen_leaves_the_others_alone() {
        let dir = TempDir::new("display-one");
        let (mut look, set) = look(&dir);
        start(&mut look).unwrap();
        came(&mut look, "DP-1", 1.0);
        set.lock().unwrap().clear();
        set_system(&mut look, &dir.join("look.yaml"), KEY, json!({"DP-1": 200}));
        assert!(set.lock().unwrap().is_empty(), "eDP-1 is as it was");
    }

    #[test]
    fn a_new_choice_reaches_the_screens_of_every_look() {
        let dir = TempDir::new("display-choice");
        let (mut look, set) = look(&dir);
        start(&mut look).unwrap();
        let file = dir.join("look.yaml");
        set_system(&mut look, &file, KEY, json!({"eDP-1": 200}));
        set_system(&mut look, &file, "clock.hours", 12);
        assert_eq!(*set.lock().unwrap(), ["eDP-1 1.5", "eDP-1 2.0"]);
        let kept = crate::system::load_beside(&file).display.scales;
        assert_eq!(kept["DP-1"], 125, "the other screen keeps its choice");
    }
}
