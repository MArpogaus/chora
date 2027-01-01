//! chora-construct, steps K1, K2a and K5 (D66, D75): a light, foggy
//! space with a horizon, a walk on a leash, and panes that stand in it:
//! windows, and node trees of other plugins such as mc scenes. The space
//! is a 3D context of the core, which sorts the panes and casts the ray
//! of the pointer, so a window of the construct takes clicks and keys in
//! its tilted pane. A key flies into a pane until it covers the output
//! at 1:1; then the window itself shows, sharp, with the keyboard. A
//! binding flies out again.
//!
//! A construct is a file of panes (F17). As the flavor, the plugin owns
//! its windows. With `--overlay` it waits beside another flavor until
//! `construct.load`, and then covers the output from its screen root
//! (`screen:NAME`), so that no camera changes hands (F20); its program
//! panes show windows of the other flavor, which gets the keyboard
//! requests for them (D31).
//!
//! Files: `plugin` (the `Plugin` impl), `input`, `panes`, `scene`,
//! `adopt`, `camera`, `frame`, `list` (window list and give menu),
//! `overlay` (HUD glue), `faces` (the card of a face that starts or
//! failed), `voice` (voice glue), `methods` (the `construct.*`
//! methods), `rest` (the cameras of the other screens), `screens`
//! (which one is in use), `held` (a window in full view on another one),
//! `space` (camera math), `hud`, `config` and `file`.
//!
//! Step K2b: a window list shows the windows without a visible pane, and
//! a choice flies to the pane or takes the window of another client as a
//! pane (F29, F30). Such a window only shows through a node texture; the
//! construct changes none of its props, so its owner, any window manager,
//! has it back in full when the pane or the construct goes (F31).

#![allow(
    clippy::print_stderr,
    reason = "a plugin logs to stderr, which the session keeps"
)]

mod adopt;
mod camera;
mod card;
mod command;
mod config;
mod cube;
mod cylinder;
mod dialog;
mod doors;
mod faces;
mod file;
mod float;
mod frame;
mod geometry;
mod glass;
mod held;
mod hint_bar;
mod hints;
mod hud;
mod input;
mod keys;
mod labels;
mod lifecycle;
mod list;
mod log;
mod menus;
mod methods;
mod modes;
mod names;
mod note;
mod notice;
mod overlay;
mod overview;
mod panes;
mod plugin;
mod pull;
mod put;
mod recent;
mod rest;
mod ring;
mod scene;
mod screens;
mod shaders;
mod space;
mod splash;
mod stand;
mod start;
mod state;
mod stride;
mod view;
mod voice;
mod wm;
mod wobble;

use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::PathBuf,
    process::ExitCode,
    time::{Duration, Instant},
};

use crate::{
    camera::{moved, takes_the_camera, window_flown_into},
    config::{Action, Config, Own},
    file::{Kind, PaneFile},
    hud::{LIST, LIST_ROWS, Look, Metrics},
    methods::{Fly, GlideTo, ManagerPane, MovePane, Named, OpenCube, ResizePane, exported_methods},
    panes::{PaneLook, create, handed_over, mirror_size, shadow_w, shadow_z, update, vec3},
    space::{Lens, Pose},
};
use chora_kit::{
    actions::System,
    effects,
    give::{self, Give},
    runtime::{self, Plugin, Runtime},
    settings::{self, Store},
};
use chora_scene::{
    Command, Event, InputMode, Node, NodeKind, NodeTexture, OutputInfo, OutputTexture, PropsUpdate,
    ToplevelState, Transform, Uniform,
    ipc::{ClientError, ExportMethod, Filter, PressState, Query, RpcError},
    overlay_id,
};

use clap::Parser;
use serde::Deserialize;
use serde_json::{Value, json};

/// The client name, and the id of the group of the space.
const NAME: &str = "construct";
const FOG: &str = "construct-fog";
/// A plain rect of the colour of the space under the fog: it shows when
/// the watchdog takes the shaders away.
const SKY: &str = "construct-sky";
/// The fog renders at a fraction of the output and scales up: a half on
/// a GPU, so that the fine scratches of the marble show, and a quarter
/// on a software renderer, for which a larger shader is too slow.
fn fog_scale(software: bool) -> f64 {
    if software { 4.0 } else { 2.0 }
}
/// The mirror images of the panes in the ground, under the panes.
const MIRRORS: &str = "construct-mirrors";
/// A mirror image renders at this fraction of its pane: a little soft.
const MIRROR_SCALE: f64 = 2.0;
/// The fog shader draws the shadows of this many panes, the nearest.
const SHADOWS: usize = 8;
/// The 3D context of the space: a group of the output's size with the
/// perspective of the lens (D75), and in it the camera group, whose
/// transform is the pose.
const SPACE: &str = "construct-space";
const POSE: &str = "construct-pose";
const PANES: &str = "construct-panes";
/// The windows of the construct without a pane, hidden under the sky.
const WINDOWS: &str = "construct-windows";
/// The window that the camera is in, over the space.
const FRONT: &str = "construct-front";
/// The glow of the focused pane, under it in the group of the panes; it
/// renders at this fraction of its size and scales up.
const FOCUS: &str = "construct-focus";
const FOCUS_SCALE: f64 = 4.0;
/// A clear rect over the space: it takes the drags, clicks, the wheel
/// and, through `focus_node`, the keys of the walk.
const LOOK: &str = "construct-look";
/// The prefix of the rows of the window list (F29).
const LIST_ROW: &str = "construct-list-row-";
const FOG_SHADER: &str = include_str!("../fog.frag");
const PANE_SHADER: &str = include_str!("../pane.frag");
const SOURCE_SHADER: &str = include_str!("../source.frag");
const MIRROR_SHADER: &str = include_str!("../mirror.frag");
const GLASS_SHADER: &str = include_str!("../glass.frag");
/// The focus glow: the glow of `glass.frag` alone, without time.
const GLOW_SHADER: &str = include_str!("../glow.frag");
/// The shadow of a glass surface of the HUD.
const SHADOW_SHADER: &str = include_str!("../shadow.frag");
/// The thumbnail of a window in the window list.
const THUMB_SHADER: &str = include_str!("../thumb.frag");
/// The refusal of a note that finds no room in the view.
const NO_ROOM: &str = "no room in view";
/// How long the notice of a typed key that does nothing waits before it
/// shows again.
const KEYS_WALK_AGAIN: Duration = Duration::from_secs(10);
/// How long a notice of the construct shows, in milliseconds.
const NOTICE_MS: i32 = 4000;
/// The client name of the voice agent (docs/voice.md, section 10).
const VOICE: &str = "voice";
/// The left button, as Linux names it.
const BTN_LEFT: u32 = 272;
/// How long after the launcher starts its first new window becomes a
/// pane also beside another flavor, and how long a program pane waits
/// for its window.
const LAUNCHED: Duration = Duration::from_secs(60);

/// One step of a walk key, in logical pixels, and one turn, in radians.
const STEP: f64 = 90.0;
const TURN: f64 = 0.06;
/// The look of a drag, in radians per logical pixel.
const LOOK_RATE: f64 = 0.004;
/// The walk of the wheel, per logical pixel of scroll.
const WHEEL: f64 = 4.0;
/// The glide of a key step and of a fly-in or fly-out, in milliseconds.
const STEP_MS: f64 = 160.0;
const FLY_MS: f64 = 380.0;
/// The flight out of a pane to the space (dm-2): a flight that the eye
/// follows, not a snap.
const FLY_OUT_MS: f64 = 900.0;
/// How long a window lifts out of its face into a pane, in milliseconds
/// (dm-2).
const LIFT_MS: f64 = 700.0;
/// The share of the depth of the nearest corner of the cube within which
/// a held pane passes before it.
const PASSING: f64 = 0.97;
/// How far from the cube a held pane starts to come nearer, as a share of
/// the width of the view.
const NEARING: f64 = 0.2;
/// The frame time of a glide.
const FRAME: Duration = Duration::from_millis(16);
/// How often a plugin pane looks again for the node of its plugin.
const RETRY: Duration = Duration::from_secs(1);
/// The smallest and the largest side of a pane, in logical pixels.
const PANE_MIN: f64 = 100.0;
const PANE_MAX: f64 = 8192.0;

/// A spatial flavor: walk in a foggy space with program panes.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The settings file. Without it, chora-construct reads
    /// $XDG_CONFIG_HOME/chora/chora-construct.yaml if it exists, or the
    /// default.
    #[arg(long)]
    config: Option<PathBuf>,
    /// Print the default settings and exit.
    #[arg(long)]
    print_config: bool,
    /// Wait beside another flavor until `construct.load`, and show its
    /// windows without taking them.
    #[arg(long)]
    overlay: bool,
}

/// What a pane shows.
#[derive(Clone)]
enum Content {
    /// A window; its command if the construct started it.
    Window { command: Option<String> },
    /// The node of a plugin that it tags `meta:pane=SCENE`.
    Plugin { plugin: String, scene: String },
    /// A virtual output with the window manager of that client name on
    /// it (`wm.rs`); the source of the pane is the output.
    Manager { manager: String },
    /// A title and a text of the construct itself (`note.rs`); the source
    /// of the pane is the group that holds its card and its texts.
    Note { title: String, text: String },
}

/// A pane in the space.
#[derive(Clone)]
struct Pane {
    /// The short label for voice, unique in the space.
    name: String,
    /// The node that the pane shows: the surface of a window, or the
    /// node of a plugin.
    source: String,
    content: Content,
    /// The centre on the ground, (x, z).
    at: [f64; 2],
    /// The turn of its face about the y axis (F8): it faces the camera
    /// where the pane was placed, moved or flown into, and stays when
    /// the camera walks or looks around.
    yaw: f64,
    /// The size in logical pixels.
    size: [f64; 2],
    /// A window of another client, taken on request (F30): the pane goes
    /// without a close request, and the window stays with its owner.
    taken: bool,
    /// A window that the flavor attached and hides under the space.
    attached: bool,
    /// The person put the pane where it is, by a drag, a pull out of a
    /// face or a move: it stays in view when a cube stands back.
    placed: bool,
}

/// A window of the window list (F29): the label, the surface, its owner
/// and where its pane is: `shown`, `behind`, `far`, `aside` or `none`.
struct Entry {
    name: String,
    surface: String,
    owner: Option<String>,
    pane: &'static str,
    size: Option<[f64; 2]>,
}

impl Entry {
    fn json(&self) -> Value {
        json!({"name": self.name, "surface": self.surface, "owner": self.owner, "pane": self.pane})
    }
}

/// How a pane holds its window.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Hold {
    /// The construct owns the window and hides it under the space.
    Own,
    /// A window that the construct started beside another flavor, which
    /// owns it; the pane only shows it.
    Shown,
    /// A window of another client, taken on request (F30): the pane only
    /// shows it, and goes without a close request.
    Taken,
}

/// A row of the window list: a window, or a window manager to give the
/// window of the list to.
struct Row {
    label: String,
    note: String,
    /// The surface, or the client name of the window manager.
    target: String,
}

/// The open window list: the selected row, and the surface to give, for
/// the rows of the window managers.
struct ListState {
    sel: usize,
    give: Option<String>,
    /// The typed search; the rows are those whose name holds it.
    query: String,
    /// The row under the pointer.
    hovered: Option<usize>,
    /// When the list opened: a redraw within its fade-in carries on the
    /// fade, as an update of a node ends the animation of it where it is.
    opened: Instant,
}

/// A unique label from `base`, at most 32 characters, with `-2`, `-3`
/// and on after it.
///
/// ponytail: the label follows the pointer from the last press, drag
/// or release; a hover needs a pointer position event of the core.
fn unique(base: &str, taken: impl Fn(&str) -> bool) -> String {
    let base: String = base.trim().chars().take(32).collect();
    let base = if base.is_empty() { "pane".into() } else { base };
    if !taken(&base) {
        return base;
    }
    (2..=10_000)
        .map(|k| format!("{base}-{k}"))
        .find(|n| !taken(n))
        .unwrap_or_default()
}

/// The node of the pane of the window `surface`.
fn window_pane(surface: &str) -> String {
    format!("construct-pane-{surface}")
}

impl Pane {
    fn node(&self) -> String {
        match &self.content {
            Content::Window { .. } => window_pane(&self.source),
            Content::Plugin { .. } => format!("construct-plugin-{}", self.name),
            Content::Manager { manager } => format!("construct-manager-{manager}"),
            Content::Note { .. } => format!("construct-note-{}", self.name),
        }
    }

    /// The sampler that shows the source of the pane: a node, or the
    /// virtual output of a window manager.
    fn reads(&self) -> Uniform {
        match self.content {
            Content::Manager { .. } => Uniform::Output(OutputTexture {
                output: self.source.clone(),
            }),
            _ => Uniform::Texture(NodeTexture {
                node: self.source.clone(),
            }),
        }
    }

    /// Whether the pane passes the pointer into its source: the pane of
    /// a window manager, into its output.
    fn forwards(&self) -> Option<bool> {
        matches!(self.content, Content::Manager { .. }).then_some(true)
    }

    fn mirror(&self) -> String {
        format!("{}-mirror", self.node())
    }

    /// The node in the pane that shows its content: the shader node that
    /// shows the source through a node texture, or the card of a note; none
    /// for a window of the construct, which the pane holds itself.
    fn texture(&self) -> Option<String> {
        let note = matches!(self.content, Content::Note { .. });
        (note || !self.attached).then(|| format!("{}-source", self.node()))
    }

    /// The commands that remove the nodes of the pane.
    fn remove(&self) -> [Command; 2] {
        [self.node(), self.mirror()].map(|id| Command::Remove { id, to: None })
    }

    /// Puts the pane at `at`, its face to the camera at `eye`.
    fn put(&mut self, at: [f64; 2], eye: [f64; 2]) {
        self.at = at;
        self.yaw = space::facing(eye, at);
        self.placed = true;
    }

    /// Where the pane is: centre, size and yaw, as `space::sight` wants.
    fn spot(&self) -> ([f64; 2], [f64; 2], f64) {
        (self.at, self.size, self.yaw)
    }

    fn window(&self) -> Option<&str> {
        matches!(self.content, Content::Window { .. }).then_some(self.source.as_str())
    }

    /// The pane as a file has it; a window that the construct did not
    /// start has no command and stays out.
    fn file(&self) -> Option<PaneFile> {
        let content = match &self.content {
            Content::Window { command } => PaneFile {
                command: Some(command.clone()?),
                ..PaneFile::default()
            },
            Content::Plugin { plugin, scene } => PaneFile {
                kind: Kind::Plugin,
                plugin: Some(plugin.clone()),
                scene: Some(scene.clone()),
                ..PaneFile::default()
            },
            Content::Manager { manager } => PaneFile {
                kind: Kind::Manager,
                manager: Some(manager.clone()),
                ..PaneFile::default()
            },
            Content::Note { title, text } => PaneFile {
                kind: Kind::Note,
                title: Some(title.clone()),
                text: Some(text.clone()),
                ..PaneFile::default()
            },
        };
        Some(PaneFile {
            at: Some(self.at),
            yaw: Some(self.yaw),
            size: Some(self.size),
            placed: self.placed,
            ..content
        })
    }
}

/// A pane of a construct file that does not show yet: a program whose
/// window has not come, with the activation token that finds it, or a
/// plugin whose node is missing.
struct Waiting {
    token: Option<String>,
    pane: PaneFile,
    since: Instant,
    /// A program of a key, not of a file: the camera flies into its pane.
    key: bool,
}

impl Waiting {
    fn new(token: Option<String>, pane: PaneFile) -> Self {
        Self {
            token,
            pane,
            since: Instant::now(),
            key: false,
        }
    }

    /// A program whose window did not come within [`LAUNCHED`]: a window
    /// without the token, such as one of X11 or of D-Bus activation,
    /// never matches. A plugin pane waits for its plugin.
    fn stale(&self) -> bool {
        self.pane.kind == Kind::Program && self.since.elapsed() >= LAUNCHED
    }

    /// The pane to save: a plugin pane only. A program that waits may
    /// already show in a window without the token.
    fn file(&self) -> Option<&PaneFile> {
        (self.pane.kind == Kind::Plugin).then_some(&self.pane)
    }
}

/// The grabbed bindings: the drag with the modifier, which the flavor
/// grabs so that it shares it with the window managers of other outputs
/// (D55), and the fly-out.
#[derive(Clone)]
enum Grab {
    Drag,
    FlyOut,
    /// A key that starts a terminal or is a key of every look, grabbed
    /// while the camera is in a pane.
    Key(System),
    Give(&'static str),
    /// With a cube: the step back from its face, and a turn of it.
    StepBack,
    Turn(i32),
    /// A chord of the modifier that the construct binds to an action of
    /// its own, held while the keyboard may be with a window.
    Own(Own),
    /// A chord of the modifier that nothing binds: held, so that no
    /// window gets it, and it does nothing (`swallow`).
    Swallow,
}

/// A node of the lift of a pane: its id and its props at the start and at the end.
type LiftStep = (String, PropsUpdate, PropsUpdate);

/// A pane on its way to its place over `LIFT_MS`. The plugin moves it one
/// frame at a time, as an animation of the core ends with the first update
/// of its node, which the wobble of a drag sends at once (dm-21).
struct Lift {
    start: Instant,
    /// Each node of the pane with its props at the start and at the end.
    path: Vec<LiftStep>,
    /// The pane lands on a face of the cube, at the end of the path, and
    /// stays there until its window went to the window manager of the face.
    lands: bool,
}

impl Lift {
    /// When the pane is in its place.
    fn until(&self) -> Instant {
        self.start + Duration::from_secs_f64(LIFT_MS / 1000.0)
    }
}

/// A drag with the modifier: the pane, the press, and its centre and
/// yaw then, and when it started.
struct Moving {
    name: String,
    from: [f64; 2],
    at: [f64; 2],
    yaw: f64,
    since: Instant,
    /// Where the drag has the pane at its own depth: it stands there once
    /// it drops. In the hand it passes before the cube.
    rests: [f64; 2],
}

impl Moving {
    /// The drag of the pane `name` that starts now at `from`, the pane at
    /// `at` with `yaw`.
    fn starting(name: &str, from: [f64; 2], at: [f64; 2], yaw: f64) -> Self {
        Self {
            name: name.into(),
            from,
            at,
            yaw,
            since: chora_kit::clock::now(),
            rests: at,
        }
    }
}

/// How long the space takes to cross-fade to the other theme when the
/// system turns dark mode on or off, in milliseconds.
const THEME_FADE_MS: f64 = 1000.0;

/// The cross-fade of the sky, the floor and the haze from the theme that
/// showed to the theme of the settings. It starts with the first frame
/// that draws it, not with the change: a recording that steps the clock
/// begins its frames some time after the setting changed.
struct ThemeFade {
    from: config::Theme,
    start: std::cell::Cell<Option<Instant>>,
    /// Whether the clock was held by a recording at the last look.
    held: std::cell::Cell<Option<bool>>,
}

impl ThemeFade {
    fn new(from: config::Theme) -> Self {
        Self {
            from,
            start: std::cell::Cell::new(None),
            held: std::cell::Cell::new(None),
        }
    }

    /// The time since the start. When the clock changes between the time of a recording and the
    /// monotonic clock (a recording begins after the change, or none steps it for two seconds
    /// while the change is applied), the two have nothing to do with each other: the fade starts
    /// again with the next frame (dm-27).
    fn since(&self, now: Instant) -> f64 {
        let held = chora_kit::clock::held();
        if self.held.replace(Some(held)).is_some_and(|was| was != held) {
            self.start.set(None);
        }
        let start = self.start.get().unwrap_or_else(|| {
            self.start.set(Some(now));
            now
        });
        now.saturating_duration_since(start).as_secs_f64() * 1000.0
    }

    /// The eased share of the fade at `now`, from 0 to 1.
    fn share(&self, now: Instant) -> f64 {
        camera::ease_in_out((self.since(now) / THEME_FADE_MS).clamp(0.0, 1.0))
    }

    fn done(&self, now: Instant) -> bool {
        self.since(now) >= THEME_FADE_MS
    }
}

/// An eased camera move; at its end it may snap into a pane.
struct Glide {
    from: Pose,
    to: Pose,
    start: Instant,
    ms: f64,
    into: Option<Flown>,
    /// Whether the move also starts slowly, as a flight of
    /// `camera.glide` does.
    smooth: bool,
    /// For a flight into or out of a pane: how much the pane grows or
    /// shrinks in the picture over the flight (the factor of the distance
    /// from the pane at its start to the one at its end), and whether it
    /// is the fly-in. The share of the path then follows the picture, not
    /// the distance: the picture is 1/distance (co-95).
    zoom: Option<(f64, bool)>,
    /// A place that the camera passes on a curve round the cube, which
    /// the straight way would cross (co-95).
    via: Option<[f64; 2]>,
}

/// The pose with the snap: the window of the pane that the camera flew
/// into, and the pose to fly back to.
struct Flown {
    surface: String,
    back: Pose,
    /// Whether the window is attached, so that it shows itself.
    attached: bool,
    /// For a plugin pane: the plugin and its scene, which get the
    /// keyboard while the camera is in the pane. `surface` is then the
    /// node of the pane's source.
    plugin: Option<(String, String)>,
}

#[allow(
    clippy::struct_excessive_bools,
    reason = "independent states of the space and its HUD"
)]
struct Construct {
    rt: Runtime<Grab>,
    settings: settings::File<Config>,
    /// Beside another flavor: no windows of its own, and a space only
    /// between `construct.load` and `construct.leave`.
    overlay: bool,
    /// Whether the space shows.
    active: bool,
    /// The loaded construct, and the leash radius that its file sets;
    /// without one, the settings give it.
    current: Option<String>,
    radius: Option<f64>,
    waiting: Vec<Waiting>,
    /// The tokens of terminals that a face waits for, with its output:
    /// their windows go to the manager of the faces, no pane (rcr1-1).
    face_tokens: Vec<(String, String)>,
    /// Windows that found no room: attached and hidden, with no pane yet.
    hidden: Vec<String>,
    moving: Option<Moving>,
    fog_shader: String,
    pane_shader: String,
    source_shader: String,
    mirror_shader: String,
    glass_shader: String,
    glow_shader: String,
    shadow_shader: String,
    thumb_shader: String,
    /// The launcher: the token and the process of its own window, which
    /// is no pane,
    /// that window, and when it started.
    launcher: Option<(String, Option<u32>)>,
    launcher_window: Option<String>,
    launched: Option<Instant>,
    /// The programs that the list started.
    starts: chora_kit::wm::Starts,
    /// The window that the person just moved between a pane and a face,
    /// the key that puts it back (co-80b), told `Put back` until the
    /// person acts, and the output of the face at the front at the move,
    /// the face a pulled window came from (rcrr10-2).
    put_back: Option<(String, crate::pull::Back, Option<String>)>,
    /// The windows that the construct put on a face with a point, and the
    /// way back of the window the person pulled out of one (co-drop r1).
    stands: stand::Stands,
    way_back: Option<stand::Way>,
    /// A window that opened out of sight, while the camera was in another
    /// pane or in a face, and when: the core's focus of it goes back to
    /// the window that had the keyboard (co-81b).
    opened_aside: Option<(String, Instant)>,
    /// The dialogs of windows of the construct, each with its window: the
    /// camera goes from a dialog that closes back into that window.
    dialogs: BTreeMap<String, String>,
    /// The clear sheets over the windows while all show at once, by the
    /// node of their pane.
    sheets: BTreeMap<String, [f64; 2]>,
    /// The window that asked for the person last, and when.
    called: Option<(String, Instant)>,
    /// The size that each window was asked for last.
    asked_sizes: BTreeMap<String, [f64; 2]>,
    /// The window that was told that it is the active one.
    lit_window: Option<String>,
    /// The last window that the person started, until its program is up.
    started: Option<splash::Started>,
    /// The windows that choose their size on their own.
    loose: BTreeSet<String>,
    /// The window of the pane that the person stepped out of and the pose
    /// that the step out went to: that pane is the pane ahead while the
    /// camera stays there (co-85).
    stepped_out: Option<(String, Pose)>,
    /// The camera stands back from all windows at once.
    overview: Option<overview::Overview>,
    /// When the notice of the walk keys last showed.
    keys_walked: Option<Instant>,
    output: Option<OutputInfo>,
    /// The cameras of the other screens.
    rests: rest::Rests,
    lens: Lens,
    /// The fraction of the output at which the fog renders.
    fog_scale: f64,
    pose: Pose,
    glide: Option<Glide>,
    /// The theme that the space shows, and the fade to the theme of the settings.
    lit_theme: config::Theme,
    theme_fade: Option<ThemeFade>,
    /// The panes on their way, by name: the one that lifts out of a face
    /// and those that make room for another.
    lifts: BTreeMap<String, Lift>,
    /// The plane of a window that is being pulled from it, face and window: it holds the place of
    /// the window, whose pane is clear, until the pane takes it over in one frame (P3).
    held_plane: Option<(usize, chora_kit::float::Floating)>,
    /// The walk of the key that is down, or still stopping.
    stride: Option<stride::Stride>,
    panes: Vec<Pane>,
    /// The look of the panes as last sent; `None` sends it again.
    sent: Option<PaneLook>,
    flown: Option<Flown>,
    /// The press of a drag: where, the point of the last move, and
    /// whether it moved.
    drag: Option<Drag>,
    list: Option<ListState>,
    /// The window that had the keyboard when an overlay took the output;
    /// it gets it back on leave (F31).
    focus_before: Option<String>,
    /// The sizes of the texts over the space, as the core measures them.
    metrics: Metrics,
    /// Whether the key sheet shows, or the settings in its place.
    help: bool,
    /// The list of the settings, while they are what shows.
    rows: Option<chora_kit::rows::List>,
    /// Where the settings stand.
    card_spot: card::Spot,
    /// The search of the help and its chosen row.
    help_query: String,
    help_sel: usize,
    /// The window that had the keyboard when the help took it, which gets
    /// it back when the help closes.
    help_back: Option<String>,
    /// The window of the pane that the key list stepped out of, which the
    /// close of the list notes for the step back (sh-77b).
    help_left: Option<String>,
    /// What the help lists: whether a window of a pane had the keyboard
    /// when it opened, and the window managers that did not run then.
    help_now: config::Now,
    /// The context hints at the bottom centre.
    hints: hints::State,
    /// The corner capsule with the clock and the doors.
    doors: doors::State,
    /// The mixer of the volume keys and the volume word.
    mixer: chora_kit::volume::Mixer,
    /// The start card of the empty floor.
    start_card: start::State,
    /// The key of the card of the face ahead as drawn, none without one.
    face_card: Option<String>,
    /// The place of the face ahead with the inputs it was fetched for.
    face_place: Option<(String, Option<[f64; 4]>)>,
    /// A question of the voice agent waits: the hints hide.
    asked: bool,
    /// The left edge of the open chat of the HUD host.
    chat: Option<f64>,
    /// Whether the field of that chat has the keyboard.
    chat_types: bool,
    /// The hint under the pointer.
    hint_hover: Option<String>,
    /// A title bar of a face is held on a single screen: the drag cannot
    /// leave the face, so the hint names the path that works.
    pull_hint: bool,
    /// The names of the panes, by pane index.
    labels: BTreeMap<usize, labels::Label>,
    /// The colour that the names are drawn in.
    label_ink: Option<[f64; 4]>,
    /// The pane under the pointer while the names are hidden.
    label_rest: Option<labels::Rest>,
    /// The windows of the panes that have no buffer yet: their pane and
    /// its mirror image are clear until the first buffer comes.
    unfilled: Vec<String>,
    /// The windows whose pane fades in, by surface, each with the time of
    /// its first buffer.
    comes: BTreeMap<String, Instant>,
    /// The size that a window had before it filled its pane, by surface: a
    /// drop on a face asks for it.
    own_sizes: BTreeMap<String, [f64; 2]>,
    /// The windows that asked for full screen, each with the size that its
    /// pane had before.
    full: BTreeMap<String, [f64; 2]>,
    /// The windows of a window manager that ended: they come back on their
    /// own, so the camera stays where the person is.
    returning: BTreeSet<String>,
    /// The windows that `cube.pull` took off a face: they go back there
    /// when their pane is removed.
    pulled: BTreeSet<String>,
    /// The id that the notification server gave the last notice of the construct,
    /// which the next one replaces.
    notice_id: Option<u32>,
    glass: Glass,
    /// The last point of the pointer over the space that the core told:
    /// it tells the place only from a press to its release.
    pointer: Option<[f64; 2]>,
    /// The window of a pane under the pointer, from `pointer.entered`:
    /// the focus and the label follow it.
    hovered: Option<String>,
    /// The panes that show their back to the camera and are hidden.
    backs: std::collections::BTreeSet<String>,
    /// The windows that another client hid with the opacity 0 (D58): their
    /// pane, mirror image and label are gone until the opacity comes back.
    vanished: std::collections::BTreeSet<String>,
    /// The panes of the scene that another client hid (D58, dm-3: the
    /// burn of an effects plugin): no lit edge shows around them, and a
    /// hidden pane of a window manager or a plugin casts no shadow and
    /// takes no focus.
    burnt: std::collections::BTreeSet<String>,
    /// The focus glow as last sent.
    glow: Option<PropsUpdate>,
    /// How far each pane that wobbles is from its place, for its shadow.
    drifts: HashMap<String, [f64; 2]>,
    /// The cylinders in the space, and the glass that their cards and the
    /// notes were drawn with last.
    cylinders: Vec<cylinder::Cylinder>,
    card_glass: Option<chora_kit::glass::Material>,
    /// The pane whose mesh the focus glow has.
    glow_bend: wobble::GlowBend,
    /// The wobble of the panes of own windows that the modifier drags.
    effects: effects::Driver,
    /// When the last frame of all that moves was drawn, on the wall clock,
    /// and which time of the animations it shows.
    framed: Option<(Instant, Instant)>,
    /// The cube of virtual outputs and their window manager.
    cube: Option<cube::Host>,
    /// The panes that made way for the cube, by name (`cube::aside`).
    made_way: BTreeMap<String, cube::MadeWay>,
    /// The window managers of the panes (`wm.rs`).
    managed: Vec<wm::Managed>,
    /// The names of the clients that are connected, from `clients.list` at
    /// the start and the events since: a face manager among them runs
    /// beside the construct (co-79 r8).
    clients: std::collections::BTreeSet<String>,
    /// The socket of the core, for the question of a put that waits, on a
    /// connection of its own (`put`, co-79 r8).
    socket: Option<std::path::PathBuf>,
    /// The surface with the keyboard as `focus.changed` last told: read by
    /// `state.get`, and by `regrab` for a pane whose window has it.
    core_focus: Option<String>,
    recent: recent::Recent,
    /// The node of another client with the keyboard, as `focus.node` told.
    focus: chora_kit::wm::focus::Focus,
    /// Whether the walk took the keyboard with `focus_node` since a window
    /// of a pane got it: the core keeps the focus of that surface then, but
    /// its keys go to the look (`keys_with_pane`).
    walk_keys: bool,
    /// Whether a node of the construct had the keyboard last, as the core
    /// told: no window and no node of another client since.
    walk_had_keys: bool,
    /// The construct starts while another look has the keyboard, and takes
    /// it neither for the walk nor for the window that the camera is in.
    keys_elsewhere: bool,
    /// The window manager of the window that had the keyboard last, if that
    /// is another client.
    keys_manager: Option<String>,
    /// The word of `state.get`; only reads.
    helper: chora_kit::helper::Helper,
    /// Which windows are the construct's, and where each came from
    /// (`kit::wm::book`).
    book: chora_kit::wm::Book,
}

fn main() -> ExitCode {
    chora_kit::menu::or_launch(menus::PROGRAM, Some(NAME), || {
        let args = Args::parse();
        runtime::start(NAME, (args.print_config, config::DEFAULT), || play(&args))
    })
}

/// Writes a shader of the plugin into the runtime directory and returns
/// its path.
fn shader(name: &str, text: &str) -> std::io::Result<String> {
    chora_kit::runtime_file("chora-construct", name, text).map(|p| p.to_string_lossy().into_owned())
}

impl Construct {
    /// A construct on a connected runtime. `shaders` writes a shader of
    /// the plugin and returns its path.
    #[allow(
        clippy::too_many_lines,
        reason = "the state of the construct, field by field"
    )]
    fn new(
        rt: Runtime<Grab>,
        settings: settings::File<Config>,
        overlay: bool,
        shaders: &dyn Fn(&str, &str) -> std::io::Result<String>,
    ) -> std::io::Result<Self> {
        let start = Pose::default();
        let lit_theme = settings.value.theme();
        let mut construct = Self {
            fog_scale: fog_scale(rt.conn.software()),
            rt,
            settings,
            overlay,
            active: false,
            current: None,
            radius: None,
            waiting: Vec::new(),
            face_tokens: Vec::new(),
            hidden: Vec::new(),
            moving: None,
            fog_shader: shaders("fog.frag", FOG_SHADER)?,
            pane_shader: shaders("pane.frag", PANE_SHADER)?,
            source_shader: shaders("source.frag", SOURCE_SHADER)?,
            mirror_shader: shaders("mirror.frag", MIRROR_SHADER)?,
            glass_shader: shaders("glass.frag", GLASS_SHADER)?,
            glow_shader: shaders("glow.frag", GLOW_SHADER)?,
            shadow_shader: shaders("shadow.frag", SHADOW_SHADER)?,
            thumb_shader: shaders("thumb.frag", THUMB_SHADER)?,
            launcher: None,
            launcher_window: None,
            launched: None,
            starts: chora_kit::wm::Starts::default(),
            put_back: None,
            stands: stand::Stands::default(),
            way_back: None,
            opened_aside: None,
            dialogs: BTreeMap::new(),
            sheets: BTreeMap::new(),
            called: None,
            asked_sizes: BTreeMap::new(),
            lit_window: None,
            started: None,
            loose: BTreeSet::new(),
            stepped_out: None,
            overview: None,
            keys_walked: None,
            output: None,
            rests: rest::Rests::default(),
            lens: Lens::new(1280.0, 800.0),
            pose: start,
            glide: None,
            lit_theme,
            theme_fade: None,
            lifts: BTreeMap::new(),
            held_plane: None,
            stride: None,
            panes: Vec::new(),
            sent: None,
            flown: None,
            drag: None,
            list: None,
            focus_before: None,
            metrics: Metrics::default(),
            help: false,
            rows: None,
            card_spot: card::Spot::default(),
            help_query: String::new(),
            help_sel: 0,
            help_back: None,
            help_left: None,
            help_now: config::Now::default(),
            pull_hint: false,
            hints: hints::State::default(),
            doors: doors::State::new(),
            mixer: chora_kit::volume::Mixer::new(NAME),
            start_card: start::State::default(),
            face_card: None,
            face_place: None,
            asked: false,
            chat: None,
            chat_types: false,
            hint_hover: None,
            labels: BTreeMap::new(),
            label_ink: None,
            label_rest: None,
            unfilled: Vec::new(),
            comes: BTreeMap::new(),
            own_sizes: BTreeMap::new(),
            full: BTreeMap::new(),
            returning: BTreeSet::new(),
            pulled: BTreeSet::new(),
            notice_id: None,
            glass: Glass::default(),
            pointer: None,
            hovered: None,
            backs: std::collections::BTreeSet::new(),
            vanished: std::collections::BTreeSet::new(),
            burnt: std::collections::BTreeSet::new(),
            glow: None,
            drifts: HashMap::new(),
            cylinders: Vec::new(),
            card_glass: None,
            glow_bend: wobble::GlowBend::default(),
            effects: effects::Driver::default(),
            framed: None,
            cube: None,
            made_way: BTreeMap::new(),
            managed: Vec::new(),
            clients: std::collections::BTreeSet::new(),
            socket: std::env::var_os(chora_scene::ipc::SOCKET_ENV).map(Into::into),
            core_focus: None,
            recent: recent::Recent::default(),
            focus: chora_kit::wm::focus::Focus::default(),
            walk_keys: true,
            walk_had_keys: false,
            keys_elsewhere: false,
            keys_manager: None,
            helper: chora_kit::helper::Helper::default(),
            book: chora_kit::wm::Book::new(NAME, false),
        };
        construct.effects.set(construct.settings.value.kinds());
        Ok(construct)
    }
}

fn play(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let path = settings::File::<Config>::path(args.config.clone(), "chora-construct")?;
    let settings = settings::File::<Config>::load(path, config::DEFAULT)?;
    config::log_warnings(&settings.value);
    settings.tell(NAME);
    let rt = Runtime::connect(NAME, Vec::new())?;
    let mut construct = Construct::new(rt, settings, args.overlay, &shader)?;
    chora_kit::display::start(&mut construct)?;
    construct.start()?;
    construct.serve()?;
    Ok(())
}

/// The events of the plugin.
const EVENTS: [&str; 31] = [
    chora_kit::system::EVENT,
    "voice.*",
    "assistant.ready",
    "assistant.chat",
    "assistant.chat.keyboard",
    doors::HOST_DOOR,
    chora_kit::launcher::NO_WINDOW,
    modes::SWITCHER,
    modes::FLOATING,
    "client.connected",
    "client.disconnected",
    "input.ungrabbed",
    "effects.dropped",
    "layers.dropped",
    "surface.created",
    "surface.changed",
    "surface.destroyed",
    "surface.detached",
    "surface.requested",
    "node.requested",
    "focus.changed",
    "focus.node",
    "output.changed",
    "output.removed",
    "node.key",
    "pointer.entered",
    "pointer.left",
    "pointer.pressed",
    "pointer.moved",
    "pointer.released",
    "pointer.scroll",
];

/// The glow nodes of the panels.
#[derive(Default)]
struct Glass {
    /// After the watchdog took the shaders: no more glow nodes until the
    /// settings change (D57).
    plain: bool,
}

/// A drag with the button held, in output coordinates.
struct Drag {
    press: [f64; 2],
    last: [f64; 2],
    moved: bool,
}
#[cfg(test)]
mod tests;
