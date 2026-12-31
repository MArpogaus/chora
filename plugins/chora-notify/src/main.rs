//! chora-notify: the notification server of the freedesktop specification
//! on the session bus. It shows each notification as a card in a corner of
//! the output in use, drawn into the root `screen:NAME`, and sends the
//! signals of the specification for a click or the end of the time.
//!
//! A block of the XP split (D73, `docs/xp-split.md`). Its look comes from
//! an asset folder: `--assets`, `CHORA_NOTIFY_ASSETS`, the installed
//! `/usr/share/chora/notify/assets`, else `plugins/chora-notify/assets` of
//! the source tree.

#![allow(
    clippy::print_stderr,
    reason = "a plugin logs to stderr, which the session keeps"
)]

mod bus;
mod card;
mod config;
mod kept;
mod log;
mod printer;

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    process::ExitCode,
    time::{Duration, Instant},
};

use crate::{
    bus::{Bus, DEFAULT, Ids, Life, Note, Reason, Request, Signal, StartError, next_id},
    card::{Card, Queue, Values},
    config::Config,
    kept::Kept,
    printer::Printer,
};
use chora_draw::{
    assets, icons,
    theme::{self, Theme},
};
use chora_kit::{
    clock,
    icons::Icons,
    notice as kit_notice,
    runtime::{self, Plugin, Runtime},
    settings::{self, Store},
    system, zoom,
};
use chora_scene::{
    Command, Event, OutputInfo,
    ipc::{ClientError, RpcError},
};

use clap::Parser;
use serde::Deserialize;
use serde_json::{Value, json};

/// The client name of the plugin, the prefix of its methods.
const NAME: &str = "notify";

/// The asset folder of the installed package.
const INSTALLED_ASSETS: &str = "/usr/share/chora/notify/assets";

/// The folder of the looks of the installed package, and in the source tree.
const LOOKS: [&str; 2] = [
    "/usr/share/chora/notify/looks",
    "plugins/chora-notify/looks",
];

/// The flavors of the installed package, and in the source tree: a flavor
/// may bring the folder of its look in `NAME/assets/notify`.
const FLAVORS: [&str; 2] = ["/usr/share/chora/flavors", "flavors"];

/// The notification server of chora.
#[derive(Parser)]
#[command(version)]
struct Args {
    /// The asset folder, with `values.yaml` and the pictures. Without it,
    /// the installed folder, else the source tree of the executable in
    /// `target/<profile>/`.
    #[arg(long, env = "CHORA_NOTIFY_ASSETS")]
    assets: Option<PathBuf>,
    /// The settings file. Without it, chora-notify reads
    /// $XDG_CONFIG_HOME/chora/chora-notify.yaml, by default in ~/.config,
    /// if it exists, or the default.
    #[arg(long)]
    config: Option<PathBuf>,
    /// The asset folder of a look, `NAME=DIR`; repeatable. `NAME-dark` is
    /// the folder of the look in the dark theme. The cards wear the folder
    /// that `assistant.look` of the HUD host names. Without it for a name,
    /// the folder `notify/looks/NAME` or `flavors/NAME/assets/notify` of
    /// the installed package, else the one of the source tree.
    #[arg(long = "look", value_name = "NAME=DIR")]
    looks: Vec<String>,
}

/// The parameters of `notify.show`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Show {
    #[serde(default)]
    #[allow(
        dead_code,
        reason = "the caller names itself; the card does not show it"
    )]
    app: String,
    #[serde(default)]
    replaces: Option<u32>,
    #[serde(default)]
    icon: String,
    summary: String,
    #[serde(default)]
    body: String,
    #[serde(default = "default_expire")]
    expire_ms: i32,
    #[serde(default)]
    urgency: kit_notice::Urgency,
}

/// The event that tells the end of a notice.
const CLOSED: &str = "notify.closed";

/// The data of [`CLOSED`] for each notice that ended: whether a person
/// pressed it, so that its caller can open what it names.
fn ends(signals: &[Signal]) -> impl Iterator<Item = Value> + '_ {
    signals.iter().filter_map(move |signal| {
        let Signal::Closed(id, _) = signal else {
            return None;
        };
        let press = Signal::Action(*id, DEFAULT.into());
        Some(json!({"id": id, "pressed": signals.contains(&press)}))
    })
}

const fn default_expire() -> i32 {
    -1
}

/// The parameters of `notify.close` and `notify.press`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Close {
    id: u32,
}

/// The parameters of `notify.print`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Print {
    view: String,
    on: bool,
    #[serde(default)]
    folded: bool,
}

/// The asset folders of the looks and the one that shows.
#[derive(Debug, Default)]
struct Looks {
    dirs: BTreeMap<String, PathBuf>,
    shown: String,
}

/// The folders in `parent`, by name, each with `inner` below it, of which
/// only those with a `values.yaml` are the folder of a look.
fn look_dirs(parent: &Path, inner: &str) -> Vec<(String, PathBuf)> {
    let entries = std::fs::read_dir(parent).into_iter().flatten().flatten();
    entries
        .filter_map(|entry| Some((entry.file_name().into_string().ok()?, entry.path())))
        .map(|(name, dir)| (name, dir.join(inner)))
        .filter(|(_, dir)| dir.join("values.yaml").is_file())
        .collect()
}

impl Looks {
    /// The folders of the package, or of the source tree of `exe`.
    fn found(exe: Option<&Path>) -> BTreeMap<String, PathBuf> {
        let [looks, flavors] = [LOOKS, FLAVORS]
            .map(|[installed, source]| assets::resolve(None, Path::new(installed), exe, source));
        let mut dirs = look_dirs(&flavors, "assets/notify");
        dirs.extend(look_dirs(&looks, ""));
        dirs.into_iter().collect()
    }

    /// The folders of `NAME=DIR` specs, before those `found`.
    fn parse(specs: &[String], found: BTreeMap<String, PathBuf>) -> Result<Self, String> {
        let mut dirs = found;
        for spec in specs {
            let (name, dir) = spec
                .split_once('=')
                .filter(|(name, dir)| !name.is_empty() && !dir.is_empty())
                .ok_or_else(|| format!("--look {spec}: expected NAME=DIR"))?;
            dirs.insert(name.to_owned(), PathBuf::from(dir));
        }
        Ok(Self {
            dirs,
            shown: String::new(),
        })
    }

    /// The look to load for `assistant.look {folder, dark}`: its name and
    /// folder, none when it is the one that shows or no folder is named so.
    fn pick(&self, data: &Value) -> Option<(String, PathBuf)> {
        let folder = data["folder"].as_str()?;
        let dark = format!("{folder}-dark");
        let name = if data["dark"] == true && self.dirs.contains_key(&dark) {
            dark
        } else {
            folder.to_owned()
        };
        let dir = self.dirs.get(&name)?;
        (self.shown != name).then(|| (name, dir.clone()))
    }
}

/// The plugin.
struct Notify {
    rt: Runtime<()>,
    settings: settings::File<Config>,
    theme: Theme,
    values: Values,
    icons: Icons,
    bus: Option<Bus>,
    /// When a server whose bus ended asks for the new one.
    rejoin: Option<Instant>,
    ids: Ids,
    pending: Vec<Request>,
    queue: Queue,
    card: Option<(Note, Card)>,
    /// The factor of the text size in which the card shows.
    zoom: f64,
    /// When the card that fades out is taken away.
    leaving: Option<Instant>,
    /// The output and the box of the open chat of the HUD host, which the
    /// card does not cover.
    chat: Option<(String, [i32; 4])>,
    /// The output and the box of the question card of the HUD host.
    question: Option<(String, [i32; 4])>,
    /// The asset folders of the looks, which the HUD host picks.
    looks: Looks,
    /// The view that prints the notices itself.
    printer: Printer,
    /// The session is locked: nobody sees a notice.
    locked: bool,
    /// The notices that come back after a crash.
    kept: Kept,
}

impl Plugin for Notify {
    type Action = ();

    fn runtime(&mut self) -> &mut Runtime<()> {
        &mut self.rt
    }

    fn event(&mut self, event: Event) -> Result<(), ClientError> {
        if !chora_kit::runtime::hears_pointer(&event, self.rt.accepts_injected()) {
            return Ok(());
        }
        let commands = match event {
            Event::PointerPressed { node, injected, .. }
                if Card::owns(&node) && (!injected || self.rt.accepts_injected()) =>
            {
                self.press(&node)?
            }
            Event::PointerEntered { node, .. } => self.hover(&node, true), // injected: Plugin::event drops an injected pointer event first
            Event::PointerLeft { node } => self.hover(&node, false),
            Event::OutputChanged { .. } | Event::OutputRemoved { .. } => self.redraw()?,
            Event::Emitted {
                event,
                client,
                data,
            } if client == HOST && (event == CHAT || event == QUESTION) => {
                let held = if event == CHAT {
                    &mut self.chat
                } else {
                    &mut self.question
                };
                if std::mem::replace(held, held_box(&data)) == held_box(&data) {
                    Vec::new()
                } else {
                    self.redraw()?
                }
            }
            Event::Emitted {
                event,
                client,
                data,
            } if client == HOST && event == LOOK => {
                let mut commands = self.wear(&data)?;
                commands.extend(self.after(&[])?);
                commands
            }
            Event::SessionLock { locked } => {
                self.locked = locked;
                Vec::new()
            }
            Event::ClientDisconnected { name } => {
                self.printer.gone(&name);
                self.after(&[])?
            }
            event if system::changed(&event) && self.is_resized() => self.redraw()?,
            _ => Vec::new(),
        };
        self.apply(commands)
    }

    fn method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        match method {
            kit_notice::SHOW => {
                let call: Show = runtime::params(params)?;
                let same = || self.queue.saying(&call.summary, &call.body);
                let id = next_id(&self.ids, call.replaces.or_else(same).unwrap_or(0));
                let critical = call.urgency == kit_notice::Urgency::Critical;
                self.pending.push(Request::Notify(Note {
                    id,
                    icon: call.icon,
                    summary: call.summary,
                    body: call.body,
                    actions: vec![DEFAULT.into()],
                    life: if critical {
                        Life::UntilClosed
                    } else {
                        Life::of(call.expire_ms, Life::Own)
                    },
                    urgent: critical,
                }));
                Ok(json!({"id": id}))
            }
            kit_notice::CLOSE => {
                let call: Close = runtime::params(params)?;
                self.pending.push(Request::Close(call.id));
                Ok(Value::Null)
            }
            PRESS => {
                let call: Close = runtime::params(params)?;
                self.pending.push(Request::Press(call.id));
                Ok(Value::Null)
            }
            printer::PRINT => {
                let call: Print = runtime::params(params)?;
                self.printer.set(&call.view, call.on, call.folded);
                Ok(Value::Null)
            }
            clock::METHOD => {
                clock::step(params)?;
                (self.step(clock::now())).map_err(RpcError::rejected)?;
                Ok(Value::Null)
            }
            _ => Err(RpcError::method_not_found(format!(
                "{NAME} has no method {method}"
            ))),
        }
    }

    fn settings(&mut self) -> Option<&mut dyn Store> {
        Some(&mut self.settings)
    }

    fn state(&self) -> Option<Value> {
        let shown = self.card.as_ref().map(|(note, card)| (note, card.rect()));
        let mut state = state_value(shown, &self.queue, &self.theme.texts());
        if self.printed() {
            state["shown"] = self.queue.all().map(printed_value).collect();
            state["waiting"] = json!([]);
        }
        state["chat"] = json!(self.chat.as_ref().map(|(_, rect)| rect));
        Some(state)
    }

    fn settings_changed(&mut self) -> Result<(), RpcError> {
        self.queue.set_times(self.settings.value);
        self.redraw()
            .and_then(|commands| self.apply(commands))
            .map_err(RpcError::rejected)
    }
}

/// The answer of `state.get`: the notification on screen with the node
/// and the box of its card on the output, the ids that the server
/// accepted, that wait and that closed, the runs of text of the card, and
/// nothing busy, since a card shows and goes without an animation.
fn state_value(shown: Option<(&Note, [i32; 4])>, queue: &Queue, texts: &[theme::NodeRun]) -> Value {
    let shown: Vec<Value> = shown
        .map(|(note, rect)| {
            json!({"id": note.id, "summary": note.summary, "body": note.body,
                "node": card::BODY, "rect": rect})
        })
        .into_iter()
        .collect();
    serde_json::json!({
        "shown": shown,
        "accepted": queue.accepted_ids(),
        "waiting": queue.waiting_ids(),
        "closed": queue.closed_ids(),
        "texts": texts,
        "busy": [],
    })
}

/// A notice of `state.get` that a view prints: it has no card.
fn printed_value(note: &Note) -> Value {
    json!({"id": note.id, "summary": note.summary, "body": note.body,
        "node": null, "rect": null})
}

/// Whether the failed start of the client says that another chora-notify
/// serves the session: it owns the client name `notify` of the core,
/// whatever the bus says (it may run without a session bus, so the bus
/// name is free for this one). Ending with an error would make the unit
/// restart it every second.
fn another_serves(err: &ClientError) -> bool {
    matches!(err, ClientError::Rpc(err) if err.code == RpcError::NAME_TAKEN)
}

impl Notify {
    /// Takes the name on the session bus, connects and exports the
    /// methods of the settings; see [`Self::on`]. `None` when another
    /// chora-notify serves this session: it owns the client name
    /// `notify` of the core. The plugin ends without an error
    /// then, so that no unit restarts it.
    fn start(
        theme: Theme,
        values: Values,
        settings: settings::File<Config>,
    ) -> Result<Option<Self>, Box<dyn std::error::Error>> {
        let ids = Ids::default();
        let mut rt = match Runtime::start(NAME, Vec::new(), EVENTS, Self::methods()) {
            Ok(rt) => rt,
            Err(err) if another_serves(&err) => {
                crate::log::log_warn!(
                    "the name {NAME} is taken, another chora-notify serves the session"
                );
                return Ok(None);
            }
            Err(err) => return Err(err.into()),
        };
        let (kept, back) = Self::take_back(&mut rt, &ids)?;
        let bus = Bus::start(ids.clone());
        let ready = json!({"event": READY, "data": {}});
        if let Err(err) = rt.conn.call::<_, Value>("events.emit", ready) {
            crate::log::log_warn!("{READY}: {err}");
        }
        let state = rt.conn.call::<_, Value>("session.state", Value::Null);
        let mut notify = Self::on(rt, bus, ids, (theme, values), settings);
        (notify.kept, notify.pending) = (kept, back);
        notify.locked = state.is_ok_and(|state| state["locked"] == true);
        Ok(Some(notify))
    }

    /// Removes the card of a server that died, and shows its notices without
    /// an end again. They keep their ids, and a new notice gets another one,
    /// so this comes before the first call of the bus.
    fn take_back(rt: &mut Runtime<()>, ids: &Ids) -> Result<(Kept, Vec<Request>), ClientError> {
        let last_run = rt.conn.take_kept()?;
        let mut kept = Kept::default();
        let notes = kept.back(&last_run);
        if let Some(last) = notes.last() {
            ids.fetch_max(last.id, std::sync::atomic::Ordering::Relaxed);
        }
        rt.conn.apply(kept.follow(notes.iter()))?;
        Ok((kept, notes.into_iter().map(Request::Notify).collect()))
    }

    /// The plugin on a connection, with the outcome of taking the bus
    /// name. Without the name, as when another server owns it or there is
    /// no session bus, the plugin serves `notify.show` and `notify.close`
    /// to the plugins all the same: their notices show as cards, while
    /// the clients of the bus reach the other server.
    fn on(
        rt: Runtime<()>,
        bus: Result<Bus, StartError>,
        ids: Ids,
        (theme, values): (Theme, Values),
        settings: settings::File<Config>,
    ) -> Self {
        let bus = match bus {
            Ok(bus) => Some(bus),
            Err(err @ StartError::Taken) => {
                crate::log::log_warn!("{err}, which stays its owner; only the plugins are served");
                None
            }
            Err(err) => {
                crate::log::log_warn!("no session bus ({err}); only the plugins are served");
                None
            }
        };
        Self {
            rt,
            queue: Queue::new(settings.value),
            settings,
            theme,
            values,
            icons: Icons::new(icons::THEMES),
            bus,
            rejoin: None,
            ids,
            pending: Vec::new(),
            card: None,
            zoom: 1.0,
            leaving: None,
            chat: None,
            question: None,
            looks: Looks::default(),
            printer: Printer::default(),
            locked: false,
            kept: Kept::default(),
        }
    }

    /// The methods of the settings, `state.get` and the live API.
    fn methods() -> Vec<chora_scene::ipc::ExportMethod> {
        let mut methods = settings::File::<Config>::methods();
        methods.push(runtime::state_method());
        methods.push(clock::method());
        methods.push(runtime::method(
            kit_notice::SHOW,
            "Shows a notice, or replaces the one named by `replaces`; answers its id.",
            json!({
                "app": {"type": "string"},
                "replaces": {"type": ["integer", "null"]},
                "icon": {"type": "string"},
                "summary": {"type": "string"},
                "body": {"type": "string"},
                "expire_ms": {"type": "integer"},
                "urgency": {"enum": ["normal", "critical"]},
            }),
            &["summary"],
        ));
        methods.push(runtime::method(
            kit_notice::CLOSE,
            "Dismisses the notice with an id.",
            json!({"id": {"type": "integer"}}),
            &["id"],
        ));
        methods.push(runtime::method(
            PRESS,
            "Does what a click on the notice with an id does: its action, then it goes.",
            json!({"id": {"type": "integer"}}),
            &["id"],
        ));
        methods.push(runtime::method(
            printer::PRINT,
            "Says whether `view` prints the notices itself while its look is on the screen; \
             it hears them as `notify.changed`. With `folded` it shows only that some wait, \
             and their time stands.",
            json!({"view": {"type": "string"}, "on": {"type": "boolean"},
                "folded": {"type": "boolean"}}),
            &["view", "on"],
        ));
        methods
    }

    /// Applies a transaction, with the logical sizes of the pictures.
    fn apply(&mut self, commands: Vec<Command>) -> Result<(), ClientError> {
        self.theme.apply(&mut self.rt.conn, commands)
    }

    /// The factor of the text size of the person.
    fn zoom(&self) -> f64 {
        system::load_beside(self.settings.file()).appearance.zoom()
    }

    /// Whether the card shows in another text size than the settings say.
    fn is_resized(&self) -> bool {
        (self.zoom() - self.zoom).abs() > f64::EPSILON
    }

    /// The output that shows the card, in the units of the card, which
    /// shows `zoom` times its own size, and the largest scale of the
    /// outputs: the output `on` of a card drawn again, else the one that
    /// the person works on.
    fn output(
        &mut self,
        on: Option<&str>,
        zoom: f64,
    ) -> Result<Option<(OutputInfo, f64)>, ClientError> {
        let outputs = self.rt.outputs_in_use_first()?;
        let mut outputs: Vec<_> = outputs.iter().map(|o| zoom::within(o, zoom)).collect();
        let scale = outputs.iter().map(|o| o.scale).fold(1.0, f64::max);
        outputs.sort_by_key(|o| Some(o.name.as_str()) != on);
        Ok(outputs.into_iter().next().map(|o| (o, scale)))
    }

    /// When the loop looks at the notifications again: soon, for the
    /// calls of the bus.
    fn due(&self, now: Instant) -> Instant {
        let poll = now + card::POLL;
        let due = self.queue.due().map_or(poll, |due| due.min(poll));
        self.leaving.map_or(due, |at| at.min(due))
    }

    /// Takes the name again when the session bus ended and came back, asked
    /// for with `join` once a second: else each program would lose its
    /// notices until the log out. Another server that was faster keeps it.
    fn follow_bus(&mut self, now: Instant, join: impl FnOnce(Ids) -> Result<Bus, StartError>) {
        let waits = self.rejoin.is_some_and(|at| now < at);
        if waits || !self.bus.as_ref().is_some_and(Bus::is_lost) {
            return;
        }
        match join(self.ids.clone()) {
            Ok(bus) => {
                crate::log::log_warn!("the session bus came back");
                self.bus = Some(bus);
                self.rejoin = None;
            }
            Err(err @ StartError::Taken) => {
                crate::log::log_warn!("{err}, which stays its owner; only the plugins are served");
                self.bus = None;
            }
            Err(StartError::Failed(_)) => self.rejoin = Some(now + Duration::from_secs(1)),
        }
    }

    /// Takes the calls of the clients and closes an expired card.
    fn step(&mut self, now: Instant) -> Result<(), ClientError> {
        let folded = self.printed() && self.printer.folds();
        self.queue.set_unseen(folded, self.locked, now);
        let mut requests = std::mem::take(&mut self.pending);
        if let Some(bus) = &self.bus {
            requests.extend(bus.requests.try_iter());
        }
        let mut signals = Vec::new();
        for request in requests {
            match request {
                Request::Notify(note) => self.queue.push(note, now),
                Request::Close(id) => signals.extend(self.queue.close(id, Reason::Closed, now)),
                Request::Press(id) => signals.extend(self.queue.press(id, now)),
            }
        }
        signals.extend(self.queue.expire(now));
        let kept = self.kept.follow(self.queue.all());
        self.apply(kept)?;
        let mut commands = self.after(&signals)?;
        if self.leaving.is_some_and(|at| at <= now) {
            self.leaving = None;
            commands.push(Card::remove());
        }
        self.apply(commands)
    }

    /// A click on the close button dismisses the card; one on the card
    /// invokes its default action, too.
    fn press(&mut self, node: &str) -> Result<Vec<Command>, ClientError> {
        let now = clock::now();
        let signals = match self.queue.current() {
            Some(shown) if Card::is_close(node) => {
                self.queue.close(shown.id, Reason::Dismissed, now)
            }
            _ => self.queue.click(now),
        };
        self.after(&signals)
    }

    fn hover(&mut self, node: &str, on: bool) -> Vec<Command> {
        match self.card.as_mut() {
            Some((_, card)) if Card::owns(node) => card.hover(&mut self.theme, node, on),
            _ => Vec::new(),
        }
    }

    /// Sends the signals and shows the card of the current notification,
    /// if it changed.
    fn after(&mut self, signals: &[Signal]) -> Result<Vec<Command>, ClientError> {
        if let Some(bus) = &self.bus {
            for signal in signals {
                bus.emit(signal);
            }
        }
        for end in ends(signals) {
            let emit = json!({"event": CLOSED, "data": end});
            self.rt.conn.call::<_, Value>("events.emit", emit)?;
        }
        if let Some(news) = self.printer.news(self.queue.all()) {
            let emit = json!({"event": printer::CHANGED, "data": news});
            self.rt.conn.call::<_, Value>("events.emit", emit)?;
        }
        let printed = self.printed();
        let current = self.queue.current().filter(|_| !printed);
        if self.card.as_ref().map(|(note, _)| note) == current {
            return Ok(Vec::new());
        }
        let current = current.cloned();
        let mut commands = Vec::new();
        if self.leaving.take().is_some() {
            commands.push(Card::remove());
        }
        let had = self.card.take().is_some();
        match current {
            Some(note) => {
                if had {
                    commands.push(Card::remove());
                }
                let shown = self.show(note, None)?;
                commands.extend(if had { shown } else { card::fade_in(shown) });
            }
            None if had => {
                commands.extend(card::leave());
                let wait = Duration::from_secs_f64(card::FADE_MS / 1000.0);
                self.leaving = Some(clock::now() + wait);
            }
            None => {}
        }
        Ok(commands)
    }

    /// Whether a view prints the notices itself now.
    fn printed(&self) -> bool {
        self.printer.prints(&self.looks.shown)
    }

    /// The commands that create the card of a notification, on the output
    /// `on` when it is there.
    fn show(&mut self, note: Note, on: Option<&str>) -> Result<Vec<Command>, ClientError> {
        let zoom = self.zoom();
        self.zoom = zoom;
        let Some((output, scale)) = self.output(on, zoom)? else {
            return Ok(Vec::new());
        };
        self.theme.set_scale(scale);
        let icon = Some(note.icon.as_str())
            .filter(|i| !i.is_empty())
            .and_then(|i| self.icons.for_sender(i));
        let corner = (self.settings.value.position).unwrap_or(self.values.corner);
        let taken: Vec<_> = [&self.chat, &self.question]
            .into_iter()
            .flatten()
            .filter(|(on, _)| *on == output.name)
            .map(|(_, rect)| rect.map(|side| zoom::units(side, zoom)))
            .collect();
        let card = Card::new(
            &mut self.theme,
            &note,
            icon.as_deref(),
            &self.values,
            (&output, corner, &taken),
        );
        let mut commands = card.create(&mut self.theme);
        zoom::enlarge(&mut commands, card::GROUP, zoom);
        self.card = Some((note, card));
        Ok(commands)
    }

    /// Loads the folder of the look that `assistant.look` names and draws
    /// the card again in it; a look without a folder, or one that does not
    /// load, leaves the cards as they are.
    fn wear(&mut self, data: &Value) -> Result<Vec<Command>, ClientError> {
        let Some((name, dir)) = self.looks.pick(data) else {
            return Ok(Vec::new());
        };
        let cache = match theme::cache_dir("chora-notify") {
            Ok(cache) => cache.join(&name),
            Err(err) => {
                crate::log::log_warn!("look {name}: {err}; the cards stay");
                return Ok(Vec::new());
            }
        };
        match load_assets(&dir, &cache) {
            Ok((theme, values)) => {
                self.theme = theme;
                self.values = values;
                self.looks.shown = name;
                self.redraw()
            }
            Err(err) => {
                crate::log::log_warn!("look {name}: {err}; the cards stay");
                Ok(Vec::new())
            }
        }
    }

    /// Draws the card again, after a change of the outputs, of the corner
    /// or of a box of the HUD host. It stays under what was over it.
    fn redraw(&mut self) -> Result<Vec<Command>, ClientError> {
        let Some((note, card)) = self.card.take() else {
            return Ok(Vec::new());
        };
        let mut commands = Vec::new();
        let old = self.rt.conn.query(&format!("id:{}", card::GROUP))?.pop();
        let screen = match old.as_ref().and_then(|node| node.parent.as_deref()) {
            Some(screen) => self.rt.conn.query(&format!("id:{screen}"))?.pop(),
            None => None,
        };
        if old.is_some() {
            commands.push(Card::remove());
        }
        commands.extend(self.show(note, Some(card.output()))?);
        let place = screen.and_then(|s| s.children.iter().position(|id| id == card::GROUP));
        if place.is_some() && self.card.is_some() {
            commands.push(Command::Move {
                id: card::GROUP.into(),
                parent: None,
                index: place,
            });
        }
        Ok(commands)
    }
}

/// The events that the plugin handles.
const EVENTS: &[&str] = &[
    "pointer.pressed",
    "pointer.entered",
    "pointer.left",
    "output.changed",
    "output.removed",
    "client.disconnected",
    "session.lock",
    CHAT,
    QUESTION,
    LOOK,
    system::EVENT,
];

/// The method that does what a click on the card does, by id.
const PRESS: &str = "notify.press";

/// The client name of the HUD host, which draws the chat.
const HOST: &str = "assistant";

/// The event of the plugin once it listens, so that the HUD host says
/// where its open chat is.
const READY: &str = "notify.ready";

/// The event of the HUD host when its chat opens, closes or moves.
const CHAT: &str = "assistant.chat";

/// The event of the HUD host when the card of a question comes, moves or
/// goes.
const QUESTION: &str = "assistant.question";

/// The event of the HUD host when the folder or the theme of its look
/// changes: the cards wear the look of that folder.
const LOOK: &str = "assistant.look";

/// The output and the box that `assistant.chat` or `assistant.question`
/// names with `{open, output, rect}`; `None` when it closed or names no box.
fn held_box(data: &Value) -> Option<(String, [i32; 4])> {
    if data["open"] != true {
        return None;
    }
    let output = data["output"].as_str()?.to_owned();
    let rect: [i32; 4] = serde_json::from_value(data["rect"].clone()).ok()?;
    Some((output, rect))
}

fn main() -> ExitCode {
    let args = Args::parse();
    runtime::run(NAME, || serve(&args))
}

/// One connection to the core, until it closes.
fn serve(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let path = settings::File::<Config>::path(args.config.clone(), "chora-notify")?;
    let settings = settings::File::<Config>::load(path, config::DEFAULT)?;
    let exe = std::env::current_exe().and_then(std::fs::canonicalize).ok();
    let dir = assets::resolve(
        args.assets.clone(),
        Path::new(INSTALLED_ASSETS),
        exe.as_deref(),
        "plugins/chora-notify/assets",
    );
    let (theme, values) = load_assets(&dir, &theme::cache_dir("chora-notify")?)?;
    let Some(mut notify) = Notify::start(theme, values, settings)? else {
        return Ok(());
    };
    notify.looks = Looks::parse(&args.looks, Looks::found(exe.as_deref()))?;
    loop {
        let now = clock::now();
        let wait = notify.due(now).saturating_duration_since(now);
        if let Some(event) = notify
            .rt
            .conn
            .next_event_timeout(wait.max(Duration::from_millis(1)))?
        {
            runtime::dispatch(&mut notify, event)?;
        }
        notify.follow_bus(clock::now(), Bus::start);
        notify.step(clock::now())?;
    }
}

/// The values and the pictures of an asset folder. A missing or broken
/// file stops the start with an error that names it.
fn load_assets(dir: &Path, cache: &Path) -> Result<(Theme, Values), String> {
    let values: Values = assets::values(dir)?;
    let theme = Theme::load(dir, cache, &[], &values.font)?;
    assets::check_pictures(&theme, &card::PICTURES)?;
    Ok((theme, values))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::tests::{KillOnDrop, bus_at, connect, private_bus};
    use std::sync::{Arc, Mutex};

    fn cache(test: &str) -> chora_kit::testing::TempDir {
        chora_kit::testing::TempDir::new(&format!("chora-notify-{test}"))
    }

    #[test]
    fn the_neutral_folder_loads() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let cache = cache("neutral");
        let (_, values) = load_assets(&dir, &cache).expect("the neutral folder loads");
        assert_eq!(values.card.tail, 0, "no tail");
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_folders_of_the_looks_load() {
        let looks = Path::new(env!("CARGO_MANIFEST_DIR")).join("looks");
        for name in [
            "construct",
            "construct-dark",
            "mc",
            "mc-dark",
            "tiling",
            "tiling-dark",
        ] {
            let cache = cache(name);
            let loaded = load_assets(&looks.join(name), &cache);
            assert!(loaded.is_ok(), "{name}: {:?}", loaded.err());
            let _ = std::fs::remove_dir_all(cache);
        }
    }

    #[test]
    fn the_xp_folder_loads() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors/xp/assets/notify");
        let cache = cache("xp");
        let (_, values) = load_assets(&dir, &cache).expect("the XP folder loads");
        assert!(values.card.tail > 0, "the tail of XP's balloon");
        let _ = std::fs::remove_dir_all(cache);
    }

    /// A notify with the outcome of taking the bus name, on a fake core
    /// that answers every request with null and `output.list` with no
    /// outputs.
    fn on_fake_core(tag: &str, bus: Result<Bus, StartError>, ids: Ids) -> Notify {
        let dir = cache(tag);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let core = chora_kit::testing::FakeCore::start();
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let assets = load_assets(&assets, &dir.join("cache")).expect("the assets load");
        let settings =
            settings::File::<Config>::load(dir.join("chora-notify.yaml"), config::DEFAULT).unwrap();
        let mut rt = core.runtime(NAME);
        rt.pin_accepts_injected(false);
        Notify::on(rt, bus, ids, assets, settings)
    }

    /// The ids and the titles of the notices of a server, by id.
    fn said(notify: &Notify) -> Vec<String> {
        let notes = notify.queue.all();
        let mut said: Vec<_> = notes.map(|n| format!("{} {}", n.id, n.summary)).collect();
        said.sort();
        said
    }

    /// A server that dies while a notice shows leaves its card behind. The
    /// next one takes it away and shows the notices without an end again,
    /// with their ids; the others had their time.
    #[test]
    fn a_new_server_shows_the_notices_of_the_one_that_died() {
        let dir = cache("died");
        std::fs::create_dir_all(&dir).unwrap();
        let core = chora_kit::testing::FakeCore::start();
        core.model().lock().unwrap().selects = true;
        core.outputs_by(|| {
            json!([{"name": "laptop", "position": [0, 0], "size": [1920, 1080], "scale": 1.0,
                "camera": {}, "work_area": [0, 0, 1920, 1080], "in_use": true}])
        });
        let start = || {
            let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
            let assets = load_assets(&assets, &dir.join("cache")).expect("the assets load");
            let file = dir.join("chora-notify.yaml");
            let settings = settings::File::<Config>::load(file, config::DEFAULT).unwrap();
            let (mut rt, ids) = (core.runtime(NAME), Ids::default());
            let (kept, back) = Notify::take_back(&mut rt, &ids).unwrap();
            let mut notify = Notify::on(rt, Err(StartError::Taken), ids, assets, settings);
            (notify.kept, notify.pending) = (kept, back);
            notify.step(clock::now()).unwrap();
            notify
        };
        let show = |notify: &mut Notify, summary: &str, expire_ms: i32| {
            let call = json!({"summary": summary, "expire_ms": expire_ms});
            let id = notify.method(kit_notice::SHOW, call).expect("an id")["id"].clone();
            notify.step(clock::now()).unwrap();
            id
        };
        let mut first = start();
        show(&mut first, "The disk is full", 0);
        show(&mut first, "Battery low", 0);
        show(&mut first, "Saved", 4000);
        assert_eq!(
            said(&first),
            ["1 The disk is full", "2 Battery low", "3 Saved"]
        );
        drop(first);
        assert!(
            chora_kit::testing::has(&core.model(), card::GROUP),
            "the card stays"
        );
        for _ in 0..3 {
            let mut next = start();
            assert_eq!(said(&next), ["1 The disk is full", "2 Battery low"]);
            assert_eq!(show(&mut next, "Another", 4000), json!(3), "a free id");
            let card = next.card.as_ref().expect("a card");
            assert!(
                chora_kit::testing::has(&core.model(), card::GROUP),
                "{:?}",
                card.0
            );
        }
        assert!(
            said(&start()).is_empty(),
            "a notice does not end the server for ever"
        );
    }

    /// A server that dies before it shows its first card, for example since
    /// a notice makes it fail there, leaves the notices to the next one.
    #[test]
    fn a_server_that_dies_at_its_start_loses_no_notice() {
        let core = chora_kit::testing::FakeCore::start();
        core.model().lock().unwrap().selects = true;
        let note = Note {
            id: 7,
            icon: String::new(),
            summary: "The disk is full".into(),
            body: String::new(),
            actions: Vec::new(),
            life: crate::bus::Life::UntilClosed,
            urgent: true,
        };
        let mut first = core.runtime::<()>(NAME);
        let told = Kept::default().follow([&note].into_iter());
        first.conn.apply(told).unwrap();
        drop(first);
        let back = || {
            let mut rt = core.runtime(NAME);
            Notify::take_back(&mut rt, &Ids::default()).unwrap().1.len()
        };
        assert_eq!([back(), back(), back(), back()], [1, 1, 1, 0]);
    }

    /// A notify on a private session bus whose name it owns.
    fn on_private_bus(tag: &str) -> Option<(Notify, KillOnDrop)> {
        let (address, daemon) = private_bus()?;
        let ids = Ids::default();
        let bus = Bus::on(connect(&address), ids.clone());
        assert!(bus.is_ok(), "the name is free");
        let notify = on_fake_core(tag, bus, ids);
        Some((notify, daemon))
    }

    /// The session bus ends and comes back at the same address: a program
    /// reaches the server again, and the count of the ids goes on.
    #[test]
    fn a_bus_that_comes_back_gets_its_server_back() {
        let dir = cache("bus-back");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let at = format!("unix:path={}", dir.join("bus").display());
        let Some((_, daemon)) = bus_at(&at) else {
            return;
        };
        let ids = Ids::default();
        let bus = Bus::on(connect(&at), ids.clone());
        let mut notify = on_fake_core("bus-back-notify", bus, ids);
        let joins = |ids| Bus::on(connect(&at), ids);
        notify.follow_bus(clock::now(), |_| panic!("the bus is there"));
        drop(daemon);
        let end = Instant::now() + Duration::from_secs(10);
        while !notify.bus.as_ref().unwrap().is_lost() {
            assert!(Instant::now() < end, "the end of the bus is not seen");
            std::thread::sleep(Duration::from_millis(10));
        }
        let now = clock::now();
        notify.follow_bus(now, |_| Err(StartError::Failed("no bus".into())));
        notify.follow_bus(now, |_| panic!("asked twice within a second"));
        std::fs::remove_file(dir.join("bus")).unwrap();
        let (_, _daemon) = bus_at(&at).unwrap();
        notify.follow_bus(now + Duration::from_secs(1), joins);
        assert!(!notify.bus.as_ref().unwrap().is_lost());
        let other = Bus::on(connect(&at), Ids::default());
        assert_eq!(other.err(), Some(StartError::Taken), "the name is taken");
    }

    /// Another server owns the name on the bus, as mako when its
    /// activation file wins: notify keeps serving `notify.show` and
    /// `notify.close` to the plugins, without the bus.
    #[test]
    fn a_taken_name_leaves_the_live_api_served() {
        let Some((address, _daemon)) = private_bus() else {
            return;
        };
        let owner = Bus::on(connect(&address), Ids::default()).expect("the name is free");
        let ids = Ids::default();
        let taken = Bus::on(connect(&address), ids.clone());
        assert!(matches!(taken, Err(StartError::Taken)), "the name is taken");
        let mut notify = on_fake_core("taken", taken, ids);
        assert!(notify.bus.is_none(), "no bus");
        let shown = (notify.method(kit_notice::SHOW, json!({"summary": "Saved"})))
            .expect("notify.show answers");
        notify.step(Instant::now()).unwrap();
        let summary = notify.queue.current().map(|n| n.summary.clone());
        assert_eq!(summary.as_deref(), Some("Saved"));
        (notify.method(kit_notice::CLOSE, json!({"id": shown["id"]})))
            .expect("notify.close answers");
        notify.step(Instant::now()).unwrap();
        assert_eq!(notify.queue.current(), None);
        drop(owner);
    }

    #[test]
    fn the_end_of_a_notice_tells_whether_it_was_pressed() {
        let ends = |signals: &[Signal]| ends(signals).collect::<Vec<_>>();
        let pressed = [
            Signal::Action(4, "default".into()),
            Signal::Closed(4, Reason::Dismissed),
        ];
        assert_eq!(ends(&pressed), [json!({"id": 4, "pressed": true})]);
        let expired = [Signal::Closed(5, Reason::Expired)];
        assert_eq!(ends(&expired), [json!({"id": 5, "pressed": false})]);
    }

    /// A caller of the live API hears a click, so that its notice can open
    /// what it names.
    #[test]
    fn a_click_on_a_notice_of_the_live_api_is_an_action() {
        let mut notify = on_fake_core("pressed", Err(StartError::Taken), Ids::default());
        let shown = (notify.method(kit_notice::SHOW, json!({"summary": "Saved"}))).expect("an id");
        notify.step(Instant::now()).unwrap();
        let signals = notify.queue.click(Instant::now());
        let end = json!({"id": shown["id"], "pressed": true});
        assert_eq!(ends(&signals).collect::<Vec<_>>(), [end]);
    }

    /// The plugin without a bus on a fake core with some outputs.
    fn on_outputs(tag: &str, outputs: impl Fn() -> Value + Send + Sync + 'static) -> Notify {
        let core = chora_kit::testing::FakeCore::start();
        core.outputs_by(outputs);
        on_core(&core, tag)
    }

    fn on_core(core: &chora_kit::testing::FakeCore, tag: &str) -> Notify {
        let dir = cache(tag);
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
        let assets = load_assets(&assets, &dir.join("cache")).expect("the assets load");
        let settings =
            settings::File::<Config>::load(dir.join("chora-notify.yaml"), config::DEFAULT).unwrap();
        let (rt, taken) = (core.runtime(NAME), Err(StartError::Taken));
        Notify::on(rt, taken, Ids::default(), assets, settings)
    }

    /// A notice shows on the screen that the person works on when it comes,
    /// and stays there while they go on to another one.
    #[test]
    fn a_notice_shows_on_the_screen_in_use_and_stays_there() {
        let used = Arc::new(Mutex::new("monitor"));
        let told = Arc::clone(&used);
        let mut notify = on_outputs("in-use", move || {
            let output = |name: &str, x: i32| {
                json!({"name": name, "position": [x, 0], "size": [1920, 1080], "scale": 1.0,
                    "camera": {}, "work_area": [x, 0, 1920, 1080],
                    "in_use": *told.lock().unwrap() == name})
            };
            json!([output("laptop", 0), output("monitor", 1920)])
        });
        let on = |notify: &Notify| notify.card.as_ref().map(|(_, c)| c.output().to_owned());
        (notify.method(kit_notice::SHOW, json!({"summary": "Saved"}))).expect("an id");
        notify.step(Instant::now()).unwrap();
        assert_eq!(on(&notify).as_deref(), Some("monitor"));
        *used.lock().unwrap() = "laptop";
        notify.redraw().unwrap();
        assert_eq!(on(&notify).as_deref(), Some("monitor"), "it stays");
    }

    /// The notice shows in the text size of the person, in its corner and
    /// clear of the chat, whose box is told in the pixels of the output; a
    /// new size takes the open notice too.
    #[test]
    fn a_notice_shows_in_the_text_size_of_the_person() {
        let mut notify = on_outputs("text-size", || {
            json!([{"name": "X", "position": [0, 0], "size": [1366, 768], "scale": 1.0,
                "camera": {}, "work_area": [0, 0, 1366, 768]}])
        });
        (notify.method(kit_notice::SHOW, json!({"summary": "Saved"}))).expect("an id");
        notify.step(Instant::now()).unwrap();
        let ends = |notify: &Notify, zoom: f64| {
            let [x, y, w, h] = notify.card.as_ref().unwrap().1.rect().map(f64::from);
            [(x + w) * zoom, (y + h) * zoom]
        };
        let [right, _] = ends(&notify, 1.0);
        let file = notify.settings.file().to_owned();
        system::set_beside(&file, "appearance.text_size", json!(150)).unwrap();
        let event = system::changed_event("appearance.text_size", &json!(150));
        let told = Event::Emitted {
            event: system::EVENT.into(),
            client: "choractl".into(),
            data: event["data"].clone(),
        };
        notify.event(told).unwrap();
        let [grown, _] = ends(&notify, 1.5);
        assert!((1.0..60.0).contains(&(right - grown)), "{right} {grown}");
        assert_eq!(notify.theme.scale(), 1.5, "its picture is sharp");
    }

    /// A notice that another text size drew again lay over the settings that
    /// the person had opened after it: it keeps its place among the others.
    #[test]
    fn a_notice_drawn_again_stays_under_what_was_over_it() {
        let core = chora_kit::testing::FakeCore::start().selecting();
        core.outputs_by(|| json!([chora_kit::testing::output("X")]));
        let mut notify = on_core(&core, "order");
        (notify.method(kit_notice::SHOW, json!({"summary": "Saved"}))).expect("an id");
        notify.step(Instant::now()).unwrap();
        let mut look = core.connect("tiling");
        let settings = Command::Create {
            id: "settings".into(),
            kind: chora_scene::NodeKind::Group,
            parent: "screen:X".into(),
            props: chora_scene::PropsUpdate::default(),
        };
        look.apply(vec![settings]).unwrap();
        let commands = notify.redraw().unwrap();
        notify.apply(commands).unwrap();
        let model = core.model();
        let model = model.lock().unwrap();
        let shown = &model.scene.node("screen:X").unwrap().children;
        assert_eq!(shown[..], [card::GROUP, "settings"]);
    }

    /// The film of 12-24, 22.3 s: a take lasts longer than its film, and the card of the saved
    /// screencast went on the clock of the wall, in one frame of the film, before its fade was over.
    /// A recording steps the clock of the cards, as that of the looks.
    #[test]
    fn a_recording_steps_the_clock_of_a_card() {
        let mut notify = on_fake_core("clock", Err(StartError::Taken), Ids::default());
        let step = |notify: &mut Notify, ms: f64| {
            (notify.method("clock.step", json!({ "ms": ms }))).expect("a step");
            notify.queue.current().is_some()
        };
        step(&mut notify, 0.0);
        let note = json!({"summary": "Saved"});
        let shows = notify
            .settings
            .value
            .timeout(Life::Standard)
            .unwrap()
            .as_secs_f64()
            * 1000.0;
        notify.method(kit_notice::SHOW, note).unwrap();
        assert!(step(&mut notify, 33.0), "it shows");
        assert!(step(&mut notify, shows), "the time of the film counts");
        assert!(!step(&mut notify, shows + 100.0), "it goes in its time");
        notify.leaving = Some(chora_kit::clock::now() + Duration::from_millis(400));
        step(&mut notify, shows + 200.0);
        assert!(notify.leaving.is_some(), "the fade runs");
        step(&mut notify, shows + 1000.0);
        assert!(notify.leaving.is_none(), "and is gone after it");
        chora_kit::clock::set(None);
    }

    /// A second chora-notify finds the client name `notify` of the core
    /// taken, whatever the bus says: with no session bus (the first one
    /// serves the plugins only) it must end without an error, or its
    /// unit restarts it every second.
    #[test]
    fn a_second_notify_ends_quietly_on_the_core_name_alone() {
        let taken = || {
            ClientError::Rpc(RpcError {
                code: RpcError::NAME_TAKEN,
                message: "name taken".into(),
                data: None,
            })
        };
        assert!(another_serves(&taken()), "ends without error");
        let other = ClientError::NoSocket;
        assert!(!another_serves(&other), "other error");
    }

    #[test]
    fn an_injected_press_on_the_card_closes_nothing() {
        let Some((mut notify, _daemon)) = on_private_bus("injected-card") else {
            return;
        };
        let note = Note {
            id: 7,
            icon: String::new(),
            summary: "title".into(),
            body: "text".into(),
            actions: Vec::new(),
            life: Life::UntilClosed,
            urgent: false,
        };
        notify.queue.push(note.clone(), Instant::now());
        let press = |injected| {
            serde_json::from_value::<Event>(serde_json::json!({
                "event": "pointer.pressed", "node": "notify-card-close", "button": 272,
                "position": [0.0, 0.0], "injected": injected}))
            .unwrap()
        };
        notify.event(press(true)).unwrap();
        assert_eq!(notify.queue.current(), Some(&note), "an injected press");
        notify.rt.pin_accepts_injected(true);
        notify.event(press(true)).unwrap();
        assert_eq!(notify.queue.current(), None, "an injected press in a test");
        notify.queue.push(note.clone(), Instant::now());
        notify.rt.pin_accepts_injected(false);
        notify.event(press(false)).unwrap();
        assert_eq!(notify.queue.current(), None, "the press of the person");
    }

    /// A plugin shows a notice through the live API: the id comes at
    /// once, the notice shows after the next step, a second call with the
    /// same words or with the id replaces it, a critical one waits for a click, and a close
    /// removes it. `state.get` lists what shows.
    #[test]
    fn the_methods_of_the_live_api_show_replace_and_close() {
        let Some((mut notify, _daemon)) = on_private_bus("methods") else {
            return;
        };
        let call = |notify: &mut Notify, method: &str, params: Value| {
            notify.method(method, params).expect("the call answers")
        };
        let summary = |notify: &Notify| notify.queue.current().map(|n| n.summary.clone());
        let first = call(
            &mut notify,
            kit_notice::SHOW,
            json!({"app": "probe", "summary": "One", "body": "text"}),
        );
        assert_eq!(first, json!({"id": 1}));
        notify.step(Instant::now()).unwrap();
        assert_eq!(summary(&notify).as_deref(), Some("One"));
        let same = json!({"app": "probe", "summary": "One", "body": "text"});
        let same = call(&mut notify, kit_notice::SHOW, same);
        assert_eq!(same, json!({"id": 1}), "the same words do not queue");
        notify.step(Instant::now()).unwrap();
        assert_eq!(notify.queue.waiting_ids(), [0_u32; 0]);
        let again = call(
            &mut notify,
            kit_notice::SHOW,
            json!({"summary": "Two", "replaces": 1, "urgency": "critical"}),
        );
        assert_eq!(again, json!({"id": 1}));
        notify.step(Instant::now()).unwrap();
        assert_eq!(summary(&notify).as_deref(), Some("Two"));
        assert_eq!(
            notify.queue.current().map(|n| (n.life, n.urgent)),
            Some((Life::UntilClosed, true))
        );
        call(&mut notify, kit_notice::CLOSE, json!({"id": 1}));
        notify.step(Instant::now()).unwrap();
        assert_eq!(summary(&notify), None);
        let err = notify
            .method(kit_notice::SHOW, json!({"body": "no title"}))
            .unwrap_err();
        assert_eq!(err.code, RpcError::INVALID_PARAMS);
    }

    fn note(id: u32, summary: &str) -> Note {
        Note {
            id,
            icon: String::new(),
            summary: summary.into(),
            body: "text".into(),
            actions: Vec::new(),
            life: Life::UntilClosed,
            urgent: false,
        }
    }

    /// mc prints the notices in its margin: no card, every notice in the
    /// state, and a press by id runs on the one that waits. When mc goes,
    /// the card is back.
    #[test]
    fn a_view_that_prints_the_notices_gets_no_card() {
        let Some((mut notify, _daemon)) = on_private_bus("printed") else {
            return;
        };
        let now = Instant::now();
        notify.looks.shown = "mc-dark".into();
        let on = json!({"view": "mc", "on": true});
        notify.method(printer::PRINT, on).unwrap();
        notify.queue.push(note(7, "Battery low"), now);
        notify.queue.push(note(8, "Update"), now);
        notify.step(now).unwrap();
        let ids = |notify: &Notify| -> Vec<u64> {
            let state = notify.state().unwrap();
            let shown = state["shown"].as_array().unwrap();
            shown.iter().filter_map(|n| n["id"].as_u64()).collect()
        };
        assert_eq!(ids(&notify), [7, 8]);
        assert!(notify.card.is_none(), "no card");
        notify.method(PRESS, json!({"id": 8})).unwrap();
        notify.step(now).unwrap();
        assert_eq!(ids(&notify), [7]);
        let gone = Event::ClientDisconnected { name: "mc".into() };
        notify.event(gone).unwrap();
        assert!(!notify.printed(), "the card is back");
    }

    /// mc folds its notices into `1 notice  Show` while the chat is open.
    /// Their time ran on, and a person who pressed Show saw nothing: it
    /// starts when the notice comes into sight.
    #[test]
    fn the_time_of_a_folded_notice_starts_when_it_shows() {
        let mut notify = on_fake_core("folded", Err(StartError::Taken), Ids::default());
        notify.looks.shown = "mc".into();
        let print = |notify: &mut Notify, folded: bool| {
            let say = json!({"view": "mc", "on": true, "folded": folded});
            notify.method(printer::PRINT, say).unwrap();
        };
        let start = Instant::now();
        let after = |s: u64| start + Duration::from_secs(s);
        print(&mut notify, true);
        notify.step(start).unwrap();
        let backup = Note {
            life: Life::Standard,
            ..note(7, "Backup is done")
        };
        notify.queue.push(backup, start);
        notify.step(after(60)).unwrap();
        assert!(notify.queue.current().is_some(), "folded for a minute");
        print(&mut notify, false);
        notify.step(after(61)).unwrap();
        notify.step(after(70)).unwrap();
        assert!(notify.queue.current().is_some(), "in sight for 9 s of 10");
        notify.step(after(72)).unwrap();
        assert!(notify.queue.current().is_none(), "its time is over");
    }

    /// A notice came and went behind the lock, and the person never knew.
    /// Its time starts at the unlock, a critical one first; the answers of
    /// the keys run out there, so that they do not pile up.
    #[test]
    fn a_notice_behind_the_lock_waits_for_the_person() {
        let mut notify = on_fake_core("locked", Err(StartError::Taken), Ids::default());
        let start = Instant::now();
        let after = |s: u64| start + Duration::from_secs(s);
        let lock = |notify: &mut Notify, locked: bool| {
            notify.event(Event::SessionLock { locked }).unwrap();
        };
        let kind = |id: u32, summary: &str, life| Note {
            life,
            ..note(id, summary)
        };
        lock(&mut notify, true);
        notify.step(start).unwrap();
        notify.queue.push(kind(1, "Mail", Life::Standard), start);
        for (id, key) in [(2, "Volume"), (3, "Screenshot")] {
            notify.queue.push(kind(id, key, Life::Own(2000)), start);
        }
        let disk = Note {
            urgent: true,
            ..note(4, "Disk full")
        };
        notify.queue.push(disk, start);
        for s in 1..60 {
            notify.step(after(s)).unwrap();
        }
        assert_eq!(said(&notify), ["1 Mail", "4 Disk full"]);
        lock(&mut notify, false);
        let shows = |notify: &Notify| notify.queue.current().map(|note| note.id);
        notify.step(after(60)).unwrap();
        assert_eq!(shows(&notify), Some(4), "the critical one first");
        notify.step(after(71)).unwrap();
        assert_eq!(shows(&notify), Some(1), "then the other, in full");
        notify.step(after(80)).unwrap();
        assert_eq!(shows(&notify), Some(1));
    }

    /// `state.get` lists the notification on screen with the node of its
    /// card, the ids that were accepted, that wait and that closed, the
    /// runs of text of the card, and nothing busy.
    #[test]
    fn the_state_shows_the_card_on_screen() {
        let new = || Queue::new(chora_kit::settings::parse(config::DEFAULT).unwrap());
        let mut queue = new();
        let now = Instant::now();
        queue.push(note(7, "Battery low"), now);
        queue.push(note(8, "Update"), now);
        queue.push(note(9, "Mail"), now);
        queue.close(9, Reason::Closed, now);
        let shown = state_value(queue.current().map(|n| (n, [8, 9, 300, 80])), &queue, &[]);
        assert_eq!(
            shown,
            serde_json::json!({
                "shown": [{"id": 7, "summary": "Battery low", "body": "text", "node": card::BODY,
                    "rect": [8, 9, 300, 80]}],
                "accepted": [7, 8, 9], "waiting": [8], "closed": [9],
                "texts": [], "busy": []})
        );
        let empty = state_value(None, &new(), &[]);
        assert_eq!(empty["shown"], serde_json::json!([]));
        assert_eq!(empty["accepted"], serde_json::json!([]));
    }

    #[test]
    fn the_look_of_the_host_picks_the_folder_of_its_cards() {
        let specs = ["xp=/a/xp", "mc=/a/mc", "mc-dark=/a/mc-dark"].map(String::from);
        let mut looks = Looks::parse(&specs, BTreeMap::new()).unwrap();
        let light = json!({"folder": "mc", "dark": false});
        let dark = json!({"folder": "mc", "dark": true});
        assert_eq!(looks.pick(&light), Some(("mc".into(), "/a/mc".into())));
        assert_eq!(
            looks.pick(&dark),
            Some(("mc-dark".into(), "/a/mc-dark".into()))
        );
        let xp_dark = json!({"folder": "xp", "dark": true});
        assert_eq!(looks.pick(&xp_dark), Some(("xp".into(), "/a/xp".into())));
        assert_eq!(looks.pick(&json!({"folder": "tiling"})), None, "no folder");
        looks.shown = "mc".into();
        assert_eq!(looks.pick(&light), None, "already shown");
        assert!(Looks::parse(&["mc".into()], BTreeMap::new()).is_err());
    }

    /// The installed units name no `--look`, so every view but xp showed
    /// the neutral card.
    #[test]
    fn the_folders_of_every_look_are_found_without_a_flag() {
        let flavors = cache("flavors");
        let xp = flavors.join("xp/assets/notify");
        std::fs::create_dir_all(&xp).unwrap();
        std::fs::write(xp.join("values.yaml"), "").unwrap();
        std::fs::create_dir_all(flavors.join("shared")).unwrap();
        let mut found = look_dirs(&flavors, "assets/notify");
        let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("looks");
        found.extend(look_dirs(&own, ""));
        let dirs: BTreeMap<_, _> = found.into_iter().collect();
        let names: Vec<_> = dirs.keys().map(String::as_str).collect();
        assert_eq!(
            names,
            [
                "construct",
                "construct-dark",
                "mc",
                "mc-dark",
                "tiling",
                "tiling-dark",
                "xp"
            ]
        );
        let given = ["mc=/a/mc".to_owned()];
        let looks = Looks::parse(&given, dirs).unwrap();
        assert_eq!(looks.dirs["mc"], Path::new("/a/mc"), "a flag goes before");
        assert!(looks.dirs.contains_key("tiling"));
    }

    /// `assistant.chat` of the HUD host names the box of its open chat;
    /// a closed chat or one without a box leaves the card where it is.
    #[test]
    fn the_chat_of_the_host_names_its_box() {
        let open = json!({"open": true, "name": "coder", "output": "HEADLESS-1",
            "rect": [856, 24, 400, 752]});
        assert_eq!(
            held_box(&open),
            Some(("HEADLESS-1".to_owned(), [856, 24, 400, 752]))
        );
        let closed = json!({"open": false, "name": null, "output": "HEADLESS-1", "rect": null});
        assert_eq!(held_box(&closed), None);
        assert_eq!(
            held_box(&json!({"open": true, "output": "HEADLESS-1"})),
            None
        );
    }

    #[test]
    fn notify_answers_state_get() {
        let Some((notify, _daemon)) = on_private_bus("state") else {
            return;
        };
        let state = notify.state().expect("notify has a state");
        assert_eq!(state["shown"], serde_json::json!([]));
    }

    #[test]
    fn a_missing_picture_names_its_file() {
        let dir = chora_kit::testing::TempDir::new("chora-notify-empty");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("values.yaml"), "{}\n").unwrap();
        let err = load_assets(&dir, &cache("empty")).err().expect("an error");
        assert!(err.contains("close.svg"), "{err}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
