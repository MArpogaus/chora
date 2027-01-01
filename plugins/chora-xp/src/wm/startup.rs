//! Starting the window manager: connecting, adopting the windows, creating the scene and the outputs.

use chora_kit::{
    part::Host,
    wm::{Book, Created, focus::held_by_another_look},
};

use super::windows::cube_off_of;
use super::{
    ClientError, Command, Config, DESKTOPS, EVENTS, Effects, ExportMethod, HashMap, Instant, KEYS,
    KeyAction, Launches, METHODS, Mixer, NAME, NodeKind, OutputInfo, PropsUpdate, ROOT, Rect,
    RpcError, Runtime, Screen, Screens, Sound, Theme, WINDOWS, Wm, apps, decoration, desk,
    desk::Desktop, desk_id, float, give, grab_keys, grab_keys_of, hosted::CubeKeys, move_method,
    panel, panel::Panel, settings, window, without_reserve,
};
use chora_draw::fade::Fade;

/// The programs that draw a part of the look.
pub(super) struct Parts {
    desk: Host<chora_desk::talk::State>,
    panel: Host<chora_panel::talk::State>,
}

/// The book of xp. One of certain screens lets its windows go when the last
/// of them goes, so that another look shows them; one on the faces of a cube
/// keeps them, as it goes to the screens when its host ends.
fn book(rt: &mut Runtime<KeyAction>) -> Result<Book, ClientError> {
    let outputs = rt.outputs()?;
    let screens = rt.filters() && !cube_off_of(outputs.iter().map(|o| o.is_virtual == Some(true)));
    let mut book = Book::new(NAME, screens).with_groups(decoration::GROUP);
    for output in &outputs {
        book.set_output(&output.name);
    }
    Ok(book)
}

impl Parts {
    /// The programs with the pictures of a theme.
    fn of(theme: &Theme) -> Self {
        let theme = theme.path("").to_string_lossy().into_owned();
        let args = ["--theme", &theme, "--family", crate::sheets::FAMILY];
        let ((desk, desk_name), (panel, panel_name)) = (desk::PROGRAM, panel::PROGRAM);
        Self {
            desk: Host::of(NAME, desk, desk_name, &args),
            panel: Host::of(NAME, panel, panel_name, &args),
        }
    }

    /// No program, for a test of xp alone.
    #[cfg(test)]
    pub(super) fn none() -> Self {
        Self {
            desk: Host::alone(NAME, desk::PROGRAM.0),
            panel: Host::alone(NAME, panel::PROGRAM.0),
        }
    }
}

impl Wm {
    /// Connects, creates the scene of the plugin and adopts the windows
    /// that have no owner. `outputs` are the names of `--output`.
    pub fn start(
        outputs: Vec<String>,
        theme: Theme,
        settings: settings::File<Config>,
        slow: f64,
    ) -> Result<Self, ClientError> {
        let parts = Parts::of(&theme);
        let rt = Runtime::connect(NAME, outputs)?;
        Self::start_on(rt, parts, theme, settings, slow)
    }

    /// As [`Self::start`], on a runtime that is connected already.
    #[allow(clippy::too_many_lines, reason = "one line per field of the plugin")]
    pub(super) fn start_on(
        mut rt: Runtime<KeyAction>,
        parts: Parts,
        theme: Theme,
        settings: settings::File<Config>,
        slow: f64,
    ) -> Result<Self, ClientError> {
        let book = book(&mut rt)?;
        let mut methods = METHODS.map(ExportMethod::from).to_vec();
        methods.push(give::method());
        methods.push(move_method());
        methods.push(chora_kit::float::method());
        methods.push(chora_kit::switch::method());
        methods.push(chora_kit::runtime::state_method());
        methods.push(chora_kit::clock::method());
        methods.extend(chora_kit::screencast::methods());
        methods.extend(settings::File::<Config>::methods());
        let config = &settings.value;
        let icons = crate::sheets::icons(&theme);
        let notepad = apps::system_editors(config.editor.as_deref());
        let mut wm = Self {
            rt,
            clock: String::new(),
            desk: Desktop::of(parts.desk),
            panel: Panel::of(parts.panel),
            effects: Effects::new(config.effects, config.common.system.effects),
            taskbar: config.taskbar,
            reserved: HashMap::new(),
            theme,
            icons,
            settings,
            slow,
            windows: Vec::new(),
            opened: Vec::new(),
            over_dialogs: Vec::new(),
            focused: None,
            dropped: None,
            front: 0,
            focus: chora_kit::wm::focus::Focus::default(),
            arrival: super::Arrival::Settled,
            look_ended: None,
            screens: Screens::default(),
            drag: None,
            resize: None,
            last_title: None,
            places: window::Places::default(),
            desktop: 0,
            hover: None,
            pointer_output: None,
            cube_keys: CubeKeys::Own,
            host: None,
            left: None,
            ask_again: None,
            keys_wait: None,
            floats: float::Floats::default(),
            dialog: None,
            open: chora_kit::wm::open::Open::default(),
            leaving: Vec::new(),
            fade: Fade::default(),
            context: None,
            sized: 1.0,
            sys_window: None,
            looks: Vec::new(),
            looks_failed: false,
            last_icon: None,
            panels: Vec::new(),
            away: Vec::new(),
            monitors: chora_kit::wm::lodging::Monitors::default(),
            last_area: None,
            hide_at: None,
            display_tab: 0,
            control_view: super::View::Categories,
            item: None,
            done: false,
            restart: false,
            switcher: None,
            switch_escape: None,
            system_key: None,
            tap: None,
            hidden: Vec::new(),
            cube_grab: None,
            kept: HashMap::new(),
            written: super::restart::Model::default(),
            book,
            launches: Launches::new(),
            notepad,
            volume: None,
            speaker_waits: None,
            helper: chora_kit::helper::Helper::default(),
            mixer: Mixer::new(NAME),
            volume_read: Instant::now(),
        };
        wm.clock = wm.now();
        chora_kit::display::start(&mut wm)?;
        wm.helper.ask(&mut wm.rt.conn);
        let old_root = wm.take_kept()?;
        wm.mixer.refresh();
        wm.rt.announce(&EVENTS, methods)?;
        wm.desk.awaited &= !old_root;
        wm.watch_desktop();
        wm.watch_panel();
        wm.grab_without_claim()?;
        wm.create_scene(old_root)?;
        wm.rt.start_grabs();
        wm.grab()?;
        wm.rt.end_grabs()?;
        wm.refresh_looks();
        wm.adopt_all()?;
        wm.catch_up_outputs()?;
        wm.sync_cube_keys();
        wm.tell_parts();
        Ok(wm)
    }

    /// Lays out the outputs that changed before the subscription, which
    /// sent no event for it.
    /// A window whose screen came back meanwhile goes home.
    pub(super) fn catch_up_outputs(&mut self) -> Result<(), ClientError> {
        let stale: Vec<OutputInfo> = (self.outputs().into_iter())
            .filter(|o| self.screens.iter().any(|s| s.is_stale(o)))
            .collect();
        for output in &stale {
            let commands = self.output_changed(output);
            self.apply(commands)?;
        }
        for name in self.screens.names() {
            let commands = self.bring_home(&name);
            self.apply(commands)?;
        }
        Ok(())
    }

    /// Adopts the surfaces without an owner, as at a start, in their order
    /// before a restart. Only a window of the current desktop gets the
    /// focus. Without a window, on virtual outputs only, the keyboard stays
    /// where it is: the client that shows the outputs has it, and the
    /// person did nothing here yet. So it does when xp joins a session
    /// where another look holds a claim (ti-38): the person is in that
    /// look. The desktop then shows as not focused and the system key
    /// stays free. And so does an xp that starts again on a screen while the
    /// person types into another look.
    pub(super) fn adopt_all(&mut self) -> Result<(), ClientError> {
        let elsewhere = !self.cube_off() && held_by_another_look(&mut self.rt.conn, NAME)?;
        if elsewhere {
            self.arrival = super::Arrival::Returns;
        }
        let mut nodes: Vec<chora_scene::Node> = self
            .rt
            .conn
            .query("kind:surface")?
            .into_iter()
            .filter(|n| n.owner.is_none())
            .collect();
        nodes.sort_by_key(|n| self.kept.get(&n.id).map_or(usize::MAX, |k| k.z));
        let mut opened = Vec::new();
        for node in nodes {
            let kept_at = self.kept.get(&node.id).map(|k| k.opened);
            let info = node.surface.clone().unwrap_or_default();
            let facts = Created {
                surface: node.id.clone(),
                app_id: info.app_id,
                title: info.title,
                to: node.to.clone(),
                pid: None,
                token: None,
                asked: false,
                pressed: None,
                parent: self.kept.get(&node.id).and_then(|k| k.parent.clone()),
                fixed: info.fixed,
            };
            let changes = self.book.claim(&node.id, node.to.as_deref(), None);
            self.settle(changes, Some(&facts))?;
            if let Some(place) = kept_at.filter(|_| self.book.has(&node.id)) {
                self.book.keep(&node.id);
                opened.push((place, node.id));
            }
        }
        opened.sort_by_key(|(place, _)| *place);
        let kept: Vec<String> = opened.into_iter().map(|(_, id)| id).collect();
        self.opened.retain(|s| !kept.contains(s));
        self.opened.splice(0..0, kept);
        let top = self.topmost_except("");
        let empty = self.opened.is_empty();
        if elsewhere || empty && !self.cube_off() && !self.claims_of_others()?.is_empty() {
            self.arrival = super::Arrival::Joined;
        }
        let commands = if self.joined() || empty && self.cube_off() {
            self.grab_system_key(false);
            self.desk.focused = false;
            Vec::new()
        } else {
            self.focus(top.as_deref())
        };
        self.apply(commands)
    }

    /// Whether xp joined beside another look and has had no keys since.
    pub(super) fn joined(&self) -> bool {
        self.arrival == super::Arrival::Joined
    }

    /// Whether the smallest claim at a point of the scene is one of another
    /// look, as the core chooses a look for a press (D55).
    pub(super) fn claim_of_another_look(&mut self, point: [f64; 2]) -> bool {
        let Ok(groups) = self.rt.conn.query("kind:group") else {
            return false;
        };
        chora_scene::claimant_at(&groups, point, |_| true).is_some_and(|owner| owner != NAME)
    }

    /// The client `name` went. The core keeps the claim of a look for its
    /// grace time, so xp asks again ([`Self::tick`]) until that claim ends
    /// or the look is back. When no look but xp holds a claim then, and xp
    /// joined beside that look or nobody has the keyboard, xp takes it
    /// (ti-43, api.md "Window managers").
    pub(super) fn look_gone(&mut self, name: &str) -> Vec<Command> {
        let Ok(looks) = self.claims_of_others() else {
            return Vec::new();
        };
        if looks.iter().any(|look| look == name) {
            self.look_ended = Some(name.into());
            return Vec::new();
        }
        let ended = self.look_ended.take_if(|look| look == name).is_some();
        let nobody = self.focus.core().is_none() && !self.own_node() && !self.node_away();
        if !looks.is_empty() || !(self.joined() || ended && nobody) {
            return Vec::new();
        }
        self.arrival = super::Arrival::Settled;
        let mut commands = self.focus(self.topmost_except("").as_deref());
        commands.push(self.desktop_keys());
        commands
    }

    /// The looks other than xp that hold a claim.
    fn claims_of_others(&mut self) -> Result<Vec<String>, ClientError> {
        let groups = self.rt.conn.query("kind:group")?;
        Ok((groups.into_iter())
            .filter(|n| n.props.claim.is_some())
            .filter_map(|n| n.owner.filter(|o| o != NAME))
            .collect())
    }

    /// The root of the plugin, which holds the claim, and its groups: the
    /// keyboard, the windows and the dialogs, and the root of the menus.
    fn roots() -> Vec<Command> {
        let group = |id: &str, parent: &str| Command::Create {
            id: id.into(),
            kind: NodeKind::Group,
            parent: parent.into(),
            props: PropsUpdate::default(),
        };
        let mut commands = vec![group(NAME, ROOT)];
        commands.extend([KEYS, WINDOWS].map(|id| group(id, NAME)));
        commands.push(panel::menus());
        commands
    }

    /// Builds the scene: the groups and the screens, in one transaction. It fails if another instance runs. The root group that a restart kept goes in the
    /// same transaction, so that the plugin holds a claim throughout and
    /// the surfaces reserved for it stay so (D55).
    pub(super) fn create_scene(&mut self, old_root: bool) -> Result<(), ClientError> {
        let outputs: Vec<OutputInfo> = (self.rt.outputs()?.into_iter())
            .map(|o| without_reserve(&self.reserved, o))
            .collect();
        self.sized = self.zoom();
        let scale = self.picture_scale(&outputs);
        self.theme.set_scale(scale);
        let mut commands: Vec<Command> = old_root
            .then(|| Command::Remove {
                id: NAME.into(),
                to: None,
            })
            .into_iter()
            .collect();
        commands.extend(Self::roots());
        commands.extend((self.sized > 1.0).then(|| self.sized_menus()));
        for desktop in 0..DESKTOPS {
            commands.push(Command::Create {
                id: desk_id(desktop),
                kind: NodeKind::Group,
                parent: WINDOWS.into(),
                props: PropsUpdate::default(),
            });
            if desktop != self.desktop {
                commands.push(Command::Update {
                    id: desk_id(desktop),
                    props: PropsUpdate {
                        visible: Some(false),
                        ..PropsUpdate::default()
                    },
                });
            }
        }
        self.meet_monitors();
        for output in &outputs {
            self.add_output(output);
        }
        commands.extend(self.claim());
        match self.try_apply(commands)? {
            None => {
                self.reserve_bars();
                self.play(Sound::Logon);
                Ok(())
            }
            Some(err) => Err(ClientError::Rpc(err)),
        }
    }

    pub(super) fn add_output(&mut self, output: &OutputInfo) {
        let screen = Screen::new(output, self.bar_edge(output.layout_area()));
        self.screens.push(screen);
    }

    /// Tells the desktop and the panel what changed for them, and the nodes
    /// what a next instance needs.
    pub fn tell_parts(&mut self) {
        self.keep_model();
        self.tell_desktop();
        self.tell_panel();
        self.tell_covered();
    }

    /// Whether a part waits for a change that the core refused: it takes so
    /// many events of a client in a second.
    #[must_use]
    pub fn parts_behind(&self) -> bool {
        self.desktop_behind() || self.panel_behind() || self.panel.covered_told.is_none()
    }

    /// Ends the parts, with their nodes unless xp starts again.
    pub fn end_parts(&mut self) {
        self.end_desktop(!self.restart);
        self.end_panel(!self.restart);
    }

    /// Grabs the keys that need no claim, before the scene exists: a chord
    /// that comes while the nodes stand and no key is held has no holder,
    /// and the core drops it (sh-44). The pointer buttons and the media
    /// keys wait for the claim of the scene, which [`Self::grab`] grabs, and
    /// so does the swallow: a window manager that starts beside xp says that
    /// it swallows before xp hears it, and xp would keep its chords. The cube keys
    /// follow the outputs, as they do once the bars stand (`wanted_keys`).
    pub(super) fn grab_without_claim(&mut self) -> Result<(), ClientError> {
        let outputs = self.rt.outputs()?;
        let off = cube_off_of(outputs.iter().map(|o| o.is_virtual == Some(true)));
        let cube = if off { CubeKeys::Flat } else { CubeKeys::Own };
        self.cube_keys = cube;
        self.rt.give_keys(Some(|to| {
            KeyAction::System(chora_kit::actions::System::Give(to.into()))
        }));
        grab_keys_of(
            &mut self.rt,
            &self.settings.value.common.bindings,
            cube,
            |key| !chora_kit::runtime::needs_claim(key),
            false,
        )?;
        self.rt
            .accept_injected(self.settings.value.common.test_accept_injected_keys);
        self.rt.grab_give_keys()
    }

    pub(super) fn grab(&mut self) -> Result<(), ClientError> {
        let cube = self.wanted_keys();
        self.cube_keys = cube;
        self.rt.give_keys(Some(|to| {
            KeyAction::System(chora_kit::actions::System::Give(to.into()))
        }));
        grab_keys(&mut self.rt, &self.settings.value.common.bindings, cube)?;
        self.rt
            .accept_injected(self.settings.value.common.test_accept_injected_keys);
        self.rt.grab_give_keys()
    }

    /// Applies a transaction, with the logical sizes of the pictures.
    pub(super) fn apply(&mut self, mut commands: Vec<Command>) -> Result<(), ClientError> {
        let floated = self.sync_floats(&mut commands);
        self.whole_pixels(&mut commands);
        self.theme.size_images(&mut commands);
        self.rt.conn.apply(commands)?;
        self.tell_floats(floated);
        Ok(())
    }

    /// The menus and the dialogs, with what is in them, stand on whole
    /// pixels. A window with its frame stays where the person put it.
    fn whole_pixels(&self, commands: &mut [Command]) {
        let outputs: Vec<Rect> = self.screens.iter().map(Screen::whole).collect();
        self.theme.whole_pixels(commands, &outputs, |id| {
            decoration::surface_of(id).is_some()
                || decoration::Part::of(id).is_some()
                || self.index(id).is_some()
        });
    }

    /// Applies a transaction, as [`Self::apply`], and returns the error of
    /// the core.
    pub(super) fn try_apply(
        &mut self,
        mut commands: Vec<Command>,
    ) -> Result<Option<RpcError>, ClientError> {
        self.theme.size_images(&mut commands);
        self.rt.conn.try_apply(commands)
    }

    /// Renders the shown pictures again when the largest scale of the
    /// outputs changes, so that they stay sharp. Its commands go before
    /// those of the change, so that the new pictures of the change win.
    pub(super) fn rescale(&mut self) -> Result<Vec<Command>, ClientError> {
        let outputs = self.outputs();
        let scale = self.picture_scale(&outputs);
        if !self.theme.set_scale(scale) {
            return Ok(Vec::new());
        }
        let mut commands = Vec::new();
        for node in self.rt.conn.query(&format!("owner:{NAME} kind:image"))? {
            let props = &node.props;
            let Some((image, size)) = props.image.as_deref().and_then(|p| self.theme.rerender(p))
            else {
                continue;
            };
            commands.push(Command::Update {
                id: node.id,
                props: PropsUpdate {
                    image: Some(image),
                    size: props.size.is_none().then_some(size),
                    ..PropsUpdate::default()
                },
            });
        }
        Ok(commands)
    }
}

#[cfg(test)]
mod tests {
    use chora_kit::{runtime::Plugin as _, testing::FakeCore};
    use chora_scene::{Command, Event, NodeKind, PropsUpdate, ROOT};

    use super::super::{Arrival, Wm, tests::wm_on_kit_core};

    /// A look named `mc` that holds a claim, on a core that selects.
    fn core_with_look(look: bool) -> FakeCore {
        let core = FakeCore::start().selecting();
        if look {
            core.connect("mc")
                .apply(vec![Command::Create {
                    id: "mc".into(),
                    kind: NodeKind::Group,
                    parent: ROOT.into(),
                    props: PropsUpdate {
                        claim: Some(Some([900.0, 0.0, 300.0, 300.0])),
                        ..PropsUpdate::default()
                    },
                }])
                .unwrap();
        }
        core
    }

    /// The look `mc` goes: its claim leaves the scene, then the core says so.
    fn look_leaves(core: &FakeCore, wm: &mut Wm) {
        claim_ends(core);
        wm.event(Event::ClientDisconnected { name: "mc".into() })
            .unwrap();
    }

    /// The claim of the look `mc` leaves the scene, as when its grace time
    /// ends: the core tells no client.
    fn claim_ends(core: &FakeCore) {
        let gone = Command::Remove {
            id: "mc".into(),
            to: None,
        };
        core.connect("mc").apply(vec![gone]).unwrap();
    }

    /// xp subscribes before its first grab (rss-8): the core sends no
    /// event to a connection without a subscription, so a grab refused
    /// before it would never hear `input.ungrabbed`, and a window manager
    /// that joined then would never be heard.
    #[test]
    fn xp_subscribes_before_it_grabs() {
        let core = core_with_look(false);
        let calls = core.record(|method, _| {
            let subscribe = method.starts_with("events.") && method.ends_with("subscribe");
            (subscribe || method == "input.grab").then(|| method.to_owned())
        });
        let _wm = wm_on_kit_core(&core, "subscribes-first");
        let calls = calls.lock().unwrap().clone();
        let subscribe = calls.iter().position(|m| m.starts_with("events."));
        let grab = calls.iter().position(|m| m == "input.grab");
        assert!(grab.is_some(), "xp grabs: {calls:?}");
        assert!(
            subscribe.is_some() && subscribe < grab,
            "rss-8: xp grabs before it subscribes: {:?}",
            &calls[..calls.len().min(3)]
        );
    }

    /// A chord that arrives while the scene stands and no key is held has
    /// no holder, and the core drops it (sh-44: the gates take the nodes of
    /// xp for the start, and Super+Space went nowhere). So xp holds its
    /// keys before its first node shows.
    #[test]
    fn xp_holds_its_keys_before_its_first_node_exists() {
        let core = core_with_look(false);
        let calls = core.record(|method, params| match method {
            "input.grab" => Some("grab".to_owned()),
            "scene.apply" if params.to_string().contains("\"create\"") => Some("create".to_owned()),
            _ => None,
        });
        let _wm = wm_on_kit_core(&core, "grabs-first");
        let calls = calls.lock().unwrap().clone();
        let grab = calls.iter().position(|m| m == "grab");
        let create = calls.iter().position(|m| m == "create");
        assert!(
            grab.is_some() && create.is_some(),
            "xp grabs and builds: {calls:?}"
        );
        assert!(
            grab < create,
            "sh-44: the first node exists before the first key is held: {:?}",
            &calls[..calls.len().min(4)]
        );
    }

    /// The core grabs a pointer button or a media key only for a client
    /// that holds a claim (D55): xp grabs them once its scene claims, and
    /// the keys that need none before its first node.
    #[test]
    fn xp_grabs_its_buttons_after_its_scene_claims() {
        let core = core_with_look(false);
        let calls = core.record(|method, params| match method {
            "input.grab" => Some(format!("grab {}", params["binding"].as_str().unwrap_or(""))),
            "scene.apply" if params.to_string().contains("\"create\"") => Some("create".to_owned()),
            _ => None,
        });
        let _wm = wm_on_kit_core(&core, "buttons-after-claim");
        let calls = calls.lock().unwrap().clone();
        let create = calls.iter().position(|m| m == "create").unwrap();
        let at = |what: &str| calls.iter().position(|m| m == what);
        assert!(
            at("grab Super+BTN_LEFT") > Some(create),
            "Super+BTN_LEFT before the claim: {calls:?}"
        );
        assert!(
            at("grab Super+space") < Some(create),
            "Super+space after the first node: {calls:?}"
        );
    }

    /// The keys of the cube follow the outputs also before the scene
    /// stands: on virtual outputs alone, which are faces of a cube, xp
    /// never grabs them (xp-faces: no cube on faces).
    #[test]
    fn xp_on_faces_grabs_no_cube_key_before_its_scene() {
        let core = core_with_look(false);
        let mut face = serde_json::to_value(chora_kit::testing::output("face")).unwrap();
        face["virtual"] = serde_json::json!(true);
        core.outputs(serde_json::json!([face]));
        let calls = core.record(|method, params| {
            (method == "input.grab").then(|| params["binding"].as_str().unwrap_or("").to_owned())
        });
        let _wm = wm_on_kit_core(&core, "faces-no-cube");
        let calls = calls.lock().unwrap().clone();
        assert!(calls.iter().any(|b| b == "Super+space"), "{calls:?}");
        for cube in ["Ctrl+Alt+Left", "Ctrl+Alt+Shift+Right", "Super+BTN_LEFT"] {
            assert!(
                !calls.iter().any(|b| b == cube),
                "{cube} on a face: {calls:?}"
            );
        }
    }

    /// The swallow of the chords that no binding uses waits for the scene:
    /// a window manager that starts beside xp (the construct starts two
    /// panes at once) says that it swallows, and xp, which has not heard it
    /// yet, would keep every chord that the other binds (pane-keys: Super+Return
    /// went to nobody).
    #[test]
    fn xp_swallows_after_its_scene_stands() {
        let core = core_with_look(false);
        let calls = core.record(|method, params| match method {
            "input.grab" => Some(format!("grab {}", params["binding"].as_str().unwrap_or(""))),
            "scene.apply" if params.to_string().contains("\"create\"") => Some("create".to_owned()),
            _ => None,
        });
        let _wm = wm_on_kit_core(&core, "swallow-after-scene");
        let calls = calls.lock().unwrap().clone();
        let create = calls.iter().position(|m| m == "create").unwrap();
        let at = |what: &str| calls.iter().position(|m| m == what);
        assert!(at("grab Super+space") < Some(create), "{calls:?}");
        assert!(
            at("grab Alt+Shift+Super+q") > Some(create),
            "a chord that no binding uses is swallowed before the first node: {:?}",
            &calls[..calls.len().min(4)]
        );
    }

    /// rfxr1-3: outputs that turn into faces between the early grab and the
    /// late one leave no cube key held: the late grab lets go of what the
    /// early one took and the scene no longer asks for.
    #[test]
    fn xp_lets_go_the_early_cube_keys_of_outputs_that_turn_into_faces() {
        let core = core_with_look(false);
        let screen = serde_json::to_value(chora_kit::testing::output("face")).unwrap();
        let mut face = screen.clone();
        face["virtual"] = serde_json::json!(true);
        let grabbed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let seen = std::sync::Arc::clone(&grabbed);
        core.respond(move |method, _| {
            if method == "input.grab" {
                seen.store(true, std::sync::atomic::Ordering::SeqCst);
            }
            None
        });
        core.outputs_by(move || {
            let turned = grabbed.load(std::sync::atomic::Ordering::SeqCst);
            serde_json::json!([if turned { &face } else { &screen }])
        });
        let _wm = wm_on_kit_core(&core, "faces-after-early-grab");
        let model = core.model();
        let model = model.lock().unwrap();
        let held = |b: &str| {
            model.grabs.iter().filter(|g| *g == b).count()
                > model.ungrabs.iter().filter(|g| *g == b).count()
        };
        assert!(held("Super+space"), "{:?}", model.grabs);
        assert!(
            !held("Ctrl+Alt+Left"),
            "the early cube key is held on faces ({} ungrabs)",
            model.ungrabs.len()
        );
    }

    #[test]
    fn arrival_starting_alone_is_settled() {
        let core = core_with_look(false);
        let wm = wm_on_kit_core(&core, "arrival-alone");
        assert_eq!(wm.arrival, Arrival::Settled);
        assert!(!wm.joined());
    }

    #[test]
    fn arrival_joining_a_look_with_a_claim_is_joined() {
        let core = core_with_look(true);
        let wm = wm_on_kit_core(&core, "arrival-join");
        assert_eq!(wm.arrival, Arrival::Joined);
        assert!(wm.joined());
    }

    /// api.md "Window managers": xp holds the keyboard when no other look
    /// holds a claim (ti-43).
    #[test]
    fn arrival_other_look_leaves_settles() {
        let core = core_with_look(true);
        let mut wm = wm_on_kit_core(&core, "arrival-leaves");
        assert_eq!(wm.arrival, Arrival::Joined);
        look_leaves(&core, &mut wm);
        assert_eq!(wm.arrival, Arrival::Settled);
        assert_eq!(wm.state().unwrap()["focus"]["holder"], "xp");
    }

    /// The core tells the end of a look at once and keeps its claim for the
    /// grace time: xp then has the keyboard when the claim ends, and leaves
    /// it alone until then, as the look may come back.
    #[test]
    fn a_look_whose_claim_stands_for_the_grace_time_leaves_xp_the_keys() {
        let core = core_with_look(true);
        let mut wm = wm_on_kit_core(&core, "arrival-grace");
        wm.event(Event::ClientDisconnected { name: "mc".into() })
            .unwrap();
        wm.tick().unwrap();
        assert!(wm.joined(), "the look may come back");
        claim_ends(&core);
        wm.tick().unwrap();
        assert_eq!(wm.arrival, Arrival::Settled);
        assert_eq!(wm.state().unwrap()["focus"]["holder"], "xp");
    }

    /// The same for a person who had clicked the empty screen of that look:
    /// nobody has the keys, and the window of xp gets them.
    #[test]
    fn the_keys_come_back_from_a_look_that_ended() {
        let core = core_with_look(true);
        let mut wm = wm_on_kit_core(&core, "keys-back");
        wm.desktop_pressed(super::super::LEFT_BUTTON, [5.0, 5.0], None);
        assert_eq!(wm.arrival, Arrival::Settled);
        let mut window = crate::window::Window::new("s1", None, None);
        window.shown = true;
        wm.windows.push(window);
        wm.book.keep("s1");
        wm.event(chora_kit::testing::focus_changed(None)).unwrap();
        wm.event(Event::ClientDisconnected { name: "mc".into() })
            .unwrap();
        claim_ends(&core);
        wm.tick().unwrap();
        let state = wm.state().unwrap();
        assert_eq!(state["focus"]["surface"], "s1");
    }

    #[test]
    fn arrival_a_client_that_holds_no_claim_leaving_keeps_joined() {
        let core = core_with_look(true);
        let mut wm = wm_on_kit_core(&core, "arrival-other-client");
        wm.event(Event::ClientDisconnected {
            name: "other".into(),
        })
        .unwrap();
        assert_eq!(wm.arrival, Arrival::Joined);
    }

    #[test]
    fn arrival_click_on_the_free_desktop_settles() {
        let core = core_with_look(true);
        let mut wm = wm_on_kit_core(&core, "arrival-click");
        let (takes, _) = wm.desktop_pressed(super::super::LEFT_BUTTON, [1000.0, 100.0], None);
        assert!(!takes && wm.joined(), "a click in the claim of the look");
        wm.desktop_pressed(super::super::LEFT_BUTTON, [5.0, 5.0], None);
        assert_eq!(wm.arrival, Arrival::Settled);
    }
}
