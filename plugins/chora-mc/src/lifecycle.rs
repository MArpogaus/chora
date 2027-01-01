use std::{
    collections::BTreeMap,
    time::{Duration, Instant},
};

use chora_kit::{actions::System, give::MOVE, runtime::needs_claim};

use super::{
    Action, CLOCK, ClientError, Command, EVENTS, ExportMethod, HUD, Mc, NAME, PARKED, PropsUpdate,
    Query, Shaders, TICK, Target, VOLUME, VOLUME_AGAIN, Value, WAIT, launch, panel_id, scene_id,
    volume_wait,
};
use crate::{Look, windows::Named};

/// How long after its duration a fade keeps mc busy when the core does not
/// tell its end.
const FADE_GRACE: Duration = Duration::from_secs(2);

/// Whether an update changes nothing but the meta.
fn is_note(props: &PropsUpdate) -> bool {
    let notes = PropsUpdate {
        meta: props.meta.clone(),
        ..PropsUpdate::default()
    };
    *props == notes
}

/// Whether `node` is `id` or below it. Inside the scenes (`mc-s-<name>`)
/// the children have known shapes: the group of the panels, the page, the
/// wheel, a chapter, a panel, the rule of a panel; a string prefix would
/// also take a scene whose name starts the same (`foot` and `foot-server`).
/// Above them (the root, the region sets) every id below the prefix is a
/// descendant.
fn is_part_of(node: &str, id: &str) -> bool {
    let Some(rest) = node.strip_prefix(id).and_then(|r| r.strip_prefix('-')) else {
        return node == id;
    };
    if !id.starts_with("mc-s-") {
        return true;
    }
    matches!(rest, "panels" | "page" | "wheel" | "rule" | "more")
        || rest.starts_with("panels-")
        || rest.starts_with("chapter-")
}

/// The start of the tokens under which a restart notes the scene of a
/// window that it held; no activation token of the core starts so.
const KEPT: &str = "kept:";

/// The start of the tokens under which a restart notes a scene whose app
/// still runs; [`Mc::look_at_launched`] drops one when its app ends.
pub(crate) const RUNNING: &str = "running:";

/// The meta keys of a scene group for [`Mc::app_meta`].
const APP_PID: &str = "app.pid";
const APP_WINDOW: &str = "app.window";
const APP_START: &str = "app.start";
/// The parent of the window, when that is a dialog.
const DIALOG_PARENT: &str = "dialog.parent";

/// The start time of process `pid`, in clock ticks after boot (field 22
/// of `/proc/<pid>/stat`): with the pid it names one process, as a pid
/// alone can name another one after the first ended.
fn started_at(pid: u32) -> Option<String> {
    let path = format!("/proc/{pid}/stat");
    let stat = chora_kit::read_text(std::path::Path::new(&path), 4096).ok()?;
    let rest = &stat[stat.rfind(')')? + 1..];
    rest.split_whitespace().nth(19).map(str::to_owned)
}

/// The token under which a restart notes the scene of the kept `surface`.
fn kept_token(surface: &str) -> String {
    format!("{KEPT}{surface}")
}

/// After how many volume ticks the pill and the card are read again.
const ROOMS_EVERY: u32 = 2;

impl Mc {
    /// The end of an empty animation of a hidden node that times
    /// something.
    pub(crate) fn timer(&mut self, node: &str) -> Result<(), ClientError> {
        self.fading.remove(node);
        self.tints.remove(node);
        match node {
            TICK => self.type_next(),
            WAIT => self.look_at_launched(),
            CLOCK => {
                let tick = self.tick_clocks();
                self.apply(tick)?;
                self.render()
            }
            VOLUME => self.volume_tick(),
            PARKED => {
                let late: Vec<String> = self.fitting.keys().cloned().collect();
                late.iter().try_for_each(|surface| self.fit(surface))
            }
            _ => self.written(node),
        }
    }

    /// Takes the reading of the volume that the worker has, shows it when
    /// it changed, and asks for a new one now and then.
    pub(crate) fn volume_tick(&mut self) -> Result<(), ClientError> {
        self.volume_ticks += 1;
        if self.volume_ticks % VOLUME_AGAIN == 1 {
            self.volume.refresh();
        }
        self.apply(vec![volume_wait()])?;
        self.watch_claims()?;
        if self.volume_ticks.is_multiple_of(ROOMS_EVERY) {
            self.learn_rooms()?;
        }
        self.read_mixer()
    }

    /// Changes the volume, and the doors and the control say the new level
    /// at once; `indicate` shows it as a notice.
    pub(crate) fn change_volume(&mut self, change: chora_kit::volume::Change, indicate: bool) {
        self.volume.change(change, indicate);
        if let Err(err) = self.read_mixer() {
            crate::log::log_warn!("the volume: {err}");
        }
    }

    /// Shows the reading that the mixer has, when it says something new.
    fn read_mixer(&mut self) -> Result<(), ClientError> {
        let reading = self.volume.take();
        if reading.is_some_and(|r| Some(r) != self.volume_reading) {
            self.volume_reading = reading;
            self.render()?;
        }
        if reading.is_some() {
            self.level_refresh()?;
        }
        Ok(())
    }

    /// The watchdog of the core removed the effects of the plugin. An
    /// update that was on its way then may have put a blur or a write
    /// effect back, so the effects of the panels go once more.
    pub(crate) fn effects_dropped(&mut self) -> Result<(), ClientError> {
        if self.shaders == Shaders::On {
            crate::log::log_warn!(
                "frames were slow, the core dropped the effects; the panels \
                 stay plain until the settings change"
            );
        }
        self.shaders = Shaders::Dropped;
        let mut commands = Vec::new();
        for (name, scene) in &self.scenes {
            for panel in &scene.panels {
                let id = panel_id(name, &panel.id);
                let shaded = panel.blur.is_some() || self.writing.contains_key(&id);
                if shaded && self.place(name, panel).is_some() {
                    commands.push(Command::Update {
                        id,
                        props: PropsUpdate {
                            effects: Some(Vec::new()),
                            ..PropsUpdate::default()
                        },
                    });
                }
            }
        }
        self.writing.clear();
        self.apply(commands)
    }

    /// The write animation of a panel ended, and with it those of the
    /// same transaction: their effects go in one transaction, so that a
    /// page that rests costs no shader pass per panel.
    pub(crate) fn written(&mut self, node: &str) -> Result<(), ClientError> {
        let Some(batch) = self.writing.get(node).copied() else {
            return Ok(());
        };
        let mut commands = Vec::new();
        for (name, scene) in &self.scenes {
            for panel in &scene.panels {
                let id = panel_id(name, &panel.id);
                if self.writing.get(&id) == Some(&batch) {
                    commands.push(Command::Update {
                        id,
                        props: PropsUpdate {
                            effects: Some(self.blur_effect(panel).into_iter().collect()),
                            ..PropsUpdate::default()
                        },
                    });
                }
            }
        }
        self.writing.retain(|_, b| *b != batch);
        self.apply(commands)
    }

    /// Shows all that is still being written at once: a change of a panel
    /// ends its animation where it stands, and the core tells no end.
    pub(crate) fn end_writes(&mut self) -> Result<(), ClientError> {
        while let Some(node) = self.writing.keys().next().cloned() {
            self.written(&node)?;
        }
        Ok(())
    }

    /// Any change of a node ends its fade where it is: one that names no
    /// color takes along the color that the node fades to. A change of
    /// nothing but the meta lets the fade go on.
    pub(crate) fn keep_colors(&mut self, commands: &mut [Command]) {
        for command in commands {
            match command {
                Command::Animate { id, props, .. } => {
                    props.color = props.color.or_else(|| self.tints.get(id).copied());
                    let tint = props.color.map(|color| (id.clone(), color));
                    self.tints.extend(tint);
                }
                Command::Update { id, props } if !is_note(props) => {
                    let end = self.tints.remove(id);
                    props.color = props.color.or(end);
                }
                Command::Create { id, .. } => drop(self.tints.remove(id)),
                Command::Remove { id, .. } => self.tints.retain(|node, _| !is_part_of(node, id)),
                _ => {}
            }
        }
    }

    /// Remembers the panels that the commands start to write and the
    /// nodes that they fade, and forgets those that they remove: a
    /// removed node ends no animation, so its panel would stay busy for
    /// ever (mc-49).
    pub(crate) fn note_writes(&mut self, commands: &[Command]) {
        let batch = self.writing.values().max().map_or(0, |b| b + 1);
        for command in commands {
            match command {
                Command::Animate { id, props, .. } if props.effects.is_some() => {
                    self.writing.insert(id.clone(), batch);
                }
                Command::Animate {
                    id,
                    props,
                    duration,
                    ..
                } if (props.opacity.is_some() || props.color.is_some()) && *duration > 0.0 => {
                    let over = Duration::from_secs_f64(duration / 1000.0) + FADE_GRACE;
                    self.fading.insert(id.clone(), Instant::now() + over);
                }
                Command::Remove { id, .. } => {
                    let gone = |node: &String| is_part_of(node, id);
                    self.writing.retain(|node, _| !gone(node));
                    self.fading.retain(|node, _| !gone(node));
                }
                _ => {}
            }
        }
    }

    /// The nodes that the core kept over a restart: the windows in them
    /// become free and come back as scenes of their own, except the window
    /// and the running app that a scene of the settings started: the
    /// meta of its group brings them back to it (rmsr1-1).
    /// After the removal: it detaches the kept windows, and those
    /// events would adopt them a second time.
    pub(crate) fn start(&mut self, methods: Vec<ExportMethod>) -> Result<(), ClientError> {
        let voice = self.helper.asked(&mut self.rt.conn);
        let outputs = self.rt.outputs()?;
        for output in &outputs {
            self.book.set_output(&output.name);
        }
        self.output = outputs.into_iter().next();
        self.first_screens()?;
        let kept: Vec<Value> = self
            .rt
            .conn
            .call("scene.query", Query::new(format!("owner:{NAME}")))?;
        let surfaces: Vec<Value> =
            (self.rt.conn).call("scene.query", Query::new("kind:surface"))?;
        self.restore_apps(&kept, &surfaces);
        let before = crate::screens::before(&kept, &surfaces);
        let keys = crate::screens::keys_before(&kept);
        let held = (self.rt.conn.focused_surface()?).map(|node| node.id);
        let old = kept
            .iter()
            .filter_map(|n| n["id"].as_str())
            .filter(|id| *id == NAME || *id == HUD || crate::screens::is_root(id))
            .map(|id| Command::Remove {
                id: id.into(),
                to: None,
            })
            .collect();
        self.apply(old)?;
        self.rt.announce(&EVENTS, methods)?;
        self.name_theme()?;
        self.grab_all()?;
        self.build()?;
        self.grab_claimed()?;
        self.grab_swallowed()?;
        if let Some(voice) = voice {
            self.voice_answers(&voice)?;
        }
        let first = self.order().into_iter().next();
        let default = Some(self.settings.value.default_scene.clone())
            .filter(|v| self.scenes.contains_key(v))
            .filter(|v| before.is_empty() || !self.starts_program(v))
            .or_else(|| (!before.is_empty()).then(|| self.free_page())?)
            .or(first);
        if let Some(name) = default
            && let Err(err) = self.show(&name, false)
        {
            chora_kit::runtime::report(crate::NAME, &format_args!("{}: {}", name, err.message));
        }
        self.fill_screens();
        self.autostart();
        self.take_free_keyboard()?;
        let free: Vec<Value> = self
            .rt
            .conn
            .call("scene.query", Query::new("kind:surface"))?;
        let adopted = self.adopt_free(&free);
        self.starting.retain(|token, _| !token.starts_with(KEPT));
        adopted?;
        self.show_again(&before, keys.as_deref(), held)
    }

    /// The meta of the group of scene `name` that a restart reads back:
    /// the pid of the app that the scene started and its window. The core
    /// keeps the groups of mc over a restart, but detaches its windows and
    /// may hand them to another window manager (D55).
    /// The build of a scene creates its group with it too. A key without
    /// a value goes empty, which removes it from the group (rmsr2-1).
    pub(crate) fn app_meta(&self, name: &str) -> Command {
        let mut meta = self.app_notes(name);
        for key in [APP_PID, APP_START, APP_WINDOW, DIALOG_PARENT] {
            meta.entry(key.into()).or_default();
        }
        Command::Update {
            id: scene_id(name),
            props: PropsUpdate {
                meta: Some(meta),
                ..PropsUpdate::default()
            },
        }
    }

    /// The meta of [`Self::app_meta`].
    pub(crate) fn app_notes(&self, name: &str) -> BTreeMap<String, String> {
        let mut meta = BTreeMap::new();
        if let Some(Some(pid)) = self.pids.get(name) {
            meta.insert(APP_PID.into(), pid.to_string());
            if let Some(start) = started_at(*pid) {
                meta.insert(APP_START.into(), start);
            }
        }
        if let Some(window) = self.windows.get(name) {
            meta.insert(APP_WINDOW.into(), window.clone());
            if let Some(parent) = self.dialogs.get(window) {
                meta.insert(DIALOG_PARENT.into(), parent.clone());
            }
        }
        meta
    }

    /// Reads back what [`Self::app_meta`] wrote on the kept groups of the
    /// scenes of the settings: a window that the core still has and that
    /// comes back free goes to its scene, under its [`kept_token`]; an app
    /// that still runs counts as started, so that a show of its scene
    /// starts no second one, as before the restart, until it ends. A pid
    /// whose process started at another time than the noted one is
    /// another process (pid reuse), and the app counts as ended
    /// (rmsr2-1).
    fn restore_apps(&mut self, kept: &[Value], surfaces: &[Value]) {
        for node in kept {
            let Some(name) = node["id"].as_str().and_then(|id| id.strip_prefix("mc-s-")) else {
                continue;
            };
            let listed = |w: &str| surfaces.iter().any(|s| s["id"].as_str() == Some(w));
            let note = |key: &str| node["meta"][key].as_str().filter(|w| listed(w));
            if let Some((dialog, parent)) = note(APP_WINDOW).zip(note(DIALOG_PARENT)) {
                self.dialogs.insert(dialog.into(), parent.into());
            }
            if self.scenes.get(name).is_none_or(|s| s.app.is_none()) {
                continue;
            }
            let target = Target::Scene(name.into());
            if let Some(window) = note(APP_WINDOW) {
                self.starting.insert(kept_token(window), target.clone());
            }
            let noted = node["meta"][APP_START].as_str();
            let same = |p: u32| noted.is_none_or(|t| started_at(p).as_deref() == Some(t));
            let pid = node["meta"][APP_PID].as_str().and_then(|p| p.parse().ok());
            if let Some(pid) = pid.filter(|p| launch::alive(*p) && same(*p)) {
                self.pids.insert(name.into(), Some(pid));
                self.launched.push((name.into(), Some(pid)));
                self.starting.insert(format!("{RUNNING}{name}"), target);
            }
        }
    }

    /// Adopts the free surfaces among `nodes`, and those that the core
    /// reserved for mc, as after a restart; a dialog after its parent, whose
    /// page names its own. They take the keyboard from no other look.
    pub(crate) fn adopt_free(&mut self, nodes: &[Value]) -> Result<(), ClientError> {
        let keys = !chora_kit::wm::focus::held_by_another_look(&mut self.rt.conn, NAME)?;
        let dialog = |node: &&Value| self.dialogs.contains_key(node["id"].as_str().unwrap_or(""));
        let (dialogs, others): (Vec<&Value>, Vec<&Value>) = nodes.iter().partition(dialog);
        for node in others.into_iter().chain(dialogs) {
            let Some(id) = node["id"].as_str().filter(|_| node["owner"].is_null()) else {
                continue;
            };
            let token = kept_token(id);
            let named = Named::Is {
                app_id: node["surface"]["app_id"].as_str().map(str::to_owned),
                token: self.starting.contains_key(&token).then_some(token),
                keys,
            };
            let changes = self.book.claim(id, node["to"].as_str(), None);
            self.settle(changes, &named)?;
        }
        Ok(())
    }

    /// Grabs the bindings of the settings; one that another client holds
    /// only logs.
    pub(crate) fn grab_all(&mut self) -> Result<(), ClientError> {
        self.grab_some(|key| !needs_claim(key))?;
        if self.built {
            self.grab_claimed()?;
        }
        self.rt.give_keys(Some(|to| {
            Action::System(chora_kit::actions::System::Give(to.into()))
        }));
        self.rt
            .accept_injected(self.settings.value.common.test_accept_injected_keys);
        self.rt.grab_give_keys()?;
        if self.built {
            self.grab_swallowed()?;
        }
        Ok(())
    }

    /// Swallows the Super chords that no binding holds, so that no window
    /// page gets them (mc-60). It comes after the claimed grabs, which
    /// keep a Super key of their own.
    pub(crate) fn grab_swallowed(&mut self) -> Result<(), ClientError> {
        self.rt
            .grab_swallowed("Super", &Action::Look(Look::Swallow))
    }

    /// Grabs the bindings that `wanted` accepts.
    pub(crate) fn grab_some(&mut self, wanted: impl Fn(&str) -> bool) -> Result<(), ClientError> {
        let bindings = self.settings.value.common.bindings.clone();
        for (text, action) in bindings.into_iter().filter(|(key, _)| wanted(key)) {
            self.grab_named(&text, action)?;
        }
        Ok(())
    }

    /// Grabs one binding of the settings or of the core.
    #[allow(clippy::expect_used, reason = "the settings check their bindings")]
    fn grab_named(&mut self, text: &str, action: Action) -> Result<(), ClientError> {
        let binding = text.parse().expect("a checked binding");
        self.rt.grab(binding, action).map(drop)
    }

    /// Grabs the pointer buttons, the drags of the title bars and the media
    /// keys, after the build that sets the claim: only window managers with a
    /// claim share a pointer button (D55) and grab a media key without a
    /// grant, so mc grabs none unless it manages windows.
    pub(crate) fn grab_claimed(&mut self) -> Result<(), ClientError> {
        if !self.manage_windows {
            return Ok(());
        }
        self.grab_some(needs_claim)?;
        self.grab_named(MOVE, Action::System(System::Drag))
    }
}

#[cfg(test)]
mod tests;
