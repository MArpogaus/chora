//! The construct as a whole: start, serve, load a construct file, leave
//! it, plugin panes, snapshot and list.

use super::{
    ClientError, Command, Config, Construct, Content, Duration, EVENTS, FRAME, Filter, Hold,
    Instant, Kind, NAME, Node, Pane, PaneFile, Query, RETRY, Value, Waiting, exported_methods,
    file, json, runtime, settings,
};
use chora_kit::wm::focus;
use chora_scene::{Event, NodeKind};

/// The meta of a window that the camera is in: a construct that starts
/// again goes back into it.
pub(crate) const FLOWN: &str = "kept.1.flown";

/// What an earlier construct left in the core, read before its room goes:
/// the window that the person was in, the camera group, the windows that it
/// had, and each window where its pane stood.
#[derive(Default)]
pub(crate) struct Before {
    flown: Option<String>,
    camera: Option<[f64; 16]>,
    cube: Option<crate::cube::Stood>,
    windows: Vec<String>,
    places: std::collections::BTreeMap<String, PaneFile>,
}

/// The group of the windows while the room of an earlier construct goes and
/// the new one comes.
const KEPT: &str = "construct-kept";

/// The commands that take the windows out of the room of an earlier
/// construct, as plain as the core makes a free window.
pub(crate) fn keep_windows(windows: &[String]) -> Vec<Command> {
    let unseen = chora_scene::PropsUpdate {
        visible: Some(false),
        ..chora_scene::PropsUpdate::default()
    };
    let mut commands = vec![crate::panes::create(
        KEPT,
        chora_scene::NodeKind::Group,
        chora_scene::ROOT,
        unseen,
    )];
    for window in windows {
        let plain = chora_scene::PropsUpdate {
            effects: Some(Vec::new()),
            ..notes_flown(false)
        };
        commands.extend([
            Command::Move {
                id: window.clone(),
                parent: Some(KEPT.into()),
                index: None,
            },
            crate::update(window, plain),
        ]);
    }
    commands
}

pub(crate) fn removed(id: &str) -> Command {
    Command::Remove {
        id: id.into(),
        to: None,
    }
}

/// The props that note on a window whether the camera is in it.
pub(crate) fn notes_flown(on: bool) -> chora_scene::PropsUpdate {
    let value = if on { "1" } else { "" };
    chora_scene::PropsUpdate {
        meta: Some([(FLOWN.to_owned(), value.to_owned())].into()),
        ..chora_scene::PropsUpdate::default()
    }
}

impl Construct {
    /// Names the theme of the space to the HUD host, which colours its
    /// look by it.
    pub(crate) fn name_theme(&mut self) -> Result<(), ClientError> {
        let dark = self.settings.value.theme() == crate::config::Theme::Dark;
        let emit = chora_kit::hud::look_theme_event(dark);
        self.rt.conn.call::<_, Value>("events.emit", emit).map(drop)
    }

    /// Builds the space, on the screen that an earlier construct had in use,
    /// then takes the events and the free windows. The windows that the
    /// earlier one had are never free meanwhile, so that no other look, as
    /// the xp of an open cube, takes them. The keyboard leaves them, so that
    /// the core tells who has it next.
    pub(crate) fn start(&mut self) -> Result<(), ClientError> {
        self.helper.ask(&mut self.rt.conn);
        let before = self.before()?;
        self.keys_elsewhere = self.another_look_has_keys(before.cube.is_some())?;
        let left = self.rt.conn.query(&format!("id:{NAME}"))?.pop();
        let used = left.as_ref().and_then(|node| node.parent.clone());
        self.clear_the_room(left.is_some(), &before.windows)?;
        self.remove_left_rooms()?;
        let mut outputs = self.rt.outputs()?;
        outputs.retain(|o| o.is_virtual != Some(true));
        outputs.sort_by_key(|o| used != Some(chora_scene::overlay_id(&o.name)));
        self.output = outputs.into_iter().next();
        let mut methods = exported_methods();
        methods.extend(settings::File::<Config>::methods());
        self.rt.announce(&EVENTS, methods)?;
        self.clients = self.connected_clients()?;
        let stood = before.cube.as_ref();
        if self.overlay {
            return self.reopen_left_cube(stood);
        }
        self.name_theme()?;
        self.ask_helper_word();
        self.active = true;
        self.regrab_with(false)?;
        self.build()?;
        if let Some(camera) = &before.camera {
            self.pose = crate::space::stood_at(&self.lens, camera);
        }
        self.regrab()?;
        self.sync_rests()?;
        self.reopen_left_cube(stood)?;
        if self.manager_is_on_a_screen() {
            self.sync_rests()?;
        }
        if let Some(host) = (self.cube.as_mut()).filter(|_| before.flown.is_none()) {
            host.owes_keys = true;
            self.walk_had_keys = !self.keys_elsewhere;
        }
        let free = self.rt.conn.query("kind:surface")?;
        self.adopt_free(free, &before)?;
        self.pane_input()?;
        self.hidden.retain(|s| !before.windows.contains(s));
        self.drop_the_kept()?;
        if self.keys_elsewhere {
            self.core_focus = self.focused_surface()?;
            self.hear_the_node_elsewhere()?;
            self.keys_elsewhere = false;
        }
        let start = self.settings.value.start.clone();
        if !start.is_empty() {
            match file::dir().and_then(|d| file::load(&d, &start)) {
                Ok(file) => self.load(&start, file)?,
                Err(err) => crate::log::log_warn!("chora-construct: start: {err}"),
            }
        }
        Ok(())
    }

    /// Takes in which node of another client has the keyboard, as the desktop
    /// of a look without a window: the core told it before the construct
    /// listened.
    fn hear_the_node_elsewhere(&mut self) -> Result<(), ClientError> {
        let query = Query {
            selector: "*".into(),
            filter: Some(Filter {
                focused: true,
                ..Filter::default()
            }),
        };
        let focused: Vec<Node> = self.rt.conn.call("scene.query", query)?;
        let node = (focused.into_iter()).find(|node| node.kind != NodeKind::Surface);
        if let Some(Node { id, owner, .. }) = node {
            self.focus.hear(&Event::FocusNode {
                node: Some(id),
                owner,
            });
        }
        Ok(())
    }

    /// Whether the person writes in another look on a screen of its own, as
    /// the construct starts beside it or starts again: it leaves them the
    /// keyboard. The window manager of a cube that an earlier construct had,
    /// `cube`, is no such look, also once that cube is gone.
    fn another_look_has_keys(&mut self, cube: bool) -> Result<bool, ClientError> {
        if self.overlay || !focus::held_by_another_look(&mut self.rt.conn, NAME)? {
            return Ok(false);
        }
        let manager = self.face_manager();
        if !self.has_keys(&format!("owner:{manager}"))? {
            return Ok(true);
        }
        let left = chora_kit::cube::left(&mut self.rt.conn, &manager);
        Ok(!cube && !left.is_ok_and(|left| left.is_some_and(|l| l.client == NAME)))
    }

    /// Takes the `windows` of an earlier construct out of its room, which
    /// goes when it is there still, `left`. A start that died before leaves
    /// the group with the windows, and maybe no room.
    fn clear_the_room(&mut self, left: bool, windows: &[String]) -> Result<(), ClientError> {
        let mut commands = Vec::new();
        if self.overlay {
            self.drop_the_kept()?;
        } else if !windows.is_empty() {
            commands = keep_windows(windows);
            if !self.rt.conn.query(&format!("id:{KEPT}"))?.is_empty() {
                commands.remove(0);
            }
            let focused = self.focused_surface()?.filter(|s| windows.contains(s));
            commands.extend(focused.map(|_| chora_kit::wm::focus::release()));
            self.hidden = windows.to_vec();
        }
        commands.extend(left.then(|| removed(NAME)));
        self.rt.conn.apply(commands)
    }

    /// The group of the windows over a restart goes, if it is there.
    fn drop_the_kept(&mut self) -> Result<(), ClientError> {
        let kept = self.rt.conn.query(&format!("id:{KEPT}"))?;
        let gone = kept.iter().map(|node| removed(&node.id)).collect();
        self.rt.conn.apply(gone)
    }

    /// Reads what an earlier construct left. The core forgets what a window
    /// says, and where its pane stood, when its space goes.
    fn before(&mut self) -> Result<Before, ClientError> {
        let mut before = Before::default();
        let camera = self.rt.conn.query(&format!("id:{}", crate::POSE))?.pop();
        before.camera = camera.map(|node| *node.props.transform.matrix());
        before.cube = self.cube_before()?;
        let windows = self.rt.conn.query("kind:surface")?;
        let ours = |node: &Node| node.owner.as_deref().is_none_or(|owner| owner == NAME);
        for node in windows.into_iter().filter(ours) {
            let pane = self
                .rt
                .conn
                .query(&format!("id:{}", crate::window_pane(&node.id)))?;
            if let Some((size, pane)) = pane.first().and_then(|p| Some((p.props.size?, p))) {
                let (at, yaw) = crate::space::stands_at(pane.props.transform.matrix(), size);
                let place = PaneFile {
                    at: Some(at),
                    yaw: Some(yaw),
                    size: Some(size),
                    ..PaneFile::default()
                };
                before.places.insert(node.id.clone(), place);
            }
            if node.owner.is_some() {
                before.windows.push(node.id.clone());
            }
            if node.props.meta.contains_key(FLOWN) {
                before.flown = Some(node.id);
            }
        }
        Ok(before)
    }

    /// Takes the free surfaces of the core, and those reserved for the
    /// construct, as panes of the flavor, each where it stood `before` a
    /// restart. The window that the person was in comes first, and they are
    /// in it again.
    pub(crate) fn adopt_free(
        &mut self,
        mut nodes: Vec<Node>,
        before: &Before,
    ) -> Result<(), ClientError> {
        nodes.sort_by_key(|node| Some(&node.id) != before.flown.as_ref());
        for node in nodes {
            if node.owner.is_some() && !self.hidden.contains(&node.id) {
                continue;
            }
            let changes = self.book.claim(&node.id, node.to.as_deref(), None);
            let info = node.surface.unwrap_or_default();
            let label = info.app_id.or(info.title).unwrap_or_default();
            let adopt = &mut |construct: &mut Self, id: &str| {
                construct.adopt(id, &label, before.places.get(id), Hold::Own, true)
            };
            self.settle(changes, adopt)?;
        }
        let Some(window) = before.flown.as_deref().filter(|_| !self.in_a_face()) else {
            return Ok(());
        };
        self.fly_into_window(window)?;
        self.land_now()
    }

    /// A pane waits for its plugin or its window manager.
    fn waits_for_plugins(&self) -> bool {
        self.waiting.iter().any(|w| w.pane.kind != Kind::Program)
    }

    /// How long the construct sleeps when nothing happens: until its next
    /// frame or its next deadline.
    pub(crate) fn wait(&self) -> Duration {
        let wait = if self.glide.is_some()
            || self.stride.is_some()
            || self.effects.animating()
            || !self.lifts.is_empty()
            || self.cube_turns()
            || self.cylinders_move()
            || self.theme_fade.is_some()
            || !self.comes.is_empty()
        {
            self.next_frame_in()
        } else if self.waits_for_plugins() {
            RETRY
        } else {
            Duration::from_secs(3600)
        };
        (self.cube_deadline().into_iter())
            .chain(self.lifts.values().filter(|l| !l.lands).map(|lift| {
                let next = Instant::now() + self.next_frame_in();
                chora_kit::clock::real(lift.until()).max(next)
            }))
            .chain(self.hint_deadline())
            .chain(self.rests.deadline())
            .chain(self.hints.goes.map(chora_kit::clock::real))
            .chain((self.rising()).then(|| Instant::now() + self.next_frame_in()))
            .chain(self.doors.deadline())
            .chain(self.label_deadline().map(chora_kit::clock::real))
            .fold(wait, |wait, t| {
                wait.min(t.saturating_duration_since(Instant::now()))
            })
    }

    /// The time to the next frame of the animations. A frame shows
    /// nothing new while a recording holds the clock: the next step draws.
    fn next_frame_in(&self) -> Duration {
        let Some((real, clock)) = self.framed else {
            return Duration::ZERO;
        };
        if chora_kit::clock::held() && chora_kit::clock::now() == clock {
            return FRAME;
        }
        FRAME.saturating_sub(real.elapsed())
    }

    /// Handles events; during a glide, frames come every 16 ms.
    pub(crate) fn serve(&mut self) -> Result<(), ClientError> {
        loop {
            let plugins = self.waits_for_plugins();
            let wait = self.wait();
            match self.rt.conn.next_event_timeout(wait)? {
                Some(event) => runtime::dispatch(self, event)?,
                None if plugins => self.retry_plugins()?,
                None => {}
            }
            self.after_event()?;
        }
    }

    /// What follows each event, and each wait without one. An animation
    /// draws one frame in 16 ms and no more, however many events come: the
    /// desktops of a new cube send hundreds as they start, and with a
    /// frame for each of them the construct answered nobody for 10 s.
    pub(crate) fn after_event(&mut self) -> Result<(), ClientError> {
        self.tick()?;
        self.check_cube()?;
        self.keys_to_the_face()?;
        self.watch_comers()?;
        self.overview_follows()?;
        self.sheets_follow()?;
        if self.next_frame_in().is_zero() {
            self.moving_frame()?;
        }
        self.follow_the_wish()?;
        self.recolour()?;
        self.draw_hints()
    }

    /// One frame of all that moves: the lifts, a pane that the pointer
    /// holds and the animations. A step of a recording draws it too, before
    /// it answers, so that the picture of the step shows it.
    pub(crate) fn moving_frame(&mut self) -> Result<(), ClientError> {
        self.lifted()?;
        self.hold_pane()?;
        self.animation_frame()?;
        self.framed = Some((Instant::now(), chora_kit::clock::now()));
        Ok(())
    }

    /// One frame of the glide of the camera, of the wobbles and of the
    /// turn of the cube.
    pub(crate) fn animation_frame(&mut self) -> Result<(), ClientError> {
        if self.stride.is_some() {
            self.step_stride()?;
        }
        if self.glide.is_some() {
            self.step_glide()?;
        }
        if self.effects.animating() {
            self.wobble_frame()?;
        }
        if self.cube_turns() {
            self.step_cube()?;
        }
        if self.cylinders_move() {
            self.step_cylinders()?;
        }
        if self.theme_fade.is_some() {
            self.fade_frame()?;
        }
        if !self.comes.is_empty() {
            self.step_comes()?;
        }
        self.recolour()
    }

    /// Loads a construct (F18). An overlay takes the output now; a
    /// flavor keeps the windows that it has as panes, and an overlay the
    /// windows that it owns, which were given to it: no window gets lost.
    /// The other panes of the construct before go.
    pub(crate) fn load(&mut self, name: &str, file: file::File) -> Result<(), ClientError> {
        if self.flown.is_some() {
            self.fly_out()?;
        }
        self.close_list()?;
        self.overview = None;
        if self.overlay && !self.active {
            self.focus_before = self.focused_surface()?;
        }
        self.glide = None;
        self.stride = None;
        let overlay = self.overlay;
        let (kept, gone): (Vec<Pane>, Vec<Pane>) = std::mem::take(&mut self.panes)
            .into_iter()
            .partition(|p| p.window().is_some() && (p.attached || !overlay));
        let windows = kept.len();
        self.panes = kept;
        let mut commands: Vec<Command> = gone.iter().flat_map(Pane::remove).collect();
        commands.extend(self.drop_cylinders());
        self.rt.conn.apply(commands)?;
        self.end_managers();
        self.active = true;
        self.waiting.clear();
        self.build()?;
        self.radius = file.radius;
        self.pose = file.camera;
        self.current = Some(name.into());
        let ringed = !file.cylinders.is_empty();
        self.load_cylinders(file.cylinders)?;
        for mut pane in file.panes {
            pane.placed |= ringed && pane.at.is_some();
            match pane.kind {
                Kind::Note => self.show_note(&pane)?,
                Kind::Program => {
                    let mint = self.rt.conn.activation_token();
                    let command = pane.command.as_deref().unwrap_or_default();
                    let token = chora_kit::launch::start(command, mint.as_deref()).map(|(t, _)| t);
                    self.waiting.push(Waiting::new(token, pane));
                }
                Kind::Plugin => {
                    if let Some(pane) = self.show_plugin(pane)? {
                        self.waiting.push(Waiting::new(None, pane));
                    }
                }
                Kind::Manager => {
                    if let Some(pane) = self.show_manager(pane)? {
                        self.waiting.push(Waiting::new(None, pane));
                    }
                }
            }
        }
        self.leave_the_seats(windows)?;
        self.frame()
    }

    /// Gives the output back (F20, F31): the space goes, and the keyboard
    /// goes back to the window that had it, through its owner (D31). The
    /// windows stay with their owner, which the construct never changed.
    pub(crate) fn leave(&mut self) -> Result<(), ClientError> {
        if !self.active {
            return Ok(());
        }
        self.close_cube()?;
        self.end_managers();
        self.rt.conn.apply(vec![
            Command::FocusNode { node: None },
            Command::Remove {
                id: NAME.into(),
                to: None,
            },
        ])?;
        if let Some(surface) = self.focus_before.take() {
            self.rt.conn.try_apply(vec![focus::give(surface)])?;
        }
        self.list = None;
        self.labels.clear();
        #[allow(
            clippy::disallowed_methods,
            reason = "leaving lets every binding go and grabs none after it"
        )]
        self.rt.ungrab_all()?;
        self.active = false;
        self.current = None;
        self.radius = None;
        self.panes.clear();
        self.cylinders.clear();
        self.waiting.clear();
        self.sent = None;
        self.glow = None;
        self.backs.clear();
        self.flown = None;
        self.overview = None;
        self.glide = None;
        self.stride = None;
        self.moving = None;
        self.drag = None;
        Ok(())
    }

    /// Shows a plugin pane through the node that its plugin tags
    /// `meta:pane=SCENE`; answers the pane back when the node is missing.
    pub(crate) fn show_plugin(&mut self, file: PaneFile) -> Result<Option<PaneFile>, ClientError> {
        let (Some(plugin), Some(scene)) = (file.plugin.clone(), file.scene.clone()) else {
            return Ok(None);
        };
        let nodes = (self.rt.conn).query(&format!("owner:{plugin} meta:pane={scene}"))?;
        let Some(node) = nodes.iter().find(|n| n.id == plugin).or(nodes.first()) else {
            return Ok(Some(file));
        };
        let size = (file.size)
            .or(node.props.size)
            .unwrap_or([self.lens.w, self.lens.h]);
        let at = self.place(file.at, size, true).unwrap_or_default();
        let pane = Pane {
            name: self.label(&scene),
            source: node.id.clone(),
            content: Content::Plugin { plugin, scene },
            at,
            yaw: self.yaw_at(Some(&file), at),
            size,
            taken: false,
            attached: false,
            placed: file.placed,
        };
        self.rt.conn.apply(self.pane_nodes(&pane))?;
        self.panes.push(pane);
        let i = self.panes.len() - 1;
        if file.seat.is_none() || !self.seat_new(i, Some(&file))? {
            self.make_room(i, None)?;
        }
        Ok(None)
    }

    /// Shows the manager pane of a file; answers the pane back while a
    /// client of that name still runs, as the manager of the construct
    /// before, which ends. A pane whose manager the setting `managers`
    /// lacks goes, with one message.
    pub(crate) fn show_manager(&mut self, file: PaneFile) -> Result<Option<PaneFile>, ClientError> {
        let manager = file.manager.clone().unwrap_or_default();
        if let Some(reason) = super::wm::unknown_manager(&self.settings.value.managers, &manager) {
            crate::log::log_warn!("chora-construct: the pane of {manager} goes: {reason}");
            return Ok(None);
        }
        match self.open_manager(&manager, None, Some(&file)) {
            Ok(_) => Ok(None),
            Err(ClientError::Rpc(err)) if err.code == super::RpcError::REJECTED => {
                crate::log::log_warn!(
                    "chora-construct: the pane of {manager} waits: {}",
                    err.message
                );
                Ok(Some(file))
            }
            Err(err) => Err(err),
        }
    }

    /// Looks again for the nodes of the plugin panes that wait, and for
    /// the window managers of the manager panes that wait.
    pub(crate) fn retry_plugins(&mut self) -> Result<(), ClientError> {
        let (plugins, programs): (Vec<Waiting>, Vec<Waiting>) = std::mem::take(&mut self.waiting)
            .into_iter()
            .partition(|w| w.pane.kind != Kind::Program);
        self.waiting = programs;
        let mut shown = false;
        for waiting in plugins {
            let Waiting { pane, .. } = waiting;
            let left = if pane.kind == Kind::Manager {
                self.show_manager(pane)?
            } else {
                self.show_plugin(pane)?
            };
            match left {
                Some(pane) => self.waiting.push(Waiting { pane, ..waiting }),
                None => shown = true,
            }
        }
        if shown { self.frame() } else { Ok(()) }
    }

    /// The construct as a file: the camera, the radius, the cylinders, the
    /// panes and the plugin panes that wait.
    pub(crate) fn snapshot(&self) -> file::File {
        let camera = self.stand();
        let waits = |file: &PaneFile| {
            let mut file = file.clone();
            file.seat.take_if(|seat| self.seat_in_file(seat).is_none());
            file
        };
        let panes = (self.panes.iter().filter_map(|pane| self.pane_file(pane)))
            .chain(self.waiting.iter().filter_map(Waiting::file).map(waits))
            .collect();
        file::File {
            camera,
            radius: self.radius,
            panes,
            cylinders: self.cylinder_files(),
        }
    }

    /// The pane as a file has it: one on a seat names the seat, which says
    /// where it stands, and has its size off the cylinder.
    fn pane_file(&self, pane: &Pane) -> Option<PaneFile> {
        let file = pane.file()?;
        let Some((seat, was)) = self.seat_file(&pane.name) else {
            return Some(file);
        };
        Some(PaneFile {
            seat: Some(seat),
            at: None,
            yaw: None,
            size: Some(was),
            placed: true,
            ..file
        })
    }

    /// The answer of `construct.list`: the files, the loaded construct
    /// and its panes with their labels.
    pub(crate) fn list(&self) -> Value {
        let panes: Vec<Value> = (self.panes.iter())
            .map(|p| {
                let mut v = json!({"name": p.name, "at": p.at, "yaw": p.yaw, "size": p.size});
                if let Some(surface) = p.window() {
                    v["surface"] = json!(surface);
                    v["taken"] = json!(p.taken);
                }
                match &p.content {
                    Content::Window { command } => {
                        v["kind"] = json!("program");
                        v["command"] = json!(command);
                    }
                    Content::Plugin { plugin, scene } => {
                        v["kind"] = json!("plugin");
                        v["plugin"] = json!(plugin);
                        v["scene"] = json!(scene);
                    }
                    Content::Note { title, text } => {
                        v["kind"] = json!("note");
                        v["title"] = json!(title);
                        v["text"] = json!(text);
                    }
                    Content::Manager { manager } => {
                        v["kind"] = json!("manager");
                        v["manager"] = json!(manager);
                        v["output"] = json!(self.manager_output(manager));
                    }
                }
                v
            })
            .collect();
        let waiting: Vec<&PaneFile> = self.waiting.iter().map(|w| &w.pane).collect();
        json!({
            "constructs": file::dir().map(|d| file::list(&d)).unwrap_or_default(),
            "current": self.current,
            "overlay": self.overlay,
            "shown": self.active,
            "camera": self.pose,
            "panes": panes,
            "cylinders": self.cylinder_list(),
            "waiting": waiting,
        })
    }
}
