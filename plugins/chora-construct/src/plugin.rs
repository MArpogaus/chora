//! The `Plugin` implementation: events, methods and settings of the
//! construct.

use chora_kit::cube;

use super::{
    ClientError, Construct, Entry, Event, FLY_MS, Fly, Give, GlideTo, Grab, ManagerPane, MovePane,
    Named, OpenCube, Plugin, Pose, ResizePane, RpcError, Runtime, Store, Value, file, give, json,
    moved, runtime,
};

impl Plugin for Construct {
    type Action = Grab;

    fn runtime(&mut self) -> &mut Runtime<Grab> {
        &mut self.rt
    }

    /// An event, and a regrab when it changed whether the window of a
    /// pane has the keyboard (`keys_with_pane`): a press on a pane in the
    /// walk, a `focus.changed`, or the walk that takes the keyboard back.
    fn event(&mut self, event: Event) -> Result<(), ClientError> {
        if chora_kit::system::changed(&event) {
            self.system_changed();
            return Ok(());
        }
        let held = self.keys_with_pane();
        self.on_event(event)?;
        if held != self.keys_with_pane() {
            self.regrab()?;
        }
        Ok(())
    }

    fn state(&self) -> Option<Value> {
        Some(self.state_value())
    }

    #[allow(clippy::too_many_lines, reason = "one arm per method")]
    fn method(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        self.waiting.retain(|w| !w.stale());
        let rejected = |e: ClientError| RpcError::new(RpcError::REJECTED, e.to_string());
        let invalid = |e: String| RpcError::new(RpcError::INVALID_PARAMS, e);
        match method {
            "construct.load" => {
                let Named { name } = runtime::params(params)?;
                let file = file::dir()
                    .and_then(|d| file::load(&d, &name))
                    .map_err(invalid)?;
                self.load(&name, file).map_err(rejected)?;
                Ok(self.list())
            }
            "construct.save" => {
                let Named { name } = runtime::params(params)?;
                let dir = file::dir().map_err(invalid)?;
                file::save(&dir, &name, &self.snapshot()).map_err(invalid)?;
                self.current = Some(name);
                Ok(Value::Null)
            }
            "construct.list" => Ok(self.list()),
            m if m.starts_with("screencast.") => chora_kit::screencast::answer(m),
            chora_kit::clock::METHOD => {
                chora_kit::clock::step(params)?;
                self.moving_frame().map_err(rejected)?;
                Ok(Value::Null)
            }
            "cube.open" => {
                let OpenCube { faces, back } = runtime::params(params)?;
                self.open_cube(faces, back).map_err(rejected)
            }
            cube::LIST => Ok(json!(self.cube_listing())),
            cube::TURN => {
                let turn: cube::Turn = runtime::params(params)?;
                Ok(json!(self.turn_method(turn)?))
            }
            cube::PULL => {
                let cube::Pull { surface } = runtime::params(params)?;
                let pane = self.pull(&surface).map_err(rejected)?;
                Ok(json!({"pane": pane}))
            }
            "view.step_back" => self.mode_method(chora_kit::modes::Act::StepBack),
            "view.step_in" => self.mode_method(chora_kit::modes::Act::StepIn),
            "geometry.spawn" => {
                let spawn = runtime::params(params)?;
                self.spawn_method(&spawn).map_err(rejected)
            }
            "geometry.seat" => {
                let seat = runtime::params(params)?;
                self.seat_method(&seat).map_err(rejected)
            }
            "geometry.turn" => {
                let turn = runtime::params(params)?;
                self.turn_method_of(&turn).map_err(rejected)
            }
            "geometry.despawn" => {
                let which = runtime::params(params)?;
                self.despawn_method(&which).map_err(rejected)
            }
            "pane.note" => {
                let note = runtime::params(params)?;
                self.note_method(note).map_err(rejected)
            }
            "cube.close" => {
                self.close_cube().map_err(rejected)?;
                Ok(Value::Null)
            }
            "construct.leave" => {
                if !self.overlay {
                    return Err(RpcError::new(
                        RpcError::REJECTED,
                        "the construct is the flavor; load another construct instead",
                    ));
                }
                self.leave().map_err(rejected)?;
                Ok(Value::Null)
            }
            "pane.move" => {
                let MovePane { name, right, ahead } = runtime::params(params)?;
                let i = self.pane_named(&name)?;
                let to = moved(self.panes[i].at, self.pose.forward(), right, ahead);
                let glide = Some(self.shows_at(i));
                self.leash_pane(i, to, [self.pose.x, self.pose.z]);
                if !self.make_room(i, glide).map_err(rejected)? {
                    let placed = self.placed(&self.panes[i]);
                    self.rt.conn.apply(placed).map_err(rejected)?;
                }
                self.frame().map_err(rejected)?;
                Ok(json!({"at": self.panes[i].at}))
            }
            "pane.resize" => {
                let ResizePane { name, scale } = runtime::params(params)?;
                if !(scale.is_finite() && scale > 0.0) {
                    return Err(invalid(format!("scale: {scale} is not above 0")));
                }
                let i = self.pane_named(&name)?;
                self.resize_pane(i, scale).map_err(rejected)?;
                Ok(Value::Null)
            }
            "pane.manager" => {
                let ManagerPane { manager, size } = runtime::params(params)?;
                self.open_manager(&manager, size, None).map_err(rejected)
            }
            "pane.remove" => {
                let Named { name } = runtime::params(params)?;
                let i = self.pane_named(&name)?;
                self.remove_pane(i).map_err(rejected)?;
                Ok(Value::Null)
            }
            "window.list" => {
                let windows = self.windows().map_err(rejected)?;
                Ok(json!({"windows": windows.iter().map(Entry::json).collect::<Vec<_>>()}))
            }
            "window.show" => {
                let Named { name } = runtime::params(params)?;
                if !self.active {
                    return Err(RpcError::new(
                        RpcError::REJECTED,
                        "no construct shows; construct.load first",
                    ));
                }
                let windows = self.windows().map_err(rejected)?;
                let entry = (windows.into_iter())
                    .find(|e| e.name == name || e.surface == name)
                    .ok_or_else(|| {
                        invalid(format!("no window {name:?}; window.list names them"))
                    })?;
                let pane = self.show(&entry).map_err(rejected)?;
                Ok(json!({"pane": pane}))
            }
            give::METHOD => {
                let Give {
                    surface, to, grab, ..
                } = runtime::params(params)?;
                self.give_dragged(&surface, &to, grab).map_err(rejected)
            }
            "help.toggle" => {
                if !self.active {
                    return Err(RpcError::new(
                        RpcError::REJECTED,
                        "no construct shows; construct.load first",
                    ));
                }
                self.toggle_help().map_err(rejected)?;
                Ok(json!({"shown": self.help}))
            }
            "camera.glide" => {
                let GlideTo {
                    x,
                    z,
                    yaw,
                    pitch,
                    ms,
                } = runtime::params(params)?;
                self.glide_smoothly(Pose { x, z, yaw, pitch }, ms)?;
                Ok(Value::Null)
            }
            "pane.fly" => {
                let Fly { name, ms } = runtime::params(params)?;
                let i = self.pane_named(&name)?;
                if self.flown.is_some() {
                    self.fly_out().map_err(rejected)?;
                }
                self.fly_in_for(i, ms.unwrap_or(FLY_MS)).map_err(rejected)?;
                Ok(Value::Null)
            }
            _ => Err(RpcError::new(RpcError::METHOD_NOT_FOUND, method)),
        }
    }

    fn settings(&mut self) -> Option<&mut dyn Store> {
        Some(&mut self.settings)
    }

    fn settings_changed(&mut self) -> Result<(), RpcError> {
        let rejected = |e: ClientError| RpcError::new(RpcError::REJECTED, e.to_string());
        self.settings.follow_system();
        self.glass.plain = false;
        crate::config::log_warnings(&self.settings.value);
        self.effects.set(&self.settings.value.effects);
        self.regrab().map_err(rejected)?;
        self.start_theme_fade();
        self.restyle().map_err(rejected)?;
        self.name_theme().map_err(rejected)?;
        self.frame().map_err(rejected)
    }
}

impl Construct {
    /// Applies a change of the settings of the system (backlog N2) at
    /// once, by the path of a change of the own settings: the sky, the
    /// glass and the theme that the HUD host hears.
    fn system_changed(&mut self) {
        if !self.settings.follow_system() {
            return;
        }
        if let Err(err) = self.settings_changed() {
            tracing::warn!("dark mode of the system: {}", err.message);
        }
    }
}

/// Whether the event is `assistant.ready` of the HUD host, which then
/// listens for the theme.
fn host_ready(event: &Event) -> bool {
    matches!(event, Event::Emitted { event, client, .. }
        if client == "assistant" && event == "assistant.ready")
}

/// Whether the event is `assistant.chat` of the HUD host with the chat
/// closed.
fn chat_closed(event: &Event) -> bool {
    matches!(event, Event::Emitted { event, client, data }
        if client == "assistant" && event == "assistant.chat" && data["open"] == false)
}

impl Construct {
    /// The core focused `surface`: the walk lets go of the keys when a
    /// pane window has them, and a window of a face that takes them from
    /// the open key sheet is the sheet's to take back (co-78).
    fn focus_heard(&mut self, surface: Option<&str>) -> Result<(), ClientError> {
        let before = self.core_focus.take();
        let walked = surface.is_some() && std::mem::take(&mut self.walk_had_keys);
        self.core_focus = surface.map(String::from);
        if let Some(back) = self.focus_stays(surface, before) {
            return self.rt.conn.apply(vec![chora_kit::wm::focus::give(&back)]);
        }
        if let Some(surface) = surface {
            self.window_has_keys(surface)?;
        }
        match surface.filter(|s| self.help && self.in_a_face() && !self.owns(s)) {
            Some(window) => self.help_retakes_keyboard(window),
            None => self.walk_keeps_keys(surface.filter(|_| walked)),
        }
    }

    /// A window has the keyboard: the walk lets go of the keys for one of a
    /// pane, and the manager of any other one is noted.
    fn window_has_keys(&mut self, surface: &str) -> Result<(), ClientError> {
        let own = self.own_window(surface);
        if own {
            self.walk_keys = false;
        }
        self.keys_manager = if own { None } else { self.manager_of(surface)? };
        Ok(())
    }

    /// The other client that owns the window `surface`.
    fn manager_of(&mut self, surface: &str) -> Result<Option<String>, ClientError> {
        let node = self.rt.conn.query(&format!("id:{surface}"))?.pop();
        Ok(node.and_then(|n| n.owner).filter(|o| o != crate::NAME))
    }

    /// The window `gone` of another manager closed. If the keyboard was
    /// with that manager, nobody has it now and no window is left that the
    /// manager could give it to, the walk gets it: the person stands in the
    /// space and could not walk any more (the burn of everything, 12-23).
    pub(crate) fn walk_gets_keys_after(&mut self, gone: &str) -> Result<(), ClientError> {
        let nobody = (self.core_focus.as_deref()).is_none_or(|s| s == gone)
            && !self.kit_focus.taken_by_other(crate::NAME);
        let stands = self.active && !self.overlay && !self.in_pane() && !self.in_a_face();
        let Some(manager) = self.keys_manager.clone().filter(|_| nobody && stands) else {
            return Ok(());
        };
        let windows = (self.rt.conn).query(&format!("kind:surface owner:{manager}"))?;
        if windows.iter().any(|w| w.id != gone) {
            return Ok(());
        }
        self.keys_manager = None;
        self.core_focus = None;
        self.walk_keys = true;
        self.rt.conn.apply(crate::modes::the_keyboard_to_the_look())
    }

    /// The window `surface` of a face took the keyboard from the walk while
    /// the cube stands back, as one does that a helper or a program opens
    /// there: the walk takes it back, so no key reaches a face that the
    /// person did not step into. The person steps in before a window of
    /// theirs gets the keyboard there.
    fn walk_keeps_keys(&mut self, surface: Option<&str>) -> Result<(), ClientError> {
        let stood_back = (self.cube.as_ref())
            .is_some_and(|c| c.view().mode() == chora_kit::modes::Mode::Navigate);
        let Some(surface) = surface.filter(|_| stood_back) else {
            return Ok(());
        };
        let manager = self.manager_of(surface)?;
        if manager.is_none_or(|owner| owner != self.face_manager()) {
            return Ok(());
        }
        self.core_focus = None;
        self.walk_keys = true;
        self.rt.conn.apply(crate::modes::the_keyboard_to_the_look())
    }

    /// The window that keeps the keyboard when the core focuses `surface`,
    /// a window that just opened out of sight (`opened_aside`, co-81b):
    /// the camera is in another pane or in a face, so the person does not
    /// see it, and no key may go into it; the window that had the
    /// keyboard, `before`, keeps it. None for any other focus.
    fn focus_stays(&mut self, surface: Option<&str>, before: Option<String>) -> Option<String> {
        let (opened, at) = self
            .opened_aside
            .take_if(|(opened, _)| surface == Some(opened.as_str()))?;
        let fresh = at.elapsed() < std::time::Duration::from_secs(3);
        let before = before.filter(|b| fresh && *b != opened)?;
        crate::log::log_info!(
            "chora-construct: {opened} opened out of sight; {before} keeps the keyboard"
        );
        Some(before)
    }

    /// Takes in a `focus.changed` and answers whether the event was one. Of
    /// a `focus.node` it notes whether the node that took the keyboard is
    /// one of the construct; a node that lets go of it changes nothing.
    fn hear_focus(&mut self, event: &Event) -> Result<bool, ClientError> {
        if let Event::FocusNode {
            owner: Some(owner), ..
        } = event
        {
            self.walk_had_keys = owner == crate::NAME;
        }
        let Some(surface) = self.kit_focus.hear(event) else {
            return Ok(false);
        };
        self.focus_heard(surface).map(|()| true)
    }

    /// The events of the core and of the other clients.
    fn on_event(&mut self, event: Event) -> Result<(), ClientError> {
        if !chora_kit::runtime::hears_pointer(&event, self.rt.accepts_injected()) {
            return Ok(());
        }
        self.voiced.hear_asking(&event, &mut self.rt.conn);
        let Some(event) = self.pulled(event)? else {
            return Ok(());
        };
        self.title_hint(&event)?;
        if let Some(created) = chora_kit::wm::Created::of(&event) {
            return self.window_created(&created);
        }
        if self.hear_focus(&event)? {
            return Ok(());
        }
        if matches!(
            event,
            Event::OutputChanged { .. } | Event::OutputRemoved { .. }
        ) {
            self.book.apply(&event);
        }
        match event {
            Event::NodeRequested {
                node, action, args, ..
            } => self.node_request(&node, &action, &args),
            Event::SurfaceDetached { surface } => self.window_detached(&surface),
            Event::SurfaceDestroyed { ref surface } => {
                let surface = surface.clone();
                self.window_destroyed(&event, &surface)
            }
            Event::SurfaceChanged {
                surface,
                size: Some([w, h]),
                ..
            } => self.resize(&surface, [f64::from(w), f64::from(h)]),
            Event::OutputChanged { output }
                if output.is_virtual != Some(true)
                    && self.output.as_ref().is_none_or(|o| o.name == output.name) =>
            {
                let same = self
                    .output
                    .as_ref()
                    .is_some_and(|o| o.size == output.size && o.position == output.position);
                self.output = Some(output);
                if same { Ok(()) } else { self.build() }
            }
            Event::OutputRemoved { name }
                if self.output.as_ref().is_some_and(|o| o.name == name) =>
            {
                self.output = (self.rt.outputs()?.into_iter())
                    .find(|o| o.name != name && o.is_virtual != Some(true));
                if self.output.is_some() {
                    self.build()?;
                }
                Ok(())
            }
            event if host_ready(&event) => self.name_theme().and_then(|()| self.tell_view()),
            event if chat_closed(&event) => self.keyboard_back(),
            event => self.other(event),
        }
    }
}
