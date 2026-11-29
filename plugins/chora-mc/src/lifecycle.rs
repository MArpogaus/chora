use std::time::{Duration, Instant};

use crate::{Look, windows::Named};

use super::{
    Action, CLOCK, ClientError, Command, EVENTS, ExportMethod, HUD, Mc, NAME, PARKED, PropsUpdate,
    Query, Shaders, TICK, Target, VOLUME, VOLUME_AGAIN, Value, WAIT, needs_claim, panel_id,
    volume_wait,
};

/// How long after its duration a fade keeps mc busy when the core does not
/// tell its end.
const FADE_GRACE: Duration = Duration::from_secs(2);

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

/// The start of the tokens under which a restart notes the scene that held
/// a kept surface; no activation token of the core starts so.
const KEPT: &str = "kept:";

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
        if self.volume_ticks.is_multiple_of(ROOMS_EVERY) {
            self.learn_rooms()?;
        }
        let reading = self.volume.take();
        if reading.is_some_and(|r| Some(r) != self.volume_reading) {
            self.volume_reading = reading;
            self.render()?;
        }
        Ok(())
    }

    /// The watchdog of the core removed the effects of the plugin. An
    /// update that was on its way then may have put a blur or a write
    /// effect back, so the effects of the panels go once more.
    pub(crate) fn effects_dropped(&mut self) -> Result<(), ClientError> {
        if self.shaders == Shaders::On {
            tracing::warn!(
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
    /// become free and come back, each to the scene of the settings that
    /// held it (the terminal that a scene started stays its window,
    /// rmsr1-1), else as a scene of its own.
    /// A window manager detaches the kept windows for itself first (D55),
    /// so that no other window manager takes them before the adoption.
    /// After the removal: it detaches the kept windows, and those
    /// events would adopt them a second time.
    pub(crate) fn start(&mut self, methods: Vec<ExportMethod>) -> Result<(), ClientError> {
        self.voiced_word.ask(&mut self.rt.conn);
        self.output = self.rt.outputs()?.into_iter().next();
        let kept: Vec<Value> = self
            .rt
            .conn
            .call("scene.query", Query::new(format!("owner:{NAME}")))?;
        self.remember_kept_scenes(&kept);
        let windows: Vec<Command> = (kept.iter())
            .filter(|n| n["kind"] == "surface")
            .filter_map(|n| n["id"].as_str())
            .map(|id| Command::Remove {
                id: id.into(),
                to: Some(NAME.into()),
            })
            .collect();
        if self.manage_windows
            && !windows.is_empty()
            && let Some(err) = self.try_apply(&windows)?
        {
            tracing::warn!("the kept windows stay free to any manager: {}", err.message);
        }
        let old = (kept.iter())
            .filter_map(|n| n["id"].as_str())
            .filter(|id| *id == NAME || *id == HUD)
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
        let first = self.order().into_iter().next();
        let default = Some(self.settings.value.default_scene.clone())
            .filter(|v| self.scenes.contains_key(v))
            .or(first);
        if let Some(name) = default
            && let Err(err) = self.show(&name, false)
        {
            chora_kit::runtime::report(crate::NAME, &format_args!("{}: {}", name, err.message));
        }
        self.autostart();
        self.take_free_keyboard()?;
        let free: Vec<Value> = self
            .rt
            .conn
            .call("scene.query", Query::new("kind:surface"))?;
        let adopted = self.adopt_free(&free);
        self.starting.retain(|token, _| !token.starts_with(KEPT));
        adopted
    }

    /// Notes, for each kept surface right in the group of a scene of the
    /// settings, that scene as the one that waits for it, under its
    /// [`kept_token`]: the adoption takes it back into that scene, and a
    /// show of that scene before it starts no second app.
    fn remember_kept_scenes(&mut self, kept: &[Value]) {
        for node in kept.iter().filter(|n| n["kind"] == "surface") {
            let (Some(id), Some(parent)) = (node["id"].as_str(), node["parent"].as_str()) else {
                continue;
            };
            let Some(name) = parent.strip_prefix("mc-s-") else {
                continue;
            };
            if self.scenes.contains_key(name) && !self.transient.contains(name) {
                (self.starting).insert(kept_token(id), Target::Scene(name.into()));
            }
        }
    }

    /// Adopts the free surfaces among `nodes`, and those that the core
    /// reserved for mc, as after a restart: a surface that a scene held
    /// before the restart goes back to it.
    pub(crate) fn adopt_free(&mut self, nodes: &[Value]) -> Result<(), ClientError> {
        for node in nodes {
            let Some(id) = node["id"].as_str().filter(|_| node["owner"].is_null()) else {
                continue;
            };
            let token = kept_token(id);
            let named = Named::Is {
                app_id: node["surface"]["app_id"].as_str().map(str::to_owned),
                token: self.starting.contains_key(&token).then_some(token),
            };
            let changes = self.book.claim(id, node["to"].as_str(), None);
            self.settle(changes, &named)?;
        }
        Ok(())
    }

    /// Grabs the bindings of the settings; one that another client holds
    /// only logs.
    pub(crate) fn grab_all(&mut self) -> Result<(), ClientError> {
        self.grab_some(|key, action| !needs_claim(key, action))?;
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

    /// Grabs the bindings whose action `wanted` accepts.
    #[allow(clippy::expect_used, reason = "the settings check their bindings")]
    pub(crate) fn grab_some(
        &mut self,
        wanted: impl Fn(&str, &Action) -> bool,
    ) -> Result<(), ClientError> {
        let bindings = self.settings.value.common.bindings.clone();
        for (text, action) in bindings.into_iter().filter(|(k, a)| wanted(k, a)) {
            let binding = text.parse().expect("the settings check their bindings");
            self.rt.grab(binding, action)?;
        }
        Ok(())
    }

    /// Grabs the `drag` and `volume` bindings, after the build that sets
    /// the claim: only window managers with a claim share a pointer button
    /// (D55) and grab a media key without a grant, so mc grabs none unless
    /// it manages windows.
    pub(crate) fn grab_claimed(&mut self) -> Result<(), ClientError> {
        if !self.manage_windows {
            return Ok(());
        }
        self.grab_some(needs_claim)
    }
}

#[cfg(test)]
mod tests_moved;
