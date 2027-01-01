//! chora-tiling: a tiling plugin with the user experience of awesome. Each
//! output has tags, each tag a layout, and the bindings come from a YAML
//! file (see `tiling.yaml`). Other clients, for example an agent, switch
//! the layout and drive the windows through the exported `tiling.*`
//! methods (see `docs/configuration.md`).

#![allow(
    clippy::print_stderr,
    reason = "a plugin logs to stderr, which the session keeps"
)]

mod bar_room;
mod bar_watch;
mod card;
mod closer;
mod commands;
mod config;
mod drag;
mod dress;
mod kept;
mod keys;
mod layout;
mod lifecycle;
mod log;
mod looks;
mod methods;
mod overlay;
mod picker;
mod pointer;
mod reload;
mod resize;
mod seam;
mod snapshots;
mod starts;
mod state;
mod strip;
mod terminal;
mod theme;
mod windows;
mod wm;

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    path::PathBuf,
    process::ExitCode,
};

use crate::{
    commands::{answers, leaves_tiling, runtime_shader},
    config::{Action, Config, Own},
    layout::Layout,
    methods::exported_methods,
    wm::{Effect, Placement, WINDOW_KEY, Wm},
};
use chora_kit::wm::{focus::Focus, resize::Resize};
use chora_kit::{
    actions::{
        System,
        perform::{Failure, Host, perform},
    },
    conn::Conn,
    effects::{Driver, Target},
    give::{self, MOVE},
    notice,
    runtime::{self, Plugin, Runtime},
    settings::{self, Store},
    wm::{Book, book::pass_on},
};
use chora_scene::{
    Command, Event, NodeKind, OutputInfo, PropsUpdate, ROOT, SurfaceRequest,
    ipc::{ClientError, PressState, Query, RpcError},
};

use clap::Parser;
use serde::Deserialize;
use serde_json::{Value, json};

/// The client name, and the group that holds the windows.
const NAME: &str = "tiling";

/// Tile the windows of chora with tags and layouts in the style of awesome.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The configuration file. Without it, chora-tiling reads
    /// $XDG_CONFIG_HOME/chora/chora-tiling.yaml, by default in ~/.config,
    /// if it exists, or the default.
    #[arg(long)]
    config: Option<PathBuf>,
    /// Print the default configuration and exit.
    #[arg(long)]
    print_config: bool,
    /// The app id of windows to leave to other clients; repeatable.
    #[arg(long, value_name = "APP_ID")]
    ignore: Vec<String>,
    /// Manages only this output, by name, and leaves the others to other
    /// window managers; all outputs without it. Repeatable.
    #[arg(long = "output", value_name = "NAME")]
    outputs: Vec<String>,
    /// Accepted and ignored: the panel (waybar.sh) and the wallpaper
    /// (wallpaper.sh) of the flavor start by default, each once (not when
    /// its pid file names a running one).
    #[arg(long = "with-companions", hide = true, action = clap::ArgAction::Count)]
    _with_companions: u8,
    /// Starts no panel and no wallpaper, for a session or a gate that
    /// starts them itself.
    #[arg(long)]
    no_companions: bool,
    /// Write the files of the palette (the colours of the panel, the
    /// launcher, the terminal and the lock screen) and exit.
    #[arg(long)]
    apply_theme: bool,
    /// The directory that --apply-theme writes; by default
    /// `chora-tiling/theme` in the runtime directory.
    #[arg(long, value_name = "DIR", requires = "apply_theme")]
    theme_dir: Option<PathBuf>,
}

/// Parameters of `tiling.set_layout`; a missing field keeps its value.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetLayout {
    layout: Option<Layout>,
    gap: Option<u16>,
}

/// Parameters of `tiling.view_tag`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ViewTag {
    tag: usize,
}

/// Parameters of `tiling.move_to_tag`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MoveToTag {
    surface: String,
    tag: usize,
}

/// Parameters of `tiling.focus` and `tiling.swap_master`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ForSurface {
    surface: String,
}

struct Tiling {
    rt: Runtime<Action>,
    wm: Wm,
    /// Which windows are tiling's (`kit::wm::book`).
    book: chora_kit::wm::Book,
    /// The configuration, as the file has it.
    settings: settings::File<Config>,
    /// The app ids of windows to leave to other clients.
    ignore: Vec<String>,
    /// What the last transaction set, so that the next one sends changes
    /// only.
    sent: HashMap<String, Placement>,
    /// The windows that were asked for a new size and have not committed
    /// it, with the time at which they are let go.
    held: HashMap<String, std::time::Instant>,
    order: Vec<String>,
    focus: Focus,
    /// The meta that the core has, by node: what a restart rebuilds from.
    saved: HashMap<String, BTreeMap<String, String>>,
    /// The claim that the core has (D55).
    claimed: Option<[f64; 4]>,
    /// The window that the binding of `drag` or a move of its client
    /// holds, and the pointer relative to the window.
    dragged: Option<(String, [f64; 2])>,
    /// The floating window that the binding of `resize` resizes.
    resize: Option<Resize>,
    /// The window whose grip is held down (ti-60).
    gripped: Option<strip::Held>,
    /// The window whose close button was pressed last, and when.
    closed: Option<(String, std::time::Instant)>,
    /// The space between the masters and the stack of each output.
    seams: seam::Seams,
    /// The springs of a window that came with its drag from another
    /// window manager, until its first move bends it.
    springs: Option<(String, Value)>,
    /// The window effects of the setting `effects`.
    effects: Driver,
    /// Where the effects last bent each wobbling window, for a frame after
    /// the transaction state was forgotten.
    bent: HashMap<String, Target>,
    /// The meshes of a drag that the next transaction carries.
    meshes: Vec<Command>,
    /// The indicator of the volume keys.
    volume: chora_kit::volume::Mixer,
    /// The windows that have a group in the core, by surface id.
    groups: HashSet<String>,
    /// The windows that left and whose groups the next transaction removes.
    stale: Vec<String>,
    /// The groups of windows that left and fade out, until when.
    leaving: HashMap<String, std::time::Instant>,
    /// The snapshots of the old pictures of the tiles that are resized (dj2-4).
    snapshots: snapshots::Snapshots,
    /// The path of the shader of the borders; none without a runtime
    /// directory, and the windows then have no border.
    border: Option<String>,
    /// The path of the shader of the shadows; none without a runtime
    /// directory.
    shadow: Option<String>,
    /// The watchdog of the core took the shaders of the windows.
    dropped: bool,
    /// The first tag of the current output when the windows were last
    /// placed, to know the direction of a tag switch.
    last_tag: usize,
    /// Where the person started the programs whose window has not come.
    starts: chora_kit::wm::Starts<wm::Home>,
    /// What the panel was last told.
    panel: overlay::PanelNews,
    /// What tiling told and asked about the colour scheme.
    scheme_news: overlay::SchemeNews,
    /// The room of the panel while it is away for a moment.
    bar_room: bar_room::BarRoom,
    /// Whether the next placement is a rebuild, not a change a person made:
    /// nothing moves.
    still: bool,
    /// The open shell surfaces: the key list, a sheet that holds the
    /// keyboard.
    open: chora_kit::wm::open::Open,
    /// The word of `state.get`; only reads.
    helper: chora_kit::helper::Helper,
    /// When the layout chip leaves.
    chip_until: Option<std::time::Instant>,
    /// The open card of the shared settings.
    card: Option<card::Card>,
    /// The output with the open key list or settings.
    sheet_on: String,
    /// When the hint of an unbound chord showed last.
    hinted: Option<std::time::Instant>,
    /// The notice of the last failed reload, which the next one dismisses.
    reload_notice: Option<u32>,
    /// The colours of the look, and the scheme they come from.
    colors: theme::Colors,
    /// The colours the borders show while the next placement gives them
    /// new ones: they fade over `dress::MOVE`, not at once.
    recolor_from: Option<theme::Colors>,
    scheme: theme::Scheme,
    /// The hours of the clock of the panel and its text size in percent, as
    /// the system had them when the panel last read its files.
    bar_reads: (Option<u8>, u16),
    /// When the system is asked for its colour scheme again.
    theme_check: Option<std::time::Instant>,
    /// What the system asked for at the last answer.
    system: Option<theme::Scheme>,
    /// The question to the system that a thread is asking, and answers.
    theme_query: Option<std::sync::mpsc::Receiver<Option<theme::Scheme>>>,
    /// How the system is asked, in a thread of its own.
    ask_system: fn() -> Option<theme::Scheme>,
}

fn main() -> ExitCode {
    let words: Vec<String> = std::env::args().skip(1).collect();
    if words.first().is_some_and(|a| a == "--launch") {
        return launch(&words[1..]);
    }
    let args = Args::try_parse().unwrap_or_else(|err| {
        if err.kind() == clap::error::ErrorKind::UnknownArgument {
            eprintln!(
                "chora-tiling: --mod, --terminal, --launcher, --gap and --layout moved into \
                 the configuration file; chora-tiling --print-config prints it"
            );
        }
        err.exit()
    });
    if args.apply_theme && !args.print_config {
        return apply_theme(&args);
    }
    runtime::start(NAME, (args.print_config, config::DEFAULT), || play(&args))
}

/// Shows why a program does not start as a critical notice of
/// the notification server; when the core or the server is gone, the line on stderr
/// is the only message.
fn tell_launch_error(err: &theme::LaunchError) {
    let (title, text) = err.notice();
    tell_launch(title, text);
}

/// Shows a critical notice of a launch that could not start.
fn tell_launch(title: &str, text: &str) {
    tell(title, text, notice::Urgency::Critical);
}

/// Shows a notice of a launch.
fn tell(title: &str, text: &str, urgency: notice::Urgency) {
    let notice = notice::Notice {
        app: "chora-tiling",
        icon: "",
        summary: title,
        body: text,
        expire_ms: if urgency == notice::Urgency::Critical {
            0
        } else {
            -1
        },
        urgency,
    };
    match launch_conn() {
        Ok(mut conn) => {
            notice::show_or_log(&mut conn, None, &notice);
        }
        Err(err) => eprintln!("chora-tiling: notice {title:?}: {err}"),
    }
}

/// The connection of a launch: it only shows one notice, asks tiling to
/// close the key list or holds the scrim of a picker, and ends, so it is no
/// plugin. Its nodes go with it: a scrim that the core kept for a restart
/// took every click for ten seconds after the launcher.
fn launch_conn() -> Result<Conn, chora_scene::ipc::ClientError> {
    Conn::visit(&launch_name(std::process::id()))
}

/// The client name of a launch. It carries the process id: the word of the
/// bar asks on its own, and a click must not meet the name of a launch
/// that is still open.
fn launch_name(pid: u32) -> String {
    format!("chora-tiling.launch-{pid}")
}

/// Asks tiling to close the key list before the launcher or the power menu
/// opens, so that one overlay shows at a time; without a session or a tiling
/// that answers it does nothing.
fn close_key_list() {
    let Ok(mut conn) = launch_conn() else {
        return;
    };
    let call = json!({"client": NAME, "method": "hide_keys", "params": {}});
    let _ = conn.call_within::<_, Value>("methods.call", call, std::time::Duration::from_secs(1));
}

/// `--launch PROGRAM [ARGS]`: starts foot, fuzzel or swaylock with the
/// config file of the flavor, in the palette; another program as it is.
/// The terminal that the person chose starts in the place of foot.
/// `fuzzel` without arguments is the Apps list: the installed programs
/// and those of the flavor, sorted, as [`chora_kit::launcher`] shows them.
fn launch(argv: &[String]) -> ExitCode {
    use std::os::unix::process::CommandExt as _;
    let Some((program, rest)) = argv.split_first() else {
        eprintln!("usage: chora-tiling --launch PROGRAM [ARGS]");
        return ExitCode::from(2);
    };
    if program == "looks-word" {
        return launch_looks_word();
    }
    if program == "foot"
        && let Some(line) = theme::chosen_terminal(&chora_kit::system::load(), rest)
    {
        let error = std::process::Command::new(&line[0]).args(&line[1..]).exec();
        return cannot_start(&line[0], &error);
    }
    let dirs = theme::config_dirs();
    let line = match theme::launch_line(program, rest, &dirs, theme::written_scheme(&dirs)) {
        Ok(line) => picker::on_current_screen(theme::in_text_size(line)),
        Err(err) => {
            tell_launch_error(&err);
            return cannot_start(program, &err);
        }
    };
    if picker::is_door(program, rest) && picker::toggled(program) {
        return ExitCode::SUCCESS;
    }
    if program == "looks" {
        return launch_looks(&dirs);
    }
    if program == "fuzzel" && rest.is_empty() {
        let flavor = dirs.iter().find(|d| d.join("applications").is_dir());
        let helper = chora_kit::launcher::helper_name();
        let window = window_has_focus(&mut launch_conn());
        picker::ask_while_watched(|| {
            chora_kit::launcher::run_ordered(
                &chora_kit::launcher::counting(line),
                "chora-tiling --launch foot",
                flavor.cloned(),
                Some(chora_kit::launcher::Tiling {
                    helper: helper.as_deref(),
                    window,
                    language: chora_kit::words::Language::of_session(),
                    client: NAME,
                }),
            );
        });
        return ExitCode::SUCCESS;
    }
    let mut command = std::process::Command::new(&line[0]);
    command.args(&line[1..]);
    if program == "power" {
        command.envs(picker::POWER_ENV);
    }
    if program == "fuzzel" {
        let data = chora_kit::shared::data_dirs(&dirs);
        command.envs(data.map(|dirs| ("XDG_DATA_DIRS", dirs)));
        return picker::watched(command);
    }
    cannot_start(program, &command.exec())
}

/// Says on stderr why a program of a launch did not start.
fn cannot_start(program: &str, err: &dyn std::fmt::Display) -> ExitCode {
    eprintln!("chora-tiling: cannot start {program}: {err}");
    ExitCode::FAILURE
}

/// `--launch looks-word`: prints the word of the Looks door as the JSON of
/// a custom module of waybar: "Looks" and the names of the other looks that
/// run, or "Looks" alone (also when the core does not answer).
fn launch_looks_word() -> ExitCode {
    use std::io::Write as _;
    let clients = launch_conn()
        .and_then(|mut conn| {
            conn.call_within::<_, Value>(
                "clients.list",
                Value::Null,
                std::time::Duration::from_secs(1),
            )
        })
        .unwrap_or(Value::Null);
    let text = looks::word(&looks::running(&clients));
    let said = writeln!(std::io::stdout(), "{}", json!({ "text": text }));
    if said.is_ok() {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Whether a window has the focus, as the rows that move it need to know
/// in the Apps list and in the Looks menu. A connection or a focus that
/// cannot be read counts as a window, so that the rows stay.
fn window_has_focus(conn: &mut Result<Conn, chora_scene::ipc::ClientError>) -> bool {
    conn.as_mut().map_or(true, |conn| {
        conn.focused_surface().map_or(true, |w| w.is_some())
    })
}

/// The other looks that run and whether a window has the focus, as the
/// Looks menu needs them; the notice and the failure when the core does not
/// list its clients. A focus that cannot be read counts as a window, so
/// that the rows stay.
fn looks_seen(language: chora_kit::words::Language) -> Result<(Vec<&'static str>, bool), ExitCode> {
    let mut conn = launch_conn();
    let clients = conn
        .as_mut()
        .map_err(|err| err.to_string())
        .and_then(|conn| {
            conn.call::<_, Value>("clients.list", Value::Null)
                .map_err(|e| e.to_string())
        });
    let clients = clients.map_err(|err| {
        let (title, text) = looks::unreachable_notice(language);
        tell_launch(title, text);
        cannot_start("looks", &err)
    })?;
    let window = window_has_focus(&mut conn);
    Ok((looks::running(&clients), window))
}

/// `--launch looks`: the menu of the Looks word of the bar. It lists the
/// other looks that run (the clients of the core) as the rows that move the
/// focused window there, under the prompt "Move this window to "; the row
/// that the person chooses runs `give.sh`. With nothing to move a notice
/// says so.
fn launch_looks(dirs: &[std::path::PathBuf]) -> ExitCode {
    use std::io::Write as _;
    use std::os::unix::process::CommandExt as _;
    let language = chora_kit::words::Language::of_session();
    let (running, window) = match looks_seen(language) {
        Ok(seen) => seen,
        Err(code) => return code,
    };
    if let Some((title, text)) = looks::nothing_to_move(&running, window, language) {
        tell(title, text, notice::Urgency::Normal);
        return ExitCode::SUCCESS;
    }
    let scheme = theme::written_scheme(dirs);
    let fuzzel = match theme::launch_line("fuzzel", &[], dirs, scheme) {
        Ok(line) => picker::on_current_screen(line),
        Err(err) => {
            tell_launch_error(&err);
            return ExitCode::FAILURE;
        }
    };
    let rows = looks::rows(&running, language);
    let spawned = std::process::Command::new(&fuzzel[0])
        .args(&fuzzel[1..])
        .args([
            "--dmenu",
            "--prompt",
            chora_kit::words::Word::MoveThisWindowTo.text(language),
        ])
        .args(["--lines", &rows.len().to_string()])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn();
    let mut child = match spawned {
        Ok(child) => child,
        Err(err) => return cannot_start("fuzzel", &err),
    };
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(rows.join("\n").as_bytes());
    }
    picker::note_open();
    picker::close_when_left(|| child.try_wait().is_ok_and(|ended| ended.is_none()));
    picker::note_end();
    let Ok(out) = child.wait_with_output() else {
        return ExitCode::FAILURE;
    };
    let line = String::from_utf8_lossy(&out.stdout);
    let Some(look) = looks::chosen(&running, language, &line) else {
        return ExitCode::SUCCESS;
    };
    match theme::launch_line("give", &[look.to_owned()], dirs, scheme) {
        Ok(give) => cannot_start(
            "give.sh",
            &std::process::Command::new(&give[0]).args(&give[1..]).exec(),
        ),
        Err(err) => {
            tell_launch_error(&err);
            ExitCode::FAILURE
        }
    }
}

/// `--apply-theme`: the files of the palette of the configuration.
fn apply_theme(args: &Args) -> ExitCode {
    let result = settings::File::<Config>::path(args.config.clone(), "chora-tiling")
        .and_then(|path| settings::File::<Config>::load(path, config::DEFAULT))
        .map_err(|e| e.clone())
        .and_then(|settings| {
            let look = &settings.value.look;
            let appearance = &settings.value.common.system.appearance;
            let dark = appearance.dark;
            let scheme = theme::scheme(dark, dark.is_none().then(theme::desktop_scheme).flatten());
            let dir = args.theme_dir.clone().or_else(theme::default_dir);
            let dir = dir.ok_or("no directory: give --theme-dir")?;
            theme::apply(&dir, &look.palette, scheme, appearance.percent())
                .map_err(|e| e.to_string())
        });
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("chora-tiling: {err}");
            ExitCode::FAILURE
        }
    }
}

/// One connection to the core: window management until it goes away.
fn play(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let path = settings::File::<Config>::path(args.config.clone(), "chora-tiling")?;
    let settings = settings::File::<Config>::load(path, config::DEFAULT)?;
    let methods = [exported_methods(), settings::File::<Config>::methods()].concat();
    let rt = Runtime::start(NAME, args.outputs.clone(), &EVENTS, methods)?;
    let mut tiling = Tiling {
        book: lifecycle::book(rt.filters()),
        rt,
        wm: Wm::new(settings.value.clone()),
        effects: Driver::new(settings.value.kinds()),
        settings,
        ignore: args.ignore.clone(),
        sent: HashMap::new(),
        held: HashMap::new(),
        order: Vec::new(),
        focus: Focus::default(),
        saved: HashMap::new(),
        claimed: None,
        dragged: None,
        resize: None,
        gripped: None,
        closed: None,
        seams: seam::Seams::default(),
        springs: None,
        bent: HashMap::new(),
        meshes: Vec::new(),
        volume: chora_kit::volume::Mixer::telling(NAME, overlay::push_volume),
        groups: HashSet::new(),
        stale: Vec::new(),
        leaving: HashMap::new(),
        snapshots: snapshots::Snapshots::new(runtime_shader("snapshot.frag", snapshots::SHADER)),
        border: runtime_shader("border.frag", include_str!("../border.frag")),
        shadow: runtime_shader("shadow.frag", dress::SHADOW_SHADER),
        dropped: false,
        last_tag: 0,
        starts: chora_kit::wm::Starts::default(),
        panel: overlay::PanelNews::default(),
        scheme_news: overlay::SchemeNews::default(),
        bar_room: bar_room::BarRoom::default(),
        still: true,
        open: chora_kit::wm::open::Open::default(),
        helper: chora_kit::helper::Helper::default(),
        chip_until: None,
        card: None,
        sheet_on: String::new(),
        hinted: None,
        reload_notice: None,
        colors: theme::Colors::of(theme::Scheme::Ink),
        recolor_from: None,
        scheme: theme::Scheme::Ink,
        bar_reads: (None, 100),
        theme_check: None,
        system: None,
        theme_query: None,
        ask_system: theme::desktop_scheme,
    };
    tiling.adopt_system();
    chora_kit::display::start(&mut tiling)?;
    tiling.start()?;
    theme::start_companions(!args.no_companions);
    Ok(serve(&mut tiling)?)
}

impl Tiling {
    /// Asks the desktop once for its colour scheme when the settings leave
    /// dark mode unset, and takes the colours of the scheme.
    fn adopt_system(&mut self) {
        self.system = self
            .settings
            .value
            .common
            .system
            .appearance
            .dark
            .is_none()
            .then(theme::desktop_scheme)
            .flatten();
        self.apply_theme(false);
    }
}

/// How often the loop looks whether to ask the system for its colour scheme.
const THEME_CHECK: std::time::Duration = std::time::Duration::from_secs(5);

/// How often the loop looks for the answer of a question to the system.
const ANSWER_CHECK: std::time::Duration = std::time::Duration::from_millis(100);

/// The Looks door of the bar, which moves a window to a look that runs or
/// says that none does; a give key that finds no look opens it too.
const LOOKS_DOOR: &str = "chora-tiling --launch looks";

/// The units of the panel and of the wallpaper of the flavor.
const PANEL_UNIT: &str = "chora-tiling-waybar.service";
const WALLPAPER_UNIT: &str = "chora-tiling-swaybg.service";

/// How long the layout chip shows.
const CHIP_TIME: std::time::Duration = std::time::Duration::from_millis(700);

/// How long the hint of an unbound chord shows on the chip: long enough for
/// slow eyes and for a look 4.3 s after the key.
const HINT_TIME: std::time::Duration = std::time::Duration::from_secs(8);

/// How long after a hint the next one may show.
const HINT_AGAIN: std::time::Duration = std::time::Duration::from_secs(10);

/// The time between two frames of the effects, 60 Hz.
const FRAME: std::time::Duration = std::time::Duration::from_micros(16_667);

/// Handles events; while an effect runs, a frame follows each 16 ms.
fn serve(tiling: &mut Tiling) -> Result<(), ClientError> {
    theme::watch(&tiling.scheme_news.changed);
    let mut next = std::time::Instant::now();
    loop {
        let now = std::time::Instant::now();
        let wake = tiling.wake(next);
        let event = if let Some(at) = wake {
            tiling
                .rt
                .conn
                .next_event_timeout(at.saturating_duration_since(now))?
        } else {
            Some(tiling.rt.conn.next_event()?)
        };
        if let Some(event) = event {
            tiling.hear(event)?;
        }
        let now = std::time::Instant::now();
        if tiling.effects.animating() && now >= next {
            tiling.frame(now)?;
            next = now + FRAME;
        }
        tiling.release(chora_kit::clock::now())?;
        tiling.end_chip(now)?;
        tiling.follow_card(now)?;
        tiling.follow_system(now)?;
        tiling.end_bar_room(now)?;
        tiling.watch_bar(now)?;
    }
}

/// The events that tiling handles.
const EVENTS: [&str; 29] = [
    chora_kit::system::EVENT,
    "voice.state",
    "voice.say",
    "voice.remove",
    "client.connected",
    "client.disconnected",
    "assistant.ready",
    "assistant.chat",
    "assistant.door",
    "surface.created",
    "surface.destroyed",
    "surface.detached",
    "surface.changed",
    "surface.requested",
    "node.requested",
    "output.changed",
    "output.removed",
    "output.pressed",
    "pointer.entered",
    "pointer.left",
    "pointer.pressed",
    "pointer.moved",
    "pointer.released",
    "focus.changed",
    "focus.node",
    "input.button",
    "input.ungrabbed",
    "node.key",
    "effects.dropped",
];

/// Whether tiling acts on an event: not for a key, a press, a drag or a
/// release of `input.inject` unless it takes injected input as the
/// person's.
fn hears(event: &Event, accepts_injected: bool) -> bool {
    chora_kit::runtime::from_person(event, accepts_injected)
}

impl Plugin for Tiling {
    type Action = Action;

    fn runtime(&mut self) -> &mut Runtime<Action> {
        &mut self.rt
    }

    fn event(&mut self, event: Event) -> Result<(), ClientError> {
        if !hears(&event, self.rt.accepts_injected()) {
            return Ok(());
        }
        if matches!(&event, Event::EffectsDropped { client } if client == NAME) {
            return self.effects_dropped();
        }
        self.handle(event)
    }

    fn method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        self.run(method, params)
    }

    fn settings(&mut self) -> Option<&mut dyn Store> {
        Some(&mut self.settings)
    }

    /// Drops the desktop node that tiling holds the keyboard with when the
    /// core does not focus it any more: a click on a layer surface or a
    /// node of another client end it, but a picker over it or a lock
    /// does not (`Focus::refresh_node`, as mc). The key list of tiling
    /// holds the keyboard over the desktop and gives it back when it
    /// hides, so the desktop stays while it shows.
    fn refresh(&mut self) {
        if !self.sheet_open() {
            self.focus.refresh_node(&mut self.rt.conn, NAME);
        }
    }

    fn state(&self) -> Option<Value> {
        Some(self.state_value())
    }

    fn settings_changed(&mut self) -> Result<(), RpcError> {
        self.scheme_news.ask_next();
        self.reconfigure().map_err(RpcError::rejected)
    }

    /// The motion of the windows and dark mode apply at once, or the desktop is asked again while it
    /// is unset; a question on the way may have started before the change,
    /// so its answer is dropped.
    fn system_changed(&mut self) -> Result<(), RpcError> {
        self.theme_query = None;
        self.scheme_news.ask_next();
        self.theme_check = Some(std::time::Instant::now());
        let system = self.settings.value.common.system.clone();
        let old = std::mem::replace(&mut self.wm.config.common.system, system);
        self.effects.set(self.settings.value.kinds());
        self.follow_size(&old).map_err(RpcError::rejected)
    }
}

/// The whole output in scene coordinates, as the default camera shows it.
fn full_area(output: &OutputInfo) -> layout::Rect {
    let ([x, y], [w, h]) = (output.position, output.size);
    [x, y, w, h]
}

impl give::Windows for Tiling {
    fn conn(&mut self) -> &mut chora_kit::conn::Conn {
        &mut self.rt.conn
    }

    fn has(&self, surface: &str) -> bool {
        self.wm.has(surface)
    }

    fn hand(&mut self, surface: &str, to: &str) -> Result<Value, RpcError> {
        Tiling::hand(self, surface, to)
    }

    fn hand_kept(&mut self, surface: &str, to: &str) -> Result<Value, RpcError> {
        Tiling::hand_kept(self, surface, to)
    }
}

/// What tiling does for the actions of every look that it has: a command,
/// a close, the volume, the key list and a give. The rest has no meaning
/// here, and the settings drop its bindings.
impl Host for Tiling {
    type Error = ClientError;

    fn volume(&mut self, change: chora_kit::volume::Change) -> Result<(), ClientError> {
        self.volume.change(change, true);
        Ok(())
    }

    fn keys(&mut self) -> Result<(), ClientError> {
        self.toggle_keys()
    }

    fn shared_settings(&mut self) -> Result<(), ClientError> {
        self.toggle_card()
    }

    fn run(&mut self, command: &str) -> Result<(), ClientError> {
        self.launch(command);
        Ok(())
    }

    fn close(&mut self) -> Result<(), ClientError> {
        let Some(surface) = self.wm.focused().map(String::from) else {
            return Ok(());
        };
        self.apply(vec![Command::Close { surface }])
    }

    fn failed(&mut self, failure: Failure) -> Result<(), ClientError> {
        match failure {
            Failure::NoScript(script) | Failure::NotStarted(script) => {
                crate::log::log_warn!("chora-tiling: {script} did not start");
            }
            Failure::NotGiven { to, why } => {
                crate::log::log_warn!("chora-tiling: give to {to}: {why}");
                self.launch(LOOKS_DOOR);
            }
        }
        Ok(())
    }
}

impl Tiling {
    /// Whether `--output` names outputs and none of them is there: the
    /// plugin then leaves all windows to other window managers.
    fn without_outputs(&self) -> bool {
        self.book.released()
    }

    /// Grabs the keys, then creates the group of tiling and takes the
    /// windows: a chord that comes while the nodes stand and no key is held
    /// has no holder, and the core drops it. The relayout grabs again when
    /// it sets the claim (D55).
    /// The nodes that the core kept over a restart with resume.
    /// Free surfaces, and those the core reserved for tiling, for example
    /// during the grace time of a restart.
    /// The relayout grabs when it sets the claim: with a claim, a
    /// pointer binding can be shared with another window manager (D55).
    fn start(&mut self) -> Result<(), ClientError> {
        self.settings.tell(NAME);
        self.helper.ask(&mut self.rt.conn);
        self.meet_monitors()?;
        for output in self.rt.outputs()? {
            self.wm
                .set_output(&output.name, output.layout_area(), full_area(&output));
            self.book.set_output(&output.name);
        }
        self.grab_all()?;
        let elsewhere = chora_kit::wm::focus::held_by_another_look(&mut self.rt.conn, NAME)?;
        let kept = self.query(&format!("owner:{NAME}"))?;
        if kept.iter().any(|n| n["id"] == NAME) {
            self.restore(&kept);
            self.clear_kept(&kept)?;
        } else {
            let group = Command::Create {
                id: NAME.into(),
                kind: NodeKind::Group,
                parent: ROOT.into(),
                props: PropsUpdate::default(),
            };
            self.call_apply(vec![group])?;
        }
        for node in self.query("kind:surface")? {
            if let (Some(id), None) = (node["id"].as_str(), node["owner"].as_str()) {
                let changes = self.book.claim(id, node["to"].as_str(), None);
                self.settle(changes)?;
            }
        }
        if elsewhere {
            self.focus.lose();
        }
        self.relayout()?;
        self.still = false;
        Ok(())
    }

    /// Rebuilds the model from the meta of the kept nodes
    /// ([`kept`], which reads the keys of before too). A kept
    /// window without meta comes back as a new one.
    pub(crate) fn restore(&mut self, nodes: &[Value]) {
        let kept = kept::read(nodes, NAME, wm::legacy_key);
        let windows: Vec<(String, String)> = (kept.windows.into_iter())
            .map(|(id, mut meta)| (id, meta.remove(WINDOW_KEY).unwrap_or_default()))
            .collect();
        self.keep_nodes(nodes, &windows);
        self.wm.restore(&kept.root, &windows);
        for (id, _) in &windows {
            self.book.keep(id);
            if !self.wm.has(id) {
                self.wm.add_window(id);
            }
        }
    }

    /// Grabs the bindings of the configuration, the give keys, the drag of
    /// the title bars and the swallowed chords. A binding that another
    /// client holds only logs. The pointer buttons and the media keys wait
    /// for the claim, which the relayout sets and grabs for: a button that
    /// tiling held without one would be refused to every other window
    /// manager, for good. Tiling swallows at once, before its first node
    /// exists: a window manager that came earlier lets its swallow go only
    /// when it hears that tiling swallows (D118), so a chord of a look that
    /// joins is never free in between.
    #[allow(clippy::expect_used, reason = "the configuration checks its bindings")]
    fn grab_all(&mut self) -> Result<(), ClientError> {
        let claimed = self.claimed.is_some();
        let bindings = self.wm.config.common.bindings.clone();
        self.rt
            .give_keys(Some(|to| Action::System(System::Give(to.into()))));
        self.rt
            .accept_injected(self.wm.config.common.test_accept_injected_keys);
        for (text, action) in bindings {
            let binding = self
                .wm
                .config
                .binding(&text)
                .expect("the configuration checks its bindings");
            if claimed || !chora_kit::runtime::needs_claim(&binding.to_string()) {
                self.rt.grab(binding, action)?;
            }
        }
        self.rt.grab_give_keys()?;
        let moves = MOVE.parse().expect("move is a binding");
        self.rt.grab(moves, Action::System(System::Drag))?;
        self.rt
            .grab_swallowed(&self.wm.config.modifier, &Action::Look(Own::Swallow))?;
        Ok(())
    }

    /// Applies the settings and grabs their bindings.
    fn reconfigure(&mut self) -> Result<(), ClientError> {
        self.check_shaders()?;
        self.restore_shaders()?;
        self.rt.start_grabs();
        let before = self.colors.clone();
        self.apply_theme(true);
        self.recolor_from = (before != self.colors).then_some(before);
        if self.theme_check.is_some() {
            self.theme_check = Some(std::time::Instant::now());
        }
        self.wm.reconfigure(self.settings.value.clone());
        self.effects.set(self.settings.value.kinds());
        self.grab_all()?;
        self.rt.end_grabs()?;
        self.redraw_sheets()?;
        let done = self.relayout();
        self.recolor_from = None;
        done
    }

    fn query(&mut self, selector: &str) -> Result<Vec<Value>, ClientError> {
        self.rt.conn.call("scene.query", Query::new(selector))
    }

    fn handle(&mut self, event: Event) -> Result<(), ClientError> {
        self.starts.hear(&event);
        if self.helper.hear_asking(&event, &mut self.rt.conn) {
            self.card_follows()?;
        }
        if matches!(&event, Event::Emitted { event, client, .. } if event == "assistant.ready" && client == "assistant")
        {
            self.clear_panel()?;
            return self.name_theme();
        }
        if matches!(&event, Event::ClientDisconnected { name } if name == "assistant") {
            return self.clear_panel();
        }
        if matches!(&event, Event::Emitted { event, client, .. } if event == "assistant.door" && client == "assistant")
        {
            return Ok(());
        }
        if let Event::Emitted {
            event: name,
            client,
            data,
        } = &event
            && name == "assistant.chat"
            && client == "assistant"
        {
            return self.helper_panel(data);
        }
        let done = (self.overlay_event(&event))
            .or_else(|| self.button_event(&event))
            .or_else(|| self.seam_event(&event))
            .or_else(|| self.resize_event(&event));
        match done {
            Some(done) => done,
            None => self.handle_scene(event),
        }
    }

    /// The open helper panel keeps its width: the tiles shrink beside it,
    /// and the width comes back when it closes.
    fn helper_panel(&mut self, data: &Value) -> Result<(), ClientError> {
        let rect: Option<[i32; 4]> = serde_json::from_value(data["rect"].clone())
            .ok()
            .filter(|_| data["open"] == true);
        let output = data["output"].as_str().unwrap_or_default();
        if rect.is_some() && !self.wm.panel_open() {
            self.hide_sheets()?;
        }
        if self.wm.set_panel(output, rect) {
            self.relayout()?;
            return self.redraw_sheets();
        }
        Ok(())
    }

    /// Gives the width of the helper panel back on every output.
    pub(crate) fn clear_panel(&mut self) -> Result<(), ClientError> {
        if self.wm.set_panel("", None) {
            self.relayout()?;
            return self.redraw_sheets();
        }
        Ok(())
    }

    /// A window that follows the pointer.
    ///
    fn handle_scene(&mut self, event: Event) -> Result<(), ClientError> {
        let focus = self.focus.hear(&event).is_some();
        if chora_kit::wm::focus::taken(&event, NAME) {
            self.focus.drop_node();
            return self.hide_sheets();
        }
        if focus || matches!(event, Event::FocusNode { .. }) {
            return Ok(());
        }
        if let Some(changed) = self.follow_pointer(&event) {
            return if changed { self.relayout() } else { Ok(()) };
        }
        match event {
            event if Book::hears(&event) => return self.lifecycle(&event),
            Event::SurfaceChanged {
                surface,
                size: Some(size),
                parent,
                fixed,
                ..
            } => {
                let moves = self.sized(&surface, size, parent.as_deref(), fixed);
                if !moves && !self.held.contains_key(&surface) {
                    return Ok(());
                }
            }
            Event::InputKey {
                binding,
                state: PressState::Pressed,
                .. // injected: the runtime drops an injected binding key unless it accepts them
            } => return self.act(&binding),
            Event::InputKey { .. } => self.wm.switched(), // injected: as above
            Event::InputButton {
                binding,
                state,
                position,
                surface,
                grab,
                .. // injected: hears drops an injected event unless tiling accepts them
            } => {
                self.drag(&binding, state, position, surface);
                self.take_given_drag(grab);
            }
            Event::InputMoved {
                binding, position, .. // injected: hears drops an injected event unless tiling accepts them
            } if self.drag_to(&binding, position) => {}
            Event::SurfaceRequested {
                surface,
                request,
                output,
                asked,
            } => return self.answer_surface(&surface, request, output.as_deref(), asked),
            Event::NodeRequested {
                node, action, args, ..
            } => {
                return self.answer_request(&node, &action, &args);
            }
            _ => return Ok(()),
        }
        self.relayout()
    }

    /// Answers a `surface.requested` of one of the windows.
    fn answer_surface(
        &mut self,
        surface: &str,
        request: SurfaceRequest,
        output: Option<&str>,
        asked: bool,
    ) -> Result<(), ClientError> {
        if !self.wm.has(surface) {
            return Ok(());
        }
        if request == SurfaceRequest::Close {
            return self.apply(vec![Command::Close {
                surface: surface.into(),
            }]);
        }
        if let Some(output) = output.filter(|_| request == SurfaceRequest::Fullscreen) {
            self.wm.goes_to(surface, output);
        }
        if request == SurfaceRequest::Activate && !asked {
            self.wm.wants(surface);
        } else {
            self.wm.request(surface, request);
        }
        self.relayout()
    }

    /// Does what a request of another client asks of one of the windows
    /// (D31). Actions that `answers` does not know stay unanswered.
    fn answer_request(
        &mut self,
        node: &str,
        action: &str,
        args: &Value,
    ) -> Result<(), ClientError> {
        if !self.wm.has(node) {
            return Ok(());
        }
        let before = self.wm.focused().map(String::from);
        let Some(commands) = answers(&mut self.wm, node, action, args) else {
            return Ok(());
        };
        if self.wm.focused() != before.as_deref() {
            self.focus.take();
        }
        if action == "close" {
            return self.apply(commands);
        }
        if !commands.is_empty() {
            let applied = self.apply_report(commands)?;
            if leaves_tiling(applied, action, args) {
                self.forget_window(node, &chora_kit::wm::Why::Detached);
            }
        }
        self.relayout()
    }

    /// Runs an exported method. Everything but `get_layout` and `get_tags` changes
    /// something, relayouts like the matching binding, and answers with
    /// the layout info of the current tag. A failed relayout fails the
    /// method.
    /// A method that moves the focus of tiling takes it back, as a
    /// binding does.
    fn run(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        if method == give::METHOD {
            return self.give(params);
        }
        if method.starts_with("screencast.") {
            return chora_kit::screencast::answer(method);
        }
        if method == chora_kit::clock::METHOD {
            chora_kit::clock::step(params)?;
            self.release(chora_kit::clock::now())
                .map_err(RpcError::rejected)?;
            return Ok(Value::Null);
        }
        if method == "get_tags" {
            let (keys, settings) = (self.keys_open(), self.card_open());
            return Ok(json!({"outputs": self.wm.tags(), "keys": keys, "settings": settings}));
        }
        if method == "show_helper" {
            Host::run(self, chora_kit::launcher::HELPER_PROGRAM).map_err(RpcError::rejected)?;
            return Ok(Value::Null);
        }
        if method == "get_layout" {
            return self.layout_on(params["output"].as_str());
        }
        let before = self.wm.focused().map(String::from);
        let focuses = self.tune(method, params)?;
        if focuses || self.wm.focused() != before.as_deref() {
            self.focus.take();
        }
        let shown = self.relayout().and_then(|()| {
            if method == "next_layout" {
                self.show_chip()
            } else {
                Ok(())
            }
        });
        shown.map_err(RpcError::rejected)?;
        self.layout_info()
    }

    /// Changes what a method other than `window.give` and `get_layout` names.
    /// True when the method focuses a window on its own.
    /// A window that shows nowhere only gets the urgent mark.
    fn tune(&mut self, method: &str, params: Value) -> Result<bool, RpcError> {
        Ok(match method {
            "show_keys" => {
                self.toggle_keys().map_err(RpcError::rejected)?;
                false
            }
            "show_settings" => {
                self.show_settings(params)?;
                false
            }
            "hide_keys" => {
                self.hide_sheets().map_err(RpcError::rejected)?;
                false
            }
            "set_layout" | "next_layout" | "restore_minimized" => {
                self.change_layout(method, params)?;
                false
            }
            chora_kit::launcher::STARTS_HERE | "view_tag" | "move_to_tag" => {
                self.tune_tags(method, params)?;
                false
            }
            "focus" => {
                let ForSurface { surface } = runtime::params(params)?;
                only(self.wm.has(&surface), || {
                    format!("tiling has no window {surface}")
                })?;
                self.wm.focus(&surface);
                self.wm.focused() == Some(surface.as_str())
            }
            "focus_next" => {
                self.wm.focus_next();
                false
            }
            "focus_prev" => {
                self.wm.focus_prev();
                false
            }
            chora_kit::switch::METHOD => {
                let chora_kit::switch::Switch { step } = runtime::params(params)?;
                match step {
                    chora_kit::switch::Step::Next => self.wm.switch_window(1),
                    chora_kit::switch::Step::Previous => self.wm.switch_window(-1),
                    chora_kit::switch::Step::Choose => self.wm.switched(),
                }
                false
            }
            "swap_master" => {
                let ForSurface { surface } = runtime::params(params)?;
                only(self.wm.swap_master(&surface), || {
                    format!("{surface} shows nowhere")
                })?;
                false
            }
            other => {
                return Err(RpcError::method_not_found(format!(
                    "tiling has no method {other}"
                )));
            }
        })
    }

    /// The methods about the tags: which one shows, and on which a window
    /// is or will open.
    fn tune_tags(&mut self, method: &str, params: Value) -> Result<(), RpcError> {
        match method {
            "view_tag" => {
                let ViewTag { tag } = runtime::params(params)?;
                self.check_tag(tag)?;
                self.wm.view_tag(tag);
                Ok(())
            }
            "move_to_tag" => {
                let MoveToTag { surface, tag } = runtime::params(params)?;
                self.check_tag(tag)?;
                only(self.wm.move_to_tag(&surface, tag), || {
                    format!("tiling has no window {surface}")
                })
            }
            _ => {
                let chora_kit::launcher::StartsHere { token } = runtime::params(params)?;
                self.starts_here(&token);
                Ok(())
            }
        }
    }

    /// The events of the key list: `Esc` and a click outside hide it, and
    /// the keys that it takes go nowhere else. `None` for any other event.
    ///
    fn overlay_event(&mut self, event: &Event) -> Option<Result<(), ClientError>> {
        match event {
            Event::NodeKey {
                key,
                state,
                node: _,
                code: _,
                modifiers: _,
                text: _,
                injected: _, // injected: hears drops an injected key unless tiling accepts them
            } => {
                let pressed = *state == PressState::Pressed;
                Some(match key.as_str() {
                    _ if pressed && self.card_open() => self.card_key(key),
                    "Escape" if pressed => self.hide_sheets(),
                    _ => Ok(()),
                })
            }
            Event::PointerPressed { node, position, .. } // injected: as below
                if overlay::is_beside(node) =>
            {
                Some(self.press_beside(node, *position))
            }
            Event::PointerPressed { node, local, .. } // injected: as below
                if self.card_open() && node.starts_with(card::CARD) =>
            {
                Some(self.card_pressed(node, *local, false))
            }
            Event::PointerMoved { node, local, .. } // injected: as below
                if self.card_open() && node.starts_with(card::CARD) =>
            {
                Some(self.card_pressed(node, *local, true))
            }
            Event::PointerPressed { node, .. } // injected: hears drops an injected press unless tiling accepts them
                if self.keys_open() && node.starts_with(keys::KEYS) =>
            {
                Some(Ok(()))
            }
            _ => None,
        }
    }

    /// `set_layout`, `next_layout` and `restore_minimized`.
    fn change_layout(&mut self, method: &str, params: Value) -> Result<(), RpcError> {
        if method == "next_layout" {
            self.wm.act(&Own::NextLayout);
            return Ok(());
        }
        if method == "restore_minimized" {
            self.wm
                .press_output(params["output"].as_str().unwrap_or_default());
            self.wm.act(&Own::RestoreMinimized);
            return Ok(());
        }
        let change: SetLayout = runtime::params(params)?;
        if let Some(layout) = change.layout {
            self.wm.set_layout(layout);
        }
        if let Some(gap) = change.gap {
            self.wm.set_gap(gap);
        }
        Ok(())
    }

    /// A tag number of the configuration.
    fn check_tag(&self, tag: usize) -> Result<(), RpcError> {
        if (1..=self.wm.config.tags).contains(&tag) {
            return Ok(());
        }
        Err(RpcError::invalid_params(format!("no tag {tag}")))
    }

    /// The watchdog of the core removed the meshes: the effects end.
    #[allow(clippy::unnecessary_wraps, reason = "an event handler")]
    fn effects_dropped(&mut self) -> Result<(), ClientError> {
        self.effects.dropped();
        self.dropped = true;
        self.bent.clear();
        Ok(())
    }

    /// Moves the effects one frame forward. A window sits where the last
    /// transaction put it, else where the effects last bent it.
    fn frame(&mut self, now: std::time::Instant) -> Result<(), ClientError> {
        let (sent, wm, bent) = (&self.sent, &self.wm, &self.bent);
        let frame = self.effects.tick(now, |id| {
            let window = wm.windows.iter().find(|w| w.id == id)?;
            let kept = bent.get(id)?;
            let placement = sent.get(id);
            let origin = placement.and_then(|p| p.at);
            let size = placement.and_then(|p| p.size).or(window.size);
            Some(Target {
                node: id.into(),
                origin: origin.map_or(kept.origin, |at| at.map(f64::from)),
                size: size.map_or(kept.size, |size| size.map(f64::from)),
                set_size: false,
            })
        });
        let effects = &self.effects;
        self.bent.retain(|id, _| effects.wobbles(id));
        if frame.commands.is_empty() {
            return Ok(());
        }
        self.apply(frame.commands)
    }

    fn act(&mut self, binding: &str) -> Result<(), ClientError> {
        let Some(action) = self.rt.action(binding).cloned() else {
            return Ok(());
        };
        match action {
            Action::System(system) => perform(self, &system),
            Action::Look(Own::Swallow) => self.hint_unbound(binding),
            Action::Look(own) => self.turn(&own),
        }
    }

    /// Does an action of tiling: a change of the windows, the layouts or
    /// the tags.
    /// A binding that moves the focus of tiling takes it back.
    /// The same path as the method `settings.reload`.
    fn turn(&mut self, action: &Own) -> Result<(), ClientError> {
        let before = self.wm.focused().map(String::from);
        let effect = self.wm.act(action);
        if self.wm.focused() != before.as_deref() {
            self.focus.take();
        }
        let layout_key = matches!(action, Own::NextLayout | Own::PreviousLayout);
        match effect {
            Some(Effect::Relayout) if layout_key => {
                self.relayout()?;
                self.show_chip()
            }
            Some(Effect::Relayout) => self.relayout(),
            Some(Effect::Reload) => {
                match runtime::reload_settings(self) {
                    Ok(_) => self.dismiss_reload_notice(),
                    Err(err) => {
                        crate::log::log_warn!("chora-tiling: {}", err.message);
                        self.tell_reload_failed(&err.message);
                    }
                }
                Ok(())
            }
            None => Ok(()),
        }
    }

    /// Passes a surface that the core reserved for tiling on to other
    /// window managers while tiling has no output: it takes it and lets
    /// it go at once, without `to`.
    fn pass_on_reserved(&mut self, surface: &str) -> Result<(), ClientError> {
        let reserved = self
            .query(&format!("id:{surface}"))?
            .iter()
            .any(|node| node["to"] == NAME);
        if !reserved {
            return Ok(());
        }
        self.apply(pass_on(surface, NAME))
    }
}

/// Whether a rect `[x, y, w, h]` holds a point.
fn inside([x, y, w, h]: [f64; 4], [px, py]: [f64; 2]) -> bool {
    (x..x + w).contains(&px) && (y..y + h).contains(&py)
}

/// Fails the method unless the model accepted it.
fn only(ok: bool, err: impl FnOnce() -> String) -> Result<(), RpcError> {
    ok.then_some(()).ok_or_else(|| RpcError::rejected(err()))
}

#[cfg(test)]
mod tests {
    use crate::{
        commands::{changes, styled, taken},
        dress::Dress,
        wm::{Mark, States},
    };
    use std::path::Path;

    use chora_kit::testing::{FakeCore, Log};

    use super::*;

    /// rtd3-1: the pid is the only input of the name, and one process has one
    /// pid, so two real connects of one machine cannot be made in a test; the
    /// pure name function is the guard against a constant name.
    #[test]
    fn two_launches_of_one_machine_connect_under_different_names() {
        let (a, b) = (crate::launch_name(1), crate::launch_name(2));
        assert_ne!(a, b);
        assert!(a.starts_with("chora-tiling.launch") && b.starts_with("chora-tiling.launch"));
    }

    /// A tiling on a fake core that answers every request, `input.grab`
    /// with its binding, and keeps the names of the methods called.
    pub(crate) fn on_fake_core(tag: &str) -> (Tiling, Log) {
        on_fake_core_with(tag, &[])
    }

    /// A tiling on a fake core as [`on_fake_core`], with the effects
    /// `effects`. The windows of these cells are not in the scene: the fake
    /// core takes the commands as they come, and the test reads them.
    fn on_fake_core_with(tag: &str, effects: &[chora_kit::effects::Kind]) -> (Tiling, Log) {
        let dir = chora_kit::testing::TempDir::new(&format!("chora-tiling-{tag}")).keep();
        std::fs::create_dir_all(&dir).unwrap();
        let core = FakeCore::start();
        core.respond(|method, _| (method == "scene.apply").then_some(Value::Null));
        let methods = core.record(|method, params| Some(format!("{method} {params}")));
        (tiling_on(core.runtime(NAME), &dir, effects), methods)
    }

    /// A chord that arrives while the group of tiling stands and no key is
    /// held has no holder, and the core drops it (sh-44, sh-47: the gates
    /// take the nodes of the owner for the start). So tiling holds its keys
    /// before its first node exists.
    #[test]
    fn tiling_holds_its_keys_before_its_first_node_exists() {
        let dir = chora_kit::testing::TempDir::new("chora-tiling-grabs-first").keep();
        std::fs::create_dir_all(&dir).unwrap();
        let core = FakeCore::start().selecting();
        let calls = core.record(|method, params| match method {
            "input.grab" => Some("grab".to_owned()),
            "scene.apply" if params.to_string().contains("\"create\"") => Some("create".to_owned()),
            _ => None,
        });
        let mut tiling = tiling_on(core.runtime(NAME), &dir, &[]);
        tiling.start().unwrap();
        let calls = calls.lock().unwrap().clone();
        let grab = calls.iter().position(|m| m == "grab");
        let create = calls.iter().position(|m| m == "create");
        assert!(
            grab.is_some() && create.is_some(),
            "tiling grabs and builds: {calls:?}"
        );
        assert!(
            grab < create,
            "the first node exists before the first key is held: {:?}",
            &calls[..calls.len().min(4)]
        );
    }

    /// A tiling on the runtime `rt`, with its settings file in `dir`.
    pub(crate) fn tiling_on(
        rt: Runtime<Action>,
        dir: &Path,
        effects: &[chora_kit::effects::Kind],
    ) -> Tiling {
        let file = dir.join("chora-tiling.yaml");
        let mut settings = settings::File::<Config>::load(file, config::DEFAULT).unwrap();
        settings.value.effects = effects.to_vec();
        Tiling {
            rt,
            wm: Wm::new(settings.value.clone()),
            book: crate::lifecycle::book(false),
            settings,
            ignore: Vec::new(),
            sent: HashMap::new(),
            held: HashMap::new(),
            order: Vec::new(),
            focus: Focus::default(),
            saved: HashMap::new(),
            claimed: None,
            dragged: None,
            resize: None,
            gripped: None,
            closed: None,
            seams: seam::Seams::default(),
            springs: None,
            effects: Driver::new(effects),
            bent: HashMap::new(),
            meshes: Vec::new(),
            volume: chora_kit::volume::Mixer::new(NAME),
            groups: HashSet::new(),
            stale: Vec::new(),
            leaving: HashMap::new(),
            snapshots: snapshots::Snapshots::default(),
            border: None,
            shadow: None,
            dropped: false,
            last_tag: 0,
            starts: chora_kit::wm::Starts::default(),
            panel: overlay::PanelNews::default(),
            scheme_news: overlay::SchemeNews::default(),
            bar_room: bar_room::BarRoom::default(),
            still: true,
            open: chora_kit::wm::open::Open::default(),
            helper: chora_kit::helper::Helper::default(),
            chip_until: None,
            card: None,
            sheet_on: String::new(),
            hinted: None,
            reload_notice: None,
            colors: theme::Colors::of(theme::Scheme::Ink),
            recolor_from: None,
            scheme: theme::Scheme::Ink,
            bar_reads: (None, 100),
            theme_check: None,
            system: None,
            theme_query: None,
            ask_system: || None,
        }
    }

    /// Presses on a window, moves the pointer through the points and lets
    /// go at the last.
    fn drag(tiling: &mut Tiling, surface: &str, points: &[[f64; 2]]) {
        let press = |state, position: [f64; 2]| Event::InputButton {
            binding: give::MOVE.into(),
            state,
            position,
            output: "X".into(),
            local: position,
            surface: Some(surface.into()),
            grab: None,
            injected: false,
        };
        let moved = |position: [f64; 2]| Event::InputMoved {
            binding: give::MOVE.into(),
            position,
            output: "X".into(),
            local: position,
            injected: false,
        };
        tiling.event(press(PressState::Pressed, points[0])).unwrap();
        for point in &points[1..] {
            tiling.event(moved(*point)).unwrap();
        }
        let last = points[points.len() - 1];
        tiling.event(press(PressState::Released, last)).unwrap();
    }

    /// Drags a floating window of 40 by 20 from its place to another and
    /// lets go; the transactions that tiling sent are the answer.
    fn drag_a_floating_window(tiling: &mut Tiling, methods: &Log) -> String {
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        tiling.wm.add_window("s1");
        tiling.book.keep("s1");
        tiling.wm.act(&Own::ToggleFloating);
        assert!(tiling.wm.set_size("s1", [40, 20]));
        tiling.relayout().unwrap();
        drag(
            tiling,
            "s1",
            &[[190.0, 150.0], [230.0, 170.0], [260.0, 190.0]],
        );
        methods.lock().unwrap().join("\n")
    }

    /// The commands of the transactions that tiling sent, in order.
    fn sent_commands(methods: &Log) -> Vec<Value> {
        let calls = methods.lock().unwrap().clone();
        let applies = calls.iter().filter_map(|m| m.strip_prefix("scene.apply "));
        applies
            .flat_map(|params| {
                let params: Value = serde_json::from_str(params).unwrap();
                params["commands"].as_array().cloned().unwrap_or_default()
            })
            .collect()
    }

    /// The updates of a node that set a mesh with points.
    fn bends(methods: &Log, node: &str) -> usize {
        let meshes = sent_commands(methods);
        let bent = |c: &&Value| {
            let update = &c["update"];
            update["id"] == node
                && update["props"]["mesh"]["points"]
                    .as_array()
                    .is_some_and(|p| !p.is_empty())
        };
        meshes.iter().filter(bent).count()
    }

    /// The updates of a node that remove its mesh.
    fn unbends(methods: &Log, node: &str) -> usize {
        let unmesh = |c: &&Value| {
            let update = &c["update"];
            update["id"] == node
                && update["props"]["mesh"].is_object()
                && update["props"]["mesh"]["points"]
                    .as_array()
                    .is_none_or(Vec::is_empty)
        };
        sent_commands(methods).iter().filter(unmesh).count()
    }

    fn settle(tiling: &mut Tiling) {
        let mut now = std::time::Instant::now();
        for _ in 0..600 {
            now += std::time::Duration::from_millis(16);
            tiling.frame(now).unwrap();
            if !tiling.effects.animating() {
                return;
            }
        }
    }

    const WOBBLY: [chora_kit::effects::Kind; 1] = [chora_kit::effects::Kind::Wobbly];

    #[test]
    fn get_layout_names_the_keys_as_the_key_list_does() {
        let (mut tiling, _) = on_fake_core("layout-keys");
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        let keys = tiling.run("get_layout", json!({})).unwrap()["keys"].clone();
        let wanted =
            json!({"next_layout": "Super+Shift+Space", "restore_minimized": "Super+Ctrl+N"});
        assert_eq!(keys, wanted);
        let bindings = &mut tiling.wm.config.common.bindings;
        bindings.retain(|_, act| *act != Action::Look(Own::NextLayout));
        let keys = tiling.run("get_layout", json!({})).unwrap()["keys"].clone();
        assert_eq!(keys["next_layout"], Value::Null);
    }

    #[test]
    fn get_layout_answers_the_gaps_in_use() {
        let (mut tiling, _) = on_fake_core("gaps");
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        let info = tiling.run("get_layout", json!({})).unwrap();
        assert_eq!(
            (info["gap_outer"].as_i64(), info["gap_inner"].as_i64()),
            (Some(12), Some(12))
        );
        let info = tiling.run("set_layout", json!({"gap": 3})).unwrap();
        assert_eq!(
            (info["gap_outer"].as_i64(), info["gap_inner"].as_i64()),
            (Some(3), Some(6))
        );
        assert_eq!(info["gap"], 3);
    }

    #[test]
    fn the_panel_hears_of_tags_and_layouts_only_when_they_change() {
        let (mut tiling, _) = on_fake_core("bar-changes");
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        assert!(tiling.bar_changed(), "the first state");
        assert!(!tiling.bar_changed(), "nothing changed");
        tiling.wm.add_window("w");
        assert!(tiling.bar_changed(), "the tag is occupied");
        assert!(!tiling.bar_changed());
        tiling.run("next_layout", json!({})).unwrap();
        assert!(tiling.bar_changed(), "a new layout");
        tiling.run("set_layout", json!({"gap": 5})).unwrap();
        assert!(!tiling.bar_changed(), "a gap is no concern of the panel");
    }

    #[test]
    fn the_loop_does_not_wait_for_the_system() {
        let (mut tiling, _) = on_fake_core("slow-system");
        tiling.ask_system = || {
            std::thread::sleep(std::time::Duration::from_millis(1500));
            Some(theme::Scheme::Paper)
        };
        let now = std::time::Instant::now();
        tiling.theme_check = Some(now);
        tiling.follow_system(now).unwrap();
        assert!(now.elapsed() < std::time::Duration::from_millis(300));
        assert!(tiling.theme_query.is_some(), "the question is out");
        assert_eq!(tiling.system, None);
        assert!(
            tiling.theme_check.is_some_and(|at| at > now),
            "the loop looks again soon"
        );
        tiling.follow_system(std::time::Instant::now()).unwrap();
        assert!(tiling.theme_query.is_some(), "still no answer");
    }

    #[test]
    fn the_method_next_layout_goes_to_the_next_layout() {
        let (mut tiling, _) = on_fake_core("next-layout");
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        let first = tiling.run("get_layout", json!({})).unwrap();
        assert_eq!(first["layout"], "tile");
        let next = tiling.run("next_layout", json!({})).unwrap();
        assert_eq!(next["layout"], "tile_left");
    }

    #[test]
    fn the_method_restore_minimized_shows_the_hidden_window_of_its_output() {
        let (mut tiling, _) = on_fake_core("restore");
        for (name, x) in [("X", 0), ("Y", 400)] {
            let area = [x, 0, 400, 300];
            tiling.wm.set_output(name, area, area);
            tiling.wm.press_output(name);
            tiling.wm.add_window(&format!("on {name}"));
            tiling.wm.act(&Own::Minimize);
        }
        let hidden = |tiling: &mut Tiling, output: &str| {
            let info = tiling.run("get_layout", json!({"output": output}));
            info.unwrap()["minimized"].as_u64()
        };
        let output = json!({"output": "X"});
        tiling.run("restore_minimized", output.clone()).unwrap();
        assert_eq!(tiling.wm.focused(), Some("on X"));
        assert_eq!(hidden(&mut tiling, "X"), Some(0));
        assert_eq!(hidden(&mut tiling, "Y"), Some(1));
        let info = tiling.run("restore_minimized", output).unwrap();
        assert_eq!(info["layout"], "tile", "none is hidden: nothing changes");
    }

    #[test]
    fn a_tiling_window_wobbles_with_the_opt_in() {
        let (mut tiling, methods) = on_fake_core_with("wobble", &WOBBLY);
        drag_a_floating_window(&mut tiling, &methods);
        assert!(bends(&methods, "s1") > 0, "the dragged node bends");
        assert!(tiling.effects.animating(), "and shakes after the release");
    }

    #[test]
    fn the_frames_stop_when_the_window_settles() {
        let (mut tiling, methods) = on_fake_core_with("settles", &WOBBLY);
        drag_a_floating_window(&mut tiling, &methods);
        settle(&mut tiling);
        assert!(!tiling.effects.animating());
        assert_eq!(unbends(&methods, "s1"), 1, "one unmesh at the end");
    }

    #[test]
    fn a_rejected_transaction_in_a_wobble_leaves_no_mesh_behind() {
        let (mut tiling, methods) = on_fake_core_with("rejected", &WOBBLY);
        drag_a_floating_window(&mut tiling, &methods);
        tiling.forget();
        settle(&mut tiling);
        assert_eq!(unbends(&methods, "s1"), 1, "the window is flat again");
    }

    #[test]
    fn a_window_closed_in_a_wobble_ends_it() {
        let (mut tiling, methods) = on_fake_core_with("closed", &WOBBLY);
        drag_a_floating_window(&mut tiling, &methods);
        let gone = Event::SurfaceDestroyed {
            surface: "s1".into(),
        };
        tiling.event(gone).unwrap();
        assert!(!tiling.effects.animating());
        let before = sent_commands(&methods).len();
        tiling.frame(std::time::Instant::now()).unwrap();
        assert_eq!(sent_commands(&methods).len(), before, "nothing to send");
    }

    #[test]
    fn a_tiled_window_never_wobbles() {
        let (mut tiling, methods) = on_fake_core_with("tiled", &WOBBLY);
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        tiling.wm.add_window("s1");
        tiling.relayout().unwrap();
        drag(&mut tiling, "s1", &[[190.0, 150.0], [230.0, 170.0]]);
        assert!(!tiling.effects.animating());
        assert_eq!(bends(&methods, "s1"), 0);
    }

    #[test]
    fn a_window_loses_its_mesh_before_the_hand_over() {
        let (mut tiling, methods) = on_fake_core_with("hand", &WOBBLY);
        drag_a_floating_window(&mut tiling, &methods);
        tiling.hand("s1", "other").unwrap();
        let sent = sent_commands(&methods);
        let position = |wanted: &dyn Fn(&Value) -> bool| sent.iter().position(wanted).unwrap();
        let unmesh = position(&|c| {
            c["update"]["id"] == "s1"
                && c["update"]["props"]["mesh"]["points"]
                    .as_array()
                    .is_none_or(Vec::is_empty)
                && c["update"]["props"]["mesh"].is_object()
        });
        let give = position(&|c| c["remove"]["to"] == "other");
        assert!(unmesh < give, "the mesh goes before the window");
        assert!(!tiling.effects.animating());
    }

    #[test]
    fn the_watchdog_of_the_core_ends_the_wobble() {
        let (mut tiling, methods) = on_fake_core_with("dropped", &WOBBLY);
        drag_a_floating_window(&mut tiling, &methods);
        assert!(super::EVENTS.contains(&"effects.dropped"));
        let dropped = Event::EffectsDropped {
            client: NAME.into(),
        };
        tiling.event(dropped).unwrap();
        assert!(!tiling.effects.animating());
    }

    #[test]
    fn a_new_press_lets_go_of_the_window_before() {
        let (mut tiling, methods) = on_fake_core_with("twice", &WOBBLY);
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        for id in ["s1", "s2"] {
            tiling.wm.add_window(id);
            tiling.wm.act(&Own::ToggleFloating);
            assert!(tiling.wm.set_size(id, [40, 20]));
        }
        tiling.relayout().unwrap();
        let press = |surface: &str, position: [f64; 2]| Event::InputButton {
            binding: give::MOVE.into(),
            state: PressState::Pressed,
            position,
            output: "X".into(),
            local: position,
            surface: Some(surface.into()),
            grab: None,
            injected: false,
        };
        let moved = Event::InputMoved {
            binding: give::MOVE.into(),
            position: [230.0, 170.0],
            output: "X".into(),
            local: [230.0, 170.0],
            injected: false,
        };
        tiling.event(press("s1", [190.0, 150.0])).unwrap();
        tiling.event(moved).unwrap();
        tiling.event(press("s2", [50.0, 50.0])).unwrap();
        settle(&mut tiling);
        assert!(bends(&methods, "s1") > 0);
        assert!(!tiling.effects.animating(), "s1 shakes to its end");
    }

    /// tiling with the floating window s1 of 40 by 20 on the output X.
    fn with_a_floating_window(tag: &str) -> (Tiling, Log) {
        let (mut tiling, methods) = on_fake_core_with(tag, &WOBBLY);
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        tiling.wm.add_window("s1");
        tiling.wm.act(&Own::ToggleFloating);
        assert!(tiling.wm.set_size("s1", [40, 20]));
        tiling.relayout().unwrap();
        (tiling, methods)
    }

    /// The press of `move` on s1, with the drag of another window manager
    /// when `grab` has one, and a move of the pointer.
    fn press_and_move(tiling: &mut Tiling, grab: Option<chora_scene::GivenGrab>) {
        let press = Event::InputButton {
            binding: give::MOVE.into(),
            state: PressState::Pressed,
            position: [190.0, 150.0],
            output: "X".into(),
            local: [190.0, 150.0],
            surface: Some("s1".into()),
            grab,
            injected: false,
        };
        let moved = Event::InputMoved {
            binding: give::MOVE.into(),
            position: [230.0, 170.0],
            output: "X".into(),
            local: [230.0, 170.0],
            injected: false,
        };
        tiling.event(press).unwrap();
        tiling.event(moved).unwrap();
    }

    /// E3: `window.give` with `grab` sends the remove and the `give_grab` in
    /// one transaction, with the springs of the wobble, and tiling drags
    /// no more.
    #[test]
    fn a_give_with_the_drag_sends_the_springs_and_ends_the_drag() {
        let (mut tiling, methods) = with_a_floating_window("give-drag");
        tiling.book.keep("s1");
        press_and_move(&mut tiling, None);
        let give = json!({"surface": "s1", "to": "xp", "grab": {"point": [5.0, 5.0]}});
        tiling.method(give::METHOD, give).unwrap();
        let sent = sent_commands(&methods);
        let at = (sent.iter().position(|c| c.get("give_grab").is_some())).expect("a give_grab");
        assert_eq!(sent[at - 1]["remove"], json!({"id": "s1", "to": "xp"}));
        let grab = &sent[at]["give_grab"];
        assert_eq!(grab["to"], "xp");
        assert_eq!(grab["point"], json!([5.0, 5.0]));
        let offsets = grab["wobble"]["offsets"].as_array();
        assert_eq!(offsets.map(Vec::len), Some(16), "{grab}");
        assert!(tiling.dragged.is_none());
    }

    /// I12 (WM5): the held window lies on top of the order of tiling while
    /// the person drags it, also below a window that was raised later.
    #[test]
    fn the_held_window_lies_on_top_while_it_is_dragged() {
        let (mut tiling, _methods) = with_a_floating_window("held-on-top");
        tiling.wm.add_window("s2");
        tiling.wm.act(&Own::ToggleFloating);
        assert!(tiling.wm.set_size("s2", [40, 20]));
        tiling.relayout().unwrap();
        assert_eq!(tiling.order.last().map(String::as_str), Some("s2"));
        press_and_move(&mut tiling, None);
        assert_eq!(
            tiling.dragged.as_ref().map(|(id, _)| id.as_str()),
            Some("s1")
        );
        tiling.relayout().unwrap();
        assert_eq!(
            tiling.order.last().map(String::as_str),
            Some("s1"),
            "{:?}",
            tiling.order
        );
    }

    /// I12 (WM5 r2): the press of a drag raises the window as a click does,
    /// so it stays on top after the release, also over a window that was
    /// raised later.
    #[test]
    fn a_dragged_window_stays_on_top_after_the_release() {
        let (mut tiling, _methods) = with_a_floating_window("held-release");
        tiling.wm.add_window("s2");
        tiling.wm.act(&Own::ToggleFloating);
        assert!(tiling.wm.set_size("s2", [40, 20]));
        tiling.relayout().unwrap();
        assert_eq!(tiling.order.last().map(String::as_str), Some("s2"));
        drag(&mut tiling, "s1", &[[190.0, 150.0], [230.0, 170.0]]);
        tiling.relayout().unwrap();
        assert!(tiling.dragged.is_none());
        assert_eq!(
            tiling.order.last().map(String::as_str),
            Some("s1"),
            "{:?}",
            tiling.order
        );
    }

    /// I12 (WM5 r2): `state.get` names the dragged window as `held`, as the
    /// acts read it, with a floating window under another one. The state
    /// goes to the file of `CHORA_STATE_DUMP` for the cell of the acts.
    #[test]
    fn state_get_names_the_dragged_window_as_held() {
        let (mut tiling, _methods) = with_a_floating_window("held-state");
        tiling.wm.add_window("s2");
        tiling.wm.act(&Own::ToggleFloating);
        assert!(tiling.wm.set_size("s2", [40, 20]));
        tiling.relayout().unwrap();
        press_and_move(&mut tiling, None);
        tiling.relayout().unwrap();
        let state = tiling.state_value();
        if let Some(path) = std::env::var_os("CHORA_STATE_DUMP") {
            std::fs::write(path, state.to_string()).unwrap();
        }
        let held: Vec<&str> = state["windows"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|w| w["held"] == json!(true))
            .filter_map(|w| w["surface"].as_str())
            .collect();
        assert_eq!(held, ["s1"], "{state}");
    }

    /// E3: the press of `move` that comes with a window and its drag puts
    /// the named point of the window under the pointer, and the window
    /// wobbles on from the springs of the giver.
    #[test]
    fn a_given_drag_goes_on_at_its_point_with_its_springs() {
        let (mut tiling, methods) = with_a_floating_window("given-drag");
        let pulled = json!({"offsets": vec![[4.0, 0.0, 0.0]; 16], "velocity": vec![[0.0; 3]; 16]});
        let grab = chora_scene::GivenGrab {
            point: [7.0, 9.0],
            velocity: [0.0; 2],
            wobble: Some(pulled),
        };
        press_and_move(&mut tiling, Some(grab));
        assert_eq!(tiling.dragged, Some(("s1".into(), [7.0, 9.0])));
        let far = chora_scene::GivenGrab {
            point: [900.0, -5.0],
            velocity: [0.0; 2],
            wobble: None,
        };
        press_and_move(&mut tiling, Some(far));
        let held = tiling.dragged.clone().map(|(_, point)| point);
        assert_eq!(held, Some([40.0, 0.0]), "inside the window of 40 by 20");
        assert!(tiling.springs.is_none(), "the first move took the springs");
        assert!(bends(&methods, "s1") > 0);
    }

    #[test]
    fn a_manager_without_the_opt_in_sends_no_mesh() {
        let (mut tiling, methods) = on_fake_core("flat");
        let sent = drag_a_floating_window(&mut tiling, &methods);
        assert!(sent.contains("scene.apply"), "the window moved: {sent}");
        assert!(!sent.contains("\"mesh\""), "{sent}");
    }

    /// With `--output X` before X exists, the grab of a pointer binding
    /// that another window manager holds fails; tiling grabs again once
    /// its claim appears (2.7).
    #[test]
    fn tiling_grabs_again_when_its_claim_appears() {
        let (mut tiling, methods) = on_fake_core("regrab");
        let grabs = || {
            methods
                .lock()
                .unwrap()
                .iter()
                .filter(|m| m.starts_with("input.grab"))
                .count()
        };
        tiling.relayout().unwrap();
        assert_eq!(grabs(), 0, "no output, no claim");
        tiling.wm.set_output("X", [0, 0, 100, 60], [0, 0, 100, 80]);
        tiling.relayout().unwrap();
        assert!(tiling.claimed.is_some());
        assert!(grabs() > 0, "the claim came, and tiling grabbed");
        let before = grabs();
        tiling.relayout().unwrap();
        assert_eq!(grabs(), before, "only when the claim appears");
    }

    /// The core shares a pointer button only between window managers with a
    /// claim: one that tiling took before its own was refused to xp beside
    /// it, which then had no drag for the whole session.
    #[test]
    fn tiling_takes_no_pointer_button_before_its_claim() {
        let (mut tiling, _methods) = on_fake_core("button-claim");
        tiling.grab_all().unwrap();
        assert!(tiling.rt.action("Super+Return").is_some());
        assert!(tiling.rt.action("Super+BTN_LEFT").is_none(), "no claim yet");
        tiling.wm.set_output("X", [0, 0, 100, 60], [0, 0, 100, 80]);
        tiling.relayout().unwrap();
        assert!(tiling.rt.action("Super+BTN_LEFT").is_some());
    }

    /// New settings and a new claim change the grabs. A binding that
    /// stays is never free in between, where its key would reach a
    /// window: tiling lets no binding go that it grabs again.
    #[test]
    fn a_change_of_the_grabs_keeps_the_bindings_that_stay() {
        let (mut tiling, methods) = on_fake_core("kept-grabs");
        let ungrabs = || {
            let seen = methods.lock().unwrap();
            let gone = seen.iter().filter(|m| m.starts_with("input.ungrab"));
            gone.cloned().collect::<Vec<_>>()
        };
        tiling.wm.set_output("X", [0, 0, 100, 60], [0, 0, 100, 80]);
        tiling.relayout().unwrap();
        assert!(tiling.rt.action("Super+Return").is_some());
        assert_eq!(ungrabs(), [""; 0], "the claim came");
        tiling.reconfigure().unwrap();
        assert_eq!(ungrabs(), [""; 0], "the same settings again");
        assert!(tiling.rt.action("Super+Return").is_some());
    }

    #[test]
    fn a_window_passed_on_is_free_for_any_window_manager() {
        assert!(matches!(
            &pass_on("s1", NAME)[..],
            [
                Command::Attach { surface, parent },
                Command::Remove { id, to: None },
            ] if surface == "s1" && parent == NAME && id == "s1"
        ));
    }

    #[test]
    fn a_move_drags_the_window_that_asked_for_it() {
        let under = || Some("s2".to_owned());
        let ours = |id: &str| id != "x";
        assert_eq!(taken(Some("s1".into()), ours, under).as_deref(), Some("s1"));
        assert_eq!(taken(Some("x".into()), ours, under), None);
        assert_eq!(taken(None, ours, under).as_deref(), Some("s2"));
    }

    /// chora-xp takes the focus: a relayout, even with a new focus of
    /// tiling, as after a window exits, sends nothing.
    /// The pointer on s3 takes it back, though tiling sent s3 before.
    /// The core confirms the focus of tiling.
    #[test]
    fn a_relayout_takes_no_focus_from_another_window_manager() {
        let mut shown = Focus::default();
        assert!(shown.sends(Some("s3")));
        shown.sent(Some("s3".into()));
        assert!(!shown.sends(Some("s3")));
        shown.moved(Some("s1"));
        assert!(!shown.sends(Some("s3")));
        assert!(!shown.sends(Some("s4")));
        shown.take();
        assert!(shown.sends(Some("s3")));
        shown.sent(Some("s3".into()));
        shown.moved(Some("s3"));
        assert!(!shown.lost && !shown.sends(Some("s3")));
    }

    /// The window that tiling hands away leaves the keyboard to its
    /// receiver: tiling sends no focus in the relayout that follows, which
    /// would empty or move the focus that the receiver set.
    #[test]
    fn a_handed_window_leaves_the_focus_to_its_receiver() {
        let (mut tiling, methods) = on_fake_core("handed");
        tiling.wm.set_output("A", [0, 0, 100, 60], [0, 0, 100, 80]);
        tiling.wm.add_window("s1");
        tiling.book.keep("s1");
        tiling.relayout().unwrap();
        let before = methods.lock().unwrap().len();
        tiling.hand("s1", "xp").unwrap();
        let after = methods.lock().unwrap().split_off(before);
        assert!(
            !after.is_empty(),
            "the hand and the relayout reach the core"
        );
        assert!(
            after.iter().all(|call| !call.contains("\"focus\"")),
            "tiling sent a focus after the hand: {after:?}"
        );
    }

    /// A tiling on output A (0..100) beside xp, whose claim is `xp_claim`;
    /// the windows `ids` open on A, the last has the keyboard. The core
    /// refuses a give to `gone`.
    fn beside_xp(tag: &str, xp_claim: [f64; 4], ids: &[&str]) -> (Tiling, Log) {
        let (tiling, methods, _) = beside_xp_desk(tag, xp_claim, ids);
        (tiling, methods)
    }

    /// The core knows the windows `ids`.
    fn with_surfaces(core: &FakeCore, ids: &[&str]) {
        let model = core.model();
        for id in ids {
            let info = chora_scene::SurfaceInfo::default();
            model.lock().unwrap().scene.add_surface(id, info);
        }
    }

    /// [`beside_xp`], and whether the scene of the core focuses the
    /// desktop of tiling, its root node, as `scene.query` of `id:tiling`
    /// with the filter `focused` answers it; at first it does not.
    fn beside_xp_desk(
        tag: &str,
        xp_claim: [f64; 4],
        ids: &[&str],
    ) -> (Tiling, Log, std::sync::Arc<std::sync::atomic::AtomicBool>) {
        use std::sync::{
            Arc,
            atomic::{AtomicBool, Ordering},
        };
        let dir = chora_kit::testing::TempDir::new(&format!("chora-tiling-{tag}")).keep();
        std::fs::create_dir_all(&dir).unwrap();
        let core = FakeCore::start();
        with_surfaces(&core, ids);
        core.respond(|method, params| {
            let refused = params.to_string().contains(r#""to":"gone""#);
            (method == "scene.apply" && !refused).then_some(Value::Null)
        });
        let desk = Arc::new(AtomicBool::new(false));
        let focused_desk = Arc::clone(&desk);
        core.respond(move |method, params| {
            let asks = method == "scene.query" && params["selector"] == format!("id:{NAME}");
            let node = json!({"id": NAME, "kind": "group", "owner": NAME});
            asks.then(|| {
                let focused = focused_desk.load(Ordering::SeqCst);
                if focused { json!([node]) } else { json!([]) }
            })
        });
        let xp = chora_scene::Node {
            id: "xp".into(),
            kind: chora_scene::NodeKind::Group,
            owner: Some("xp".into()),
            parent: Some(chora_scene::ROOT.into()),
            children: Vec::new(),
            props: chora_scene::Props {
                claim: Some(xp_claim),
                ..chora_scene::Props::default()
            },
            surface: None,
            to: None,
        };
        let claim = json!([xp]);
        let mut held = chora_scene::Node {
            kind: chora_scene::NodeKind::Surface,
            owner: Some(NAME.into()),
            props: chora_scene::Props::default(),
            ..xp
        };
        held.id = ids.last().copied().unwrap_or_default().into();
        let focused = json!([held]);
        core.respond(
            move |method, params| match (method, params["selector"].as_str()) {
                ("scene.query", Some("*")) => Some(claim.clone()),
                ("scene.query", Some("kind:surface")) => Some(focused.clone()),
                _ => None,
            },
        );
        let methods = core.record(|method, params| Some(format!("{method} {params}")));
        let mut tiling = tiling_on(core.runtime(NAME), &dir, &[]);
        tiling.wm.set_output("A", [0, 0, 100, 60], [0, 0, 100, 80]);
        for id in ids {
            tiling.wm.add_window(id);
            tiling.book.keep(id);
        }
        tiling.relayout().unwrap();
        (tiling, methods, desk)
    }

    /// The commands that tiling sent from the call `from` on.
    fn commands_from(methods: &Log, from: usize) -> Vec<Value> {
        let calls = methods.lock().unwrap().clone();
        (calls[from..].iter())
            .filter_map(|m| m.strip_prefix("scene.apply "))
            .flat_map(|params| {
                let params: Value = serde_json::from_str(params).unwrap();
                params["commands"].as_array().cloned().unwrap_or_default()
            })
            .collect()
    }

    /// `window.give` of `surface` to xp with `stay`, as `give.sh` of the
    /// Looks door calls it.
    fn stay(tiling: &mut Tiling, surface: &str) {
        let params = json!({"surface": surface, "to": "xp", "stay": true});
        tiling.give(params).unwrap();
    }

    /// The holder that `state.get` of tiling tells: the runtime calls
    /// `refresh` before it answers.
    fn holder(tiling: &mut Tiling) -> chora_kit::wm::state::Focus {
        use chora_kit::runtime::Plugin as _;
        tiling.refresh();
        tiling.focus.state(NAME, |s| tiling.wm.has(s))
    }

    /// D119, ti-57: a window that goes to xp on another output leaves the
    /// keyboard with tiling, where the person looks: the window focused
    /// before it gets it, before the window goes, so that xp sees another
    /// holder when the window comes.
    #[test]
    fn a_window_handed_to_a_look_on_another_output_leaves_the_keyboard_with_tiling() {
        let (mut tiling, methods) =
            beside_xp("keep-next", [100.0, 0.0, 100.0, 80.0], &["s1", "s2"]);
        assert_eq!(tiling.focus.surface.as_deref(), Some("s2"));
        let from = methods.lock().unwrap().len();
        stay(&mut tiling, "s2");
        let sent = commands_from(&methods, from);
        let at = |wanted: &dyn Fn(&Value) -> bool| sent.iter().position(wanted);
        let give =
            at(&|c| c["remove"]["id"] == "s2" && c["remove"]["to"] == "xp").expect("the give");
        let kept = at(&|c| c["focus"]["surface"] == "s1");
        assert!(
            kept.is_some_and(|k| k < give),
            "s1 takes the keyboard before s2 goes: {sent:?}"
        );
        let held = holder(&mut tiling);
        assert_eq!(
            (held.holder.as_deref(), held.surface.as_deref()),
            (Some(NAME), Some("s1")),
            "holder after the move"
        );
    }

    /// The last window of tiling goes to xp on another output: tiling
    /// holds the keyboard with its own desktop, the root of its nodes.
    #[test]
    fn the_last_window_handed_to_another_output_leaves_the_keyboard_with_the_desktop() {
        use std::sync::atomic::Ordering;
        let (mut tiling, methods, desk) =
            beside_xp_desk("keep-desk", [100.0, 0.0, 100.0, 80.0], &["s1"]);
        desk.store(true, Ordering::SeqCst);
        let from = methods.lock().unwrap().len();
        stay(&mut tiling, "s1");
        let sent = commands_from(&methods, from);
        let at = |wanted: &dyn Fn(&Value) -> bool| sent.iter().position(wanted);
        let give = at(&|c| c["remove"]["id"] == "s1").expect("the give");
        let kept = at(&|c| c["focus_node"]["node"] == NAME);
        assert!(
            kept.is_some_and(|k| k < give),
            "the desktop takes the keyboard before s1 goes: {sent:?}"
        );
        let held = holder(&mut tiling);
        assert_eq!((held.holder.as_deref(), held.surface), (Some(NAME), None));
        tiling.toggle_keys().unwrap();
        desk.store(false, Ordering::SeqCst);
        let open = holder(&mut tiling).holder;
        assert_eq!(open.as_deref(), Some(NAME), "the key list holds it");
        desk.store(true, Ordering::SeqCst);
        let from = methods.lock().unwrap().len();
        tiling.hide_sheets().unwrap();
        let back = commands_from(&methods, from);
        assert!(
            back.iter().any(|c| c["focus_node"]["node"] == NAME),
            "the key list gives the keyboard back to the desktop: {back:?}"
        );
        desk.store(false, Ordering::SeqCst);
        tiling
            .event(Event::FocusNode {
                node: None,
                owner: None,
            })
            .unwrap();
        assert_eq!(
            holder(&mut tiling).holder,
            None,
            "a click elsewhere took the keyboard from the desktop"
        );
    }

    /// tiling-focus r4 (ti-57, ricer run 2 of p2-r12): the picker of the
    /// Looks door, opened again on the empty desktop, is a layer surface
    /// that takes the keyboard exclusively. The core then tells
    /// `focus.node` without a node, but its scene still focuses the
    /// desktop of tiling under the picker, and tells it again when Escape
    /// closes the picker: tiling says that it holds the keyboard all the
    /// while, and after Super+2 and Super+1 (I3, L3).
    #[test]
    fn the_desktop_holds_the_keyboard_under_and_after_the_picker() {
        use std::sync::atomic::Ordering;
        let (mut tiling, methods, desk) =
            beside_xp_desk("picker", [100.0, 0.0, 100.0, 80.0], &["s1"]);
        stay(&mut tiling, "s1");
        assert!(
            commands_from(&methods, 0)
                .iter()
                .any(|c| c["focus_node"]["node"] == NAME),
            "the desktop took the keyboard"
        );
        desk.store(true, Ordering::SeqCst);
        let held = holder(&mut tiling);
        assert_eq!((held.holder.as_deref(), held.surface), (Some(NAME), None));
        let told = |node: Option<&str>| Event::FocusNode {
            node: node.map(String::from),
            owner: node.map(String::from),
        };
        tiling.event(told(None)).unwrap();
        let held = holder(&mut tiling);
        assert_eq!(held.holder.as_deref(), Some(NAME), "under the picker");
        tiling.event(told(Some(NAME))).unwrap();
        let held = holder(&mut tiling);
        assert_eq!(held.holder.as_deref(), Some(NAME), "after Escape");
        for tag in [2, 1] {
            tiling.turn(&Own::ViewTag(tag)).unwrap();
            let held = holder(&mut tiling);
            assert_eq!(held.holder.as_deref(), Some(NAME), "after Super+{tag}");
        }
    }

    /// rtf1-1: the give key Super+Alt+2 is a give of the person, as the
    /// row of the Looks door: the window goes to xp on another output and
    /// the keyboard stays with tiling, on the window focused before it.
    #[test]
    fn the_give_key_leaves_the_keyboard_with_tiling() {
        let (mut tiling, methods) = beside_xp("key-keep", [100.0, 0.0, 100.0, 80.0], &["s1", "s2"]);
        let from = methods.lock().unwrap().len();
        give::focused(&mut tiling, "xp").unwrap();
        let sent = commands_from(&methods, from);
        let at = |wanted: &dyn Fn(&Value) -> bool| sent.iter().position(wanted);
        let give = at(&|c| c["remove"]["id"] == "s2").expect("the give");
        let kept = at(&|c| c["focus"]["surface"] == "s1");
        assert!(
            kept.is_some_and(|k| k < give),
            "s1 takes the keyboard before s2 goes: {sent:?}"
        );
        let held = holder(&mut tiling);
        assert_eq!(
            (held.holder.as_deref(), held.surface.as_deref()),
            (Some(NAME), Some("s1")),
            "holder after the give key"
        );
    }

    /// rtf1-2: a window that xp gives to tiling while a window of xp or
    /// the desktop of xp holds the keyboard (the person moved it from a
    /// row of xp on another output) comes without the keyboard: tiling
    /// sends no focus for it, and the keyboard stays with xp.
    #[test]
    fn a_window_given_in_while_xp_holds_the_keyboard_comes_without_it() {
        let focus = chora_kit::testing::focus_changed;
        let desk = Event::FocusNode {
            node: Some("xp".into()),
            owner: Some("xp".into()),
        };
        let xp_holds = [
            vec![focus(Some("x1"))],
            vec![focus(Some("x1")), focus(None), desk],
        ];
        for (n, held) in xp_holds.into_iter().enumerate() {
            let tag = format!("given-in-{n}");
            let (mut tiling, methods) = beside_xp(&tag, [100.0, 0.0, 100.0, 80.0], &["s1"]);
            for event in held {
                tiling.event(event).unwrap();
            }
            let from = methods.lock().unwrap().len();
            tiling
                .event(Event::SurfaceDetached {
                    surface: "s5".into(),
                })
                .unwrap();
            assert!(tiling.wm.has("s5"), "tiling took the window");
            let sent = commands_from(&methods, from);
            assert!(
                sent.iter().all(|c| c.get("focus").is_none()),
                "tiling focused a window given in while xp holds the keyboard: {sent:?}"
            );
            assert_eq!(
                holder(&mut tiling).holder,
                None,
                "tiling holds the keyboard"
            );
        }
    }

    /// rtf1-4: a give of the person that the core refuses leaves the
    /// window with tiling, and it takes the keyboard back from the window
    /// that kept it.
    #[test]
    fn a_refused_give_of_the_person_gives_the_keyboard_back() {
        let (mut tiling, methods) =
            beside_xp("keep-back", [100.0, 0.0, 100.0, 80.0], &["s1", "s2"]);
        let from = methods.lock().unwrap().len();
        let params = json!({"surface": "s2", "to": "gone", "stay": true});
        assert!(tiling.give(params).is_err(), "the core refuses the give");
        let sent = commands_from(&methods, from);
        let focus: Vec<&Value> = sent.iter().filter_map(|c| c.get("focus")).collect();
        assert_eq!(
            focus.first().map(|f| &f["surface"]),
            Some(&json!("s1")),
            "{sent:?}"
        );
        assert_eq!(
            focus.last().map(|f| &f["surface"]),
            Some(&json!("s2")),
            "{sent:?}"
        );
        assert!(tiling.wm.has("s2"), "s2 stays with tiling");
        assert_eq!(holder(&mut tiling).surface.as_deref(), Some("s2"));
    }

    /// A give without `stay` (automation, the voice, MCP) leaves the
    /// keyboard to the receiver, also on another output (D55).
    #[test]
    fn a_give_without_stay_leaves_the_keyboard_to_the_receiver() {
        let (mut tiling, methods) = beside_xp("no-stay", [100.0, 0.0, 100.0, 80.0], &["s1", "s2"]);
        let from = methods.lock().unwrap().len();
        tiling.hand("s2", "xp").unwrap();
        let sent = commands_from(&methods, from);
        assert!(
            sent.iter()
                .all(|c| c.get("focus").is_none() && c.get("focus_node").is_none()),
            "tiling sent a focus: {sent:?}"
        );
    }

    /// A receiver whose claim lies on the output of the window gets the
    /// keyboard with it, as before: tiling sends no focus.
    #[test]
    fn a_window_handed_to_a_look_on_the_same_output_takes_the_keyboard_along() {
        let (mut tiling, methods) = beside_xp("follow", [20.0, 0.0, 60.0, 80.0], &["s1", "s2"]);
        let from = methods.lock().unwrap().len();
        stay(&mut tiling, "s2");
        let sent = commands_from(&methods, from);
        assert!(
            sent.iter()
                .all(|c| c.get("focus").is_none() && c.get("focus_node").is_none()),
            "tiling sent a focus: {sent:?}"
        );
    }

    /// The focused window of tiling exits: the core empties the focus.
    /// Another window manager still takes it with its own window.
    #[test]
    fn a_focus_emptied_by_a_closed_window_is_no_loss() {
        let mut shown = Focus::default();
        shown.sent(Some("s3".into()));
        shown.moved(None);
        assert!(!shown.lost, "an empty focus is not another owner");
        assert!(shown.sends(Some("s4")), "the next window gets the focus");
        shown.moved(Some("s9"));
        assert!(shown.lost && !shown.sends(Some("s4")));
    }

    /// The policy of tiling (`kit::wm::focus`): after the focused window
    /// goes, the window focused before it gets the keyboard.
    #[test]
    fn the_window_focused_before_gets_the_keyboard_after_a_close() {
        let (mut tiling, _) = on_fake_core("after");
        tiling.wm.set_output("A", [0, 0, 100, 60], [0, 0, 100, 80]);
        tiling.wm.add_window("s1");
        tiling.wm.add_window("s2");
        tiling.relayout().unwrap();
        assert_eq!(tiling.focus.surface.as_deref(), Some("s2"));
        tiling.forget_window("s2", &chora_kit::wm::Why::Destroyed);
        assert_eq!(tiling.focus.surface.as_deref(), Some("s1"));
        assert!(tiling.focus.sends(Some("s1")), "the next relayout sends it");
    }

    /// A press on a window took the focus, and Escape hid the key list,
    /// from `input.inject` and without a person (review security a r2,
    /// MINOR 5).
    type Make = fn(bool) -> Event;

    #[test]
    fn an_injected_press_or_key_does_nothing_in_tiling() {
        let press = |injected| Event::PointerPressed {
            node: "s1".into(),
            button: 272,
            position: [0.0; 2],
            local: [0.0; 2],
            modifiers: Vec::new(),
            injected,
        };
        let escape = |injected| Event::NodeKey {
            node: "tiling-keys".into(),
            key: "Escape".into(),
            code: 1,
            state: PressState::Pressed,
            modifiers: Vec::new(),
            text: None,
            injected,
        };
        let makers: [(&str, Make); 2] = [("a press", press), ("Escape", escape)];
        for (name, make) in makers {
            assert!(hears(&make(false), false), "{name} of the person");
            assert!(!hears(&make(true), false), "{name} injected");
            assert!(hears(&make(true), true), "{name} injected in a test");
        }
    }

    /// An event as the core sends it, so that a test names the field
    /// `injected` of an event that the type does not carry yet.
    fn wire(event: Value) -> Event {
        serde_json::from_value(event).expect("an event of the core")
    }

    #[test]
    fn an_injected_pointer_move_does_not_move_the_focus_with_follow_mouse() {
        let (mut tiling, _methods) = on_fake_core("injected-follow");
        tiling.rt.pin_accepts_injected(false);
        assert_eq!(tiling.wm.config.focus, config::Focus::FollowMouse);
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        tiling.wm.add_window("s1");
        tiling.wm.add_window("s2");
        tiling.wm.focus("s1");
        let entered = |injected| {
            wire(
                json!({"event": "pointer.entered", "node": "s2", "moved": true,
                "injected": injected}),
            )
        };
        tiling.event(entered(true)).unwrap();
        assert_eq!(tiling.wm.focused(), Some("s1"), "an injected entry");
        tiling.event(entered(false)).unwrap();
        assert_eq!(tiling.wm.focused(), Some("s2"), "the person's entry");
        tiling.wm.focus("s1");
        tiling.rt.pin_accepts_injected(true);
        tiling.event(entered(true)).unwrap();
        assert_eq!(
            tiling.wm.focused(),
            Some("s2"),
            "an injected entry in a test"
        );
    }

    /// Tiling with two monitors, X and Y to the right of it.
    fn on_two_outputs(tag: &str) -> Tiling {
        let (mut tiling, _methods) = on_fake_core(tag);
        for (name, x) in [("X", 0), ("Y", 400)] {
            let area = [x, 0, 400, 300];
            tiling.wm.set_output(name, area, area);
        }
        tiling.rt.pin_accepts_injected(false);
        tiling
    }

    fn press_on(tiling: &mut Tiling, output: &str, injected: bool) {
        let event = json!({"event": "output.pressed", "output": output, "injected": injected});
        tiling.event(wire(event)).unwrap();
    }

    /// A click on the empty desktop of a monitor or on its bar.
    #[test]
    fn a_press_on_an_output_makes_it_the_current_one() {
        let mut tiling = on_two_outputs("press-output");
        for (output, injected, current) in [
            ("Y", true, 0),
            ("Y", false, 1),
            ("Z", false, 1),
            ("X", false, 0),
        ] {
            press_on(&mut tiling, output, injected);
            let tags = tiling.wm.tags();
            assert!(tags[current].focused, "{output} {injected}");
        }
    }

    #[test]
    fn a_tag_a_layout_and_a_window_go_to_the_output_of_the_press() {
        let mut tiling = on_two_outputs("press-window");
        press_on(&mut tiling, "Y", false);
        tiling.run("view_tag", json!({"tag": 2})).unwrap();
        tiling.run("set_layout", json!({"layout": "max"})).unwrap();
        tiling.wm.add_window("s2");
        let tags = tiling.wm.tags();
        assert_eq!([tags[0].tags[0].shown, tags[1].tags[1].shown], [true; 2]);
        let placed = tiling.wm.arrange().into_iter().find(|p| p.id == "s2");
        assert!(placed.and_then(|p| p.at).unwrap()[0] >= 400);
        for (output, layout) in [("X", "tile"), ("Y", "max"), ("Z", "max")] {
            let answer = tiling.run("get_layout", json!({"output": output}));
            assert_eq!(answer.unwrap()["layout"], layout, "{output}");
        }
        assert!(tiling.wm.tags()[1].focused, "a question moves nothing");
    }

    #[test]
    fn an_injected_press_and_an_injected_drag_move_nothing_in_tiling() {
        let (mut tiling, methods) = on_fake_core("injected-press");
        tiling.grab_all().unwrap();
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        tiling.wm.add_window("s1");
        tiling.wm.add_window("s2");
        tiling.wm.focus("s1");
        let send = |tiling: &mut Tiling, event: Value| {
            tiling.rt.pin_accepts_injected(false);
            tiling.event(wire(event)).unwrap();
        };
        let press = |injected| {
            json!({"event": "pointer.pressed", "node": "s2", "button": 272,
                "position": [10.0, 10.0], "injected": injected})
        };
        send(&mut tiling, press(true));
        assert_eq!(tiling.wm.focused(), Some("s1"), "an injected press");
        send(&mut tiling, press(false));
        assert_eq!(tiling.wm.focused(), Some("s2"), "the press of the person");
        let grab = |injected| {
            json!({"event": "input.button", "binding": give::MOVE, "state": "pressed",
                "position": [10.0, 10.0], "output": "X", "local": [10.0, 10.0],
                "surface": "s2", "injected": injected})
        };
        let moved = |injected| {
            json!({"event": "input.moved", "binding": give::MOVE, "position": [90.0, 90.0],
                "output": "X", "local": [90.0, 90.0], "injected": injected})
        };
        tiling.wm.act(&Own::ToggleFloating);
        tiling.relayout().unwrap();
        send(&mut tiling, grab(false));
        assert!(
            tiling.dragged.is_some(),
            "the press of the person starts a drag"
        );
        let before = methods.lock().unwrap().len();
        send(&mut tiling, moved(true));
        assert_eq!(methods.lock().unwrap().len(), before, "an injected move");
        send(&mut tiling, moved(false));
        assert!(
            methods.lock().unwrap().len() > before,
            "the move of the person"
        );
    }

    /// The words of the hint chips that tiling drew so far.
    fn hints_shown(methods: &Log) -> Vec<String> {
        let chips = sent_commands(methods).into_iter().map(|c| c.to_string());
        chips
            .filter(|c| c.contains("tiling-chip-word") && c.contains("does nothing here"))
            .collect()
    }

    /// A tiling with one output and its grabs, as a person starts it.
    fn tiling_with_grabs(tag: &str) -> (Tiling, Log) {
        let (mut tiling, methods) = on_fake_core(tag);
        tiling.grab_all().unwrap();
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        tiling.wm.add_window("s1");
        (tiling, methods)
    }

    #[test]
    fn an_unbound_chord_shows_the_hint_on_the_chip_ti_56() {
        let (mut tiling, methods) = tiling_with_grabs("stray-hint");
        tiling.act("Super+q").unwrap();
        let hints = hints_shown(&methods);
        assert_eq!(hints.len(), 1, "{hints:?}");
        assert!(
            hints[0].contains("Super+Q does nothing here. Super+? shows all keys."),
            "{hints:?}"
        );
        assert!(tiling.chip_until.is_some(), "the chip has a time to go");
    }

    /// rpt3-1: the chip spells the chord as the key list does: Super first,
    /// the keys of the keyboard and not their names in the core.
    #[test]
    fn the_hint_spells_the_chord_as_the_key_list_does_rpt3_1() {
        for (pressed, spelled) in [
            ("Alt+Super+x", "Super+Alt+X does nothing here."),
            ("Super+bracketleft", "Super+[ does nothing here."),
            (
                "Ctrl+Shift+Super+Next",
                "Super+Ctrl+Shift+Page Down does nothing here.",
            ),
            (
                "Ctrl+Alt+Shift+Super+Prior",
                "Super+Ctrl+Alt+Shift+Page Up does nothing here.",
            ),
        ] {
            let (mut tiling, methods) = tiling_with_grabs("stray-spelled");
            tiling.act(pressed).unwrap();
            let hints = hints_shown(&methods);
            assert_eq!(hints.len(), 1, "{pressed}: {hints:?}");
            assert!(hints[0].contains(spelled), "{pressed}: {hints:?}");
        }
    }

    /// rtd1-3: the hint names the help key that the person bound.
    #[test]
    fn the_hint_names_a_rebound_help_key_rtd1_3() {
        let (mut tiling, methods) = tiling_with_grabs("stray-rebound");
        let keys = Action::System(System::Keys);
        let config = &mut tiling.wm.config.common;
        config
            .bindings
            .retain(|text, action| *action != keys || text == "MOD+slash");
        tiling.act("Super+q").unwrap();
        let hints = hints_shown(&methods);
        assert_eq!(hints.len(), 1, "{hints:?}");
        assert!(hints[0].contains("Super+/ shows all keys."), "{hints:?}");
    }

    /// rtd1-3: with no key bound to the key list the hint does not name
    /// Super+?, which would be a swallowed chord itself.
    #[test]
    fn the_hint_names_no_help_key_when_none_is_bound_rtd1_3() {
        let (mut tiling, methods) = tiling_with_grabs("stray-no-help");
        let keys = Action::System(System::Keys);
        tiling
            .wm
            .config
            .common
            .bindings
            .retain(|_, action| *action != keys);
        tiling.act("Super+q").unwrap();
        let hints = hints_shown(&methods);
        assert_eq!(hints.len(), 1, "{hints:?}");
        assert!(hints[0].contains("Super+Q does nothing here."), "{hints:?}");
        assert!(!hints[0].contains("Super+?"), "{hints:?}");
        assert!(!hints[0].contains("shows all keys"), "{hints:?}");
    }

    #[test]
    fn the_hint_shows_7_seconds_after_the_key_and_is_gone_at_9_ti_56() {
        let (mut tiling, _methods) = tiling_with_grabs("stray-long");
        let key = std::time::Instant::now();
        tiling.act("Super+q").unwrap();
        tiling
            .end_chip(key + std::time::Duration::from_secs(7))
            .unwrap();
        assert!(
            tiling.chip_until.is_some(),
            "the hint is gone 7 s after the key"
        );
        tiling
            .end_chip(key + std::time::Duration::from_secs(9))
            .unwrap();
        assert!(
            tiling.chip_until.is_none(),
            "the hint still shows 9 s after the key"
        );
    }

    #[test]
    fn a_second_unbound_chord_within_ten_seconds_shows_no_hint_ti_56() {
        let (mut tiling, methods) = tiling_with_grabs("stray-twice");
        tiling.act("Super+q").unwrap();
        tiling.act("Super+x").unwrap();
        assert_eq!(hints_shown(&methods).len(), 1, "once in ten seconds");
    }

    /// Super+Return with the key list open: the terminal has the keyboard,
    /// so the list goes, which Escape would not reach.
    #[test]
    fn a_sheet_goes_when_a_window_takes_the_keyboard() {
        let (mut tiling, _methods) = tiling_with_grabs("sheet-goes");
        tiling.toggle_keys().unwrap();
        tiling
            .event(chora_kit::testing::focus_changed(None))
            .unwrap();
        assert!(tiling.sheet_open(), "no window took the keyboard");
        tiling
            .event(chora_kit::testing::focus_changed(Some("s1")))
            .unwrap();
        assert!(!tiling.sheet_open());
        tiling.toggle_keys().unwrap();
        let (node, owner) = (Some("xp-keys".into()), Some("xp".into()));
        tiling.event(Event::FocusNode { node, owner }).unwrap();
        assert!(!tiling.sheet_open(), "another look took it");
    }

    #[test]
    fn an_unbound_chord_shows_no_hint_while_the_key_list_shows_ti_56() {
        let (mut tiling, methods) = tiling_with_grabs("stray-keys");
        tiling.toggle_keys().unwrap();
        assert!(tiling.keys_open());
        tiling.act("Super+q").unwrap();
        assert_eq!(hints_shown(&methods), Vec::<String>::new());
    }

    /// rth-4: with no notification server a failed reload still shows its
    /// reason, on the chip of tiling.
    #[test]
    fn a_failed_reload_without_a_notice_server_shows_the_reason_on_the_chip() {
        let (mut tiling, methods) = tiling_with_grabs("reload-chip");
        tiling.tell_reload_failed("/x/chora-tiling.yaml: simple key expected ':' at line 24");
        let chips: Vec<String> = sent_commands(&methods)
            .iter()
            .map(ToString::to_string)
            .filter(|c| c.contains("tiling-chip-word") && c.contains("chora-tiling.yaml"))
            .collect();
        assert_eq!(chips.len(), 1, "{chips:?}");
        assert!(chips[0].contains("Settings not applied"), "{chips:?}");
        assert!(tiling.chip_until.is_some(), "the chip has a time to go");
    }

    #[test]
    fn an_injected_button_grab_drags_no_window_in_tiling() {
        let (mut tiling, _methods) = on_fake_core("injected-grab");
        tiling.grab_all().unwrap();
        tiling.rt.pin_accepts_injected(false);
        tiling
            .wm
            .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
        tiling.wm.add_window("s1");
        let press = |injected| {
            wire(
                json!({"event": "input.button", "binding": give::MOVE, "state": "pressed",
                "position": [10.0, 10.0], "output": "X", "local": [10.0, 10.0],
                "surface": "s1", "injected": injected}),
            )
        };
        let send = |tiling: &mut Tiling, accepts, injected| {
            tiling.rt.pin_accepts_injected(accepts);
            tiling.event(press(injected)).unwrap();
        };
        send(&mut tiling, false, false);
        assert!(tiling.dragged.is_some(), "the person's press");
        tiling.dragged = None;
        send(&mut tiling, false, true);
        assert_eq!(tiling.dragged, None, "an injected press");
        send(&mut tiling, true, true);
        assert!(tiling.dragged.is_some(), "an injected press in a test");
    }

    fn panel_data(open: bool, rect: &Value) -> Event {
        Event::Emitted {
            event: "assistant.chat".into(),
            client: "assistant".into(),
            data: serde_json::json!({"output": "A", "open": open, "rect": rect}),
        }
    }

    /// A tiling with one output whose panel is open.
    fn with_open_panel(tag: &str) -> Tiling {
        let (mut tiling, _) = on_fake_core_with(tag, &[]);
        tiling.wm.set_output("A", [0, 0, 100, 60], [0, 0, 100, 80]);
        tiling
            .handle(panel_data(true, &serde_json::json!([60, 0, 40, 60])))
            .unwrap();
        tiling
    }

    #[test]
    fn a_null_rect_or_a_closed_chat_gives_the_panel_back() {
        let mut tiling = with_open_panel("panel-null");
        assert!(!tiling.wm.set_panel("A", Some([60, 0, 40, 60])), "open");
        tiling.handle(panel_data(true, &Value::Null)).unwrap();
        assert!(!tiling.wm.set_panel("A", None), "null rect cleared it");
        tiling
            .handle(panel_data(true, &serde_json::json!([60, 0, 40, 60])))
            .unwrap();
        tiling
            .handle(panel_data(false, &serde_json::json!([60, 0, 40, 60])))
            .unwrap();
        assert!(!tiling.wm.set_panel("A", None), "open false cleared it");
    }

    #[test]
    fn the_panel_goes_with_the_assistant() {
        let gone = Event::ClientDisconnected {
            name: "assistant".into(),
        };
        let ready = Event::Emitted {
            event: "assistant.ready".into(),
            client: "assistant".into(),
            data: Value::Null,
        };
        for (tag, event) in [("panel-gone", gone), ("panel-ready", ready)] {
            let mut tiling = with_open_panel(tag);
            tiling.handle(event).unwrap();
            assert!(!tiling.wm.set_panel("A", None), "{tag}: still reserved");
        }
    }

    /// The client that the child of [`the_assistant_door_signals_the_bar_rtmr1_2`]
    /// hears `assistant.door` from.
    const DOOR_FROM: &str = "CHORA_TEST_DOOR_FROM";

    /// Makes a fifo `name` in `dir`.
    fn fifo(dir: &Path, name: &str) -> PathBuf {
        let path = dir.join(name);
        let made = std::process::Command::new("mkfifo").arg(&path).status();
        assert!(made.unwrap().success());
        path
    }

    /// A stand-in of waybar for a runtime directory `runtime`, which writes
    /// `door` for each SIGRTMIN+2, `looks` for each SIGRTMIN+4 and `end` for
    /// each SIGRTMIN+6 to the fifo
    /// `lines`, and `up` once its traps stand.
    fn bar_stand_in(dir: &Path, runtime: &Path, lines: &Path) -> std::process::Child {
        let hold = fifo(dir, "hold");
        let script = dir.join("waybar");
        std::fs::write(
            &script,
            format!(
                "trap '' RTMIN+1\ntrap 'echo door >{0}' RTMIN+2\ntrap 'echo looks >{0}' RTMIN+4\n\
                 trap 'echo end >{0}' RTMIN+6\n\
                 exec 3<>{1}\necho up >{0}\nwhile :; do read -r -u 3 -t 30 _; done\n",
                lines.display(),
                hold.display()
            ),
        )
        .unwrap();
        let bar = std::process::Command::new("bash")
            .arg(&script)
            .spawn()
            .unwrap();
        std::fs::write(
            runtime.join("chora-tiling").join("waybar.pid"),
            bar.id().to_string(),
        )
        .unwrap();
        bar
    }

    /// Runs the tiling of this test binary in a child process with the
    /// runtime directory `runtime`, which hears `assistant.door` from
    /// `client`.
    fn hear_door_from(client: &str, runtime: &Path) {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::the_assistant_door_signals_the_bar_rtmr1_2",
                "--test-threads=1",
            ])
            .env(DOOR_FROM, client)
            .env(chora_scene::paths::RUNTIME_ENV, runtime)
            .status()
            .unwrap();
        assert!(status.success(), "the child of {client} failed");
    }

    /// The event that a child of the test hears: `NAME comes`, `NAME goes`,
    /// or the `assistant.door` of the client `NAME`.
    fn heard(what: String) -> Event {
        match what.split_once(' ') {
            Some((name, "goes")) => Event::ClientDisconnected { name: name.into() },
            Some((name, _)) => Event::ClientConnected { name: name.into() },
            None => Event::Emitted {
                event: "assistant.door".into(),
                client: what,
                data: Value::Null,
            },
        }
    }

    /// rtmr1-2: an `assistant.door` of the assistant makes tiling send
    /// SIGRTMIN+2 to the panel (the helper word asks again at once, so that
    /// the bar word cannot drift from the chat header, rpt3-2); the same
    /// event of another client sends nothing. A stand-in of waybar in the
    /// runtime directory of the test writes a line for each signal to a
    /// fifo; the child test process that is tiling hears the event, and the
    /// parent ends with SIGRTMIN+6, which a pending SIGRTMIN+2 precedes. The
    /// assistant that goes signals the door too, and a look that comes the
    /// Looks word (SIGRTMIN+4), as their modules ask only every 30 seconds.
    #[test]
    fn the_assistant_door_signals_the_bar_rtmr1_2() {
        use std::{io::BufRead as _, os::unix::fs::PermissionsExt as _};
        if let Ok(client) = std::env::var(DOOR_FROM) {
            let (mut tiling, _) = on_fake_core("door-signal");
            tiling.hear(heard(client)).unwrap();
            return;
        }
        let dir = chora_kit::testing::TempDir::new("chora-door-signal").keep();
        let runtime = dir.join("runtime");
        std::fs::create_dir_all(runtime.join("chora-tiling")).unwrap();
        for private in [&dir, &runtime, &runtime.join("chora-tiling")] {
            std::fs::set_permissions(private, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
        let lines = fifo(&dir, "lines");
        let open = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .open(&lines)
            .unwrap();
        let mut bar = bar_stand_in(&dir, &runtime, &lines);
        let mut reader = std::io::BufReader::new(open);
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        assert_eq!(line.trim(), "up");
        let mut said = |client: &str| -> Vec<String> {
            hear_door_from(client, &runtime);
            let pid = bar.id().to_string();
            let end = std::process::Command::new("kill")
                .args(["-s", "RTMIN+6", &pid])
                .status();
            assert!(end.unwrap().success());
            let mut got = Vec::new();
            while got.last().map(String::as_str) != Some("end") {
                line.clear();
                reader.read_line(&mut line).unwrap();
                got.push(line.trim().to_owned());
            }
            got
        };
        let other = said("other");
        let assistant = said("assistant");
        let gone = said("assistant goes");
        let look = said("xp comes");
        let stranger = said("choractl comes");
        let _ = bar.kill();
        let _ = bar.wait();
        assert_eq!(other, ["end"], "another client signalled the bar");
        assert_eq!(gone, ["door", "end"], "the assistant that went");
        assert_eq!(look, ["looks", "end"], "a look that came");
        assert_eq!(stranger, ["end"], "a program that is no look");
        assert_eq!(
            assistant,
            ["door", "end"],
            "the door of the assistant did not signal the bar"
        );
    }

    fn tiler(windows: &[&str]) -> Wm {
        let mut wm = Wm::new(settings::parse(crate::config::DEFAULT).unwrap());
        wm.set_output("A", [0, 0, 100, 60], [0, 0, 100, 80]);
        for id in windows {
            wm.add_window(id);
        }
        wm
    }

    #[test]
    fn tiling_answers_a_requested_focus_with_the_model() {
        let mut tiler = tiler(&["s1", "s2"]);
        let commands = answers(&mut tiler, "s1", "focus", &Value::Null).expect("focus answers");
        assert_eq!(commands, Vec::<Command>::new());
        assert_eq!(tiler.focused(), Some("s1"));
    }

    #[test]
    fn tiling_answers_a_requested_move_and_close() {
        let mut tiler = tiler(&["s1"]);
        let args = serde_json::json!({"parent": "other", "index": 2});
        let commands = answers(&mut tiler, "s1", "move", &args).expect("move answers");
        assert!(
            matches!(&commands[..], [Command::Move { id, parent, index }]
                if id == "s1" && parent.as_deref() == Some("other") && *index == Some(2))
        );
        let closed = answers(&mut tiler, "s1", "close", &Value::Null).expect("close answers");
        assert!(
            matches!(&closed[..], [Command::Close { surface }] if surface == "s1"),
            "{closed:?}"
        );
    }

    #[test]
    fn a_window_leaves_tiling_only_after_an_applied_move() {
        let to = |parent| serde_json::json!({"parent": parent});
        assert!(leaves_tiling(true, "move", &to("other")));
        assert!(
            !leaves_tiling(true, "move", &to(NAME)),
            "a move inside tiling keeps the window"
        );
        assert!(
            !leaves_tiling(false, "move", &to("other")),
            "a rejected move keeps the window managed"
        );
        assert!(!leaves_tiling(true, "focus", &to("other")));
    }

    #[test]
    fn a_new_window_gets_the_style_of_the_settings() {
        let mut style = settings::parse::<Config>(config::DEFAULT).unwrap().style;
        style.opacity = 0.5;
        assert!(matches!(
            styled(&style, "s1"),
            Command::Update { id, props }
                if id == "s1" && props.opacity == Some(0.5) && props.effects == Some(Vec::new())
        ));
    }

    /// The book passes a requested look through (D58, cells in
    /// lifecycle.rs); a relayout sends no look to the window, so it keeps it
    /// (the group of the window carries the opacity 1 of a jump and is not
    /// the window).
    #[test]
    fn a_requested_look_stays_across_a_relayout() {
        let mut tiler = tiler(&["s1"]);
        let args = serde_json::json!({"opacity": 0.5});
        assert!(answers(&mut tiler, "s1", "update", &args).is_none());
        let placed = Placement {
            id: "s1".into(),
            at: Some([0, 0]),
            size: Some([10, 10]),
            states: States::default(),
            radius: 0,
            frame: [10, 10],
            border: 0,
            mark: Mark::Line,
            room: None,
        };
        assert!(
            changes(None, &placed, &Dress::default())
                .iter()
                .all(|c| !matches!(c,
            Command::Update { id, props }
                if id == "s1" && (props.opacity.is_some() || props.effects.is_some())))
        );
    }

    #[test]
    fn a_requested_resize_stays_unanswered() {
        let mut tiler = tiler(&["s1"]);
        assert!(answers(&mut tiler, "s1", "resize", &Value::Null).is_none());
    }

    #[test]
    fn a_window_new_to_the_core_hides_too() {
        let hidden = Placement {
            id: "s1".into(),
            at: None,
            size: None,
            states: States::default(),
            radius: 0,
            frame: [10, 10],
            border: 0,
            mark: Mark::Line,
            room: None,
        };
        let commands = changes(None, &hidden, &Dress::default());
        assert!(matches!(
            &commands[..],
            [Command::Update { props, .. }] if props.visible == Some(false)
        ));
        assert_eq!(changes(Some(&hidden), &hidden, &Dress::default()).len(), 0);
    }

    #[test]
    fn a_reshape_during_the_focus_fade_ends_it_at_the_mark() {
        let colors = [[0.5; 3]; 4];
        let dress = Dress {
            colors: Some(&colors),
            fade_from: None,
            button: None,
            shadows: true,
            animate: true,
            slide: 0.0,
        };
        let focus = Placement {
            id: "s1".into(),
            at: Some([0, 0]),
            size: Some([100, 80]),
            states: States::default(),
            radius: 10,
            frame: [100, 80],
            border: 2,
            mark: Mark::Focus,
            room: None,
        };
        let line = Placement {
            mark: Mark::Line,
            ..focus.clone()
        };
        let reshaped = Placement {
            size: Some([120, 80]),
            frame: [120, 80],
            ..line.clone()
        };
        let fading = changes(Some(&focus), &line, &dress);
        assert!(
            fading
                .iter()
                .any(|c| matches!(c, Command::Animate { id, .. } if id == "tg-s1"))
        );
        let commands = changes(Some(&line), &reshaped, &dress);
        for node in ["tg-s1", "tf-s1"] {
            let last = commands.iter().rev().find_map(|c| match c {
                Command::Update { id, props } | Command::Animate { id, props, .. }
                    if id == node =>
                {
                    Some(props)
                }
                _ => None,
            });
            assert_eq!(
                last.and_then(|p| p.opacity),
                Some(0.0),
                "{node}: {commands:?}"
            );
        }
    }
}

#[cfg(test)]
mod snapshots_tests;

#[cfg(test)]
mod hold_tests;

#[cfg(test)]
mod kept_tests;

/// The scripts of the panel in `flavors/tiling/waybar`, run with stand-ins
/// of `wpctl`, `choractl` and `waybar` on a PATH of their own: the tools
/// that a script needs are links there, so that a missing one is missing.
#[cfg(test)]
mod panel {
    use std::{
        path::{Path, PathBuf},
        process::{Command, Output, Stdio},
        time::{Duration, Instant},
    };

    /// The tools of the scripts, linked into the PATH of a test.
    const TOOLS: [&str; 12] = [
        "sh", "awk", "timeout", "sleep", "tail", "setpriv", "cat", "kill", "dirname", "mkdir",
        "cp", "date",
    ];

    fn waybar_dir() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../flavors/tiling/waybar")
    }

    /// Whether jq is installed; the panel scripts need it.
    fn has_jq() -> bool {
        let found = Command::new("sh")
            .args(["-c", "command -v jq"])
            .output()
            .is_ok_and(|o| o.status.success());
        if !found {
            eprintln!("skip: jq is not installed, and the panel scripts need it");
        }
        found
    }

    /// A directory with the tools, jq when `jq`, and the stand-ins
    /// `(name, shell code)`.
    fn bin(name: &str, jq: bool, fakes: &[(&str, &str)]) -> chora_kit::testing::TempDir {
        let dir = chora_kit::testing::TempDir::new(&format!("chora-tiling-bar-{name}"));
        std::fs::create_dir_all(&dir).expect("a directory");
        let tools = TOOLS.iter().copied().chain(jq.then_some("jq"));
        for tool in tools {
            let found = Command::new("sh")
                .args(["-c", &format!("command -v {tool}")])
                .output()
                .expect("sh runs");
            let path = String::from_utf8_lossy(&found.stdout).trim().to_owned();
            if path.starts_with('/') {
                std::os::unix::fs::symlink(path, dir.join(tool)).expect("a link");
            }
        }
        chora_kit::testing::stand_ins(&dir, fakes);
        dir
    }

    fn command(bin: &Path, script: &str, args: &[&str], lang: &str) -> Command {
        let mut command = Command::new(bin.join("sh"));
        command
            .arg(waybar_dir().join(script))
            .args(args)
            .env_clear()
            .env("PATH", bin)
            .env("LANG", lang)
            .env(chora_scene::paths::RUNTIME_ENV, bin);
        command
    }

    fn run(bin: &Path, script: &str, args: &[&str], lang: &str) -> Output {
        command(bin, script, args, lang).output().expect("sh runs")
    }

    fn printed(out: &Output) -> String {
        String::from_utf8_lossy(&out.stdout).trim().to_owned()
    }

    /// What volume.sh prints with a stand-in of wpctl, or without one.
    fn volume(name: &str, wpctl: Option<&str>, lang: &str) -> String {
        let fakes: Vec<(&str, &str)> = wpctl.map(|code| ("wpctl", code)).into_iter().collect();
        printed(&run(&bin(name, false, &fakes), "volume.sh", &[], lang))
    }

    /// rpt3-3: the tooltip of the volume said the word again, and under a
    /// resting pointer it stood over the key list and the tiles. Only a
    /// reason, which the word cannot say, is a tooltip.
    #[test]
    fn the_volume_has_a_tooltip_only_for_a_reason_rpt3_3() {
        let loud = said(&volume("tip-loud", Some("echo 'Volume: 0.40'"), "C"));
        assert_eq!(loud[1], "", "the level is in the word");
        let gone = said(&volume("tip-gone", None, "C"));
        assert_eq!(gone[1], "wpctl not found", "the reason is not");
    }

    #[test]
    fn the_volume_always_has_honest_words() {
        let (en, de) = ("C.UTF-8", "de_DE.UTF-8");
        let muted = Some("echo 'Volume: 0.40 [MUTED]'");
        let none = Some("exit 1");
        let unavailable = "No sound";
        let (lautlos, keiner) = ("Kein Ton", "Kein Ausgabegerät");
        for (name, wpctl, lang, words) in [
            ("loud", Some("echo 'Volume: 0.40'"), en, ["Volume 40%", ""]),
            ("muted", muted, en, ["Muted", ""]),
            ("muted-de", muted, de, ["Stumm", ""]),
            ("missing", None, en, [unavailable, "wpctl not found"]),
            ("missing-de", None, de, [lautlos, "wpctl nicht gefunden"]),
            ("none", none, en, [unavailable, "No output device"]),
            ("none-de", none, de, [lautlos, keiner]),
        ] {
            assert_eq!(said(&volume(name, wpctl, lang)), words.map(str::to_owned));
        }
    }

    /// The text and the tooltip of the JSON of a custom module.
    fn said(json: &str) -> [String; 2] {
        let value: serde_json::Value = serde_json::from_str(json).expect(json);
        ["text", "tooltip"].map(|key| value[key].as_str().unwrap_or_default().to_owned())
    }

    /// The volume is told once for each change that `PipeWire` tells, and not
    /// for a client that comes, as the wpctl of the script itself is one.
    #[test]
    fn the_volume_follows_pipewire_and_asks_nothing_at_rest() {
        let wpctl = r#"echo asked >>"$(dirname "$0")/asked"
case $(cat "$(dirname "$0")/asked") in *asked*asked*asked*) echo "Volume: 0.55" ;; *) echo "Volume: 0.40" ;; esac"#;
        let monitor = r#"for kind in Client Node Client Port Metadata Client; do
echo "    \"type\": \"PipeWire:Interface:$kind\","
done"#;
        let bin = bin("monitor", false, &[("wpctl", wpctl), ("pw-dump", monitor)]);
        let told = printed(&run(&bin, "volume.sh", &[], "C"));
        let told: Vec<String> = told.lines().map(|line| said(line)[0].clone()).collect();
        assert_eq!(told, ["Volume 40%", "Volume 55%"]);
        let asked = std::fs::read_to_string(bin.join("asked")).expect("the calls of wpctl");
        assert_eq!(asked.lines().count(), 3, "at the start and for two events");
    }

    /// An answer that took too long says nothing of the sound, and no event
    /// may follow, so the volume is asked again.
    #[test]
    fn the_volume_is_asked_again_after_no_answer() {
        let wpctl = r#"echo asked >>"$(dirname "$0")/asked"
case $(cat "$(dirname "$0")/asked") in *asked*asked*asked*) ;; *asked*asked*) exit 124 ;; esac
echo "Volume: 0.40""#;
        let monitor = r#"echo '    "type": "PipeWire:Interface:Node",'"#;
        let bin = bin("again", false, &[("wpctl", wpctl), ("pw-dump", monitor)]);
        let told = printed(&run(&bin, "volume.sh", &[], "C"));
        let told: Vec<String> = told.lines().map(|line| said(line)[0].clone()).collect();
        assert_eq!(told, ["Volume 40%", "No sound", "Volume 40%"]);
    }

    /// A question that tiling does not answer once takes no right number away,
    /// and is asked again soon, not after 30 seconds.
    #[test]
    fn tags_without_an_answer_stay_and_are_asked_again() {
        if !has_jq() {
            return;
        }
        let tags = r#"{"tag": 1, "shown": true, "occupied": true, "urgent": false}"#;
        let answer =
            format!(r#"{{"outputs": [{{"name": "A", "focused": true, "tags": [{tags}]}}]}}"#);
        let one = r#"{"text":"1","class":["current"]}"#;
        for (name, fails, old, new) in [("once", 1, "", one), ("gone", 9, "right", "right")] {
            let choractl = format!(
                "echo asked >>\"$(dirname \"$0\")/asked\"\n\
                 [ \"$(grep -c asked \"$(dirname \"$0\")/asked\")\" -gt {fails} ] || exit 1\necho '{answer}'"
            );
            let bin = bin(&format!("tags-{name}"), true, &[("choractl", &choractl)]);
            for tool in ["mv", "grep"] {
                std::os::unix::fs::symlink(format!("/bin/{tool}"), bin.join(tool)).expect("a link");
            }
            std::fs::write(bin.join("tags-A"), old).expect("the file of before");
            let mut script = command(&bin, "tags.sh", &[], "C");
            script
                .env("CHORA_PANEL", &*bin)
                .env("WAYBAR_OUTPUT_NAME", "A");
            script.output().expect("sh runs");
            let lines = std::fs::read_to_string(bin.join("tags-A")).expect("the lines");
            assert_eq!(lines.lines().next().unwrap_or_default(), new, "{name}");
        }
    }

    /// An older waybar (0.9.24) names no output to its modules, which then read
    /// `tags-`: the numbers of the screen in use are there at its start.
    #[test]
    fn an_old_waybar_that_names_no_output_has_its_tags() {
        if !has_jq() {
            return;
        }
        let waybar = r#"cat "$CHORA_PANEL/tags-$WAYBAR_OUTPUT_NAME""#;
        let bin = bin("old", true, &[("choractl", CHORACTL), ("waybar", waybar)]);
        std::os::unix::fs::symlink("/bin/mv", bin.join("mv")).expect("a link");
        outputs(&bin, &["A"], &["A"]);
        let tags = r#"{"tag": 1, "shown": true, "occupied": true, "urgent": false}"#;
        let answer =
            format!(r#"{{"outputs": [{{"name": "A", "focused": true, "tags": [{tags}]}}]}}"#);
        std::fs::write(bin.join("tiling"), answer).expect("tiling");
        let dir = waybar_dir();
        let read = printed(&run(
            &bin,
            "waybar.sh",
            &[dir.to_str().expect("a path")],
            "C",
        ));
        let first = read.lines().next().unwrap_or_default();
        assert_eq!(first, r#"{"text":"1","class":["current"]}"#);
    }

    /// While no answer comes the script asks again, but not when the waybar
    /// that ran it is gone.
    #[test]
    fn a_volume_without_an_answer_ends_with_its_waybar() {
        let wpctl = r#"echo asked >>"$(dirname "$0")/asked"; exit 124"#;
        let monitor = r#"echo '    "type": "PipeWire:Interface:Node",'; exec sleep 60"#;
        let bin = bin("gone", false, &[("wpctl", wpctl), ("pw-dump", monitor)]);
        let asked = || std::fs::read_to_string(bin.join("asked")).unwrap_or_default();
        let mut script = command(&bin, "volume.sh", &[], "C")
            .stdout(Stdio::null())
            .spawn()
            .expect("sh runs");
        let start = Instant::now();
        while asked().lines().count() < 2 && start.elapsed() < Duration::from_secs(10) {
            std::thread::sleep(Duration::from_millis(50));
        }
        crate::theme::signal(script.id(), "TERM");
        let _ = script.wait();
        let before = asked().lines().count();
        std::thread::sleep(Duration::from_secs(6));
        assert_eq!((before, asked().lines().count()), (2, 2));
    }

    /// A waybar that does not end when it is asked to is ended, so that the
    /// session has a panel again.
    #[test]
    fn a_waybar_that_hangs_makes_room_for_the_next() {
        if !has_jq() {
            return;
        }
        let waybar = r#"trap '' TERM
echo starts >>"$(dirname "$0")/log"
while [ -d "$(dirname "$0")" ]; do sleep 0.1; done"#;
        let bin = bin("hangs", true, &[("choractl", CHORACTL), ("waybar", waybar)]);
        outputs(&bin, &["A"], &["A", "B"]);
        let dir = waybar_dir();
        let mut script = command(&bin, "waybar.sh", &[dir.to_str().expect("a path")], "C")
            .stdout(Stdio::null())
            .spawn()
            .expect("the script starts");
        let starts = |count: usize| {
            let log = || std::fs::read_to_string(bin.join("log")).unwrap_or_default();
            let start = Instant::now();
            while log().lines().count() < count && start.elapsed() < Duration::from_secs(12) {
                std::thread::sleep(Duration::from_millis(50));
            }
            log().lines().count() == count
        };
        let first = starts(1);
        outputs(&bin, &["A"], &["A", "B", "C"]);
        crate::theme::signal(script.id(), "USR1");
        let second = starts(2);
        crate::theme::signal(script.id(), "RTMIN+6");
        let third = starts(3);
        crate::theme::signal(script.id(), "TERM");
        let _ = script.wait();
        assert!(first && second, "no panel after the one that hung");
        assert!(third, "no panel after tiling found none");
    }

    /// The bar started 22 processes a second at rest: each module asked every
    /// 1 to 5 seconds. Now the signals tell of a change, and a module asks
    /// again every 30 seconds.
    #[test]
    fn no_module_of_the_panel_asks_often_at_rest() {
        let config = std::fs::read_to_string(waybar_dir().join("config.jsonc")).expect("config");
        let intervals = config.lines().filter_map(|line| {
            let (_, value) = line.split_once("\"interval\": ")?;
            value.split([',', '}']).next()?.trim().parse::<u32>().ok()
        });
        let intervals: Vec<u32> = intervals.collect();
        assert!(
            !intervals.is_empty() && intervals.iter().all(|i| *i >= 30),
            "{intervals:?}"
        );
    }

    /// One question gives the lines of all nine tags; a tag that tiling does
    /// not have has no text, so that its module hides.
    #[test]
    fn one_question_gives_the_lines_of_all_tags() {
        if !has_jq() {
            return;
        }
        let tag = |n: u32, shown: bool, occupied: bool| {
            format!(r#"{{"tag": {n}, "shown": {shown}, "occupied": {occupied}, "urgent": false}}"#)
        };
        let tags = [
            tag(1, true, true),
            tag(2, false, true),
            tag(3, false, false),
        ]
        .join(", ");
        let answer =
            format!(r#"{{"outputs": [{{"name": "A", "focused": true, "tags": [{tags}]}}]}}"#);
        let choractl = format!("echo asked >>\"$(dirname \"$0\")/asked\"; echo '{answer}'");
        let bin = bin("tags", true, &[("choractl", &choractl)]);
        std::os::unix::fs::symlink("/bin/mv", bin.join("mv")).expect("a link");
        let mut bar = Command::new("sleep").arg("30").spawn().expect("a stand-in");
        let mut script = command(&bin, "tags.sh", &[&bar.id().to_string()], "C");
        script
            .env("CHORA_PANEL", &*bin)
            .env("WAYBAR_OUTPUT_NAME", "A");
        script.output().expect("sh runs");
        let _ = bar.kill();
        let _ = bar.wait();
        let lines = std::fs::read_to_string(bin.join("tags-A")).expect("the lines");
        let lines: Vec<&str> = lines.lines().collect();
        assert_eq!(lines.len(), 9, "{lines:?}");
        assert_eq!(lines[0], r#"{"text":"1","class":["current"]}"#);
        assert_eq!(lines[1], r#"{"text":"2","class":["occupied"]}"#);
        assert_eq!(lines[2], r#"{"text":"3","class":["empty"]}"#);
        assert_eq!(lines[8], r#"{"text":""}"#);
        let asked = std::fs::read_to_string(bin.join("asked")).expect("the questions");
        assert_eq!(asked.lines().count(), 1);
    }

    #[test]
    fn a_hung_wpctl_gets_no_answer_within_2_seconds() {
        let start = Instant::now();
        assert_eq!(
            said(&volume("hung", Some("sleep 10"), "C")),
            ["No sound", "No answer"].map(str::to_owned)
        );
        let took = start.elapsed();
        assert!(took < Duration::from_secs(5), "{took:?}");
    }

    /// rpt3-2: the helper word of the panel changes when the assistant
    /// tells that the door changed (SIGRTMIN+2), not at the next poll.
    #[test]
    fn the_helper_word_follows_the_door_at_once_rpt3_2() {
        let config = std::fs::read_to_string(waybar_dir().join("config.jsonc")).expect("config");
        let (_, helper) = config
            .split_once("\"custom/helper\": {")
            .expect("the module");
        let helper = helper.split_once('}').expect("its end").0;
        assert!(helper.contains("\"signal\": 2"), "{helper}");
        let script = std::fs::read_to_string(waybar_dir().join("waybar.sh")).expect("waybar.sh");
        assert!(
            script.contains("trap '' USR1 USR2 RTMIN+1 RTMIN+2"),
            "{script}"
        );
        assert!(super::EVENTS.contains(&"assistant.door"));
    }

    /// The round of simulated users of 12-25: waybar ends the process group
    /// of each click that it ran when it reads its style again, and a switch
    /// to the light look took every program of the Apps list with it.
    #[test]
    fn a_program_that_the_panel_starts_outlives_a_reload() {
        let config = std::fs::read_to_string(waybar_dir().join("config.jsonc")).expect("config");
        let starts: Vec<&str> = (config.lines())
            .filter(|line| line.contains("choractl run "))
            .collect();
        assert_eq!(starts.len(), 3, "{starts:?}");
        for line in starts {
            assert!(line.contains("\"setsid -f choractl run "), "{line}");
        }
    }

    #[test]
    fn the_panel_labels_the_volume() {
        let config = std::fs::read_to_string(waybar_dir().join("config.jsonc")).expect("config");
        let (_, module) = config
            .split_once("\"custom/volume\": {")
            .expect("the module");
        let click = (module.lines()).find(|line| line.contains("\"on-click\""));
        let click = click.expect("a click");
        assert!(
            click.contains("tiling show_settings '{\\\"row\\\": \\\"sound\\\"}'"),
            "{click}"
        );
        assert!(
            !config.contains("\"pulseaudio\""),
            "the unlabelled module is gone"
        );
    }

    #[test]
    fn the_panel_shows_no_internal_text() {
        let config = std::fs::read_to_string(waybar_dir().join("config.jsonc")).expect("config");
        for internal in ["\"cpu\"", "\"memory\"", "{ipaddr}\","] {
            assert!(!config.contains(internal), "{internal} in {config}");
        }
    }

    /// What `layout.sh` prints for a layout and a number of hidden windows,
    /// or the call of tiling that it makes instead.
    fn layout_word(arg: &[&str], layout: &str, minimized: u32, lang: &str) -> String {
        let keys = r#""keys": {"next_layout": "Super+L", "restore_minimized": null}"#;
        let state = format!(r#""layout": "{layout}", "minimized": {minimized}, {keys}"#);
        let fake = format!("[ $3 = get_layout ] && echo '{{{state}}}' || echo $3 $4");
        let name = format!("layout-word{}", arg.concat());
        let bin = bin(&name, true, &[("choractl", &fake)]);
        printed(&run(&bin, "layout.sh", arg, lang))
    }

    #[test]
    fn the_layout_word_is_a_word_of_a_person() {
        if !has_jq() {
            return;
        }
        let said = |layout: &str, hidden, lang: &str| said(&layout_word(&[], layout, hidden, lang));
        let [word, tip] = said("tile", 1, "C");
        assert_eq!(word, "Tile · 1 hidden");
        assert_eq!(tip, "Show the window again", "the action has no key");
        assert_eq!(said("max", 2, "de_DE.UTF-8")[0], "Voll · 2 verborgen");
        let [word, tip] = said("fair_horizontal", 0, "C");
        assert_eq!(word, "Fair rows");
        assert_eq!(tip, "Next layout (Super+L)");
        assert_eq!(said("tile", 0, "de_DE.UTF-8")[0], "Kacheln");
        assert_eq!(said("nonsense", 0, "C")[0], "");
    }

    /// The short bar says only how many windows are hidden, and a click
    /// does what the tooltip says.
    #[test]
    fn the_sign_of_a_hidden_window_stays_and_brings_it_back() {
        if !has_jq() {
            return;
        }
        let short = |hidden| said(&layout_word(&["short"], "tile", hidden, "C"))[0].clone();
        assert_eq!([short(0), short(2)], ["", "2 hidden"]);
        let click = |hidden| layout_word(&["click"], "tile", hidden, "C");
        assert_eq!(click(0).trim(), "next_layout");
        assert_eq!(click(1).trim(), r#"restore_minimized {"output":""}"#);
    }

    /// The stand-in of choractl: tiling has the outputs in the file
    /// `tiling` of its directory, the core those in `outputs`.
    const CHORACTL: &str = r#"dir=$(dirname "$0")
case "$1 $2 $3" in
"call tiling get_tags") cat "$dir/tiling" ;;
"outputs  ") cat "$dir/outputs" ;;
*) exit 1 ;;
esac"#;

    fn outputs(bin: &Path, tiling: &[&str], all: &[&str]) {
        let list = |names: &[&str]| {
            let names: Vec<String> = names
                .iter()
                .map(|n| format!("{{\"name\": \"{n}\"}}"))
                .collect();
            names.join(", ")
        };
        let tags = format!("{{\"outputs\": [{}]}}", list(tiling));
        std::fs::write(bin.join("tiling"), tags).expect("tiling");
        std::fs::write(bin.join("outputs"), format!("[{}]", list(all))).expect("outputs");
    }

    #[test]
    fn the_panel_shows_only_on_the_outputs_of_tiling() {
        if !has_jq() {
            return;
        }
        let waybar = r#"while [ $# -gt 0 ]; do [ "$1" = --config ] && cat "$2"; shift; done"#;
        let bin = bin(
            "outputs",
            true,
            &[("choractl", CHORACTL), ("waybar", waybar)],
        );
        outputs(&bin, &["HEADLESS-1"], &["HEADLESS-1", "HEADLESS-2"]);
        let dir = waybar_dir();
        let out = run(&bin, "waybar.sh", &[dir.to_str().expect("a path")], "C");
        let config = printed(&out);
        let config: serde_json::Value = serde_json::from_str(&config).expect(&config);
        assert_eq!(config["output"], serde_json::json!(["!HEADLESS-2", "*"]));
        let include = dir.join("config.jsonc");
        assert_eq!(config["include"], serde_json::json!([include.to_str()]));
    }

    /// The configuration that waybar gets with the hours `hours` of the
    /// system settings in a session of the language `lang`.
    fn panel_config(name: &str, hours: &str, lang: &str) -> serde_json::Value {
        panel_config_with(name, hours, lang, "exit 0")
    }

    /// The same with a stand-in of `locale`.
    fn panel_config_with(name: &str, hours: &str, lang: &str, locale: &str) -> serde_json::Value {
        let waybar = r#"while [ $# -gt 0 ]; do [ "$1" = --config ] && cat "$2"; shift; done"#;
        let choractl = CHORACTL.replace(
            "*) exit 1 ;;",
            &format!("\"get clock.hours \") echo {hours} ;;\n*) exit 1 ;;"),
        );
        let tools = [
            ("choractl", choractl.as_str()),
            ("waybar", waybar),
            ("locale", locale),
        ];
        let bin = bin(name, true, &tools);
        outputs(&bin, &["A"], &["A"]);
        let dir = waybar_dir();
        let config = printed(&run(
            &bin,
            "waybar.sh",
            &[dir.to_str().expect("a path")],
            lang,
        ));
        serde_json::from_str(&config).expect(&config)
    }

    /// The fixed words of the panel are German in a German session, as
    /// those that its scripts print.
    #[test]
    fn the_panel_speaks_german_in_a_german_session() {
        if !has_jq() {
            return;
        }
        let config = panel_config("words-de", "12", "de_DE.UTF-8");
        assert_eq!(config["network"]["format-ethernet"], "Verbunden");
        assert_eq!(config["battery"]["format"], "Akku {capacity}%");
        let keys = config["custom/keys"]["exec"].as_str().unwrap_or_default();
        assert!(keys.contains("Tasten"), "{config}");
        assert_eq!(config["clock"]["format"], "{0:L%a %d %b} {0:%I:%M %p}");
        let english = panel_config("words-en", "24", "C");
        assert!(english["network"].is_null() && english["custom/keys"].is_null());
    }

    /// With a language that is not installed waybar showed an empty clock
    /// and said nothing. The words of the panel stay those of the session.
    #[test]
    fn the_clock_shows_without_the_language_of_the_session() {
        if !has_jq() {
            return;
        }
        let missing = "echo 'locale: Cannot set LC_CTYPE to default locale' >&2";
        let german = panel_config_with("no-locale", "24", "de_DE.UTF-8", missing);
        assert_eq!(german["clock"]["locale"], "C");
        assert!(!german["network"].is_null(), "{german}");
        let installed = panel_config("a-locale", "24", "de_DE.UTF-8");
        assert!(installed["clock"]["locale"].is_null(), "{installed}");
    }

    /// The clock of the panel has the hours of the system settings, unless
    /// the person's own waybar.json has a format for it.
    #[test]
    fn the_clock_of_the_panel_has_the_hours_of_the_system() {
        if !has_jq() {
            return;
        }
        let format = |hours: &str| panel_config("hours", hours, "C")["clock"]["format"].clone();
        assert_eq!(format("12"), "{0:L%a %d %b} {0:%I:%M %p}");
        assert!(format("24").is_null(), "the format of the flavor has 24");
        assert!(format("null").is_null());
    }

    /// The configuration of the bar, and the lines of its style on the text and on
    /// the apps icon, for a text size and one output of a width.
    fn bar_of(percent: &str, width: u32) -> (serde_json::Value, Vec<String>) {
        let waybar = r#"cat "$2"; echo; echo ---; cat "$4""#;
        let choractl = CHORACTL.replace(
            "*) exit 1 ;;",
            &format!("\"get appearance.text_size \") echo {percent} ;;\n*) exit 1 ;;"),
        );
        let tools = [("choractl", choractl.as_str()), ("waybar", waybar)];
        let bin = bin(&format!("bar-{percent}-{width}"), true, &tools);
        outputs(&bin, &["A"], &["A"]);
        let all = format!("[{{\"name\": \"A\", \"size\": [{width}, 800]}}]");
        std::fs::write(bin.join("outputs"), all).expect("outputs");
        let dir = waybar_dir();
        let out = printed(&run(&bin, "waybar.sh", &[dir.to_str().unwrap()], "C"));
        let (config, style) = out.split_once("---\n").expect(&out);
        let config: serde_json::Value = serde_json::from_str(config).expect(config);
        let named = |l: &&str| {
            (l.contains("font-size") && !l.contains(": 1px")) || l.contains("icons/apps")
        };
        let lines = style.lines().filter(named).map(|l| l.trim().to_owned());
        (config, lines.collect())
    }

    /// The bar grows with the text size, as far as its doors fit beside
    /// each other on the narrowest output of tiling.
    #[test]
    fn the_bar_takes_the_text_size_that_fits() {
        if !has_jq() {
            return;
        }
        let (config, lines) = bar_of("null", 1920);
        assert!(config["height"].is_null(), "the height of the flavor");
        assert_eq!(lines[0], "font-size: 14px;");
        let (config, lines) = bar_of("150", 1920);
        assert_eq!(config["height"], 48);
        assert_eq!(lines[0], "font-size: 21px;");
        assert!(lines[1].contains("(url(\"icons/apps@2.svg\"), url(\"icons/apps@2.svg\"))"));
        let height = |width| bar_of("150", width).0["height"].as_i64().unwrap();
        assert!((41..=43).contains(&height(1366)), "the short bar");
        assert_eq!(bar_of("150", 800).0["height"], 32, "never smaller");
        assert!(
            bar_of("100", 1024).0["height"].is_null(),
            "whole at its own size"
        );
    }

    /// The short bar has every module of the whole one but these, and of the
    /// layout only how many windows are hidden; without the hidden
    /// `custom/tags` its tags would have no numbers.
    #[test]
    fn the_short_bar_leaves_out_only_the_network() {
        if !has_jq() {
            return;
        }
        let whole = std::fs::read_to_string(waybar_dir().join("config.jsonc")).expect("config");
        let (short, _) = bar_of("150", 1366);
        assert_eq!(short["clock"]["format"], "{:L%a %d %H:%M}", "with the day");
        for side in ["modules-left", "modules-right"] {
            let start = format!("\"{side}\": ");
            let line = whole.lines().find_map(|l| l.trim().strip_prefix(&start));
            let line = line.expect(side).trim_end_matches(',');
            let mut names: Vec<String> = serde_json::from_str(line).expect(line);
            names.retain(|n| !["custom/sep2", "network"].contains(&n.as_str()));
            assert_eq!(short[side], serde_json::json!(names));
        }
        for part in ["layout", "helper"] {
            let exec = short[format!("custom/{part}")]["exec"].as_str();
            let ends = format!("{part}.sh\" short");
            assert!(exec.is_some_and(|exec| exec.ends_with(&ends)), "{part}");
        }
    }

    /// What the panels that `waybar.sh` started one after the other read as
    /// their configuration: at the start, and after `change` and the signal
    /// that it answers. `first` and `then` wait for a text in them.
    fn panels_after(
        name: &str,
        first: &str,
        change: impl Fn(&Path) -> &'static str,
        then: &str,
    ) -> String {
        let waybar = r#"while [ $# -gt 0 ]; do [ "$1" = --config ] && cat "$2" >>"$(dirname "$0")/seen" && echo >>"$(dirname "$0")/seen"; shift; done
exec sleep 30"#;
        let choractl = CHORACTL.replace(
            "*) exit 1 ;;",
            "\"get clock.hours \") cat \"$(dirname \"$0\")/hours\" ;;\n*) exit 1 ;;",
        );
        let tools = [("choractl", choractl.as_str()), ("waybar", waybar)];
        let bin = bin(name, true, &tools);
        outputs(&bin, &["A"], &["A", "B"]);
        std::fs::write(bin.join("hours"), "24").expect("hours");
        let dir = waybar_dir();
        let mut script = command(&bin, "waybar.sh", &[dir.to_str().expect("a path")], "C")
            .stdout(Stdio::null())
            .spawn()
            .expect("the script starts");
        let seen = || std::fs::read_to_string(bin.join("seen")).unwrap_or_default();
        let wait_for = |text: &str| {
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(10) && !seen().contains(text) {
                std::thread::sleep(Duration::from_millis(100));
            }
            seen().contains(text)
        };
        assert!(wait_for(first), "{}", seen());
        crate::theme::signal(script.id(), change(&bin));
        let followed = wait_for(then);
        let _ = Command::new("kill").arg(script.id().to_string()).status();
        let _ = script.wait();
        assert!(followed, "{}", seen());
        seen()
    }

    /// A second change of the outputs while waybar still ends, as with a dock
    /// of two screens, starts no second panel beside it.
    #[test]
    fn a_new_panel_waits_for_the_end_of_the_old_one() {
        if !has_jq() {
            return;
        }
        let waybar = r#"dir=$(dirname "$0")
trap 'echo leaves >>"$dir/log"; while [ -d "$dir" ] && [ ! -e "$dir/go" ]; do sleep 0.1; done; echo ends >>"$dir/log"; exit 0' TERM
echo starts >>"$dir/log"
while :; do sleep 0.1; done"#;
        let bin = bin("dock", true, &[("choractl", CHORACTL), ("waybar", waybar)]);
        outputs(&bin, &["A"], &["A", "B"]);
        let dir = waybar_dir();
        let mut script = command(&bin, "waybar.sh", &[dir.to_str().expect("a path")], "C")
            .stdout(Stdio::null())
            .spawn()
            .expect("the script starts");
        let log = || std::fs::read_to_string(bin.join("log")).unwrap_or_default();
        let reaches = |text: &str, seconds: u64| {
            let start = Instant::now();
            while start.elapsed() < Duration::from_secs(seconds) && log() != text {
                std::thread::sleep(Duration::from_millis(50));
            }
            log() == text
        };
        let started = reaches("starts\n", 10);
        outputs(&bin, &["A"], &["A", "B", "C"]);
        crate::theme::signal(script.id(), "USR1");
        let left = reaches("starts\nleaves\n", 10);
        crate::theme::signal(script.id(), "USR1");
        let second = reaches("starts\nleaves\nstarts\n", 1);
        std::fs::write(bin.join("go"), "").expect("go");
        let again = reaches("starts\nleaves\nends\nstarts\n", 10);
        let pid = bin.join("chora-tiling/waybar.pid");
        while again && !pid.exists() {
            std::thread::sleep(Duration::from_millis(50));
        }
        crate::theme::signal(script.id(), "TERM");
        let _ = script.wait();
        assert!(started && left, "{}", log());
        assert!(!second, "a second panel beside the first");
        assert!(again, "{}", log());
    }

    /// When the outputs change, waybar starts again with the outputs of
    /// tiling of then.
    #[test]
    fn the_panel_follows_a_change_of_the_outputs() {
        if !has_jq() {
            return;
        }
        let plug = |bin: &Path| {
            outputs(bin, &["A"], &["A", "B", "C"]);
            "USR1"
        };
        let seen = panels_after("follow", "\"!B\"", plug, "\"!C\"");
        assert_eq!(seen.matches("\"!B\"").count(), 2, "{seen}");
    }

    /// The round of simulated users of 12-25: the clock kept its 24 hours, as
    /// a waybar that reads its configuration again keeps each value it had.
    #[test]
    fn the_panel_starts_again_with_other_hours() {
        if !has_jq() {
            return;
        }
        let set = |bin: &Path| {
            std::fs::write(bin.join("hours"), "12").expect("hours");
            "USR2"
        };
        let seen = panels_after("hours-change", "\"!B\"", set, "%I:%M %p");
        assert_eq!(seen.matches("\"!B\"").count(), 2, "{seen}");
    }

    /// dm-23: the panel launch ignores the pushes for waybar, then gives the
    /// script its own back: a bare `trap - ... USR2` there is the default
    /// action, so that the first theme change ended the script and its panel.
    #[test]
    fn a_theme_change_does_not_end_the_panel_script() {
        let script = std::fs::read_to_string(waybar_dir().join("waybar.sh")).expect("waybar.sh");
        let bare: Vec<&str> = script
            .lines()
            .filter(|l| l.trim_start().starts_with("trap - ") && l.contains("USR2"))
            .collect();
        assert!(bare.is_empty(), "USR2 is the default again: {bare:?}");
        let launch = script.rsplit_once("waybar --config").expect("the launch").1;
        assert!(
            launch.contains("trap renew USR2"),
            "the script has no USR2 trap after the launch: {launch}"
        );
    }

    #[test]
    fn the_signal_traps_stand_before_the_pids_are_written() {
        let flavor = waybar_dir().join("..");
        for (script, trap, pid) in [
            ("waybar/waybar.sh", "trap renew USR2", "panel.pid"),
            ("wallpaper.sh", "' USR2", "wallpaper.pid"),
        ] {
            let text = std::fs::read_to_string(flavor.join(script)).expect("the script");
            let trap = text
                .find(trap)
                .unwrap_or_else(|| panic!("{script} has no USR2 trap"));
            let written = text
                .find(&format!(">\"$pids/{pid}\""))
                .expect("the pid file");
            assert!(trap < written, "{script} writes {pid} before it traps USR2");
        }
    }

    /// The power menu, from the folder of the panel.
    const POWER: &str = "../../shared/power.sh";

    #[test]
    fn the_log_out_names_a_session_only_when_there_is_one() {
        let marks = "echo \"$@\" >>\"$(dirname \"$0\")/marks\"";
        let bin = bin("logout", false, &[("loginctl", marks)]);
        let power = |session: Option<&str>| {
            let mut run = command(&bin, POWER, &["logout"], "C");
            run.env("USER", "zed");
            if let Some(id) = session {
                run.env("XDG_SESSION_ID", id);
            }
            run.output().expect("sh runs");
            std::fs::read_to_string(bin.join("marks")).unwrap_or_default()
        };
        assert_eq!(power(Some("7")), "terminate-session 7\n");
        std::fs::remove_file(bin.join("marks")).expect("marks");
        assert_eq!(power(None), "terminate-user zed\n");
        std::fs::remove_file(bin.join("marks")).expect("marks");
        assert_eq!(power(Some("")), "terminate-user zed\n");
    }

    /// Two letters and Return on the menu shut the machine down: what ends
    /// the session asks once, and Return alone keeps it.
    #[test]
    fn the_power_menu_asks_before_it_ends_the_session() {
        let marks = "echo \"${0##*/}\" \"$@\" >>\"$(dirname \"$0\")/marks\"";
        let menu = "n=$(cat \"$(dirname \"$0\")/n\" 2>/dev/null || echo 0)\n\
                    echo $((n + 1)) >\"$(dirname \"$0\")/n\"\n\
                    [ \"$n\" = 0 ] && { cat >/dev/null; echo \"$FIRST\"; exit; }\n\
                    read -r safe; read -r act\n\
                    [ \"$SECOND\" = yes ] && echo \"$act\" || echo \"$safe\"";
        let fakes = [
            ("loginctl", marks),
            ("systemctl", marks),
            ("swaylock", marks),
            ("fuzzel", menu),
            ("env", "exec \"$@\""),
            ("basename", "echo \"${1##*/}\""),
        ];
        let done = |name: &str, first: &str, second: &str, lang: &str| {
            let bin = bin(name, false, &fakes);
            let mut run = command(&bin, POWER, &[], lang);
            run.env("FIRST", first).env("SECOND", second);
            run.env("XDG_SESSION_ID", "7").output().expect("sh runs");
            std::fs::read_to_string(bin.join("marks")).unwrap_or_default()
        };
        for (at, (en, de, does)) in [
            ("Log out", "Abmelden", "loginctl terminate-session 7\n"),
            ("Restart", "Neustart", "systemctl reboot\n"),
            ("Shut down", "Herunterfahren", "systemctl poweroff\n"),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(done(&format!("ask-no-{at}"), en, "no", "C"), "", "{en}");
            let yes = done(&format!("ask-yes-{at}"), en, "yes", "C");
            assert!(yes.ends_with(does), "{yes}");
            let german = done(&format!("ask-de-{at}"), de, "yes", "de_DE.UTF-8");
            assert!(german.ends_with(does), "{german}");
        }
        let locks = done("ask-lock", "Lock", "no", "C");
        assert!(locks.ends_with("swaylock --ready-fd 1\n"), "{locks}");
        let typed = done("ask-typed", "shutdown", "no", "de_DE.UTF-8");
        assert_eq!(typed, "", "a word that is no row of the menu");
    }

    /// foot starts at a size of its own, and the tile gives it another: vi
    /// drew for the first one, and a person changed a line that they did
    /// not see. Who does not know vi cannot leave it, so nano comes first.
    #[test]
    fn the_editor_of_the_settings_starts_once_the_size_stands() {
        let tiling = "[ \"$1\" = --print-config ] && { echo a: b; exit; }\n\
                      while [ \"$1\" != -e ]; do shift; done; shift; exec \"$@\"";
        let stty = "n=$(cat \"$(dirname \"$0\")/n\" 2>/dev/null || echo 0)\n\
                    echo $((n + 1)) >\"$(dirname \"$0\")/n\"\n\
                    [ \"$n\" -lt \"$MOVES\" ] && echo \"$n 80\" || echo '54 200'";
        let editor = "echo \"${0##*/} $(cat \"$(dirname \"$0\")/n\")\"";
        let opened = |name: &str, editors: &[&str], moves: &str, own: Option<&str>| {
            let mut fakes = vec![("chora-tiling", tiling), ("stty", stty)];
            fakes.extend(editors.iter().map(|name| (*name, editor)));
            let bin = bin(name, false, &fakes);
            let mut run = command(&bin, "../settings.sh", &[], "C");
            run.env("XDG_CONFIG_HOME", bin.join("config"))
                .env("MOVES", moves);
            run.envs(own.map(|own| ("EDITOR", own)));
            printed(&run.output().expect("sh runs"))
        };
        assert_eq!(opened("edit-nano", &["vi", "nano"], "0", None), "nano 2");
        assert_eq!(opened("edit-vi", &["vi"], "3", None), "vi 5");
        let own = opened("edit-own", &["vi", "nano", "hx"], "0", Some("hx"));
        assert_eq!(own, "hx 2");
        let never = opened("edit-moves", &["vi"], "999", None);
        assert!(never.starts_with("vi "), "it starts all the same: {never}");
    }

    #[test]
    fn the_screenshot_goes_where_xdg_user_dir_says() {
        let grim = "for last; do :; done; : >\"$last\"";
        let pictures = "echo \"$(dirname \"$0\")/Bilder\"";
        let bin = bin(
            "pictures",
            false,
            &[("grim", grim), ("xdg-user-dir", pictures)],
        );
        let mut run = command(&bin, "../../shared/screenshot.sh", &[], "C");
        run.env("HOME", &bin)
            .env("XDG_PICTURES_DIR", bin.join("env"));
        assert!(run.status().expect("sh runs").success());
        assert!(bin.join("Bilder/Screenshots").is_dir());
        assert!(!bin.join("env").exists());
    }

    #[test]
    fn the_colours_of_the_panel_are_the_generated_ones_unless_the_user_file_is_newer() {
        if !has_jq() {
            return;
        }
        let bin = bin(
            "colours",
            true,
            &[("choractl", CHORACTL), ("waybar", "exit 0")],
        );
        outputs(&bin, &["A"], &["A"]);
        let (made, own) = (bin.join("chora-tiling/theme"), bin.join("cfg/chora/tiling"));
        std::fs::create_dir_all(&made).expect("theme");
        std::fs::create_dir_all(&own).expect("own");
        std::fs::write(own.join("colors.css"), "own").expect("own file");
        std::thread::sleep(Duration::from_millis(1100));
        std::fs::write(made.join("colors.css"), "made").expect("generated file");
        let dir = waybar_dir();
        let start = |bin: &Path| {
            let mut run = command(bin, "waybar.sh", &[dir.to_str().expect("a path")], "C");
            run.env("XDG_CONFIG_HOME", bin.join("cfg"))
                .output()
                .expect("sh runs");
            std::fs::read_to_string(bin.join("chora-tiling-waybar/colors.css")).expect("colors")
        };
        assert_eq!(start(&bin), "made", "the older file of the user won");
        std::thread::sleep(Duration::from_millis(1100));
        std::fs::write(own.join("colors.css"), "own").expect("own file");
        assert_eq!(start(&bin), "own", "the newer file of the user lost");
    }

    #[test]
    fn the_panel_needs_jq() {
        let bin = bin(
            "no-jq",
            false,
            &[("choractl", CHORACTL), ("waybar", "exit 0")],
        );
        let dir = waybar_dir();
        let out = run(&bin, "waybar.sh", &[dir.to_str().expect("a path")], "C");
        assert!(!out.status.success());
        let said = String::from_utf8_lossy(&out.stderr);
        assert!(said.contains("jq"), "{said}");
    }
}
