//! Pointer, key and drag input: press, move, release, drop, the list
//! keys.

use crate::camera::take_flight;
use chora_kit::actions::{System, perform::perform};
use chora_kit::words::{Language, Word, say};

use super::{
    Action, BTN_LEFT, ClientError, Construct, Content, Drag, Event, FLY_MS, Grab, Instant,
    KEYS_WALK_AGAIN, LIST, LIST_ROW, LOOK, Moving, NAME, Own, Pane, PressState, VOICE, WHEEL, cube,
    give, space, window_flown_into,
};
use chora_kit::wm::focus;
use chora_scene::SurfaceRequest;

/// The notice of a window manager that did not take a window, with the
/// reason from the error.
pub(crate) fn refusal(language: Language, manager: &str, error: &str) -> String {
    let reason = crate::names::reason(error, language);
    crate::names::refused(language, manager, &reason)
}

/// The text of a typed key that a search takes: printable text without
/// Ctrl, Alt or Super.
fn typed(text: Option<&str>, modifiers: &[String]) -> Option<String> {
    let chord = modifiers.iter().any(|m| {
        matches!(
            m.to_lowercase().as_str(),
            "ctrl" | "control" | "alt" | "super" | "logo" | "mod4"
        )
    });
    text.filter(|t| !chord && !t.is_empty() && !t.chars().any(char::is_control))
        .map(str::to_owned)
}

/// Whether the notice of the walk keys may show again, at most once in
/// [`KEYS_WALK_AGAIN`].
pub(crate) fn keys_walk_due(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|at| now.duration_since(at) >= KEYS_WALK_AGAIN)
}

/// The row of the window list that a press chooses: a left press of the
/// person, or of `input.inject` while the plugin `accepts_injected`.
pub(crate) fn pressed_row(event: &Event, accepts_injected: bool) -> Option<usize> {
    let Event::PointerPressed {
        node,
        button: BTN_LEFT,
        injected,
        ..
    } = event
    else {
        return None;
    };
    if *injected && !accepts_injected {
        return None;
    }
    (node.strip_prefix(LIST_ROW)).and_then(|r| r.split('-').next()?.parse().ok())
}

/// A key press of the open window list: the key, its modifiers and its text.
pub(crate) type ListKey<'a> = (&'a str, &'a [String], Option<&'a str>);

/// The key of a press on the look that the walk, the cube and the open
/// window list act on: a key of the person, or of `input.inject` while the
/// plugin `accepts_injected`.
pub(crate) fn walk_key(event: &Event, accepts_injected: bool) -> Option<ListKey<'_>> {
    match event {
        Event::NodeKey {
            node,
            key,
            state: PressState::Pressed,
            modifiers,
            text,
            code: _,
            injected,
        } if node == LOOK && (!injected || accepts_injected) => {
            Some((key, modifiers, text.as_deref()))
        }
        _ => None,
    }
}

/// Whether a press, a move or a release of the pointer on the look or on
/// a pane texture acts: one of the person, or of `input.inject` while the
/// plugin `accepts_injected`. The press focuses the look and starts a
/// drag that looks around or moves a pane.
pub(crate) fn look_pointer(event: &Event, accepts_injected: bool) -> bool {
    chora_kit::runtime::from_person(event, accepts_injected)
}

/// The depth at which a pane at a place passes before a shape.
type Limit<'a> = &'a dyn Fn([f64; 2]) -> f64;

impl Construct {
    /// Whether a node is the look or a pane that shows a node texture.
    fn on_look(&self, node: &str) -> bool {
        node == LOOK || self.texture_pane(node).is_some()
    }

    /// A letter that reached the look just before the window which the
    /// camera flies into got the keyboard: it was typed for the window, so
    /// it walks nowhere and the flight goes on.
    fn typed_ahead(&self, event: &Event) -> bool {
        let key = walk_key(event, self.rt.accepts_injected());
        self.flying_into() && key.is_some_and(|(_, held, _)| held.iter().all(|m| m == "Shift"))
    }

    fn switch_by(&mut self, own: Own) -> Result<(), ClientError> {
        self.switch_window(if own == Own::NextWindow { 1 } else { -1 })
    }

    /// Whether the event is the end of the chord of a switch.
    fn switch_released(&mut self, event: &Event) -> bool {
        let Event::InputKey {
            binding,
            state: PressState::Released,
            .. // injected: the runtime drops an injected binding key unless it accepts them
        } = event
        else {
            return false;
        };
        let ends = matches!(
            self.rt.action(binding),
            Some(Grab::Own(Own::NextWindow | Own::PreviousWindow))
        );
        if ends {
            self.switch_done();
        }
        ends
    }

    /// The act of a key press of the walk: the terminal, the close key, the
    /// windows, the cube, the stride keys and the rest of the actions.
    fn walk_press(
        &mut self,
        key: &str,
        modifiers: &[String],
        typed: bool,
    ) -> Result<(), ClientError> {
        match self.settings.value.action(key, modifiers).cloned() {
            Some(Action::System(system)) => return perform(self, &system),
            Some(Action::Look(Own::Windows)) => return self.open_list(),
            Some(Action::Look(own @ (Own::NextWindow | Own::PreviousWindow))) => {
                let done = self.switch_by(own);
                self.switch_done();
                return done;
            }
            Some(Action::Look(Own::Cube)) => self.cube_key(),
            Some(Action::Look(Own::Cylinder)) => self.cylinder_key(),
            Some(Action::Look(Own::Labels)) => self.labels_key(),
            Some(Action::Look(own)) if own.is_of_screens() => return self.screen_key(own),
            Some(Action::Look(Own::Overview)) => return self.toggle_overview(),
            Some(Action::Look(own @ (Own::Forward | Own::Back | Own::Left | Own::Right))) => {
                self.stride_press(key, own);
            }
            Some(Action::Look(own)) => self.act(own),
            None if key == "Escape" && modifiers.is_empty() => return self.close_ahead(),
            None if typed => self.keys_walk(),
            None => {}
        }
        Ok(())
    }

    /// The key of `act` in the settings, as a person reads it.
    pub(crate) fn key_of(&self, act: Own) -> Option<String> {
        (self.settings.value.common.bindings.iter())
            .find(|(_, action)| **action == Action::Look(act))
            .map(|(key, _)| chora_kit::keysheet::chord(key))
    }

    /// Tells the first words with the key of `act`, or the second where no
    /// key does it.
    pub(crate) fn tell_with_key(&mut self, act: Option<Own>, [named, bare]: [Word; 2]) {
        let key = act.and_then(|act| self.key_of(act));
        let language = Language::of_session();
        let words = key.map_or_else(
            || bare.text(language).to_owned(),
            |key| say(language, named, &[("key", &key)]),
        );
        self.tell(&words);
    }

    /// Whether a program that the person started has no window yet: what
    /// they type meanwhile is meant for it.
    fn starts_one(&self) -> bool {
        self.waiting.iter().any(|w| w.key && !w.stale())
    }

    /// A typed key did nothing: the HUD says that the keys walk and which
    /// key shows them, at most once in [`KEYS_WALK_AGAIN`].
    pub(crate) fn keys_walk(&mut self) {
        let now = Instant::now();
        if self.starts_one() || !keys_walk_due(self.keys_walked, now) {
            return;
        }
        self.keys_walked = Some(now);
        let help = self.help_chord().join("+");
        let words = say(Language::of_session(), Word::KeysWalk, &[("key", &help)]);
        self.tell(&words);
    }

    /// The give key while the list is open: gives the window of the row
    /// `sel` to `to`; a refusal is a notice, and so is a give to a screen
    /// of its own.
    fn give_row(&mut self, sel: usize, to: &str) -> Result<(), ClientError> {
        let chosen = self.rows()?.into_iter().nth(sel).map(|row| row.target);
        self.close_list()?;
        if let Some(surface) = self.cube_for(chosen.clone(), to) {
            return self.put_pane(&surface);
        }
        if let Some(surface) = chosen {
            match self.give(&surface, to) {
                Ok(_) => self.tell_if_on_another_screen(to),
                Err(err) => {
                    crate::log::log_warn!("chora-construct: give to {to}: {err}");
                    let language = Language::of_session();
                    let words = refusal(language, to, &err.to_string());
                    self.tell(&words);
                }
            }
        }
        Ok(())
    }

    /// A give key: gives the focused window, else the window of the pane
    /// ahead, to the window manager `to`. With the window of a pane, stood
    /// back, in the pane or stepped out of it, the key of the face manager
    /// puts it into the face at the front (`put_pane`, co-79), and gives
    /// it to that manager while it runs beside with no cube
    /// (`pane_to_manager`, r8). While it does not run, the cube opens for
    /// the window ahead too. A refusal is a notice.
    pub(crate) fn give_key(&mut self, to: &str) -> Result<(), ClientError> {
        self.close_sheet()?;
        if let Some(sel) = (self.list.as_ref())
            .filter(|l| l.give.is_none())
            .map(|l| l.sel)
        {
            return self.give_row(sel, to);
        }
        if let Some(surface) = self.pane_to_face().filter(|_| to == self.face_manager()) {
            return self.put_pane(&surface);
        }
        let beside = self.pane_to_manager().filter(|_| to == self.face_manager());
        let focused = match &beside {
            Some(surface) => self.rt.conn.query(&format!("id:{surface}"))?.pop(),
            None => self.rt.conn.focused_surface().map_err(ClientError::Rpc)?,
        };
        let before = (self.cube.as_ref()).and_then(crate::cube::Host::noted_focus);
        let ahead = (self.pane_ahead()).and_then(|i| self.panes[i].window().map(String::from));
        let ahead = before.or(ahead);
        let marked = (focused.as_ref()).map_or_else(|| ahead.clone(), |n| Some(n.id.clone()));
        if let Some(surface) = self.cube_for(marked, to) {
            return self.put_pane(&surface);
        }
        let node = match (focused, ahead) {
            (Some(node), _) => Some(node),
            (None, Some(surface)) => self.rt.conn.query(&format!("id:{surface}"))?.pop(),
            (None, None) => None,
        };
        self.mark_the_way_back(node.as_ref(), to);
        let language = Language::of_session();
        let words = match node {
            None => say(language, Word::NoWindowToGive, &[]),
            Some(node) if node.owner.as_deref() == Some(to) => return Ok(()),
            Some(node) => match give::window(self, Some(&node), to) {
                Ok(_) if beside.is_some() && self.has_manager(to) => {
                    return self.fly_to_manager_pane(to);
                }
                Ok(_) => {
                    if to == crate::NAME {
                        self.moved_by_hand(&node.id, crate::pull::Back::Put);
                    } else if to != self.face_manager() || self.face_manager_elsewhere() {
                        self.tell_if_on_another_screen(to);
                    } else {
                        self.placed_back(&node.id, to);
                    }
                    return Ok(());
                }
                Err(err) => {
                    crate::log::log_warn!("chora-construct: give to {to}: {}", err.message);
                    refusal(language, to, &err.message)
                }
            },
        };
        self.tell(&words);
        Ok(())
    }

    /// After a window went to the window manager `to` by a key or a row
    /// of the list: when the claim of `to` does not overlap the screen of
    /// the construct, the window is on another screen and the person
    /// sees the start card or the other windows, so a notice says where
    /// it went (co-89, the vision: no lost window in a handover).
    fn tell_if_on_another_screen(&mut self, to: &str) {
        let own = (self.rt.conn.query(&format!("id:{NAME}")).ok())
            .and_then(|mut nodes| nodes.pop())
            .and_then(|node| node.props.claim);
        let apart = own.and_then(|area| self.rt.conn.claims_over(to, area).ok().map(|over| !over));
        if apart == Some(true) {
            let words = crate::names::went_to(Language::of_session(), to);
            self.tell(&words);
        }
    }

    /// After a window went to the window manager `manager` of a pane, the
    /// camera glides to that pane, as the put steps into the face: the
    /// given window holds the keyboard, and the person sees where it
    /// went (rcrr8-2). A manager with no pane of the construct needs no
    /// glide.
    fn fly_to_manager_pane(&mut self, manager: &str) -> Result<(), ClientError> {
        let held = |pane: &crate::Pane| matches!(&pane.content, crate::Content::Manager { manager: m } if m == manager);
        match self.panes.iter().position(held) {
            Some(i) => self.fly_in(i),
            None => Ok(()),
        }
    }

    /// The events of the voice agent and of the watchdog, the requests of a
    /// window, then the input.
    pub(crate) fn other(&mut self, event: Event) -> Result<(), ClientError> {
        self.count_client(&event)?;
        match event {
            Event::Emitted {
                event,
                client,
                data,
            } if client == VOICE => self.follow(&event, &data),
            Event::Emitted {
                event,
                client,
                data,
            } if client == "assistant" && event == "assistant.chat" => self.chat_told(&data),
            Event::Emitted {
                event,
                client,
                data,
            } if client == "assistant" && event == "assistant.chat.keyboard" => {
                self.chat_types = data["on"] == true;
                self.hints.stale = true;
                self.draw_hints()
            }
            Event::Emitted { event, client, .. }
                if client == chora_kit::launcher::CLIENT
                    && event == chora_kit::launcher::NO_WINDOW =>
            {
                self.launched = None;
                Ok(())
            }
            Event::ClientConnected { ref name } | Event::ClientDisconnected { ref name }
                if self.manages(name) =>
            {
                self.manager_client(&event)
            }
            Event::SurfaceRequested {
                surface,
                request: SurfaceRequest::Activate,
                asked,
                ..
            } => {
                if asked {
                    return self.asked_for(&surface);
                }
                self.calls_the_person(&surface);
                Ok(())
            }
            Event::SurfaceRequested {
                surface,
                request: request @ (SurfaceRequest::Fullscreen | SurfaceRequest::Unfullscreen),
                output,
                ..
            } => self.fills(&surface, request == SurfaceRequest::Fullscreen, output),
            Event::EffectsDropped { client } if client == NAME => self.shaders_gone(),
            Event::LayersDropped { nodes, .. } => {
                if !nodes.is_empty() {
                    crate::log::log_info!("chora-construct: layers stay out: {}", nodes.join(" "));
                }
                self.float_dropped(&nodes)
            }
            event => self.input(event),
        }
    }

    /// A client connected or went: `clients` follows (co-79 r8). When it
    /// is the face manager, what the give key does changed, so the hints
    /// are drawn anew (rcrr8-1).
    fn count_client(&mut self, event: &Event) -> Result<(), ClientError> {
        let name = match event {
            Event::ClientConnected { name } => {
                self.clients.insert(name.clone());
                name
            }
            Event::ClientDisconnected { name } => {
                self.clients.remove(name);
                name
            }
            _ => return Ok(()),
        };
        self.client_comes(name, matches!(event, Event::ClientConnected { .. }))?;
        if *name != self.face_manager() {
            return Ok(());
        }
        self.hints.stale = true;
        self.draw_hints()
    }

    /// The chat of the HUD host closed and took the keyboard with it: the
    /// walk gets it back, also beside a cube that stands in the room. In a
    /// pane the window of the pane gets it from the core, and in a face of
    /// the cube the window there: the one noted, when the chat took the
    /// place of the key list or of the settings.
    pub(crate) fn keyboard_back(&mut self) -> Result<(), ClientError> {
        if self.cube_in_use() {
            self.give_the_keyboard_back();
        }
        if !self.active || self.in_pane() || self.in_a_face() {
            return Ok(());
        }
        let walk = self.keys_to_the_walk();
        self.rt.conn.apply(vec![walk])
    }

    /// The keys and the pointer of the walk, and the fly-out binding.
    ///
    #[allow(clippy::too_many_lines, reason = "one arm per event")]
    pub(crate) fn input(&mut self, event: Event) -> Result<(), ClientError> {
        if let Event::NodeKey {
            node,
            key,
            state: PressState::Released,
            code: _,
            modifiers: _,
            text: _,
            injected,
        } = &event
            && node == LOOK
            && (!injected || self.rt.accepts_injected())
        {
            self.stride_release(key);
        }
        if self.switch_released(&event) {
            return Ok(());
        }
        if let Some(done) = self.plane_drag(&event) {
            return done;
        }
        if self.rest_input(&event)?
            || self.start_input(&event)?
            || self.door_input(&event)?
            || self.hint_input(&event)?
            || self.sheet_volume(&event)?
            || self.card_input(&event)?
            || self.help_input(&event)?
            || self.list_input(&event)?
            || self.overview_input(&event)?
            || self.cylinder_input(&event)?
            || self.typed_ahead(&event)
            || self.modes_input(&event)?
        {
            return Ok(());
        }
        let accepts = self.rt.accepts_injected();
        if let Some((key, modifiers, text)) = walk_key(&event, accepts) {
            self.strip_hears(text)?;
            return self.walk_press(key, modifiers, text.is_some());
        }
        match event {
            Event::InputKey {
                binding,
                state: PressState::Pressed,
                .. // injected: the runtime drops an injected binding key unless it accepts them
            } => {
                return match self.rt.action(&binding).cloned() {
                    Some(Grab::Give(to)) => self.give_key(to),
                    Some(Grab::Swallow) => Ok(()),
                    Some(Grab::Own(Own::Windows)) => self.open_list(),
                    Some(Grab::Own(own @ (Own::NextWindow | Own::PreviousWindow))) => {
                        self.switch_by(own)
                    }
                    Some(Grab::Own(own)) if own.is_of_screens() => self.screen_key(own),
                    Some(Grab::Own(Own::Cylinder)) => {
                        self.cylinder_key();
                        Ok(())
                    }
                    Some(Grab::Own(Own::Labels)) => {
                        self.labels_key();
                        Ok(())
                    }
                    Some(Grab::Own(Own::Overview)) => self.toggle_overview(),
                    Some(Grab::Own(_)) => {
                        self.cube_key();
                        Ok(())
                    }
                    Some(Grab::Key(System::Terminal)) => self.terminal_beside(),
                    Some(Grab::Key(system)) => self.grabbed_key(&system),
                    Some(Grab::FlyOut) => self.step_out(),
                    _ => self.fly_out(),
                };
            }
            Event::InputButton {
                state, position, .. // injected: Construct::event drops an injected pointer event first
            } => {
                let at = self.local(position);
                let inside = self.inside();
                return match state {
                    PressState::Pressed => match inside {
                        Some(surface) => self.drag_from_window(at, &surface),
                        None => self.press(at, true),
                    },
                    PressState::Released if inside.is_some() => Ok(()),
                    PressState::Released => self.release(at, None),
                };
            }
            Event::InputMoved { position, .. } => return self.moved(self.local(position)), // injected: Construct::event drops an injected pointer event first
            Event::PointerEntered { node, moved, .. } => {
            // injected: Construct::event drops an injected pointer event first
                let points = moved || self.pane_left().is_none();
                let hovered = (points && self.own_window(&node)).then_some(node);
                if hovered != self.hovered {
                    self.hovered = hovered;
                    return self.frame();
                }
            }
            Event::PointerLeft { node } if self.hovered.as_deref() == Some(node.as_str()) => {
                self.hovered = None;
                return self.frame();
            }
            Event::PointerPressed { node, injected, .. } if self.own_window(&node) => {
                if injected && !self.rt.accepts_injected() {
                    return Ok(());
                }
                self.walk_keys = false;
                if let Some(i) = self.pane_to_fly_into(&node) {
                    return self.fly_in_from_pane(i);
                }
                return self.rt.conn.apply(vec![focus::give(node)]);
            }
            Event::PointerPressed {
                node,
                position,
                modifiers,
                .. // injected: look_pointer in the guard drops an injected press
            } if look_pointer(&event, accepts) && self.on_look(&node) => {
                let held = modifiers.contains(&self.settings.value.modifier);
                return self.press(position, held);
            }
            Event::PointerMoved { node, position, .. } // injected: look_pointer in the guard drops an injected move
                if look_pointer(&event, accepts) && self.on_look(&node) =>
            {
                return self.moved(position);
            }
            Event::PointerReleased { node, position, .. } // injected: look_pointer in the guard drops an injected release
                if look_pointer(&event, accepts) && self.on_look(&node) =>
            {
                return self.release(position, self.texture_pane(&node));
            }
            Event::PointerScroll {
                node,
                position,
                dy,
                modifiers,
                .. // injected: Construct::event drops an injected pointer event first
            } if node == LOOK || self.texture_pane(&node).is_some() => {
                let held = modifiers.contains(&self.settings.value.modifier);
                let pane = self.texture_pane(&node).or_else(|| self.pane_at(position));
                match pane.filter(|_| held) {
                    Some(i) => return self.resize_pane(i, (-dy * 0.005).exp()),
                    None => self.walk(-dy * WHEEL, 0.0),
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Whether a node is the window of a pane of the construct, which
    /// takes the input itself.
    pub(crate) fn own_window(&self, node: &str) -> bool {
        (self.panes.iter()).any(|p| p.attached && p.window() == Some(node))
    }

    /// The pane whose shader node of its source is `node`.
    pub(crate) fn texture_pane(&self, node: &str) -> Option<usize> {
        let texture = |p: &crate::Pane| p.texture().as_deref() == Some(node);
        (self.panes.iter().position(texture)).or_else(|| self.held_pane(node))
    }

    /// A press on the space or on a pane that shows a node texture, at a
    /// point of the output: with the modifier on a pane, or on the name of
    /// one, it starts to move the pane; else a drag looks around, but not
    /// in a face of the cube,
    /// whose view is fixed. The walk takes the keyboard.
    pub(crate) fn press(&mut self, at: [f64; 2], held: bool) -> Result<(), ClientError> {
        self.pointer = Some(at);
        if held && self.hand_press(at) {
            return Ok(());
        }
        if self.flown.is_none() {
            let walk = self.keys_to_the_walk();
            self.rt.conn.apply(vec![walk])?;
        }
        let named = self.name_at(at);
        if let Some(i) = named.or_else(|| self.pane_at(at).filter(|_| held)) {
            let pane = &self.panes[i];
            self.moving = Some(Moving::starting(&pane.name, at, pane.at, pane.yaw));
            let grab = space::hit(&self.lens, &self.pose, at, pane.at, pane.size, pane.yaw);
            if let Some((_, [u, v])) = grab.filter(|_| pane.attached) {
                let target = crate::wobble::wobble_target(pane);
                self.effects.grab_sail(&pane.name, &target, [u, v, 0.0]);
            }
        } else if !self.cube_in_use() {
            self.drag = Some(Drag {
                press: at,
                last: at,
                moved: false,
            });
        }
        Ok(())
    }

    /// The pane whose window `node` a press hit while the camera is in
    /// another pane: the keyboard goes where the camera is, so the press
    /// flies into that pane, as a click on a pane does in the other look
    /// (co-click r1, rco17-1). None when the camera is in no pane, or in
    /// the pane of `node`.
    fn pane_to_fly_into(&self, node: &str) -> Option<usize> {
        let inside = self.inside()?;
        if inside == node {
            return None;
        }
        (self.panes.iter()).position(|p| p.attached && p.window() == Some(node))
    }

    /// Flies from the pane that the camera is in into the pane `i`: the
    /// camera leaves the first pane, which keeps the place to go back to.
    fn fly_in_from_pane(&mut self, i: usize) -> Result<(), ClientError> {
        if self.flown.is_some() {
            self.fly_out()?;
        }
        self.fly_in(i)
    }

    /// The surface that the camera is in or on its way into.
    pub(crate) fn inside(&self) -> Option<String> {
        window_flown_into(self.flown.as_ref(), self.glide.as_ref()).map(String::from)
    }

    /// The drag with the modifier on the window that the camera is in:
    /// the camera flies out, and the pane of the window moves on. The
    /// grabbed drag comes in scene coordinates, also over other outputs.
    pub(crate) fn drag_from_window(
        &mut self,
        at: [f64; 2],
        surface: &str,
    ) -> Result<(), ClientError> {
        let Some(pane) = self.panes.iter().find(|p| p.source == surface) else {
            return Ok(());
        };
        self.moving = Some(Moving::starting(&pane.name, at, pane.at, pane.yaw));
        self.leave_window()
    }

    /// Flies out of the window that the camera is in, or turns back from
    /// the flight into it, and the walk takes the keyboard back.
    pub(crate) fn leave_window(&mut self) -> Result<(), ClientError> {
        if self.flown.is_some() {
            return self.fly_out();
        }
        if let Some(into) = take_flight(&mut self.glide) {
            self.glide_to(into.back, FLY_MS, None);
            let walk = self.keys_to_the_walk();
            self.rt.conn.apply(vec![walk])?;
            return self.regrab();
        }
        Ok(())
    }

    pub(crate) fn moved(&mut self, at: [f64; 2]) -> Result<(), ClientError> {
        self.pointer = Some(at);
        if self.hand_moved(at)? {
            return Ok(());
        }
        if self.moving.is_some() {
            return self.drag_pane(at);
        }
        self.look(at)
    }

    /// The end of a press: a moved pane drops, a click on a pane that
    /// shows a node texture flies into it, and so does a click on a pane
    /// while the cube stands back, as Tab and Return do. A click on the
    /// space moves nothing.
    pub(crate) fn release(&mut self, at: [f64; 2], pane: Option<usize>) -> Result<(), ClientError> {
        self.pointer = Some(at);
        if self.hand_released()? {
            return Ok(());
        }
        if let Some(i) = self.clicked_pane(at) {
            return self.fly_in(i);
        }
        if self.moving.is_some() && self.cube.is_some() {
            let screen = (self.output.as_ref())
                .map(|o| o.name.clone())
                .unwrap_or_default();
            if self.drop_on_a_face(&screen, at)? {
                return Ok(());
            }
        }
        if let Some(moving) = self.moving.take() {
            self.effects.release(&moving.name);
            return self.drop_pane(&moving, at);
        }
        let click = self.drag.take().is_some_and(|d| !d.moved);
        if let Some(i) = pane.filter(|_| click) {
            return self.fly_in(i);
        }
        let commands = self.label_commands();
        self.rt.conn.apply(commands)
    }

    /// The pane of a press on its name, or that the cube stood back gave to
    /// it, and that ends as a click, within `CLICK` of the press: the press
    /// moves that pane no more.
    fn clicked_pane(&mut self, at: [f64; 2]) -> Option<usize> {
        let stood_back =
            (self.cube.as_ref()).is_some_and(|c| c.view().mode() == crate::view::Mode::Navigate);
        let moving = self.moving.as_ref()?;
        let hit = self.pane_at(moving.from).map(|i| &self.panes[i].name);
        if !stood_back && hit == Some(&moving.name) {
            return None;
        }
        let far = (at[0] - moving.from[0]).hypot(at[1] - moving.from[1]);
        if far > crate::cube::CLICK {
            return None;
        }
        let moving = self.moving.take()?;
        self.effects.release(&moving.name);
        self.pane_named(&moving.name).ok()
    }

    /// The top left corner of the output in the scene.
    pub(crate) fn origin(&self) -> [f64; 2] {
        (self.output.as_ref()).map_or([0.0; 2], |o| o.position.map(f64::from))
    }

    /// A point of the scene in the coordinates of the output.
    pub(crate) fn local(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let [ox, oy] = self.origin();
        [x - ox, y - oy]
    }

    /// The drop of a moved pane at a point of the output (D55). Over a
    /// plugin pane, its window goes to that plugin; off the output, the
    /// pane goes back to where it was, and its window to the window
    /// manager whose claim holds the point. A window of another client
    /// goes back to its owner instead. A refused window stays a pane.
    pub(crate) fn drop_pane(&mut self, moving: &Moving, at: [f64; 2]) -> Result<(), ClientError> {
        let Ok(i) = self.pane_named(&moving.name) else {
            return Ok(());
        };
        if self.overlay {
            return Ok(());
        }
        let inside = (0.0..self.lens.w).contains(&at[0]) && (0.0..self.lens.h).contains(&at[1]);
        let to = if inside {
            let plugin =
                |p: &Pane| p.name != moving.name && matches!(p.content, Content::Plugin { .. });
            match self.pane_hit(at, plugin).map(|k| &self.panes[k].content) {
                Some(Content::Plugin { plugin, .. }) => Some(plugin.clone()),
                _ => None,
            }
        } else {
            (self.panes[i].at, self.panes[i].yaw) =
                (self.seat_of(&moving.name)).unwrap_or((moving.at, moving.yaw));
            self.rt.conn.apply(self.placed(&self.panes[i]))?;
            let [ox, oy] = self.origin();
            (self.rt.conn)
                .claimant_at([at[0] + ox, at[1] + oy])
                .map_err(ClientError::Rpc)?
        };
        let pane = &self.panes[i];
        if let (Some(to), Some(surface)) = (to, pane.window().map(String::from)) {
            let given = if pane.taken {
                self.forget(&surface)
            } else {
                self.give(&surface, &to).map(drop)
            };
            if let Err(err) = given {
                crate::log::log_warn!("chora-construct: {surface} stays: {err}");
            }
        } else if let Some(seat) = self.seat_under(&moving.name, at).filter(|_| inside) {
            return self.take_seat(i, seat);
        } else if inside && let Some(was) = self.stand_up(&moving.name) {
            let rests = (self.before_cylinders(moving.rests, was), self.panes[i].yaw);
            self.glide_sized(i, rests, was)?;
        } else if inside {
            let shows = self.shows_at(i);
            let to = self.before_cylinders(moving.rests, self.panes[i].size);
            let rests = (to, self.panes[i].yaw);
            let held = std::mem::replace(&mut self.panes[i].at, to);
            let nearer = (held[0] - rests.0[0]).hypot(held[1] - rests.0[1]) > 0.5;
            if !self.make_room(i, Some(shows.clone()))? && nearer {
                self.glide_pane(i, rests, shows.0)?;
            }
        }
        self.frame()
    }

    /// The pointer over a row of the start card fills it, and a click on
    /// it starts what its keys start; whether the card took the event.
    ///
    fn start_input(&mut self, event: &Event) -> Result<bool, ClientError> {
        use crate::start::{Act, act, row_of};
        if !self.start_card.up {
            return Ok(false);
        }
        match event {
            Event::PointerPressed {
                node,
                button,
                injected,
                ..
            } if *button == BTN_LEFT && row_of(node).is_some() => {
                if *injected && !self.rt.accepts_injected() {
                    return Ok(true);
                }
                match row_of(node).and_then(act) {
                    Some(Act::Terminal) => self.start_terminal(),
                    Some(Act::Programs) => perform(self, &System::Launcher)?,
                    Some(Act::Cube) => self.cube_key(),
                    None => {}
                }
                Ok(true)
            }
            Event::PointerEntered { node, .. } | Event::PointerLeft { node } // injected: Construct::event drops an injected pointer event first
                if row_of(node).is_some() =>
            {
                let row = row_of(node);
                let over = matches!(event, Event::PointerEntered { .. }); // injected: Construct::event drops an injected pointer event first
                let hovered = if over {
                    row
                } else {
                    self.start_card.hover.filter(|h| Some(*h) != row)
                };
                if hovered != self.start_card.hover {
                    self.start_card.hover = hovered;
                    let commands = crate::start::hover(&self.styled(), hovered);
                    self.rt.conn.apply(commands)?;
                }
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    /// A click on a hint, the pointer over a hint, and the pointer at the
    /// bottom of the output; whether a hint took the event.
    ///
    fn hint_input(&mut self, event: &Event) -> Result<bool, ClientError> {
        match event {
            Event::PointerPressed {
                node,
                button,
                injected,
                ..
            } if *button == BTN_LEFT
                && node.starts_with(crate::hints::HINT)
                && (!injected || self.rt.accepts_injected()) =>
            {
                self.hint_press(node)
            }
            Event::PointerEntered { node, .. } => self.hint_hovered(node, true), // injected: Construct::event drops an injected pointer event first
            Event::PointerLeft { node } => self.hint_hovered(node, false),
            Event::InputMoved { position, .. } => {
                // injected: Construct::event drops an injected pointer event first
                let [_, y] = self.local(*position);
                self.hint_pointer(y)?;
                Ok(false)
            }
            _ => Ok(false),
        }
    }

    /// The key of the cube opens one while none is open, stood back, so
    /// that the person sees the cube of desktops and every pane beside it
    /// (co-52, co-54); a refusal is a notice. The window of a pane that
    /// had the keyboard (`cube_window`) is noted as at a step back, though
    /// the cube that covers it took the keyboard, so the give key of the
    /// face manager puts it into the face and the bar names it (co-79).
    /// With a cube open the key steps back to its overview, from a pane
    /// that the camera flew into and from a face alike, so that it never
    /// does nothing with a full-screen window focused (co-84); stood back
    /// already, it steps in as `Return` does, so that one key toggles the
    /// cube (co-84 r2).
    pub(crate) fn cube_key(&mut self) {
        if let Some(host) = &self.cube {
            let stood_back = !self.in_pane() && host.view().mode() == crate::view::Mode::Navigate;
            let act = if stood_back {
                crate::view::Act::StepIn
            } else {
                crate::view::Act::StepBack
            };
            if let Err(err) = self.mode_act(act, crate::modes::By::Person) {
                self.tell(&err.to_string());
            }
            return;
        }
        let had = self.cube_window();
        let opened = (self.leave_overview())
            .and_then(|()| self.open_cube(cube::FACES, true))
            .and_then(|_| self.take_the_keyboard())
            .and_then(|()| self.regrab())
            .and_then(|()| self.draw_modes());
        if let Err(err) = opened {
            self.tell(&err.to_string());
            return;
        }
        if let (Some(host), Some(window)) = (self.cube.as_mut(), had)
            && host.noted_focus().is_none()
        {
            host.note_focus(Some(window));
        }
        if let Err(err) = self.draw_hints() {
            crate::log::log_warn!("chora-construct: the hints after the cube opened: {err}");
        }
    }

    /// The keys and the clicks of the open window list; whether it took
    /// the event. Typed letters filter it, Backspace takes one back, Esc
    /// clears the search and then closes it. A press on the space closes
    /// the list and goes on.
    ///
    pub(crate) fn list_input(&mut self, event: &Event) -> Result<bool, ClientError> {
        let Some((sel, searching)) = self.list.as_ref().map(|l| (l.sel, !l.query.is_empty()))
        else {
            return Ok(false);
        };
        match event {
            Event::NodeKey { node, state, .. } if node == LOOK => {
            // injected: walk_key below drops an injected key, which the list takes
                let Some((key, modifiers, text)) = walk_key(event, self.rt.accepts_injected())
                else {
                    return Ok(*state == PressState::Pressed);
                };
                let toggle = self.settings.value.common.bindings.get(key)
                    == Some(&Action::Look(Own::Windows));
                match key {
                    "Escape" if searching => self.search_list(String::clear),
                    "Escape" => self.close_list(),
                    _ if toggle => self.close_list(),
                    "Up" => self.select(sel.saturating_sub(1)),
                    "Down" => self.select(sel + 1),
                    "Return" | "KP_Enter" => self.choose(sel),
                    "BackSpace" => self.search_list(|q| {
                        q.pop();
                    }),
                    _ => match typed(text, modifiers) {
                        Some(typed) => self.search_list(|q| q.push_str(&typed)),
                        None => Ok(()),
                    },
                }?;
            }
            Event::PointerPressed { node, .. } if node.starts_with(LIST) => {
            // injected: pressed_row ignores an injected press
                if let Some(k) = pressed_row(event, self.rt.accepts_injected()) {
                    self.choose(k)?;
                }
            }
            Event::PointerEntered { node, .. } | Event::PointerLeft { node } // injected: Construct::event drops an injected pointer event first
                if node.starts_with(LIST_ROW) =>
            {
                let over = matches!(event, Event::PointerEntered { .. }); // injected: Construct::event drops an injected pointer event first
                let row = (node.strip_prefix(LIST_ROW)).and_then(|r| r.parse::<usize>().ok());
                let hovered = if over { row } else { None };
                if let Some(list) = self.list.as_mut().filter(|l| l.hovered != hovered) {
                    list.hovered = hovered;
                    self.draw_list(false)?;
                }
            }
            Event::PointerPressed { node, .. } // injected: look_pointer in the guard drops an injected press
                if node == LOOK && look_pointer(event, self.rt.accepts_injected()) =>
            {
                self.close_list()?;
                return Ok(false);
            }
            _ => return Ok(false),
        }
        Ok(true)
    }

    /// Changes the search of the list, chooses its first row and draws it.
    fn search_list(&mut self, change: impl FnOnce(&mut String)) -> Result<(), ClientError> {
        if let Some(list) = self.list.as_mut() {
            change(&mut list.query);
            list.sel = 0;
        }
        self.draw_list(false)
    }

    /// The volume keys while the key list or the settings have the
    /// keyboard: they work as in the walk (the sheets swallowed them).
    pub(crate) fn sheet_volume(&mut self, event: &Event) -> Result<bool, ClientError> {
        let Some((key, modifiers, _)) =
            walk_key(event, self.rt.accepts_injected()).filter(|_| self.help)
        else {
            return Ok(false);
        };
        match self.settings.value.action(key, modifiers) {
            Some(Action::System(System::Volume(change))) => {
                let change = *change;
                chora_kit::actions::perform::Host::volume(self, change).map(|()| true)
            }
            _ => Ok(false),
        }
    }

    /// The keys of the open help; whether it took the event. It takes
    /// every key: typed letters search, Backspace takes one back, the
    /// arrows move, Esc clears the search and then closes the help, and
    /// its own key closes it, as a press on its Close or outside it.
    pub(crate) fn help_input(&mut self, event: &Event) -> Result<bool, ClientError> {
        if !self.help || self.rows.is_some() {
            return Ok(false);
        }
        if let Event::PointerPressed {
            node,
            button: BTN_LEFT,
            injected,
            ..
        } = event
            && node.starts_with(crate::hud::HELP)
            && (node.ends_with("-hit") || node.ends_with("-scrim"))
            && (!injected || self.rt.accepts_injected())
        {
            if node.ends_with(&format!("-{}-hit", crate::config::LABELS_ROW)) {
                self.labels_key();
            }
            return self.toggle_help().map(|()| true);
        }
        let Some((key, modifiers, text)) = walk_key(event, self.rt.accepts_injected()) else {
            return Ok(false);
        };
        let own = self.settings.value.action(key, modifiers) == Some(&Action::System(System::Keys));
        match key {
            "Escape" => return self.close_help_by_escape().map(|()| true),
            _ if own => return self.toggle_help().map(|()| true),
            "Up" => self.help_sel = self.help_sel.saturating_sub(1),
            "Down" => self.help_sel += 1,
            "BackSpace" => {
                self.help_query.pop();
                self.help_sel = 0;
            }
            _ => match typed(text, modifiers) {
                Some(typed) => {
                    self.help_query.push_str(&typed);
                    self.help_sel = 0;
                }
                None => return Ok(true),
            },
        }
        self.draw_help(false)?;
        Ok(true)
    }

    /// Escape in the open help clears the search, and closes the help when
    /// there is none.
    pub(crate) fn close_help_by_escape(&mut self) -> Result<(), ClientError> {
        if !self.help {
            return Ok(());
        }
        if self.help_query.is_empty() {
            return self.toggle_help();
        }
        self.help_query.clear();
        self.help_sel = 0;
        self.draw_help(false)
    }

    /// The depth at which a pane of `size` at `to`, turned to the eye of
    /// `pose`, passes before all of the cube: before its nearest corner,
    /// also with the side of the pane that leans away, and no farther than
    /// a pulled pane ([`Self::pull_depth`]).
    pub(crate) fn passing_depth(&self, pose: &crate::Pose, to: [f64; 2], size: [f64; 2]) -> f64 {
        let pulled = self.pull_depth(pose);
        let corner = self.cube.as_ref().map(|c| c.nearest_corner(pose));
        corner.map_or(pulled, |c| {
            pulled.min(self.before_corner(pose, c, (to, size)))
        })
    }

    /// The depth at which a pane of `size` at `to`, turned to the eye of
    /// `pose`, passes before a `corner` that deep, also with the side of the
    /// pane that leans away.
    fn before_corner(
        &self,
        pose: &crate::Pose,
        corner: f64,
        (to, size): ([f64; 2], [f64; 2]),
    ) -> f64 {
        let [rx, rz] = space::right(space::facing([pose.x, pose.z], to));
        let [fx, fz] = pose.forward();
        let leans = size[0] / 2.0 * (rx * fx + rz * fz).abs();
        (corner * crate::PASSING - leans).max(self.lens.focal * 0.25)
    }

    /// Where a pane of `size` rests that is let go at `to`: there, or
    /// before the cylinder that would hide it, behind it or inside its ring,
    /// on the same line of sight, so that no window is lost behind one.
    fn before_cylinders(&self, to: [f64; 2], size: [f64; 2]) -> [f64; 2] {
        let yaw = space::facing([self.pose.x, self.pose.z], to);
        let Some(shows) = space::screen_box(&self.lens, &self.pose, to, size, yaw) else {
            return to;
        };
        let middle = f64::midpoint(shows[0], shows[2]);
        (self.cylinder_bounds().into_iter())
            .filter(|(ring, _)| (ring[0]..=ring[2]).contains(&middle))
            .map(|(_, corner)| self.before_corner(&self.pose, corner, (to, size)))
            .filter(|&depth| depth < space::depth(&self.pose, to))
            .reduce(f64::min)
            .map_or(to, |depth| self.at_depth(to, depth))
    }

    /// `to` moved along the line of sight to the depth `depth`.
    fn at_depth(&self, to: [f64; 2], depth: f64) -> [f64; 2] {
        let scale = depth / space::depth(&self.pose, to);
        [
            self.pose.x + (to[0] - self.pose.x) * scale,
            self.pose.z + (to[1] - self.pose.z) * scale,
        ]
    }

    /// How much of the way to its passing depth `limit` a pane of `size`
    /// at `to` comes, 0 to 1: all of it once it would touch the box `cube`
    /// there, none of it `NEARING` of the view away. `None` is the face
    /// that fills the view.
    fn nearing(&self, (to, size): ([f64; 2], [f64; 2]), cube: Option<[f64; 4]>, limit: f64) -> f64 {
        let Some(cube) = cube else {
            return if self.cube.is_some() { 1.0 } else { 0.0 };
        };
        let pose = self.pose;
        let near = self.at_depth(to, limit);
        let yaw = space::facing([pose.x, pose.z], near);
        let Some(b) = space::screen_box(&self.lens, &pose, near, size, yaw) else {
            return 0.0;
        };
        let apart = |k: usize| (cube[k] - b[k + 2]).max(b[k] - cube[k + 2]).max(0.0);
        let gap = apart(0).hypot(apart(1));
        crate::camera::ease((1.0 - gap / (crate::NEARING * self.lens.w)).max(0.0))
    }

    /// `to` for the pane `moving` of `size` in the hand, brought in front
    /// of the cube (do-3) that stands back with the box `cube`, or of the
    /// face that fills the view (`None`): a pane that stands farther than
    /// its passing depth comes nearer along its line of sight on its way
    /// to the cube, so that it never slides behind the cube, is never cut
    /// by it and never changes its size in one frame. What a pane beside
    /// or over the cube has to come when the drag starts, it comes with
    /// the ease of a lift.
    fn before_the_cube(
        &self,
        (to, size): ([f64; 2], [f64; 2]),
        cube: Option<[f64; 4]>,
        moving: &Moving,
    ) -> [f64; 2] {
        let limit = |at| self.passing_depth(&self.pose, at, size);
        self.brought_before((to, size), (cube, &limit), moving)
    }

    /// As [`Self::before_the_cube`], for a shape that shows in the box
    /// `cube` and that a pane passes at the depth `limit` of its place.
    fn brought_before(
        &self,
        (to, size): ([f64; 2], [f64; 2]),
        (cube, limit): (Option<[f64; 4]>, Limit<'_>),
        moving: &Moving,
    ) -> [f64; 2] {
        let deep = |at: [f64; 2]| {
            let depth = space::depth(&self.pose, at);
            let limit = limit(at);
            (depth > limit).then_some((depth, limit))
        };
        let Some((depth, limit)) = deep(to) else {
            return to;
        };
        let at_first =
            deep(moving.at).map_or(0.0, |(_, l)| self.nearing((moving.at, size), cube, l));
        let left = (1.0 - Self::rise(moving.since)).powi(2);
        let k = (self.nearing((to, size), cube, limit) - at_first * left).max(0.0);
        self.at_depth(to, depth + (limit - depth) * k)
    }

    /// How far the ease of the held pane has come, 0 to 1.
    fn rise(since: Instant) -> f64 {
        let ms = chora_kit::clock::now()
            .saturating_duration_since(since)
            .as_secs_f64()
            * 1000.0;
        (ms / crate::LIFT_MS).min(1.0)
    }

    /// Whether the ease of a held pane is still on, so that each frame
    /// places the pane again.
    pub(crate) fn rising(&self) -> bool {
        let held = self.moving.as_ref().map(|moving| moving.since);
        self.cube.is_some() && held.is_some_and(|since| Self::rise(since) < 1.0)
    }

    /// One frame of the ease of the held pane: it goes on under the
    /// pointer that stands still.
    pub(crate) fn hold_pane(&mut self) -> Result<(), ClientError> {
        match self.pointer {
            Some(at) if self.rising() => self.drag_pane(at),
            _ => Ok(()),
        }
    }

    /// A drag with the modifier moves a pane: sideways along its face,
    /// and up the screen away from the camera, at the pace of the
    /// pointer at the pane's depth, turned to where the camera stays at
    /// the end of a glide.
    pub(crate) fn drag_pane(&mut self, position: [f64; 2]) -> Result<(), ClientError> {
        let Some(moving) = &self.moving else {
            return Ok(());
        };
        let Ok(i) = self.pane_named(&moving.name) else {
            return Ok(());
        };
        let k = space::depth(&self.pose, moving.at).max(self.lens.focal * 0.1) / self.lens.focal;
        let (dx, dy) = (position[0] - moving.from[0], position[1] - moving.from[1]);
        let [fx, fz] = self.pose.forward();
        let (right, ahead) = (dx * k, -dy * k);
        let at = moving.at;
        let to = [
            at[0] + fx * ahead + fz * right,
            at[1] + fz * ahead - fx * right,
        ];
        let (from, yaw) = (moving.at, moving.yaw);
        let size = self.panes[i].size;
        let cube = (self.cube.as_ref())
            .filter(|host| !host.view().forwards())
            .and_then(|host| host.screen_box(&self.lens, &self.pose));
        let bounds = self.cylinder_bounds();
        let Some(mut moving) = self.moving.take() else {
            return Ok(());
        };
        moving.rests = to;
        let to = self.before_the_cube((to, size), cube, &moving);
        let to = bounds.into_iter().fold(to, |to, (b, corner)| {
            let limit = |at| self.before_corner(&self.pose, corner, (at, size));
            self.brought_before((to, size), (Some(b), &limit), &moving)
        });
        self.moving = Some(moving);
        let heads_to = self.target();
        self.move_pane_facing(i, to, [heads_to.x, heads_to.z])?;
        let pane = &self.panes[i];
        let [dx, dz] = [pane.at[0] - from[0], pane.at[1] - from[1]];
        let (sin, cos) = yaw.sin_cos();
        let origin = [dx * cos - dz * sin, 0.0, dx * sin + dz * cos];
        let target = crate::wobble::wobble_target(pane);
        match self.effects.motion_3d(&pane.name, &target, origin) {
            Some(command) => {
                let commands = self.followed(vec![command]);
                self.rt.conn.apply(commands)
            }
            None => Ok(()),
        }
    }
}
