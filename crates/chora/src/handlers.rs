//! Protocol handlers: the parts of the Wayland protocols that Smithay leaves
//! to the compositor.

use std::{any::Any, sync::atomic::Ordering};

use crate::{
    backend::import::CommitImports, client::ClientState, output::output_area, state::State,
};
use chora_scene::{Event, SurfaceInfo, SurfaceRequest, Transform};

use smithay::{
    backend::renderer::utils::on_commit_buffer_handler,
    delegate_dispatch2,
    desktop::{
        PopupKeyboardGrab, PopupKind, PopupPointerGrab, PopupUngrabStrategy, Window,
        WindowSurfaceType, find_popup_root_surface, get_popup_toplevel_coords,
        layer_map_for_output,
    },
    input::{
        Seat, SeatHandler, SeatState,
        dnd::{DnDGrab, DndGrabHandler, DndTarget, GrabType, Source},
        keyboard::LedState,
        pointer::{CursorImageStatus, Focus, PointerHandle},
    },
    output::Output,
    reexports::{
        wayland_protocols::xdg::decoration::zv1::server::zxdg_toplevel_decoration_v1::Mode as DecorationMode,
        wayland_protocols::xdg::shell::server::xdg_toplevel,
        wayland_server::{
            Client, Resource,
            backend::DisconnectReason,
            protocol::{
                wl_buffer::WlBuffer, wl_data_source::WlDataSource, wl_output::WlOutput,
                wl_seat::WlSeat, wl_surface::WlSurface,
            },
        },
    },
    utils::{Logical, Point, Rectangle, Serial},
    wayland::{
        buffer::BufferHandler,
        compositor::{
            CompositorClientState, CompositorHandler, CompositorState, add_pre_commit_hook,
            get_parent, is_sync_subsurface,
        },
        output::OutputHandler,
        pointer_constraints::{PointerConstraintsHandler, with_pointer_constraint},
        selection::{
            SelectionHandler,
            data_device::{
                DataDeviceHandler, DataDeviceState, WaylandDndGrabHandler, set_data_device_focus,
            },
            primary_selection::{
                PrimarySelectionHandler, PrimarySelectionState, set_primary_focus,
            },
        },
        shell::xdg::{
            PopupSurface, PositionerState, ToplevelState, ToplevelSurface, XdgShellHandler,
            XdgShellState, decoration::XdgDecorationHandler,
        },
        shm::{ShmHandler, ShmState},
    },
};

/// The most surfaces of a client.
const MAX_SURFACES: u32 = 8192;
/// How many changes of a surface in one reading of the clients, and how much
/// time of it, make a client one that never pauses. A program that draws as
/// fast as it can waits for its buffers after a few frames, and the core
/// releases them only after the reading.
const FLOOD: u32 = 1000;
const FLOOD_TIME: std::time::Duration = std::time::Duration::from_secs(2);

impl State {
    /// Disconnects the client of a surface when it alone keeps the core from
    /// all other work: the clients are read until none has a request left,
    /// so one that sends without a pause would hold the input, the screen
    /// and the plugins, until the watchdog ends the session.
    pub fn end_flood(&mut self, surface: &WlSurface) {
        let Some(client) = surface.client() else {
            return;
        };
        let count = self.reading.1.entry(client.id()).or_default();
        *count += 1;
        let requests = *count;
        if requests < FLOOD || self.reading.0.elapsed() < FLOOD_TIME {
            return;
        }
        tracing::error!(
            requests,
            app_id = ?self.surface_id(surface).and_then(|id| self.surface_info(&id).app_id),
            "a client sends without a pause and holds the event loop; it is disconnected"
        );
        let handle = self.display_handle.backend_handle();
        handle.kill_client(client.id(), DisconnectReason::ConnectionClosed);
    }
}

impl CompositorHandler for State {
    fn compositor_state(&mut self) -> &mut CompositorState {
        &mut self.compositor_state
    }

    #[allow(
        clippy::expect_used,
        reason = "each client gets a ClientState on insert"
    )]
    fn client_compositor_state<'a>(&self, client: &'a Client) -> &'a CompositorClientState {
        &client
            .get_data::<ClientState>()
            .expect("every client has client state")
            .compositor_state
    }

    fn new_subsurface(&mut self, surface: &WlSurface, parent: &WlSurface) {
        self.check_subsurface(surface, parent);
    }

    /// A client with more surfaces than any honest program ends here: each
    /// surface that goes looks through all of them.
    fn new_surface(&mut self, surface: &WlSurface) {
        let Some(client) = surface.client() else {
            return;
        };
        let count = |data: &ClientState| data.surfaces.fetch_add(1, Ordering::Relaxed);
        if client.get_data::<ClientState>().map(count) == Some(MAX_SURFACES) {
            tracing::error!("a client has more than {MAX_SURFACES} surfaces; it is disconnected");
            let handle = self.display_handle.backend_handle();
            handle.kill_client(client.id(), DisconnectReason::ConnectionClosed);
        }
    }

    fn destroyed(&mut self, surface: &WlSurface) {
        let client = surface.client();
        if let Some(data) = client.as_ref().and_then(Client::get_data::<ClientState>) {
            data.surfaces.fetch_sub(1, Ordering::Relaxed);
        }
    }

    fn commit(&mut self, surface: &WlSurface) {
        self.end_flood(surface);
        let imports = (!is_sync_subsurface(surface)).then(|| CommitImports::of(surface));
        if let (Some(imports), Some(backend)) = (&imports, &mut self.backend) {
            imports.before(backend);
        }
        on_commit_buffer_handler::<Self>(surface);
        if let (Some(imports), Some(backend)) = (&imports, &mut self.backend) {
            imports.after(backend);
        }
        if !is_sync_subsurface(surface) {
            let root = root_surface(surface);
            if let Some(id) = self.surface_id(&root) {
                self.windows[&id].on_commit();
                self.toplevel_committed(&id);
                self.frame_if_awaited(&id);
            } else {
                self.layer_committed(&root);
            }
        }
        self.popups.commit(surface);
        match self.popups.find_popup(surface) {
            Some(PopupKind::Xdg(popup)) if !popup.is_initial_configure_sent() => {
                #[allow(clippy::expect_used, reason = "the initial configure is not sent yet")]
                popup
                    .send_configure()
                    .expect("initial configure is always allowed");
            }
            Some(PopupKind::InputMethod(popup)) => self.place_candidates(&popup),
            _ => {}
        }
    }
}

/// The surface at the root of the subsurface tree of a surface.
pub fn root_surface(surface: &WlSurface) -> WlSurface {
    let mut root = surface.clone();
    while let Some(parent) = get_parent(&root) {
        root = parent;
    }
    root
}

impl State {
    /// Removes the node of a toplevel that the client destroyed or
    /// unmapped, and tells the plugins with `surface.destroyed`.
    /// A toplevel without a `surface.created` gets no event.
    fn surface_gone(&mut self, id: &str) {
        if self.focused_surface() == Some(id) {
            self.focus(None);
        }
        self.configured_forget(id);
        self.unlist_toplevel(id);
        self.early_requests.remove(id);
        if let Some(toplevel) = self.windows.get(id).and_then(Window::toplevel) {
            let surface = toplevel.wl_surface();
            self.pending_activations.retain(|(s, _)| *s != *surface);
        }
        let announced = self.announced(id);
        self.unannounced.retain(|(s, _)| s != id);
        let client = crate::ipc::window_client(&self.scene, id);
        self.scene.remove_surface(id);
        self.transactions.forget(id);
        self.complete_transactions();
        if announced {
            let event = Event::SurfaceDestroyed { surface: id.into() };
            self.ipc.broadcast(&event, |_| client.clone());
        }
    }

    /// The process of the surface's client and the activation token that
    /// mapped it, for `surface.created`.
    fn created_origin(
        &mut self,
        surface: &WlSurface,
    ) -> (Option<u32>, Option<crate::protocols::Activation>) {
        let pid = self
            .display_handle
            .get_client(surface.id())
            .ok()
            .and_then(|c| c.get_credentials(&self.display_handle).ok())
            .map(|c| c.pid.cast_unsigned());
        let activation = self
            .pending_activations
            .iter()
            .position(|(s, _)| s == surface)
            .map(|i| self.pending_activations.remove(i).1);
        (pid, activation)
    }

    /// The window manager of a new toplevel when the pointer is over a
    /// pane that forwards into a virtual output: a `host` of that pane
    /// that would get the toplevel, as a node of it has the keyboard,
    /// passes it to the manager whose claim on the output holds the
    /// pointer. A window of the host with the keyboard keeps the toplevel,
    /// and so does a manager that a click chose. The caller names no host
    /// for a toplevel with a parent, which stays with the manager of its
    /// parent.
    fn under_the_pane_of(
        &self,
        to: Option<String>,
        host: Option<&str>,
        new: &chora_scene::NewToplevel,
        live: impl Fn(&str) -> bool,
    ) -> Option<String> {
        let keyboard = self.scene.focused_node_owner();
        if new.chosen.is_some() || host.is_none() || to.as_deref() != host || keyboard != host {
            return to;
        }
        let behind = chora_scene::claimant_at(self.scene.nodes(), new.point, live);
        behind.map(String::from).or(to)
    }

    /// Sends `surface.created` for the toplevels of the last batch, and
    /// the requests that waited for it.
    fn announce(&mut self) {
        for (id, to) in std::mem::take(&mut self.unannounced) {
            let Some(toplevel) = self.windows.get(&id).and_then(Window::toplevel).cloned() else {
                continue;
            };
            let info = self.surface_info(&id);
            let (pid, activation) = self.created_origin(toplevel.wl_surface());
            let asked = activation.as_ref().is_some_and(|a| a.asked);
            let parent = self.parent_of(&toplevel);
            self.emit(&Event::SurfaceCreated {
                surface: id.clone(),
                app_id: info.app_id,
                title: info.title,
                decoration: info.decoration,
                to,
                pid,
                token: activation.map(|a| a.token),
                asked,
                parent,
                fixed: info.fixed,
            });
            self.send_early_requests(&id);
        }
    }

    /// Handles a commit of a toplevel: the initial configure, and
    /// `surface.created` at the end of the batch.
    /// A commit without a buffer unmapped this toplevel, and Smithay
    /// reset its role state. Its next commit is an initial commit, so
    /// the toplevel goes as a destroyed one does.
    /// Without an output, the pointer is in no claim.
    /// A client socket manages only the windows of its own name.
    /// A client often activates right after its first commit, in
    /// the same batch, as foot does: the event waits for the end of
    /// the batch, so that it carries the token.
    fn toplevel_committed(&mut self, id: &str) {
        #[allow(clippy::expect_used, reason = "windows holds xdg toplevels only")]
        let toplevel = self.windows[id]
            .toplevel()
            .expect("windows are toplevels")
            .clone();
        if !toplevel.is_initial_configure_sent() {
            if self.scene.node(id).is_some() {
                self.surface_gone(id);
                return;
            }
            toplevel.send_configure();
            let info = self.surface_info(id);
            self.scene.add_surface(id, info.clone());
            let spot = self.spot(self.pointer_layout);
            let pointer = spot
                .as_ref()
                .map_or([f64::NAN; 2], |s| [s.scene.x, s.scene.y]);
            let host = (spot.as_ref().and_then(|s| s.via.as_deref()))
                .and_then(|pane| self.scene.node(pane)?.owner.clone());
            let focused = self.focused_surface().map(String::from);
            let parent = self.parent_of(&toplevel);
            let first = self.first_manager();
            let ipc = &self.ipc;
            let own = |n: &str| !ipc.has_socket(n) || info.client.as_deref() == Some(n);
            let live = |n: &str| ipc.live(n) && own(n);
            let new = chora_scene::NewToplevel {
                parent: parent.as_deref(),
                focused: focused.as_deref(),
                chosen: self.chosen_manager(),
                point: pointer,
                first: first.as_deref(),
            };
            let to = (self.scene).manager_of_new(&new, live).map(String::from);
            let host = host.filter(|_| parent.is_none());
            let to = self.under_the_pane_of(to, host.as_deref(), &new, live);
            self.scene.reserve(id, to.as_deref());
            self.reserved(id, None, false);
            self.list_toplevel(id);
            if self.unannounced.is_empty() {
                self.loop_handle.insert_idle(Self::announce);
            }
            self.unannounced.push((id.to_owned(), to));
            return;
        }
        let info = self.surface_info(id);
        let reshaped = self
            .scene
            .node(id)
            .and_then(|n| n.surface.as_ref())
            .is_some_and(|old| old.size != info.size || old.fixed != info.fixed);
        self.scene.set_surface_info(id, info);
        if reshaped {
            self.note_change(id.to_owned());
        }
    }

    /// Sends the `surface.changed` of a toplevel.
    fn tell_changed(&mut self, surface: String, info: SurfaceInfo, toplevel: &ToplevelSurface) {
        self.emit(&Event::SurfaceChanged {
            surface,
            app_id: info.app_id,
            title: info.title,
            size: info.size,
            decoration: info.decoration,
            parent: self.parent_of(toplevel),
            fixed: info.fixed,
        });
    }

    /// The surface node of the xdg parent of a toplevel.
    fn parent_of(&self, toplevel: &ToplevelSurface) -> Option<String> {
        self.surface_id(&toplevel.parent()?)
    }
}

impl BufferHandler for State {
    fn buffer_destroyed(&mut self, _buffer: &WlBuffer) {}
}

impl ShmHandler for State {
    fn shm_state(&self) -> &ShmState {
        &self.shm_state
    }
}

impl SeatHandler for State {
    type KeyboardFocus = WlSurface;
    type PointerFocus = WlSurface;
    type TouchFocus = WlSurface;

    fn seat_state(&mut self) -> &mut SeatState<Self> {
        &mut self.seat_state
    }

    fn cursor_image(&mut self, _seat: &Seat<Self>, image: CursorImageStatus) {
        self.cursor_status = image;
    }

    fn focus_changed(&mut self, seat: &Seat<Self>, focused: Option<&WlSurface>) {
        let dh = &self.display_handle;
        let client = focused.and_then(|s| dh.get_client(s.id()).ok());
        set_data_device_focus(dh, seat, client.clone());
        set_primary_focus(dh, seat, client);
    }

    fn led_state_changed(&mut self, _seat: &Seat<Self>, leds: LedState) {
        for device in &mut self.input_devices {
            device.set_leds(leds);
        }
    }
}

impl SelectionHandler for State {
    type SelectionUserData = ();
}

impl DataDeviceHandler for State {
    fn data_device_state(&mut self) -> &mut DataDeviceState {
        &mut self.data_device_state
    }
}

impl DndGrabHandler for State {
    fn dropped(
        &mut self,
        _target: Option<DndTarget<'_, Self>>,
        _validated: bool,
        _seat: Seat<Self>,
        _location: Point<f64, Logical>,
    ) {
        self.client_drag = false;
    }

    fn cancelled(&mut self, _seat: Seat<Self>, _location: Point<f64, Logical>) {
        self.client_drag = false;
    }
}

impl WaylandDndGrabHandler for State {
    /// Starts the drag of a client at the real press that the pointer is
    /// grabbed with. The target is the surface under the pointer, so the
    /// press stops pinning the surface that it hit, also under a plane.
    /// The icon of the drag is not shown. Only the client under the press
    /// may drag, only for a button press of the person that is still
    /// down, never while the session is locked, and never for a confined
    /// client.
    fn dnd_requested<S: Source>(
        &mut self,
        source: S,
        _icon: Option<WlSurface>,
        seat: Seat<Self>,
        serial: Serial,
        type_: GrabType,
    ) {
        let start_data = seat
            .get_pointer()
            .filter(|_| type_ == GrabType::Pointer)
            .and_then(|pointer| Some((pointer.grab_start_data()?, pointer)));
        let Some((start_data, pointer)) = start_data.filter(|(data, _)| {
            data.focus
                .as_ref()
                .is_some_and(|(origin, _)| self.drag_allowed(&source, origin, serial))
        }) else {
            source.cancel();
            return;
        };
        let grab = DnDGrab::new_pointer(&self.display_handle, start_data, source, seat);
        pointer.set_grab(self, grab, serial, Focus::Keep);
        self.client_drag = true;
    }
}

impl State {
    /// Whether the client of `source` may start a drag from the pressed
    /// surface `origin` with `serial`: the newest real press, of a button,
    /// while a button is down.
    fn drag_allowed(&self, source: &dyn Any, origin: &WlSurface, serial: Serial) -> bool {
        let source = source
            .downcast_ref::<WlDataSource>()
            .map(Resource::id)
            .or_else(|| source.downcast_ref::<WlSurface>().map(Resource::id));
        source.is_some_and(|id| id.same_client_as(&origin.id()))
            && self.lock.is_none()
            && self.last_real_press == Some(serial)
            && self
                .last_real_button
                .is_some_and(|(press, _)| press == serial)
            && self.pressed(origin, serial)
            && self.takes_part_in_drags(origin)
    }

    /// Whether the client of a surface may start or receive a drag: only
    /// clients outside client sockets and sandboxes. Every client that a
    /// drag crosses can read its data.
    pub fn takes_part_in_drags(&self, surface: &WlSurface) -> bool {
        self.display_handle
            .get_client(surface.id())
            .ok()
            .and_then(|client| {
                client
                    .get_data::<ClientState>()
                    .map(crate::security::unconfined)
            })
            .unwrap_or(false)
    }
}

impl PrimarySelectionHandler for State {
    fn primary_selection_state(&mut self) -> &mut PrimarySelectionState {
        &mut self.primary_selection_state
    }
}

impl OutputHandler for State {
    /// A taskbar that binds an output after it got its handles still
    /// learns the toplevels on that output.
    fn output_bound(&mut self, output: Output, wl_output: WlOutput) {
        self.foreign_toplevel_manager_state.output_bound(&output);
        self.bound_outputs.retain(|(bound, _)| bound.is_alive());
        self.bound_outputs.push((wl_output.downgrade(), output));
    }
}

impl XdgShellHandler for State {
    fn xdg_shell_state(&mut self) -> &mut XdgShellState {
        &mut self.xdg_shell_state
    }

    fn new_toplevel(&mut self, surface: ToplevelSurface) {
        add_pre_commit_hook::<Self, _>(surface.wl_surface(), |state, _, surface| {
            state.hold_commit(surface);
        });
        self.add_window(Window::new_wayland_window(surface));
    }

    fn toplevel_destroyed(&mut self, surface: ToplevelSurface) {
        let Some(id) = self.surface_id(surface.wl_surface()) else {
            return;
        };
        self.windows.remove(&id);
        self.surface_gone(&id);
    }

    fn title_changed(&mut self, surface: ToplevelSurface) {
        self.surface_changed(&surface);
    }

    fn app_id_changed(&mut self, surface: ToplevelSurface) {
        self.surface_changed(&surface);
    }

    fn fullscreen_request(&mut self, surface: ToplevelSurface, output: Option<WlOutput>) {
        self.request_on(&surface, SurfaceRequest::Fullscreen, output.as_ref());
        Self::answer(&surface);
    }

    /// An interactive move, for example from a title bar of the client:
    /// the press becomes a drag of the owner of the window.
    fn move_request(&mut self, surface: ToplevelSurface, _seat: WlSeat, serial: Serial) {
        if !self.pressed(surface.wl_surface(), serial) {
            return;
        }
        if let Some(id) = self.surface_id(surface.wl_surface()) {
            crate::input::start_move(self, surface.wl_surface(), &id, serial);
        }
    }

    fn parent_changed(&mut self, surface: ToplevelSurface) {
        self.surface_changed(&surface);
    }

    fn unfullscreen_request(&mut self, surface: ToplevelSurface) {
        self.request(&surface, SurfaceRequest::Unfullscreen);
        Self::answer(&surface);
    }

    fn maximize_request(&mut self, surface: ToplevelSurface) {
        self.request(&surface, SurfaceRequest::Maximize);
        Self::answer(&surface);
    }

    fn unmaximize_request(&mut self, surface: ToplevelSurface) {
        self.request(&surface, SurfaceRequest::Unmaximize);
        Self::answer(&surface);
    }

    fn minimize_request(&mut self, surface: ToplevelSurface) {
        self.request(&surface, SurfaceRequest::Minimize);
    }

    fn new_popup(&mut self, surface: PopupSurface, _positioner: PositionerState) {
        if !self.takes_popup(&surface) {
            return;
        }
        self.unconstrain_popup(&surface);
        if let Err(err) = self.popups.track_popup(PopupKind::Xdg(surface)) {
            tracing::warn!(?err, "a popup without a parent");
        }
    }

    fn reposition_request(
        &mut self,
        surface: PopupSurface,
        positioner: PositionerState,
        token: u32,
    ) {
        surface.with_pending_state(|state| {
            state.geometry = positioner.get_geometry();
            state.positioner = positioner;
        });
        self.unconstrain_popup(&surface);
        surface.send_repositioned(token);
    }

    /// A popup grab, for example of a menu: input goes to the popup until a
    /// click outside closes it.
    /// A popup grabs the input only for the input event of its client
    /// that opened it, and never while the session is locked.
    fn grab(&mut self, surface: PopupSurface, seat: WlSeat, serial: Serial) {
        if self.lock.is_some() || !self.pressed(surface.wl_surface(), serial) {
            surface.send_popup_done();
            return;
        }
        let Some(seat) = Seat::<Self>::from_resource(&seat) else {
            return;
        };
        let kind = PopupKind::Xdg(surface);
        let Ok(root) = find_popup_root_surface(&kind) else {
            return;
        };
        if let Ok(mut grab) = self.popups.grab_popup(root, kind, &seat, serial) {
            let previous = grab.previous_serial().unwrap_or(serial);
            let (keyboard, pointer) = (self.keyboard(), self.pointer());
            let keyboard_busy = crate::state::popup_grabbed(&keyboard)
                && !(keyboard.has_grab(serial) || keyboard.has_grab(previous));
            let pointer_busy =
                pointer.is_grabbed() && !(pointer.has_grab(serial) || pointer.has_grab(previous));
            if keyboard_busy || pointer_busy {
                grab.ungrab(PopupUngrabStrategy::All);
                return;
            }
            keyboard.set_focus(self, grab.current_grab(), serial);
            keyboard.set_grab(self, PopupKeyboardGrab::new(&grab), serial);
            let plane = crate::input::PlaneGrab::popup(PopupPointerGrab::new(&grab));
            pointer.set_grab(self, plane, serial, Focus::Keep);
            self.popup_grab = Some(grab);
        }
    }
}

impl State {
    /// Whether a serial is the one of the last press or of the last key or
    /// button event that the client of a surface got. A client of a client
    /// socket needs its last press, as for a token.
    pub(crate) fn pressed(&self, surface: &WlSurface, serial: Serial) -> bool {
        let client = self.display_handle.get_client(surface.id()).ok();
        let serial = u32::from(serial);
        client
            .as_ref()
            .and_then(|c| c.get_data::<ClientState>())
            .is_some_and(|d| {
                if d.name.is_some() {
                    return crate::security::last_press(d, serial)
                        && self.focused_or_unnamed(surface);
                }
                [&d.last_press, &d.last_input]
                    .iter()
                    .any(|s| s.load(Ordering::Relaxed) == serial)
            })
    }

    /// Tells the plugins what a window is now. They hear nothing of a
    /// window before its `surface.created`, which says all of it: a plugin
    /// that has the window by then took such an old change for a new one,
    /// and drew it without its frame for a moment.
    pub(crate) fn surface_changed(&mut self, surface: &ToplevelSurface) {
        let Some(id) = self.surface_id(surface.wl_surface()) else {
            return;
        };
        self.end_flood(surface.wl_surface());
        let info = self.surface_info(&id);
        self.scene.set_surface_info(&id, info);
        self.note_change(id);
    }

    /// Notes a window for [`Self::tell_changed_surfaces`].
    fn note_change(&mut self, id: String) {
        let announced = self.announced(&id);
        *self.changed_surfaces.entry(id).or_default() |= announced;
    }

    /// Tells the task bars and the plugins of the windows that changed in
    /// this turn of the event loop, each once with its newest state: a
    /// program that changes its title without a pause must not fill the
    /// output of every plugin.
    pub fn tell_changed_surfaces(&mut self) {
        for (id, announced) in std::mem::take(&mut self.changed_surfaces) {
            let window = self
                .windows
                .get(&id)
                .filter(|_| self.scene.node(&id).is_some());
            let Some(toplevel) = window.and_then(Window::toplevel).cloned() else {
                continue;
            };
            self.relist_toplevel(&id);
            if !announced {
                continue;
            }
            let info = self.surface_info(&id);
            self.tell_changed(id, info, &toplevel);
        }
    }

    /// Keeps a popup inside the output that shows its toplevel or its
    /// layer surface.
    pub fn unconstrain_popup(&self, popup: &PopupSurface) {
        let kind = PopupKind::Xdg(popup.clone());
        let Some(mut target) = find_popup_root_surface(&kind)
            .ok()
            .and_then(|root| self.popup_area(&root))
        else {
            return;
        };
        target.loc -= get_popup_toplevel_coords(&kind);
        popup.with_pending_state(|state| {
            state.geometry = state.positioner.get_unconstrained_geometry(target);
        });
    }

    /// The area for the popups of a toplevel or a layer surface, relative to
    /// that surface.
    pub(crate) fn popup_area(&self, root: &WlSurface) -> Option<Rectangle<i32, Logical>> {
        let id = self.surface_id(root);
        let window = id.as_ref().and_then(|id| self.windows.get(id));
        let placed = id.and_then(|id| crate::render::window_place(self, &id));
        if let Some((window, placed)) = window.zip(placed) {
            return self.popup_area_of(window, placed);
        }
        let output = self.output_of_layer(root)?;
        let map = layer_map_for_output(&output);
        let layer = map.layer_for_surface(root, WindowSurfaceType::TOPLEVEL)?;
        let geo = map.layer_geometry(layer)?;
        Some(Rectangle::new(
            Point::default() - geo.loc,
            output_area(&output).size,
        ))
    }

    /// The area for the popups of a window at a place: the work area of the
    /// output that shows it, all of the output for a fullscreen window, and
    /// under a plane the geometry of the window.
    fn popup_area_of(
        &self,
        window: &Window,
        (transform, overlay): (Transform, Option<Output>),
    ) -> Option<Rectangle<i32, Logical>> {
        if !transform.is_plain() {
            return Some(window.geometry());
        }
        let at: Point<f64, Logical> = transform.translation_2d().into();
        let output = (overlay.clone()).or_else(|| self.output_at(at))?;
        let fullscreen = window.toplevel().is_some_and(|t| {
            let full = |s: &ToplevelState| s.states.contains(xdg_toplevel::State::Fullscreen);
            t.with_committed_state(|state| state.is_some_and(full))
        });
        let part = if fullscreen {
            Rectangle::from_size(output_area(&output).size)
        } else {
            self.free_zone(&output)
        };
        let mut area = if overlay.is_some() {
            part
        } else {
            self.part_in_scene(&output, part)
        };
        area.loc -= at.to_i32_round();
        Some(area)
    }
}

impl XdgDecorationHandler for State {
    fn new_decoration(&mut self, toplevel: ToplevelSurface) {
        toplevel
            .with_pending_state(|state| state.decoration_mode = Some(DecorationMode::ClientSide));
    }

    /// Grants the mode that the client asks for, and tells the plugins.
    fn request_mode(&mut self, toplevel: ToplevelSurface, mode: DecorationMode) {
        toplevel.with_pending_state(|state| state.decoration_mode = Some(mode));
        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
            self.surface_changed(&toplevel);
        }
    }

    fn unset_mode(&mut self, toplevel: ToplevelSurface) {
        toplevel
            .with_pending_state(|state| state.decoration_mode = Some(DecorationMode::ClientSide));
        if toplevel.is_initial_configure_sent() {
            toplevel.send_pending_configure();
            self.surface_changed(&toplevel);
        }
    }
}

impl PointerConstraintsHandler for State {
    /// Activates a new constraint at once if the pointer is on its surface.
    fn new_constraint(&mut self, surface: &WlSurface, pointer: &PointerHandle<Self>) {
        if pointer.current_focus().as_ref() == Some(surface) && self.focused_or_unnamed(surface) {
            with_pointer_constraint(surface, pointer, |constraint| {
                if let Some(constraint) = constraint {
                    constraint.activate();
                }
            });
        }
    }
}

delegate_dispatch2!(State);
