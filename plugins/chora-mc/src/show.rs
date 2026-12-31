use super::{
    ClientError, Command, Easing, FADE, Kind, Mc, Panel, PropsUpdate, RpcError, Scene,
    ShaderEffect, Shaders, TRAIL, Target, Uniform, keys, launch, name_of, page_id, panel_id,
    region, scene_id, wait,
};

/// What of a panel stays as it is while the rest of it writes itself.
#[derive(Clone, Copy, Default)]
pub struct Kept {
    title: bool,
    /// The first lines, and the rows that the core laid them out in.
    lines: usize,
    rows: f64,
}

impl Kept {
    /// Something of the panel stays, and nothing of it is new.
    fn all(self, panel: &Panel) -> bool {
        let title = self.title || (self.lines > 0 && panel.title.is_empty());
        title && self.lines >= panel.lines.len()
    }
}

/// A number of lines, of which a panel has few thousand at most.
fn number(lines: usize) -> f64 {
    u32::try_from(lines).map_or(f64::from(u32::MAX), f64::from)
}

impl Mc {
    /// The y below which a panel of the scene is out of the page.
    fn page_edge(&self, name: &str) -> Option<f64> {
        let g = self.geometry(name)?;
        Some(g.text[1] + g.text[3] + self.scroll.get(name).copied().unwrap_or(0.0))
    }

    /// Writes the text of the panels of a scene anew: the effect starts at
    /// 0 and the core animates it to 1. Nothing when the setting is off.
    pub(crate) fn write(&self, name: &str, panels: &[&Panel]) -> Vec<Command> {
        let anew = panels.iter();
        anew.flat_map(|panel| self.write_changed(name, panel, Kept::default()))
            .collect()
    }

    /// Writes the rows of a panel that are not `kept`; the others show as
    /// they are.
    /// at most 4 KiB of lines
    /// ponytail: a line that wraps writes with the last line; the
    /// plugin does not know the layout of the core.
    pub(crate) fn write_changed(&self, name: &str, panel: &Panel, kept: Kept) -> Vec<Command> {
        let config = &self.settings.value;
        let moves = config.common.system.effects.moves();
        let off = !(config.write.enabled && moves) || self.shaders == Shaders::Dropped;
        if off || kept.all(panel) {
            return Vec::new();
        }
        let Some(rect) = self.place(name, panel) else {
            return Vec::new();
        };
        if self.page_edge(name).is_some_and(|edge| rect[1] >= edge) {
            return Vec::new();
        }
        let h = self.whole_lines(panel, rect[3]);
        let line = self.ty("body", panel.style.as_ref()).line;
        let written = panel.lines.len().saturating_sub(kept.lines);
        let rows = vec![
            self.lines_top(panel).max(line) / h,
            line / h,
            f64::from(u8::from(!kept.title)) + number(written),
        ];
        let still = vec![f64::from(u8::from(kept.title)), kept.rows];
        let effect = |progress: f64| {
            let write = ShaderEffect {
                shader: self.shader.to_string_lossy().into_owned(),
                uniforms: [
                    ("progress".into(), Uniform::Float(progress)),
                    ("rows".into(), Uniform::Vector(rows.clone())),
                    ("kept".into(), Uniform::Vector(still.clone())),
                ]
                .into(),
            };
            PropsUpdate {
                effects: Some(
                    std::iter::once(write)
                        .chain(self.blur_effect(panel))
                        .collect(),
                ),
                ..PropsUpdate::default()
            }
        };
        let id = panel_id(name, &panel.id);
        vec![
            Command::Update {
                id: id.clone(),
                props: effect(0.0),
            },
            Command::Animate {
                id,
                props: effect(1.0),
                duration: config.write.duration_ms,
                easing: Easing::Linear,
            },
        ]
    }

    /// What of the panel `old` that shows now stays as it is when `new`
    /// takes its place: the title, and the lines up to the first that
    /// differs. The core knows in how many rows it laid the old lines out.
    pub(crate) fn kept(
        &mut self,
        name: &str,
        old: &Panel,
        new: &Panel,
    ) -> Result<Kept, ClientError> {
        let same = (old.lines.iter().zip(&new.lines)).take_while(|(a, b)| a == b);
        let lines = same.count();
        let mut rows = number(lines);
        if lines > 0 && old.columns().is_none() {
            let id = format!("{}-lines", panel_id(name, &old.id));
            let laid = self.rect(&id)?.map_or(0.0, |r| r[3]);
            let line = self.ty("body", old.style.as_ref()).line;
            let after = number(old.lines.len() - lines);
            rows = rows.max((laid / line).round() - after);
        }
        Ok(Kept {
            title: !new.title.is_empty() && old.title == new.title,
            lines,
            rows,
        })
    }

    /// Puts a window into the text block of its scene, below the head,
    /// without a frame, at the box that the render gives it too.
    pub(crate) fn place_window(&self, name: &str, surface: &str, attach: bool) -> Vec<Command> {
        let Some(window) = self.window_box(name) else {
            return Vec::new();
        };
        let parent = scene_id(name);
        let put = if attach {
            Command::Attach {
                surface: surface.into(),
                parent,
            }
        } else {
            Command::Move {
                id: surface.into(),
                parent: Some(parent),
                index: None,
            }
        };
        let mut commands = vec![put];
        commands.extend(self.window_at(surface, window));
        commands
    }

    /// Shows a scene. A switch of the user, a new window or the scene
    /// after a closed window gives the keyboard to the window of the
    /// scene, or to none: a method never takes it from a window.
    /// The regions switch in the same transaction as the scene.
    /// A hidden scene has no layout of the core: its notes align now.
    /// A page that another screen shows stays there: the user goes to that
    /// screen.
    pub(crate) fn show(&mut self, name: &str, user: bool) -> Result<(), RpcError> {
        if let Some(screen) = self.screen_of(name).filter(|_| self.elsewhere(name)) {
            if !user {
                return self.on(&screen, |mc| mc.show_here(name, false));
            }
            self.take_screen(&screen);
        }
        self.show_here(name, user)
    }

    /// Shows a scene on the screen at hand.
    fn show_here(&mut self, name: &str, user: bool) -> Result<(), RpcError> {
        if name == crate::agent::SCENE {
            self.fill_agents()?;
        }
        let Some(scene) = self.scenes.get(name) else {
            return Err(RpcError::invalid_params(format!("no scene {name}")));
        };
        let app = scene.app.clone();
        self.plain_start = None;
        let mut commands = self.bring_page(name);
        commands.extend(self.fade_to(name));
        let window = self.windows.get(name).cloned();
        let left = self.current.clone().filter(|left| left != name);
        if user {
            commands.extend(self.keyboard_to(name, window.clone()));
        }
        self.step_to(name);
        commands.extend(self.note_page(name));
        commands.extend(self.regions().map_err(RpcError::rejected)?);
        self.apply(commands).map_err(RpcError::rejected)?;
        self.after_show(name, left).map_err(RpcError::rejected)?;
        let waiting = (self.starting.values()).any(|t| *t == Target::Scene(name.into()));
        if user && self.plain_turn && app.is_some() && window.is_none() {
            self.plain_start = Some(name.to_owned());
        }
        if let (Some(command), None, false) = (app, window, waiting) {
            self.launch_scene(name, &command)
                .map_err(RpcError::rejected)?;
        }
        Ok(())
    }

    /// The cross-fade from the page that shows to the scene `name`, which
    /// writes itself; none when it shows already.
    fn fade_to(&self, name: &str) -> Vec<Command> {
        if self.current.as_deref() == Some(name) {
            return Vec::new();
        }
        let mut commands = Vec::new();
        if let Some(old) = &self.current {
            commands.push(Command::Animate {
                id: scene_id(old),
                props: PropsUpdate {
                    opacity: Some(0.0),
                    visible: Some(false),
                    ..PropsUpdate::default()
                },
                duration: FADE,
                easing: Easing::EaseInOut,
            });
        }
        commands.push(Command::Update {
            id: scene_id(name),
            props: PropsUpdate {
                visible: Some(true),
                ..PropsUpdate::default()
            },
        });
        commands.push(Command::Animate {
            id: scene_id(name),
            props: PropsUpdate {
                opacity: Some(1.0),
                ..PropsUpdate::default()
            },
            duration: FADE,
            easing: Easing::EaseInOut,
        });
        let panels: Vec<&Panel> = (self.scenes.get(name).into_iter())
            .flat_map(|scene| &scene.panels)
            .collect();
        commands.extend(self.write(name, &panels));
        commands
    }

    /// What follows as scene `name` shows in the place of `left`: a full
    /// screen of that one ends, the texts align, and the other screens show
    /// what it changes for them.
    fn after_show(&mut self, name: &str, left: Option<String>) -> Result<(), ClientError> {
        if let Some(left) = left {
            self.end_full(&left)?;
        }
        self.align(name)?;
        self.send_line()?;
        if self.others.is_empty() {
            return Ok(());
        }
        self.render()
    }

    /// The keyboard for a scene that the user shows: to its window, or to
    /// the node of a page, so that the plain keys of the page arrive. The
    /// field of the chat keeps the keyboard while it has it.
    pub(crate) fn keyboard_to(&mut self, name: &str, window: Option<String>) -> Vec<Command> {
        if self.chat.keys {
            self.focus.surface.clone_from(&window);
            return Vec::new();
        }
        let plain = self.page_keys == keys::PageKeys::Plain;
        let kept = self.plain_turn && window.is_some();
        let page = plain && (window.is_none() || kept);
        let focus = self.focus.to(if kept { None } else { window });
        let node = self.page_node(name);
        let page = page.then(|| self.focus.to_node(Some(node)));
        std::iter::once(focus).chain(page).collect()
    }

    /// The node of the page of a scene that takes the keyboard: the group
    /// of a scene that has no head, else its page.
    pub(crate) fn page_node(&self, name: &str) -> String {
        match self.scenes.get(name) {
            Some(scene) if !Self::has_chapter(scene) => scene_id(name),
            _ => page_id(name),
        }
    }

    /// The keyboard for the scene that shows, after the chat closed: the
    /// focus that `keyboard_to` held back while the chat had the keyboard,
    /// or the docked app that had it.
    pub(crate) fn keyboard_back(&mut self) -> Vec<Command> {
        let Some(name) = self.current.clone() else {
            return Vec::new();
        };
        let docked = self.focused_dock().cloned();
        let window = docked.or_else(|| self.windows.get(&name).cloned());
        self.keyboard_to(&name, window)
    }

    /// A docked app lets the keyboard go: the scene that shows has it, its
    /// window or the page.
    pub(crate) fn keys_to_scene(&mut self) -> Result<(), ClientError> {
        let Some(name) = self.current.clone() else {
            return Ok(());
        };
        let window = self.windows.get(&name).cloned();
        let commands = self.keyboard_to(&name, window);
        self.apply(commands)
    }

    /// The window of a docked app that mc gave the keyboard last.
    pub(crate) fn focused_dock(&self) -> Option<&String> {
        (self.focus.surface.as_ref()).filter(|f| self.docks.values().any(|d| d == *f))
    }

    /// Makes `name` the current scene and puts the one before on the trail.
    pub(crate) fn step_to(&mut self, name: &str) {
        if self.current.as_deref() == Some(name) {
            return;
        }
        if self.steps_in_use() {
            self.door_focus = None;
            self.level_close();
            self.rows = None;
            self.brought = None;
            self.keys = crate::keys::List::Six;
            self.sheet_window = None;
        }
        self.trail.extend(self.current.replace(name.into()));
        let extra = self.trail.len().saturating_sub(TRAIL);
        self.trail.drain(..extra);
    }

    /// Starts the app of a scene, whose window then fills its text block.
    /// A command that names a content of kind app runs that content.
    pub(crate) fn launch_scene(&mut self, name: &str, command: &str) -> Result<(), ClientError> {
        let config = &self.settings.value;
        let command = match config.contents.get(command) {
            Some(app) if app.kind == Kind::App => region::app_command(config, app),
            _ => command.into(),
        };
        let mint = self.rt.conn.activation_token();
        let Some((token, pid)) = launch::start(&command, mint.as_deref()) else {
            return Ok(());
        };
        self.starts.note(&token, std::time::Instant::now(), ());
        self.starting.insert(token, Target::Scene(name.into()));
        self.pids.insert(name.into(), pid);
        self.launched.push((name.into(), pid));
        let meta = self.app_meta(name);
        self.apply(vec![wait(), meta])
    }

    /// An app of a scene that ended without a window leaves its scene
    /// empty: the scene before it shows again (W11), and the scene of
    /// `app.open` goes.
    /// The next show of the scene starts the app again.
    /// The scene of app.open goes with its app, also of one such as
    /// ls that never had a window.
    pub(crate) fn look_at_launched(&mut self) -> Result<(), ClientError> {
        let windows = &self.windows;
        self.launched
            .retain(|(name, _)| !windows.contains_key(name));
        let (ended, running) = std::mem::take(&mut self.launched)
            .into_iter()
            .partition(|(_, pid)| !pid.is_some_and(chora_kit::launch::alive));
        self.launched = running;
        let ended: Vec<(String, Option<u32>)> = ended;
        for (name, _) in ended {
            let target = Target::Scene(name.clone());
            self.starting.retain(|_, t| *t != target);
            let starting = &self.starting;
            self.quiet.retain(|t| starting.contains_key(t));
            if self.windows.contains_key(&name) {
                continue;
            }
            if self.transient.contains(&name) {
                self.remove_scene(&name)?;
            } else {
                self.pids.remove(&name);
                let meta = self.app_meta(&name);
                self.apply(vec![meta])?;
                self.leave(&name, true);
            }
        }
        if self.launched.is_empty() {
            return Ok(());
        }
        self.apply(vec![wait()])
    }

    /// The scene of `app.open`, named after the program.
    /// The scene of the same command again, or the first free name of
    /// the program: foot, foot-2, foot-3 ...
    /// The group with the head, which the build of a scene has too.
    pub(crate) fn app_scene(&mut self, command: &str) -> Result<String, RpcError> {
        let word = command
            .split_whitespace()
            .next()
            .ok_or_else(|| RpcError::invalid_params("an empty command"))?;
        let base = name_of(word);
        let mut name = base.clone();
        for n in 2.. {
            match self.scenes.get(&name) {
                Some(scene) if scene.app.as_deref() == Some(command) => return Ok(name),
                Some(_) => name = format!("{base}-{n}"),
                None => break,
            }
        }
        self.add_scene(&name, Scene::app(command));
        self.transient.insert(name.clone());
        self.settle_page(&name);
        let mut commands = self.scene_commands(&name);
        let root = self.root_at_hand();
        commands.push(self.regions_over(&root));
        self.apply(commands).map_err(RpcError::rejected)?;
        self.renumber().map_err(RpcError::rejected)?;
        Ok(name)
    }
}
