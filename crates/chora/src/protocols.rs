//! Protocols that need little policy: idle notification and inhibition,
//! text input and input methods, fractional scale, cursor shapes, the
//! foreign toplevel list, activation requests and the requests of
//! toplevels.
//!
//! Requests that change a window, for example fullscreen or activation, go
//! to plugins as `surface.requested`; the core changes nothing by itself.

use crate::state::{ClientState, State};
use chora_scene::{Event, SurfaceRequest};

use smithay::{
    desktop::{PopupKind, PopupManager, Window, layer_map_for_output},
    input::tablet::TabletSeatHandler,
    reexports::wayland_server::{Resource, protocol::wl_surface::WlSurface},
    utils::{Logical, Rectangle},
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
        xdg_foreign::{XdgForeignHandler, XdgForeignState},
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
        let Some(surface) = self.surface_id(toplevel.wl_surface()) else {
            return;
        };
        if self.announced(&surface) {
            self.emit(&Event::SurfaceRequested { surface, request });
        } else {
            let queued = self.early_requests.entry(surface).or_default();
            if queued.len() < MAX_EARLY_REQUESTS {
                queued.push(request);
            }
        }
    }

    /// Sends the requests that a client made before `surface.created`.
    pub fn send_early_requests(&mut self, surface: &str) {
        for request in self.early_requests.remove(surface).unwrap_or_default() {
            self.emit(&Event::SurfaceRequested {
                surface: surface.into(),
                request,
            });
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

impl XdgForeignHandler for State {
    fn xdg_foreign_state(&mut self) -> &mut XdgForeignState {
        &mut self.xdg_foreign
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
        if let Err(err) = self.popups.track_popup(PopupKind::from(surface)) {
            tracing::warn!(?err, "an input method popup failed");
        }
    }

    fn dismiss_popup(&mut self, surface: ImePopupSurface) {
        if let Some(parent) = surface.get_parent().map(|p| p.surface.clone()) {
            let _ = PopupManager::dismiss_popup(&parent, &PopupKind::from(surface));
        }
    }

    fn popup_repositioned(&mut self, _surface: ImePopupSurface) {}

    fn parent_geometry(&self, parent: &WlSurface) -> Rectangle<i32, Logical> {
        self.windows
            .values()
            .find(|w| w.wl_surface().as_deref() == Some(parent))
            .map(Window::geometry)
            .unwrap_or_default()
    }
}

impl FractionalScaleHandler for State {
    /// The preferred scale of a surface is the scale of the first output.
    fn new_fractional_scale(&mut self, surface: WlSurface) {
        with_states(&surface, |states| prefer_scale(states, self.first_scale()));
    }
}

impl State {
    /// The scale of the first output, or 1.
    fn first_scale(&self) -> f64 {
        self.outputs
            .first()
            .map_or(1.0, |o| o.current_scale().fractional_scale())
    }

    /// Tells the surfaces their preferred scale after a scale changed: the
    /// scale of the first output to toplevels, and the scale of their output
    /// to layer surfaces.
    pub fn update_preferred_scales(&self) {
        let scale = self.first_scale();
        for window in self.windows.values() {
            window.with_surfaces(|_, states| prefer_scale(states, scale));
        }
        for output in &self.all_outputs() {
            let scale = output.current_scale().fractional_scale();
            for layer in layer_map_for_output(output).layers() {
                layer.with_surfaces(|_, states| prefer_scale(states, scale));
            }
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
            client
                .last_press
                .store(0, std::sync::atomic::Ordering::Relaxed);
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
        let toplevel = self
            .windows
            .values()
            .filter_map(Window::toplevel)
            .find(|t| *t.wl_surface() == surface)
            .cloned();
        if let Some(toplevel) = toplevel
            && self
                .surface_id(&surface)
                .is_some_and(|id| self.announced(&id))
        {
            self.request(&toplevel, SurfaceRequest::Activate);
            return;
        }
        self.pending_activations.retain(|(s, _)| *s != surface);
        let asked = self.last_press_of_the_person(&token_data);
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

/// How long a token may wait between creation and use: for a client of a
/// client socket, and for the unused tokens `choractl run` leaves behind.
pub(crate) const MAX_TOKEN_AGE: std::time::Duration = std::time::Duration::from_secs(10);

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
            && self.last_press_of_the_person(data)
    }

    /// Whether a token carries an act of the person that is at most
    /// `MAX_TOKEN_AGE` old and still their last real press: a later press
    /// means that they moved on.
    fn last_press_of_the_person(&self, data: &XdgActivationTokenData) -> bool {
        let Some(stamp) = data.user_data.get::<ActStamp>() else {
            return false;
        };
        let act = self.last_act.as_ref().map(|act| u32::from(act.serial));
        self.time.now().saturating_duration_since(stamp.at) <= MAX_TOKEN_AGE
            && act == Some(stamp.serial)
            && self.last_real_press.map(u32::from) == Some(stamp.serial)
    }

    /// The core forgets the unused tokens of no client that are older than
    /// `max_age`. A program of `choractl run` activates at its start; a
    /// token nobody used must not live for the life of the core. Tokens
    /// with a client stay: that client decides when to use them.
    pub(crate) fn forget_unused_tokens(&mut self, max_age: std::time::Duration) {
        self.activation_state.retain_tokens(|_, data| {
            data.client_id.is_some() || data.timestamp.elapsed() <= max_age
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Core, wayland::Wayland};

    /// A program can end, or destroy its surface, without a word about its
    /// inhibitor. The screen must still lock when the person walks away.
    #[test]
    fn a_dead_surface_inhibits_no_idleness() {
        let mut core = Core::new();
        let mut player = Wayland::connect(&mut core);
        let video = player.toplevel(&mut core, "video");
        let advert = player.toplevel(&mut core, "advert");
        let _on_video = player.inhibit_idle(&mut core, &video.surface);
        let _on_advert = player.inhibit_idle(&mut core, &advert.surface);
        player.destroy(&mut core, &advert);
        assert!(core.state.idle_notifier_state.is_inhibited(), "the video");
        player.destroy(&mut core, &video);
        assert!(!core.state.idle_notifier_state.is_inhibited(), "no surface");

        let video = player.toplevel(&mut core, "video");
        let _on_video = player.inhibit_idle(&mut core, &video.surface);
        assert!(core.state.idle_notifier_state.is_inhibited(), "the video");
        drop(player);
        core.dispatch();
        core.dispatch();
        assert!(!core.state.idle_notifier_state.is_inhibited(), "no client");
    }

    #[test]
    fn a_client_socket_keeps_a_token_only_with_its_last_press_and_the_focus() {
        let named = ClientState {
            name: Some("agent".into()),
            ..ClientState::default()
        };
        named
            .last_press
            .store(7, std::sync::atomic::Ordering::Relaxed);
        assert!(!token_allowed(&named, None, true, Some(7)));
        assert!(!token_allowed(&named, Some(6), true, Some(7)));
        assert!(
            !token_allowed(&named, Some(7), false, Some(7)),
            "without the focus"
        );
        assert!(
            !token_allowed(&named, Some(7), true, Some(6)),
            "an injected press"
        );
        assert!(!token_allowed(&named, Some(7), true, None), "no real press");
        assert!(token_allowed(&named, Some(7), true, Some(7)));
        named
            .last_press
            .store(0, std::sync::atomic::Ordering::Relaxed);
        assert!(
            !token_allowed(&named, Some(0), true, Some(0)),
            "no press at all"
        );
        assert!(
            token_allowed(&ClientState::default(), None, false, None),
            "other clients"
        );
    }

    #[test]
    fn a_token_used_late_or_without_the_focus_does_not_activate() {
        let fresh = std::time::Duration::from_secs(9);
        assert!(token_focused_and_fresh(true, fresh));
        assert!(!token_focused_and_fresh(false, fresh), "without the focus");
        assert!(
            !token_focused_and_fresh(true, std::time::Duration::from_secs(11)),
            "too old"
        );
    }
}
