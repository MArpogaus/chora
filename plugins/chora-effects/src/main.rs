//! chora-effects: effects on the windows of the scene, off by default.
//! The first one is the burn: `choractl effect burn --all` burns every
//! window to ashes on a snapshot, over its place.
//!
//! A burn takes a snapshot of each window (a shader node with `snapshot`,
//! which keeps the node texture of its first frame), hides the window
//! through its owner (D58), lets the burn shader play on the snapshot, and
//! at its end removes the snapshot and closes, keeps or leaves hidden the
//! window, as the call says: no window is lost without a word, `state.get`
//! lists the hidden ones, and `restore` shows them again.

#![allow(
    clippy::print_stderr,
    reason = "a plugin logs to stderr, which the session keeps"
)]

mod burn;
mod config;

use std::{
    process::ExitCode,
    time::{Duration, Instant},
};

use chora_kit::{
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
}

/// A burn that plays.
struct Playing {
    nodes: Vec<String>,
    windows: Vec<Window>,
    after: After,
    end: Instant,
}

/// The plugin.
struct Effects {
    rt: Runtime<()>,
    settings: settings::File<Config>,
    shaders: Shaders,
    playing: Vec<Playing>,
    hidden: Vec<Window>,
    burns: u32,
}

impl Plugin for Effects {
    type Action = ();

    fn runtime(&mut self) -> &mut Runtime<()> {
        &mut self.rt
    }

    fn event(&mut self, _event: Event) -> Result<(), ClientError> {
        Ok(())
    }

    fn method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        match method {
            "burn" => self.burn(&runtime::params::<Burn>(params)?),
            "restore" => self.restore(),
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
        }))
    }
}

fn rejected(err: &ClientError) -> RpcError {
    RpcError::new(RpcError::REJECTED, err.to_string())
}

impl Effects {
    fn methods() -> Vec<chora_scene::ipc::ExportMethod> {
        let mut methods = settings::File::<Config>::methods();
        methods.push(runtime::state_method());
        methods.push(runtime::method(
            "burn",
            "Burns windows to ashes on a snapshot. `all` burns every visible window, `windows` names some. `after`: hide (the default; they stay hidden until restore), close, or keep (a dry run: they show again). Refused while the effects are off.",
            json!({
                "all": {"type": "boolean"},
                "windows": {"type": "array", "items": {"type": "string"}},
                "after": {"enum": ["hide", "close", "keep"]},
                "duration_ms": {"type": "integer"},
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
        let query = json!({"selector": "kind:surface", "filter": {"visible": true}});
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
            after: call.after,
            end: Instant::now() + Duration::from_millis(duration_ms) + Duration::from_millis(100),
        });
        Ok(json!({"burned": ids, "after": call.after, "duration_ms": duration_ms}))
    }

    fn restore(&mut self) -> Result<Value, RpcError> {
        let windows = std::mem::take(&mut self.hidden);
        let ids: Vec<String> = windows.iter().map(|w| w.id.clone()).collect();
        if let Err(err) = self.rt.conn.apply(burn::opacity(&windows, false)) {
            self.hidden = windows;
            return Err(rejected(&err));
        }
        Ok(json!({"restored": ids}))
    }

    fn due(&self, now: Instant) -> Duration {
        self.playing
            .iter()
            .map(|p| p.end.saturating_duration_since(now))
            .min()
            .unwrap_or(Duration::from_secs(1))
            .max(Duration::from_millis(1))
    }

    fn step(&mut self, now: Instant) -> Result<(), ClientError> {
        let (done, playing): (Vec<_>, Vec<_>) = std::mem::take(&mut self.playing)
            .into_iter()
            .partition(|p| p.end <= now);
        self.playing = playing;
        for burn in done {
            self.rt.conn.apply(burn::end(&burn.nodes))?;
            match burn.after {
                After::Hide => self.hidden.extend(burn.windows),
                After::Keep => self.rt.conn.apply(burn::opacity(&burn.windows, false))?,
                After::Close => {
                    self.rt.conn.apply(burn::close(&burn.windows))?;
                    self.rt.conn.apply(burn::opacity(&burn.windows, false))?;
                }
            }
        }
        Ok(())
    }
}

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
    };
    let rt = Runtime::start(NAME, Vec::new(), &[], Effects::methods())?;
    let mut effects = Effects {
        rt,
        settings,
        shaders,
        playing: Vec::new(),
        hidden: Vec::new(),
        burns: 0,
    };
    loop {
        let wait = effects.due(Instant::now());
        if let Some(event) = effects.rt.conn.next_event_timeout(wait)? {
            runtime::dispatch(&mut effects, event)?;
        }
        effects.step(Instant::now())?;
    }
}
