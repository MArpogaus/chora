//! Protocols that need little policy: idle notification and inhibition,
//! text input and input methods, fractional scale, cursor shapes, the
//! foreign toplevel list, activation requests and the requests of
//! toplevels.
//!
//! Requests that change a window, for example fullscreen or activation, go
//! to plugins as `surface.requested`; the core changes nothing by itself.

use std::sync::atomic::Ordering;

use crate::{client::ClientState, state::State};
use chora_scene::{Event, SurfaceRequest};

use smithay::{
    desktop::{
        PopupKind, PopupManager, Window, layer_map_for_output,
        utils::{bbox_from_surface_tree, with_surfaces_surface_tree},
    },
    input::tablet::TabletSeatHandler,
    output::Output,
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    utils::{Logical, Point, Rectangle, Size},
    wayland::{
        compositor::{SurfaceData, with_states},
        foreign_toplevel_list::{ForeignToplevelListHandler, ForeignToplevelListState},
        fractional_scale::{FractionalScaleHandler, with_fractional_scale},
        idle_inhibit::IdleInhibitHandler,
        idle_notify::{IdleNotifierHandler, IdleNotifierState},
        input_method::{InputMethodHandler, PopupSurface as ImePopupSurface},
        seat::WaylandFocus,
        shell::xdg::ToplevelSurface,
        text_input::TextInputActivation,
        xdg_activation::{
            XdgActivationHandler, XdgActivationState, XdgActivationToken, XdgActivationTokenData,
        },
    },
};

/// The most requests of one surface that wait for its `surface.created`;
/// beyond it a request is dropped, so a client that never commits cannot
/// fill the memory of the core.
const MAX_EARLY_REQUESTS: usize = 64;

impl State {
    /// Whether the plugins got the `surface.created` of a toplevel.
    pub fn announced(&self, id: &str) -> bool {
        self.scene.node(id).is_some() && !self.unannounced.iter().any(|(s, _)| s == id)
    }

    /// Tells plugins what a client asks for. A request before
    /// `surface.created` waits for it.
    pub fn request(&mut self, toplevel: &ToplevelSurface, request: SurfaceRequest) {
        self.request_on(toplevel, request, None);
    }

    /// As [`Self::request`], with the output that the client names for its
    /// full screen.
    pub fn request_on(
        &mut self,
        toplevel: &ToplevelSurface,
        request: SurfaceRequest,
        output: Option<&smithay::reexports::wayland_server::protocol::wl_output::WlOutput>,
    ) {
        let Some(surface) = self.surface_id(toplevel.wl_surface()) else {
            return;
        };
        let output = output.and_then(Output::from_resource).map(|o| o.name());
        let mut event = requested(surface.clone(), request, output);
        if let Event::SurfaceRequested { asked, .. } = &mut event {
            *asked &= self.lock.is_none();
        }
        if self.announced(&surface) {
            self.emit(&event);
        } else {
            let queued = self.early_requests.entry(surface).or_default();
            if queued.len() < MAX_EARLY_REQUESTS {
                queued.push(event);
            }
        }
    }

    /// Sends the requests that a client made before `surface.created`.
    pub fn send_early_requests(&mut self, surface: &str) {
        for event in self.early_requests.remove(surface).unwrap_or_default() {
            self.emit(&event);
        }
    }

    /// Answers a request that the protocol wants a configure for. Before
    /// the initial configure, the first commit sends it.
    pub fn answer(toplevel: &ToplevelSurface) {
        if toplevel.is_initial_configure_sent() {
            toplevel.send_configure();
        }
    }

    /// Ends the inhibition of surfaces that went without a word, for
    /// example with a client that crashed: Wayland tells the core only of
    /// an inhibitor that its client destroys.
    pub fn forget_dead_inhibitors(&mut self) {
        if !self.idle_inhibitors.iter().all(Resource::is_alive) {
            self.update_idle_inhibit();
        }
    }

    /// Updates the inhibition of idleness: any live surface that asks for
    /// it inhibits, for example a video player.
    fn update_idle_inhibit(&mut self) {
        self.idle_inhibitors.retain(Resource::is_alive);
        let inhibited = !self.idle_inhibitors.is_empty();
        self.idle_notifier_state.set_is_inhibited(inhibited);
    }

    /// Adds a toplevel to the foreign toplevel list and to
    /// `wlr-foreign-toplevel-management`, for taskbars.
    pub fn list_toplevel(&mut self, id: &str) {
        let info = self.surface_info(id);
        let handle = self.foreign_toplevel_list_state.new_toplevel::<Self>(
            info.title.clone().unwrap_or_default(),
            info.app_id.clone().unwrap_or_default(),
        );
        self.foreign_toplevels.insert(id.into(), handle);
        let states = self.taskbar_states(id);
        self.foreign_toplevel_manager_state.add(id, info, states);
    }

    /// Tells taskbars a new title or application id.
    pub fn relist_toplevel(&mut self, id: &str) {
        let info = self.surface_info(id);
        if let Some(handle) = self.foreign_toplevels.get(id) {
            handle.send_title(info.title.as_deref().unwrap_or_default());
            handle.send_app_id(info.app_id.as_deref().unwrap_or_default());
            handle.send_done();
        }
        self.foreign_toplevel_manager_state.set_info(id, info);
    }

    /// Removes a destroyed toplevel from the lists of the taskbars.
    pub fn unlist_toplevel(&mut self, id: &str) {
        if let Some(handle) = self.foreign_toplevels.remove(id) {
            self.foreign_toplevel_list_state.remove_toplevel(&handle);
        }
        self.foreign_toplevel_manager_state.remove(id);
    }
}

impl ForeignToplevelListHandler for State {
    fn foreign_toplevel_list_state(&mut self) -> &mut ForeignToplevelListState {
        &mut self.foreign_toplevel_list_state
    }
}

impl IdleNotifierHandler for State {
    fn idle_notifier_state(&mut self) -> &mut IdleNotifierState<Self> {
        &mut self.idle_notifier_state
    }
}

impl IdleInhibitHandler for State {
    fn inhibit(&mut self, surface: WlSurface) {
        self.idle_inhibitors.push(surface);
        self.update_idle_inhibit();
    }

    fn uninhibit(&mut self, surface: WlSurface) {
        self.idle_inhibitors.retain(|s| *s != surface);
        self.update_idle_inhibit();
    }
}

impl TextInputActivation for State {}

/// Cursor shapes need it; tablets come later.
impl TabletSeatHandler for State {
    type ToolFocus = WlSurface;
}

impl InputMethodHandler for State {
    fn new_popup(&mut self, surface: ImePopupSurface) {
        self.place_candidates(&surface);
        if let Err(err) = self.popups.track_popup(PopupKind::from(surface)) {
            tracing::warn!(?err, "an input method popup failed");
        }
    }

    fn dismiss_popup(&mut self, surface: ImePopupSurface) {
        if let Some(parent) = surface.get_parent().map(|p| p.surface.clone()) {
            let _ = PopupManager::dismiss_popup(&parent, &PopupKind::from(surface));
        }
    }

    fn popup_repositioned(&mut self, surface: ImePopupSurface) {
        self.place_candidates(&surface);
    }

    fn parent_geometry(&self, parent: &WlSurface) -> Rectangle<i32, Logical> {
        self.windows
            .values()
            .find(|w| w.wl_surface().as_deref() == Some(parent))
            .map(Window::geometry)
            .unwrap_or_default()
    }
}

impl State {
    /// Places the popup of an input method, as a list of candidates, at the
    /// text cursor: under it, or above it where more of the popup fits, and
    /// inside the area that the popups of the window have. Runs when the
    /// cursor moves and when the popup commits, as with a longer list.
    pub(crate) fn place_candidates(&self, popup: &ImePopupSurface) {
        let Some(parent) = popup.get_parent() else {
            return;
        };
        let origin = parent.location.loc;
        let mut cursor = popup.text_input_rectangle();
        cursor.loc -= origin;
        let list = bbox_from_surface_tree(popup.wl_surface(), (0, 0));
        let area = self.popup_area(&parent.surface);
        let place = candidates_at(cursor, list.size, area);
        popup.set_location(place - list.loc + origin);
    }
}

/// The corner of a list of a size at a text cursor in an area, if one is
/// known.
fn candidates_at(
    cursor: Rectangle<i32, Logical>,
    size: Size<i32, Logical>,
    area: Option<Rectangle<i32, Logical>>,
) -> Point<i32, Logical> {
    let below = cursor.loc.y + cursor.size.h;
    let Some(area) = area else {
        return (cursor.loc.x, below).into();
    };
    let end = area.loc + area.size;
    let (over, under) = (cursor.loc.y - area.loc.y, end.y - below);
    let y = if size.h <= under || under >= over {
        below
    } else {
        cursor.loc.y - size.h
    };
    let inside = |at: i32, size: i32, from: i32, to: i32| at.min(to - size).max(from);
    let x = inside(cursor.loc.x, size.w, area.loc.x, end.x);
    (x, inside(y, size.h, area.loc.y, end.y)).into()
}

impl FractionalScaleHandler for State {
    /// A new surface hears the scale of the output that the person works on,
    /// where a window opens; [`State::tell_scales`] tells it the scale of
    /// the output that then shows it.
    fn new_fractional_scale(&mut self, surface: WlSurface) {
        let scale = self
            .output_in_use()
            .map_or(1.0, |o| o.current_scale().fractional_scale());
        with_states(&surface, |states| prefer_scale(states, scale));
    }
}

impl State {
    /// Tells the surfaces their preferred scale after a scale changed.
    pub fn update_preferred_scales(&self) {
        for output in &self.all_outputs() {
            self.tell_scales(output);
        }
    }

    /// Tells the surfaces that an output shows their preferred scale: the
    /// scale of the output, and to a window that several outputs show the
    /// largest of theirs. A window that no output shows keeps its scale.
    pub fn tell_scales(&self, output: &Output) {
        let scale = output.current_scale().fractional_scale();
        let shown: Vec<_> = (self.all_outputs().iter())
            .filter_map(|o| {
                let windows = self.shown_windows.get(&o.name())?;
                Some((windows, o.current_scale().fractional_scale()))
            })
            .collect();
        for id in self.shown_windows.get(&output.name()).into_iter().flatten() {
            let on = shown.iter().filter(|(windows, _)| windows.contains(id));
            let scale = on.map(|(_, scale)| *scale).fold(scale, f64::max);
            if let Some(window) = self.windows.get(id) {
                window.with_surfaces(|_, states| prefer_scale(states, scale));
            }
        }
        for layer in layer_map_for_output(output).layers() {
            layer.with_surfaces(|_, states| prefer_scale(states, scale));
        }
        if let Some(surface) = self.lock.as_ref().and_then(|l| l.surface(output)) {
            with_surfaces_surface_tree(surface, |_, states| prefer_scale(states, scale));
        }
    }
}

/// Sets the preferred fractional scale of a surface. The client hears of
/// a change only.
fn prefer_scale(states: &SurfaceData, scale: f64) {
    with_fractional_scale(states, |fractional| {
        fractional.set_preferred_scale(scale);
    });
}

impl XdgActivationHandler for State {
    fn activation_state(&mut self) -> &mut XdgActivationState {
        &mut self.activation_state
    }

    /// Keeps a token of a client of a client socket only with the serial of
    /// its last key or button press, so that a container cannot take the
    /// focus without input of the user. Other clients keep every token.
    /// One press gives one token.
    fn token_created(&mut self, _token: XdgActivationToken, data: XdgActivationTokenData) -> bool {
        let id = data.client_id.clone();
        let client = id.clone().and_then(|id| {
            self.display_handle
                .backend_handle()
                .get_client_data(id)
                .ok()
        });
        let Some(client) = client
            .as_ref()
            .and_then(|c| c.downcast_ref::<ClientState>())
        else {
            return true;
        };
        self.stamp_press(client, &data);
        let focused = self
            .seat
            .get_keyboard()
            .and_then(|k| k.current_focus())
            .and_then(|s| self.display_handle.get_client(Resource::id(&s)).ok())
            .map(|c| c.id());
        let allowed = token_allowed(
            client,
            data.serial.map(|(s, _)| u32::from(s)),
            focused == id,
            self.last_real_press.map(u32::from),
        );
        if allowed && client.name.is_some() {
            client.last_press.store(0, Ordering::Relaxed);
        }
        allowed
    }

    /// Passes the request to plugins; a token works once, within 10 s and
    /// only while its client still has the keyboard focus.
    /// Before `surface.created`, the token belongs to that event.
    fn request_activation(
        &mut self,
        token: XdgActivationToken,
        token_data: XdgActivationTokenData,
        surface: WlSurface,
    ) {
        self.activation_state.remove_token(&token);
        if self.is_layer_surface(&surface) {
            if self.on_demand_layer(&surface) && self.layer_may_take_keyboard(&token_data, &surface)
            {
                self.set_layer_focus(Some(surface));
                if let Some(act) = &mut self.last_act {
                    act.used = true;
                }
            }
            return;
        }
        if !self.token_use_allowed(&token_data) {
            return;
        }
        if let Some(id) = self.surface_id(&surface).filter(|id| self.announced(id)) {
            let asked = self.asked_by_the_person(&token_data);
            self.emit(&Event::SurfaceRequested {
                surface: id,
                request: SurfaceRequest::Activate,
                output: None,
                asked,
            });
            return;
        }
        self.pending_activations.retain(|(s, _)| *s != surface);
        let of_a_program = token_data.client_id.is_some();
        let asked = self.lock.is_none()
            && (self.last_press_of_the_person(&token_data, MAX_START_AGE)
                || of_a_program && self.names_the_last_press(&token_data));
        let activation = Activation {
            token: token.as_str().to_owned(),
            asked,
        };
        self.pending_activations.push((surface, activation));
    }
}

/// Whether a client may keep an activation token with a serial: a client
/// of a client socket needs the serial of its last press.
fn token_allowed(
    client: &ClientState,
    serial: Option<u32>,
    focused: bool,
    act: Option<u32>,
) -> bool {
    client.name.is_none()
        || (focused
            && serial.is_some_and(|s| crate::security::last_press(client, s) && act == Some(s)))
}

/// How old the last real press may be when a token takes it as its act.
pub(crate) const ACT_AGE: std::time::Duration = std::time::Duration::from_secs(2);

/// The activation of a toplevel that no plugin knows yet.
pub(crate) struct Activation {
    /// The token that the client activated with.
    pub token: String,
    /// Whether the token carries the last press of the person.
    pub asked: bool,
}

/// The act that a token carries: the serial of the press and the time of
/// the mint.
pub(crate) struct ActStamp {
    pub serial: u32,
    pub at: std::time::Instant,
}

/// The newest real press at the mint of a token that the person stands
/// behind: a token of `activation.token`, with which their programs start,
/// or one that a client minted for the press that it got.
pub(crate) struct PressStamp(pub Option<u32>);

/// The event of a request that needs no token. A taskbar asks for the
/// person who clicked it.
fn requested(surface: String, request: SurfaceRequest, output: Option<String>) -> Event {
    Event::SurfaceRequested {
        surface,
        request,
        output,
        asked: request == SurfaceRequest::Activate,
    }
}

/// How long a token may wait between creation and use for a client of a
/// client socket, and how long any token answers the press that it names.
pub(crate) const MAX_TOKEN_AGE: std::time::Duration = std::time::Duration::from_secs(10);

/// How long the token of a start waits for the window of its program. A
/// cold first start takes far longer than [`MAX_TOKEN_AGE`], and the place
/// of the start and its message hang on the token. That window is asked for
/// as long as the person presses nothing after the start: they wait for it,
/// and it takes no word from them. For a layer surface and for a window that
/// shows already, a token answers a press for [`MAX_TOKEN_AGE`] only.
pub(crate) const MAX_START_AGE: std::time::Duration = std::time::Duration::from_secs(300);

/// The most tokens of starts that wait; a new one drops the oldest.
pub(crate) const MAX_STARTS: usize = 256;

impl State {
    /// Whether a kept token may still activate: a token of a client of a
    /// client socket works for 10 s and only while that client still has
    /// the keyboard focus.
    fn token_use_allowed(&self, data: &XdgActivationTokenData) -> bool {
        let Some(id) = data.client_id.clone() else {
            return true;
        };
        let client = self
            .display_handle
            .backend_handle()
            .get_client_data(id.clone())
            .ok();
        let named = client
            .as_ref()
            .and_then(|c| c.downcast_ref::<ClientState>())
            .is_some_and(|c| c.name.is_some());
        if !named {
            return true;
        }
        let focused = self
            .seat
            .get_keyboard()
            .and_then(|k| k.current_focus())
            .and_then(|s| self.display_handle.get_client(Resource::id(&s)).ok())
            .is_some_and(|c| c.id() == id);
        token_focused_and_fresh(focused, data.timestamp.elapsed())
    }
}

/// A token of a client socket client needs the focus right now and an age
/// of at most 10 s.
fn token_focused_and_fresh(focused: bool, age: std::time::Duration) -> bool {
    focused && age <= MAX_TOKEN_AGE
}

impl State {
    /// Whether a token with an act may give the keyboard to an on-demand
    /// layer surface: the client is unnamed, the session is not locked, and
    /// the token carries the last press of the person, unused.
    fn layer_may_take_keyboard(&self, data: &XdgActivationTokenData, surface: &WlSurface) -> bool {
        let unused = self.last_act.as_ref().is_some_and(|act| !act.used);
        self.lock.is_none()
            && !crate::security::named(&self.display_handle, surface)
            && unused
            && self.last_press_of_the_person(data, MAX_TOKEN_AGE)
    }

    /// Whether a token carries an act of the person that is at most
    /// `max_age` old and still their last real press: a later press means
    /// that they moved on.
    fn last_press_of_the_person(
        &self,
        data: &XdgActivationTokenData,
        max_age: std::time::Duration,
    ) -> bool {
        let Some(stamp) = data.user_data.get::<ActStamp>() else {
            return false;
        };
        let act = self.last_act.as_ref().map(|act| u32::from(act.serial));
        self.time.now().saturating_duration_since(stamp.at) <= max_age
            && act == Some(stamp.serial)
            && self.last_real_press.map(u32::from) == Some(stamp.serial)
    }

    /// How long ago the person last pressed a key or a button, in
    /// milliseconds; none when they never did and behind the lock.
    pub(crate) fn since_the_last_press(&self) -> Option<u64> {
        let pressed = self.time.pressed.filter(|_| self.lock.is_none())?;
        let ago = self.time.now().saturating_duration_since(pressed);
        u64::try_from(ago.as_millis()).ok()
    }

    /// Stamps a token of a client that names the last press of the person,
    /// or the release of it. A client that names no input, or an old one,
    /// asks on its own.
    fn stamp_press(&self, client: &ClientState, data: &XdgActivationTokenData) {
        let press = client.last_press.load(Ordering::Relaxed);
        let named = data.serial.as_ref().is_some_and(|(serial, _)| {
            [press, client.last_input.load(Ordering::Relaxed)].contains(&u32::from(*serial))
        });
        if named && self.last_real_press.map(u32::from) == Some(press) {
            data.user_data
                .insert_if_missing_threadsafe(|| PressStamp(Some(press)));
        }
    }

    /// Whether a token names the last press of the person and is not too old.
    fn names_the_last_press(&self, data: &XdgActivationTokenData) -> bool {
        let press = self.last_real_press.map(u32::from);
        self.age(data) <= MAX_TOKEN_AGE
            && (data.user_data.get::<PressStamp>()).is_some_and(|stamp| stamp.0 == press)
    }

    /// Whether the person stands behind an activation and pressed nothing
    /// since, so that it takes the keyboard from no word that they type.
    ///
    /// Many programs activate with a token of their own, which names no
    /// press. Such an activation counts as the answer to the last command
    /// of the person: a start of theirs whose token waits, as a program
    /// that runs already loses it, or a click on a node or a bar, as on a
    /// notice or a tray icon. A token that no act of theirs carries, as of
    /// a script, counts for its own program only. Nobody asks behind the
    /// lock.
    fn asked_by_the_person(&self, data: &XdgActivationTokenData) -> bool {
        let of_an_act = |data: &XdgActivationTokenData| {
            data.client_id.is_some() || data.user_data.get::<ActStamp>().is_some()
        };
        let waits =
            |data: &XdgActivationTokenData| of_an_act(data) && self.names_the_last_press(data);
        self.lock.is_none()
            && (self.names_the_last_press(data)
                || self.last_press_was_a_click_on_a_command()
                || self.activation_state.tokens().any(|(_, data)| waits(data)))
    }

    /// Whether the last press of the person was a click that a client took
    /// as a command, at most `MAX_TOKEN_AGE` ago: nobody clicks in the
    /// middle of a word, as they may press a key of a field.
    fn last_press_was_a_click_on_a_command(&self) -> bool {
        self.last_act.as_ref().is_some_and(|act| {
            Some(act.serial) == self.last_real_press
                && self.last_hand == crate::state::Hand::Pointer
                && self.time.now().saturating_duration_since(act.at) <= MAX_TOKEN_AGE
        })
    }

    /// How long ago a token was made.
    fn age(&self, data: &XdgActivationTokenData) -> std::time::Duration {
        self.time.now().saturating_duration_since(data.timestamp)
    }

    /// The core forgets the unused tokens of no client that are `max_age`
    /// old, at zero all of them. A program of `choractl run` activates at
    /// its start; a token nobody used must not live for the life of the
    /// core. Tokens with a client stay: that client decides when to use
    /// them.
    pub(crate) fn forget_unused_tokens(&mut self, max_age: std::time::Duration) {
        let now = self.time.now();
        self.activation_state.retain_tokens(|_, data| {
            data.client_id.is_some() || now.saturating_duration_since(data.timestamp) < max_age
        });
    }

    /// Makes room for the token of a start: the ones that are too old go,
    /// and the oldest when [`MAX_STARTS`] wait.
    pub(crate) fn make_room_for_a_start(&mut self) {
        self.forget_unused_tokens(MAX_START_AGE);
        let waiting = (self.activation_state.tokens())
            .filter(|(_, data)| data.client_id.is_none())
            .map(|(token, data)| (data.timestamp, token.clone()));
        let waiting: Vec<_> = waiting.collect();
        if waiting.len() < MAX_STARTS {
            return;
        }
        if let Some((_, oldest)) = waiting.into_iter().min_by_key(|(at, _)| *at) {
            self.activation_state.remove_token(&oldest);
        }
    }
}

#[cfg(test)]
mod tests;
