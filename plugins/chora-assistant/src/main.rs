//! chora-assistant: the state of the voice agent (D65) as a figure on the
//! first output, its speech in a bubble, the question card and the badge
//! of a muted mic. It subscribes to `voice.*` and draws into the root
//! `screen:NAME`. A click on the figure mutes the mic, a click on the badge
//! turns it on again.
//!
//! The host of the HUDs (`docs/hud.md`): the look comes from a HUD folder,
//! named by the setting `hud` and found by [`folders`], which the host reads
//! as untrusted data. The question card and the badge are the host's own.
//! `--assets`, `CHORA_ASSISTANT_ASSETS`, names the trusted asset folder of
//! a flavor instead (D73), until the flavors ship HUD folders.
//!
//! Three commands run without the host: `--check-hud DIR`, `--list-huds`
//! and `--use-hud NAME`.

#![allow(
    clippy::print_stderr,
    reason = "a plugin logs to stderr, which the session keeps"
)]

mod assistant;
mod card;
mod card_glass;
mod chat;
mod check;
mod config;
mod context;
mod field;
mod folders;
mod glass;
mod island;
mod log;
mod rows;
mod voice;

use std::{
    collections::BTreeMap,
    io::Write as _,
    path::{Path, PathBuf},
    process::ExitCode,
    time::{Duration, Instant},
};

use crate::{
    assistant::Assistant,
    card::Shown,
    chat::{Session, ShowParams},
    config::{Config, DOT, NEUTRAL, Raw, Values},
    context::Switcher,
};
use chora_draw::{
    assets,
    theme::{self, Sheet, Theme},
};
use chora_kit::{
    clock,
    hud::{self, Context},
    runtime::{self, Plugin, Runtime},
    settings::{self, Store},
    words::Language,
    zoom,
};
use chora_scene::{
    Command, Event, OutputInfo,
    ipc::{ClientError, ExportMethod, RpcError},
};

use clap::Parser;
use serde_json::Value;

/// The client name of the plugin, the prefix of its methods.
const NAME: &str = "assistant";

/// The font family of what the host draws itself: Inter, as on every helper
/// surface, never the sans of the system.
const HOST_FAMILY: &str = chora_kit::glass::SANS;

/// How long the loop waits for an event while nothing moves.
const IDLE: Duration = Duration::from_secs(60);

/// How long the loop waits while a recording holds the clock: the clock runs
/// again when no step comes, and the loop must see it.
const HELD_RECHECK: Duration = Duration::from_millis(500);

/// The events that the plugin handles.
const EVENTS: &[&str] = &[
    "voice.*",
    "focus.changed",
    "surface.changed",
    "client.connected",
    "client.disconnected",
    "pointer.pressed",
    "pointer.entered",
    "pointer.left",
    "pointer.scroll",
    "output.changed",
    "output.removed",
    "look.theme",
    "look.view",
    "construct.view",
    chora_kit::system::EVENT,
    chat::NOTIFY_READY,
];

/// The assistant of the voice agent.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The folder of a flavor, which replaces the HUD folder of the
    /// setting `hud`: a HUD folder with `hud.yaml`, read as any HUD
    /// folder, or an asset folder with `values.yaml` and the pictures.
    #[arg(long, env = "CHORA_ASSISTANT_ASSETS")]
    assets: Option<PathBuf>,
    /// The settings file. Without it, chora-assistant reads
    /// $XDG_CONFIG_HOME/chora/chora-assistant.yaml, by default in
    /// ~/.config, if it exists, or the default.
    #[arg(long)]
    config: Option<PathBuf>,
    /// Checks the HUD folder DIR and prints each problem with its file and
    /// key; exits 1 when there is one.
    #[arg(long, value_name = "DIR", conflicts_with_all = ["list_huds", "use_hud"])]
    check_hud: Option<PathBuf>,
    /// Lists the HUD folders by name.
    #[arg(long, conflicts_with = "use_hud")]
    list_huds: bool,
    /// Sets `hud: NAME` in the settings file; `default` takes it out.
    #[arg(long, value_name = "NAME")]
    use_hud: Option<String>,
}

/// Where the look comes from, and where its rendered files go.
struct Source {
    assets: Option<PathBuf>,
    roots: Vec<PathBuf>,
    cache: PathBuf,
    loads: u32,
}

impl Source {
    /// Loads a look into a cache directory of its own, so that the files
    /// of the look on the screen stay until it is replaced. A HUD folder
    /// always goes through `Theme::load_hud`: it is untrusted.
    fn load(&mut self, hud: &str, context: &Context) -> Result<(Theme, Values, PathBuf), String> {
        self.loads += 1;
        let cache = self.cache.join(format!("look-{}", self.loads));
        let loaded = match &self.assets {
            Some(dir) if dir.join("hud.yaml").is_file() => load_folder(dir, context, &cache),
            Some(dir) => load_assets(dir, &cache),
            None => load_hud(&self.roots, hud, context, &cache),
        };
        match loaded {
            Ok((theme, values)) => Ok((theme, values, cache)),
            Err(err) => {
                let _ = std::fs::remove_dir_all(&cache);
                Err(err)
            }
        }
    }
}

/// The plugin.
#[allow(
    clippy::struct_excessive_bools,
    reason = "independent states of the host: badge, mic, pane and the others"
)]
struct Agent {
    rt: Runtime<()>,
    settings: settings::File<Config>,
    source: Source,
    theme: Theme,
    values: Values,
    /// The name of the HUD folder on the screen.
    folder: String,
    /// The context that the context of the screen is evaluated in.
    switcher: Switcher,
    /// The context that the look on the screen was built for.
    look_context: Context,
    /// A folder that did not load: it is not asked for again.
    failed: Option<String>,
    /// Why the figure is to be built again when the question ends.
    deferred: Vec<&'static str>,
    /// Cache directories of looks that a figure on the screen still uses.
    stale: Vec<PathBuf>,
    /// The nodes of a card that fades out, and when they go.
    leaving: Option<(Instant, Vec<chora_scene::Command>)>,
    /// What the agent last said of each helper that it named.
    helpers: BTreeMap<String, rows::Helper>,
    /// The helper state machine of the kit: the one state of the helper,
    /// which `state.get` reports and the figure word reads.
    machine: chora_kit::helper::Helper,
    /// The box of the slot of the chat: the client that announced it, the
    /// output and the box.
    slot: Option<chat::Held>,
    /// The box of the spoken line, which the same client announced.
    line_slot: Option<chat::Held>,
    /// A question that waits for the place of its card in the page of the
    /// client of the slot, and how long at most.
    placing: Option<(Value, Instant)>,
    /// The client whose event `chat.slot` the host subscribed to.
    slot_client: Option<String>,
    /// The cache directory of the look on the screen.
    look_cache: PathBuf,
    /// The theme of the card and the badge, with the fonts of the host.
    card_theme: Theme,
    /// The base family of `card_theme`.
    card_family: String,
    language: Language,
    assistant: Option<Assistant>,
    /// When the paperclip greets, at the first start of a session state.
    greet: Option<Instant>,
    /// The greeting is for the entry into xp: it does not wait for a corner without a window, because the
    /// person stepped in on purpose and windows fill the face.
    greet_over: bool,
    /// Until when the greeting shows in the balloon; a press or a window
    /// under the balloon takes it away before.
    greeting: Option<Instant>,
    /// The state home that the greeting is remembered in; tests set a
    /// temporary one.
    state_home: Option<PathBuf>,
    /// The camera of the construct is in a pane: the island dims.
    in_pane: bool,
    /// The virtual output that fills the screen pixel by pixel: that of the
    /// pane or of the face that the camera of the construct stands in.
    within: Option<String>,
    /// The client name of the voice agent and its state, while it is
    /// connected.
    voice: Option<(String, &'static str)>,
    /// The mic is muted.
    muted: bool,
    /// The text size of the person in percent, at which the host shows: that
    /// of the last build of the figure.
    percent: u16,
    /// The question that waits, if one does.
    card: Option<Shown>,
    /// The badge of a muted mic shows.
    badge: bool,
    /// The output that has the group of the card and the badge.
    top: Option<String>,
    /// Whether the plugin claims the state indicator of the voice agent at
    /// its next chance.
    claim_due: bool,
    /// When the next try to ask the voice agent for its state is due, and
    /// how many tries are left after it.
    state_ask: Option<(Instant, u8)>,
    /// The chat with a helper.
    chat: Session,
    /// When the chat last pulled from voice.
    chat_pulled: Instant,
    /// What `assistant.chat` last said: open, with whom, where, and its box.
    announced: Option<chat::Announced>,
    /// The frame that the chat was last drawn in.
    chat_seen: Option<chat::Frame>,
    /// When the chat last asked voice again.
    chat_retried: Instant,
    /// The output that shows the "Chat ..." row.
    row: Option<String>,
    /// The rectangle of the "Chat ..." row on that output.
    chat_row: Option<[i32; 4]>,
    /// The sentence that the agent speaks, and when it ends.
    said: Option<(String, Instant)>,
    /// The item of the host under the pointer, whose mark shows: a view or
    /// a card that is drawn again keeps it.
    hovered: Option<String>,
    /// Whether `assistant.chat.keyboard` last said that the field has the
    /// keyboard.
    keyboard_told: bool,
    /// The door word that `assistant.door` last told.
    door_told: Option<String>,
    /// The word and whether the mic was muted, as `assistant.word` last
    /// told them.
    word_told: (Option<String>, bool),
    /// The output, the id and the corner of the card that `assistant.question`
    /// told last.
    card_told: Option<(String, String, [i32; 2])>,
    /// The button of the card that shows its pressed state, and when it
    /// goes back.
    flash: Option<(String, Instant)>,
}

impl Plugin for Agent {
    type Action = ();

    fn runtime(&mut self) -> &mut Runtime<()> {
        &mut self.rt
    }

    fn event(&mut self, event: Event) -> Result<(), ClientError> {
        if !chora_kit::runtime::hears_pointer(&event, self.rt.accepts_injected()) {
            return Ok(());
        }
        self.machine.hear(&event);
        if let Some(surface) = chora_kit::wm::focus::changed(&event) {
            self.switcher.focus_changed(surface, clock::now());
            return self.apply(Vec::new());
        }
        let commands = match event {
            Event::PointerPressed { node, injected, .. } => self.pressed(&node, injected)?,
            Event::PointerEntered { node, .. } => self.hover(&node, true), // injected: Plugin::event drops an injected pointer event first
            Event::PointerLeft { node } => self.hover(&node, false),
            Event::PointerScroll {
                node,
                dy,
                discrete,
                source,
                .. // injected: Plugin::event drops an injected pointer event first
            } => {
                self.chat_scrolled(&node, (dy, discrete, source))?;
                Vec::new()
            }
            Event::OutputChanged { .. } | Event::OutputRemoved { .. } => self.outputs_changed()?,
            Event::SurfaceChanged {
                surface,
                app_id,
                size,
                ..
            } => {
                let now = clock::now();
                self.switcher
                    .surface_changed(&surface, (app_id.as_deref(), size), now);
                let gone = self.greeting_under_a_window(now);
                self.apply(gone)?;
                Vec::new()
            }
            Event::Emitted {
                event,
                client,
                data,
            } => {
                self.look_event(&event, &client, &data)?;
                self.slot_event(&event, &client, &data)?;
                self.notify_came(&event, &client)?;
                self.voice_event(&event, &client, &data)?
            }
            Event::ClientConnected { name } => {
                self.voice_connected(&name);
                Vec::new()
            }
            Event::ClientDisconnected { name } => {
                self.slot_gone(&name)?;
                self.switcher.set_covered(&name, Vec::new());
                self.voice_gone(&name)?
            }
            _ => Vec::new(),
        };
        self.tell(commands)
    }

    fn method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        match method {
            "chat.show" => {
                let confined = self.chat_guard(method)?;
                let ShowParams { name, token } = runtime::params(params)?;
                let token = chat::token_of(token, confined);
                self.chat_show(name.as_deref(), token.as_deref())
                    .map_err(RpcError::rejected)?;
                Ok(Value::Object(serde_json::Map::new()))
            }
            "chat.hide" => {
                self.chat_guard(method)?;
                self.chat_hide()
                    .map_err(|e| RpcError::rejected(e.to_string()))?;
                Ok(Value::Object(serde_json::Map::new()))
            }
            clock::METHOD => self.clock_step(params),
            _ => Err(RpcError::method_not_found(format!(
                "{NAME} has no method {method}"
            ))),
        }
    }

    fn settings(&mut self) -> Option<&mut dyn Store> {
        Some(&mut self.settings)
    }

    fn state(&self) -> Option<Value> {
        Some(self.presented())
    }

    fn settings_changed(&mut self) -> Result<(), RpcError> {
        self.claim_indicator(false);
        let context = self.switcher.applied().clone();
        let folder = self.settings.value.folder(&context).to_owned();
        let (theme, values, cache) = self
            .source
            .load(&folder, &context)
            .map_err(RpcError::rejected)?;
        self.theme = theme;
        self.values = values;
        self.folder = folder;
        self.look_context = context;
        self.failed = None;
        self.watch_slot()
            .map_err(|e| RpcError::rejected(e.to_string()))?;
        let old = std::mem::replace(&mut self.look_cache, cache);
        if self.card.is_some() {
            self.deferred.push("settings");
            self.stale.push(old);
            return Ok(());
        }
        let result = self
            .replace_assistant()
            .and_then(|commands| self.apply(commands))
            .map_err(|e| RpcError::rejected(e.to_string()));
        let _ = std::fs::remove_dir_all(old);
        result.inspect(|&()| self.greet_on_entry(clock::now()))
    }
}

/// The groups of the host on a screen.
const ROOTS: [&str; 4] = [assistant::GROUP, card::TOP, chat::ROW_GROUP, chat::VIEW];

impl Agent {
    /// The outputs or the text size changed, or the room that the bars leave: the
    /// figure is built again, with a card on the screen only when that is
    /// gone, and an open chat takes its place anew. Both stay under what was
    /// over them.
    fn outputs_changed(&mut self) -> Result<Vec<Command>, ClientError> {
        self.switcher.touch(clock::now());
        let (_, over) = self.on_the_screen()?;
        if self.card.is_some() {
            self.deferred.push("outputs");
        } else {
            let commands = self.replace_assistant()?;
            self.apply(commands)?;
        }
        self.chat_restyle()?;
        self.go_under(&over)?;
        Ok(Vec::new())
    }

    /// Applies what an event led to, and tells the others what they read.
    fn tell(&mut self, mut commands: Vec<Command>) -> Result<(), ClientError> {
        commands.extend(self.shown_figure());
        let applied = self.apply(commands);
        self.announce_word()?;
        self.announce_door()?;
        self.announce_card()?;
        applied
    }

    /// Takes dark mode of the settings of the system as the theme of
    /// every look.
    fn follow_system(&mut self) {
        let dark = chora_kit::system::load().appearance.dark;
        self.switcher.set_system_dark(dark, clock::now());
    }

    /// The text size in percent by the settings of now.
    fn wanted_percent(&self) -> u16 {
        let system = chora_kit::system::load_beside(self.settings.file());
        system.appearance.percent()
    }

    /// The nodes on the screen of the host, bottom first, and those of
    /// others over the lowest one of its own.
    fn on_the_screen(&mut self) -> Result<(Vec<String>, Vec<String>), ClientError> {
        let ours = |id: &String| ROOTS.contains(&id.as_str());
        for root in ROOTS {
            let node = self.rt.conn.query(&format!("id:{root}"))?.pop();
            let Some(screen) = node.and_then(|node| node.parent) else {
                continue;
            };
            let screen = self.rt.conn.query(&format!("id:{screen}"))?.pop();
            let all = screen.map_or_else(Vec::new, |node| node.children);
            let over = all.iter().skip_while(|id| !ours(id));
            let over = over.filter(|id| !ours(id)).cloned().collect();
            return Ok((all, over));
        }
        Ok((Vec::new(), Vec::new()))
    }

    /// The host that was built again goes under the nodes that were `over`
    /// it, such as the settings that a person has open.
    fn go_under(&mut self, over: &[String]) -> Result<(), ClientError> {
        let (all, _) = self.on_the_screen()?;
        let Some(at) = all.iter().position(|id| over.contains(id)) else {
            return Ok(());
        };
        let high = all[at..].iter().filter(|id| ROOTS.contains(&id.as_str()));
        let moves = high.zip(at..).map(|(id, index)| Command::Move {
            id: id.clone(),
            parent: None,
            index: Some(index),
        });
        let moves = moves.collect();
        self.rt.conn.apply(moves)
    }

    /// How many times its own size the host shows.
    fn zoom(&self) -> f64 {
        f64::from(self.percent) / 100.0
    }

    /// A look names its theme or its view, with the shared events `look.*`
    /// (the core names the emitter in `look`); a change of the settings of
    /// the system names dark mode for every look at once.
    fn look_event(&mut self, event: &str, client: &str, data: &Value) -> Result<(), ClientError> {
        let shared = event.starts_with("look.");
        let look = data["look"].as_str().filter(|_| shared).unwrap_or(client);
        if event == chora_kit::system::EVENT {
            self.follow_system();
            if self.wanted_percent() != self.percent {
                self.outputs_changed()?;
            }
        }
        if event == "look.theme" {
            let theme = data["theme"].as_str().unwrap_or_default();
            self.switcher.set_theme(look, theme, clock::now());
        }
        if let Some(covered) = data["covered"].as_array().filter(|_| event == "look.view") {
            let names = covered.iter().filter_map(Value::as_str);
            (self.switcher).set_covered(look, names.map(String::from).collect());
        }
        let view = event == "look.view" || event == "construct.view";
        if look == "construct" && view {
            self.in_pane = data["pane"] == true;
            let over =
                (self.assistant.as_mut()).map(|a| a.set_over_window(&mut self.theme, self.in_pane));
            self.apply(over.unwrap_or_default())?;
            self.switcher
                .set_face(data["face"].as_str().unwrap_or_default(), clock::now());
            self.look_within(data["output"].as_str().unwrap_or_default())?;
        }
        Ok(())
    }

    /// The clock of a recording: stops it and draws one frame of the figure.
    fn clock_step(&mut self, params: Value) -> Result<Value, RpcError> {
        clock::step(params)?;
        self.assistant_step(clock::now())
            .map_err(RpcError::rejected)?;
        Ok(Value::Null)
    }

    /// Connects, subscribes to the events of the voice agent and exports
    /// the methods of the settings, and shows the figure if the agent is
    /// awake.
    #[allow(clippy::too_many_lines, reason = "the fields of the agent, one by one")]
    fn start(
        (mut source, theme, values, look_cache): (Source, Theme, Values, PathBuf),
        (settings, folder): (settings::File<Config>, String),
    ) -> Result<Self, String> {
        let card_theme = card::theme(&source.cache, HOST_FAMILY)?;
        source.loads = source.loads.max(1);
        let own = [chat::exported(), settings::File::<Config>::methods()];
        let methods = [own.concat(), runtime_methods()].concat();
        let rt = Runtime::start(NAME, Vec::new(), EVENTS, methods).map_err(|e| e.to_string())?;
        let mut agent = Self {
            rt,
            settings,
            source,
            theme,
            values,
            folder,
            switcher: Switcher::new(),
            look_context: Context::default(),
            failed: None,
            deferred: Vec::new(),
            stale: Vec::new(),
            leaving: None,
            helpers: BTreeMap::new(),
            machine: chora_kit::helper::Helper::default(),
            slot: None,
            line_slot: None,
            within: None,
            placing: None,
            slot_client: None,
            look_cache,
            card_theme,
            card_family: HOST_FAMILY.to_owned(),
            language: Language::of_session(),
            assistant: None,
            greet: voice::greeting_pending().then(|| clock::now() + voice::GREET_AFTER),
            greeting: None,
            greet_over: false,
            state_home: chora_scene::paths::state_home(),
            in_pane: false,
            voice: None,
            muted: false,
            percent: 100,
            card: None,
            badge: false,
            top: None,
            claim_due: true,
            state_ask: None,
            chat: Session::new(),
            chat_pulled: Instant::now(),
            announced: None,
            chat_seen: None,
            chat_retried: Instant::now(),
            row: None,
            chat_row: None,
            said: None,
            hovered: None,
            flash: None,
            keyboard_told: false,
            door_told: None,
            word_told: (None, false),
            card_told: None,
        };
        agent.follow_system();
        agent.ready().map_err(|e| e.to_string())?;
        agent.look_context = agent.switcher.applied().clone();
        agent.evaluate(clock::now()).map_err(|e| e.to_string())?;
        agent.watch_slot().map_err(|e| e.to_string())?;
        let row = agent.sync_row().and_then(|row| agent.apply(row));
        row.map_err(|e| e.to_string())?;
        agent.ask_voice().map_err(|e| e.to_string())?;
        Ok(agent)
    }

    /// Drops the nodes of the last run and tells that the host is up.
    fn ready(&mut self) -> Result<(), ClientError> {
        self.drop_kept_nodes()?;
        self.tell_ready()?;
        self.tell_look()
    }

    /// Tells that the host is up: a look then names its places and its
    /// theme again.
    pub(crate) fn tell_ready(&mut self) -> Result<(), ClientError> {
        let ready = serde_json::json!({"event": "assistant.ready", "data": {}});
        self.rt
            .conn
            .call::<_, Value>("events.emit", ready)
            .map(drop)
    }

    /// Tells `assistant.look {folder, dark}` when the folder or the theme
    /// of the look on the screen changed, so that the notices wear it.
    pub(crate) fn tell_look(&mut self) -> Result<(), ClientError> {
        let (folder, dark) = (self.folder.clone(), self.values.dark);
        if !self.switcher.look_told(&folder, dark) {
            return Ok(());
        }
        let data = serde_json::json!({"folder": folder, "dark": dark});
        let look = serde_json::json!({"event": "assistant.look", "data": data});
        self.rt.conn.call::<_, Value>("events.emit", look)?;
        Ok(())
    }

    /// Removes the nodes that the core gave back with the `resume` of the
    /// `hello` (a restart within its grace time): the host builds its
    /// figure, card and chat again from the config it has now, and a kept
    /// node of the old config would make that create fail.
    fn drop_kept_nodes(&mut self) -> Result<(), ClientError> {
        self.rt.conn.take_kept().map(drop)
    }

    /// Applies a transaction, with the logical sizes of the pictures of
    /// the look and of the card.
    fn apply(&mut self, mut commands: Vec<Command>) -> Result<(), ClientError> {
        if commands.is_empty() {
            return Ok(());
        }
        self.theme.size_images(&mut commands);
        self.card_theme.size_images(&mut commands);
        for root in ROOTS {
            zoom::enlarge(&mut commands, root, self.zoom());
        }
        forget_hover(&mut self.hovered, &commands);
        if let Some(node) = &self.hovered {
            chat::keep_mark(&mut commands, node);
        }
        self.rt.conn.apply(commands)
    }

    /// The output of the focused window, which shows the figure (the first
    /// one before the first evaluation), in the units of the host, and the
    /// largest scale of the outputs.
    fn output(&mut self) -> Result<Option<(OutputInfo, f64)>, ClientError> {
        let outputs = self.rt.outputs()?;
        let outputs: Vec<_> = (outputs.iter())
            .map(|output| zoom::within(output, self.zoom()))
            .collect();
        let scale = outputs.iter().map(|o| o.scale).fold(1.0, f64::max);
        let wanted = self.switcher.applied().output.as_str();
        let at = outputs.iter().position(|o| o.name == wanted).unwrap_or(0);
        let face =
            self.switcher.in_face() && self.values.chat().form == chora_kit::hud::ChatForm::Xp;
        Ok(outputs.into_iter().nth(at).map(|mut o| {
            if face {
                let [x, y, w, h] = match o.layout_area() {
                    [_, _, w, h] if w <= 0 || h <= 0 => {
                        [o.position[0], o.position[1], o.size[0], o.size[1]]
                    }
                    area => area,
                };
                o.default_work_area = [x, y, w, h - XP_TASKBAR];
                o.work_area = o.default_work_area;
            }
            (o, scale)
        }))
    }

    /// The mark of the item under the pointer shows, and goes when the
    /// pointer leaves; an item that is gone has no mark to change.
    fn hover(&mut self, node: &str, over: bool) -> Vec<Command> {
        let Some(mark) = chat::marked(node) else {
            return Vec::new();
        };
        if over {
            self.hovered = Some(node.to_owned());
        } else if self.hovered.as_deref() == Some(node) {
            self.hovered = None;
        }
        let _ = (self.rt.conn).apply_if_there(vec![chat::show_mark(&mark, over)]);
        Vec::new()
    }

    /// Whether a node is the mark beside the badge: a quiet figure, which
    /// stands there for the badge alone.
    fn marks_badge(&self, node: &str) -> bool {
        self.badge && self.values.quiet && Assistant::owns(node)
    }

    /// A press on the figure mutes the mic or opens the chat, as the
    /// folder says, one on the badge turns it on, and one on a button of
    /// the question answers it.
    fn pressed(&mut self, node: &str, injected: bool) -> Result<Vec<Command>, ClientError> {
        let gone = self.greeting_gone();
        self.apply(gone)?;
        let (handled, commands) = self.press_card(node, injected)?;
        if handled {
            self.chat_keeps_keyboard();
            return Ok(commands);
        }
        if node == card::BADGE || self.marks_badge(node) {
            let commands = self.press_badge(injected);
            self.chat_keeps_keyboard();
            return Ok(commands);
        }
        if self.chat_pressed(node, injected)? {
            return Ok(Vec::new());
        }
        if toggles_chat(node, self.values.chats, injected) {
            if self.chat.is_open() {
                self.chat_hide()?;
            } else {
                self.chat_row()?;
            }
            return Ok(Vec::new());
        }
        if Assistant::owns(node) {
            return Ok(self.press_assistant(injected));
        }
        Ok(Vec::new())
    }
}

/// Whether a press on `node` opens or hides the chat: one on the figure or
/// its words when the folder has chats, and not one that a program made.
fn toggles_chat(node: &str, chats: bool, injected: bool) -> bool {
    chats && !injected && (Assistant::owns(node) || Assistant::speaks(node))
}

/// Forgets the item under the pointer when `commands` remove its node: the
/// pointer never left it, and a node of the same id that appears later is
/// no longer under the pointer.
fn forget_hover(hovered: &mut Option<String>, commands: &[Command]) {
    let removed = commands
        .iter()
        .any(|c| matches!(c, Command::Remove { id, .. } if Some(id) == hovered.as_ref()));
    if removed {
        *hovered = None;
    }
}

fn main() -> ExitCode {
    let args = Args::parse();
    if let Some(code) = tools(&args) {
        return code;
    }
    runtime::run(NAME, || serve(&args))
}

/// The commands that run without the host, with their exit code.
fn tools(args: &Args) -> Option<ExitCode> {
    let exe = std::env::current_exe().and_then(std::fs::canonicalize).ok();
    let roots = folders::roots(exe.as_deref());
    let mut out = std::io::stdout();
    if let Some(dir) = &args.check_hud {
        let (text, fine) = check::check_report(dir, &roots);
        let _ = out.write_all(text.as_bytes());
        return Some(if fine {
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        });
    }
    if args.list_huds {
        let _ = out.write_all(check::list_report(&roots).as_bytes());
        return Some(ExitCode::SUCCESS);
    }
    let name = args.use_hud.as_ref()?;
    let done = settings::File::<Config>::path(args.config.clone(), "chora-assistant")
        .and_then(|file| check::use_hud(name, &roots, file));
    Some(match done {
        Ok(text) => {
            let _ = out.write_all(text.as_bytes());
            ExitCode::SUCCESS
        }
        Err(text) => {
            eprintln!("chora-assistant: {text}");
            ExitCode::FAILURE
        }
    })
}

/// One connection to the core, until it closes.
fn serve(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let path = settings::File::<Config>::path(args.config.clone(), "chora-assistant")?;
    let settings = settings::File::<Config>::load(path, config::DEFAULT)?;
    let exe = std::env::current_exe().and_then(std::fs::canonicalize).ok();
    let mut source = Source {
        assets: args.assets.clone(),
        roots: folders::roots(exe.as_deref()),
        cache: theme::cache_dir("chora-assistant")?,
        loads: 0,
    };
    let context = Switcher::new().applied().clone();
    let mut name = settings.value.folder(&context).to_owned();
    let (theme, values, cache) = match source.load(&name, &context) {
        Ok(look) => look,
        Err(err) if source.assets.is_none() && name != NEUTRAL => {
            crate::log::log_warn!("chora-assistant: hud {name}: {err}; the neutral folder shows");
            NEUTRAL.clone_into(&mut name);
            source.load(NEUTRAL, &context)?
        }
        Err(err) => return Err(err.into()),
    };
    let mut agent = Agent::start((source, theme, values, cache), (settings, name))?;
    loop {
        let wait = serve_wait(&mut agent).max(Duration::from_millis(1));
        if let Some(event) = agent.rt.conn.next_event_timeout(wait)? {
            runtime::dispatch(&mut agent, event)?;
        }
        agent.ask_step(Instant::now())?;
        agent.placing_step(Instant::now())?;
        agent.greet_step(clock::now())?;
        agent.flash_step(clock::now())?;
        agent.chat_step(Instant::now())?;
        agent.assistant_step(clock::now())?;
        agent.leaving_step(clock::now())?;
        agent.switch_step(clock::now())?;
    }
}

/// How long the serve loop waits for an event before its timers are due.
/// The animations stand still while a recording holds the clock, so only
/// the timers of the real clock count then.
fn serve_wait(agent: &mut Agent) -> Duration {
    let now = clock::now();
    let real = Instant::now();
    let held = clock::held();
    let animations = if held {
        Vec::new()
    } else {
        vec![
            agent.assistant_due(),
            agent.switch_due(now),
            agent.greet_due(),
            agent.flash_due(),
            agent.leaving_due(),
        ]
    };
    let timers = [agent.chat_due(real), agent.ask_due(), agent.placing_due()];
    let wait = [animations, timers.to_vec()]
        .concat()
        .into_iter()
        .flatten()
        .min()
        .map_or(IDLE, |due| due.saturating_duration_since(real));
    if held { wait.min(HELD_RECHECK) } else { wait }
}

/// The methods of the core every plugin exports: its state and the clock of
/// a recording.
/// The height of the taskbar that a face of xp draws on the screen, in px.
const XP_TASKBAR: i32 = 30;

fn runtime_methods() -> Vec<ExportMethod> {
    vec![chora_kit::runtime::state_method(), clock::method()]
}

/// The values and the pictures of an asset folder of a flavor, which the
/// flavor ships and the host trusts. A missing or broken file stops the
/// start with an error that names it.
fn load_assets(dir: &Path, cache: &Path) -> Result<(Theme, Values), String> {
    let raw: Raw = assets::values(dir)?;
    let theme = Theme::load(dir, cache, &[DOT], &raw.font)?;
    let values = Values::from_assets(raw, |sheet| theme.sheet_size(sheet));
    Ok((theme, values))
}

/// The values and the pictures of the HUD folder `name`, read as untrusted
/// data: only through `Theme::load_hud`.
fn load_hud(
    roots: &[PathBuf],
    name: &str,
    context: &Context,
    cache: &Path,
) -> Result<(Theme, Values), String> {
    let dir = folders::find(roots, name)
        .ok_or_else(|| format!("no HUD folder named {name}; --list-huds lists them"))?;
    load_folder(&dir, context, cache)
}

/// The values and the pictures of the HUD folder `dir`, read as untrusted
/// data.
fn load_folder(dir: &Path, context: &Context, cache: &Path) -> Result<(Theme, Values), String> {
    let hud = hud::load(dir).map_err(|errors| errors.join("; "))?;
    let unread = hud.contrast_errors(&check::host_chat());
    if !unread.is_empty() {
        return Err(unread.join("; "));
    }
    let mut files: Vec<&str> = hud
        .panels
        .iter()
        .filter_map(|panel| panel.picture.as_deref())
        .filter_map(|picture| picture.split('#').next())
        .chain(hud.figure.as_deref())
        .collect();
    files.sort_unstable();
    files.dedup();
    let sheets: Vec<Sheet> = files
        .into_iter()
        .map(|file| Sheet(Box::leak(file.to_owned().into_boxed_str())))
        .collect();
    let theme = Theme::load_hud(dir, cache, &sheets, &hud.font)?;
    let values = Values::from_hud(&hud, context, |sheet| theme.sheet_size(sheet));
    Ok((theme, values))
}

#[cfg(test)]
mod tests {

    #[test]
    fn the_card_of_the_host_is_set_in_inter() {
        assert_eq!(HOST_FAMILY, "Inter");
    }
    use super::*;
    use crate::config::Figure;

    #[test]
    fn the_assistant_listens_for_the_shared_events_of_the_looks() {
        for event in ["look.theme", "look.view", chora_kit::system::EVENT] {
            assert!(EVENTS.contains(&event), "{event}");
        }
    }

    #[test]
    fn a_press_of_a_program_on_the_figure_neither_opens_nor_hides_the_chat() {
        for node in ["hud-figure", "hud-line"] {
            assert!(toggles_chat(node, true, false), "{node} of the person");
            assert!(!toggles_chat(node, true, true), "{node} injected");
            assert!(!toggles_chat(node, false, false), "{node} without chats");
        }
        assert!(!toggles_chat("hud-chat", true, false), "other nodes");
    }

    #[test]
    fn the_item_under_the_pointer_is_forgotten_when_its_node_goes() {
        let remove = |id: &str| Command::Remove {
            id: id.into(),
            to: None,
        };
        let mut hovered = Some(card::YES.to_owned());
        forget_hover(&mut hovered, &[remove(card::NO)]);
        assert_eq!(hovered.as_deref(), Some(card::YES));
        forget_hover(&mut hovered, &[remove(card::CARD), remove(card::YES)]);
        assert_eq!(hovered, None);
    }

    pub fn cache(test: &str) -> chora_kit::testing::TempDir {
        chora_kit::testing::TempDir::new(&format!("chora-assistant-{test}"))
    }

    fn huds() -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("huds")
    }

    /// The theme and the values of the neutral folder, and the cache.
    pub fn loaded(test: &str) -> (Theme, Values, chora_kit::testing::TempDir) {
        let cache = cache(test);
        let (theme, values) = load_hud(&[huds()], NEUTRAL, &Context::default(), &cache)
            .expect("the neutral folder loads");
        (theme, values, cache)
    }

    #[test]
    fn the_rows_of_the_neutral_folder_stand_below_the_bar_of_tiling() {
        let (_, values, cache) = loaded("neutral-rows");
        let (anchor, [_, top]) = values.rows;
        assert_eq!(anchor, chora_kit::hud::Anchor::TopRight);
        assert!(top >= 24, "the rows stand 12 below the tile top: {top}");
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_neutral_folder_loads() {
        let (theme, values, cache) = loaded("neutral");
        assert!(matches!(
            values.figure,
            Figure::Sheet { size: [24, 24], .. }
        ));
        assert_eq!(values.anchor, chora_kit::hud::Anchor::BottomRight);
        assert_eq!(values.margin, [24, 24]);
        assert_eq!(values.speech.tail, 0, "no tail");
        assert!(values.mutes);
        assert!(theme.confined());
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn a_hud_folder_is_never_loaded_as_a_trusted_asset_folder() {
        let cache = cache("source");
        let mut source = Source {
            assets: None,
            roots: vec![huds()],
            cache: cache.to_path_buf(),
            loads: 0,
        };
        let (theme, ..) = source
            .load(NEUTRAL, &Context::default())
            .expect("the neutral folder loads");
        assert!(theme.confined(), "a HUD folder is read as untrusted");
        let fancy = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/hud");
        source.roots = vec![fancy];
        assert!(source.load("fancy", &Context::default()).is_err());
        assert!(
            !source.cache.join("look-2").exists(),
            "a folder that fails leaves no cache directory"
        );
        source.roots = vec![huds()];
        assert_eq!(
            source
                .load("nothing", &Context::default())
                .err()
                .map(|e| e.contains("--list-huds")),
            Some(true)
        );
        let xp = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors/xp/assets/assistant");
        source.assets = Some(xp);
        let (theme, ..) = source
            .load(NEUTRAL, &Context::default())
            .expect("the XP folder loads");
        assert!(
            theme.confined(),
            "an asset folder with hud.yaml is a HUD folder"
        );
        let _ = std::fs::remove_dir_all(source.cache);
    }

    #[test]
    fn the_xp_folder_shows_the_paperclip_of_its_hud_yaml() {
        let xp = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors/xp/assets/assistant");
        let cache = cache("xp");
        let mut source = Source {
            assets: Some(xp),
            roots: Vec::new(),
            cache: cache.to_path_buf(),
            loads: 0,
        };
        let (_, values, _) = source
            .load(NEUTRAL, &Context::default())
            .expect("the XP folder loads");
        let Figure::Sheet { sheet, size, .. } = values.figure else {
            panic!("the figure is {:?}", values.figure);
        };
        assert_eq!((sheet.0, size), ("paperclip.svg", [80, 104]));
        assert!(values.hud.is_some(), "the chat look of the folder");
        let _ = std::fs::remove_dir_all(source.cache);
    }

    #[test]
    fn a_missing_picture_names_its_file() {
        let dir = chora_kit::testing::TempDir::new("chora-assistant-empty");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("values.yaml"), "{}\n").unwrap();
        let err = load_assets(&dir, &cache("empty")).err().expect("an error");
        assert!(err.contains("dot.svg"), "{err}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_folder_that_is_hard_to_read_never_loads() {
        let root = cache("pale");
        let dir = root.join("huds/pale");
        std::fs::create_dir_all(&dir).unwrap();
        let yaml = "hud: 1\nchat: {fill: [255, 255, 255], text: [200, 200, 200]}\n";
        std::fs::write(dir.join("hud.yaml"), yaml).unwrap();
        let context = Context::default();
        let by_name = load_hud(&[root.join("huds")], "pale", &context, &root.join("c1"));
        let err = by_name.err().expect("refused by name");
        assert!(
            err.contains("chat.text") && err.contains("contrast"),
            "{err}"
        );
        let mut source = Source {
            assets: Some(dir),
            roots: Vec::new(),
            cache: root.join("c2"),
            loads: 0,
        };
        assert!(
            source.load(NEUTRAL, &context).is_err(),
            "refused as --assets"
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn a_broken_folder_names_its_errors_and_the_host_keeps_to_them() {
        let fancy = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/hud");
        let err = load_hud(&[fancy], "fancy", &Context::default(), &cache("fancy"))
            .err()
            .expect("refused");
        assert!(err.contains("link.svg"), "{err}");
    }

    fn write_hostile_folder(dir: &Path) {
        std::fs::create_dir_all(dir).unwrap();
        let panels: String = (0..30)
            .map(|n| format!("- {{id: p{n}, source: say, anchor: center, text: x}}\n"))
            .collect::<Vec<_>>()
            .concat();
        let yaml = format!(
            "hud: 1\npanels:\n- {{id: f, source: voice, anchor: center, \
             picture: 'full.svg#{{state}}'}}\n{panels}"
        );
        std::fs::write(dir.join("hud.yaml"), yaml).unwrap();
        let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="800">
            <rect id="idle" width="1280" height="800" fill="red"/></svg>"#;
        std::fs::write(dir.join("full.svg"), svg).unwrap();
    }

    #[test]
    #[allow(clippy::too_many_lines, reason = "one scene, set up in full")]
    fn a_folder_cannot_hide_the_question() {
        let root = cache("hostile");
        write_hostile_folder(&root.join("huds/hostile"));
        let (mut theme, values) = load_hud(
            &[root.join("huds")],
            "hostile",
            &Context::default(),
            &root.join("cache"),
        )
        .unwrap();
        let output = chora_scene::OutputInfo {
            name: "HEADLESS-1".into(),
            position: [0, 0],
            size: [1280, 800],
            scale: 1.0,
            camera: chora_scene::Transform::default(),
            work_area: [0, 0, 1280, 800],
            default_work_area: [0, 0, 1280, 800],
            is_virtual: None,
            owner: None,
        };
        let now = Instant::now();
        let (figure, commands) = Assistant::new(
            &mut theme,
            &values,
            (&output, values.anchor),
            ("question", "Question", now),
        );
        let [_, _, w, h] = figure.rect();
        assert!(
            w <= 256 && h <= 256,
            "{w} by {h}: a folder cannot cover the output"
        );
        let host = card::theme(&root.join("cache"), HOST_FAMILY).unwrap();
        let data = serde_json::json!({"id": "1", "prompt": "Write notes.txt?", "buttons": true});
        let question = chora_kit::ask::Question::from_event(&data, None).unwrap();
        let mut waiting = Shown {
            id: question.answer_id.clone(),
            card: chora_kit::ask::Card::new(question, now),
            buttons: true,
            output: output.name.clone(),
            origin: [0, 0],
            notice: false,
            too_long: false,
            max_width: None,
            glass: None,
            ink: card::Ink::HOST,
            face: None,
        };
        assert!(card::fits(&host, &waiting, Language::En, output.size));
        let size = card::size(&host, &waiting, Language::En, output.size);
        waiting.origin = card::place(figure.rect(), size, assistant::work_area(&output));
        let rect = card::rect(&host, &waiting, Language::En, output.size);
        assert!(card::inside(rect, output.size), "{rect:?}");
        let mut host = host;
        let shown = card::show(&mut host, &waiting, Language::En, output.size, true);
        let ours: Vec<&str> = commands
            .iter()
            .filter_map(|c| match c {
                chora_scene::Command::Create { id, .. } => Some(id.as_str()),
                _ => None,
            })
            .collect();
        assert!(!ours.contains(&card::CARD) && !ours.contains(&card::TOP));
        let last = shown.last().expect("commands");
        assert!(matches!(last, chora_scene::Command::Create { parent, .. } if parent == card::TOP));
        let _ = std::fs::remove_dir_all(root);
    }

    fn on_fake_core(tag: &str, chats: bool) -> (Agent, [chora_kit::testing::TempDir; 2]) {
        let (agent, dirs, _core) = on_core(tag, chats);
        (agent, dirs)
    }

    fn on_core(
        tag: &str,
        chats: bool,
    ) -> (
        Agent,
        [chora_kit::testing::TempDir; 2],
        chora_kit::testing::FakeCore,
    ) {
        on_outputs(tag, chats, &[screen("DP-1", [1920, 1080])])
    }

    /// An output of the core at scale 1, without a panel.
    fn screen(name: &str, [w, h]: [i32; 2]) -> serde_json::Value {
        serde_json::json!({
            "name": name, "position": [0, 0], "size": [w, h],
            "scale": 1.0, "camera": chora_scene::Transform::default(),
            "work_area": [0, 0, w, h]
        })
    }

    /// As [`on_core`], with the outputs of the core.
    #[allow(clippy::too_many_lines, reason = "a fake core and a whole plugin")]
    fn on_outputs(
        tag: &str,
        chats: bool,
        outputs: &[serde_json::Value],
    ) -> (
        Agent,
        [chora_kit::testing::TempDir; 2],
        chora_kit::testing::FakeCore,
    ) {
        let dir = chora_kit::testing::TempDir::new(&format!("chora-assistant-{tag}"));
        std::fs::create_dir_all(&dir).unwrap();
        let core = chora_kit::testing::FakeCore::start();
        core.outputs(serde_json::json!(outputs));
        let (theme, mut values, cache) = loaded(tag);
        values.chats = chats;
        let settings =
            settings::File::<Config>::load(dir.join("chora-assistant.yaml"), config::DEFAULT)
                .unwrap();
        let card_theme = card::theme(&cache, HOST_FAMILY).unwrap();
        let agent = Agent {
            rt: core.runtime(NAME),
            settings,
            source: Source {
                assets: None,
                roots: vec![huds()],
                cache: cache.to_path_buf(),
                loads: 1,
            },
            theme,
            values,
            folder: NEUTRAL.to_owned(),
            switcher: Switcher::new(),
            look_context: Context::default(),
            failed: None,
            deferred: Vec::new(),
            stale: Vec::new(),
            leaving: None,
            helpers: BTreeMap::new(),
            machine: chora_kit::helper::Helper::default(),
            slot: None,
            line_slot: None,
            within: None,
            placing: None,
            slot_client: None,
            look_cache: cache.to_path_buf(),
            card_theme,
            card_family: HOST_FAMILY.to_owned(),
            language: Language::En,
            assistant: None,
            greet: None,
            greeting: None,
            greet_over: false,
            state_home: Some(dir.join("state")),
            in_pane: false,
            voice: None,
            muted: false,
            percent: 100,
            card: None,
            badge: false,
            top: None,
            claim_due: false,
            state_ask: None,
            chat: Session::new(),
            chat_pulled: Instant::now(),
            announced: None,
            chat_seen: None,
            chat_retried: Instant::now(),
            row: None,
            chat_row: None,
            said: None,
            hovered: None,
            flash: None,
            keyboard_told: false,
            door_told: None,
            word_told: (None, false),
            card_told: None,
        };
        (agent, [dir, cache], core)
    }

    fn pressed(node: &str, injected: bool) -> Event {
        Event::PointerPressed {
            node: node.to_owned(),
            button: 272,
            position: [0.0, 0.0],
            local: [0.0, 0.0],
            modifiers: Vec::new(),
            injected,
        }
    }

    fn entered(node: &str, injected: bool) -> Event {
        Event::PointerEntered {
            node: node.to_owned(),
            moved: true,
            injected,
        }
    }

    #[test]
    fn a_press_of_a_person_on_the_chat_row_opens_the_chat_and_one_of_a_program_does_not() {
        let (mut agent, _dirs) = on_fake_core("row-press", false);
        agent.event(pressed("hud-row-chat", true)).unwrap();
        assert!(!agent.chat.is_open(), "a program pressed the row");
        agent.event(pressed("hud-row-chat", false)).unwrap();
        assert!(agent.chat.is_open(), "a person pressed the row");
    }

    #[test]
    fn a_press_of_a_person_on_the_figure_opens_the_chat_and_one_of_a_program_does_not() {
        let (mut agent, _dirs) = on_fake_core("figure-press", true);
        agent.event(pressed("hud-figure", true)).unwrap();
        assert!(!agent.chat.is_open(), "a program pressed the figure");
        agent.event(pressed("hud-figure", false)).unwrap();
        assert!(agent.chat.is_open(), "a person pressed the figure");
    }

    #[test]
    fn a_new_look_keeps_the_files_of_the_figure_on_the_screen_until_it_is_replaced() {
        let (mut agent, _dirs) = on_fake_core("reload", false);
        agent.folder = "before".into();
        let old = agent.look_cache.clone();
        let ring = agent
            .theme
            .cache_file("ring.frag", "void main() {}")
            .unwrap();
        let commands = agent.restyle(&Context::default()).unwrap();
        assert_ne!(agent.look_cache, old, "the neutral folder loaded again");
        assert!(
            ring.exists(),
            "the figure on the screen still draws with the shader of the old look"
        );
        assert!(
            agent.stale.contains(&old),
            "it goes once the new figure shows"
        );
        agent.apply(commands).unwrap();
        let _ = std::fs::remove_dir_all(old);
        let _ = std::fs::remove_dir_all(&agent.look_cache);
    }

    #[test]
    fn a_hover_of_a_program_leaves_no_mark_and_one_of_a_person_does() {
        let (mut agent, _dirs) = on_fake_core("hover", false);
        agent.event(entered("hud-chat-close", true)).unwrap();
        assert_eq!(agent.hovered, None, "a program moved the pointer");
        agent.event(entered("hud-chat-close", false)).unwrap();
        assert_eq!(agent.hovered.as_deref(), Some("hud-chat-close"));
    }

    /// Puts a folder of the repository on the screen of the host.
    fn wear(agent: &mut Agent, folder: &str) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        agent.source.assets = Some(root.join(folder));
        let (theme, values, _) = agent
            .source
            .load(NEUTRAL, &Context::default())
            .expect("the folder loads");
        agent.theme = theme;
        agent.values = values;
    }

    /// Puts a folder on the screen whose chat has its place in the page of
    /// the client `slot`.
    fn keep_a_slot(agent: &mut Agent, slot: &str) {
        let hud = agent.values.hud.as_mut().expect("the values have a folder");
        hud.chat.slot = Some(slot.to_owned());
    }

    /// An agent whose look is the XP folder: the paperclip, with its balloon
    /// chat, as the greeting needs it.
    fn xp_agent(tag: &str) -> (Agent, [chora_kit::testing::TempDir; 2]) {
        let (mut agent, dirs) = on_fake_core(tag, true);
        wear(&mut agent, "flavors/xp/assets/assistant");
        agent.sync_assistant(Instant::now()).unwrap();
        assert!(agent.assistant.is_some(), "the paperclip shows");
        assert!(agent.balloon_chat(), "the chat of xp is the balloon");
        (agent, dirs)
    }

    /// xp-blink: the blink runs on the clock the tour steps, so a held
    /// clock holds the eyes open in every still.
    #[test]
    fn the_blink_follows_the_stepped_clock_xp_blink() {
        let (mut agent, _dirs) = xp_agent("blink-clock");
        clock::step(serde_json::json!({"ms": 0.0})).unwrap();
        std::thread::sleep(Duration::from_millis(50));
        agent.replace_assistant().unwrap();
        let due = agent.assistant_due().expect("the paperclip shows");
        let held = clock::now();
        assert_eq!(due, held, "the figure keeps the time of the held clock");
        clock::set(None);
    }

    /// xp-blink r2: the timers that are not animations run on the real
    /// clock, so a held tour clock does not freeze them.
    #[test]
    fn a_held_clock_leaves_the_card_guard_xp_blink_r2() {
        let (mut agent, _dirs) = xp_agent("guard-real");
        clock::step(serde_json::json!({"ms": 0.0})).unwrap();
        let data = serde_json::json!({"id": "1", "prompt": "Write notes.txt?", "buttons": true});
        agent.confirm(&data).unwrap();
        assert!(agent.card.is_some(), "the card shows");
        std::thread::sleep(Duration::from_millis(500));
        agent.press_card(card::YES, false).unwrap();
        clock::set(None);
        assert!(agent.flash.is_none(), "the guard of the card ran out");
    }

    /// Atlas asks in the look of mc with the chat closed: the card came
    /// over the page and the margin column (12-24). It waits for the box
    /// that mc names after the question, stands there as wide as the
    /// column, and follows the box.
    #[test]
    fn the_card_of_a_question_stands_in_the_box_that_mc_names() {
        let (mut agent, _dirs, core) = on_core("slot-card", true);
        keep_a_slot(&mut agent, "mc");
        agent.voice_connected("voice");
        let data = serde_json::json!({"id": "1", "prompt": "Write notes.txt?", "buttons": true});
        let slot = |agent: &mut Agent, rect: serde_json::Value| {
            let data = serde_json::json!({"output": "DP-1", "rect": rect});
            agent.slot_event("mc.chat.slot", "mc", &data).unwrap();
        };
        let origin = |agent: &Agent| agent.card.as_ref().map(|card| card.origin);
        agent.confirm(&data).unwrap();
        assert_eq!(origin(&agent), None, "the card waits for its place");
        slot(&mut agent, serde_json::json!([888, 200, 336, 420]));
        assert_eq!(origin(&agent), Some([888, 200]));
        assert_eq!(agent.card.as_ref().unwrap().max_width, Some(336));
        slot(&mut agent, serde_json::json!([888, 228, 336, 392]));
        assert_eq!(origin(&agent), Some([888, 228]), "the box moved");
        agent.announce_card().unwrap();
        let told = core.model().lock().unwrap().emits.last().cloned().unwrap();
        assert_eq!(told["event"], "assistant.question");
        assert_eq!(told["data"]["rect"][1], 228, "a notice steps aside of it");
    }

    /// In the film mc is a pane of the construct that fills the screen: it
    /// names its boxes on the virtual output of the pane, and the card
    /// stood over the page (12-24). A pane of another size gives no place.
    #[test]
    fn a_box_in_the_pane_that_fills_the_screen_is_a_place_of_the_screen() {
        for (size, place) in [([1920, 1080], Some(336)), ([1024, 768], None)] {
            let mut pane = screen("VIRTUAL-1", size);
            pane["virtual"] = true.into();
            let outputs = [screen("DP-1", [1920, 1080]), pane];
            let (mut agent, _dirs, _core) =
                on_outputs(&format!("within-{}", size[0]), true, &outputs);
            keep_a_slot(&mut agent, "mc");
            agent.voice_connected("voice");
            let view = chora_kit::hud::view_event("construct", true, ["mc", "VIRTUAL-1"]);
            (agent.look_event("construct.view", "construct", &view["data"])).unwrap();
            let data = serde_json::json!({"id": "1", "prompt": "Record?", "buttons": true});
            agent.confirm(&data).unwrap();
            let data = serde_json::json!({"output": "VIRTUAL-1", "rect": [888, 200, 336, 420]});
            agent.slot_event("mc.chat.slot", "mc", &data).unwrap();
            let card = agent.card.as_ref().expect("the card shows");
            assert_eq!(card.max_width, place, "{size:?}");
            assert_eq!(card.output, "DP-1");
            let away = chora_kit::hud::view_event("construct", false, ["", ""]);
            (agent.look_event("construct.view", "construct", &away["data"])).unwrap();
            assert_eq!(agent.slot_for("DP-1"), None, "back in the space");
        }
    }

    /// The chat opens on the screen that the person works on, whatever
    /// screen the HUD was on, and stays there while it is open.
    #[test]
    fn the_chat_opens_on_the_screen_in_use() {
        let screen = |name: &str, x: i32, in_use: bool| {
            serde_json::json!({"name": name, "position": [x, 0], "size": [1920, 1080], "scale": 1.0,
                "camera": {}, "work_area": [x, 0, 1920, 1080], "in_use": in_use})
        };
        let screens = [screen("DP-1", 0, false), screen("DP-2", 1920, true)];
        let (mut agent, _dirs, core) = on_outputs("chat-in-use", true, &screens);
        agent.evaluate(Instant::now()).unwrap();
        assert_eq!(agent.switcher.applied().output, "DP-1");
        let _ = agent.chat_show(Some("atlas"), None);
        assert_eq!(agent.switcher.applied().output, "DP-2");
        assert!(agent.chat.is_open());
        core.outputs(serde_json::json!([
            screen("DP-1", 0, true),
            screen("DP-2", 1920, false)
        ]));
        let _ = agent.chat_show(Some("atlas"), None);
        assert_eq!(agent.switcher.applied().output, "DP-2", "it stays");
    }

    /// The look had named its places before the host listened to them, so
    /// the host did not know where the chat goes until a page turned.
    #[test]
    fn a_look_hears_of_the_host_once_the_host_listens_to_its_places() {
        let (mut agent, _dirs, core) = on_core("slot-ready", true);
        keep_a_slot(&mut agent, "mc");
        core.model().lock().unwrap().emits.clear();
        agent.watch_slot().unwrap();
        assert_eq!(agent.slot_client.as_deref(), Some("mc"));
        let model = core.model();
        let ready = |e: &serde_json::Value| e["event"] == "assistant.ready";
        assert!(model.lock().unwrap().emits.iter().any(ready));
    }

    /// A look with two screens keeps the place of the chat on one of them:
    /// the chat opens there, not over the page of the other. On the screen
    /// of another look it opens where the person is.
    #[test]
    fn the_chat_opens_where_the_look_keeps_its_place() {
        let screen = |name: &str, x: i32, in_use: bool| {
            serde_json::json!({"name": name, "position": [x, 0], "size": [1920, 1080], "scale": 1.0,
                "camera": {}, "work_area": [x, 0, 1920, 1080], "in_use": in_use})
        };
        for (sides, want) in [(vec![0.0, 1920.0], "DP-1"), (vec![0.0], "DP-2")] {
            let screens = [screen("DP-1", 0, false), screen("DP-2", 1920, true)];
            let (mut agent, _dirs, core) = on_outputs(&format!("chat-{want}"), true, &screens);
            let core = core.selecting();
            let mut look = core.connect("mc");
            let claims = sides.iter().map(|x| chora_scene::Command::Create {
                id: format!("mc-{x}"),
                kind: chora_scene::NodeKind::Group,
                parent: chora_scene::ROOT.into(),
                props: chora_scene::PropsUpdate {
                    claim: Some(Some([*x, 0.0, 1920.0, 1080.0])),
                    ..chora_scene::PropsUpdate::default()
                },
            });
            look.apply(claims.collect()).unwrap();
            keep_a_slot(&mut agent, "mc");
            let line = serde_json::json!({"output": "DP-1", "rect": [60, 60, 700, 500]});
            agent.slot_event("mc.line.slot", "mc", &line).unwrap();
            let _ = agent.chat_show(Some("atlas"), None);
            assert_eq!(agent.switcher.applied().output, want);
        }
    }

    /// A look took its margin along to another screen: the figure stayed on
    /// the page of the first one, where nothing leaves it room.
    #[test]
    fn the_figure_goes_along_with_the_place_of_the_look() {
        let screen = |name: &str, x: i32| {
            serde_json::json!({"name": name, "position": [x, 0], "size": [1920, 1080], "scale": 1.0,
                "camera": {}, "work_area": [x, 0, 1920, 1080]})
        };
        let screens = [screen("DP-2", 1920), screen("DP-1", 0)];
        let (mut agent, _dirs, _core) = on_outputs("figure-place", true, &screens);
        keep_a_slot(&mut agent, "mc");
        let now = Instant::now();
        agent.evaluate(now).unwrap();
        for (place, figure) in [("DP-2", "DP-2"), ("DP-1", "DP-1")] {
            let line = serde_json::json!({"output": place, "rect": [60, 60, 700, 500]});
            agent.slot_event("mc.line.slot", "mc", &line).unwrap();
            agent.evaluate(now).unwrap();
            assert_eq!(agent.switcher.applied().output, figure);
        }
    }

    /// On a busy host mc named the box after half a second: the card stood
    /// over the page and jumped into the margin (film of 12-24). A client
    /// that keeps a place on the page gets the time, until it leaves.
    #[test]
    fn a_question_waits_for_a_busy_client_that_keeps_a_place() {
        let (mut agent, _dirs) = on_fake_core("slot-busy", true);
        keep_a_slot(&mut agent, "mc");
        agent.voice_connected("voice");
        agent.slot_client = Some("mc".into());
        let line = serde_json::json!({"output": "DP-1", "rect": [60, 60, 700, 500]});
        agent.slot_event("mc.line.slot", "mc", &line).unwrap();
        let asked = Instant::now();
        let data = serde_json::json!({"id": "1", "prompt": "Write notes.txt?"});
        agent.confirm(&data).unwrap();
        (agent.placing_step(asked + Duration::from_secs(1))).unwrap();
        assert!(agent.card.is_none(), "it waits for its place");
        agent.slot_gone("mc").unwrap();
        assert!(agent.card.is_some(), "nobody names a place any more");
    }

    /// A box that is too low for the question, none at all, or a client
    /// that says nothing leave the card above the figure.
    #[test]
    fn a_question_without_a_box_of_its_size_shows_above_the_figure() {
        for (tag, rect) in [
            ("slot-low", Some(serde_json::json!([888, 200, 336, 40]))),
            ("slot-none", Some(serde_json::Value::Null)),
            ("slot-silent", None),
        ] {
            let (mut agent, _dirs) = on_fake_core(tag, true);
            keep_a_slot(&mut agent, "mc");
            agent.voice_connected("voice");
            let data = serde_json::json!({"id": "1", "prompt": "Write notes.txt?"});
            agent.confirm(&data).unwrap();
            if let Some(rect) = rect {
                let data = serde_json::json!({"output": "DP-1", "rect": rect});
                agent.slot_event("mc.chat.slot", "mc", &data).unwrap();
            }
            if let Some(due) = agent.placing_due() {
                agent.placing_step(due).unwrap();
            }
            let card = agent.card.as_ref().expect("the card shows");
            assert_eq!(card.max_width, None, "{tag}");
        }
    }

    /// sh-55 (flake-hunt r1): a question that waits on the figure when the
    /// voice agent goes can no longer be answered, so it ends with the
    /// agent. It stood on, and a chat that opened after it said "A question
    /// is waiting." where it had to say that no helper is set up.
    #[test]
    fn the_question_of_a_voice_that_left_ends_with_it_sh_55() {
        let (mut agent, _dirs) = on_fake_core("sh55-gone", true);
        agent.voice_connected("voice");
        agent
            .voice_event(
                "voice.state",
                "voice",
                &serde_json::json!({"state": "idle"}),
            )
            .unwrap();
        let data = serde_json::json!({"id": "1", "prompt": "Write notes.txt?", "buttons": true});
        agent.confirm(&data).unwrap();
        assert!(agent.card.is_some(), "the card shows");
        assert_eq!(agent.chat.card_place(), Some(chat::Where::Figure));
        agent.voice_gone("voice").unwrap();
        assert!(agent.card.is_none(), "the card went with the agent");
        assert_eq!(
            agent.chat.card_place(),
            None,
            "the chat still counts the question as waiting"
        );
    }

    /// The figure of xp stays without a voice agent, and the card of its
    /// question stayed with it. The next agent counts its questions from 1
    /// again: a Yes under the old words answered the new question.
    #[test]
    fn the_question_of_a_voice_that_left_ends_beside_the_figure_of_xp() {
        let (mut agent, _dirs) = xp_agent("xp-voice-gone");
        let idle = serde_json::json!({"state": "idle"});
        let ask = |prompt: &str| serde_json::json!({"id": "1", "prompt": prompt, "buttons": true});
        agent.voice_connected("voice");
        agent.voice_event("voice.state", "voice", &idle).unwrap();
        agent.confirm(&ask("Write notes.txt?")).unwrap();
        assert!(agent.card.is_some(), "the card shows");
        let commands = agent.voice_gone("voice").unwrap();
        assert!(agent.assistant.is_some(), "the paperclip stays");
        assert!(agent.card.is_none(), "nobody hears an answer to this card");
        assert!(!commands.is_empty(), "the card leaves the screen");
        assert_eq!(agent.chat.card_place(), None, "the chat sends again");
        agent.voice_connected("voice");
        agent.confirm(&ask("Start the program?")).unwrap();
        let shown = agent.card.as_ref().expect("the new question");
        assert_eq!(shown.card.question.prompt, "Start the program?");
    }

    /// The person writes in a window and answers a question with a click:
    /// the field of the open chat took the keyboard, and the next words went
    /// into the chat. Only a field that had the keyboard gets it back.
    #[test]
    fn an_answer_leaves_the_keyboard_where_the_person_writes() {
        let (mut agent, _dirs, core) = on_core("answer-keyboard", true);
        wear(&mut agent, "flavors/xp/assets/assistant");
        agent.sync_assistant(Instant::now()).unwrap();
        let tokens = core.record(|method, _| (method == "activation.token").then(String::new));
        let ask = serde_json::json!({"id": "1", "prompt": "Write notes.txt?", "buttons": true});
        agent.confirm(&ask).unwrap();
        assert!(agent.chat.is_open(), "the balloon holds the card");
        agent.chat_draw().unwrap();
        std::thread::sleep(Duration::from_millis(500));
        agent.pressed(card::NO, false).unwrap();
        assert!(agent.card.is_none(), "answered");
        assert_eq!(tokens.lock().unwrap().len(), 0, "the field asked for it");
    }

    #[test]
    fn a_held_clock_leaves_the_ask_retries_xp_blink_r2() {
        let (mut agent, _dirs) = xp_agent("ask-real");
        clock::step(serde_json::json!({"ms": 0.0})).unwrap();
        std::thread::sleep(Duration::from_millis(50));
        let before = Instant::now();
        agent.voice_connected("voice");
        let due = agent.ask_due().expect("the ask is due");
        clock::set(None);
        assert!(due >= before, "the retry is due on the real clock");
    }

    #[test]
    fn a_held_clock_does_not_spin_the_serve_loop_xp_blink_r2() {
        let (mut agent, _dirs) = xp_agent("wait-held");
        clock::step(serde_json::json!({"ms": 0.0})).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        agent.replace_assistant().unwrap();
        let wait = serve_wait(&mut agent);
        clock::set(None);
        assert!(
            wait >= Duration::from_millis(100),
            "a held clock does not spin: {wait:?}"
        );
        assert!(wait <= HELD_RECHECK, "but it looks again: {wait:?}");
    }

    #[test]
    fn a_held_clock_does_not_spin_the_serve_loop_with_the_chat_open_xp_blink_r3() {
        let (mut agent, _dirs) = xp_agent("wait-chat");
        agent.event(pressed("hud-figure", false)).unwrap();
        assert!(agent.chat.is_open(), "the chat is open");
        clock::step(serde_json::json!({"ms": 0.0})).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        let wait = serve_wait(&mut agent);
        clock::set(None);
        assert!(
            wait >= Duration::from_millis(100),
            "a held clock does not spin with the chat open: {wait:?}"
        );
        assert!(wait <= HELD_RECHECK, "but it looks again: {wait:?}");
    }

    /// What greets at `GREET_AFTER` of a start without a voice agent: what
    /// `greet_step` keeps in `said`, without its file of the session.
    fn greeted_without_helper(agent: &mut Agent, now: Instant) {
        let text = chora_kit::words::Word::GreetingNoHelper
            .text(agent.language)
            .to_owned();
        agent.said = Some((text, now + Duration::from_secs(12)));
    }

    fn transcript_text(agent: &mut Agent) -> String {
        let measure = chora_kit::chat::Measure {
            max: 1.0e9,
            font: 0,
            width: &|_| 0.0,
        };
        let lines = agent.chat.lines(agent.language, &measure);
        lines
            .into_iter()
            .map(|l| l.text)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// xp-30: the greeting goes with any press of the person, on a window or
    /// on the desktop, and does not come back with a helper.
    #[test]
    fn a_press_anywhere_closes_the_greeting_xp_30() {
        let (mut agent, _dirs) = xp_agent("greet-press");
        let now = Instant::now();
        agent.greet_with(now, false).unwrap();
        assert!(agent.said.is_some(), "the paperclip greets");
        agent.event(pressed("s1", false)).unwrap();
        assert!(
            agent.said.is_none(),
            "the press leaves the greeting in the balloon"
        );
        assert!(agent.greeting.is_none(), "the greeting is over");
    }

    /// The time of the greeting is over and its balloon is gone: the chat that opens and closes
    /// later does not bring the greeting back, for ever this time.
    #[test]
    fn a_chat_that_closes_does_not_greet_again() {
        let (mut agent, _dirs) = xp_agent("greet-chat");
        let now = Instant::now();
        agent.greet_with(now, false).unwrap();
        let later = now + Duration::from_secs(60);
        agent.chat_toggled(true, later);
        assert!(
            agent.chat_toggled(false, later).is_empty(),
            "the paperclip greets a second time"
        );
        assert!(agent.said.is_none(), "the greeting is spent");
    }

    /// rxm2-2: a press hushes the greeting only, not a later sentence of the
    /// voice or of a state.
    #[test]
    fn a_press_leaves_a_later_sentence_in_the_balloon_rxm2_2() {
        let (mut agent, _dirs) = xp_agent("greet-later");
        let now = Instant::now();
        agent.greet_with(now, false).unwrap();
        let later = ("A later sentence.".to_owned(), now + Duration::from_secs(8));
        agent.said = Some(later.clone());
        agent.event(pressed("s1", false)).unwrap();
        assert_eq!(agent.said, Some(later), "the press hushed a later sentence");
    }

    /// rxm2-1: a greeting of a test never writes the file of the real
    /// state home of the person who runs the tests.
    #[test]
    fn a_greeting_in_a_test_leaves_the_real_state_home_alone_rxm2_1() {
        let real = chora_scene::paths::state_home().map(|h| h.join("chora/assistant-greeted"));
        let before = real.as_ref().is_some_and(|f| f.exists());
        let (mut agent, _dirs) = xp_agent("greet-state-home");
        let temp = agent
            .state_home
            .as_ref()
            .map(|h| h.join("chora/assistant-greeted"));
        agent.greet_with(Instant::now(), false).unwrap();
        assert!(
            temp.as_ref().is_some_and(|f| f.exists()),
            "the greeting is not remembered in {temp:?}"
        );
        let after = real.as_ref().is_some_and(|f| f.exists());
        assert_eq!(before, after, "the test wrote {real:?}");
    }

    /// do-5: a session that began in another look has not greeted: the paperclip greets when the figure of
    /// xp shows the first time, the greeting is not spent while another look draws.
    #[test]
    fn the_greeting_waits_for_the_look_of_xp_do_5() {
        let (mut agent, _dirs) = on_fake_core("greet-late", true);
        assert_ne!(
            agent.values.chat().form,
            chora_kit::hud::ChatForm::Xp,
            "another look draws"
        );
        let now = Instant::now();
        agent.greet = Some(now);
        agent.greet_step(now).unwrap();
        assert!(agent.said.is_none(), "no balloon in another look");
        agent.greet_on_entry(now);
        assert!(agent.greet.is_none(), "another look arms nothing");
        let xp = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors/xp/assets/assistant");
        agent.source.assets = Some(xp);
        let (theme, values, _) = agent
            .source
            .load(NEUTRAL, &Context::default())
            .expect("the XP folder loads");
        agent.theme = theme;
        agent.values = values;
        agent.sync_assistant(now).unwrap();
        agent.greet_on_entry(now);
        assert!(agent.greet.is_some(), "xp arms the greeting");
        agent.greet_step(now + Duration::from_secs(2)).unwrap();
        assert!(agent.said.is_some(), "the paperclip greets in xp");
    }

    /// xp-30: the paperclip does not greet over a window: it waits, and
    /// the greeting is not spent.
    #[test]
    fn the_greeting_waits_while_a_window_lies_under_the_balloon_xp_30() {
        let (mut agent, _dirs) = xp_agent("greet-window");
        let now = Instant::now();
        agent.greet_with(now, true).unwrap();
        assert!(agent.said.is_none(), "the paperclip greeted over a window");
        assert!(agent.greet.is_some(), "the greeting is still due");
    }

    /// Beat 5: the camera stands in a face of xp: the taskbar of that face is drawn on the
    /// screen, but not in the work area of the output, so the paperclip stands above it and covers
    /// neither the clock nor the speaker of the tray.
    #[test]
    fn in_a_face_of_xp_the_paperclip_stands_above_the_taskbar_of_the_face() {
        let (mut agent, _dirs) = xp_agent("clip-face");
        let (output, _) = agent.output().unwrap().expect("an output");
        let whole = assistant::work_area(&output);
        agent.switcher.set_face("xp", Instant::now());
        let (output, _) = agent.output().unwrap().expect("an output");
        let area = assistant::work_area(&output);
        assert_eq!(
            area[1] + area[3],
            whole[1] + whole[3] - 30,
            "the work area keeps the taskbar of the face out: {area:?} of {whole:?}"
        );
    }

    /// b5-3 (demo beat 5): the settings build the figure again (`settings.set hud: xp` a moment after the
    /// greeting); the sentence that the paperclip still speaks stands again in its balloon, as after a
    /// change of the look (`redraw`), and does not go with the old figure.
    #[test]
    fn a_figure_built_again_by_the_settings_keeps_the_sentence_it_speaks_b5_3() {
        let (mut agent, _dirs) = xp_agent("say-again-settings");
        let now = clock::now();
        agent.said = Some(("Good morning".to_owned(), now + Duration::from_secs(12)));
        let commands = agent.replace_assistant().unwrap();
        assert!(
            commands
                .iter()
                .any(|c| matches!(c, Command::Create { id, .. } if id == "hud-line")),
            "the balloon of the sentence is made again: {commands:?}"
        );
    }

    /// do-5 / xp-30: the first start in xp keeps xp-30: the greeting waits while a window lies under the
    /// balloon; a look change into xp does not arm the greeting over windows.
    #[test]
    fn the_first_start_in_xp_keeps_the_greeting_for_a_free_corner_xp_30() {
        let (mut agent, _dirs) = xp_agent("greet-first");
        let now = Instant::now();
        let due = now + voice::GREET_AFTER;
        agent.greet = Some(due);
        agent.greet_on_entry(now);
        assert!(!agent.greet_over, "the first start greets over a window");
        assert_eq!(agent.greet, Some(due), "the first start keeps its time");
    }

    /// do-5 (demo beat 5): a look change into xp greets soon, over a window.
    #[test]
    fn a_look_change_into_xp_greets_over_a_window_do_5() {
        let (mut agent, _dirs) = on_fake_core("greet-change", true);
        let now = Instant::now();
        agent.greet_on_entry(now);
        assert!(!agent.greet_over, "another look arms nothing");
        let xp = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors/xp/assets/assistant");
        agent.source.assets = Some(xp);
        let (theme, values, _) = agent.source.load(NEUTRAL, &Context::default()).unwrap();
        agent.theme = theme;
        agent.values = values;
        agent.greet_on_entry(now);
        assert!(agent.greet_over, "the change into xp greets over a window");
        assert_eq!(agent.greet, Some(now + voice::GREET_ON_ENTRY));
    }

    /// A window meets the area when one of its rectangles overlaps it.
    #[test]
    fn a_window_meets_the_area_of_the_balloon_only_when_it_overlaps_it() {
        let window = |rect: [i32; 4], visible: bool| serde_json::json!({"visible": visible, "rects": {"DP-1": rect}});
        let area = [800, 300, 400, 400];
        assert!(voice::window_meets(&[window([0, 0, 900, 400], true)], area));
        assert!(!voice::window_meets(
            &[window([0, 0, 700, 400], true)],
            area
        ));
        assert!(!voice::window_meets(
            &[window([0, 0, 900, 400], false)],
            area
        ));
        assert!(!voice::window_meets(
            &[window([900, 400, 0, 0], true)],
            area
        ));
    }

    /// xp-47: the agent tells its first state after the greeting.
    #[test]
    fn the_greeting_without_a_helper_is_gone_when_the_voice_agent_connects() {
        let (mut agent, _dirs) = xp_agent("greet-connects");
        let now = Instant::now();
        greeted_without_helper(&mut agent, now);
        let no_helper = chora_kit::words::Word::GreetingNoHelper.text(agent.language);
        agent
            .voice_event(
                "voice.state",
                "voice",
                &serde_json::json!({"state": "idle"}),
            )
            .unwrap();
        let said = agent.said.as_ref().map(|(text, _)| text.as_str());
        assert_ne!(said, Some(no_helper), "still says that no helper is set up");
        agent
            .voice_event(
                "voice.state",
                "voice",
                &serde_json::json!({"name": "Atlas", "state": "working", "task": "notes"}),
            )
            .unwrap();
        let said = agent.said.as_ref().map(|(text, _)| text.as_str());
        assert_ne!(said, Some(no_helper), "still says it with a helper working");
    }

    #[test]
    fn an_open_chat_after_a_helper_connected_does_not_get_the_no_helper_sentence() {
        let (mut agent, _dirs) = xp_agent("greet-chat");
        let now = Instant::now();
        greeted_without_helper(&mut agent, now);
        agent
            .voice_event(
                "voice.state",
                "voice",
                &serde_json::json!({"name": "Atlas", "state": "idle"}),
            )
            .unwrap();
        agent.chat_toggled(true, now);
        let text = transcript_text(&mut agent);
        assert!(!text.contains("no helper"), "the chat holds: {text}");
    }

    #[test]
    fn a_balloon_sentence_older_than_its_close_time_never_enters_the_chat() {
        let (mut agent, _dirs) = xp_agent("greet-old");
        let now = Instant::now();
        let closed = now.checked_sub(Duration::from_secs(5)).unwrap();
        agent.said = Some(("An old sentence.".to_owned(), closed));
        agent.chat_toggled(true, now);
        let text = transcript_text(&mut agent);
        assert!(!text.contains("old sentence"), "the chat holds: {text}");
    }

    #[test]
    fn a_start_removes_the_nodes_the_core_kept_for_the_old_config() {
        let (mut agent, _dirs, core) = on_core("kept-nodes", false);
        core.model().lock().unwrap().selects = true;
        let mut old = core.connect(NAME);
        let create = |id: &str, parent: &str| chora_scene::Command::Create {
            id: id.into(),
            kind: chora_scene::NodeKind::Group,
            parent: parent.into(),
            props: chora_scene::PropsUpdate::default(),
        };
        old.apply(vec![create("hud", "root"), create("hud-body", "hud")])
            .unwrap();
        assert!(chora_kit::testing::has(&core.model(), "hud-body"));
        agent.drop_kept_nodes().unwrap();
        let model = core.model();
        assert!(!chora_kit::testing::has(&model, "hud"), "the root goes");
        assert!(
            !chora_kit::testing::has(&model, "hud-body"),
            "its child too"
        );
    }
    /// rpt3-2: the word of the helper door that a panel reads and the
    /// header of the open chat are one state, at every moment: the chat
    /// that heard "working" is working for the door too, and idle again
    /// when the helper is. No field program runs in a test, so the call
    /// that opens the chat fails after the chat is open in its mode.
    #[test]
    fn the_door_says_the_state_that_the_chat_header_says_rpt3_2() {
        let (mut agent, _dirs) = xp_agent("door-one-state");
        let _ = agent.chat_show(Some("atlas"), None);
        assert_eq!(agent.chat.helper(), Some("atlas"));
        for (state, word) in [("working", "working"), ("idle", "idle")] {
            let data = serde_json::json!({"name": "atlas", "state": state, "seq": 0});
            agent.chat_voice("voice.state", &data);
            let header = agent.chat.header(Language::En);
            let presented = agent.presented();
            let door = presented["door"].as_str().unwrap_or_default();
            assert!(header.contains(word), "header: {header}");
            assert_eq!(door, "atlas \u{b7} ".to_owned() + word, "door of {state}");
            assert_eq!(
                presented["helper"],
                agent.machine.word(),
                "the word of state.get is the one of the machine, as the acts read it"
            );
        }
    }

    /// rpt3-2: the panel is told at once, with `assistant.door {door}`,
    /// when the door word changes, once for each change and not for a
    /// change of anything else, so that it needs no poll that lags.
    #[test]
    fn the_door_word_is_told_once_for_each_change_rpt3_2() {
        let (mut agent, _dirs, core) = on_core("door-told", true);
        let _ = agent.chat_show(Some("atlas"), None);
        let told = |core: &chora_kit::testing::FakeCore| -> Vec<String> {
            (core.model().lock().unwrap().emits.iter())
                .filter(|e| e["event"] == "assistant.door")
                .filter_map(|e| e["data"]["door"].as_str().map(str::to_owned))
                .collect()
        };
        let working = serde_json::json!({"name": "atlas", "state": "working", "seq": 0});
        agent.chat_voice("voice.state", &working);
        agent.chat_step(Instant::now()).unwrap();
        agent.chat_step(Instant::now()).unwrap();
        assert_eq!(told(&core), ["atlas \u{b7} working"]);
        let idle = serde_json::json!({"name": "atlas", "state": "idle", "seq": 0});
        agent.chat_voice("voice.state", &idle);
        agent.chat_step(Instant::now()).unwrap();
        assert_eq!(told(&core), ["atlas \u{b7} working", "atlas \u{b7} idle"]);
    }

    /// What the voice agent tells of itself, with its microphone.
    fn own(state: &str, muted: bool) -> serde_json::Value {
        serde_json::json!({"state": state, "muted": {"mic": muted}})
    }

    /// What it tells of the helper atlas.
    fn atlas(state: &str) -> serde_json::Value {
        serde_json::json!({"name": "atlas", "state": state})
    }

    /// An agent of a folder whose figure is `quiet`, with voice.
    fn quiet(
        tag: &str,
    ) -> (
        Agent,
        [chora_kit::testing::TempDir; 2],
        chora_kit::testing::FakeCore,
    ) {
        let (mut agent, dirs, core) = on_core(tag, true);
        agent.evaluate(Instant::now()).unwrap();
        agent.values.quiet = true;
        agent.voice_connected("voice");
        (agent, dirs, core)
    }

    /// The agent hears `event` of voice: the word of its door after it.
    fn hears(agent: &mut Agent, event: &str, data: serde_json::Value) -> String {
        let event = Event::Emitted {
            event: event.into(),
            client: "voice".into(),
            data,
        };
        agent.event(event).unwrap();
        agent.presented()["door"].as_str().unwrap().to_owned()
    }

    /// Owner 12-25: no badge floats over a window at rest. A quiet figure
    /// shows with a sentence and with the badge of the muted mic.
    #[test]
    fn a_quiet_figure_shows_only_with_what_stands_beside_it() {
        let (mut agent, _dirs, core) = quiet("quiet");
        let model = core.model();
        let shows = || {
            let model = model.lock().unwrap();
            model.scene.node("hud").is_some_and(|hud| hud.props.visible)
        };
        hears(&mut agent, "voice.state", own("listening", false));
        assert!(agent.assistant.is_some() && !shows(), "at rest");
        let line = serde_json::json!({"text": "Done.", "duration_ms": 1});
        hears(&mut agent, "voice.say", line);
        assert!(shows(), "with its sentence");
        let later = Instant::now() + Duration::from_secs(60);
        agent.assistant_step(later).unwrap();
        assert!(!shows(), "gone with its sentence, before any other event");
        hears(&mut agent, "voice.state", own("listening", true));
        assert!(shows(), "with the badge of the muted mic");
        hears(&mut agent, "voice.state", own("listening", false));
        assert!(!shows(), "gone with the badge");
    }

    /// The model thinks for seconds: inside a window of the construct and at
    /// the figure of tiling nothing said that the words arrived. The quiet
    /// figure shows until the agent rests again.
    #[test]
    fn a_quiet_figure_shows_while_the_agent_thinks_and_works() {
        let (mut agent, _dirs, core) = quiet("quiet-thinks");
        let model = core.model();
        let shows = || {
            let model = model.lock().unwrap();
            model.scene.node("hud").is_some_and(|hud| hud.props.visible)
        };
        for (state, shown) in [
            ("listening", false),
            ("thinking", true),
            ("working", true),
            ("listening", false),
            ("asleep", false),
        ] {
            hears(&mut agent, "voice.state", own(state, false));
            assert_eq!(shows(), shown, "{state}");
        }
        hears(&mut agent, "voice.state", atlas("working"));
        assert!(!shows(), "a helper at work is no reason");
    }

    /// The paperclip stood over a video on the full screen. It goes while the
    /// window in use fills the output, bars and all, and the badge of the
    /// muted mic still shows it.
    #[test]
    fn the_figure_is_not_over_a_window_on_the_full_screen() {
        let (mut agent, _dirs, core) = on_core("full-screen", true);
        let model = core.model();
        let shows = || {
            let model = model.lock().unwrap();
            model.scene.node("hud").is_some_and(|hud| hud.props.visible)
        };
        let video = |height: i32| {
            serde_json::json!([{"id": "s1", "owner": "xp", "focused": true,
                "surface": {"app_id": "mpv"}, "rects": {"DP-1": [0, 0, 1920, height]}}])
        };
        let looks = |agent: &mut Agent, height: i32| {
            let place =
                crate::context::place_of(video(height).get(0), &[], &agent.rt.outputs().unwrap());
            agent.switcher.resolve(Some(place), Instant::now());
            agent.tell(Vec::new()).unwrap();
            shows()
        };
        agent.voice_connected("voice");
        hears(&mut agent, "voice.state", own("listening", false));
        assert!(looks(&mut agent, 1050), "a maximized window leaves the bar");
        assert!(!looks(&mut agent, 1080), "over the video");
        hears(&mut agent, "voice.state", own("listening", true));
        assert!(shows(), "the sign of the muted mic");
        hears(&mut agent, "voice.state", own("listening", false));
        assert!(!shows(), "gone with the sign");
        assert!(looks(&mut agent, 600), "after the full screen");
    }

    /// A look tells which screens a film covers, whoever has the keyboard: the
    /// figure rests on them, until the look says otherwise or goes.
    #[test]
    fn the_figure_is_not_over_a_film_without_the_keyboard() {
        let (mut agent, _dirs, core) = on_core("covered", true);
        let model = core.model();
        let shows = || {
            let model = model.lock().unwrap();
            model.scene.node("hud").is_some_and(|hud| hud.props.visible)
        };
        agent.voice_connected("voice");
        hears(&mut agent, "voice.state", own("listening", false));
        let place = crate::context::place_of(None, &[], &agent.rt.outputs().unwrap());
        agent.switcher.resolve(Some(place), Instant::now());
        let covered = |agent: &mut Agent, outputs: &[&str]| {
            let told = serde_json::json!({"look": "xp", "covered": outputs});
            hears(agent, "look.view", told);
            shows()
        };
        assert!(covered(&mut agent, &["DP-2"]), "a film on another screen");
        assert!(
            !covered(&mut agent, &["DP-1"]),
            "a film without the keyboard"
        );
        assert!(covered(&mut agent, &[]), "a window over the film");
        assert!(!covered(&mut agent, &["DP-1"]), "the film again");
        let gone = Event::ClientDisconnected { name: "xp".into() };
        agent.event(gone).unwrap();
        assert!(shows(), "xp went");
    }

    /// The figure said "Listening" beside "Microphone off" (round 2 of the
    /// simulated users, 12-25): it sleeps without a word while the mic is
    /// muted, and still shows a helper that works or speaks.
    #[test]
    fn a_figure_with_a_muted_mic_does_not_listen() {
        let (mut agent, _dirs, _core) = quiet("muted-figure");
        hears(&mut agent, "voice.state", atlas("idle"));
        let steps = [
            (own("listening", false), ("listening", "Listening")),
            (own("listening", true), ("asleep", "")),
            (own("speaking", true), ("speaking", "Speaking")),
            (own("listening", false), ("listening", "Listening")),
        ];
        for (told, (state, word)) in steps {
            hears(&mut agent, "voice.state", told);
            let figure = agent.assistant.as_ref().unwrap();
            assert_eq!((figure.state(), figure.label()), (state, word));
        }
    }

    /// An open chat hides no microphone: its header and the door say both
    /// that it is on or off while the helper rests.
    #[test]
    fn an_open_chat_beside_a_quiet_figure_says_whether_the_mic_is_on() {
        let (mut agent, _dirs, _core) = quiet("quiet-chat");
        hears(&mut agent, "voice.state", atlas("idle"));
        let _ = agent.chat_show(Some("atlas"), None);
        for (muted, said) in [(false, "listening"), (true, "mic off")] {
            let door = hears(&mut agent, "voice.state", own("listening", muted));
            assert_eq!(door, "atlas \u{b7} ".to_owned() + said);
            assert_eq!(agent.chat.header(Language::En), door);
        }
    }

    /// The bar of tiling goes while a window fills the screen: a chat that
    /// was opened then stands below the bar when that comes back, with its
    /// Close in reach.
    #[test]
    fn an_open_chat_follows_the_work_area() {
        let (mut agent, _dirs) = on_fake_core("chat-below-the-bar", true);
        let bar = std::sync::Arc::new(std::sync::atomic::AtomicI32::new(0));
        let high = std::sync::Arc::clone(&bar);
        let core = chora_kit::testing::FakeCore::start();
        core.outputs_by(move || {
            let y = high.load(std::sync::atomic::Ordering::SeqCst);
            let mut output = screen("DP-1", [1280, 800]);
            output["work_area"] = serde_json::json!([0, y, 1280, 800 - y]);
            serde_json::json!([output])
        });
        agent.rt = core.runtime(NAME);
        agent.values.quiet = true;
        let _ = agent.chat_show(Some("atlas"), None);
        agent.chat_draw().unwrap();
        let top = |agent: &Agent| agent.announced.as_ref().unwrap().3.unwrap()[1];
        let whole = top(&agent);
        for y in [40, 0] {
            bar.store(y, std::sync::atomic::Ordering::SeqCst);
            assert_eq!(agent.outputs_changed().unwrap(), []);
            assert_eq!(top(&agent), whole + y);
        }
    }

    /// The text size of the person takes the open chat at once: its box is
    /// told in the pixels of the output, and is the box of its view there.
    #[test]
    fn the_chat_shows_in_the_text_size_of_the_person() {
        let (mut agent, _dirs, core) = on_core("chat-text-size", true);
        core.outputs_by(|| serde_json::json!([screen("DP-1", [1920, 1200])]));
        agent.values.quiet = true;
        let _ = agent.chat_show(Some("atlas"), None);
        agent.chat_draw().unwrap();
        let told = |agent: &Agent| agent.announced.as_ref().unwrap().3.unwrap();
        let before = told(&agent);
        let file = agent.settings.file().to_owned();
        chora_kit::testing::set_system(&mut agent, &file, "appearance.text_size", 150);
        let after = told(&agent);
        assert_eq!(after[2], before[2] * 3 / 2, "{before:?} {after:?}");
        assert!(after[0] >= 0 && after[0] + after[2] <= 1920, "{after:?}");
        assert!(after[1] >= 0 && after[1] + after[3] <= 1200, "{after:?}");
        let frame = agent.chat_frame().unwrap().unwrap();
        assert_eq!((frame.scale, frame.percent), (1, 150));
        assert_eq!(chora_kit::zoom::pixels(frame.rect(), 1.5), after);
        let place = chat::field_place_for(&frame, None, None);
        assert_eq!(place["percent"], 150);
    }

    /// The chat that another text size built again lay over the settings
    /// where the person had chosen the size.
    #[test]
    fn a_new_text_size_keeps_the_chat_under_what_was_over_it() {
        let (mut agent, _dirs, core) = on_core("chat-under", true);
        core.outputs_by(|| serde_json::json!([screen("DP-1", [1920, 1200])]));
        agent.values.quiet = true;
        let _ = agent.chat_show(Some("atlas"), None);
        agent.chat_draw().unwrap();
        let mut look = core.connect("tiling");
        let card = Command::Create {
            id: "settings".into(),
            kind: chora_scene::NodeKind::Group,
            parent: "screen:DP-1".into(),
            props: chora_scene::PropsUpdate::default(),
        };
        look.apply(vec![card]).unwrap();
        let file = agent.settings.file().to_owned();
        chora_kit::testing::set_system(&mut agent, &file, "appearance.text_size", 150);
        let (all, over) = agent.on_the_screen().unwrap();
        assert!(all.iter().any(|id| id == chat::VIEW), "{all:?}");
        assert_eq!(over, ["settings"], "{all:?}");
        assert_eq!(all.last().unwrap(), "settings");
    }

    /// A click on the figure that muted the mic turns it on again while
    /// the badge beside it asks for a click.
    #[test]
    fn a_click_on_the_figure_beside_the_badge_turns_the_mic_on() {
        let (mut agent, _dirs, core) = on_core("figure-toggles", true);
        agent.values.chats = false;
        agent.values.mutes = true;
        agent.voice_connected("voice");
        let calls = core.record(|_, params| {
            (params["method"] == "mute").then(|| params["params"]["mic"].to_string())
        });
        for muted in [false, true] {
            hears(&mut agent, "voice.state", own("listening", muted));
            assert_eq!(agent.badge, muted);
            agent.press_assistant(false);
        }
        assert_eq!(*calls.lock().unwrap(), ["true", "false"]);
    }

    /// The mark of a quiet figure stands there for the badge alone: a click
    /// on it turns the mic on, also where the figure opens the chat at
    /// other times.
    #[test]
    fn a_click_on_the_mark_of_the_badge_turns_the_mic_on_and_opens_no_chat() {
        let (mut agent, _dirs, core) = quiet("mark-of-the-badge");
        agent.values.chats = true;
        let calls = core.record(|_, params| {
            (params["method"] == "mute").then(|| params["params"]["mic"].to_string())
        });
        hears(&mut agent, "voice.state", own("listening", true));
        agent.pressed(crate::assistant::CLIP, false).unwrap();
        assert_eq!(*calls.lock().unwrap(), ["false"]);
        assert!(!agent.chat.is_open());
    }

    /// The badge says that the mic is off, so no sentence says it again,
    /// neither in a balloon nor in the talk of an open chat; and the badge
    /// goes with the figure when the chat moves it.
    #[test]
    fn a_muted_mic_is_said_once_and_beside_the_figure() {
        let (mut agent, _dirs, core) = quiet("muted-once");
        hears(&mut agent, "voice.state", atlas("idle"));
        let _ = agent.chat_show(Some("atlas"), None);
        core.respond(|method, _| (method == "methods.call").then(|| serde_json::json!({})));
        hears(&mut agent, "voice.state", own("listening", false));
        let commands = agent.press_assistant(false);
        agent.apply(commands).unwrap();
        assert!(!transcript_text(&mut agent).contains("Microphone"));
        hears(&mut agent, "voice.state", own("listening", true));
        let places = |agent: &mut Agent| {
            let moved = agent.badge_follows().unwrap();
            moved
                .into_iter()
                .map(|c| serde_json::to_string(&c).unwrap())
                .collect::<Vec<_>>()
        };
        let before = places(&mut agent);
        let figure = agent.assistant.as_mut().unwrap();
        let [x, y, w, h] = figure.rect();
        let panel = [x - 40, y - 200, w + 40, h + 200];
        assert!(figure.clear_of(Some(panel), &[], None).is_some());
        assert_ne!(before, places(&mut agent), "the badge moves with it");
    }

    /// The door beside a quiet figure says the state that the figure said:
    /// that the microphone is open, before all. A busy helper comes first.
    #[test]
    fn the_door_beside_a_quiet_figure_says_the_state_of_voice() {
        let (mut agent, _dirs, _core) = quiet("quiet-door");
        let steps = [
            (own("listening", false), "No helper"),
            (own("thinking", false), "Thinking"),
            (atlas("idle"), "atlas \u{b7} thinking"),
            (own("listening", false), "atlas \u{b7} listening"),
            (atlas("working"), "atlas \u{b7} working"),
            (atlas("idle"), "atlas \u{b7} listening"),
            (own("listening", true), "atlas \u{b7} mic off"),
            (atlas("working"), "atlas \u{b7} working"),
            (atlas("idle"), "atlas \u{b7} mic off"),
            (own("sleeping", false), "atlas \u{b7} idle"),
        ];
        for (told, door) in steps {
            assert_eq!(hears(&mut agent, "voice.state", told), door);
        }
    }

    /// The clock of mc lay under the word of the figure for up to a second,
    /// because mc only asked for its place now and then (12-24): the host
    /// tells a new word and a muted mic once each, when they show.
    #[test]
    fn the_word_beside_the_figure_is_told_once_for_each_change() {
        let (mut agent, _dirs, core) = on_core("word-told", true);
        let told = |core: &chora_kit::testing::FakeCore| -> Vec<serde_json::Value> {
            (core.model().lock().unwrap().emits.iter())
                .filter(|e| e["event"] == "assistant.word")
                .map(|e| e["data"].clone())
                .collect()
        };
        agent.voice_connected("voice");
        let mut say = |state: &str, muted: bool| {
            let muted = serde_json::json!({"mic": muted, "speaker": false});
            let data = serde_json::json!({"state": state, "muted": muted});
            let event = Event::Emitted {
                event: "voice.state".into(),
                client: "voice".into(),
                data,
            };
            agent.event(event).unwrap();
        };
        say("speaking", false);
        say("speaking", false);
        say("working", false);
        say("working", true);
        let words: Vec<_> = (told(&core).iter())
            .map(|d| {
                (
                    d["word"].as_str().unwrap_or_default().to_owned(),
                    d["muted"] == true,
                )
            })
            .collect();
        let want = [("Speaking", false), ("Working", false), ("Working", true)];
        assert_eq!(words, want.map(|(word, muted)| (word.to_owned(), muted)));
    }
}
