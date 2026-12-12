//! chora-effects: effects on the windows of the scene, off by default.
//! The first one is the burn: `choractl effect burn --all` burns every
//! window to ashes on a snapshot, over its place.
//!
//! A burn takes a snapshot of each window (a shader node with `snapshot`,
//! which keeps the node texture of its first frame), hides the window
//! through its owner (D58), lets the burn shader play on the snapshot, and
//! at its end removes the snapshot and closes, keeps or leaves hidden the
//! window, as the call says: no window is lost without a word, `state.get`
//! lists the hidden ones, and `restore` shows them again. The animation of
//! the burn is the core's, so a recording steps it frame by frame, and the
//! burn ends when the core says that the animation ended.

mod burn;
mod config;

use std::{
    process::ExitCode,
    time::{Duration, Instant},
};

use chora_kit::{
    clock,
    runtime::{self, Plugin, Runtime},
    settings::{self, Store},
};
use chora_scene::{
    Event,
    ipc::{ClientError, RpcError},
};
use clap::Parser;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::{
    burn::{After, Shaders, Window},
    config::Config,
};

/// The client name of the plugin, the prefix of its methods.
const NAME: &str = "effects";

const BURN_SHADER: &str = include_str!("../shaders/burn.frag");
const FIRE_SHADER: &str = include_str!("../shaders/fire.frag");

/// The effects of the windows of chora.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The settings file. Without it, chora-effects reads
    /// $XDG_CONFIG_HOME/chora/chora-effects.yaml, by default in ~/.config,
    /// if it exists, or the default.
    #[arg(long)]
    config: Option<std::path::PathBuf>,
}

/// The parameters of `burn`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Burn {
    #[serde(default)]
    all: bool,
    #[serde(default)]
    windows: Vec<String>,
    #[serde(default)]
    after: After,
    #[serde(default)]
    duration_ms: Option<u64>,
    /// How long the ash of a burn of panes lies on its place after the fire (dj2-16), as the clock of the core runs it.
    #[serde(default)]
    ash_ms: Option<u64>,
}

/// A burn that plays.
struct Playing {
    nodes: Vec<String>,
    windows: Vec<Window>,
    /// The surfaces that close when the burn ends with `close`, when
    /// they are not the windows of the burn (the panes of a look in 3D).
    surfaces: Vec<String>,
    after: After,
    /// What lets the ash lie after the fire (dj2-16): the animation, until the core ends it; empty for a burn with no ash
    /// and for a burn whose ash lies already.
    ash: Vec<chora_scene::Command>,
    lying: bool,
}

/// The events that the plugin wants: the end of the animation of a burn.
const EVENTS: [&str; 1] = ["animation.done"];

/// How often a burn is looked at for nodes that the scene lost, which
/// never report an end.
const LOOK: Duration = Duration::from_secs(1);

/// The plugin.
struct Effects {
    rt: Runtime<()>,
    settings: settings::File<Config>,
    shaders: Shaders,
    playing: Vec<Playing>,
    hidden: Vec<Window>,
    burns: u32,
    /// The nodes whose animation the core ended.
    done: Vec<String>,
    /// The last look at the nodes that the burns play on.
    looked: Instant,
    /// The panes that the last burn of panes set on fire and its fires.
    fired: Value,
}

impl Plugin for Effects {
    type Action = ();

    fn runtime(&mut self) -> &mut Runtime<()> {
        &mut self.rt
    }

    fn event(&mut self, event: Event) -> Result<(), ClientError> {
        if let Event::AnimationDone {
            node: Some(node), ..
        } = event
            && self.playing.iter().any(|p| p.nodes.contains(&node))
        {
            self.done.push(node);
        }
        Ok(())
    }

    fn method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        match method {
            "burn" => self.burn(&runtime::params::<Burn>(params)?),
            "restore" => self.restore(),
            clock::METHOD => {
                clock::step(params)?;
                self.step().map_err(|e| rejected(&e))?;
                Ok(Value::Null)
            }
            _ => Err(RpcError::new(
                RpcError::METHOD_NOT_FOUND,
                format!("{NAME} has no method {method}"),
            )),
        }
    }

    fn settings(&mut self) -> Option<&mut dyn Store> {
        Some(&mut self.settings)
    }

    fn state(&self) -> Option<Value> {
        let ids = |windows: &[Window]| windows.iter().map(|w| w.id.clone()).collect::<Vec<_>>();
        let burning: Vec<String> = self.playing.iter().flat_map(|p| p.nodes.clone()).collect();
        Some(json!({
            "enabled": self.settings.value.enabled,
            "burning": burning,
            "hidden": ids(&self.hidden),
            "fired": self.fired,
        }))
    }
}

/// The file that keeps the hidden windows across a restart of the plugin:
/// `$XDG_STATE_HOME/chora/effects-hidden.json`.
fn kept_path() -> Option<std::path::PathBuf> {
    chora_scene::paths::state_home().map(|state| state.join("chora/effects-hidden.json"))
}

/// Names the core that the plugin talks to: its socket and the time that
/// the socket was made.
fn session_key() -> String {
    let socket = std::env::var("CHORA_SOCKET").unwrap_or_default();
    let made = std::fs::metadata(&socket)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_secs());
    format!("{socket}:{made}")
}

fn rejected(err: &ClientError) -> RpcError {
    RpcError::new(RpcError::REJECTED, err.to_string())
}

impl Effects {
    fn methods() -> Vec<chora_scene::ipc::ExportMethod> {
        let mut methods = settings::File::<Config>::methods();
        methods.push(runtime::state_method());
        methods.push(clock::method());
        methods.push(runtime::method(
            "burn",
            "Burns windows to ashes on a snapshot. `all` burns every window, `windows` names some. `after`: hide (the default; they stay hidden until restore), close, or keep (a dry run: they show again). Refused while the effects are off.",
            json!({
                "all": {"type": "boolean"},
                "windows": {"type": "array", "items": {"type": "string"}},
                "after": {"enum": ["hide", "close", "keep"]},
                "duration_ms": {"type": "integer"},
                "ash_ms": {"type": "integer"},
            }),
            &[],
        ));
        methods.push(runtime::method(
            "restore",
            "Shows the windows that a burn hid.",
            json!({}),
            &[],
        ));
        methods
    }

    fn burn(&mut self, call: &Burn) -> Result<Value, RpcError> {
        if !self.settings.value.enabled {
            return Err(RpcError::new(
                RpcError::REJECTED,
                "the effects are off: choractl call effects settings.set '{\"enabled\": true}'",
            ));
        }
        if !call.all && call.windows.is_empty() {
            return Err(RpcError::new(
                RpcError::INVALID_PARAMS,
                "name the windows to burn, or pass all",
            ));
        }
        let duration_ms = call.duration_ms.unwrap_or(self.settings.value.duration_ms);
        if call.all
            && let Some(burned) = self.burn_panes(call, duration_ms)?
        {
            return Ok(burned);
        }
        let query = json!({"selector": "kind:surface"});
        let nodes: Vec<Value> = (self.rt.conn)
            .call("scene.query", query)
            .map_err(|e| rejected(&e))?;
        let windows = burn::windows(&nodes, &call.windows);
        self.burns += 1;
        let (commands, nodes) = burn::start(self.burns, &windows, &self.shaders, duration_ms);
        let ids: Vec<String> = windows.iter().map(|w| w.id.clone()).collect();
        if windows.is_empty() {
            return Ok(json!({"burned": ids, "after": call.after, "duration_ms": duration_ms}));
        }
        self.rt.conn.apply(commands).map_err(|e| rejected(&e))?;
        self.rt
            .conn
            .apply(burn::opacity(&windows, true))
            .map_err(|e| rejected(&e))?;
        self.playing.push(Playing {
            nodes,
            windows,
            surfaces: Vec::new(),
            after: call.after,
            ash: Vec::new(),
            lying: false,
        });
        Ok(json!({"burned": ids, "after": call.after, "duration_ms": duration_ms}))
    }

    /// A burn of everything in a look in 3D (dm-3): every pane of it that
    /// shows catches fire in its own plane, and every pane hides through
    /// its owner. `None` when no pane shows on a screen: the windows burn.
    fn burn_panes(&mut self, call: &Burn, duration_ms: u64) -> Result<Option<Value>, RpcError> {
        let nodes: Vec<Value> = (self.rt.conn)
            .call("scene.query", json!({"selector": "*"}))
            .map_err(|e| rejected(&e))?;
        let panes = burn::panes(&nodes);
        let mut surfaces: Vec<String> = panes.iter().flat_map(|p| p.surfaces(&nodes)).collect();
        surfaces.sort();
        surfaces.dedup();
        if !panes.iter().any(|p| p.seen) {
            return Ok(None);
        }
        self.burns += 1;
        let (commands, nodes) =
            burn::start_fire(self.burns, &panes, &self.shaders.fire, duration_ms);
        let windows: Vec<Window> = panes.iter().map(burn::Pane::window).collect();
        let nodes_of_fire = nodes.clone();
        self.rt.conn.apply(commands).map_err(|e| rejected(&e))?;
        let seen: Vec<&str> = (panes.iter().filter(|p| p.seen))
            .map(|p| p.id.as_str())
            .collect();
        self.fired = json!({"panes": seen, "fires": nodes});
        self.rt
            .conn
            .apply(burn::opacity(&windows, true))
            .map_err(|e| rejected(&e))?;
        let ids: Vec<String> = windows.iter().map(|w| w.id.clone()).collect();
        self.playing.push(Playing {
            nodes,
            windows,
            surfaces,
            after: call.after,
            ash: burn::lie(&panes, &nodes_of_fire, call.ash_ms.unwrap_or(0)),
            lying: false,
        });
        Ok(Some(
            json!({"burned": ids, "after": call.after, "duration_ms": duration_ms, "panes": true}),
        ))
    }

    fn keep(&self) {
        let Some(path) = kept_path() else {
            return;
        };
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| {
                std::fs::write(&path, burn::kept(&self.hidden, &session_key()).to_string())
            });
        if let Err(err) = written {
            chora_kit::runtime::report(NAME, &format_args!("{}: {err}", path.display()));
        }
    }

    /// The hidden windows and panes that are still in the scene.
    fn present(&mut self, windows: &[Window]) -> Result<Vec<Window>, ClientError> {
        let query = json!({"selector": "*"});
        let nodes: Vec<Value> = (self.rt.conn).call("scene.query", query)?;
        Ok(windows
            .iter()
            .filter(|w| {
                nodes
                    .iter()
                    .any(|n| n["id"].as_str() == Some(w.id.as_str()))
            })
            .cloned()
            .collect())
    }

    fn restore(&mut self) -> Result<Value, RpcError> {
        let hidden = std::mem::take(&mut self.hidden);
        let windows = match self.present(&hidden) {
            Ok(windows) => windows,
            Err(err) => {
                self.hidden = hidden;
                return Err(rejected(&err));
            }
        };
        let ids: Vec<String> = windows.iter().map(|w| w.id.clone()).collect();
        if let Err(err) = self.rt.conn.apply(burn::opacity(&windows, false)) {
            self.hidden = windows;
            return Err(rejected(&err));
        }
        self.keep();
        Ok(json!({"restored": ids}))
    }

    /// How far each node of a burn had burnt when the burn ended: the
    /// `progress` of its shader, from 0 to 1, as the core has it.
    fn progress_of(&mut self, nodes: &[String]) -> Value {
        let progress = nodes
            .iter()
            .map(|id| {
                let query = json!({"selector": format!("id:{id}")});
                let found: Vec<Value> = (self.rt.conn)
                    .call("scene.query", query)
                    .unwrap_or_default();
                let value = found
                    .first()
                    .and_then(|node| node["uniforms"]["progress"].as_f64());
                json!({"id": id, "progress": value})
            })
            .collect::<Vec<_>>();
        Value::Array(progress)
    }

    /// The nodes of the burns that are no longer in the scene: their
    /// animation ended with them and the core says nothing more of it.
    fn lost(&mut self) -> Vec<String> {
        let query = json!({"selector": "*"});
        let Ok(nodes) = (self.rt.conn).call::<_, Vec<Value>>("scene.query", query) else {
            return Vec::new();
        };
        let ids: Vec<&str> = nodes.iter().filter_map(|n| n["id"].as_str()).collect();
        (self.playing.iter().flat_map(|p| p.nodes.iter()))
            .filter(|id| !ids.contains(&id.as_str()))
            .cloned()
            .collect()
    }

    /// A burn ends when the core says that the animation of each of its
    /// nodes ended, on the clock that the core moves (a recording steps
    /// it), never on the clock of the plugin (dm-18): the clock of a
    /// recording of the plugin and the one of the core part ways at the
    /// end of a recorded stretch.
    fn step(&mut self) -> Result<(), ClientError> {
        if !self.playing.is_empty() && self.looked.elapsed() >= LOOK {
            self.looked = Instant::now();
            let lost = self.lost();
            self.done.extend(lost);
        }
        let ended = |done: &[String], p: &Playing| p.nodes.iter().all(|n| done.contains(n));
        let (finished, playing): (Vec<_>, Vec<_>) = std::mem::take(&mut self.playing)
            .into_iter()
            .partition(|p| ended(&self.done, p));
        self.playing = playing;
        for mut burn in finished {
            self.done.retain(|n| !burn.nodes.contains(n));
            if burn.lying {
                self.rt.conn.apply(burn::end(&burn.nodes))?;
                continue;
            }
            self.fired["ended"] = self.progress_of(&burn.nodes);
            match burn.after {
                After::Hide => {
                    self.hidden.extend(burn.windows.iter().cloned());
                    self.keep();
                }
                After::Keep => self.rt.conn.apply(burn::opacity(&burn.windows, false))?,
                After::Close => {
                    let closing =
                        (!burn.surfaces.is_empty()).then(|| burn::surfaces(&burn.surfaces));
                    self.rt
                        .conn
                        .apply(burn::close(closing.as_deref().unwrap_or(&burn.windows)))?;
                    self.rt.conn.apply(burn::opacity(&burn.windows, false))?;
                }
            }
            if burn.ash.is_empty() {
                self.rt.conn.apply(burn::end(&burn.nodes))?;
            } else {
                self.rt.conn.apply(std::mem::take(&mut burn.ash))?;
                burn.lying = true;
                self.playing.push(burn);
            }
        }
        Ok(())
    }
}

/// How long the loop waits while a recording holds the clock: the clock runs
/// again when no step comes, and the loop must see it.
const HELD_RECHECK: Duration = Duration::from_millis(500);

fn main() -> ExitCode {
    let args = Args::parse();
    runtime::run(NAME, || serve(&args))
}

/// One connection to the core, until it closes.
fn serve(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let path = settings::File::<Config>::path(args.config.clone(), "chora-effects")?;
    let settings = settings::File::<Config>::load(path, config::DEFAULT)?;
    let path = |name, text| chora_kit::runtime_file("effects", name, text);
    let shaders = Shaders {
        burn: path("burn.frag", BURN_SHADER)?
            .to_string_lossy()
            .into_owned(),
        fire: path("fire.frag", FIRE_SHADER)?
            .to_string_lossy()
            .into_owned(),
    };
    let rt = Runtime::start(NAME, Vec::new(), &EVENTS, Effects::methods())?;
    let kept = kept_path().and_then(|p| std::fs::read_to_string(p).ok());
    let mut effects = Effects {
        rt,
        settings,
        shaders,
        playing: Vec::new(),
        hidden: Vec::new(),
        burns: 0,
        done: Vec::new(),
        looked: Instant::now(),
        fired: Value::Null,
    };
    let kept = kept.map_or_else(Vec::new, |text| burn::unkept(&text, &session_key()));
    effects.hidden = effects.present(&kept).unwrap_or(kept);
    loop {
        let wait = if effects.playing.is_empty() {
            Duration::from_secs(1)
        } else {
            LOOK
        };
        let wait = if clock::held() {
            wait.min(HELD_RECHECK)
        } else {
            wait
        };
        if let Some(event) = effects.rt.conn.next_event_timeout(wait)? {
            runtime::dispatch(&mut effects, event)?;
        }
        effects.step()?;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// dm-26 (take, beat 9): the ash of the fire is the last thing of the burn that shows. It must still show 0.25 s
    /// before the end (progress 0.964): the film of a full take read the picture settled 0.7 s early when it faded from
    /// 0.82 on.
    #[test]
    fn the_ash_of_the_fire_shows_until_the_burn_ends() {
        let line = FIRE_SHADER
            .lines()
            .find(|l| l.contains("float late ="))
            .expect("the shader has the late ash");
        let fade = line
            .split("1.0 - smoothstep(")
            .nth(1)
            .expect("the late ash fades out");
        let start: f64 = fade.split(',').next().unwrap().trim().parse().unwrap();
        assert!(
            start >= 0.9,
            "the ash fades from progress {start}: the last {:.1} s of a 7 s burn show nothing",
            (1.0 - start) * 7.0
        );
    }

    /// dm-26 (take, beat 9): the last part of a pane to catch fire (`lights`) is gone 0.16 of the burn later; the
    /// picture read as settled 0.7 s before a 7 s burn ended when that was at 0.88. It is at 0.97 or later.
    #[test]
    fn the_last_of_a_pane_burns_away_at_the_end_of_the_burn() {
        let line = FIRE_SHADER
            .lines()
            .find(|l| l.contains("float lights ="))
            .expect("the shader has the lights");
        let (first, spread) = line.split_once("= ").unwrap().1.split_once(" + ").unwrap();
        let first: f64 = first.parse().unwrap();
        let spread: f64 = spread.split(" *").next().unwrap().parse().unwrap();
        let gone = first + spread + 0.16;
        assert!(
            (0.95..=0.98).contains(&gone),
            "the last of a pane is gone at {gone} of the burn, not between 0.95 and 0.98"
        );
    }

    /// qc8-3: a restore whose look at the scene fails keeps the hidden
    /// windows, so a later restore can still show them.
    #[test]
    fn a_restore_that_cannot_see_the_scene_keeps_the_hidden_windows() {
        let core = chora_kit::testing::FakeCore::start();
        let dir = chora_kit::testing::TempDir::new("chora-effects-restore");
        let settings = settings::File::<Config>::load(dir.join("none.yaml"), config::DEFAULT)
            .expect("the default settings load");
        let window = Window {
            id: "s1".to_owned(),
            output: "HEADLESS-1".to_owned(),
            rect: [0.0, 0.0, 10.0, 10.0],
            opacity: 1.0,
        };
        let mut effects = Effects {
            rt: core.runtime(NAME),
            settings,
            shaders: Shaders {
                burn: String::new(),
                fire: String::new(),
            },
            playing: Vec::new(),
            hidden: vec![window.clone()],
            burns: 0,
            done: Vec::new(),
            looked: Instant::now(),
            fired: Value::Null,
        };
        core.refuse_next("scene.query");
        assert!(
            effects.restore().is_err(),
            "a restore that saw no scene fails"
        );
        assert_eq!(effects.hidden, vec![window], "the hidden window is kept");
    }

    #[test]
    fn a_recording_steps_the_clock_of_the_burn() {
        let names: Vec<String> = Effects::methods()
            .into_iter()
            .map(|m| m.name().to_string())
            .collect();
        assert!(
            names.iter().any(|n| n == chora_kit::clock::METHOD),
            "choractl record steps only the plugins that export {}: {names:?}",
            chora_kit::clock::METHOD
        );
    }
}
