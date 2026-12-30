//! Command line client for the chora IPC socket.

#![allow(
    clippy::print_stdout,
    clippy::print_stderr,
    reason = "choractl answers on stdout and reports errors on stderr"
)]

#[cfg(test)]
mod docs;
mod events;
mod look;
mod mcp;
mod record;
mod schema;
mod screens;
#[cfg(test)]
mod testing;
mod view;

use std::{
    io::{Read, Write},
    process::ExitCode,
};

use chora_scene::{
    Event,
    ipc::{
        Apply, Asset, AssetPut, AssetRemove, Capability, Capture, Client, ClientError, Edges,
        GrantChange, Hello, Inject, InjectEvent, MethodCall, Picture, Query, Reserve, RpcError,
        SOCKET_ENV, Subscribe, admin_socket,
    },
};

use base64::{Engine, engine::general_purpose::STANDARD};
use clap::{Parser, Subcommand};
use serde_json::Value;

/// Talk to the chora compositor in `CHORA_SOCKET`.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The client name, the owner of the nodes that this call creates and
    /// the holder of grants: `choractl` by default, `agent` for `mcp`.
    #[arg(long, global = true)]
    name: Option<String>,
    #[command(subcommand)]
    command: Cmd,
}

#[derive(Subcommand)]
enum Cmd {
    /// Print the nodes that match a selector, for example `kind:surface`.
    Query {
        /// The selector.
        #[arg(default_value = "*")]
        selector: String,
    },
    /// Wait for a selector: poll `scene.query` every 100 ms, print the
    /// matching nodes as one JSON line and exit 0. With `--gone`, wait
    /// until nothing matches. After the timeout, exit 1.
    Wait {
        /// The selector.
        selector: String,
        /// The seconds to wait; 10 by default.
        #[arg(long, default_value_t = 10)]
        timeout: u64,
        /// Wait until nothing matches the selector.
        #[arg(long)]
        gone: bool,
        /// Count only the nodes that show on some output.
        #[arg(long)]
        visible: bool,
    },
    /// Apply a transaction: a JSON list of commands from a file or stdin.
    Apply {
        /// The file with the commands; stdin if missing or `-`.
        file: Option<String>,
    },
    /// Print events as JSON lines until the core closes the socket.
    Events {
        /// Event names, for example `surface.created`, `voice.state` or
        /// `voice.*`; every core event if none.
        names: Vec<String>,
    },
    /// Print the outputs, or what a script needs to know of the screens.
    Outputs(#[command(flatten)] screens::Screens),
    /// Print what rendering did for each output since it came: frames,
    /// frames with damage and offscreen passes. The counters only grow;
    /// compare two prints, for example to see that a still scene draws
    /// nothing.
    RenderStats,
    /// Reserve space at the edges of an output, in logical pixels: the work
    /// area leaves it out until this command ends. Prints the output, then
    /// waits.
    Reserve(ReserveArgs),
    /// Call a method that a plugin exported, for example
    /// `choractl call tiling set_layout '{"layout": "fair"}'`.
    Call {
        /// The client that exported the method.
        client: String,
        /// The method name.
        method: String,
        /// The parameters as JSON; `null` if missing.
        params: Option<String>,
    },
    /// Effects of the windows, by chora-effects (off by default; turn it
    /// on with `choractl call effects settings.set '{"enabled": true}'`).
    Effect {
        #[command(subcommand)]
        action: EffectCmd,
    },
    /// Print what a plugin shows and holds (`state.get`): windows, focus,
    /// what is open and what still moves, for example `choractl state mc`.
    State {
        /// The client name of the plugin.
        plugin: String,
    },
    /// Change a setting of the system (docs/configuration.md#system-settings),
    /// for example `choractl set appearance.dark true`: check it by the
    /// schema, save it in `chora/settings.yaml` and tell the looks, which
    /// apply it at once. Without a session the file changes alone.
    Set {
        /// The setting, a path of names with dots.
        key: String,
        /// The value as JSON; `null` unsets the setting, and a word that
        /// is no JSON is a string.
        value: String,
        /// Save the setting and emit no event: the caller emits
        /// `setting.changed` itself, for example as a cue of a recording.
        #[arg(long)]
        quiet: bool,
    },
    /// Print the settings of the system, or the one of KEY, as JSON.
    Get {
        /// The setting, a path of names with dots; all without it.
        key: Option<String>,
    },
    /// Hand a window to another window manager (D55): calls `window.give`
    /// of the window manager that owns it, for example `choractl give xp`.
    Give {
        /// The client name of the window manager that gets the window.
        to: String,
        /// The surface id; the focused window without it.
        #[arg(long)]
        surface: Option<String>,
        /// The keyboard stays with the giver when the receiver is on
        /// another output (D119), as for a move from a menu of the giver.
        #[arg(long)]
        stay: bool,
    },
    /// Grant a client name capabilities until the session ends or a
    /// revoke. Goes through the admin socket.
    Grant {
        /// The client name, for example `agent`.
        client: String,
        /// One or more capabilities, for example `screen.capture`.
        #[arg(required = true)]
        capabilities: Vec<Capability>,
    },
    /// Revoke grants of a client name; all of them without a capability.
    /// Goes through the admin socket.
    Revoke {
        /// The client name.
        client: String,
        /// One or more capabilities, for example `screen.capture`.
        capabilities: Vec<Capability>,
    },
    /// Print the grants by client name.
    Grants,
    /// Send synthetic input: a JSON list of events from a file or stdin, for
    /// example `[{"text": {"text": "ls\n"}}]`. Needs a grant of
    /// `input.inject` for the client name.
    Inject {
        /// The file with the events; stdin if missing or `-`.
        file: Option<String>,
        /// Check the events and answer ok or the error, without sending
        /// input.
        #[arg(long)]
        dry_run: bool,
    },
    /// Serve the API as MCP tools over stdio, for an agent.
    Mcp,
    /// End chora, as Ctrl+Alt+Backspace does. Through a client socket it
    /// needs the capability `session.quit`.
    Quit,
    /// Start a program outside the core (D42), with an activation token
    /// of the core in `XDG_ACTIVATION_TOKEN`: in its own transient unit
    /// when a user manager runs, as its own child otherwise. Prints pid,
    /// unit and token as one JSON line. A token in `CHORA_RUN_TOKEN`,
    /// which a plugin minted on its own connection, takes the place of a
    /// new one; the program never sees that variable.
    Run {
        /// The program and its arguments.
        #[arg(required = true, trailing_var_arg = true, allow_hyphen_values = true)]
        argv: Vec<String>,
    },
    /// Set the scale or the transform of an output, as wlr-randr does.
    ConfigureOutput {
        /// The output; the first one if missing.
        #[arg(long)]
        output: Option<String>,
        /// The scale, from 0.1 to 10.
        #[arg(long)]
        scale: Option<f64>,
        /// The transform: normal, 90, 180, 270, flipped, flipped-90,
        /// flipped-180 or flipped-270.
        #[arg(long)]
        transform: Option<String>,
    },
    /// Add a virtual output, as a monitor plugs in, and print it: `WxH`
    /// with an optional `@SCALE` and `+X+Y`. Only for tests on the headless
    /// backend.
    AddOutput {
        /// For example `1920x1080@1.5+1280+0`.
        spec: String,
    },
    /// Remove a virtual output, as a monitor unplugs. Only for tests on the
    /// headless backend.
    RemoveOutput {
        /// The output, for example `HEADLESS-2`.
        #[arg(value_name = "NAME")]
        output: String,
    },
    /// Restart a plugin (D42): `systemctl --user restart` of its unit,
    /// `chora-NAME-SESSION.service` of a view in this session or
    /// `chora-NAME.service` of a flavor. Prints the unit as one JSON line.
    /// Does not call the core.
    Restart {
        /// The plugin name, for example `tiling`.
        #[arg(value_name = "NAME")]
        plugin: String,
    },
    /// Store a file for image nodes, shader nodes and effects in a
    /// directory of the core, or remove it; for a client that shares no
    /// directory with the core.
    Asset {
        #[command(subcommand)]
        action: AssetCmd,
    },
    /// Manage the client sockets, which fix the name of their clients.
    /// Goes through the admin socket.
    Clients {
        #[command(subcommand)]
        action: ClientsCmd,
    },
    /// Take the camera of an output away from its owner, so that the view
    /// goes back to its default. Goes through the admin socket.
    Camera {
        #[command(subcommand)]
        action: CameraCmd,
    },
    /// Load, unload or save a view: plugins and nodes from a YAML file.
    View {
        #[command(subcommand)]
        action: ViewCmd,
    },
    /// Save a picture of an output or of a node as a PNG file, and print
    /// its size, scale and origin. Needs a grant of `screen.capture` for
    /// the client name.
    Capture {
        /// The PNG file; stdout for `-`.
        file: String,
        /// The output; the first one if neither this nor a node is set.
        #[arg(long, conflicts_with = "node")]
        output: Option<String>,
        /// A node, for example a surface or a group, with its descendants.
        #[arg(long)]
        node: Option<String>,
        /// Shrink the picture until its longer side has at most this many
        /// pixels.
        #[arg(long)]
        max_side: Option<u32>,
    },
    /// Record frames of a headless session as PNG files with a stepped
    /// clock: each frame shows the scene one frame time later, whatever
    /// the speed of the renderer. For demo media and tests. Goes through
    /// the admin socket; works only on the headless backend.
    Record(record::Recording),
}

#[derive(Subcommand)]
enum EffectCmd {
    /// Burn windows to ashes on a snapshot. The windows hide during the
    /// burn and stay hidden after it, listed by `choractl state effects`;
    /// `--close` closes them, `--dry-run` shows them again.
    Burn {
        /// Burn every visible window of the current look.
        #[arg(long)]
        all: bool,
        /// A window to burn, by its node id; repeatable.
        #[arg(long = "window")]
        windows: Vec<String>,
        /// Ask the windows to close after the burn.
        #[arg(long, conflicts_with = "dry_run")]
        close: bool,
        /// Keep the windows: they show again after the burn.
        #[arg(long)]
        dry_run: bool,
        /// How long the burn lasts, in milliseconds.
        #[arg(long)]
        duration: Option<u64>,
    },
    /// Show the windows that a burn hid.
    Restore,
}

/// Calls the method of chora-effects that an effect command names.
fn effect(client: &mut Client, action: &EffectCmd) -> Result<(), String> {
    let (method, params) = effect_call(action);
    call(
        client,
        "effects".to_owned(),
        method.to_owned(),
        Some(&params.to_string()),
    )
}

/// The method and the parameters of `choractl effect`.
fn effect_call(action: &EffectCmd) -> (&'static str, Value) {
    match action {
        EffectCmd::Burn {
            all,
            windows,
            close,
            dry_run,
            duration,
        } => {
            let after = match (close, dry_run) {
                (true, _) => "close",
                (_, true) => "keep",
                _ => "hide",
            };
            let mut params = serde_json::json!({"all": all, "windows": windows, "after": after});
            if let Some(ms) = duration {
                params["duration_ms"] = (*ms).into();
            }
            ("burn", params)
        }
        EffectCmd::Restore => ("restore", Value::Null),
    }
}

#[derive(Subcommand)]
enum ViewCmd {
    /// Start the plugins of a view that do not run, configure them and
    /// apply its nodes, which replace the nodes of an earlier load.
    Load {
        /// A view name, for `~/.config/chora/views/NAME.yaml` or
        /// `/usr/share/chora/views/NAME.yaml`, or the path of a YAML file.
        #[arg(value_name = "NAME")]
        view: String,
    },
    /// Remove the nodes of a view.
    Unload {
        /// The name of the view.
        #[arg(value_name = "NAME")]
        view: String,
    },
    /// Write the nodes of a view as they are now, with the plugins of its
    /// file.
    Save {
        /// The name of the view.
        #[arg(value_name = "NAME")]
        view: String,
        /// The file; `~/.config/chora/views/NAME.yaml` if missing.
        #[arg(long)]
        file: Option<String>,
    },
}

/// The arguments of `choractl reserve`.
#[derive(clap::Args)]
struct ReserveArgs {
    /// The output; the first one if missing.
    #[arg(long)]
    output: Option<String>,
    /// The space at the top.
    #[arg(long, default_value_t = 0)]
    top: u32,
    /// The space at the right.
    #[arg(long, default_value_t = 0)]
    right: u32,
    /// The space at the bottom.
    #[arg(long, default_value_t = 0)]
    bottom: u32,
    /// The space at the left.
    #[arg(long, default_value_t = 0)]
    left: u32,
}

#[derive(Subcommand)]
enum CameraCmd {
    /// End the ownership; the next `camera` command of any client wins.
    Release {
        /// The output, for example `HDMI-A-1`.
        output: String,
    },
}

#[derive(Subcommand)]
enum ClientsCmd {
    /// Open the client socket without capabilities, `clients/NAME/ipc.sock`
    /// next to `CHORA_SOCKET`, and print its path; `clients up` gives a
    /// name its capabilities.
    Create {
        /// The client name, for example `agent`.
        client: String,
    },
    /// Create the sockets of all names in a YAML file with their
    /// capabilities: `clients.create` with the list of the file. Changed
    /// capabilities recreate the socket.
    Up {
        /// The file, `~/.config/chora/clients.yaml` by default, `-` for
        /// stdin.
        file: Option<String>,
    },
}

#[derive(Subcommand)]
enum AssetCmd {
    /// Store a file under a name and print its path. A second put of the
    /// name replaces the file.
    Put {
        /// The name, for example `glow.frag`.
        #[arg(value_name = "NAME")]
        asset: String,
        /// The file; stdin for `-`.
        file: String,
    },
    /// Remove a file of an earlier put.
    Remove {
        /// The name.
        #[arg(value_name = "NAME")]
        asset: String,
    },
}

fn main() -> ExitCode {
    match run(Args::parse()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("choractl: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Prints the warnings of an applied transaction on stderr; they do not
/// change the exit code.
fn print_warnings(answer: &Value) {
    for w in answer["warnings"].as_array().into_iter().flatten() {
        let field = |key: &str| w[key].as_str().unwrap_or_default().to_owned();
        eprintln!(
            "choractl: warning {} on {}: {}",
            field("code"),
            field("node"),
            field("message")
        );
    }
}

fn run(args: Args) -> Result<(), String> {
    match &args.command {
        Cmd::View { action } => return view_command(action),
        Cmd::Mcp => return mcp::serve(args.name.unwrap_or_else(|| "agent".into())),
        Cmd::Restart { plugin } => return restart_program(plugin),
        Cmd::Get { key } => {
            print(&chora_kit::system::get(key.as_deref())?);
            return Ok(());
        }
        Cmd::Set { key, value, quiet } => return set_setting(args.name, key, value, *quiet),
        _ => {}
    }
    let (commands, input) = match &args.command {
        Cmd::Apply { file } => (read_json(file.as_deref())?, Vec::new()),
        Cmd::Inject { file, .. } => (Vec::new(), read_json(file.as_deref())?),
        _ => (Vec::new(), Vec::new()),
    };
    let mut client = connect(&args.command, &hello(args.name))?;
    let result = match args.command {
        Cmd::Query { selector } => show(&mut client, "scene.query", Query::new(selector)),
        command @ Cmd::Wait { .. } => return wait(&mut client, &command),
        Cmd::Apply { .. } => client
            .call::<_, Value>("scene.apply", Apply { commands })
            .map(|answer| print_warnings(&answer)),
        Cmd::Events { names } => events(&mut client, names),
        Cmd::Outputs(which) => screens::print(&mut client, which),
        Cmd::RenderStats => show(&mut client, "render.stats", Value::Null),
        Cmd::Quit => client
            .call::<_, Value>("session.quit", Value::Null)
            .map(drop),
        command @ (Cmd::Run { .. }
        | Cmd::ConfigureOutput { .. }
        | Cmd::AddOutput { .. }
        | Cmd::RemoveOutput { .. }
        | Cmd::Reserve(_)
        | Cmd::Grant { .. }
        | Cmd::Revoke { .. }
        | Cmd::Grants
        | Cmd::Camera { .. }) => session(&mut client, command),
        Cmd::Clients { action } => return clients_command(&mut client, action),
        Cmd::Call {
            client: callee,
            method,
            params,
        } => return call(&mut client, callee, method, params.as_deref()),
        Cmd::Effect { action } => return effect(&mut client, &action),
        Cmd::State { plugin } => {
            return call(&mut client, plugin, "state.get".to_owned(), None);
        }
        Cmd::Give { to, surface, stay } => {
            return give(&mut client, &to, surface.as_deref(), stay);
        }
        Cmd::Asset { action } => return asset(&mut client, action),
        Cmd::View { .. } | Cmd::Mcp | Cmd::Restart { .. } | Cmd::Get { .. } | Cmd::Set { .. } => {
            unreachable!("handled before the connection")
        }
        Cmd::Inject { dry_run, .. } => inject(&mut client, input, dry_run),
        command @ (Cmd::Capture { .. } | Cmd::Record(_)) => return media(&mut client, command),
    };
    result.map_err(|e| e.to_string())
}

/// The commands that save pictures: a capture and a recording.
fn media(client: &mut Client, command: Cmd) -> Result<(), String> {
    match command {
        Cmd::Capture {
            file,
            output,
            node,
            max_side,
        } => {
            let capture = Capture {
                output,
                node,
                max_side,
            };
            capture_to(client, &capture, &file)
        }
        Cmd::Record(recording) => record::record(client, &recording),
        _ => unreachable!("only a capture and a recording save pictures"),
    }
}

/// The `hello` of every `choractl` call: the name of `--name`, with
/// `keep_nodes`.
fn hello(name: Option<String>) -> Hello {
    Hello {
        name: name.unwrap_or_else(|| "choractl".into()),
        keep_nodes: true,
        ..Hello::default()
    }
}

/// `choractl set`: the door of the settings of the system saves the
/// change, then tells the looks of the session, if there is one.
fn set_setting(name: Option<String>, key: &str, value: &str, quiet: bool) -> Result<(), String> {
    let value = serde_json::from_str(value).unwrap_or_else(|_| Value::from(value));
    let value = chora_kit::system::set(key, value)?;
    print(&value);
    if quiet {
        return Ok(());
    }
    let told = Client::from_env(&hello(name))
        .map_err(|e| e.to_string())
        .and_then(|mut client| {
            let emit = chora_kit::system::changed_event(key, &value);
            (client.call::<_, Value>("events.emit", emit)).map_err(|e| e.to_string())
        });
    if let Err(err) = told {
        eprintln!("choractl: saved; the looks of a session read it at their start: {err}");
    }
    Ok(())
}

/// Connects to the core: grants and client sockets through the admin
/// socket (D40), the rest through `CHORA_SOCKET`.
///
/// A symlink to the socket names the directory of the core only once
/// resolved.
fn connect(command: &Cmd, hello: &Hello) -> Result<Client, String> {
    let admin = matches!(
        command,
        Cmd::Grant { .. }
            | Cmd::Revoke { .. }
            | Cmd::Clients { .. }
            | Cmd::Camera { .. }
            | Cmd::Record(_)
    );
    if !admin {
        return Client::from_env(hello).map_err(|e| e.to_string());
    }
    let main = std::env::var_os(SOCKET_ENV).ok_or("CHORA_SOCKET is not set")?;
    let main = std::fs::canonicalize(&main).unwrap_or_else(|_| main.into());
    let path = admin_socket(&main);
    Client::connect(&path, hello).map_err(|e| format!("{}: {e}", path.display()))
}

/// Runs `input.inject`. A dry run checks the events and sends nothing.
fn inject(client: &mut Client, events: Vec<InjectEvent>, dry_run: bool) -> Result<(), ClientError> {
    client
        .call::<_, Value>("input.inject", Inject { events, dry_run })
        .map(drop)
}

/// The commands for grants, programs and outputs.
fn session(client: &mut Client, command: Cmd) -> Result<(), ClientError> {
    match command {
        Cmd::Reserve(args) => reserve(client, args),
        Cmd::Grant {
            client: name,
            capabilities,
        } => grants(client, "grants.set", name, capabilities),
        Cmd::Revoke {
            client: name,
            capabilities,
        } => grants(client, "grants.revoke", name, capabilities),
        Cmd::Grants => show(client, "grants.list", Value::Null),
        Cmd::Camera {
            action: CameraCmd::Release { output },
        } => show(
            client,
            "camera.release",
            serde_json::json!({"output": output}),
        ),
        Cmd::Run { argv } => {
            let token = caller_token(|key| std::env::var(key).ok());
            run_program(client, &argv, (None, token.as_deref()))
                .map(|line| print_line(std::io::stdout(), &line))
        }
        Cmd::ConfigureOutput {
            output,
            scale,
            transform,
        } => {
            let params =
                serde_json::json!({"output": output, "scale": scale, "transform": transform});
            show(client, "output.configure", params)
        }
        Cmd::AddOutput { spec } => show(client, "output.add", serde_json::json!({"spec": spec})),
        Cmd::RemoveOutput { output } => client
            .call::<_, Value>("output.remove", serde_json::json!({"output": output}))
            .map(drop),
        _ => unreachable!("only commands for grants, programs and outputs come here"),
    }
}

/// `choractl clients ...`, which all go through the admin socket.
fn clients_command(client: &mut Client, action: ClientsCmd) -> Result<(), String> {
    match action {
        ClientsCmd::Create { client: name } => client_create(client, &name),
        ClientsCmd::Up { file } => clients_up(client, file.as_deref()).map_err(|e| e.to_string()),
    }
}

/// Opens the client socket of a name and prints its path. A name that has a
/// socket already gets that socket on stderr.
fn client_create(client: &mut Client, name: &str) -> Result<(), String> {
    let answer = client.call::<_, Value>("clients.create", serde_json::json!({"name": name}));
    match answer {
        Ok(path) => {
            print(&path);
            Ok(())
        }
        Err(ClientError::Rpc(err)) => {
            Err(taken_socket(name, &err).unwrap_or_else(|| err.to_string()))
        }
        Err(err) => Err(err.to_string()),
    }
}

/// The message for a name whose client socket exists already, from the
/// `path` in the error data of the core. `None` for every other error.
fn taken_socket(name: &str, err: &RpcError) -> Option<String> {
    let data = err.data.as_ref()?;
    if data.get("reason").and_then(Value::as_str) != Some("socket_exists") {
        return None;
    }
    let path = data.get("path").and_then(Value::as_str)?;
    Some(format!("{name} has a client socket already: {path}"))
}

/// `choractl run` (D42): asks the core for an activation token, starts
/// the program with it in the environment, and answers pid, unit and
/// token as one JSON value; the token lets a test follow the trip to the
/// window. With `plugin`, the unit is the one of `view_unit` and
/// restarts the program when it fails, as the unit of a flavor does.
/// With `given`, the program gets that token instead of a new one.
///
/// A plugin that starts, or waits for its restart, has its unit already.
///
/// The unit started; a short program ended and was collected
/// before its pid was read.
pub(crate) fn run_program(
    client: &mut Client,
    argv: &[String],
    (plugin, given): (Option<&str>, Option<&str>),
) -> Result<Value, ClientError> {
    if argv.is_empty() {
        return Err(ClientError::Io(std::io::Error::other("no program")));
    }
    let unit = plugin.map_or_else(
        || {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default();
            format!(
                "chora-run-{}-{}.service",
                std::process::id(),
                now.as_nanos()
            )
        },
        view_unit,
    );
    if plugin.is_some() && matches!(unit_state(&unit).as_str(), "active" | "activating") {
        return Ok(serde_json::json!({ "pid": null, "unit": unit, "token": null }));
    }
    let answer: Value = match given {
        Some(token) => serde_json::json!({ "token": token }),
        None => client.call("activation.token", Value::Null)?,
    };
    let Some(token) = answer["token"].as_str().map(str::to_owned) else {
        return Err(ClientError::Io(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "the core answered no activation token",
        )));
    };
    let (pid, unit) = match systemd_unit(argv, &token, &unit, plugin.is_some()) {
        RunStart::Unit(pid) => (Some(pid), Some(unit)),
        RunStart::NoManager => (
            Some(start_child(argv, &token).map_err(|e| {
                ClientError::Io(std::io::Error::new(e.kind(), format!("{}: {e}", argv[0])))
            })?),
            None,
        ),
        RunStart::Unknown => (None, Some(unit)),
        RunStart::Refused(error) => {
            return Err(ClientError::Io(std::io::Error::other(format!(
                "systemd-run refused the unit {unit}: {error}"
            ))));
        }
    };
    Ok(serde_json::json!({ "pid": pid, "unit": unit, "token": token }))
}

/// The outcome of one start attempt through `systemd-run`.
#[derive(Debug, PartialEq, Eq)]
enum RunStart {
    /// No user manager answers: `run` starts the program as its child.
    NoManager,
    /// `systemd-run` failed with this error, for example because the
    /// program is missing, the unit exists already or the systemd is older
    /// than 254. `run` fails too and never starts the program a second time.
    Refused(String),
    /// The unit runs the program under this pid.
    Unit(u32),
    /// The unit started, but its `MainPID` stayed unknown, for example
    /// of a program that ended at once: `run` prints `pid` null and never
    /// starts the program a second time.
    Unknown,
}

/// The pid of a unit that started: a `MainPID` that is empty, `0` or no
/// number is `Unknown`, never pid 0 as success.
fn classify_start(main_pid: &str) -> RunStart {
    match main_pid.trim().parse::<u32>() {
        Ok(pid) if pid > 0 => RunStart::Unit(pid),
        _ => RunStart::Unknown,
    }
}

/// How starting the program in the transient unit `unit` went.
/// `systemd-run` without `--scope` returns once the start job of the
/// unit is done, so the answer comes while the program runs; the pid is
/// the program's own (`MainPID`), waited for up to 2 s. The unit lives
/// until the last process in it ends, so a launcher may exit before the
/// app it started. The arguments reach the program literally. Output
/// goes to the journal, never into the line on stdout.
///
/// The MCP protocol of `choractl mcp` runs on stdin and stdout. The
/// error goes into the answer, so that an MCP client reads it too.
///
/// A unit fills in `MainPID` a moment after the start job. Wait for
/// it, then report what is known: a pid, or the error of the unknown
/// pid. A unit that ended and was collected before the first query
/// counts as unknown too; the program ran, but `run` cannot say so.
fn systemd_unit(argv: &[String], token: &str, unit: &str, restart: bool) -> RunStart {
    if !manager_runs() {
        return RunStart::NoManager;
    }
    let mut started = std::process::Command::new("systemd-run");
    started
        .args(unit_options(restart))
        .args(["--unit", unit])
        .env("XDG_ACTIVATION_TOKEN", token)
        .env("DESKTOP_STARTUP_ID", token)
        .args(unit_env());
    let out = started
        .arg("--")
        .args(argv)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .output();
    match out {
        Ok(out) if out.status.success() => {}
        Ok(out) => return RunStart::Refused(String::from_utf8_lossy(&out.stderr).trim().into()),
        Err(err) => return RunStart::Refused(format!("systemd-run: {err}")),
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        let decision = classify_start(&systemctl(&["show", "--property=MainPID", "--value", unit]));
        if decision != RunStart::Unknown || std::time::Instant::now() >= deadline {
            return decision;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
}

/// The program forked by `choractl` itself, with the token in its
/// environment; the pid of the child. It stays in the process group of
/// the caller, so that a test session that ends its group ends it too.
/// Stdout and stderr go to the null device: the output of the program
/// never mixes with the JSON line or the MCP protocol, and a caller that
/// reads the stderr of `run` to its end does not wait for the program.
/// The variable in which a plugin hands `choractl run` the token that it
/// minted on its own connection, so that the token carries its act.
const RUN_TOKEN: &str = "CHORA_RUN_TOKEN";

/// The token of the caller of `run` in [`RUN_TOKEN`], if it set one.
fn caller_token(env: impl Fn(&str) -> Option<String>) -> Option<String> {
    env(RUN_TOKEN).filter(|token| !token.is_empty())
}

/// `choractl mcp` lives long: wait for the child, so it never stays a
/// zombie.
fn start_child(argv: &[String], token: &str) -> Result<u32, std::io::Error> {
    let mut child = std::process::Command::new(&argv[0])
        .args(&argv[1..])
        .env_remove(RUN_TOKEN)
        .env("XDG_ACTIVATION_TOKEN", token)
        .env("DESKTOP_STARTUP_ID", token)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()?;
    let pid = child.id();
    std::thread::spawn(move || child.wait());
    Ok(pid)
}

/// The unit of a plugin that a view starts: one per plugin and session,
/// since every chora of the user shares the user manager. The session is
/// an FNV-1a hash of `CHORA_SOCKET`, the one path that no two cores
/// share; every build of choractl gives the same hash.
fn view_unit(name: &str) -> String {
    session_unit(name, &std::env::var_os(SOCKET_ENV).unwrap_or_default())
}

/// The unit of `view_unit` for the socket `socket`. A symlink to the
/// socket gives the unit of the socket itself.
fn session_unit(name: &str, socket: &std::ffi::OsStr) -> String {
    let socket = std::fs::canonicalize(socket).unwrap_or_else(|_| socket.into());
    let hash = (socket.as_os_str().as_encoded_bytes().iter())
        .fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3)
        });
    format!("chora-{name}-{:08x}.service", hash >> 32)
}

/// The `ActiveState` of a systemd user unit; empty without a manager.
fn unit_state(unit: &str) -> String {
    systemctl(&["show", "--property=ActiveState", "--value", unit])
}

/// The trimmed stdout of `systemctl --user ARGS`; empty when it fails to
/// run.
fn systemctl(args: &[&str]) -> String {
    std::process::Command::new("systemctl")
        .arg("--user")
        .args(args)
        .stderr(std::process::Stdio::null())
        .output()
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned())
        .unwrap_or_default()
}

/// Whether a user manager runs. Without one, as in a container or a
/// chroot, systemctl answers `offline` or nothing.
fn manager_runs() -> bool {
    !matches!(systemctl(&["is-system-running"]).as_str(), "" | "offline")
}

/// The `WAYLAND_DISPLAY` of the user manager, which a flavor sets.
fn manager_display() -> Option<String> {
    systemctl(&["show-environment"])
        .lines()
        .find_map(|l| l.strip_prefix("WAYLAND_DISPLAY="))
        .map(str::to_owned)
}

/// `choractl restart` (D42): restarts the systemd user unit of a plugin,
/// the unit of a view in this session or else the unit of the flavor of
/// this session, and prints the unit as one JSON line.
///
/// The flavor unit belongs to the session of the user manager, not to
/// a nested chora on it.
///
/// A plain restart would also start a plugin that does not run.
///
/// Not the helper: the user sees the error of systemctl on stderr.
fn restart_program(name: &str) -> Result<(), String> {
    view::check_name(name)?;
    let mut units = vec![view_unit(name)];
    if manager_display() == std::env::var("WAYLAND_DISPLAY").ok() {
        units.push(format!("chora-{name}.service"));
    }
    let unit = units
        .iter()
        .find(|unit| unit_state(unit) == "active")
        .ok_or_else(|| format!("{name}: no active unit {}", units.join(" or ")))?;
    let restarted = std::process::Command::new("systemctl")
        .args(["--user", "restart", unit])
        .status()
        .map_err(|e| format!("systemctl: {e}"))?;
    if !restarted.success() {
        return Err(format!("systemctl --user restart {unit} failed"));
    }
    print_line(std::io::stdout(), &serde_json::json!({ "unit": unit }));
    Ok(())
}

/// The options of a unit of `run`. A program lives as long as one of its
/// processes, and the kernel that kills one of them for want of memory, such
/// as a compiler in a terminal or a tab of a browser, ends only that one:
/// the default of systemd would stop the whole unit. A plugin, which
/// systemd starts again, keeps that default: it must not stay away while
/// a program that it started lives on.
fn unit_options(restart: bool) -> Vec<&'static str> {
    let mut options = vec![
        "--user",
        "--collect",
        "--quiet",
        "--same-dir",
        "--expand-environment=no",
        "-pExitType=cgroup",
    ];
    options.push(if restart {
        "-pRestart=on-failure"
    } else {
        "-pOOMPolicy=continue"
    });
    options
}

/// The environment options of a unit of `run`: the token and the
/// variables of this session, each with the value of this process. The
/// user manager may hold the variables of another session, for example
/// the host of a nested chora, so each host variable gets this session's
/// value or none. All other variables come from the user manager.
///
/// GTK 3 reads the token only from `DESKTOP_STARTUP_ID`.
fn unit_env() -> Vec<String> {
    let mut options = vec![
        "--setenv=XDG_ACTIVATION_TOKEN".to_owned(),
        "--setenv=DESKTOP_STARTUP_ID".to_owned(),
    ];
    for key in [
        "PATH",
        chora_scene::paths::RUNTIME_ENV,
        "WAYLAND_DISPLAY",
        "CHORA_SOCKET",
    ]
    .into_iter()
    .chain(chora_scene::ipc::HOST_VARIABLES)
    {
        options.push(if std::env::var_os(key).is_some() {
            format!("--setenv={key}")
        } else {
            format!("-pUnsetEnvironment={key}")
        });
    }
    options
}

/// Polls `scene.query` until the selector matches, or with `gone` until
/// nothing matches, and prints the matches as one JSON line. A timeout is
/// an error, so the command exits 1 with the reason on stderr.
fn wait(client: &mut Client, command: &Cmd) -> Result<(), String> {
    let Cmd::Wait {
        selector,
        timeout,
        gone,
        visible,
    } = &command
    else {
        unreachable!("wait runs for the wait command only")
    };
    let nodes = wait_loop(
        || {
            client
                .call::<_, Vec<Value>>(
                    "scene.query",
                    Query {
                        selector: selector.clone(),
                        filter: visible.then(|| chora_scene::ipc::Filter {
                            visible: true,
                            ..Default::default()
                        }),
                    },
                )
                .map_err(|e| e.to_string())
        },
        selector,
        *gone,
        std::time::Duration::from_secs(*timeout),
        std::time::Duration::from_millis(100),
    )?;
    print_line(std::io::stdout(), &Value::Array(nodes));
    Ok(())
}

/// The poll loop of `wait`, split out so that a test can fake the query.
fn wait_loop(
    mut query: impl FnMut() -> Result<Vec<Value>, String>,
    selector: &str,
    gone: bool,
    timeout: std::time::Duration,
    every: std::time::Duration,
) -> Result<Vec<Value>, String> {
    let start = std::time::Instant::now();
    loop {
        let nodes = query()?;
        if nodes.is_empty() == gone {
            return Ok(nodes);
        }
        if start.elapsed() > timeout {
            let reason = if gone {
                format!("nodes still match {selector}")
            } else {
                format!("no node matches {selector}")
            };
            return Err(format!("timeout after {} s: {reason}", timeout.as_secs()));
        }
        std::thread::sleep(every);
    }
}

/// Calls a method and prints its result.
fn show<P: serde::Serialize>(
    client: &mut Client,
    method: &str,
    params: P,
) -> Result<(), ClientError> {
    client.call(method, params).map(|v| print(&v))
}

/// Stores or removes an asset.
fn asset(client: &mut Client, action: AssetCmd) -> Result<(), String> {
    match action {
        AssetCmd::Put { asset: name, file } => {
            let data = if file == "-" {
                let mut data = Vec::new();
                std::io::stdin().read_to_end(&mut data).map(|_| data)
            } else {
                std::fs::read(&file)
            }
            .map_err(|e| format!("{file}: {e}"))?;
            let put = AssetPut {
                name,
                data: STANDARD.encode(data),
            };
            let asset: Asset = client.call("assets.put", put).map_err(|e| e.to_string())?;
            println!("{}", asset.path);
        }
        AssetCmd::Remove { asset: name } => {
            client
                .call::<_, Value>("assets.remove", AssetRemove { name })
                .map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Runs a view command with the client of the view.
fn view_command(action: &ViewCmd) -> Result<(), String> {
    let result = match action {
        ViewCmd::Load { view } => view::load(view, false),
        ViewCmd::Unload { view } => view::unload(view, false),
        ViewCmd::Save { view, file } => view::save(view, file.as_deref(), false),
    }?;
    print(&result);
    Ok(())
}

/// Prints events until the core closes the socket or stdout closes.
fn events(client: &mut Client, names: Vec<String>) -> Result<(), ClientError> {
    client.call::<_, Value>("events.subscribe", Subscribe { events: names })?;
    let mut stdout = std::io::stdout().lock();
    loop {
        let event: Event = match client.next_event() {
            Err(ClientError::Closed) => return Ok(()),
            other => other?,
        };
        let line = serde_json::to_string(&event)?;
        if writeln!(stdout, "{line}")
            .and_then(|()| stdout.flush())
            .is_err()
        {
            return Ok(());
        }
    }
}

/// Reserves space and holds it until the core closes the connection or the
/// command ends.
fn reserve(client: &mut Client, args: ReserveArgs) -> Result<(), ClientError> {
    let reserve = Reserve {
        output: args.output,
        edges: Edges {
            top: args.top,
            right: args.right,
            bottom: args.bottom,
            left: args.left,
        },
    };
    let output: Value = client.call("output.reserve", reserve)?;
    print(&output);
    let _ = std::io::stdout().flush();
    loop {
        match client.next_event() {
            Err(ClientError::Closed) => return Ok(()),
            Err(err) => return Err(err),
            Ok(_) => {}
        }
    }
}

fn grants(
    client: &mut Client,
    method: &str,
    name: String,
    capabilities: Vec<Capability>,
) -> Result<(), ClientError> {
    let change = GrantChange {
        client: name,
        capabilities,
    };
    client.call::<_, Value>(method, change).map(drop)
}

/// One name of `clients up`: its capabilities; the socket itself needs no
/// more than the name.
#[derive(serde::Deserialize)]
struct ClientSpec {
    #[serde(default)]
    grants: Vec<Capability>,
}

/// Opens the socket of every name in the file with exactly its
/// capabilities (D33, D40). Equal capabilities keep the socket; changed
/// capabilities make the core recreate it. Only a name that is connected
/// gets no socket yet; `sync_grants` then carries its capabilities until
/// the create works.
///
/// Equal capabilities: the socket and its connections stay.
///
/// No socket yet: until the name disconnects, its capabilities
/// live in the grants, which still work for it.
fn clients_up(client: &mut Client, file: Option<&str>) -> Result<(), ClientError> {
    let bad = |e: String| ClientError::Io(std::io::Error::new(std::io::ErrorKind::InvalidData, e));
    let text = match file {
        Some("-") => {
            let mut text = String::new();
            std::io::stdin().read_to_string(&mut text)?;
            text
        }
        Some(f) => std::fs::read_to_string(f)?,
        None => {
            let path = chora_scene::paths::config_home()
                .map(|dir| dir.join("chora/clients.yaml"))
                .filter(|p| p.exists())
                .ok_or_else(|| bad("no clients.yaml; give the file as argument".into()))?;
            std::fs::read_to_string(&path).map_err(|e| bad(format!("{}: {e}", path.display())))?
        }
    };
    let wanted: std::collections::BTreeMap<String, ClientSpec> =
        view::parse_yaml(&text).map_err(bad)?;
    for (name, spec) in wanted {
        view::check_name(&name).map_err(bad)?;
        let params = serde_json::json!({"name": &name, "capabilities": spec.grants});
        let err = match client.call::<_, Value>("clients.create", params) {
            Ok(_) => {
                println!("{name}");
                continue;
            }
            Err(ClientError::Rpc(err)) => err,
            Err(e) => return Err(e),
        };
        match err
            .data
            .as_ref()
            .and_then(|d| d.get("reason"))
            .and_then(Value::as_str)
        {
            Some("socket_exists") => println!("{name}"),
            Some("connected") => {
                eprintln!("{name}: connected: socket not opened, only grants synced");
                sync_grants(client, &name, spec.grants)?;
                println!("{name}");
            }
            _ => return Err(ClientError::Rpc(err)),
        }
    }
    Ok(())
}

/// Makes the grants of a not yet opened name equal to the listed ones,
/// part by part: an unchanged grant stays, so no moment passes without
/// it. A name with a client socket gets its capabilities from the core.
fn sync_grants(
    client: &mut Client,
    name: &str,
    listed: Vec<Capability>,
) -> Result<(), ClientError> {
    let grants = client.call::<_, Value>("grants.list", Value::Null)?;
    let current: std::collections::BTreeSet<Capability> = grants
        .get(name)
        .cloned()
        .map(|v| serde_json::from_value(v).map_err(ClientError::Json))
        .transpose()?
        .unwrap_or_default();
    let wanted = listed
        .into_iter()
        .collect::<std::collections::BTreeSet<_>>();
    let (gone, added) = grant_delta(&current, &wanted);
    if !gone.is_empty() {
        client.call::<_, Value>(
            "grants.revoke",
            serde_json::json!({"client": name, "capabilities": gone}),
        )?;
    }
    if !added.is_empty() {
        client.call::<_, Value>(
            "grants.set",
            GrantChange {
                client: name.into(),
                capabilities: added,
            },
        )?;
    }
    Ok(())
}

/// The grants to revoke and the grants to set so that `current` becomes
/// `wanted`; an unchanged grant appears in neither list.
fn grant_delta(
    current: &std::collections::BTreeSet<Capability>,
    wanted: &std::collections::BTreeSet<Capability>,
) -> (Vec<Capability>, Vec<Capability>) {
    (
        current.difference(wanted).copied().collect(),
        wanted.difference(current).copied().collect(),
    )
}

/// How long `choractl call` waits: the core waits ten seconds for a peer.
const CALL_DEADLINE: std::time::Duration = std::time::Duration::from_secs(12);

/// Calls a method of a plugin and prints the result.
fn call(
    client: &mut Client,
    callee: String,
    method: String,
    params: Option<&str>,
) -> Result<(), String> {
    let call = MethodCall {
        client: callee,
        method,
        params: parse_params(params)?,
    };
    let result: Value = client
        .call_within("methods.call", call, CALL_DEADLINE)
        .map_err(|e| e.to_string())?;
    print(&result);
    Ok(())
}

/// `give`: calls `window.give` of the owner of the window, the focused
/// one by default; with `stay` the keyboard stays with the owner when
/// `to` is on another output (D119).
fn give(client: &mut Client, to: &str, surface: Option<&str>, stay: bool) -> Result<(), String> {
    let query = match surface {
        Some(id) => serde_json::json!({"selector": format!("id:{id}")}),
        None => serde_json::json!({"selector": "kind:surface", "filter": {"focused": true}}),
    };
    let nodes: Vec<Value> = client
        .call("scene.query", query)
        .map_err(|e| e.to_string())?;
    let node = nodes.first().ok_or_else(|| match surface {
        Some(id) => format!("no window {id}"),
        None => "no focused window".into(),
    })?;
    let owner = node["owner"]
        .as_str()
        .ok_or_else(|| format!("{} has no window manager", node["id"]))?;
    let mut params = serde_json::json!({"surface": node["id"], "to": to});
    if stay {
        params["stay"] = Value::Bool(true);
    }
    let params = params.to_string();
    call(client, owner.into(), "window.give".into(), Some(&params))
}

/// Writes the PNG file of a capture, and prints the rest of the picture.
fn capture_to(client: &mut Client, capture: &Capture, file: &str) -> Result<(), String> {
    let picture: Picture = client
        .call("screen.capture", capture)
        .map_err(|e| e.to_string())?;
    let png = STANDARD
        .decode(&picture.png)
        .map_err(|e| format!("the picture is no base64: {e}"))?;
    let written = if file == "-" {
        std::io::stdout().write_all(&png)
    } else {
        std::fs::write(file, &png)
    };
    written.map_err(|e| format!("{file}: {e}"))?;
    if file != "-" {
        print(&serde_json::json!({
            "width": picture.width,
            "height": picture.height,
            "scale": picture.scale,
            "origin": picture.origin,
        }));
    }
    Ok(())
}

fn parse_params(text: Option<&str>) -> Result<Value, String> {
    text.map_or(Ok(Value::Null), |t| {
        serde_json::from_str(t).map_err(|e| format!("the parameters are no JSON: {e}"))
    })
}

/// Reads a JSON value from a file, or from stdin for `None` and `-`.
fn read_json<T: serde::de::DeserializeOwned>(file: Option<&str>) -> Result<T, String> {
    let (name, text) = match file {
        None | Some("-") => {
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .map_err(|e| format!("stdin: {e}"))?;
            ("stdin", text)
        }
        Some(path) => (
            path,
            std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?,
        ),
    };
    serde_json::from_str(&text).map_err(|e| format!("{name}: {e}"))
}

/// A closed stdout, for example after `| head`, is no error.
fn print(value: &Value) {
    let text = format!("{value:#}");
    let _ = writeln!(std::io::stdout(), "{text}");
}

/// Prints a value as one JSON line, for the answers scripts read. Takes the
/// writer so that a test can read the line.
///
/// A closed stdout, for example after `| head`, is no error.
fn print_line<W: Write>(mut out: W, value: &Value) {
    let line = value.to_string();
    let _ = writeln!(out, "{line}");
}

#[cfg(test)]
mod tests {

    fn effect(args: &[&str]) -> (&'static str, Value) {
        let args = Args::try_parse_from(["choractl", "effect"].iter().chain(args)).unwrap();
        let Cmd::Effect { action } = args.command else {
            panic!("not an effect");
        };
        super::effect_call(&action)
    }

    #[test]
    fn a_burn_hides_the_windows_unless_closed_or_a_dry_run() {
        let (method, params) = effect(&["burn", "--all"]);
        assert_eq!(method, "burn");
        assert_eq!(params, json!({"all": true, "windows": [], "after": "hide"}));
        let (_, params) = effect(&["burn", "--all", "--close", "--duration", "900"]);
        assert_eq!(params["after"], "close");
        assert_eq!(params["duration_ms"], 900);
        let (_, params) = effect(&["burn", "--window", "s1", "--dry-run"]);
        assert_eq!(params["after"], "keep");
        assert_eq!(params["windows"], json!(["s1"]));
        assert!(
            Args::try_parse_from(["choractl", "effect", "burn", "--close", "--dry-run"]).is_err()
        );
        assert_eq!(effect(&["restore"]), ("restore", Value::Null));
    }
    use clap::Parser;
    use serde_json::{Value, json};
    use std::time::{Duration, Instant};

    use chora_scene::ipc::RpcError;

    use super::{
        Args, AssetCmd, Capability, ClientSpec, Cmd, grant_delta, print_line, taken_socket,
        wait_loop,
    };

    /// A line of `run` is compact JSON, so that a script reads it at once.
    #[test]
    fn the_answer_of_run_is_one_json_line() {
        let mut line = Vec::new();
        print_line(&mut line, &json!({ "pid": 7, "stdout": "a\nb" }));
        assert_eq!(
            String::from_utf8(line).unwrap(),
            "{\"pid\":7,\"stdout\":\"a\\nb\"}\n",
        );
    }

    /// The poll loop stops at the first satisfying answer; a timeout is an
    /// error with the selector.
    #[test]
    fn wait_polls_until_the_answer_satisfies_the_selector() {
        let every = Duration::from_millis(1);
        let mut answers = vec![Vec::new(), Vec::new(), vec![json!({ "id": "n1" })]];
        let got = wait_loop(
            || Ok::<Vec<Value>, String>(answers.remove(0)),
            "kind:surface",
            false,
            Duration::from_secs(5),
            every,
        )
        .unwrap();
        assert_eq!(got, vec![json!({ "id": "n1" })]);

        let gone = wait_loop(
            || Ok::<Vec<Value>, String>(Vec::new()),
            "kind:surface",
            true,
            Duration::from_secs(5),
            every,
        )
        .unwrap();
        assert!(gone.is_empty(), "--gone ends on the first empty answer");

        let err = wait_loop(
            || Ok::<Vec<Value>, String>(Vec::new()),
            "kind:surface",
            false,
            Duration::from_millis(5),
            every,
        )
        .unwrap_err();
        assert!(err.contains("timeout"), "{err}");
        let still = wait_loop(
            || Ok::<Vec<Value>, String>(vec![json!({ "id": "n1" })]),
            "kind:surface",
            true,
            Duration::from_millis(5),
            every,
        );
        assert!(still.is_err(), "--gone times out while nodes match");

        let args = Args::try_parse_from("choractl wait kind:surface --timeout 3 --gone".split(' '))
            .unwrap();
        assert!(
            matches!(args.command, Cmd::Wait { ref selector, timeout, gone, .. } if selector == "kind:surface" && timeout == 3 && gone)
        );
    }

    /// dm-27: a recording that shows a change of the settings from its first frame saves the file first and
    /// emits the event itself, as a cue of its script: `set --quiet` saves and leaves the event to the caller.
    #[test]
    fn a_quiet_set_saves_the_setting_and_emits_nothing() {
        let args =
            Args::try_parse_from("choractl set --quiet appearance.dark true".split(' ')).unwrap();
        assert!(
            matches!(args.command, Cmd::Set { ref key, quiet, .. } if key == "appearance.dark" && quiet)
        );
    }

    /// An unchanged grant is revoked by no one and set by no one.
    #[test]
    fn the_grant_delta_of_an_unchanged_file_is_empty() {
        let have = [Capability::InputInject, Capability::ScreenCapture]
            .into_iter()
            .collect();
        let (gone, added) = grant_delta(&have, &have);
        assert!(gone.is_empty() && added.is_empty());
        let wanted = [Capability::ScreenCapture].into_iter().collect();
        let (gone, added) = grant_delta(&have, &wanted);
        assert_eq!(gone, [Capability::InputInject]);
        assert!(added.is_empty() && wanted.len() == 1);
    }

    /// The clients file of `clients up` maps names to their grants.
    #[test]
    fn a_clients_file_lists_names_and_grants() {
        let args = Args::try_parse_from("choractl clients up -".split(' ')).unwrap();
        assert!(matches!(
            args.command,
            Cmd::Clients {
                action: super::ClientsCmd::Up {
                    file: Some(ref f)
                }
            } if f == "-"
        ));
        let file = "agent:\n  grants: [screen.capture, input.grab-any]\nguest: {}\n";
        let wanted: std::collections::BTreeMap<String, ClientSpec> =
            super::view::parse_yaml(file).unwrap();
        assert_eq!(wanted["agent"].grants.len(), 2);
        assert_eq!(wanted["guest"].grants.len(), 0);
        assert!(
            super::view::parse_yaml::<std::collections::BTreeMap<String, ClientSpec>>(
                "agent: { grants: [not-a-capability] }",
            )
            .is_err(),
            "an unknown capability is an error"
        );
    }

    /// A name whose client socket exists already gets that socket by name;
    /// every other error keeps the message of the core.
    #[test]
    fn a_taken_client_name_names_its_socket() {
        let taken = RpcError::rejected("\"agent\" has a client socket already").with_data(json!({
            "reason": "socket_exists",
            "path": "/run/chora/clients/agent/ipc.sock",
        }));
        assert_eq!(
            taken_socket("agent", &taken).as_deref(),
            Some("agent has a client socket already: /run/chora/clients/agent/ipc.sock"),
        );
        let connected =
            RpcError::rejected("\"agent\" is connected").with_data(json!({"reason": "connected"}));
        assert!(taken_socket("agent", &connected).is_none());
        let no_data = RpcError::rejected("no socket directory");
        assert!(taken_socket("agent", &no_data).is_none());
    }

    /// A started unit with an unknown `MainPID` answers no pid, never
    /// pid 0.
    #[test]
    fn a_unit_answers_its_pid_or_none() {
        assert_eq!(super::classify_start("4343\n"), super::RunStart::Unit(4343));
        assert_eq!(super::classify_start("0"), super::RunStart::Unknown);
        assert_eq!(super::classify_start(""), super::RunStart::Unknown);
        assert_eq!(super::classify_start("not a pid"), super::RunStart::Unknown);
    }

    /// The kernel ends one process of a terminal or a browser for want of
    /// memory: systemd leaves the others alone.
    #[test]
    fn a_unit_outlives_the_kill_of_one_of_its_processes() {
        let continues = |restart| super::unit_options(restart).contains(&"-pOOMPolicy=continue");
        assert!(continues(false), "a program");
        assert!(!continues(true), "a plugin starts again as a whole");
    }

    /// The fallback starts the program as a child, with the activation
    /// token in its environment, and answers a pid.
    #[test]
    fn the_fallback_starts_the_program_with_the_token() {
        let token = format!("tok-{}", std::process::id());
        let dir = chora_scene::testing::TempDir::new("chora-run");
        let out = dir.join("out.txt");
        let script = format!("printf %s \"$XDG_ACTIVATION_TOKEN\" > {}", out.display());
        let program = ["sh".into(), "-c".into(), script];
        let pid = super::start_child(&program, &token).expect("the program starts");
        assert!(pid > 0);
        let deadline = Instant::now() + Duration::from_secs(5);
        while std::fs::read_to_string(&out).unwrap_or_default() != token {
            assert!(Instant::now() < deadline, "no token in {}", out.display());
            std::thread::sleep(Duration::from_millis(20));
        }
        let _ = std::fs::remove_file(&out);
    }

    /// `run` takes the activation token of its caller from the
    /// environment, never from its arguments, which other users can read.
    #[test]
    fn run_takes_the_token_of_its_caller_from_the_environment() {
        let env = |key: &str| (key == "CHORA_RUN_TOKEN").then(|| "tok".to_owned());
        assert_eq!(super::caller_token(env).as_deref(), Some("tok"));
        assert_eq!(super::caller_token(|_| Some(String::new())), None);
        assert_eq!(super::caller_token(|_| None), None);
        let args = Args::try_parse_from(["choractl", "run", "--", "foot"]);
        let Cmd::Run { argv } = args.expect("run parses").command else {
            panic!("not run");
        };
        assert_eq!(argv, ["foot"]);
    }

    /// No argument of a command takes the place of `--name`.
    #[test]
    fn arguments_keep_the_client_name() {
        let parse = |line: &str| Args::try_parse_from(line.split(' ')).unwrap();
        for line in [
            "choractl --name agent asset put x.frag f",
            "choractl --name agent asset remove x.frag",
            "choractl --name agent restart tiling",
            "choractl --name agent view load v",
            "choractl --name agent grant tiling input.inject",
        ] {
            assert_eq!(parse(line).name.as_deref(), Some("agent"), "{line}");
        }
        let args = parse("choractl asset put x.frag f");
        assert!(args.name.is_none());
        assert!(
            matches!(args.command, Cmd::Asset { action: AssetCmd::Put { asset, .. } } if asset == "x.frag")
        );
    }

    /// A view loaded through a symlink to the socket and a restart through
    /// the socket itself name the same unit.
    #[test]
    fn a_symlink_to_the_socket_names_the_same_unit() {
        let dir = chora_scene::testing::TempDir::unmade("choractl-unit");
        std::fs::create_dir_all(&dir).unwrap();
        let socket = dir.join("ipc.sock");
        std::fs::write(&socket, "").unwrap();
        let link = dir.join("link.sock");
        let _ = std::fs::remove_file(&link);
        std::os::unix::fs::symlink(&socket, &link).unwrap();
        let unit = super::session_unit("p", socket.as_os_str());
        assert_eq!(super::session_unit("p", link.as_os_str()), unit);
        assert_ne!(super::session_unit("q", socket.as_os_str()), unit);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
