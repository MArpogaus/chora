//! chora-mc, experimental: a voice-first desktop without window
//! management. The whole screen shows one scene, a grid of text panels or
//! one app, and quiet regions around it show the context: a header with
//! the running head, the state of the agent and the clock, a footer with
//! the words of the agent, notes in the margin and a drawer with a docked
//! terminal. The agent and small collector scripts fill the panels and
//! the regions through the exported methods; the plugin reads no sources
//! itself.

mod acts;
mod agent;
#[cfg(test)]
mod audit;
mod build;
mod config;
mod content;
mod dialogs;
mod exports;
mod fonts;
mod fullscreen;
mod keys;
mod layout;
mod level;
mod lifecycle;
mod log;
mod manage;
mod menus;
mod methods;
mod mic;
#[cfg(test)]
mod minor;
mod notices;
mod over;
mod region;
mod rooms;
mod rows;
mod scene;
mod screencast;
mod screens;
mod show;
mod starts;
mod state;
mod windows;

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::PathBuf,
    process::ExitCode,
    time::Instant,
};

use crate::{
    config::{Action, Config, Layout, Look, Style, Type},
    exports::exported_methods,
    fonts::Ink,
    region::{FIT_MS, Kind, PARKED, REGIONS, Region, Rule},
    scene::{Panel, Scene},
};
use chora_kit::{
    launch,
    runtime::{self, Plugin, Runtime},
    settings::{self, Store},
    wm::focus::{Focus, Holder},
};
use chora_scene::{
    Command, Easing, Event, MAX_DURATION, NodeKind, OutputInfo, PropsUpdate, ROOT, ShaderEffect,
    SurfaceRequest, ToplevelState, Transform, Uniform,
    ipc::{ClientError, ExportMethod, Filter, PressState, Query, RpcError},
};

use clap::Parser;
use serde::Deserialize;
use serde_json::{Value, json};

/// The client name, and the id of the group that holds the scenes.
const NAME: &str = "mc";
/// The most panels of a scene whose rows take the pointer.
const MAX_HIT_PANELS: usize = 24;
/// The id of the line of the HUD before the regions; a start removes it.
const HUD: &str = "mc-hud";
/// The id of a hidden node whose empty animations time the typewriter.
const TICK: &str = "mc-tick";
/// The id of a hidden node whose empty animations time the clocks.
const CLOCK: &str = "mc-clock";
/// The id of a hidden node whose empty animations time the reading of the
/// volume.
const VOLUME: &str = "mc-volume";
/// How often the plugin takes a reading of the volume, in milliseconds.
const VOLUME_MS: f64 = 500.0;
/// After how many timer runs the volume is read again by itself.
const VOLUME_AGAIN: u32 = 10;
/// The id of a hidden node whose empty animations time the look at the
/// apps that started without a window yet.
const WAIT: &str = "mc-wait";
/// How often the plugin looks at those apps, in milliseconds.
const WAIT_MS: f64 = 500.0;
/// The cross-fade between two scenes, in milliseconds.
const FADE: f64 = 250.0;
/// The cross-fade of the colors when the theme changes, in milliseconds.
const THEME_FADE: f64 = 600.0;
/// The effect that writes new text.
const WRITE_SHADER: &str = include_str!("../write.frag");
/// The effect that blurs a panel.
const BLUR_SHADER: &str = include_str!("../blur.frag");
/// The lines of the baseline grid above the head of a scene.
const HEAD: f64 = 3.0;
/// The space on each side of the bar of a head, in em of its title.
const BAR_SPACE: f64 = 0.4;

/// A question of the voice agent.
struct Asked {
    id: String,
    /// The host knows the place of its card, or that there is none.
    told: bool,
}

/// One scene at a time on the whole screen, driven by voice.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The settings file. Without it, chora-mc reads
    /// $XDG_CONFIG_HOME/chora/chora-mc.yaml if it exists, or the default.
    #[arg(long)]
    config: Option<PathBuf>,
    /// Print the default settings and exit.
    #[arg(long)]
    print_config: bool,
    /// The directory of the scenes; `$XDG_CONFIG_HOME/chora/mc/scenes`
    /// without it.
    #[arg(long)]
    scenes: Option<PathBuf>,
    /// Fills only this output, by name, and leaves the others to other
    /// window managers. Without it mc fills every output, and only the first
    /// one without --manage-windows.
    #[arg(long = "output", value_name = "NAME")]
    output: Option<String>,
    /// Manages the windows of its output: claims the work area, so that
    /// the core gives it new windows. Without it mc claims no
    /// area, and another window manager keeps its windows.
    #[arg(long)]
    manage_windows: bool,
}

/// Where the parts of the page of a scene go, in logical pixels.
struct Geometry {
    /// The text block: x, y, width and height.
    text: [f64; 4],
    /// The width of the margin column left of the text.
    note: f64,
    /// The space between the margin and the text, and between columns.
    gap: f64,
    /// The distance of the lines of the grid.
    baseline: f64,
}

impl Geometry {
    /// The space between two columns of a grid: room for the margin of
    /// the column on the right, with a gap on both sides.
    fn columns(&self) -> f64 {
        self.note + 2.0 * self.gap
    }
}

/// Parameters of `scene.show`; without an output the page shows on the
/// screen that the person uses.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ShowOn {
    name: String,
    output: Option<String>,
}

/// Parameters of `pane.focus`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Show {
    name: String,
}

/// Parameters of `scene.save`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Save {
    name: String,
    #[serde(flatten)]
    scene: Scene,
}

/// Parameters of `panel.set`; a missing title keeps the title.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetPanel {
    scene: String,
    panel: String,
    title: Option<String>,
    lines: Vec<String>,
}

/// Parameters of `hud.set`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetHud {
    #[serde(default)]
    state: String,
    #[serde(default)]
    text: String,
}

/// Parameters of `hud.say`: the text shows word by word over the
/// duration, as the voice speaks it.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Say {
    #[serde(default)]
    state: String,
    text: String,
    duration_ms: f64,
}

/// The words of `hud.say` that wait, with the time of each in
/// milliseconds.
struct Typing {
    words: Vec<(String, f64)>,
    shown: usize,
}

/// Parameters of `app.open`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Open {
    command: String,
}

/// Parameters of `region.toggle`; without `shown` it flips.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Toggle {
    region: Region,
    shown: Option<bool>,
}

/// Parameters of `region.put`; without a region the content follows the
/// rules of the settings again.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Put {
    content: String,
    region: Option<Region>,
    #[serde(default)]
    slot: i32,
}

/// Parameters of `content.set`; a missing title keeps the title.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetContent {
    content: String,
    title: Option<String>,
    lines: Vec<String>,
}

/// Parameters of `content.add`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AddLine {
    content: String,
    line: String,
}

/// Parameters of `region.solo`; without `shown` it flips.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SoloParams {
    content: String,
    region: Region,
    shown: Option<bool>,
}

/// The chat that the HUD host shows in the margin column.
#[derive(Clone, Copy, Debug, Default)]
pub struct Chat {
    /// The column holds the box of the chat; else it shows the door.
    open: bool,
    /// The field of the chat has the keyboard.
    keys: bool,
    /// The field lost the keyboard while the chat shows.
    waits: bool,
}

/// A content alone in a region, and whether the region showed by a
/// toggle before it.
#[derive(Clone)]
pub struct Solo {
    content: String,
    region: Region,
    before: Option<bool>,
}

/// What an app that starts goes to.
#[derive(Clone, Debug, PartialEq)]
enum Target {
    /// A scene of its own, by name.
    Scene(String),
    /// A region, as the content of this name.
    Dock(String),
}

/// Whether the panels may write and blur: not after the watchdog of the
/// core dropped the effects, until the settings change.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Shaders {
    On,
    Dropped,
}

struct Mc {
    rt: Runtime<Action>,
    /// Whether mc claims its output (`--manage-windows`).
    manage_windows: bool,
    /// Whether a page takes the keyboard for its plain keys.
    page_keys: keys::PageKeys,
    /// A turn of a plain key is going on: the page that it shows keeps the
    /// keyboard also when a window stands in it, so that the next plain key
    /// still turns the page (mc-42).
    plain_turn: bool,
    /// The scene that a plain turn showed and whose program it started:
    /// the window that comes keeps no keyboard from the page, as when the
    /// program already ran (mc-42).
    plain_start: Option<String>,
    /// The door of the column that Up and Down reached, by its place in
    /// [`region::DOORS`]: Return acts on it, and Left and Right set the
    /// volume on the volume door (mc-68).
    door_focus: Option<usize>,
    /// When the keys of a remote started the launcher at the Programs door:
    /// the window that comes within a minute leaves the keyboard on its
    /// page, as a plain turn does (mc-65); a start by click or by
    /// `Super+Space` gives the window the keyboard at once.
    door_start: Option<std::time::Instant>,
    settings: settings::File<Config>,
    /// The directory of the scene files.
    dir: PathBuf,
    scenes: BTreeMap<String, Scene>,
    /// The names of the scenes in the order they appeared; `order` of
    /// the settings goes before it.
    appeared: Vec<String>,
    /// The window of an app scene, by scene.
    windows: HashMap<String, String>,
    /// The size that the client of each surface took last.
    sizes: HashMap<String, [i32; 2]>,
    /// The parent of each window that is a dialog of one of mc.
    dialogs: HashMap<String, String>,
    /// The dialogs that are larger than their page and fill it.
    large: BTreeSet<String>,
    /// The dialogs that the person left for the window that opened them.
    behind: BTreeSet<String>,
    /// The windows that came late, by the notices that tell of them.
    waits: BTreeMap<u32, String>,
    /// The pages that stand over the regions (see [`over`]).
    over: BTreeSet<String>,
    /// The windows that have the full screen (see [`fullscreen`]).
    full: BTreeSet<String>,
    /// Which surfaces are mc's, and where they came from (`kit::wm::book`).
    book: chora_kit::wm::Book,
    /// The scenes that go when their app ends: those of `app.open` and of
    /// a window that no scene started.
    transient: BTreeSet<String>,
    /// The data directories whose desktop files name the pages of programs.
    programs: Vec<PathBuf>,
    /// The process of the app of a scene, if it is known.
    pids: HashMap<String, Option<u32>>,
    /// Where an app that starts goes, by its activation token.
    starting: HashMap<String, Target>,
    /// When the person or mc started the programs, by their tokens.
    starts: chora_kit::wm::Starts<std::time::Instant>,
    /// When a page heard the last letter that the person typed.
    typed: Option<std::time::Instant>,
    /// The new window that comes late ([`Mc::comes_late`]).
    late: Option<String>,
    /// The app scenes that wait for their window, with the process of
    /// the app; `None` for one that ended before its pid was known.
    launched: Vec<(String, Option<u32>)>,
    current: Option<String>,
    /// The microphone of the voice agent, for the word of the state line.
    mic: mic::Mic,
    /// The scenes that showed before the current one, the last one last:
    /// Escape on a page goes back along them.
    trail: Vec<String>,
    /// The output of the screen at hand (see [`screens`]).
    output: Option<OutputInfo>,
    /// The other screens, each with its page.
    others: Vec<screens::Screen>,
    /// The output of the main screen, once there was another one.
    main: Option<String>,
    /// The output that was the main screen first: it is again as it comes
    /// back.
    first_main: Option<String>,
    /// The output of the screen that the person uses, while mc works on
    /// another one.
    aside: Option<String>,
    /// The output that a page was built for, if that is not the main one.
    homes: BTreeMap<String, String>,
    /// The page that a screen showed as it went, by output.
    last_pages: HashMap<String, String>,
    /// For how many turns of the volume timer mc looks for the claims of the
    /// other window managers, after one came or went.
    claims_due: u32,
    /// Whether the nodes exist.
    built: bool,
    /// The outputs beside the main one that have a root group.
    built_sides: BTreeSet<String>,
    hud: SetHud,
    typing: Option<Typing>,
    /// The files of the effects that write new text and that blur.
    shader: PathBuf,
    blur: PathBuf,
    shaders: Shaders,
    /// The panels whose write animation runs, each with the number of
    /// the transaction that started it: those of one transaction end in
    /// the same frame.
    writing: HashMap<String, u64>,
    /// The nodes whose fade runs, each with the time that it is over at
    /// the latest: a fade whose end the core never tells does not keep mc
    /// busy for ever.
    fading: HashMap<String, Instant>,
    /// The color that each node whose color fades has at the end.
    tints: HashMap<String, [f64; 4]>,
    /// The rules of `region.put`, before those of the settings.
    put: Vec<Rule>,
    /// The regions that a key or `region.toggle` showed or hid.
    toggled: BTreeMap<Region, bool>,
    /// The window of a docked app, by content.
    docks: HashMap<String, String>,
    /// A docked app that waits parked for its first size that fits: its
    /// content and that size, by surface.
    fitting: HashMap<String, (String, [i32; 2])>,
    /// The scene, the regions and the items of the last render; `None`
    /// before the first or after a build. An empty key draws anew.
    rendered: Option<Vec<String>>,
    /// The set of the regions of the last render, 0 or 1.
    set: u8,
    /// How long the regions cross-fade, in milliseconds.
    fade: f64,
    /// When the set before has faded out under the one of the last render;
    /// until then the look says it is busy.
    /// The docked apps that faded out with the set before; `None` while
    /// that set does not exist.
    left: Option<Vec<String>>,
    /// What each region of the last render shows.
    sigs: BTreeMap<Region, String>,
    /// The settings of the last build without the theme: a change of the
    /// theme alone fades the colors.
    shape: Option<Value>,
    /// The theme of the nodes that stand.
    themed: Option<Value>,
    /// The keyboard focus that mc gave and the core moved
    /// (`kit::wm::focus`).
    focus: Focus,
    /// The surface that has the keyboard focus of the core, from
    /// `focus.changed`.
    core_focus: Option<String>,
    /// The node of mc that has the keyboard, as the core told.
    keys_node: Option<String>,
    /// The window that had the keyboard last, and the one that it took it
    /// from.
    used_before: Option<[String; 2]>,
    /// The application id that each window named last.
    app_ids: HashMap<String, String>,
    /// The word of `state.get`; only reads.
    helper: chora_kit::helper::Helper,
    /// The window that a `drag` binding holds since its press.
    dragged: Option<String>,
    /// The activation tokens of the apps of `app.open`: voice and agents
    /// start them, and their first window does not take the keyboard.
    quiet: BTreeSet<String>,
    /// The docked app that the user started with a toggle: it takes the
    /// keyboard when its window fits.
    dock_focus: Option<String>,
    /// The text of each clock.
    clocks: BTreeMap<String, String>,
    /// What the pill of the HUD host and the card of the notice server
    /// take of the output.
    rooms: rooms::Rooms,
    /// The worker that reads and changes the volume.
    volume: chora_kit::volume::Mixer,
    /// The volume that the worker read last.
    volume_reading: Option<chora_kit::volume::Reading>,
    /// How often the volume timer ran.
    volume_ticks: u32,
    /// The level control of the Volume door, while it shows.
    level: Option<level::Level>,
    /// The title and the lines of each text content.
    texts: BTreeMap<String, (String, Vec<String>)>,
    /// The ids that the notification server gave the notices of mc, for `notify.clear`.
    notices: agent::Notices,
    /// The agents of `agent.set`, in the order of their first report.
    agents: Vec<agent::Agent>,
    /// The screencast of the task card: whether the recorder runs.
    recording: chora_kit::screencast::State,
    /// The names of the helpers that voice reported.
    voiced: Vec<String>,
    /// The agent that the agents scene shows alone, with its transcript.
    agent_focus: Option<String>,
    /// The content of `region.solo` that shows alone in its region.
    solo: Option<Solo>,
    /// How much of the key list shows.
    keys: keys::List,
    /// The column that the settings or the full key list brought back, and
    /// that goes with them.
    brought: Option<Region>,
    /// The settings of every look, while they stand in its place.
    rows: Option<rows::Rows>,
    /// The window of the page that gave the settings or the full key list
    /// its keyboard, and gets it back as they close.
    sheet_window: Option<String>,
    /// Whether the key list drew the plain keys of a page the last time, or
    /// the head of the open chat its Escape: both follow who holds the
    /// keyboard on the page of a window.
    keys_plain: std::cell::Cell<bool>,
    /// Whether the HUD host shows the chat in the margin column.
    chat: Chat,
    /// Where the box of the chat of the last layout is.
    slot: Option<[f64; 4]>,
    /// The output and the box that the host was told last.
    slot_sent: Option<(String, Option<[f64; 4]>)>,
    /// The output and the box of `mc.line.slot`, as the host was told last.
    line_sent: Option<(String, [f64; 4])>,
    /// The question that the voice agent asks now: the column shows and
    /// keeps the place of its card.
    asked: Option<Asked>,
    /// The notices that the column prints.
    printed: notices::Printed,
    /// How far the page of a scene scrolled down, by scene.
    scroll: BTreeMap<String, f64>,
    /// The height of a line in which the pages scrolled.
    scrolled_in: f64,
    /// Where the pointer rested as it changed the text size in the settings.
    resized_at: Option<[f64; 2]>,
    /// The steps of the wheel over the volume door.
    wheel: chora_kit::wheel::Wheel,
}

fn main() -> ExitCode {
    chora_kit::menu::or_launch(menus::PROGRAM, Some(NAME), || {
        let args = Args::parse();
        runtime::start(NAME, (args.print_config, config::DEFAULT), || play(&args))
    })
}

/// One file for all starts, written when it differs.
fn play(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let path = settings::File::<Config>::path(args.config.clone(), "chora-mc")?;
    let settings = settings::File::<Config>::load(path, config::DEFAULT)?;
    let dir = args
        .scenes
        .clone()
        .or_else(|| chora_scene::paths::config_home().map(|d| d.join("chora/mc/scenes")))
        .ok_or("no $XDG_CONFIG_HOME or $HOME")?;
    let mut methods = exported_methods();
    methods.extend(settings::File::<Config>::methods());
    let [shader, blur] = [("write", WRITE_SHADER), ("blur", BLUR_SHADER)]
        .map(|(name, text)| chora_kit::runtime_file("chora-mc", &format!("{name}.frag"), text));
    let (shader, blur) = (shader?, blur?);
    let rt = Runtime::connect(NAME, args.output.clone().into_iter().collect())?;
    let mut mc = Mc::new(rt, settings, dir, [shader, blur]);
    mc.manage_windows = args.manage_windows;
    if args.output.is_some() {
        mc.page_keys = keys::PageKeys::Bound;
    }
    chora_kit::display::start(&mut mc)?;
    mc.start(methods)?;
    mc.settings.tell(NAME);
    loop {
        let event = mc.rt.conn.next_event()?;
        if let Some((call, err)) = spoofs_voice(&event) {
            mc.rt.conn.answer(call, Err(err))?;
            continue;
        }
        runtime::dispatch(&mut mc, event)?;
    }
}

/// A call of `agent.set` or `agent.remove` for the agent `voice` from
/// another client: its call and the refusal. Only the voice agent sets
/// the state that mc shows in place of its dot (review 4.9).
fn spoofs_voice(event: &Event) -> Option<(u64, RpcError)> {
    let Event::MethodCalled {
        call,
        caller,
        method,
        params,
        ..
    } = event
    else {
        return None;
    };
    let agent = matches!(method.as_str(), "agent.set" | "agent.remove");
    (agent && params["name"] == VOICE && caller != VOICE).then(|| {
        let err = format!("only the voice agent sets the agent {VOICE}");
        (*call, RpcError::rejected(err))
    })
}

impl Mc {
    /// The plugin before its start: no nodes, no scene shown. `effects`
    /// are the files of the shaders that write and that blur.
    #[allow(clippy::too_many_lines, reason = "one line per field of the plugin")]
    fn new(
        rt: Runtime<Action>,
        settings: settings::File<Config>,
        dir: PathBuf,
        [shader, blur]: [PathBuf; 2],
    ) -> Self {
        let book = chora_kit::wm::Book::new(NAME, rt.filters());
        let scenes = scene::load(&dir);
        let mut mc = Self {
            rt,
            manage_windows: false,
            page_keys: keys::PageKeys::Plain,
            plain_turn: false,
            plain_start: None,
            door_focus: None,
            door_start: None,
            appeared: scenes.keys().cloned().collect(),
            scenes,
            settings,
            dir,
            windows: HashMap::new(),
            sizes: HashMap::new(),
            dialogs: HashMap::new(),
            large: BTreeSet::new(),
            behind: BTreeSet::new(),
            waits: BTreeMap::new(),
            over: BTreeSet::new(),
            full: BTreeSet::new(),
            book,
            transient: BTreeSet::new(),
            programs: chora_kit::xdg::data_dirs(),
            pids: HashMap::new(),
            starting: HashMap::new(),
            starts: chora_kit::wm::Starts::default(),
            typed: None,
            late: None,
            launched: Vec::new(),
            current: None,
            mic: mic::Mic::default(),
            trail: Vec::new(),
            output: None,
            others: Vec::new(),
            main: None,
            first_main: None,
            aside: None,
            homes: BTreeMap::new(),
            last_pages: HashMap::new(),
            claims_due: 0,
            built: false,
            built_sides: BTreeSet::new(),
            hud: SetHud {
                state: String::new(),
                text: String::new(),
            },
            typing: None,
            shader,
            blur,
            shaders: Shaders::On,
            writing: HashMap::new(),
            fading: HashMap::new(),
            tints: HashMap::new(),
            put: Vec::new(),
            toggled: BTreeMap::new(),
            docks: HashMap::new(),
            set: 0,
            fade: FADE,
            left: None,
            sigs: BTreeMap::new(),
            fitting: HashMap::new(),
            shape: None,
            themed: None,
            rendered: None,
            focus: Focus::default(),
            core_focus: None,
            keys_node: None,
            used_before: None,
            app_ids: HashMap::new(),
            helper: chora_kit::helper::Helper::default(),
            dragged: None,
            quiet: BTreeSet::new(),
            dock_focus: None,
            clocks: BTreeMap::new(),
            rooms: rooms::Rooms::default(),
            volume: chora_kit::volume::Mixer::new(NAME),
            volume_reading: None,
            volume_ticks: 0,
            level: None,
            texts: BTreeMap::new(),
            notices: agent::Notices::default(),
            agents: Vec::new(),
            recording: chora_kit::screencast::State::default(),
            voiced: Vec::new(),
            agent_focus: None,
            solo: None,
            keys: keys::List::default(),
            brought: None,
            rows: None,
            sheet_window: None,
            keys_plain: std::cell::Cell::new(false),
            chat: Chat::default(),
            slot: None,
            slot_sent: None,
            line_sent: None,
            asked: None,
            printed: notices::Printed::default(),
            scroll: BTreeMap::new(),
            scrolled_in: 0.0,
            resized_at: None,
            wheel: chora_kit::wheel::Wheel::default(),
        };
        mc.keep_texts();
        mc
    }
}

/// The client name of the voice agent.
const VOICE: &str = "voice";
/// The client name of the HUD host.
const ASSISTANT: &str = "assistant";

/// The events; `voice.*` are those of the voice agent (D65),
/// `assistant.chat` says where the HUD host shows its chat, and
/// `assistant.chat.keyboard` when its field takes the keyboard, and
/// `assistant.word` when the word in the header has another width.
const EVENTS: [&str; 29] = [
    chora_kit::system::EVENT,
    "voice.*",
    "focus.changed",
    "focus.node",
    "node.key",
    "assistant.chat",
    "assistant.chat.keyboard",
    "assistant.word",
    "assistant.ready",
    "notify.ready",
    "notify.changed",
    "effects.dropped",
    "client.connected",
    "client.disconnected",
    "input.ungrabbed",
    "pointer.scroll",
    "pointer.pressed",
    "pointer.moved",
    "pointer.entered",
    "pointer.left",
    "animation.done",
    "surface.created",
    "surface.destroyed",
    "surface.changed",
    "surface.detached",
    "surface.requested",
    "node.requested",
    "output.changed",
    "output.removed",
];

/// The most scenes that Escape goes back along.
const TRAIL: usize = 32;

impl chora_kit::give::Windows for Mc {
    fn conn(&mut self) -> &mut chora_kit::conn::Conn {
        &mut self.rt.conn
    }

    fn has(&self, surface: &str) -> bool {
        self.windows.values().any(|s| s == surface)
    }

    fn hand(&mut self, surface: &str, to: &str) -> Result<Value, RpcError> {
        self.give(chora_kit::give::Give {
            surface: surface.into(),
            to: to.into(),
            grab: None,
            stay: false,
        })
    }

    fn hand_kept(&mut self, surface: &str, to: &str) -> Result<Value, RpcError> {
        Mc::hand_kept(self, surface, to)
    }
}

impl Plugin for Mc {
    type Action = Action;

    fn runtime(&mut self) -> &mut Runtime<Action> {
        &mut self.rt
    }

    /// Drops the node that mc holds the keyboard with when the core does
    /// not focus it: `focus.node` names the node that another client
    /// takes (heard, `Focus::away`), but not that the node of mc lost the
    /// keyboard to a surface, so `state.get` still asks the core
    /// (`Focus::refresh_node`, as tiling).
    fn refresh(&mut self) {
        self.focus.refresh_node(&mut self.rt.conn, NAME);
    }

    fn state(&self) -> Option<Value> {
        Some(self.state_value())
    }

    #[allow(clippy::too_many_lines, reason = "one arm per event")]
    fn event(&mut self, event: Event) -> Result<(), ClientError> {
        self.starts.hear(&event);
        if self.taken(&event)? {
            return Ok(());
        }
        match event {
            Event::NodeRequested { node, action, .. }
                if action == "close" && self.book.has(&node) =>
            {
                self.apply(vec![Command::Close { surface: node }])
            }
            Event::SurfaceRequested {
                surface,
                request: SurfaceRequest::Activate,
                asked,
                ..
            } => {
                if asked {
                    self.turn_to(&surface);
                }
                Ok(())
            }
            Event::SurfaceRequested {
                surface,
                request,
                output,
                ..
            } => self.requested(&surface, request, output.as_deref()),
            Event::SurfaceChanged {
                surface,
                app_id,
                size,
                parent,
                ..
            } => {
                self.app_named(&surface, app_id)?;
                self.parent_told(&surface, size, parent)?;
                match size {
                    Some(size) => self.sized(&surface, size),
                    None => Ok(()),
                }
            }
            Event::OutputChanged { output } => self.output_changed(output),
            Event::OutputRemoved { name } => self.output_left(&name),
            Event::AnimationDone {
                node: Some(node), ..
            } => self.timer(&node),
            Event::EffectsDropped { client } if client == NAME => self.effects_dropped(),
            Event::ClientDisconnected { name } => {
                self.expect_claims(&name);
                self.client_gone(&name)
            }
            Event::ClientConnected { name } if name == VOICE => self.voice_changed(),
            Event::ClientConnected { name } => {
                self.expect_claims(&name);
                Ok(())
            }
            Event::InputKey {
                binding,
                state: PressState::Pressed,
                .. // injected: the runtime drops an injected binding key unless it accepts them
            } => {
                self.follow_person()?;
                self.act(&binding);
                Ok(())
            }
            Event::InputButton {
                binding,
                state,
                position,
                surface,
                .. // injected: Plugin::event drops an injected pointer event first
            } => {
                self.drag(&binding, state, position, surface);
                Ok(())
            }
            Event::Emitted {
                event,
                client,
                data,
            } => self.emitted(&event, &client, data),
            Event::NodeKey {
                key,
                state: PressState::Pressed,
                modifiers,
                node: _,
                code: _,
                text,
                injected,
            } => {
                if self.by_person(injected) {
                    self.note_typed(text.as_deref());
                    self.follow_person()?;
                }
                self.page_key(&key, &modifiers, injected);
                Ok(())
            }
            Event::PointerScroll {
                node,
                dy,
                discrete,
                source,
                .. // injected: Plugin::event drops an injected pointer event first
            } => self.wheel(&node, dy, discrete, source),
            Event::PointerPressed {
                node,
                position,
                local,
                injected,
                ..
            } => self.press(&node, [position, local], injected),
            Event::PointerMoved {
                node,
                local,
                injected,
                ..
            } if self.by_person(injected) => {
                self.level_moved(&node, local);
                if self.rows_drags(&node) {
                    self.rows_press(&node, local[0]);
                }
                Ok(())
            }
            Event::PointerEntered { node, .. } => self.mark(&node, true), // injected: Plugin::event drops an injected pointer event first
            Event::PointerLeft { node } => self.mark(&node, false),
            _ => Ok(()),
        }
    }

    fn method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        match method {
            "scene.show" => {
                let ShowOn { name, output } = runtime::params(params)?;
                self.show_on(&name, output.as_deref())?;
                Ok(Value::Null)
            }
            "scene.list" => Ok(json!({
                "scenes": self.order(),
                "current": self.current,
                "screens": self.shown_pages(),
            })),
            "scene.save" => {
                let Save { name, scene } = runtime::params(params)?;
                scene::save(&self.dir, &name, &scene).map_err(RpcError::invalid_params)?;
                self.add_scene(&name, scene);
                self.build().map_err(RpcError::rejected)?;
                Ok(Value::Null)
            }
            "scene.rename" => {
                self.rename_scene(runtime::params(params)?)?;
                Ok(Value::Null)
            }
            "scene.move" => {
                self.move_scene(runtime::params(params)?)?;
                Ok(Value::Null)
            }
            "panel.set" => {
                let set: SetPanel = runtime::params(params)?;
                self.set_panel(set)?;
                Ok(Value::Null)
            }
            "hud.set" => {
                let SetHud { state, text } = runtime::params(params)?;
                let text = hud_tail(&text).into();
                self.hud = SetHud { state, text };
                self.typing = None;
                self.render().map_err(RpcError::rejected)?;
                Ok(Value::Null)
            }
            "hud.say" => {
                let say: Say = runtime::params(params)?;
                self.say(say).map_err(RpcError::rejected)?;
                Ok(Value::Null)
            }
            chora_kit::launcher::STARTS_HERE => self.starts_here(params),
            "app.open" => {
                let Open { command } = runtime::params(params)?;
                let name = self.app_scene(&command)?;
                self.show(&name, false)?;
                let target = Target::Scene(name.clone());
                let tokens = (self.starting.iter()).filter(|(_, t)| **t == target);
                self.quiet.extend(tokens.map(|(token, _)| token.clone()));
                Ok(json!({"scene": name}))
            }
            chora_kit::give::METHOD => self.give(runtime::params(params)?),
            _ => self.region_method(method, params),
        }
    }

    fn settings(&mut self) -> Option<&mut dyn Store> {
        Some(&mut self.settings)
    }

    fn settings_changed(&mut self) -> Result<(), RpcError> {
        let plain = std::mem::replace(&mut self.shaders, Shaders::On) == Shaders::Dropped;
        self.measure_room();
        self.keep_texts();
        let contents = &self.settings.value.contents;
        (self.put).retain(|r| (r.content.as_ref()).is_some_and(|c| contents.contains_key(c)));
        if (self.solo.as_ref()).is_some_and(|s| !contents.contains_key(&s.content)) {
            self.solo = None;
        }
        let states = &self.settings.value.states;
        for agent in &mut self.agents {
            if !states.contains_key(&agent.state) {
                "idle".clone_into(&mut agent.state);
            }
        }
        self.name_theme().map_err(RpcError::rejected)?;
        let same_shape = self.built && !plain && self.shape.as_ref() == Some(&self.shape_of());
        let theme_only = same_shape && self.themed != Some(self.theme_of());
        let no_look = same_shape && !theme_only;
        let clocks = if same_shape {
            self.tick_clocks()
        } else {
            Vec::new()
        };
        self.rt.start_grabs();
        self.grab_all()
            .and_then(|()| self.rt.end_grabs())
            .and_then(|()| {
                self.apply(clocks)?;
                if no_look {
                    self.render()?;
                    return self.rows_follow();
                }
                if theme_only && self.recolor()? {
                    self.themed = Some(self.theme_of());
                    return Ok(());
                }
                self.build()
            })
            .map_err(RpcError::rejected)
    }
}

/// The id of the group of a scene.
fn scene_id(name: &str) -> String {
    format!("mc-s-{name}")
}

/// The id of the group of the panels of a scene.
fn panels_id(name: &str) -> String {
    format!("mc-s-{name}-panels")
}

/// The id of the page of a scene: its head and its panels, clipped.
fn page_id(name: &str) -> String {
    format!("{}-page", scene_id(name))
}

/// The id of the rect under the page of a scene that takes the wheel.
fn wheel_id(name: &str) -> String {
    format!("mc-s-{name}-wheel")
}

/// The id of a part of the head of a scene.
fn chapter_id(scene: &str, part: &str) -> String {
    format!("{}-chapter-{part}", scene_id(scene))
}

/// A title from a scene name: its first letter in capitals.
fn title_of(name: &str) -> String {
    let mut chars = name.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// Adds a word to a text, with a space after other words.
fn push_word(text: &mut String, word: &str) {
    if !text.is_empty() {
        text.push(' ');
    }
    text.push_str(word);
    *text = hud_tail(text).into();
}

/// The most characters of the HUD line.
const HUD_CHARS: usize = 160;

/// The end of a HUD text that fits one line, from a word on: the HUD
/// moves on as a ticker. 1200 words made a texture of 29953 pixels
/// that the GPU refused (W11).
fn hud_tail(text: &str) -> &str {
    let count = text.chars().count();
    if count <= HUD_CHARS {
        return text;
    }
    let (cut, _) = text
        .char_indices()
        .nth(count - HUD_CHARS)
        .unwrap_or_default();
    let rest = &text[cut..];
    rest.split_once(' ').map_or(rest, |(_, words)| words)
}

/// The id of the group of a panel.
fn panel_id(scene: &str, panel: &str) -> String {
    format!("{}-{panel}", panels_id(scene))
}

/// A name for a scene from an app id or a command: its last path part,
/// with the characters that a name cannot have as `-`.
fn name_of(word: &str) -> String {
    let base = word.rsplit('/').next().unwrap_or(word);
    let name: String = base
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || "._-".contains(c) {
                c
            } else {
                '-'
            }
        })
        .take(48)
        .collect();
    let name = name.trim_start_matches('.');
    if name.is_empty() {
        "app".into()
    } else {
        name.into()
    }
}

fn create(id: &str, kind: NodeKind, parent: &str, props: PropsUpdate) -> Command {
    Command::Create {
        id: id.into(),
        kind,
        parent: parent.into(),
        props,
    }
}

/// The creates of the same nodes as updates, so that they change in
/// place; `None` when a node comes or goes, or a prop would stay that the
/// new props leave out.
fn in_place(old: &[Command], new: &[Command]) -> Option<Vec<Command>> {
    let keys = |props: &PropsUpdate| {
        let value = serde_json::to_value(props).unwrap_or_default();
        (value
            .as_object()
            .into_iter()
            .flat_map(|o| o.keys().cloned()))
        .collect::<Vec<_>>()
    };
    if old.len() != new.len() {
        return None;
    }
    let pairs = old.iter().zip(new);
    pairs
        .map(|pair| match pair {
            (
                Command::Create {
                    id: a,
                    kind: ka,
                    props: pa,
                    ..
                },
                Command::Create {
                    id, kind, props, ..
                },
            ) if a == id && ka == kind && keys(pa).iter().all(|k| keys(props).contains(k)) => {
                Some(Command::Update {
                    id: id.clone(),
                    props: props.clone(),
                })
            }
            _ => None,
        })
        .collect()
}

fn translate(x: f64, y: f64) -> Transform {
    Transform::translate(x, y, 0.0)
}

/// Moves a node to `x`, `y` in its parent.
fn move_to(id: String, x: f64, y: f64) -> Command {
    Command::Update {
        id,
        props: PropsUpdate {
            transform: Some(translate(x, y)),
            ..PropsUpdate::default()
        },
    }
}

impl Mc {
    /// The claim: the work area of an output, below the header and above
    /// the footer. Another manager on the same output has the smaller
    /// claim only if mc's is not the whole output (review 2.10).
    fn work_area(&self, [x, y, w, h]: [f64; 4]) -> [f64; 4] {
        let config = &self.settings.value;
        let line = |r| config.regions.get(r).size * config.scale().baseline;
        let (head, foot) = (line(Region::Header), line(Region::Footer));
        [x, y + head, w, (h - head - foot).max(0.0)]
    }

    /// The keyboard goes to the window of a scene, else to its page.
    fn focus_scene(&mut self, name: &str) -> Result<(), ClientError> {
        let command = match self.windows.get(name) {
            Some(surface) => self.focus.to(Some(surface.clone())),
            None => self.focus.to_node(Some(page_id(name))),
        };
        self.apply(vec![command])
    }
}

/// Keeps the regions of the root group `root` over a scene group that was
/// just created in it.
fn regions_on_top(root: &str) -> Command {
    Command::Move {
        id: region::regions_id(root),
        parent: None,
        index: None,
    }
}

/// The empty animation after which the plugin looks at the apps that wait
/// for their window.
fn volume_wait() -> Command {
    Command::Animate {
        id: VOLUME.into(),
        props: PropsUpdate::default(),
        duration: VOLUME_MS,
        easing: Easing::Linear,
    }
}

fn wait() -> Command {
    Command::Animate {
        id: WAIT.into(),
        props: PropsUpdate::default(),
        duration: WAIT_MS,
        easing: Easing::Linear,
    }
}

#[cfg(test)]
mod tests {
    use crate::{Action, Look};
    use chora_scene::{Command, NodeKind, PropsUpdate};

    /// The line that a page that cannot be shown leaves in the log (a
    /// guard of the move of `report` to the kit).
    #[test]
    fn report_line() {
        if chora_kit::testing::in_child() {
            chora_kit::runtime::report(
                crate::NAME,
                &format_args!("{}: {}", "Overview", "no such window"),
            );
            return;
        }
        assert_eq!(
            chora_kit::testing::stderr_of("tests::report_line"),
            "chora-mc: Overview: no such window\n"
        );
    }

    fn text(id: &str, text: &str, color: Option<[f64; 4]>) -> Command {
        super::create(
            id,
            NodeKind::Text,
            "panel",
            PropsUpdate {
                text: Some(text.into()),
                color,
                ..PropsUpdate::default()
            },
        )
    }

    #[test]
    fn the_root_of_mc_lies_in_the_background_order_below_every_other_root() {
        let core = chora_kit::testing::FakeCore::start();
        let mut xp = core.connect("xp");
        xp.apply(vec![super::create(
            "xp",
            NodeKind::Group,
            chora_scene::ROOT,
            PropsUpdate::default(),
        )])
        .unwrap();
        let mut mc = crate::testing::mc_on(&core, "background-order", [800, 600]);
        let model = core.model();
        let roots = || {
            model
                .lock()
                .unwrap()
                .scene
                .node(chora_scene::ROOT)
                .unwrap()
                .children
                .clone()
        };
        let order = model
            .lock()
            .unwrap()
            .scene
            .node(super::NAME)
            .unwrap()
            .props
            .order;
        assert_eq!(order, chora_scene::Order::Background);
        xp.apply(vec![Command::Move {
            id: "xp".into(),
            parent: None,
            index: Some(0),
        }])
        .unwrap();
        assert_eq!(
            roots().first().map(String::as_str),
            Some(super::NAME),
            "{:?}",
            roots()
        );
        mc.build().unwrap();
        assert_eq!(
            roots().first().map(String::as_str),
            Some(super::NAME),
            "{:?}",
            roots()
        );
    }

    /// The head of a page opens the page list: it takes the pointer like
    /// every other item, and the overview itself has no such hit.
    #[test]
    fn a_click_on_the_head_of_a_page_shows_the_overview() {
        let (mut mc, model) = crate::testing::mc("head-hit", [1280, 800]);
        mc.show("agenda", false).unwrap();
        let hit = "mc-s-agenda-chapter-head-hit";
        assert!(
            crate::testing::has(&model, hit),
            "the head takes the pointer"
        );
        assert!(mc.click_hit(hit));
        assert_eq!(mc.current.as_deref(), Some("overview"));
        assert!(!crate::testing::has(
            &model,
            "mc-s-overview-chapter-head-hit"
        ));
    }

    /// A page without data says what it is and why it is empty, in
    /// `muted`; with a line the words go.
    #[test]
    fn an_empty_panel_says_why_in_muted() {
        use chora_kit::runtime::Plugin as _;
        use serde_json::json;
        let (mut mc, model) = crate::testing::mc("empty-panel", [1280, 800]);
        mc.settings.value.write.enabled = false;
        mc.show("agenda", false).unwrap();
        let id = "mc-s-agenda-panels-today-empty";
        assert_eq!(
            crate::testing::text(&model, id).as_deref(),
            Some("Nothing planned today.\nSay “Atlas” or press Super+A.")
        );
        let muted = mc.settings.value.colors()["muted"];
        let color = model.lock().unwrap().scene.node(id).unwrap().props.color;
        assert_eq!(color, Some(muted));
        let lines = json!({"scene": "agenda", "panel": "today", "lines": ["09:00\tStand-up"]});
        mc.method("panel.set", lines).unwrap();
        assert!(!crate::testing::has(&model, id), "a line takes its place");
    }

    /// With no entry left today the footer points to the next page, and a
    /// click on it turns the page; an entry takes its place.
    #[test]
    fn the_footer_points_to_the_next_page_when_no_entry_is_next() {
        use chora_kit::runtime::Plugin as _;
        use serde_json::json;
        let (mut mc, _) = crate::testing::mc("next-page", [1280, 800]);
        mc.show("agenda", false).unwrap();
        let next = |mc: &super::Mc| {
            let plan = mc.items("agenda");
            let (items, _) = &plan[&crate::region::Region::Footer];
            items
                .iter()
                .find(|i| i.id.ends_with("-next"))
                .map(|i| (i.props.text.clone().unwrap(), i.hit.clone()))
        };
        let (text, hit) = next(&mc).expect("a line in the footer");
        assert_eq!(text, "→ 2  The Morning");
        assert_eq!(hit.as_deref(), Some("key:Super+Right"));
        mc.method(
            "content.set",
            json!({"content": "next", "lines": ["11:30  Coffee"]}),
        )
        .unwrap();
        assert_eq!(next(&mc).unwrap().0, "11:30  Coffee");
    }

    /// The footer also points to the previous page, and a click on it
    /// turns the page back.
    #[test]
    fn the_footer_points_to_the_previous_page_and_a_click_goes_back() {
        let (mut mc, _) = crate::testing::mc("prev-page", [1280, 800]);
        mc.show("morning", false).unwrap();
        let plan = mc.items("morning");
        let (items, _) = &plan[&crate::region::Region::Footer];
        let prev = items
            .iter()
            .find(|i| i.id.ends_with("-prev"))
            .expect("a line to the previous page");
        assert_eq!(prev.props.text.as_deref(), Some("← 1  Agenda"));
        assert_eq!(prev.hit.as_deref(), Some("key:Super+Left"));
        assert!(prev.slot < 0, "the previous page stands at the left");
    }

    /// A render that changes the items puts a new set of regions in place
    /// and fades the old one out; the old set takes the pointer until it
    /// is gone, and a press on one of its hits does what the hit says
    /// (flake-launcher r1: a press on Programs that came while the set
    /// before it faded did nothing, and the launcher never started).
    #[test]
    fn a_click_on_a_hit_of_the_set_that_fades_out_still_acts() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("fading-hit", [1280, 800]);
        mc.grab_all().unwrap();
        mc.show("morning", false).unwrap();
        let prev = |mc: &super::Mc| {
            let items = mc
                .items("morning")
                .into_values()
                .flat_map(|(items, _)| items);
            let item = items.into_iter().find(|i| i.id.ends_with("-prev"));
            format!("{}-hit", item.expect("a line to the previous page").id)
        };
        let old = prev(&mc);
        assert!(
            crate::testing::has(&model, &old),
            "the hit takes the pointer"
        );
        mc.event(chat_event("assistant", true, "test")).unwrap();
        let new = prev(&mc);
        assert_ne!(old, new, "the render put a new set in place");
        assert!(
            crate::testing::has(&model, &old),
            "the old set stays while it fades"
        );
        assert!(mc.click_hit(&old), "a hit of the old set is a hit");
        assert_eq!(mc.current.as_deref(), Some("agenda"), "it turned the page");
    }

    fn press_key(mc: &mut super::Mc, key: &str, modifiers: &[&str]) {
        press_key_from(mc, key, modifiers, false);
    }

    pub(crate) fn press_key_from(
        mc: &mut super::Mc,
        key: &str,
        modifiers: &[&str],
        injected: bool,
    ) {
        use chora_kit::runtime::Plugin as _;
        mc.event(chora_scene::Event::NodeKey {
            node: super::page_id("agenda"),
            key: key.into(),
            code: 0,
            state: chora_scene::ipc::PressState::Pressed,
            modifiers: modifiers.iter().map(|m| (*m).to_owned()).collect(),
            text: None,
            injected,
        })
        .unwrap();
    }

    /// Home and `XF86HomePage` alone go to the first page; with a modifier
    /// they are no key of the page.
    #[test]
    fn plain_home_goes_to_the_first_page() {
        let (mut mc, _model) = crate::testing::mc("plain-home", [1280, 800]);
        mc.show("agenda", true).unwrap();
        press_key(&mut mc, "Right", &[]);
        press_key(&mut mc, "Home", &["Shift"]);
        assert_eq!(mc.current.as_deref(), Some("morning"));
        press_key(&mut mc, "Home", &[]);
        assert_eq!(mc.current.as_deref(), Some("agenda"));
        press_key(&mut mc, "Right", &[]);
        press_key(&mut mc, "XF86HomePage", &[]);
        assert_eq!(mc.current.as_deref(), Some("agenda"));
    }

    /// A remote without Super: `back` (`XF86Back`) takes the keyboard from a
    /// window to its page, which keeps the page; on a page it goes one step
    /// back; `XF86HomePage` goes to the first page. A plain key that the
    /// window got stays the window's (mc-46).
    #[test]
    fn back_leaves_a_window_for_its_page_and_home_goes_first() {
        let (mut mc, _model) = crate::testing::mc("remote-back", [1280, 800]);
        mc.windows.insert("terminal".into(), "s1".into());
        mc.show("agenda", true).unwrap();
        press_key(&mut mc, "Right", &[]);
        mc.show("terminal", true).unwrap();
        press_key(&mut mc, "Return", &[]);
        let window = |mc: &super::Mc| {
            matches!(
                mc.focus.holder(super::NAME, |s| s == "s1"),
                super::Holder::Window(_)
            )
        };
        assert!(window(&mc), "Return gave the window the keyboard");
        mc.turn(Look::Back);
        assert!(!window(&mc), "XF86Back took the keyboard from the window");
        assert_eq!(mc.current.as_deref(), Some("terminal"), "the page stays");
        mc.turn(Look::Back);
        assert_ne!(mc.current.as_deref(), Some("terminal"), "a page goes back");
        mc.show("terminal", true).unwrap();
        press_key(&mut mc, "Return", &[]);
        mc.turn(Look::Scene("agenda".into()));
        assert_eq!(mc.current.as_deref(), Some("agenda"));
        assert!(!window(&mc), "the first page holds the keyboard");
    }

    /// mc-42 (review r3, rv-1): a turn away from the page that a plain key
    /// started and back to it, before the window maps, keeps the plain
    /// start: the window that comes does not take the keyboard from the
    /// page.
    #[test]
    fn a_turn_away_and_back_while_the_program_starts_keeps_the_keyboard_on_the_page() {
        let (mut mc, model) = crate::testing::mc("turn-back-start", [1280, 800]);
        mc.show("agenda", true).unwrap();
        for _ in 0..4 {
            press_key(&mut mc, "Right", &[]);
        }
        assert_eq!(mc.current.as_deref(), Some("terminal"));
        mc.starting
            .insert("t1".into(), crate::Target::Scene("terminal".into()));
        press_key(&mut mc, "Left", &[]);
        press_key(&mut mc, "Right", &[]);
        assert_eq!(mc.current.as_deref(), Some("terminal"));
        model
            .lock()
            .unwrap()
            .scene
            .add_surface("s1", chora_scene::SurfaceInfo::default());
        mc.adopt("s1", Some("foot"), Some("t1"), true).unwrap();
        let focused = model
            .lock()
            .unwrap()
            .scene
            .focused_node()
            .map(str::to_owned);
        assert_eq!(
            focused,
            Some(super::page_id("terminal")),
            "the page keeps the keyboard"
        );
        assert!(
            matches!(
                mc.focus.holder(super::NAME, |s| s == "s1"),
                super::Holder::Node(_)
            ),
            "the window did not take the keyboard"
        );
    }

    /// The window of the program that the first plain Right from page 4
    /// started comes as `surface.created` that the core reserved for mc
    /// (mc holds the claim of its output, `to` names it): it lands in the
    /// terminal page, not in a page of its own, and the page keeps the
    /// keyboard (mc-42, persona round 4).
    #[test]
    fn a_window_that_the_core_reserved_for_mc_lands_in_the_page_that_started_it() {
        let (mut mc, model) = crate::testing::mc("reserved-start", [1280, 800]);
        mc.show("agenda", true).unwrap();
        for _ in 0..4 {
            press_key(&mut mc, "Right", &[]);
        }
        assert_eq!(mc.current.as_deref(), Some("terminal"));
        mc.starting
            .insert("t1".into(), crate::Target::Scene("terminal".into()));
        model
            .lock()
            .unwrap()
            .scene
            .add_surface("s1", chora_scene::SurfaceInfo::default());
        let created: chora_scene::Event = serde_json::from_value(serde_json::json!({
            "event": "surface.created", "surface": "s1", "app_id": "foot", "title": "foot",
            "to": super::NAME, "token": "t1",
        }))
        .unwrap();
        mc.lifecycle(&created).unwrap();
        assert_eq!(mc.current.as_deref(), Some("terminal"));
        assert_eq!(mc.windows.get("terminal").map(String::as_str), Some("s1"));
        assert!(
            !mc.scenes.contains_key("foot"),
            "the window has a page of its own"
        );
        let focused = model
            .lock()
            .unwrap()
            .scene
            .focused_node()
            .map(str::to_owned);
        assert_eq!(
            focused,
            Some(super::page_id("terminal")),
            "the page keeps the keyboard"
        );
    }

    /// The chat field of the host takes the keys over a window that holds
    /// the keyboard: the core still focuses that window under the field,
    /// so `state.get` says mc holds it (I3, persona round 4 sofa: a window
    /// of the launcher, then Super+a).
    #[test]
    fn the_chat_field_over_a_window_leaves_the_window_the_holder() {
        let (mut mc, model) = crate::testing::mc("chat-over-window", [1280, 800]);
        mc.show("agenda", true).unwrap();
        model
            .lock()
            .unwrap()
            .scene
            .add_surface("s1", chora_scene::SurfaceInfo::default());
        mc.adopt("s1", Some("foot"), None, true).unwrap();
        let focus = |mc: &super::Mc| mc.state_value()["focus"].clone();
        assert_eq!(
            focus(&mc),
            serde_json::json!({"holder": "mc", "surface": "s1"})
        );
        mc.emitted(
            "assistant.chat.keyboard",
            super::ASSISTANT,
            serde_json::json!({"on": true}),
        )
        .unwrap();
        assert_eq!(
            focus(&mc),
            serde_json::json!({"holder": "mc", "surface": "s1"}),
            "the core focuses s1 under the chat field"
        );
    }

    /// mc-65: the window that a remote started leaves the keyboard on
    /// its page, as a plain turn does, so that the arrows and Escape of a
    /// remote act on the page and never reach the program; Return gives the
    /// window the keyboard. A window of a start by key has it at once.
    #[test]
    fn a_window_of_the_launcher_leaves_the_keyboard_on_its_page_until_return() {
        let (mut mc, model) = crate::testing::mc("launcher-window", [1280, 800]);
        mc.show("agenda", true).unwrap();
        model
            .lock()
            .unwrap()
            .scene
            .add_surface("s1", chora_scene::SurfaceInfo::default());
        mc.door_start = Some(std::time::Instant::now());
        mc.adopt("s1", Some("foot"), None, true).unwrap();
        let holder = |mc: &super::Mc| mc.focus.holder(super::NAME, |s| s == "s1");
        assert!(matches!(holder(&mc), super::Holder::Node(_)), "the page");
        assert!(mc.page_keys_work(), "the arrows of the page work");
        mc.page_key("Return", &[], false);
        assert!(
            matches!(holder(&mc), super::Holder::Window(_)),
            "the window"
        );
        model
            .lock()
            .unwrap()
            .scene
            .add_surface("s2", chora_scene::SurfaceInfo::default());
        mc.adopt("s2", Some("firefox"), None, true).unwrap();
        assert!(
            matches!(
                mc.focus.holder(super::NAME, |s| s == "s2"),
                super::Holder::Window(_)
            ),
            "a start by key gives the window the keyboard"
        );
    }

    /// mc-67: a click on the page takes the keyboard from the field of the
    /// chat: the page holds it, and Escape asks the host to close the chat
    /// instead of going back one page.
    #[test]
    fn escape_closes_the_chat_after_a_click_on_the_page_took_the_keyboard() {
        let (mut mc, model) = crate::testing::mc("chat-escape", [1280, 800]);
        mc.show("agenda", true).unwrap();
        mc.show("morning", true).unwrap();
        mc.chat.open = true;
        mc.press(&super::page_id("morning"), [[100.0, 100.0]; 2], false)
            .unwrap();
        let focused = model
            .lock()
            .unwrap()
            .scene
            .focused_node()
            .map(str::to_owned);
        assert_eq!(focused, Some(mc.page_node("morning")), "the page holds it");
        press_key(&mut mc, "Escape", &[]);
        assert_eq!(mc.current.as_deref(), Some("morning"), "no page back");
    }

    /// mc-68: with arrows, Return and Escape only, Down reaches the doors
    /// of the column one after the other, Up goes back, Escape leaves, and
    /// a turn of the page leaves them too.
    #[test]
    fn down_and_up_walk_the_doors_of_the_column_and_escape_leaves_them() {
        let (mut mc, _model) = crate::testing::mc("door-keys", [1280, 800]);
        mc.show("overview", true).unwrap();
        press_key(&mut mc, "Down", &[]);
        assert_eq!(mc.door_hit().as_deref(), Some("door:programs"));
        for _ in 0..6 {
            press_key(&mut mc, "Down", &[]);
        }
        assert_eq!(mc.door_hit().as_deref(), Some("door:volume"), "the last");
        press_key(&mut mc, "Up", &[]);
        assert_eq!(mc.door_hit().as_deref(), Some("door:settings"));
        press_key(&mut mc, "Escape", &[]);
        assert_eq!(mc.door_hit(), None);
        assert_eq!(mc.current.as_deref(), Some("overview"), "no page back");
        press_key(&mut mc, "Down", &[]);
        assert!(mc.door_hit().is_some());
        mc.show("agenda", true).unwrap();
        assert_eq!(mc.door_hit(), None, "a new page leaves the doors");
    }

    /// The default file binds the keys of a remote.
    #[test]
    fn the_keys_of_a_remote_are_bound() {
        let config =
            chora_kit::settings::parse::<crate::config::Config>(crate::config::DEFAULT).unwrap();
        let keys = &config.common.bindings;
        assert_eq!(keys["XF86Back"], Action::Look(Look::Back));
        assert_eq!(
            keys["XF86HomePage"],
            Action::Look(Look::Scene("agenda".into()))
        );
    }

    /// On a page the arrows alone turn it, Escape goes back along the
    /// pages that showed and first closes the full key list; a key with a
    /// modifier is not a key of the page.
    #[test]
    fn plain_arrows_turn_the_page_and_escape_goes_back_one_step() {
        let (mut mc, _model) = crate::testing::mc("plain-keys", [1280, 800]);
        mc.show("agenda", true).unwrap();
        press_key(&mut mc, "Right", &[]);
        assert_eq!(mc.current.as_deref(), Some("morning"));
        press_key(&mut mc, "Right", &[]);
        assert_eq!(mc.current.as_deref(), Some("agents"));
        press_key(&mut mc, "Left", &[]);
        assert_eq!(mc.current.as_deref(), Some("morning"));
        press_key(&mut mc, "Right", &["Shift"]);
        assert_eq!(mc.current.as_deref(), Some("morning"));
        press_key(&mut mc, "Escape", &[]);
        assert_eq!(mc.current.as_deref(), Some("agents"));
        press_key(&mut mc, "Escape", &[]);
        assert_eq!(mc.current.as_deref(), Some("morning"));
        mc.keys = crate::keys::List::All;
        press_key(&mut mc, "Escape", &[]);
        assert_eq!(mc.keys, crate::keys::List::Six);
        assert_eq!(mc.current.as_deref(), Some("morning"));
        press_key(&mut mc, "Escape", &[]);
        press_key(&mut mc, "Escape", &[]);
        press_key(&mut mc, "Escape", &[]);
        assert_eq!(mc.current.as_deref(), Some("agenda"));
    }

    /// The full key list takes the keyboard from the window of the page, so
    /// that Escape reaches it, and gives it back as it closes.
    #[test]
    fn the_full_key_list_borrows_the_keyboard_of_the_window() {
        let (mut mc, _model) = crate::testing::mc("keys-borrow", [1280, 800]);
        mc.show("agenda", true).unwrap();
        mc.windows.insert("agenda".into(), "s1".into());
        mc.taken(&chora_kit::testing::focus_changed(Some("s1")))
            .unwrap();
        mc.perform(crate::config::Action::System(
            chora_kit::actions::System::Keys,
        ));
        assert_eq!(mc.keys, crate::keys::List::All);
        assert!(mc.held_page().is_some(), "Escape reaches the page");
        assert!(!mc.keys_plain.get(), "it names the keys of the program");
        press_key(&mut mc, "Escape", &[]);
        assert_eq!(mc.keys, crate::keys::List::Six);
        assert_eq!(mc.focus.surface.as_deref(), Some("s1"));
        assert!(mc.held_page().is_none(), "the window has the keyboard back");
    }

    /// Super+Return with the full key list open: the terminal has the
    /// keyboard, so the list goes, which Escape would not reach.
    #[test]
    fn the_full_key_list_goes_when_a_window_takes_the_keyboard() {
        let (mut mc, _model) = crate::testing::mc("keys-go", [1280, 800]);
        mc.show("agenda", true).unwrap();
        mc.keys = crate::keys::List::All;
        mc.taken(&chora_kit::testing::focus_changed(None)).unwrap();
        assert_eq!(mc.keys, crate::keys::List::All, "no window took it");
        mc.taken(&chora_kit::testing::focus_changed(Some("s1")))
            .unwrap();
        assert_eq!(mc.keys, crate::keys::List::Six);
    }

    /// A page turn ends the full key list, as it ends the settings: the
    /// window of the next page has the keyboard, and Escape would not
    /// reach the list.
    #[test]
    fn the_full_key_list_goes_with_a_page_turn() {
        let (mut mc, _model) = crate::testing::mc("keys-turn", [1280, 800]);
        mc.show("agenda", true).unwrap();
        mc.windows.insert("morning".into(), "s1".into());
        mc.keys = crate::keys::List::All;
        mc.show("morning", true).unwrap();
        assert_eq!(mc.focus.surface.as_deref(), Some("s1"));
        assert_eq!(mc.keys, crate::keys::List::Six);
    }

    /// A click right after a page turn hits the window of the page before,
    /// which still fades out: it stays without the keyboard, for nobody
    /// sees what a person types into it.
    #[test]
    fn a_click_on_the_window_of_a_page_that_fades_out_leaves_the_keyboard() {
        let (mut mc, _model) = crate::testing::mc("click-fading", [1280, 800]);
        mc.windows.insert("agenda".into(), "s1".into());
        mc.show("agenda", true).unwrap();
        mc.show("morning", true).unwrap();
        assert!(mc.held_page().is_some());
        mc.click("s1", [0.0, 0.0], false).unwrap();
        assert!(mc.held_page().is_some(), "the page keeps the keyboard");
    }

    /// A page that the user shows takes the keyboard with its node, so
    /// that its plain keys arrive.
    #[test]
    fn a_page_that_the_user_shows_takes_the_keyboard() {
        let (mut mc, model) = crate::testing::mc("page-keyboard", [1280, 800]);
        mc.show("morning", true).unwrap();
        let focused = model
            .lock()
            .unwrap()
            .scene
            .focused_node()
            .map(str::to_owned);
        assert_eq!(focused, Some(super::page_id("morning")));
    }

    /// A helper that fills a panel builds the page anew, and the page
    /// keeps the keyboard, so that the arrows of the remote still turn it.
    #[test]
    fn a_page_keeps_the_keyboard_when_a_helper_fills_a_panel() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("page-keyboard-fill", [1280, 800]);
        mc.show("agenda", true).unwrap();
        let focused = || {
            model
                .lock()
                .unwrap()
                .scene
                .focused_node()
                .map(str::to_owned)
        };
        assert_eq!(focused(), Some(super::page_id("agenda")), "before");
        let lines =
            serde_json::json!({"scene": "agenda", "panel": "today", "lines": ["09:00\tStand-up"]});
        mc.method("panel.set", lines).unwrap();
        assert_eq!(focused(), Some(super::page_id("agenda")), "after");
    }

    /// Beside other window managers a page takes no keyboard, since the
    /// node with the keyboard would draw their new windows to mc, and
    /// the key list names the bindings.
    #[test]
    fn a_page_beside_other_window_managers_takes_no_keyboard() {
        let (mut mc, model) = crate::testing::mc("page-no-keyboard", [1280, 800]);
        mc.page_keys = crate::keys::PageKeys::Bound;
        mc.show("morning", true).unwrap();
        mc.take_free_keyboard().unwrap();
        assert_eq!(model.lock().unwrap().scene.focused_node(), None);
        let keys: Vec<String> = right_items(&mc)
            .into_iter()
            .filter_map(|item| item.props.text)
            .collect();
        assert!(keys.contains(&"Super+←\u{2009}→".to_owned()), "{keys:?}");
    }

    fn right_items(mc: &super::Mc) -> Vec<crate::region::Item> {
        let name = mc.current.clone().unwrap();
        let mut plan = mc.items(&name);
        plan.remove(&crate::region::Region::Right)
            .map(|(items, _)| items)
            .unwrap_or_default()
    }

    /// An open chat keeps the keyboard; when it closes the page that
    /// shows gets it, to its window or its node.
    #[test]
    fn the_keyboard_waits_for_the_chat_and_goes_to_the_page_after() {
        let (mut mc, _) = crate::testing::mc("keyboard-chat", [1280, 800]);
        mc.show("agenda", false).unwrap();
        mc.chat = crate::Chat {
            open: true,
            keys: true,
            waits: false,
        };
        assert_eq!(mc.keyboard_to("agenda", None).len(), 0);
        mc.chat = crate::Chat::default();
        assert_eq!(mc.keyboard_back().len(), 2);
        mc.windows.insert("agenda".into(), "s1".into());
        let back = mc.keyboard_back();
        assert_eq!(back.first(), Some(&chora_kit::wm::focus::give("s1")));
    }

    /// The HUD host ended with the chat open: the keyboard waited for a
    /// field that was gone, and the next host did not hear where the chat
    /// goes.
    #[test]
    fn the_chat_goes_with_its_host() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, _) = crate::testing::mc("chat-host-gone", [1280, 800]);
        mc.windows.insert("agenda".into(), "s1".into());
        mc.windows.insert("morning".into(), "s2".into());
        mc.show("agenda", true).unwrap();
        let chat = serde_json::json!({"output": "test", "open": true});
        mc.emitted("assistant.chat", "assistant", chat.clone())
            .unwrap();
        let keys = serde_json::json!({"on": true});
        mc.emitted("assistant.chat.keyboard", "assistant", keys)
            .unwrap();
        mc.event(chora_scene::Event::ClientDisconnected {
            name: "assistant".into(),
        })
        .unwrap();
        assert!(!mc.chat.open && !mc.chat.keys);
        assert_eq!(mc.focus.surface.as_deref(), Some("s1"));
        assert_eq!(mc.chat_slot(), None);
        mc.show("morning", true).unwrap();
        assert_eq!(mc.focus.surface.as_deref(), Some("s2"));
        mc.emitted("assistant.chat", "assistant", chat).unwrap();
        let sent = mc.slot_sent.as_ref().and_then(|(_, rect)| *rect);
        assert!(sent.is_some(), "the next host hears where its chat goes");
    }

    /// With the voice HUD to the host the first line of the column stays
    /// free for its state word, and the helpers are mc's own rows.
    #[test]
    fn the_column_keeps_the_state_line_free_and_draws_the_helpers() {
        use serde_json::json;
        let (mut mc, _) = crate::testing::mc("state-line", [1280, 800]);
        mc.show("agenda", false).unwrap();
        let items = right_items(&mc);
        assert!(items[0].id.ends_with("-state"), "{}", items[0].id);
        mc.follow(
            "voice.state",
            "voice",
            json!({"name": "Atlas", "state": "working", "task": "Tidy notes"}),
        )
        .unwrap();
        let items = right_items(&mc);
        let name = items.iter().find(|i| i.id.ends_with("-0-name")).unwrap();
        assert_eq!(name.props.text.as_deref(), Some("Atlas"));
    }

    /// The open chat is the box of the HUD host, whose header says that no
    /// helper is set up: mc draws no line of its own for it.
    #[test]
    fn the_open_chat_leaves_the_words_of_no_helper_to_the_host() {
        let (mut mc, _) = crate::testing::mc("chat-none", [1280, 800]);
        mc.show("agenda", false).unwrap();
        mc.chat.open = true;
        let items = right_items(&mc);
        assert!(items.iter().any(|i| i.id.ends_with("-chat-slot")));
        assert_eq!(text_of(&items, "-chat-none"), None);
    }

    fn text_of(items: &[crate::region::Item], suffix: &str) -> Option<String> {
        let found = items.iter().find(|i| i.id.ends_with(suffix))?;
        found.props.text.clone()
    }

    /// The column has a door for each action that has a key, and the
    /// volume door says what the mixer read.
    #[test]
    fn the_column_has_a_door_for_each_action() {
        use chora_kit::{
            volume::{Reading, Volume},
            words::{Language, Word},
        };
        let (mut mc, _) = crate::testing::mc("doors", [1280, 800]);
        mc.show("agenda", false).unwrap();
        let items = right_items(&mc);
        let doors: Vec<&str> = (items.iter())
            .filter_map(|i| i.hit.as_deref())
            .filter(|hit| hit.starts_with("door:"))
            .collect();
        assert_eq!(
            doors,
            [
                "door:programs",
                "door:lock",
                "door:power",
                "door:screenshot",
                "door:settings",
                "door:volume"
            ]
        );
        mc.volume_reading = Some(Reading::Level(Volume {
            percent: 40,
            muted: false,
        }));
        let title = Word::Volume.text(Language::of_session());
        let volume = text_of(&right_items(&mc), "-doors-volume");
        assert_eq!(volume, Some(format!("{title} 40%")));
    }

    /// A chat that cannot open says so in a critical notice of
    /// the notification server, not only in a log.
    #[test]
    fn a_chat_that_does_not_open_shows_a_notice() {
        use chora_kit::testing::FakeCore;
        use serde_json::json;
        let core = FakeCore::start();
        core.answer_with("notify.show", json!({"id": 3}));
        let mut mc = crate::testing::mc_on(&core, "chat-refused", [1280, 800]);
        mc.show("agenda", false).unwrap();
        core.refuse_next("methods.call");
        mc.chat_with(None);
        let called = core.model().lock().unwrap().called.clone();
        let shown: Vec<_> = (called.iter())
            .filter(|c| c["method"] == "notify.show")
            .collect();
        assert_eq!(shown.len(), 1, "{called:?}");
        let params = &shown[0]["params"];
        assert_eq!(params["urgency"], "critical");
        assert!(params["body"].as_str().unwrap().contains("does not open"));
    }

    /// The door of the chat has a state word: no helper, a helper, no
    /// helper again when voice ends.
    #[test]
    fn the_state_word_of_the_helper_door_follows_voice() {
        use chora_kit::words::{Language, Word};
        use serde_json::json;
        let (mut mc, _) = crate::testing::mc("helper-door", [1280, 800]);
        mc.show("agenda", false).unwrap();
        let none = Word::NoHelperDoor.text(Language::of_session());
        let state = text_of(&right_items(&mc), "-chat-state");
        assert_eq!(state.as_deref(), Some(none));
        mc.follow(
            "voice.state",
            "voice",
            json!({"name": "Atlas", "state": "working"}),
        )
        .unwrap();
        let state = text_of(&right_items(&mc), "-chat-state");
        assert_eq!(state.as_deref(), Some("Working"));
        let gone = chora_scene::Event::ClientDisconnected {
            name: "voice".into(),
        };
        chora_kit::runtime::Plugin::event(&mut mc, gone).unwrap();
        let state = text_of(&right_items(&mc), "-chat-state");
        assert_eq!(state.as_deref(), Some(none));
    }

    /// The voice agent adds `seq`, `epoch`, `chat` and the steps to the
    /// state of a helper, for the host: mc still shows the helper.
    #[test]
    fn a_state_of_a_helper_with_the_fields_of_the_host_shows_the_helper() {
        use serde_json::json;
        let (mut mc, _) = crate::testing::mc("host-fields", [1280, 800]);
        mc.show("agenda", false).unwrap();
        let state = json!({"name": "Atlas", "state": "working", "task": "Tidy",
            "seq": 4, "epoch": 2, "chat": true, "step": 1, "steps": 2});
        mc.follow("voice.state", "voice", state).unwrap();
        let items = right_items(&mc);
        assert!(
            items.iter().any(|i| i.id.ends_with("-0-name")),
            "a row for Atlas"
        );
    }

    /// A new state of an agent changes the text of its column in place:
    /// updates only, no remove and no new node that blanks it.
    #[test]
    fn the_same_nodes_change_in_place() {
        let old = [
            text("a-title", "Voice", None),
            text("a-lines", "listening", None),
        ];
        let new = [
            text("a-title", "Voice", Some([1.0; 4])),
            text("a-lines", "thinking", None),
        ];
        let updates = super::in_place(&old, &new).expect("the same nodes");
        assert_eq!(updates.len(), 2);
        assert!(matches!(&updates[1], Command::Update { id, props }
            if id == "a-lines" && props.text.as_deref() == Some("thinking")));
    }

    /// A node that comes or goes, or a prop that an update cannot clear,
    /// needs the panel anew.
    #[test]
    fn other_nodes_or_a_cleared_prop_build_anew() {
        let old = [text("a-lines", "x", Some([1.0; 4]))];
        assert!(super::in_place(&old, &[text("a-lines", "x", None)]).is_none());
        assert!(super::in_place(&old, &[text("a-title", "x", Some([1.0; 4]))]).is_none());
        assert!(super::in_place(&old, &[]).is_none());
    }

    #[test]
    fn the_hud_keeps_the_end_of_a_long_text() {
        let mut text = String::new();
        for i in 0..1200 {
            super::push_word(&mut text, &format!("wordy{i}"));
        }
        assert!(text.chars().count() <= super::HUD_CHARS, "{}", text.len());
        assert!(text.ends_with("wordy1199") && text.starts_with("wordy"));
        assert_eq!(super::hud_tail("short"), "short");
    }

    /// mc claims the work area of its output, so that other window managers can give it
    /// windows (D55), when it manages windows; else it claims nothing.
    #[test]
    fn mc_claims_its_output_only_as_a_window_manager() {
        let (mut mc, model) = crate::testing::mc("output-claim", [1920, 1080]);
        assert_eq!(
            model
                .lock()
                .unwrap()
                .scene
                .node(super::NAME)
                .unwrap()
                .props
                .claim,
            None
        );
        mc.manage_windows = true;
        mc.build().unwrap();
        let claim = model
            .lock()
            .unwrap()
            .scene
            .node(super::NAME)
            .unwrap()
            .props
            .claim;
        let [x, y, w, h] = claim.unwrap();
        assert_eq!([x, w], [0.0, 1920.0]);
        assert!(
            y > 0.0 && y + h < 1080.0,
            "below the header, above the footer"
        );
    }

    /// The HUD host draws the voice HUD and the question: mc shows
    /// neither the state nor the sentence of the voice agent nor its
    /// question, and still shows its helpers.
    #[test]
    fn the_host_draws_the_voice_status() {
        use serde_json::json;
        let (mut mc, _) = crate::testing::mc("host-status", [1920, 1080]);
        mc.follow("voice.state", "voice", json!({"state": "listening"}))
            .unwrap();
        mc.follow(
            "voice.say",
            "voice",
            json!({"text": "Hello there", "duration_ms": 0}),
        )
        .unwrap();
        let ask = json!({"id": 1, "prompt": "Atlas wants to write notes.txt.",
            "physical": true, "keys": {"yes": "Alt+y", "no": "Alt+n"}, "buttons": true});
        mc.follow("voice.confirm", "voice", ask).unwrap();
        mc.follow(
            "voice.state",
            "voice",
            json!({"name": "Atlas", "state": "working"}),
        )
        .unwrap();
        assert!(mc.hud.state.is_empty() && mc.hud.text.is_empty());
        assert!(!mc.agents.iter().any(|a| a.name == "voice"));
        assert!(mc.solo.is_none() && !mc.texts.contains_key("confirm"));
        assert!(mc.agents.iter().any(|a| a.name == "Atlas"));
        let head = mc.scenes["agents"]
            .chapter
            .running_head
            .clone()
            .unwrap_or_default();
        assert!(
            !head.to_lowercase().contains("agent"),
            "the head says {head:?}"
        );
    }

    /// mc never claims the indicator of voice: the HUD host does.
    #[test]
    fn mc_claims_no_indicator() {
        let (mut mc, model) = crate::testing::mc("host-claim", [1920, 1080]);
        mc.follow("voice.state", "voice", serde_json::json!({}))
            .unwrap();
        let connected = chora_scene::Event::ClientConnected {
            name: "voice".into(),
        };
        chora_kit::runtime::Plugin::event(&mut mc, connected).unwrap();
        assert!(
            !model
                .lock()
                .unwrap()
                .calls
                .iter()
                .any(|m| m == "indicator.claim")
        );
    }

    /// mc names its theme to the HUD host when the host says that it
    /// listens and when the settings change.
    #[test]
    fn mc_names_its_theme_to_the_hud_host() {
        let (mut mc, model) = crate::testing::mc("theme", [1920, 1080]);
        let file = mc.settings.file().to_owned();
        chora_kit::testing::write_system(&file, "appearance.dark", false);
        chora_kit::settings::Store::follow_system(&mut mc.settings);
        let ready = |client: &str| chora_scene::Event::Emitted {
            event: "assistant.ready".into(),
            client: client.into(),
            data: serde_json::json!({}),
        };
        chora_kit::runtime::Plugin::event(&mut mc, ready("evil")).unwrap();
        let last = || {
            let emits = model.lock().unwrap().emits.clone();
            emits.into_iter().rev().find(|e| e["event"] == "look.theme")
        };
        assert_eq!(last(), None, "only the host");
        chora_kit::runtime::Plugin::event(&mut mc, ready("assistant")).unwrap();
        assert_eq!(last(), Some(chora_kit::hud::look_theme_event(false)));
        chora_kit::testing::set_system(&mut mc, &file, "appearance.dark", true);
        assert_eq!(last(), Some(chora_kit::hud::look_theme_event(true)));
    }

    /// The clocks of the page read the hours that the person wants, at
    /// once after the change of the system settings. The look stands
    /// meanwhile: it went away and came back at a click on "12 hours", and
    /// a second click in that time was lost.
    #[test]
    fn the_clocks_of_mc_have_the_hours_of_the_system() {
        let (mut mc, model) = crate::testing::mc("clock-hours", [1920, 1080]);
        let stays = super::create(
            "mc-stays",
            NodeKind::Group,
            super::NAME,
            PropsUpdate::default(),
        );
        mc.apply(vec![stays]).unwrap();
        let file = mc.settings.file().to_owned();
        for (hours, half) in [(12, true), (24, false)] {
            chora_kit::testing::set_system(&mut mc, &file, "clock.hours", hours);
            let timed: Vec<&String> = mc.clocks.values().filter(|c| c.contains(':')).collect();
            assert!(!timed.is_empty(), "the page has a clock");
            let stands = model.lock().unwrap().scene.node("mc-stays").is_some();
            assert!(stands, "{hours} hours: the look was taken down");
            for clock in timed.into_iter().chain([&mc.time()]) {
                assert_eq!(clock.ends_with('M'), half, "{hours} hours: {clock}");
            }
        }
    }

    /// Owner 12-23 (134 s of rec51): mc went dark in one frame, its right
    /// column gone, while the space around it faded. The dark mode of the
    /// system recolors the nodes that stand; nothing is built anew.
    #[test]
    fn the_dark_mode_of_the_system_builds_nothing_anew() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, _model) = crate::testing::mc("dark-fades", [1920, 1080]);
        let file = mc.settings.file().to_owned();
        chora_kit::testing::set_system(&mut mc, &file, "appearance.dark", false);
        let switched = |mc: &mut super::Mc, to: bool| {
            let (shape, themed) = (mc.shape_of(), mc.themed.clone());
            chora_kit::testing::write_system(&file, "appearance.dark", to);
            chora_kit::settings::Store::follow_system(&mut mc.settings);
            assert_eq!(mc.shape_of(), shape, "{to}: dark mode is no other shape");
            assert_ne!(Some(mc.theme_of()), themed, "{to}: another theme");
            assert!(mc.recolor().unwrap(), "{to}: the core takes the recolor");
            mc.themed = Some(mc.theme_of());
        };
        switched(&mut mc, true);
        mc.show("morning", true).unwrap();
        switched(&mut mc, false);
        end_fades(&mut mc);
        mc.show("agenda", true).unwrap();
        switched(&mut mc, true);
        let note = json!({"scene": "agenda", "panel": "today", "lines": ["09:00\tStand-up"]});
        mc.method("panel.set", note).unwrap();
        switched(&mut mc, false);
    }

    use serde_json::{Value, json};

    fn chat_event(client: &str, open: bool, output: &str) -> chora_scene::Event {
        chora_scene::Event::Emitted {
            event: "assistant.chat".into(),
            client: client.into(),
            data: json!({"open": open, "name": "Atlas", "output": output}),
        }
    }

    fn key_items(mc: &super::Mc, scene: &str) -> usize {
        let items = mc.items(scene).into_values().flat_map(|(items, _)| items);
        items.filter(|i| i.id.contains("-keys-")).count()
    }

    fn door_items(mc: &super::Mc, scene: &str) -> usize {
        let items = mc.items(scene).into_values().flat_map(|(items, _)| items);
        items.filter(|i| i.id.contains("-doors-")).count()
    }

    /// The doors of the column stay while the chat is open: lock, power,
    /// programs and volume keep their mouse door, and the box of the chat
    /// ends above them, so that the chat covers none (MH-2).
    #[test]
    fn the_doors_of_the_column_stay_beside_the_open_chat() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, _) = crate::testing::mc("chat-doors", [1920, 1080]);
        let first = mc.settings.value.default_scene.clone();
        mc.show(&first, false).unwrap();
        let doors = door_items(&mc, &first);
        assert!(doors > 0, "the doors show");
        mc.event(chat_event("assistant", true, "test")).unwrap();
        assert_eq!(door_items(&mc, &first), doors, "the doors stay");
        let rect = mc.chat_slot().expect("the chat has a box");
        let column = mc.boxes_of(&first)[&crate::region::Region::Right];
        let baseline = mc.settings.value.scale().baseline;
        assert!(
            rect[1] + rect[3] + 2.0 * baseline <= column[1] + column[3],
            "the chat ends above the doors"
        );
        mc.event(chat_event("assistant", false, "test")).unwrap();
        assert_eq!(door_items(&mc, &first), doors, "the doors are back");
    }

    /// On a small output too the box of the chat ends above the doors
    /// (mc-56).
    #[test]
    fn the_chat_ends_above_the_doors_on_a_small_output() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, _) = crate::testing::mc("chat-doors-small", [1280, 720]);
        mc.show("agenda", false).unwrap();
        mc.event(chat_event("assistant", true, "test")).unwrap();
        let rect = mc.chat_slot().expect("the chat has a box");
        let column = mc.boxes_of("agenda")[&crate::region::Region::Right];
        let baseline = mc.settings.value.scale().baseline;
        assert!(
            rect[1] + rect[3] + 2.0 * baseline <= column[1] + column[3],
            "the chat {rect:?} ends above the doors of {column:?}"
        );
    }

    /// The card of a question covered the page and the column (12-24): a
    /// question keeps the place of the chat, the notices and the keys, and
    /// a hidden column shows until the answer.
    #[test]
    fn a_question_keeps_a_place_in_the_column_until_its_answer() {
        let (mut mc, model) = crate::testing::mc("question-place", [1280, 720]);
        mc.show("agenda", false).unwrap();
        mc.toggled.insert(crate::region::Region::Right, false);
        mc.render().unwrap();
        assert_eq!(mc.column_box(), None);
        let ask = json!({"id": "1", "prompt": "Write notes.txt?", "buttons": true});
        mc.follow("voice.confirm", "voice", ask).unwrap();
        let column = mc.column_box().expect("the column shows");
        let rect = mc.chat_slot().expect("the card has a place");
        assert_eq!((rect[0], rect[2]), (column[0], column[2]), "the column");
        assert!(rect[3] > 300.0, "the card has room: {rect:?}");
        assert_eq!(key_items(&mc, "agenda"), 0, "no key list below the card");
        assert!(door_items(&mc, "agenda") > 0, "the doors stay");
        let last = |rect: Value| json!({"event": "mc.chat.slot", "data": {"output": "test", "rect": rect}});
        assert_eq!(model.lock().unwrap().emits.last(), Some(&last(json!(rect))));
        let other = json!({"id": "0", "done": true});
        mc.follow("voice.confirm", "voice", other).unwrap();
        assert!(mc.chat_slot().is_some(), "another question ended");
        let done = json!({"id": "1", "done": true});
        mc.follow("voice.confirm", "voice", done).unwrap();
        assert_eq!((mc.chat_slot(), mc.column_box()), (None, None));
        assert_eq!(model.lock().unwrap().emits.last(), Some(&last(Value::Null)));
    }

    /// The spoken words stood left of the page and over the links of the
    /// footer (12-24): mc names the box of its text down to the footer, and
    /// names it again to a host that starts later.
    #[test]
    fn mc_names_the_place_of_the_spoken_words() {
        for size in [[1280, 720], [1920, 1080]] {
            let (mut mc, model) = crate::testing::mc("line-place", size);
            mc.show("agenda", false).unwrap();
            let last = || {
                let emits = model.lock().unwrap().emits.clone();
                (emits.into_iter().rev()).find(|e| e["event"] == "mc.line.slot")
            };
            let told = last().expect("the host knows the place")["data"].clone();
            let text = mc.geometry("agenda").unwrap().text;
            let footer = mc.boxes_of("agenda")[&crate::region::Region::Footer];
            let baseline = mc.settings.value.scale().baseline;
            let high = told["rect"][3].as_f64().unwrap();
            let rect = [text[0], text[1], text[2], high];
            assert_eq!(told, json!({"output": "test", "rect": rect}));
            let foot = text[1] + high;
            assert_eq!(foot % baseline, 0.0, "on a line of the page: {foot}");
            assert!((footer[1]..footer[1] + baseline).contains(&foot), "{foot}");
            model.lock().unwrap().emits.clear();
            mc.render().unwrap();
            assert_eq!(last(), None, "once is enough");
            mc.emitted("assistant.ready", "assistant", json!({}))
                .unwrap();
            assert_eq!(last().unwrap()["data"], told);
        }
    }

    /// Without the column no word on the page said how to bring it back,
    /// and its doors were gone for the mouse (12-24).
    #[test]
    fn the_footer_brings_the_hidden_column_back() {
        let (mut mc, _) = crate::testing::mc("column-back", [1280, 720]);
        mc.show("agenda", false).unwrap();
        let door = |mc: &crate::Mc| {
            let (items, _) = &mc.items("agenda")[&crate::region::Region::Footer];
            (items.iter())
                .find(|i| i.id.ends_with("-column"))
                .map(|i| (i.props.text.clone().unwrap(), i.hit.clone().unwrap()))
        };
        assert_eq!(door(&mc), None, "the column shows");
        mc.toggle(crate::region::Region::Right, None, false)
            .unwrap();
        let want = ("Show column".to_owned(), "key:Super+n".to_owned());
        assert_eq!(door(&mc), Some(want));
    }

    /// Two helpers at work showed one of them at 1280, over 300 empty
    /// pixels (12-24). They stand side by side, each over its band.
    #[test]
    fn two_helpers_stand_side_by_side() {
        for size in [[1280, 720], [1920, 1080]] {
            let (mut mc, _) = crate::testing::mc("two-helpers", size);
            for (helper, state) in [("Atlas", "working"), ("Coder", "done")] {
                let args = json!({"name": helper, "state": state});
                chora_kit::runtime::Plugin::method(&mut mc, "agent.set", args).unwrap();
            }
            mc.show("agents", false).unwrap();
            let place = |id: &str| {
                let scene = &mc.scenes["agents"];
                let panel = scene.panels.iter().find(|p| p.id == id).unwrap();
                mc.place("agents", panel).unwrap()
            };
            let (one, two) = (place("agent-1"), place("agent-2"));
            assert!(two[0] > one[0] + one[2], "{one:?} beside {two:?}");
            assert_eq!((two[1], two[2]), (one[1], one[2]));
            assert_eq!((place("band-1")[0], place("band-2")[0]), (one[0], two[0]));
            let head = mc.scenes["agents"].chapter.running_head.clone();
            assert_eq!(head.as_deref(), Some("Helpers  ·  1 running"));
            let (line, _) = &mc.items("agents")[&crate::region::Region::Header];
            let words = line[0].props.text.as_deref();
            assert_eq!(words, Some("3  HELPERS  ·  1 RUNNING"), "with its number");
            let starts = |id: &str| {
                let panels = mc.scenes["agents"].panels.iter();
                let mut lines = panels.filter(|p| p.id == id).flat_map(|p| &p.lines);
                lines.any(|l| l.starts_with("since"))
            };
            assert!(
                starts("band-1") && !starts("band-2"),
                "one works, one is done"
            );
        }
    }

    /// The door of the task card asks before it records (12-24): the card
    /// that says `Not recording` went from under the click.
    #[test]
    fn the_task_card_stays_beside_its_question() {
        let (mut mc, _model) = crate::testing::mc("question-task", [1280, 720]);
        let rule = crate::region::Rule {
            content: Some("screencast".into()),
            kind: None,
            scenes: Vec::new(),
            region: crate::region::Region::Right,
            slot: -3,
        };
        mc.settings.value.rules.insert(0, rule);
        mc.show("morning", false).unwrap();
        let task = |mc: &crate::Mc| {
            let plan = mc.items("morning");
            let side = &plan[&crate::region::Region::Right].0;
            side.iter().any(|i| i.id.contains("screencast"))
        };
        assert!(task(&mc));
        let ask = json!({"id": "1", "prompt": "Record?", "buttons": true});
        mc.follow("voice.confirm", "voice", ask).unwrap();
        assert!(task(&mc));
        let room = mc.chat_slot().expect("the card has a place")[3];
        assert!(room > 300.0, "{room}");
    }

    /// The host waits for an answer: mc tells it too when no column fits.
    #[test]
    fn a_question_without_a_column_is_answered_with_no_place() {
        let (mut mc, model) = crate::testing::mc("question-narrow", [640, 480]);
        mc.show("agenda", false).unwrap();
        let slots = || {
            let emits = model.lock().unwrap().emits.clone();
            (emits.into_iter())
                .filter(|e| e["event"] == "mc.chat.slot")
                .collect::<Vec<_>>()
        };
        let before = slots().len();
        let ask = json!({"id": "1", "prompt": "Write notes.txt?"});
        mc.follow("voice.confirm", "voice", ask).unwrap();
        let emits = slots();
        assert_eq!(emits.len(), before + 1);
        assert_eq!(emits[before]["data"]["rect"], Value::Null);
    }

    /// Another output or another client than the host changes nothing.
    #[test]
    fn only_the_host_opens_the_chat_on_the_output_of_mc() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, _) = crate::testing::mc("chat-other", [1920, 1080]);
        let first = mc.settings.value.default_scene.clone();
        mc.show(&first, false).unwrap();
        mc.event(chat_event("evil", true, "test")).unwrap();
        mc.event(chat_event("assistant", true, "other")).unwrap();
        assert_eq!(mc.chat_slot(), None);
        assert!(key_items(&mc, &first) > 0, "the key list stays");
    }

    /// `assistant.chat` of the host opens the chat in the margin column of
    /// mc and mc emits its box as `mc.chat.slot`: the key list goes, and
    /// the page keeps its place; a close brings the key list back.
    #[test]
    fn an_open_chat_takes_the_margin_column_and_emits_its_box() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("chat-column", [1920, 1080]);
        let first = mc.settings.value.default_scene.clone();
        mc.show(&first, false).unwrap();
        let text_block = mc.geometry(&first).unwrap().text;
        mc.event(chat_event("assistant", true, "test")).unwrap();
        let rect = mc.chat_slot().expect("the chat has a box");
        let column = mc.boxes_of(&first)[&crate::region::Region::Right];
        assert_eq!((rect[0], rect[2]), (column[0], column[2]), "the column");
        assert!(rect[1] > column[1] && rect[1] + rect[3] <= column[1] + column[3]);
        assert_eq!(key_items(&mc, &first), 0, "no key list beside the chat");
        assert_eq!(mc.geometry(&first).unwrap().text, text_block, "the page");
        let emit = |rect: Value| json!({"event": "mc.chat.slot", "data": {"output": "test", "rect": rect}});
        assert_eq!(model.lock().unwrap().emits.last(), Some(&emit(json!(rect))));
        mc.event(chat_event("assistant", false, "test")).unwrap();
        assert_eq!(mc.chat_slot(), None);
        assert!(key_items(&mc, &first) > 0, "the key list is back");
        assert_eq!(model.lock().unwrap().emits.last(), Some(&emit(Value::Null)));
    }

    /// A chat that moves to another output stays open and keeps the
    /// keyboard: mc hands nothing back on its own output, neither when
    /// the chat leaves nor when it closes there (review mc r4, C). The
    /// host moves an open chat only when its output goes.
    #[test]
    fn a_chat_that_moves_to_another_output_keeps_the_keyboard() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("chat-moves", [1280, 800]);
        mc.show("agenda", false).unwrap();
        mc.event(chat_event("assistant", true, "test")).unwrap();
        let before = model.lock().unwrap().focuses.len();
        mc.event(chat_event("assistant", true, "other")).unwrap();
        mc.event(chat_event("assistant", false, "other")).unwrap();
        assert_eq!(model.lock().unwrap().focuses.len(), before);
    }

    /// Another client that takes the keyboard with a node tells mc
    /// nothing, so `state.get` asks the core before it says that mc holds
    /// the keyboard with a node (xp over mc, I3).
    #[test]
    fn state_says_nobody_when_a_node_of_another_client_has_the_keyboard() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("node-taken", [1280, 800]);
        let command = mc.focus.to_node(Some(crate::page_id("agenda")));
        mc.apply(vec![command]).unwrap();
        assert_eq!(mc.state().unwrap()["focus"], json!({"holder": "mc"}));
        xp_takes_the_keyboard(&model);
        mc.refresh();
        assert_eq!(mc.state().unwrap()["focus"], json!({"holder": null}));
    }

    /// rd-5: mc hears `focus.node`, so a node of another client that takes
    /// the keyboard leaves mc no holder (one holder, I3).
    #[test]
    fn a_focus_node_of_another_client_leaves_mc_no_holder() {
        use chora_kit::runtime::Plugin as _;
        assert!(super::EVENTS.contains(&"focus.node"));
        let (mut mc, _model) = crate::testing::mc("node-heard", [1280, 800]);
        let command = mc.focus.to_node(Some(crate::page_id("agenda")));
        mc.apply(vec![command]).unwrap();
        mc.event(chora_scene::Event::FocusNode {
            node: Some("xp-icons".into()),
            owner: Some("xp".into()),
        })
        .unwrap();
        assert_eq!(mc.state().unwrap()["focus"], json!({"holder": null}));
    }

    /// The node of mc that still has the keyboard stays its holder.
    #[test]
    fn state_says_mc_when_its_node_still_has_the_keyboard() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, _model) = crate::testing::mc("node-kept", [1280, 800]);
        let command = mc.focus.to_node(Some(crate::page_id("agenda")));
        mc.apply(vec![command]).unwrap();
        mc.refresh();
        assert_eq!(mc.state().unwrap()["focus"], json!({"holder": "mc"}));
    }

    /// tiling-focus r4: a picker over mc takes the keyboard as an
    /// exclusive layer: the core tells `focus.node` without a node, but
    /// its scene still focuses the node of mc, and tells it again when the
    /// picker closes. mc holds the keyboard all the while (I3), through
    /// the same kit path as tiling (`Focus::refresh_node` in `refresh`).
    #[test]
    fn the_node_of_mc_holds_the_keyboard_under_and_after_a_picker() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, _model) = crate::testing::mc("node-picker", [1280, 800]);
        let node = crate::page_id("agenda");
        let command = mc.focus.to_node(Some(node.clone()));
        mc.apply(vec![command]).unwrap();
        for told in [None, Some(node)] {
            mc.event(chora_scene::Event::FocusNode {
                node: told.clone(),
                owner: told.map(|_| super::NAME.to_owned()),
            })
            .unwrap();
            mc.refresh();
            assert_eq!(mc.state().unwrap()["focus"], json!({"holder": "mc"}));
        }
    }

    /// The query of `refresh` names the node of mc, not every node of the
    /// scene, which the core would lay out on its main thread (rv-2).
    #[test]
    fn refresh_asks_the_core_for_its_own_node_only() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("node-asked", [1280, 800]);
        let node = crate::page_id("agenda");
        let command = mc.focus.to_node(Some(node.clone()));
        mc.apply(vec![command]).unwrap();
        model.lock().unwrap().selectors.clear();
        mc.refresh();
        assert_eq!(model.lock().unwrap().selectors, [format!("id:{node}")]);
    }

    fn xp_takes_the_keyboard(model: &chora_kit::testing::Model) {
        let mut core = model.lock().unwrap();
        core.scene
            .apply(
                "xp",
                &[
                    super::create(
                        "xp-icons",
                        NodeKind::Group,
                        chora_scene::ROOT,
                        PropsUpdate::default(),
                    ),
                    Command::FocusNode {
                        node: Some("xp-icons".into()),
                    },
                ],
            )
            .unwrap();
    }

    /// A window that the user clicked while the chat was open keeps the
    /// keyboard when the chat closes.
    #[test]
    fn a_window_clicked_under_the_chat_keeps_the_keyboard() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("chat-click", [1280, 800]);
        mc.show("agenda", false).unwrap();
        mc.event(chat_event("assistant", true, "test")).unwrap();
        mc.event(chora_kit::testing::focus_changed(Some("s9")))
            .unwrap();
        let before = model.lock().unwrap().focuses.len();
        mc.event(chat_event("assistant", false, "test")).unwrap();
        assert_eq!(model.lock().unwrap().focuses.len(), before);
    }

    /// A window that the user clicked while the chat was open and that
    /// closed leaves the keyboard to nobody: the page gets it back when
    /// the chat closes.
    #[test]
    fn a_window_that_closes_under_the_chat_gives_the_keyboard_back() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("chat-click-close", [1280, 800]);
        mc.show("agenda", false).unwrap();
        mc.event(chat_event("assistant", true, "test")).unwrap();
        for surface in [Some("s9"), None] {
            mc.event(chora_kit::testing::focus_changed(surface))
                .unwrap();
        }
        let before = model.lock().unwrap().focuses.len();
        mc.event(chat_event("assistant", false, "test")).unwrap();
        assert!(model.lock().unwrap().focuses.len() > before);
    }

    /// rw-1: a click on a window of mc after another look took the
    /// keyboard gives it back (D55, "until one of its windows takes it
    /// back"): mc sends the focus again, also for the window it sent last.
    #[test]
    fn a_click_on_its_window_after_another_look_took_the_keyboard_sends_the_focus() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("click-back", [1280, 800]);
        mc.show("agenda", false).unwrap();
        mc.windows.insert("agenda".into(), "s1".into());
        mc.click("s1", [0.0, 0.0], false).unwrap();
        let sent = model.lock().unwrap().focuses.len();
        mc.event(chora_kit::testing::focus_changed(Some("s9")))
            .unwrap();
        mc.click("s1", [0.0, 0.0], false).unwrap();
        let focuses = model.lock().unwrap().focuses.clone();
        assert_eq!(focuses.len(), sent + 1, "{focuses:?}");
        assert_eq!(focuses.last(), Some(&Some("s1".to_owned())));
    }

    /// sh-42: another client dropped the keyboard (the core focuses no
    /// surface) while a window of mc had it; a click on that window sends
    /// its focus again, although it is the one mc sent last.
    #[test]
    fn a_click_on_its_window_after_another_client_dropped_the_keyboard_sends_the_focus() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("click-back-none", [1280, 800]);
        mc.show("agenda", false).unwrap();
        mc.windows.insert("agenda".into(), "s1".into());
        mc.click("s1", [0.0, 0.0], false).unwrap();
        let sent = model.lock().unwrap().focuses.len();
        mc.event(chora_kit::testing::focus_changed(None)).unwrap();
        mc.click("s1", [0.0, 0.0], false).unwrap();
        let focuses = model.lock().unwrap().focuses.clone();
        assert_eq!(focuses.len(), sent + 1, "{focuses:?}");
        assert_eq!(focuses.last(), Some(&Some("s1".to_owned())));
    }

    /// rw-2: `take_free_keyboard` gives the keyboard to the page node, and
    /// `state.get` tells that mc holds it.
    #[test]
    fn a_free_keyboard_taken_by_the_page_shows_in_the_state() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("free-keyboard", [1280, 800]);
        mc.show("agenda", false).unwrap();
        assert_eq!(model.lock().unwrap().scene.focused_node(), None);
        mc.take_free_keyboard().unwrap();
        assert!(model.lock().unwrap().scene.focused_node().is_some());
        assert_eq!(
            mc.state().unwrap()["focus"],
            serde_json::json!({"holder": "mc"})
        );
    }

    /// kit7-a1 (I3): a chat that opens without the keyboard leaves it with
    /// the page, so mc still says it holds the focus; once the field of
    /// the chat takes the keyboard, mc holds none.
    #[test]
    fn the_chat_takes_the_focus_of_mc_only_with_the_keyboard() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, _model) = crate::testing::mc("chat-claim", [1280, 800]);
        mc.show("agenda", false).unwrap();
        mc.take_free_keyboard().unwrap();
        let holds = json!({"holder": "mc"});
        assert_eq!(mc.state().unwrap()["focus"], holds);
        mc.event(chat_event("assistant", true, "test")).unwrap();
        assert_eq!(mc.state().unwrap()["focus"], holds, "chat open");
        let keyboard = chora_scene::Event::Emitted {
            event: "assistant.chat.keyboard".into(),
            client: "assistant".into(),
            data: json!({"on": true}),
        };
        mc.event(keyboard).unwrap();
        assert_eq!(mc.state().unwrap()["focus"], json!({"holder": null}));
    }

    /// The program list took the keyboard from the field of the open chat:
    /// the program that the person starts there gets it. While they type
    /// in the field, a window that comes leaves them the keyboard.
    #[test]
    fn a_window_waits_for_the_field_of_the_chat_and_not_for_the_chat() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, _model) = crate::testing::mc("chat-window", [1280, 800]);
        mc.show("agenda", false).unwrap();
        mc.event(chat_event("assistant", true, "test")).unwrap();
        let keyboard = |on: bool| chora_scene::Event::Emitted {
            event: "assistant.chat.keyboard".into(),
            client: "assistant".into(),
            data: json!({"on": on}),
        };
        let window = || Some("s1".to_owned());
        mc.event(keyboard(true)).unwrap();
        assert_eq!(mc.keyboard_to("agenda", window()), [], "they type");
        mc.event(keyboard(false)).unwrap();
        let given = mc.keyboard_to("agenda", window());
        assert_eq!(given.first(), Some(&chora_kit::wm::focus::give("s1")));
        mc.event(keyboard(true)).unwrap();
        let asked = chora_kit::testing::created_asked("s1", Some("mc"));
        mc.lifecycle(&asked).unwrap();
        let given = mc.keyboard_to("agenda", window());
        assert_eq!(
            given.first(),
            Some(&chora_kit::wm::focus::give("s1")),
            "the field got the keyboard back as the list closed"
        );
    }

    /// A docked app that had the keyboard before the chat opened gets it
    /// back when the chat closes.
    #[test]
    fn a_docked_app_gets_the_keyboard_back_when_the_chat_closes() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("chat-dock", [1280, 800]);
        mc.show("agenda", false).unwrap();
        mc.docks.insert("shell".into(), "dock1".into());
        mc.focus.surface = Some("dock1".into());
        mc.event(chat_event("assistant", true, "test")).unwrap();
        mc.event(chat_event("assistant", false, "test")).unwrap();
        assert_eq!(
            model.lock().unwrap().focuses.last(),
            Some(&Some("dock1".to_owned()))
        );
    }

    /// A page that is longer than the output scrolls (the mission scene
    /// with its data); every other panel of a built-in scene stands inside
    /// the text block at 1280 by 800, so that the words of an empty panel
    /// show. The text block ends on a line over the foot, over the card
    /// and the footer line (rpx1-11), so a panel of the least height may
    /// pass it by two lines.
    #[test]
    fn every_panel_of_a_scene_is_placed_at_1280_by_800() {
        let (mut mc, _model) = crate::testing::mc("panels-1280", [1280, 800]);
        for (name, _) in crate::scene::BUILT_IN {
            mc.show(name, false).unwrap();
            let scene = mc.scenes.get(name).unwrap().clone();
            let [tx, ty, tw, th] = mc.geometry(name).unwrap().text;
            for panel in &scene.panels {
                let [x, y, w, h] = mc.place(name, panel).expect("a box");
                assert!(w > 0.0 && h > 0.0, "{name}: panel {} has no size", panel.id);
                let inside = x >= tx && x + w <= tx + tw + 0.5 && y + h <= ty + th + 0.5;
                assert!(
                    inside || name == "mission",
                    "{name}: panel {} at {:?} is not inside the text block",
                    panel.id,
                    [x, y, w, h]
                );
            }
        }
    }

    /// The host is told again when the output of the box changes, and not
    /// again while nothing changed.
    #[test]
    fn the_slot_is_sent_again_for_another_output_only() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("chat-slot-output", [1920, 1080]);
        let first = mc.settings.value.default_scene.clone();
        mc.show(&first, false).unwrap();
        mc.event(chat_event("assistant", true, "test")).unwrap();
        let sent = || model.lock().unwrap().emits.len();
        let once = sent();
        mc.send_slot().unwrap();
        assert_eq!(sent(), once, "nothing changed");
        mc.output.as_mut().unwrap().name = "other".into();
        mc.send_slot().unwrap();
        assert_eq!(sent(), once + 1, "the output changed");
        assert_eq!(
            model.lock().unwrap().emits.last().unwrap()["data"]["output"],
            "other"
        );
    }

    /// Only the voice agent sets the agent `voice`, by its events or by
    /// agent.set; a client named `voice.evil` or any other caller cannot.
    #[test]
    fn only_voice_sets_the_voice_agent() {
        let call = |caller: &str, method: &str, name: &str| chora_scene::Event::MethodCalled {
            call: 3,
            caller: caller.into(),
            method: method.into(),
            params: serde_json::json!({"name": name, "state": "listening"}),
            confined: false,
            connection: 1,
        };
        assert!(super::spoofs_voice(&call("evil", "agent.set", "voice")).is_some());
        assert!(super::spoofs_voice(&call("voice.evil", "agent.remove", "voice")).is_some());
        assert!(super::spoofs_voice(&call("voice", "agent.set", "voice")).is_none());
        assert!(super::spoofs_voice(&call("evil", "agent.set", "ada")).is_none());
        let (mut mc, _) = crate::testing::mc("spoof", [1920, 1080]);
        let emitted = |client: &str| chora_scene::Event::Emitted {
            event: format!("{client}.state"),
            client: client.into(),
            data: serde_json::json!({"name": "voice", "state": "listening"}),
        };
        chora_kit::runtime::Plugin::event(&mut mc, emitted("voice.evil")).unwrap();
        assert!(mc.agents.is_empty(), "a client voice.evil set the agent");
        chora_kit::runtime::Plugin::event(&mut mc, emitted("voice")).unwrap();
        assert_eq!(mc.agents.len(), 1);
    }

    /// A client with `methods.call` alone ran commands through app.open and
    /// scene.save (W12), and wrote the words of the agent through hud.set
    /// and hud.say (review plugins r1, MC-03), and emptied the notifications
    /// through notify.clear (review security a r1).
    #[test]
    fn the_methods_that_start_programs_are_privileged() {
        let privileged: Vec<String> = super::exported_methods()
            .iter()
            .filter(|m| m.privileged())
            .map(|m| m.name().to_owned())
            .collect();
        assert_eq!(
            privileged,
            [
                "scene.save",
                "scene.rename",
                "scene.move",
                "hud.set",
                "hud.say",
                "app.open",
                "region.toggle",
                "region.put",
                "region.solo",
                "agent.set",
                "notify.push",
                "notify.clear",
                "window.give",
                "screencast.start"
            ]
        );
    }

    /// Live: the cursor jumped out of the terminal while the voice agent
    /// changed scenes, regions and contents. Methods never move the
    /// keyboard; a switch of the user does.
    #[test]
    fn only_the_user_moves_the_keyboard() {
        use chora_kit::runtime::Plugin as _;
        use serde_json::json;
        let (mut mc, model) = crate::testing::mc("focus", [1920, 1080]);
        let focuses = || model.lock().unwrap().focuses.len();
        mc.show("agenda", true).unwrap();
        let before = focuses();
        assert_eq!(before, 1);
        for (method, params) in [
            ("scene.show", json!({"name": "morning"})),
            ("content.set", json!({"content": "notes", "lines": ["x"]})),
            ("hud.say", json!({"text": "one two", "duration_ms": 100})),
            ("agent.set", json!({"name": "ada", "state": "working"})),
            ("agent.focus", json!({"name": "ada"})),
            ("region.put", json!({"content": "notes", "region": "left"})),
            ("region.toggle", json!({"region": "right"})),
            (
                "region.solo",
                json!({"content": "notes", "region": "drawer"}),
            ),
            ("scene.move", json!({"name": "agenda", "to": 3})),
        ] {
            mc.method(method, params).unwrap();
        }
        assert_eq!(focuses(), before);
        mc.show("agenda", true).unwrap();
        assert_eq!(focuses(), before + 1);
    }

    /// The number of effects of the first panel of a scene in the model.
    fn panel_effects(mc: &super::Mc, model: &crate::testing::Model, scene: &str) -> usize {
        let panel = &mc.scenes[scene].panels[0].id;
        let id = super::panel_id(scene, panel);
        let core = model.lock().unwrap();
        core.scene.node(&id).unwrap().props.effects.len()
    }

    /// The write effect costs a shader pass per panel, so it goes when
    /// its animation ends: a page that rests has no effects.
    #[test]
    fn the_write_effect_goes_when_its_animation_ends() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("write-ends", [1920, 1080]);
        mc.shader = "/write.frag".into();
        mc.show("agenda", true).unwrap();
        assert_eq!(panel_effects(&mc, &model, "agenda"), 1, "it writes");
        let panel = mc.scenes["agenda"].panels[0].id.clone();
        mc.event(chora_scene::Event::AnimationDone {
            node: Some(super::panel_id("agenda", &panel)),
            output: None,
        })
        .unwrap();
        assert_eq!(panel_effects(&mc, &model, "agenda"), 0);
    }

    /// Without motion no text of mc writes itself.
    #[test]
    fn no_text_writes_itself_without_motion() {
        let (mut mc, model) = crate::testing::mc("write-motion", [1920, 1080]);
        mc.shader = "/write.frag".into();
        let file = mc.settings.file().to_owned();
        chora_kit::testing::set_system(&mut mc, &file, "effects.motion", false);
        mc.show("agenda", true).unwrap();
        assert_eq!(panel_effects(&mc, &model, "agenda"), 0);
    }

    /// A scroll changes the panels, which ends their animation in the
    /// middle and without an event: a page that a person scrolled while
    /// it wrote kept its lines half drawn (12-24).
    #[test]
    fn a_scroll_shows_the_page_that_writes_whole() {
        let (mut mc, model) = crate::testing::mc("write-scroll", [1280, 720]);
        mc.shader = "/write.frag".into();
        mc.show("mission", true).unwrap();
        assert!(panel_effects(&mc, &model, "mission") > 0, "it writes");
        mc.scroll_current(24.0).unwrap();
        assert!(mc.scroll["mission"] > 0.0, "it scrolls");
        assert_eq!(panel_effects(&mc, &model, "mission"), 0);
        assert!(mc.writing.is_empty());
    }

    /// The panels that one transaction writes end in the same frame:
    /// the first end removes the effects of all of them at once, and a
    /// scene of 300 panels answers with one transaction, not with 300.
    #[test]
    fn the_panels_of_one_show_lose_the_write_effect_together() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("write-batch", [1920, 1080]);
        mc.shader = "/write.frag".into();
        mc.show("mission", true).unwrap();
        let ids: Vec<String> = (mc.scenes["mission"].panels.iter())
            .map(|p| super::panel_id("mission", &p.id))
            .collect();
        assert!(ids.len() > 1);
        let effects = |id: &String| {
            let core = model.lock().unwrap();
            core.scene.node(id).unwrap().props.effects.len()
        };
        assert_eq!(
            ids.iter().map(effects).sum::<usize>(),
            ids.len(),
            "all write"
        );
        mc.event(chora_scene::Event::AnimationDone {
            node: Some(ids[0].clone()),
            output: None,
        })
        .unwrap();
        assert_eq!(ids.iter().map(effects).sum::<usize>(), 0);
        assert!(mc.writing.is_empty());
    }

    /// A panel below the text area of the page shows nothing while it
    /// writes, so it gets no write effect: the end of the write then
    /// changes the few panels that show, not 300 (FLK-MC-SCALE: 300 effect
    /// updates held the loop of mc for 0.4 s, 6 s under load, and the
    /// next `settings.set` waited behind them).
    #[test]
    fn a_panel_below_the_page_gets_no_write_effect() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("write-below", [640, 480]);
        mc.shader = "/write.frag".into();
        let panels: Vec<serde_json::Value> = (0..300)
            .map(|i| {
                json!({"id": format!("p{i}"), "cell": [i % 20, i / 20, 1, 1],
                    "title": format!("T{i}"), "lines": [format!("{i}\tline")]})
            })
            .collect();
        mc.method(
            "scene.save",
            json!({"name": "many", "grid": [20, 15], "panels": panels}),
        )
        .unwrap();
        mc.show("many", true).unwrap();
        let effects = |id: &str| {
            let core = model.lock().unwrap();
            core.scene
                .node(&super::panel_id("many", id))
                .unwrap()
                .props
                .effects
                .len()
        };
        let writing = (0..300).filter(|i| effects(&format!("p{i}")) > 0).count();
        assert_eq!(effects("p0"), 1, "the first panel writes");
        assert_eq!(effects("p299"), 0, "the last is far below the page");
        assert!(writing < 100, "{writing} of 300 panels write");
    }

    /// 1.6 s and 7.8 s of the demo of 12-23: the helper put another title
    /// over the brief, and the whole brief went blank and wrote itself
    /// again. The lines that stay, here one that wraps into two rows, keep
    /// standing; only the title and the lines after them are written.
    #[test]
    fn the_lines_that_stay_do_not_write_themselves_again() {
        use chora_kit::runtime::Plugin as _;
        let core = chora_kit::testing::FakeCore::start();
        let model = core.model();
        let line = std::sync::Arc::new(std::sync::Mutex::new(0.0));
        let high = line.clone();
        core.respond(move |method, params| {
            let lines = params["selector"].as_str()?.ends_with("-brief-lines");
            let laid = [0.0, 0.0, 400.0, 2.0 * *high.lock().unwrap()];
            (method == "scene.query" && lines).then(|| json!([{"rects": {"test": laid}}]))
        });
        let mut mc = crate::testing::mc_on(&core, "write-kept", [1920, 1080]);
        mc.shader = "/write.frag".into();
        *line.lock().unwrap() = mc.ty("body", None).line;
        let panel = json!({"id": "brief", "cell": [0, 0, 1, 1], "title": "Good morning",
            "lines": ["2 entries today, the next at 09:30: Standup."]});
        let save = json!({"name": "day", "grid": [1, 1], "panels": [panel]});
        mc.method("scene.save", save).unwrap();
        mc.show("day", true).unwrap();
        let mut set = |title: &str, lines: &[&str]| {
            let to = json!({"scene": "day", "panel": "brief", "title": title, "lines": lines});
            mc.method("panel.set", to).unwrap();
            let core = model.lock().unwrap();
            let id = super::panel_id("day", "brief");
            let effects = &core.scene.node(&id).unwrap().props.effects;
            effects.first().map(|e| e.uniforms.clone())
        };
        let entries = "2 entries today, the next at 09:30: Standup.";
        let all = set("Record a screencast", &[entries, "", "Also due: plants."]).unwrap();
        assert_eq!(all["kept"], super::Uniform::Vector(vec![0.0, 2.0]));
        let super::Uniform::Vector(rows) = &all["rows"] else {
            panic!("rows: {all:?}");
        };
        assert!(
            (rows[2] - 3.0).abs() < 1e-9,
            "a title and two lines: {rows:?}"
        );
        let fewer = set("Record a screencast", &[entries]);
        assert!(fewer.is_none(), "nothing is new: {fewer:?}");
    }

    /// A build removes the nodes whose write animation runs and makes new
    /// ones without it, so no end of it comes: mc is quiet at once, not
    /// busy with a write that nobody finishes (mc-49).
    #[test]
    fn a_build_in_the_midst_of_a_write_leaves_mc_quiet() {
        let (mut mc, model) = crate::testing::mc("write-build", [1920, 1080]);
        mc.shader = "/write.frag".into();
        mc.show("agenda", true).unwrap();
        assert_eq!(panel_effects(&mc, &model, "agenda"), 1, "it writes");
        assert!(!mc.writing.is_empty());
        mc.build().unwrap();
        assert_eq!(
            panel_effects(&mc, &model, "agenda"),
            0,
            "the new node rests"
        );
        assert_eq!(
            busy_words(&mc, "write:"),
            Vec::<String>::new(),
            "mc waits for the end of a write that was removed"
        );
    }

    /// The words of `busy` that start with a prefix.
    fn busy_words(mc: &super::Mc, prefix: &str) -> Vec<String> {
        use chora_kit::runtime::Plugin as _;
        let state = mc.state().unwrap();
        let busy = state["busy"].as_array().unwrap();
        (busy.iter().filter_map(|b| b.as_str()))
            .filter(|b| b.starts_with(prefix))
            .map(str::to_owned)
            .collect()
    }

    /// Tells mc that every fade that it waits for ended.
    fn end_fades(mc: &mut super::Mc) {
        use chora_kit::runtime::Plugin as _;
        for word in busy_words(mc, "fade:") {
            mc.event(chora_scene::Event::AnimationDone {
                node: Some(word.trim_start_matches("fade:").to_owned()),
                output: None,
            })
            .unwrap();
        }
    }

    /// A page turn cross-fades its regions for a moment: both sets are
    /// shown then, so mc is busy until the end of each fade, and a check
    /// that waits for quiet never reads two sets one over the other
    /// (mc-48).
    #[test]
    fn a_cross_fade_keeps_mc_busy_until_its_end() {
        let (mut mc, _model) = crate::testing::mc("fade-busy", [1920, 1080]);
        mc.show("agenda", true).unwrap();
        end_fades(&mut mc);
        assert_eq!(busy_words(&mc, "fade:"), Vec::<String>::new());
        mc.show("morning", true).unwrap();
        assert!(
            !busy_words(&mc, "fade:").is_empty(),
            "the cross-fade of the page is not busy"
        );
        end_fades(&mut mc);
        assert_eq!(
            busy_words(&mc, "fade:"),
            Vec::<String>::new(),
            "the fades ended"
        );
    }

    /// A change of the theme fades the colors and cross-fades the regions
    /// through one transaction: mc is busy until their end, like for a
    /// page turn (pr2-1, rv-2).
    #[test]
    fn a_theme_change_keeps_mc_busy_until_its_fades_end() {
        let (mut mc, _model) = crate::testing::mc("theme-busy", [1920, 1080]);
        mc.show("agenda", true).unwrap();
        end_fades(&mut mc);
        assert_eq!(busy_words(&mc, "fade:"), Vec::<String>::new());
        assert!(mc.recolor().unwrap(), "the core takes the recolor");
        assert!(
            !busy_words(&mc, "fade:").is_empty(),
            "the fades of a theme change are not busy"
        );
        end_fades(&mut mc);
        assert_eq!(busy_words(&mc, "fade:"), Vec::<String>::new());
    }

    /// The removal of a scene forgets its own nodes, not those of a scene
    /// whose name starts with the same letters (rv-1 of mc-fix).
    #[test]
    fn removing_a_scene_keeps_the_fade_of_a_sibling_that_shares_its_prefix() {
        let (mut mc, _model) = crate::testing::mc("sibling", [1920, 1080]);
        let fade = |id: String| Command::Animate {
            id,
            props: PropsUpdate {
                opacity: Some(0.0),
                ..PropsUpdate::default()
            },
            duration: 250.0,
            easing: chora_scene::Easing::EaseInOut,
        };
        let sibling = super::panel_id("foot-server", "today");
        let today_x = super::panel_id("foot", "today-x");
        mc.note_writes(&[
            fade(super::panel_id("foot", "today")),
            fade(sibling.clone()),
            fade(today_x.clone()),
            fade(super::page_id("foot")),
        ]);
        mc.note_writes(&[Command::Remove {
            id: super::scene_id("foot"),
            to: None,
        }]);
        assert_eq!(
            busy_words(&mc, "fade:"),
            vec![format!("fade:{sibling}")],
            "only the nodes of scene foot are forgotten"
        );
        mc.note_writes(&[
            fade(today_x.clone()),
            fade(super::panel_id("foot", "today")),
        ]);
        mc.note_writes(&[Command::Remove {
            id: super::panel_id("foot", "today"),
            to: None,
        }]);
        assert!(busy_words(&mc, "fade:").contains(&format!("fade:{today_x}")));
    }

    /// After the watchdog of the core dropped the effects of mc, a scene
    /// shows without the write effect until the settings change.
    #[test]
    fn dropped_effects_stay_off_until_the_settings_change() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("dropped", [1920, 1080]);
        mc.shader = "/write.frag".into();
        assert!(super::EVENTS.contains(&"effects.dropped"));
        mc.event(chora_scene::Event::EffectsDropped {
            client: super::NAME.into(),
        })
        .unwrap();
        mc.show("agenda", true).unwrap();
        assert_eq!(panel_effects(&mc, &model, "agenda"), 0, "no shader");
        mc.event(chora_scene::Event::EffectsDropped {
            client: "other".into(),
        })
        .unwrap();
        mc.settings_changed().unwrap();
        mc.show("morning", true).unwrap();
        assert_eq!(panel_effects(&mc, &model, "morning"), 1, "it writes again");
    }

    /// New settings change the grabs. A binding that stays is never
    /// free in between, where its key would reach a window: mc lets no
    /// binding go that it grabs again.
    #[test]
    fn new_settings_keep_the_bindings_that_stay() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("kept-grabs", [1920, 1080]);
        mc.grab_all().unwrap();
        assert!(mc.rt.action("Super+F1").is_some());
        mc.settings_changed().unwrap();
        assert_eq!(model.lock().unwrap().ungrabs, [""; 0]);
        assert!(mc.rt.action("Super+F1").is_some());
    }

    /// An end of a write animation that mc answers before it hears of
    /// the drop puts the blur back after the core removed it. The drop
    /// clears the effects of the panels once more, and the change of the
    /// settings that allows shaders again brings the blur back, also
    /// when only the theme changed.
    #[test]
    fn a_drop_clears_the_blur_and_the_settings_bring_it_back() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("blur", [1920, 1080]);
        mc.blur = "/blur.frag".into();
        mc.scenes.get_mut("agenda").unwrap().panels[0].blur = Some(4.0);
        mc.build().unwrap();
        assert_eq!(panel_effects(&mc, &model, "agenda"), 1, "it blurs");
        mc.event(chora_scene::Event::EffectsDropped {
            client: super::NAME.into(),
        })
        .unwrap();
        assert_eq!(panel_effects(&mc, &model, "agenda"), 0, "the drop");
        mc.settings_changed().unwrap();
        assert_eq!(panel_effects(&mc, &model, "agenda"), 1, "it blurs again");
    }

    /// A change of the write time or of the write switch changes no node
    /// that stands: new text reads them when it writes. The settings
    /// then rebuild nothing (the 300-panel scene took 3 s for it).
    #[test]
    fn a_write_setting_that_changes_no_look_rebuilds_nothing() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("write-only", [1920, 1080]);
        mc.settings_changed().unwrap();
        let before = model.lock().unwrap().queries;
        mc.settings.value.write.duration_ms = 300.0;
        mc.settings_changed().unwrap();
        mc.settings.value.write.enabled = false;
        mc.settings_changed().unwrap();
        assert_eq!(model.lock().unwrap().queries, before, "no build ran");
        assert_eq!(mc.shape, Some(mc.shape_of()));
    }

    /// A query costs the core a walk over the scene, so a scene of 300
    /// panels must not ask one per title and row: the alignment of a
    /// scene reads all rects with one query.
    #[test]
    fn a_scene_aligns_with_one_query() {
        let (mut mc, model) = crate::testing::mc("one-query", [1920, 1080]);
        let rows = |i: u32| vec![format!("{i}\tone"), format!("{i}\ttwo")];
        let scene = mc.scenes.get_mut("mission").unwrap();
        for (i, panel) in (0..).zip(&mut scene.panels) {
            panel.title = format!("T{i}");
            panel.lines = rows(i);
        }
        mc.build().unwrap();
        let before = model.lock().unwrap().queries;
        mc.align("mission").unwrap();
        assert_eq!(model.lock().unwrap().queries - before, 1);
    }

    /// Each round trip waits behind a frame of the core. One for each line
    /// of the column held a window that came to mc back for 200 ms: the
    /// regions ask for the places of all their lines at once.
    #[test]
    fn a_shown_scene_measures_its_regions_in_one_round_trip() {
        let (mut mc, model) = crate::testing::mc("one-trip", [1920, 1080]);
        let asked = || {
            let core = model.lock().unwrap();
            (core.queries, core.round_trips)
        };
        let before = asked();
        mc.show("mission", true).unwrap();
        let after = asked();
        let (queries, trips) = (after.0 - before.0, after.1 - before.1);
        assert!(queries > 20, "the column shows its keys: {queries} queries");
        assert!(trips < 12, "{trips} round trips for {queries} queries");
    }

    /// The window that mc hands away leaves the keyboard to its receiver:
    /// mc sends no focus while it leaves the scene of the window.
    #[test]
    fn a_handed_window_leaves_the_focus_to_its_receiver() {
        use chora_kit::give::Give;
        let (mut mc, model) = crate::testing::mc("handed", [1920, 1080]);
        mc.show("agenda", true).unwrap();
        let info = chora_scene::SurfaceInfo::default();
        model.lock().unwrap().scene.add_surface("s1", info);
        model.lock().unwrap().scene.reserve("s1", Some("mc"));
        mc.apply(vec![chora_scene::Command::Attach {
            surface: "s1".into(),
            parent: crate::scene_id("agenda"),
        }])
        .unwrap();
        let claim = chora_scene::Command::Create {
            id: "xp-claim".into(),
            kind: chora_scene::NodeKind::Group,
            parent: "root".into(),
            props: chora_scene::PropsUpdate {
                claim: Some(Some([0.0, 0.0, 10.0, 10.0])),
                ..chora_scene::PropsUpdate::default()
            },
        };
        model.lock().unwrap().scene.apply("xp", &[claim]).unwrap();
        mc.windows.insert("agenda".into(), "s1".into());
        mc.book.keep("s1");
        mc.focus.surface = Some("s1".into());
        let before = model.lock().unwrap().focuses.len();
        mc.give(Give {
            surface: "s1".into(),
            to: "xp".into(),
            grab: None,
            stay: false,
        })
        .unwrap();
        let focuses = model.lock().unwrap().focuses.split_off(before);
        assert!(
            focuses.is_empty(),
            "mc sent a focus after the hand: {focuses:?}"
        );
        assert_eq!(mc.focus.surface, None);
    }

    /// `panel.set` is unprivileged and rewrote the columns of the agents,
    /// the words that the page shows as the agent's, and the list of the
    /// overview (review security a r1, MC-03 alias): mc writes those alone.
    #[test]
    fn panel_set_refuses_the_scenes_that_mc_writes_itself() {
        use chora_kit::runtime::Plugin as _;
        use serde_json::json;
        let (mut mc, _) = crate::testing::mc("own-panels", [1920, 1080]);
        for (scene, panel) in [("agents", "agent-1"), ("overview", "scenes")] {
            let before = mc.scenes[scene].panels.clone();
            let set = json!({"scene": scene, "panel": panel, "title": "Run it", "lines": ["rm"]});
            assert!(mc.method("panel.set", set).is_err(), "panel.set {scene}");
            assert!(
                mc.scenes[scene].panels == before,
                "{scene} changed although panel.set was refused"
            );
        }
        let lines = json!({"scene": "agenda", "panel": "today", "lines": ["09:00\tStand-up"]});
        mc.method("panel.set", lines).unwrap();
    }

    /// The notifications are the notification server's: `notify.push` of mc shows
    /// through `notify.show` as `chora_kit::notice` does, a critical one
    /// until the person closes it, and `notify.clear` closes what mc
    /// showed, once per id (the fake server gives both the id 7).
    #[test]
    fn notify_push_shows_through_chora_notify_and_clear_closes_it() {
        use chora_kit::{runtime::Plugin as _, testing::FakeCore};
        use serde_json::json;
        let core = FakeCore::start();
        core.answer_with("notify.show", json!({"id": 7}));
        let mut mc = crate::testing::mc_on(&core, "forward", [1280, 800]);
        let push = json!({"title": "Disk", "body": "full", "urgency": "critical"});
        mc.method("notify.push", push).unwrap();
        mc.method("notify.push", json!({"title": "Update"}))
            .unwrap();
        mc.method("notify.clear", json!({})).unwrap();
        let sent: Vec<_> = (core.model().lock().unwrap().called.iter())
            .filter(|c| c["client"] == "notify" && c["method"] != "state.get")
            .map(|c| (c["method"].clone(), c["params"].clone()))
            .collect();
        let show = |summary, body, expire_ms, urgency| {
            json!({"app": "mc", "replaces": null, "icon": "", "summary": summary,
                   "body": body, "expire_ms": expire_ms, "urgency": urgency})
        };
        assert_eq!(
            sent,
            [
                (
                    json!("notify.show"),
                    show("Urgent: Disk", "full", 0, "critical")
                ),
                (json!("notify.show"), show("Update", "", -1, "normal")),
                (json!("notify.close"), json!({"id": 7})),
            ]
        );
    }

    /// The page ends over the card that the notice server reports, and
    /// the header before the pill that the HUD host draws (rmm1-2), not at
    /// a distance that mc keeps for itself.
    #[test]
    fn the_page_and_the_header_end_by_the_rects_of_the_servers() {
        use chora_kit::testing::FakeCore;
        use serde_json::json;
        let core = FakeCore::start().selecting();
        core.answer_with(
            "state.get",
            json!({"shown": [{"rect": [160, 500, 291, 79]}]}),
        );
        let mc = crate::testing::mc_on(&core, "rooms-card", [1280, 720]);
        let [_, top, _, height] = mc.geometry("agenda").unwrap().text;
        assert_eq!(
            mc.card_room(),
            220.0,
            "the room is the card's top to the foot"
        );
        assert!(
            top + height <= 500.0,
            "the page reaches under the card: {}",
            top + height
        );
    }

    /// mc on a fake core whose notice server shows a card at `rect`.
    fn with_card(dir: &str, rect: &serde_json::Value) -> (crate::Mc, chora_kit::testing::FakeCore) {
        let core = chora_kit::testing::FakeCore::start().selecting();
        core.answer_with("state.get", serde_json::json!({"shown": [{"rect": rect}]}));
        let mc = crate::testing::mc_on(&core, dir, [1280, 720]);
        (mc, core)
    }

    /// A card that mc shows itself is a room of the page in the same round,
    /// not at the next tick of the rooms (rpe-2).
    #[test]
    fn a_card_that_mc_pushes_takes_its_room_at_once() {
        use chora_kit::runtime::Plugin as _;
        let core = chora_kit::testing::FakeCore::start().selecting();
        core.answer_with("state.get", serde_json::json!({"shown": []}));
        core.answer_with("notify.show", serde_json::json!({"id": 3}));
        let mut mc = crate::testing::mc_on(&core, "rooms-push", [1280, 720]);
        assert_eq!(mc.card_room(), mc.foot_room());
        core.answer_with(
            "state.get",
            serde_json::json!({"shown": [{"rect": [160, 500, 291, 79]}]}),
        );
        mc.method("notify.push", serde_json::json!({"title": "Timer"}))
            .unwrap();
        assert_eq!(mc.card_room(), 220.0, "the card takes its room in the push");
    }

    /// A card at the top or in the middle of the output is not under the
    /// page: the page stays whole (rmm2-1).
    #[test]
    fn a_card_at_the_top_or_the_middle_leaves_the_page_whole() {
        for (name, rect) in [("top", [160, 20, 291, 79]), ("mid", [160, 300, 291, 79])] {
            let (mut mc, _core) = with_card(&format!("rooms-{name}"), &serde_json::json!(rect));
            mc.learn_rooms().unwrap();
            assert_eq!(
                mc.card_room(),
                mc.foot_room(),
                "a {name} card takes no room at the foot"
            );
        }
    }

    /// A card on another output is no room of this one (rmm2-1).
    #[test]
    fn a_card_on_another_output_leaves_the_page_whole() {
        let (mut mc, _core) = with_card("rooms-far", &serde_json::json!([160, 1400, 291, 79]));
        mc.learn_rooms().unwrap();
        assert_eq!(
            mc.card_room(),
            mc.foot_room(),
            "below the output is not under the page"
        );
    }

    /// A card that fits the room of the footer never reflows the pages,
    /// and a tall one does not leave the page short after it closes
    /// (rmm2-2).
    #[test]
    fn a_card_of_another_height_leaves_the_pages_alone() {
        let (mut mc, core) = with_card("rooms-height", &serde_json::json!([160, 670, 291, 50]));
        let log = core.record(|method, params| {
            (method == "scene.apply"
                && params
                    .to_string()
                    .contains(r#"{"remove":{"id":"mc-s-agenda-page""#))
            .then(|| "rebuilt".to_owned())
        });
        mc.learn_rooms().unwrap();
        assert_eq!(
            mc.card_room(),
            mc.foot_room(),
            "a short card (room 50) keeps the room"
        );
        assert!(
            log.lock().unwrap().is_empty(),
            "no page rebuilt for a short card"
        );
        core.answer_with(
            "state.get",
            serde_json::json!({"shown": [{"rect": [160, 500, 291, 220]}]}),
        );
        mc.learn_rooms().unwrap();
        assert!(mc.card_room() > mc.foot_room(), "a tall card takes more");
        core.answer_with("state.get", serde_json::json!({"shown": []}));
        mc.learn_rooms().unwrap();
        assert_eq!(
            mc.card_room(),
            mc.foot_room(),
            "the page is whole after the tall card closed"
        );
    }

    /// A pill that moves redraws the header and sends no page rebuild
    /// (rmm2-5; the pill read at 1000 and no node says so now): the flake of the chat click returns when it does.
    #[test]
    fn a_moved_pill_sends_no_page_rebuild() {
        let core = chora_kit::testing::FakeCore::start().selecting();
        let mut mc = crate::testing::mc_on(&core, "rooms-pill", [1280, 720]);
        mc.rooms.pill_left = Some(1000.0);
        let log = core.record(|method, params| {
            (method == "scene.apply"
                && params
                    .to_string()
                    .contains(r#"{"remove":{"id":"mc-s-agenda-page""#))
            .then(|| "rebuilt".to_owned())
        });
        mc.learn_rooms().unwrap();
        assert_eq!(mc.rooms.pill_left, None, "the pill moved");
        assert!(log.lock().unwrap().is_empty(), "the pages stay");
    }

    /// A rebuild of the pages shows no frame of the head in another
    /// place: the new title stands aligned in the transaction that
    /// creates it, from what the old page measured (rpm2-5 b).
    #[test]
    fn a_rebuild_creates_the_head_where_it_stays() {
        let core = chora_kit::testing::FakeCore::start().selecting();
        let nodes = serde_json::json!([
            {"id": "mc-s-agenda-chapter-number", "rects": {"HEADLESS-1": [160.0, 56.0, 34.0, 56.0]}},
            {"id": "mc-s-agenda-chapter-title", "rects": {"HEADLESS-1": [214.0, 56.0, 300.0, 56.0]}},
        ]);
        core.respond(move |method, params| {
            let text = params["selector"]
                .as_str()
                .is_some_and(|s| s.contains("kind:text"));
            (method == "scene.query" && text).then(|| nodes.clone())
        });
        let mut mc = crate::testing::mc_on(&core, "rebuild-head", [1280, 720]);
        let log = core.record(|method, params| {
            let text = params.to_string();
            (method == "scene.apply"
                && text.contains(r#""create":{"id":"mc-s-agenda-chapter-title""#))
            .then_some(text)
        });
        mc.rebuild_pages().unwrap();
        let first = log.lock().unwrap().first().cloned().unwrap_or_default();
        assert!(
            first.contains(r#""update":{"id":"mc-s-agenda-chapter-title""#),
            "the title is created at a guess and moves in the next transaction: {first}"
        );
    }

    /// A page with a text of a panel that reaches under the edge of the
    /// page shows the mark that more follows; a page that shows whole shows
    /// none (rmm1-4).
    #[test]
    fn a_page_with_text_under_its_edge_shows_the_mark() {
        let (mut mc, _model) = crate::testing::mc("more-mark", [1280, 720]);
        mc.show("morning", false).unwrap();
        let panel = (mc.scenes.get_mut("morning").unwrap().panels.iter_mut())
            .find(|p| p.id == "overnight")
            .unwrap();
        panel.lines = vec!["Then".into(), "Serve it at once.".into()];
        let edge = {
            let [_, y, _, h] = mc.geometry("morning").unwrap().text;
            y + h
        };
        let shown = |mc: &crate::Mc, bottom: f64| {
            let lines = [160.0, edge - 80.0, 600.0, bottom - edge + 80.0];
            let rects =
                crate::HashMap::from([("mc-s-morning-panels-overnight-lines".into(), lines)]);
            match mc.more_update("morning", &rects) {
                Some(Command::Update { props, .. }) => props.visible,
                other => panic!("no update of the mark: {other:?}"),
            }
        };
        assert_eq!(
            shown(&mc, edge + 30.0),
            Some(true),
            "a line is under the edge"
        );
        assert_eq!(shown(&mc, edge), Some(false), "the text ends on the edge");
    }

    /// A key of `input.inject` turned the page, or went back along the
    /// pages, as the key of a person (review security a r2, MINOR 4): the
    /// keys of the page are the person's, as the bindings are.
    #[test]
    fn an_injected_key_does_not_turn_the_page() {
        let (mut mc, _) = crate::testing::mc("injected-page-key", [1280, 800]);
        mc.show("agenda", true).unwrap();
        press_key_from(&mut mc, "Right", &[], true);
        assert_eq!(mc.current.as_deref(), Some("agenda"), "Right injected");
        press_key_from(&mut mc, "Right", &[], false);
        assert_eq!(mc.current.as_deref(), Some("morning"), "Right of a person");
        press_key_from(&mut mc, "Escape", &[], true);
        assert_eq!(mc.current.as_deref(), Some("morning"), "Escape injected");
        press_key_from(&mut mc, "Escape", &[], false);
        assert_eq!(mc.current.as_deref(), Some("agenda"), "Escape of a person");
    }

    fn mark_opacity(model: &crate::testing::Model, id: &str) -> Option<f64> {
        Some(model.lock().unwrap().scene.node(id)?.props.opacity)
    }

    /// The hover mark of a hit shows for a pointer of a person and stays
    /// out for a pointer that `input.inject` moves.
    #[test]
    fn an_injected_pointer_event_does_not_reach_the_hover_of_mc() {
        use chora_kit::runtime::Plugin as _;
        let (mut mc, model) = crate::testing::mc("injected-hover", [1280, 800]);
        mc.show("agenda", false).unwrap();
        let hit = "mc-s-agenda-chapter-head-hit";
        let mark = "mc-s-agenda-chapter-head-mark";
        let entered = |injected| chora_scene::Event::PointerEntered {
            node: hit.to_owned(),
            moved: true,
            injected,
        };
        mc.event(entered(true)).unwrap();
        assert_ne!(mark_opacity(&model, mark), Some(1.0), "a program hovered");
        mc.event(entered(false)).unwrap();
        assert_eq!(mark_opacity(&model, mark), Some(1.0), "a person hovered");
    }
}

/// A plugin on the fake core of the kit, for the tests of this crate.
#[cfg(test)]
mod testing {
    use chora_kit::{settings, testing::FakeCore};
    use chora_scene::{OutputInfo, Transform};

    use crate::{Mc, NAME, config};

    pub use chora_kit::testing::{Model, has, text};

    /// A plugin on a fake core with the default settings, no scene files,
    /// one output of `size` and its nodes built; and the model.
    pub fn mc(dir: &str, size: [i32; 2]) -> (Mc, Model) {
        let core = FakeCore::start();
        (mc_on(&core, dir, size), core.model())
    }

    /// A chord that arrives while the nodes of mc stand and no key is held
    /// has no holder, and the core drops it (sh-44, sh-47). The bindings
    /// of the settings are held before the first node exists; those that
    /// need the claim of the build (drag, volume) follow it.
    #[test]
    fn mc_holds_its_keys_before_its_first_node_exists() {
        let core = FakeCore::start();
        core.outputs(serde_json::json!([OutputInfo {
            name: "test".into(),
            position: [0, 0],
            size: [800, 600],
            scale: 1.0,
            camera: Transform::IDENTITY,
            work_area: [0, 0, 800, 600],
            default_work_area: [0; 4],
            is_virtual: None,
            owner: None,
        }]));
        let calls = core.record(|method, params| match method {
            "input.grab" => Some("grab".to_owned()),
            "scene.apply" if params.to_string().contains("\"create\"") => Some("create".to_owned()),
            _ => None,
        });
        let mut rt = core.runtime(NAME);
        rt.pin_accepts_injected(false);
        let dir = chora_kit::testing::TempDir::unmade("chora-mc-grabs-first").keep();
        let settings = settings::File::load(dir.join("chora-mc.yaml"), config::DEFAULT).unwrap();
        let mut mc = Mc::new(
            rt,
            settings,
            dir.join("scenes"),
            [dir.join("write.frag"), dir.join("blur.frag")],
        );
        mc.start(Vec::new()).unwrap();
        let calls = calls.lock().unwrap().clone();
        let grab = calls.iter().position(|m| m == "grab");
        let create = calls.iter().position(|m| m == "create");
        assert!(
            grab.is_some() && create.is_some(),
            "mc grabs and builds: {calls:?}"
        );
        assert!(
            grab < create,
            "the first node exists before the first key is held: {:?}",
            &calls[..calls.len().min(4)]
        );
    }

    /// As [`mc`], on a fake core of the test.
    pub fn mc_on(core: &FakeCore, dir: &str, size: [i32; 2]) -> Mc {
        let mut mc = unbuilt_on(core, dir, size);
        mc.build().unwrap();
        mc
    }

    /// As [`mc_on`], without the build: a second mc on a core that kept
    /// the nodes of the first, as after a restart, builds in `start`.
    pub fn unbuilt_on(core: &FakeCore, dir: &str, size: [i32; 2]) -> Mc {
        let mut rt = core.runtime(NAME);
        rt.pin_accepts_injected(false);
        let dir = chora_kit::testing::TempDir::unmade(&format!("chora-mc-{dir}")).keep();
        let file = dir.join("chora-mc.yaml");
        let settings = settings::File::load(file, config::DEFAULT).unwrap();
        let mut mc = Mc::new(
            rt,
            settings,
            dir.join("scenes"),
            [dir.join("write.frag"), dir.join("blur.frag")],
        );
        mc.output = Some(OutputInfo {
            name: "test".into(),
            position: [0, 0],
            size,
            scale: 1.0,
            camera: Transform::IDENTITY,
            work_area: [0, 0, size[0], size[1]],
            default_work_area: [0; 4],
            is_virtual: None,
            owner: None,
        });
        mc
    }
}
