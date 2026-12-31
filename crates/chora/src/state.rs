//! The state of the compositor.

use std::{
    cell::{Cell, RefCell},
    collections::{HashMap, HashSet},
    ffi::OsString,
    os::fd::AsFd as _,
    rc::Rc,
    sync::PoisonError,
    time::Instant,
};

use crate::{
    backend::Backend,
    clipboard::Clipboard,
    copies::Copies,
    foreign_toplevel::ForeignToplevelManagerState,
    grants::Grants,
    image_capture::ImageCapture,
    ipc::{Ipc, window_client},
    lock::Lock,
    methods::Methods,
    output_management::OutputManagement,
    render::Assets,
    safety::Watchdog,
    security::{trusted, unrestricted},
    time::Time,
    transaction::Transactions,
};
use chora_scene::{Binding, Decoration, Effect, Event, Scene, SurfaceInfo, ToplevelState};

use smithay::wayland::security_context::SecurityContextState;
use smithay::{
    backend::input::InputTime,
    desktop::{PopupGrab, PopupManager, Window},
    input::{
        Seat, SeatState,
        keyboard::{KeyboardHandle, Keycode},
        pointer::{CursorImageStatus, PointerHandle},
    },
    output::Output,
    reexports::{
        calloop::{Interest, LoopHandle, LoopSignal, Mode, PostAction, channel, generic::Generic},
        wayland_protocols::xdg::{
            decoration::zv1::server::zxdg_toplevel_decoration_v1 as xdg_toplevel_decoration,
            shell::server::xdg_toplevel,
        },
        wayland_server::{
            BindError, Display, DisplayHandle, ListeningSocket, Weak,
            backend::ClientId,
            protocol::{wl_output::WlOutput, wl_surface::WlSurface},
        },
    },
    utils::{Clock, Logical, Monotonic, Point, SERIAL_COUNTER, Serial},
    wayland::{
        compositor::{CompositorState, with_states},
        cursor_shape::CursorShapeManagerState,
        dmabuf::DmabufState,
        foreign_toplevel_list::{ForeignToplevelHandle, ForeignToplevelListState},
        fractional_scale::FractionalScaleManagerState,
        idle_notify::IdleNotifierState,
        input_method::InputMethodManagerState,
        output::OutputManagerState,
        pointer_constraints::PointerConstraintsState,
        pointer_gestures::PointerGesturesState,
        presentation::PresentationState,
        relative_pointer::RelativePointerManagerState,
        selection::{data_device::DataDeviceState, primary_selection::PrimarySelectionState},
        session_lock::SessionLockManagerState,
        shell::{
            wlr_layer::WlrLayerShellState,
            xdg::{
                SurfaceCachedState, ToplevelSurface, XdgShellState, XdgToplevelSurfaceData,
                decoration::XdgDecorationState,
            },
        },
        shm::ShmState,
        text_input::{TextInputManagerState, TextInputSeat},
        viewporter::ViewporterState,
        xdg_activation::XdgActivationState,
    },
};

/// The drag of a rect or an image node: the node, the button, and the last
/// position that `pointer.moved` told.
#[derive(Clone)]
pub struct NodeGrab {
    pub node: String,
    pub button: u32,
    pub position: [f64; 2],
    /// The last point of the press in the coordinates of the node.
    pub local: [f64; 2],
    /// The serial of the press when the user made it; an injected press
    /// has none.
    pub real: Option<Serial>,
}

/// A grab of a button that is down: the connection of the grab, the
/// binding, and the button.
pub struct ButtonGrab {
    pub conn: u64,
    pub binding: String,
    pub button: u32,
    /// The serial of the press when the user made it: an injected press
    /// has none, and such a grab never moves to another client.
    pub real: Option<Serial>,
    /// Whether the pointer got the press, so that it gets the release.
    pub to_pointer: bool,
    /// The window that came with the grab from another window manager
    /// (`give_grab`): the grab ends when its holder does not get it.
    pub given: Option<String>,
    /// The window of the press: the one that asked for the move, or the
    /// one under the pointer at the press of a binding. Only the drag of
    /// this window can go to another window manager.
    pub window: Option<String>,
}

/// A key grab whose key went down and has not sent its `released` yet: the
/// connection of the grab, the binding and the key code. A grab with
/// modifiers ends when one of them goes up; a grab without modifiers ends
/// with its own key.
pub struct HeldGrab {
    pub conn: u64,
    pub binding: Binding,
    pub code: Keycode,
    /// The key came from `input.inject`.
    pub injected: bool,
}

/// The keys whose press did not reach a surface, and the held key grabs.
#[derive(Default)]
pub struct Held {
    /// Keys whose press went to the safety layer, a grab or a node, so that
    /// their release must not reach a surface.
    pub keys: Vec<(Keycode, Suppressed)>,
    /// The key grabs that are held.
    pub grabs: Vec<HeldGrab>,
    /// The last key that went to a node, while it is down: it repeats.
    pub repeat: Option<Repeat>,
}

/// A held key that went to a node: its code, the owner of the node, the
/// `node.key` event, and when it repeats next.
pub struct Repeat {
    pub code: Keycode,
    pub owner: String,
    pub event: chora_scene::Event,
    pub next: Instant,
}

/// The delay before a held key repeats, in milliseconds, and its repeats
/// per second; the same for surfaces and for nodes.
pub const REPEAT_DELAY: u64 = 200;
pub const REPEAT_RATE: u64 = 25;

/// Where the release of a key goes whose press did not reach a surface.
pub enum Suppressed {
    /// Nowhere, as after a binding of the safety layer.
    Swallow,
    /// To the owner of the node with the keyboard focus, with the node.
    Node(String, String),
}

/// The shortest time between two refreshes of the pointer while animations
/// run.
const POINTER_REFRESH: std::time::Duration = std::time::Duration::from_millis(8);

/// How long a free surface waits for a window manager to attach it (D55).
/// Then the core hands it to a definite window manager; when that one
/// does not attach it either, or none exists, the core shows it itself, so
/// that no window stays hidden.
pub const RESERVATION: std::time::Duration = std::time::Duration::from_secs(5);

/// A free surface that waits for a window manager, see [`RESERVATION`].
struct Waiting {
    until: Instant,
    /// The client that gave the surface away, the first choice when the
    /// receiver does not take it.
    giver: Option<String>,
    /// The core chose the window manager; at the deadline it shows the
    /// surface itself.
    chosen: bool,
}

/// The last press that a person made as a command: a grabbed key or
/// button, a key to a node, a press on a node that is no window, or a
/// real press on a layer surface; never
/// an injected press, a press in a locked session or a key typed into a
/// window. `conns` are the connections that received it: the one of the
/// grab, or those of the owner of the node at the press. Only a token of
/// one of them carries the act, and only one: `stamped` ends the stamping,
/// `used` ends the act when a layer surface took the keyboard with it.
#[derive(Clone)]
pub struct Act {
    pub serial: Serial,
    pub at: Instant,
    pub conns: Vec<u64>,
    pub stamped: bool,
    pub used: bool,
}

/// The hand that pressed something: the person works where the keyboard
/// is, or where the pointer is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hand {
    /// A key went down.
    Keys,
    /// A button went down, or nothing yet.
    Pointer,
}

/// The state of the compositor, passed to every callback of the event loop.
#[allow(
    clippy::struct_field_names,
    reason = "the names of Smithay's handler traits"
)]
pub struct State {
    pub start_time: Instant,
    /// The time to which the animations of the scene advanced.
    animated_at: Instant,
    /// The recording with a stepped scene clock, while one runs.
    pub recording: Option<crate::record::Recording>,
    /// Whether `record.hold` keeps the scene clock still while no recording steps it.
    pub scene_clock: crate::record::SceneClock,
    /// The last refresh of the pointer after a step of the animations.
    pointer_refreshed: Instant,
    /// The clock of presentation times.
    pub clock: Clock<Monotonic>,
    /// The time of the deadlines.
    pub time: Time,
    pub display_handle: DisplayHandle,
    /// The clients that ended since the core last cleaned up.
    pub ended: crate::ended::Ended,
    /// The windows that changed since the plugins last heard of them, and
    /// whether their `surface.created` was out by then.
    pub changed_surfaces: std::collections::BTreeMap<String, bool>,
    /// When the core began to read the clients, and how often each of them
    /// changed a surface since, see [`State::end_flood`].
    pub reading: (Instant, HashMap<ClientId, u32>),
    /// The requests of the clients; [`State::read_clients`] takes them.
    pub(crate) display: Rc<RefCell<Display<State>>>,
    pub loop_handle: LoopHandle<'static, State>,
    pub loop_signal: LoopSignal,
    pub socket_name: OsString,

    pub compositor_state: CompositorState,
    pub xdg_shell_state: XdgShellState,
    pub shm_state: ShmState,
    pub seat_state: SeatState<State>,
    pub data_device_state: DataDeviceState,
    pub primary_selection_state: PrimarySelectionState,
    /// The clipboard of tools without a window.
    pub clipboard: Clipboard,
    pub popups: PopupManager,
    /// The newest grab of a popup, with which the core closes its menus.
    pub popup_grab: Option<PopupGrab<Self>>,
    pub seat: Seat<State>,

    pub backend: Option<Backend>,
    pub dmabuf_state: DmabufState,
    /// The outputs that are on, in the order of their arrival. Outputs that
    /// a client turned off have a head in `output_management` only.
    pub outputs: Vec<Output>,
    /// The output of every `wl_output` that a client holds, also when the
    /// output went: smithay panics when a client asks for the `xdg_output` of
    /// one whose output is dropped.
    pub bound_outputs: Vec<(Weak<WlOutput>, Output)>,
    /// The outputs as the clients last heard of them.
    pub(crate) told_outputs: Vec<chora_scene::OutputInfo>,
    /// The windows that each output showed with its last frame, by the
    /// name of the output.
    pub shown_windows: HashMap<String, HashSet<String>>,
    pub output_management: OutputManagement,
    /// Whether the lid of the laptop is closed, and what went out with it.
    pub lid: crate::output::Lid,
    /// The pointer in layout coordinates. Smithay keeps it in scene
    /// coordinates; the two differ under a camera that is not the default.
    pub pointer_layout: Point<f64, Logical>,
    /// The surface that heard last where the pointer is on it, and that
    /// place.
    pub pointer_told: Option<(WlSurface, Point<f64, Logical>)>,
    /// The time of the last move or button of the pointer.
    pub pointer_time: InputTime,
    /// When the injection mark goes away; `None` while none shows (D23).
    pub inject_mark: Option<Instant>,
    /// The cursor that the client under the pointer asks for.
    pub cursor_status: CursorImageStatus,
    pub layer_shell_state: WlrLayerShellState,
    pub lock_state: SessionLockManagerState,
    /// The lock screen, while the session is locked.
    pub lock: Option<Lock>,
    /// The surface node that plugins focused.
    focus_wanted: Option<String>,
    /// The node with the keyboard that `focus.node` told last.
    told_node: Option<String>,
    /// The watchdog of the render times.
    pub watchdog: Watchdog,
    /// The rect or image node of a press and its button, until the button
    /// goes up.
    pub node_grab: Option<NodeGrab>,
    /// The press that holds the pointer behind a pane or on the screen.
    pub press_via: Option<crate::output::Press>,
    /// Whether a drag and drop of a client holds the pointer: its target is
    /// the surface under the pointer, so no press pins a surface.
    pub client_drag: bool,
    /// The grab of a button with modifiers, until the button goes up.
    pub button_grab: Option<ButtonGrab>,
    /// The node of the last `pointer.entered`.
    pub hovered: Option<String>,
    /// The client name of the node or window that the last button press
    /// hit; a key press ends it. A client socket uses it once for
    /// `focus_node`.
    pub pressed: Option<String>,
    /// The hand of the last press.
    pub last_hand: Hand,
    /// The last real key or button press, for activation tokens.
    pub last_act: Option<Act>,
    /// The serial of the last real key or button press, of any kind. An
    /// injected press ends it, and the act with it.
    pub last_real_press: Option<Serial>,
    /// The serial and the button of the last real button press, while the
    /// button is down. An injected button press ends it.
    pub last_real_button: Option<(Serial, u32)>,
    /// For tests on the headless backend only, set by the flag
    /// `--test-injected-press-is-real`: an injected key or button press
    /// counts as a press of the user: for `give_grab`, for the choice of
    /// the window manager of a new window, and as the act of the person
    /// that an activation token carries, so a token minted after it gives
    /// an on-demand layer surface the keyboard; the `pointer.pressed` of
    /// such a press on a node carries no `injected`. Injected input does not
    /// end that press. Gates and persona runs without real devices test
    /// these flows with it. Only the headless backend takes the flag, its
    /// start logs a warning, and no program of the session inherits it.
    pub injected_press_is_real: bool,
    /// The window manager that the user chose for the next new windows
    /// with a click on its empty claim, and the keyboard focus, of a
    /// surface and of a node, at that click: the choice holds while the
    /// focus stays (D55), and whether a key of its manager made the
    /// choice, not a click.
    chosen_manager: Option<(String, [Option<String>; 2], bool)>,
    /// The core runs the events of an `input.inject` request: the moves
    /// and the releases of a node drag carry `injected`.
    pub injecting: bool,
    /// A layer surface that a click focused.
    layer_focus: Option<WlSurface>,
    /// The node that `layer_focus` took the keyboard from. It gets the
    /// keyboard back when the layer surface goes.
    node_under_layer: Option<String>,
    /// The last configure of each surface node: size and states.
    configured: HashMap<String, (Option<[i32; 2]>, Vec<ToplevelState>)>,
    pub idle_notifier_state: IdleNotifierState<State>,
    /// The surfaces that inhibit idleness.
    pub idle_inhibitors: Vec<WlSurface>,
    pub foreign_toplevel_list_state: ForeignToplevelListState,
    /// The entries of the toplevels in the foreign toplevel list.
    pub foreign_toplevels: HashMap<String, ForeignToplevelHandle>,
    pub foreign_toplevel_manager_state: ForeignToplevelManagerState,
    pub activation_state: XdgActivationState,
    /// Requests of surfaces before their `surface.created`.
    pub early_requests: HashMap<String, Vec<Event>>,
    /// Toplevels after their first commit whose `surface.created` waits
    /// for the end of the batch of requests, with their window manager.
    pub unannounced: Vec<(String, Option<String>)>,
    /// The free surfaces that wait for a window manager (D55); see
    /// [`RESERVATION`].
    waiting: HashMap<String, Waiting>,
    /// By window, the client that gave it and the window manager that got
    /// it. The giver comes first when that window manager goes or loses
    /// the window, and only then: the entry ends with a plain detach, a
    /// handover by the core and an attach by another client.
    pub(crate) given_by: HashMap<String, (String, String)>,
    /// The windows that lay in the slot of a removed virtual output.
    pub(crate) stranded: Vec<crate::offscreen::Stranded>,

    pub scene: Scene,
    /// The toplevels by the id of their surface node.
    pub windows: HashMap<String, Window>,
    /// Activations of surfaces before their `surface.created`: the token
    /// travels with that event.
    pub pending_activations: Vec<(WlSurface, crate::protocols::Activation)>,
    pub assets: Assets,
    next_surface: u64,
    pub ipc: Ipc,
    pub transactions: Transactions,
    /// The grants of the user for `input.inject` and `screen.capture`.
    pub grants: Grants,
    /// The methods that plugins export, and the calls in flight.
    pub methods: Methods,
    /// `ext-image-copy-capture` and its sources.
    pub image_capture: ImageCapture,
    /// The windows that a client names for the dialogs of another one.
    pub exports: crate::xdg_foreign::Exports,
    /// The screencopy frames that wait for the next tick.
    pub copies: Copies,
    /// The keys and the key grabs that are down.
    pub held: Held,
    /// The settings of `input.configure`.
    pub input_settings: chora_scene::ipc::InputSettings,
    /// The libinput devices, empty on other backends.
    pub input_devices: Vec<Box<dyn crate::devices::Device>>,
}

/// Creates the globals that live as long as the display and whose state
/// nothing reads.
fn create_globals(dh: &DisplayHandle, clock: &Clock<Monotonic>) {
    XdgDecorationState::new::<State>(dh);
    OutputManagerState::new_with_xdg_output::<State>(dh);
    ViewporterState::new::<State>(dh);
    crate::security::idle_inhibit_global(dh);
    TextInputManagerState::new::<State>(dh);
    InputMethodManagerState::new::<State, _>(dh, crate::security::may_inject);
    SecurityContextState::new::<State, _>(dh, unrestricted);
    FractionalScaleManagerState::new::<State>(dh);
    CursorShapeManagerState::new::<State>(dh);
    RelativePointerManagerState::new::<State>(dh);
    PointerConstraintsState::new::<State>(dh);
    PointerGesturesState::new::<State>(dh);
    PresentationState::new::<State>(dh, clock.id() as u32);
    crate::screencopy::create_global(dh);
    crate::xdg_foreign::create_globals(dh);
}

/// The assets, with the worker that decodes images for the event loop.
#[allow(clippy::expect_used, reason = "a new event loop takes a source")]
fn new_assets(loop_handle: &LoopHandle<'static, State>) -> Assets {
    let mut assets = Assets::default();
    let (done, decoded) = channel::channel();
    loop_handle
        .insert_source(decoded, |event, (), state| {
            if let channel::Event::Msg(decoded) = event {
                state.decoded(decoded);
            }
        })
        .expect("the event loop takes the channel of the images");
    assets.images.start_worker(done);
    assets
}

/// The US layout, whatever the environment names.
fn us_layout() -> smithay::input::keyboard::XkbConfig<'static> {
    smithay::input::keyboard::XkbConfig {
        rules: "evdev",
        model: "pc105",
        layout: "us",
        variant: "",
        options: Some(String::new()),
    }
}

/// The one seat, with a keyboard of the keymap that the `XKB_DEFAULT_*`
/// variables name and a pointer. A name that xkbcommon does not know, as of
/// a mistyped layout, gives the US layout: a session with other keys can be
/// put right, one that does not start cannot.
///
/// The core itself acts as the input method, so that `input.inject`
/// can commit texts into the focused text inputs (D33).
#[allow(clippy::expect_used, reason = "the US keymap comes with xkbcommon")]
fn new_seat(dh: &DisplayHandle) -> (SeatState<State>, Seat<State>) {
    let mut seat_state = SeatState::new();
    let mut seat = seat_state.new_wl_seat(dh, "seat0");
    #[allow(
        clippy::cast_possible_truncation,
        clippy::cast_possible_wrap,
        reason = "small"
    )]
    let (delay, rate) = (REPEAT_DELAY as i32, REPEAT_RATE as i32);
    let named = smithay::input::keyboard::XkbConfig::default();
    if let Err(err) = seat.add_keyboard(named, delay, rate) {
        tracing::error!("the keyboard layout of XKB_DEFAULT_LAYOUT: {err}; the US layout serves");
        seat.add_keyboard(us_layout(), delay, rate)
            .expect("the US keymap compiles");
    }
    seat.add_pointer();
    seat.text_input().set_compositor_input_method(true);
    (seat_state, seat)
}

impl State {
    /// Takes the requests that the clients sent. The event loop does it when
    /// one waits, and a text for a text input before it counts the commits
    /// of its client. Within a request it does nothing.
    pub fn read_clients(&mut self) -> std::io::Result<()> {
        self.drop_ended_clients();
        let display = Rc::clone(&self.display);
        if let Ok(mut display) = display.try_borrow_mut() {
            self.reading = (Instant::now(), HashMap::new());
            display.dispatch_clients(self)?;
        }
        Ok(())
    }

    /// The counts of the windows with a configure that the core keeps and
    /// of those that wait for a window manager, for [`Self::held`].
    pub fn configured_len(&self) -> [(&'static str, usize); 2] {
        [
            ("configured", self.configured.len()),
            ("waiting", self.waiting.len()),
        ]
    }
}

impl State {
    #[allow(clippy::too_many_lines, reason = "one field after the other")]
    pub fn new(
        display: Display<State>,
        loop_handle: LoopHandle<'static, State>,
        loop_signal: LoopSignal,
    ) -> Self {
        let dh = display.handle();
        dh.set_default_max_buffer_size(crate::ended::MAX_UNREAD);
        let (seat_state, seat) = new_seat(&dh);
        let display = add_display(display, &loop_handle);
        let idle_notifier_state = crate::security::idle_notifier(&dh, &loop_handle);
        let clock = Clock::<Monotonic>::new();
        create_globals(&dh, &clock);
        let primary_selection_state = PrimarySelectionState::new::<Self>(&dh);
        let toplevel_list = ForeignToplevelListState::new_with_filter::<Self>(&dh, unrestricted);
        Self {
            start_time: Instant::now(),
            animated_at: Instant::now(),
            recording: None,
            scene_clock: crate::record::SceneClock::default(),
            pointer_refreshed: Instant::now(),
            clock,
            time: Time::default(),
            compositor_state: CompositorState::new::<Self>(&dh),
            layer_shell_state: WlrLayerShellState::new_with_filter::<Self, _>(&dh, trusted),
            lock_state: SessionLockManagerState::new::<Self, _>(&dh, unrestricted),
            lock: None,
            xdg_shell_state: XdgShellState::new::<Self>(&dh),
            shm_state: ShmState::new::<Self>(&dh, vec![]),
            data_device_state: DataDeviceState::new::<Self>(&dh),
            clipboard: Clipboard::new(&dh, &primary_selection_state),
            primary_selection_state,
            popups: PopupManager::default(),
            popup_grab: None,
            seat_state,
            seat,
            ended: crate::ended::Ended::default(),
            display_handle: dh.clone(),
            display,
            assets: new_assets(&loop_handle),
            loop_handle,
            loop_signal,
            socket_name: OsString::new(),
            backend: None,
            dmabuf_state: DmabufState::new(),
            outputs: Vec::new(),
            bound_outputs: Vec::new(),
            told_outputs: Vec::new(),
            shown_windows: HashMap::new(),
            lid: crate::output::Lid::default(),
            output_management: OutputManagement::new(&dh),
            pointer_layout: Point::default(),
            pointer_told: None,
            pointer_time: InputTime::now(),
            inject_mark: None,
            cursor_status: CursorImageStatus::default_named(),
            focus_wanted: None,
            told_node: None,
            node_grab: None,
            press_via: None,
            client_drag: false,
            button_grab: None,
            hovered: None,
            pressed: None,
            watchdog: Watchdog::from_env(),
            last_act: None,
            last_real_press: None,
            last_real_button: None,
            last_hand: Hand::Pointer,
            chosen_manager: None,
            injected_press_is_real: false,
            injecting: false,
            layer_focus: None,
            node_under_layer: None,
            configured: HashMap::new(),
            idle_notifier_state,
            idle_inhibitors: Vec::new(),
            changed_surfaces: std::collections::BTreeMap::new(),
            reading: (Instant::now(), HashMap::new()),
            foreign_toplevel_list_state: toplevel_list,
            foreign_toplevels: HashMap::new(),
            foreign_toplevel_manager_state: ForeignToplevelManagerState::new(&dh),
            activation_state: XdgActivationState::new::<Self>(&dh),
            early_requests: HashMap::new(),
            unannounced: Vec::new(),
            waiting: HashMap::new(),
            given_by: HashMap::new(),
            stranded: Vec::new(),
            scene: Scene::default(),
            windows: HashMap::new(),
            pending_activations: Vec::new(),
            next_surface: 1,
            ipc: Ipc::default(),
            transactions: Transactions::default(),
            grants: Grants::default(),
            methods: Methods::default(),
            image_capture: ImageCapture::new(&dh),
            exports: crate::xdg_foreign::Exports::default(),
            copies: Copies::default(),
            held: Held::default(),
            input_settings: crate::devices::defaults(),
            input_devices: Vec::new(),
        }
    }

    /// The keyboard of the seat.
    #[allow(clippy::expect_used, reason = "new_seat adds the keyboard")]
    pub fn keyboard(&self) -> KeyboardHandle<State> {
        self.seat.get_keyboard().expect("the seat has a keyboard")
    }

    /// The pointer of the seat.
    #[allow(clippy::expect_used, reason = "new_seat adds the pointer")]
    pub fn pointer(&self) -> PointerHandle<State> {
        self.seat.get_pointer().expect("the seat has a pointer")
    }

    /// Ends chora and logs the reason, so that no end is silent.
    pub fn quit(&mut self, reason: &str) {
        tracing::info!(reason, "chora ends");
        self.loop_signal.stop();
    }

    /// The work after each turn of the event loop: animations, errors of
    /// effects, popups, the focus, and the output to all clients.
    /// The focus follows the protocols, for example after a popup grab
    /// ended.
    pub fn after_events(&mut self) {
        self.tell_changed_surfaces();
        self.end_unheard_focus();
        self.advance_animations();
        self.report_effect_errors();
        self.popups.cleanup();
        self.update_focus();
        self.tell_key_node();
        self.forget_dead_inhibitors();
        self.ipc_flush();
        if let Err(err) = self.display_handle.flush_clients() {
            tracing::warn!(?err, "flushing the wayland clients failed");
        }
        self.drop_ended_clients();
    }

    /// Tells the plugins about shaders of effects that failed in the last
    /// frames.
    pub fn report_effect_errors(&mut self) {
        for error in std::mem::take(&mut self.assets.effect_errors) {
            tracing::warn!(%error, "an effect failed");
            self.emit(&Event::EffectFailed { error });
        }
    }

    /// Moves the animations of the scene forward to now, and tells the
    /// plugins which ended. A recording moves them with its steps instead,
    /// and `record.hold` keeps them still between two recordings.
    pub fn advance_animations(&mut self) {
        let now = Instant::now();
        let last = std::mem::replace(&mut self.animated_at, now);
        if !self.scene.animating() {
            return;
        }
        if self.recording.is_none() && self.scene_clock == crate::record::SceneClock::Running {
            self.animate_by(now.duration_since(last).as_secs_f64() * 1000.0);
        }
        self.refresh_pointer_at(now);
    }

    /// Moves the animations of the scene forward by a time in
    /// milliseconds, and tells the plugins which ended.
    pub fn animate_by(&mut self, ms: f64) {
        if !self.scene.animating() {
            return;
        }
        for node in self.scene.advance(ms) {
            self.emit(&Event::AnimationDone {
                node: Some(node),
                output: None,
            });
        }
        for output in self.scene.advance_cameras(ms) {
            self.emit(&Event::AnimationDone {
                node: None,
                output: Some(output.clone()),
            });
            self.execute(vec![chora_scene::Effect::Camera(output)]);
        }
    }

    /// Refreshes the pointer after a step of the animations, at most
    /// every `POINTER_REFRESH`: the loop can run far more often than
    /// frames show. The last step refreshes it always: no later step does.
    fn refresh_pointer_at(&mut self, now: Instant) {
        if now - self.pointer_refreshed >= POINTER_REFRESH || !self.scene.animating() {
            self.pointer_refreshed = now;
            self.refresh_pointer();
        }
    }

    /// Opens the Wayland socket with a free name below `dir`, an already
    /// resolved and checked directory: the path does not go through the
    /// environment again, so a link swapped after the check gets no socket.
    ///
    /// # Errors
    ///
    /// No socket can be bound.
    pub fn listen_in(&mut self, dir: &std::path::Path) -> std::io::Result<()> {
        let (name, socket) = (1..33)
            .map(|n| format!("wayland-{n}"))
            .find_map(
                |name| match ListeningSocket::bind_absolute(dir.join(&name)) {
                    Err(BindError::AlreadyInUse) => None,
                    other => Some(other.map(|socket| (name, socket))),
                },
            )
            .unwrap_or(Err(BindError::AlreadyInUse))
            .map_err(std::io::Error::other)?;
        self.socket_name = OsString::from(name);
        let source = Generic::new(socket, Interest::READ, Mode::Level);
        let own = Rc::new(Cell::new(None));
        let token = own.clone();
        let inserted = self
            .loop_handle
            .insert_source(source, move |_, socket, state| {
                if let Err(err) = state.accept_clients(socket) {
                    tracing::warn!("accepting fails, pausing for a second: {err}");
                    state.pause_listener(own.get());
                }
                Ok(PostAction::Continue)
            })
            .map_err(|err| std::io::Error::other(err.to_string()))?;
        token.set(Some(inserted));
        Ok(())
    }

    /// Registers a new toplevel. Its surface node follows with the first
    /// commit, so that no client configures it before the initial
    /// configure. Clients cannot create ids of the form `s1`, so the id
    /// stays free until then.
    pub fn add_window(&mut self, window: Window) {
        let id = format!("s{}", self.next_surface);
        self.next_surface += 1;
        self.windows.insert(id, window);
    }

    /// The id of the surface node of a toplevel surface.
    pub fn surface_id(&self, surface: &WlSurface) -> Option<String> {
        self.windows
            .iter()
            .find(|(_, w)| w.toplevel().is_some_and(|t| t.wl_surface() == surface))
            .map(|(id, _)| id.clone())
    }

    /// The app id, the title and the size of a toplevel.
    pub fn surface_info(&self, id: &str) -> SurfaceInfo {
        let Some(toplevel) = self.windows.get(id).and_then(Window::toplevel) else {
            return SurfaceInfo::default();
        };
        let size = self.windows[id].geometry().size;
        let server = toplevel.with_pending_state(|state| {
            state.decoration_mode == Some(xdg_toplevel_decoration::Mode::ServerSide)
        });
        let decoration = Some(if server {
            Decoration::Server
        } else {
            Decoration::Client
        });
        let client = (self.display_handle)
            .get_client(smithay::reexports::wayland_server::Resource::id(
                toplevel.wl_surface(),
            ))
            .ok()
            .and_then(|c| c.get_data::<crate::client::ClientState>()?.name.clone());
        with_states(toplevel.wl_surface(), |states| {
            let fixed = {
                let mut bounds = states.cached_state.get::<SurfaceCachedState>();
                let bounds = bounds.current();
                let [w, h] = [bounds.min_size.w, bounds.min_size.h];
                w > 0 && h > 0 && bounds.min_size == bounds.max_size
            };
            #[allow(clippy::expect_used, reason = "smithay adds the role data")]
            let data = states
                .data_map
                .get::<XdgToplevelSurfaceData>()
                .expect("every toplevel has role data")
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            SurfaceInfo {
                app_id: data.app_id.clone(),
                title: data.title.clone(),
                size: Some([size.w, size.h]),
                decoration,
                client: client.clone(),
                fixed,
            }
        })
    }

    /// Starts the deadline of a free surface, see [`RESERVATION`]. A
    /// surface that waits already keeps its giver.
    pub fn reserved(&mut self, surface: &str, giver: Option<&str>, chosen: bool) {
        let until = self.time.now() + RESERVATION;
        let giver = giver
            .map(String::from)
            .or_else(|| self.waiting.remove(surface).and_then(|w| w.giver));
        let waiting = Waiting {
            until,
            giver,
            chosen,
        };
        self.waiting.insert(surface.to_owned(), waiting);
        let _ = self.expire_at(until);
    }

    /// Whether a surface has neither an owner nor a parent.
    fn free(&self, surface: &str) -> bool {
        (self.scene.node(surface)).is_some_and(|n| n.owner.is_none() && n.parent.is_none())
    }

    /// Handles the free surfaces whose deadline passed: the core hands
    /// each to a definite window manager, or shows it when the one it
    /// chose did not attach it either.
    pub fn expire_reservations(&mut self, now: Instant) {
        let due: Vec<String> = (self.waiting.iter())
            .filter(|(_, w)| w.until <= now)
            .map(|(surface, _)| surface.clone())
            .collect();
        for surface in due {
            let Some(waiting) = self.waiting.remove(&surface) else {
                continue;
            };
            if !self.free(&surface) {
                continue;
            }
            if waiting.chosen {
                self.place_free(&surface);
            } else {
                let late = self.scene.node(&surface).and_then(|n| n.to.clone());
                self.hand_over(&surface, waiting.giver.as_deref(), late.as_deref());
            }
        }
    }

    /// Hands a free surface to a definite window manager (D55): the
    /// giver, else the one that a new window would go to, else any client
    /// with a claim; never `except`, and only connected clients with a
    /// claim. Only that one hears `surface.detached`. Without one, the core
    /// shows the surface itself.
    /// A client socket manages only the windows of its own name.
    pub fn hand_over(&mut self, surface: &str, giver: Option<&str>, except: Option<&str>) {
        if !self.free(surface) {
            return;
        }
        self.given_by.remove(surface);
        let client = (self.scene.node(surface)).and_then(|n| n.surface.as_ref()?.client.clone());
        let pointer = self
            .spot(self.pointer_layout)
            .map_or([f64::NAN; 2], |s| [s.scene.x, s.scene.y]);
        let focused = self.focused_surface().map(String::from);
        let first = self.first_manager();
        let (ipc, scene) = (&self.ipc, &self.scene);
        let new = chora_scene::NewToplevel {
            parent: None,
            focused: focused.as_deref(),
            chosen: self.chosen_manager(),
            point: pointer,
            first: first.as_deref(),
        };
        let manager = |n: &str| {
            Some(n) != except
                && ipc.has_client(n)
                && (!ipc.has_socket(n) || client.as_deref() == Some(n))
                && scene.holds_claim(n)
        };
        let to = (giver.filter(|g| manager(g)))
            .or_else(|| scene.manager_of_new(&new, manager))
            .or_else(|| {
                (scene.nodes())
                    .filter(|n| n.props.claim.is_some())
                    .filter_map(|n| n.owner.as_deref())
                    .find(|o| manager(o))
            })
            .map(String::from);
        let Some(to) = to else {
            self.place_free(surface);
            return;
        };
        self.scene.reserve(surface, Some(&to));
        self.reserved(surface, giver, true);
        if self.focused_surface() == Some(surface) {
            self.focus(None);
        }
        let scene = &self.scene;
        let event = Event::SurfaceDetached {
            surface: surface.into(),
        };
        (self.ipc).send_subscribed(Some(&to), &event, |s| window_client(scene, s));
    }

    /// Shows a free surface that no window manager takes at the top left
    /// of the first output, without an owner.
    fn place_free(&mut self, surface: &str) {
        self.waiting.remove(surface);
        let [x, y, ..] = self.reset_area();
        self.scene.place_free(surface, [x, y]);
        tracing::info!(
            surface,
            "no window manager takes the window; the core shows it"
        );
    }

    /// Executes the effects of a client that went: each surface it frees
    /// goes to a definite window manager that is still connected, not to
    /// the first client that takes it (D55). When that one goes too
    /// before it attaches the surface, this runs again for it.
    pub fn execute_gone(&mut self, effects: Vec<Effect>, gone: &str) {
        for effect in effects {
            if let Effect::Detached(surface) = effect {
                let waiting = self.waiting.get(&surface).and_then(|w| w.giver.clone());
                let giver = waiting.or_else(|| self.giver_to(&surface, gone));
                self.hand_over(&surface, giver.as_deref(), None);
            } else {
                self.execute(vec![effect]);
            }
        }
    }

    /// Takes the client that gave a window to a window manager, if that
    /// one got the window from it.
    pub(crate) fn giver_to(&mut self, surface: &str, receiver: &str) -> Option<String> {
        let (giver, to) = self.given_by.remove(surface)?;
        (to == receiver).then_some(giver)
    }

    /// A surface that became free: one that a client gave away or that
    /// waited for a window manager goes to a definite window manager at
    /// once, as its receiver went (D55); every other one is free to take
    /// for every client, and waits.
    pub fn freed(&mut self, surface: &str) {
        if let Some(giver) = self.waiting.get(surface).map(|w| w.giver.clone()) {
            self.hand_over(surface, giver.as_deref(), None);
            return;
        }
        if self.focused_surface() == Some(surface) {
            self.focus(None);
        }
        self.given_by.remove(surface);
        self.reserved(surface, None, false);
        self.emit(&Event::SurfaceDetached {
            surface: surface.into(),
        });
    }

    /// Sends an event to all subscribed clients.
    pub fn emit(&mut self, event: &Event) {
        let scene = &self.scene;
        self.ipc.broadcast(event, |s| window_client(scene, s));
    }

    /// Executes the effects of an applied transaction.
    /// A surface that a window manager attached waits no more.
    /// The transaction sent its configure events when it started.
    pub fn execute(&mut self, effects: Vec<Effect>) {
        let scene = &self.scene;
        (self.waiting).retain(|s, _| scene.node(s).is_some_and(|n| n.owner.is_none()));
        let with = |s: &str, to: &str| {
            let owner = scene.node(s).map(|n| n.owner.as_deref());
            owner.is_some_and(|o| o.is_none_or(|o| o == to))
        };
        self.given_by.retain(|s, (_, to)| with(s, to));
        for effect in effects {
            match effect {
                Effect::Configure { .. } => {}
                Effect::Focus(surface) => self.focus_of_scene(surface.as_deref()),
                Effect::Close(surface) => {
                    if let Some(t) = self.windows.get(&surface).and_then(Window::toplevel) {
                        t.send_close();
                    }
                }
                Effect::Detached(surface) => self.freed(&surface),
                Effect::Reserved { surface, to, from } => {
                    if self.focused_surface() == Some(surface.as_str()) {
                        self.focus(None);
                    }
                    self.reserved(&surface, Some(&from), false);
                    self.given_by.insert(surface.clone(), (from, to.clone()));
                    let scene = &self.scene;
                    let event = Event::SurfaceDetached { surface };
                    (self.ipc).send_subscribed(Some(&to), &event, |s| window_client(scene, s));
                }
                Effect::GrabGiven {
                    surface,
                    to,
                    from,
                    grab,
                } => self.move_grab(&surface, &to, &from, grab),
                Effect::Camera(name) => {
                    for output in self.output_info().into_iter().filter(|o| o.name == name) {
                        self.tell_output(output);
                    }
                }
                Effect::Requested {
                    node,
                    owner,
                    by,
                    action,
                    args,
                } => {
                    let event = Event::NodeRequested {
                        node,
                        client: by,
                        action: action.to_owned(),
                        args,
                    };
                    self.ipc.ask_owner(&owner, &event);
                }
            }
        }
    }

    /// Sends a configure event and returns its serial, if the state changed.
    pub fn configure(
        &mut self,
        surface: &str,
        size: Option<[i32; 2]>,
        states: &[ToplevelState],
    ) -> Option<Serial> {
        let toplevel = self.windows.get(surface)?.toplevel()?.clone();
        set_pending(&toplevel, size, states);
        self.configured
            .insert(surface.into(), (size, states.to_vec()));
        self.restate_toplevel(surface);
        toplevel.send_pending_configure()
    }

    /// The toplevel states of the last configure of a surface node.
    pub fn configured_states(&self, surface: &str) -> &[ToplevelState] {
        self.configured
            .get(surface)
            .map_or(&[], |(_, states)| states.as_slice())
    }

    /// Forgets the configure of a surface that goes.
    pub fn configured_forget(&mut self, surface: &str) {
        self.configured.remove(surface);
    }

    /// The surface node that has the focus, as plugins set it.
    pub fn focused_surface(&self) -> Option<&str> {
        self.focus_wanted.as_deref()
    }

    /// The keyboard focus of a surface and of a node.
    fn focus_now(&self) -> [Option<String>; 2] {
        let node = self.scene.focused_node().map(String::from);
        [self.focused_surface().map(String::from), node]
    }

    /// The connected window manager with a claim whose connection is the
    /// oldest (D55): with the pointer in no claim and no focus, a new
    /// window goes there, so that the look that joined last does not get
    /// it by coming (ti-38).
    pub fn first_manager(&self) -> Option<String> {
        (self.scene.nodes())
            .filter(|n| n.props.claim.is_some())
            .filter_map(|n| n.owner.as_deref())
            .filter_map(|owner| Some((self.ipc.conns_of(owner).into_iter().min()?, owner)))
            .min()
            .map(|(_, owner)| owner.to_owned())
    }

    /// The window manager that a click of the user chose for a new
    /// window, while the keyboard focus is the one at that click.
    pub fn chosen_manager(&self) -> Option<&str> {
        let (manager, focus, _) = self.chosen_manager.as_ref()?;
        (*focus == self.focus_now()).then_some(manager.as_str())
    }

    /// A button press of the user chooses the window manager of the next
    /// new windows (D55): on a point of a claim with no window under it,
    /// the owner of the smallest such claim, unless it has the keyboard
    /// focus anyway. The press takes the keyboard from the window or node
    /// that had it, so that no key typed next strays into another look
    /// (sh-23), also from the one that waits under a layer surface, unless
    /// it lands on an input node, which takes the press
    /// for itself; the keys go to the manager chosen. Any other press of
    /// the user ends the choice, and so does every press while the session
    /// is locked: no claim is shown then.
    pub fn choose_manager(&mut self) {
        if self.lock.is_some() {
            self.chosen_manager = None;
            return;
        }
        let spot = self.spot(self.pointer_layout);
        let on_input = spot
            .as_ref()
            .is_some_and(|spot| crate::render::node_under(self, spot).is_some());
        let empty = spot
            .as_ref()
            .is_some_and(|spot| crate::render::surface_under(self, spot).is_none());
        let point = spot.map_or([f64::NAN; 2], |s| [s.scene.x, s.scene.y]);
        let scene = &self.scene;
        let holder = (self.node_under_layer.as_deref()).or_else(|| self.focused_surface());
        let focused = scene
            .focused_node_owner()
            .or_else(|| scene.node(holder?)?.owner.as_deref());
        let claimant = chora_scene::claimant_at(scene.nodes(), point, |n| self.ipc.live(n))
            .filter(|manager| empty && Some(*manager) != focused)
            .map(String::from);
        if claimant.is_some() && !on_input {
            self.node_under_layer = None;
            self.scene.unfocus_node();
            if self.focused_surface().is_some() {
                self.focus(None);
            } else {
                self.update_focus();
            }
        }
        self.chosen_manager = claimant.map(|manager| (manager, self.focus_now(), false));
    }

    /// A key of the user that the window manager of `conn` grabbed
    /// chooses it for the next new windows, as a click on its empty claim
    /// does (D55), when its claim holds the pointer or the keyboard focus:
    /// the window that the key starts opens where the person is. A
    /// manager that has the keyboard focus anyway is chosen by the focus,
    /// so the key changes nothing then, nor where the manager with the
    /// keyboard claims the same point, as two looks on one screen do, nor
    /// anywhere else, except that it
    /// ends a choice that a key made: a chord of the manager that has the
    /// keyboard takes the place back, as Super+e of the Start menu of a
    /// face does after a chord of the screen's manager. The grabs of the
    /// manager that has the keyboard are never held back for that choice.
    pub fn choose_manager_of(&mut self, conn: u64) {
        let Some(name) = self.ipc.name(conn).map(String::from) else {
            return;
        };
        let scene = &self.scene;
        let focused = self.focused_surface();
        let focus_owner = scene
            .focused_node_owner()
            .or_else(|| scene.node(focused?)?.owner.as_deref());
        if focus_owner == Some(name.as_str()) {
            if self
                .chosen_manager
                .as_ref()
                .is_some_and(|(.., by_key)| *by_key)
            {
                self.chosen_manager = None;
            }
            return;
        }
        let pointer = self
            .spot(self.pointer_layout)
            .map(|s| [s.scene.x, s.scene.y]);
        let focus = focused.and_then(|id| {
            let list = scene.draw_list();
            let placed = list.iter().find(|p| p.node.id == id)?;
            let (x, y) = placed.transform.apply(0.0, 0.0);
            Some([x, y])
        });
        let claims = |owner: Option<&str>, [px, py]: [f64; 2]| {
            owner.is_some()
                && scene.nodes().any(|n| {
                    n.owner.as_deref() == owner
                        && n.props.claim.is_some_and(|[x, y, w, h]| {
                            (x..x + w).contains(&px) && (y..y + h).contains(&py)
                        })
                })
        };
        let chosen = (pointer.into_iter().chain(focus))
            .any(|at| claims(Some(&name), at) && !claims(focus_owner, at));
        if chosen {
            self.chosen_manager = Some((name, self.focus_now(), true));
        }
    }

    /// Whether a press counts as one of the person: every one that was not
    /// injected, and in the test mode of `injected_press_is_real` each.
    pub const fn is_real(&self, injected: bool) -> bool {
        !injected || self.injected_press_is_real
    }

    /// Notes a key or button press. A real one is the newest real press;
    /// an injected one ends the real press and the act before it, so that
    /// no token carries an act that an injection hides.
    pub fn track_press(&mut self, serial: Serial, injected: bool) {
        let real = self.is_real(injected);
        self.last_real_press = real.then_some(serial);
        if !real {
            self.last_act = None;
            self.forget_real_button();
        }
    }

    /// An injected input ends the button press of the user, except in
    /// the test mode of `injected_press_is_real`.
    pub fn forget_real_button(&mut self) {
        if !self.injected_press_is_real {
            self.last_real_button = None;
        }
    }

    /// Takes the newest real press as the act that activation tokens of
    /// the connections `conns` may carry, unless the session is locked.
    /// Called only for a press that a client took as a command: a key or
    /// button it grabbed, a key to its node, a press on its node, or a real
    /// press on a layer surface at its claim or of a program it started.
    pub fn note_act(&mut self, conns: Vec<u64>) {
        let Some(serial) = self.last_real_press.filter(|_| self.lock.is_none()) else {
            return;
        };
        if conns.is_empty() {
            return;
        }
        if self.last_act.as_ref().is_none_or(|a| a.serial != serial) {
            self.last_act = Some(Act {
                serial,
                at: self.time.now(),
                conns,
                stamped: false,
                used: false,
            });
        }
    }

    /// The connections of the process that started the client of a layer
    /// surface, for [`Self::note_act`]: a launcher shows its list with a
    /// program such as fuzzel, and what the person chooses there is for the
    /// launcher. A window gives nothing: a key typed into it is no command.
    pub fn starter_conns(&self, surface: &WlSurface) -> Vec<u64> {
        if !self.is_layer_surface(surface) {
            return Vec::new();
        }
        let client = smithay::reexports::wayland_server::Resource::client(surface);
        client
            .and_then(|c| c.get_credentials(&self.display_handle).ok())
            .and_then(|c| crate::process::parent_of(c.pid))
            .map_or_else(Vec::new, |pid| self.ipc.conns_of_process(pid))
    }

    /// The connections of the owner of a node, for [`Self::note_act`].
    pub fn owner_conns(&self, owner: Option<&str>) -> Vec<u64> {
        owner.map_or_else(Vec::new, |name| self.ipc.conns_of(name))
    }

    /// Focuses a surface node, or nothing. A new focused surface takes the
    /// keyboard from a layer surface that a click focused. Taskbars learn
    /// first which surface lost the focus, because some expect one active
    /// toplevel at a time.
    pub fn focus(&mut self, surface: Option<&str>) {
        if surface.is_some() {
            self.scene.unfocus_node();
        }
        self.scene.set_focused(surface);
        self.focus_of_scene(surface);
    }

    /// Moves the focus that a transaction set; the scene knows it already.
    /// A node that took the keyboard in the same transaction (the step back
    /// of the construct: no surface, then its own node) is told first, so
    /// that a window manager that hears the surface go does not give its
    /// icons the keys that a node of another client has.
    fn focus_of_scene(&mut self, surface: Option<&str>) {
        let previous = std::mem::replace(&mut self.focus_wanted, surface.map(Into::into));
        if surface.is_some() {
            self.layer_focus = None;
            self.node_under_layer = None;
        }
        if previous.as_deref() != surface {
            self.leave_menu(surface);
        }
        self.update_focus();
        if previous.as_deref() != surface {
            self.tell_key_node();
            self.emit(&Event::FocusChanged {
                surface: surface.map(Into::into),
            });
        }
        for id in [previous, self.focus_wanted.clone()].into_iter().flatten() {
            self.restate_toplevel(&id);
        }
    }

    /// Gives the keyboard to a layer surface after a click, or takes it
    /// back. A click on a layer surface that takes the keyboard on demand
    /// ends the focus of a node, as a click on a toplevel does; the node
    /// gets the keyboard back when the layer surface goes or a click beside
    /// it takes the keyboard from it, as the focused surface does. The
    /// window manager that this click chose stays the one chosen.
    pub fn set_layer_focus(&mut self, layer: Option<WlSurface>) {
        let on_demand = layer.as_ref().is_some_and(|l| self.on_demand_layer(l));
        let node = on_demand && self.scene.focused_node().is_some();
        if node {
            self.node_under_layer = self.scene.focused_node().map(String::from);
            self.scene.unfocus_node();
        } else if !on_demand {
            let chosen = self.chosen_manager().is_some();
            self.node_gets_keyboard_back();
            let now = self.focus_now();
            if let Some((_, focus, _)) = self.chosen_manager.as_mut().filter(|_| chosen) {
                *focus = now;
            }
        }
        if node || self.layer_focus != layer {
            self.layer_focus = layer;
            self.update_focus();
        }
    }

    /// Whether a layer surface that a click focused has the keyboard.
    pub(crate) fn layer_has_keyboard(&self) -> bool {
        self.layer_focus.is_some()
    }

    /// Ends the focus of a node of a confined client that does not hear its
    /// keys: the press that allowed it is long gone when it listens later.
    fn end_unheard_focus(&mut self) {
        let owner = self.scene.focused_node_owner();
        let deaf = |owner: &str| !self.ipc.subscribes(owner, "node.key");
        if owner.is_some_and(|owner| deaf(owner) && self.ipc.confined_client(owner)) {
            self.scene.unfocus_node();
        }
    }

    /// Tells the clients with `focus.node` when the node that has the
    /// keyboard changed, by `focus_node`, a click, a lock or a client that
    /// went: the focused surface stays, so no `focus.changed` says it.
    fn tell_key_node(&mut self) {
        let (node, owner) = self.key_node().unzip();
        if node == self.told_node {
            return;
        }
        self.told_node.clone_from(&node);
        self.emit(&Event::FocusNode { node, owner });
    }

    /// The node of `focus_node` that gets the keys, and its owner: not while
    /// the session is locked or a layer surface takes the keyboard, and not
    /// while no connection of the owner hears them, as what a person types
    /// would go to nobody.
    pub fn key_node(&self) -> Option<(String, String)> {
        if self.lock.is_some() || self.exclusive_layer().is_some() {
            return None;
        }
        let owner = self.scene.focused_node_owner()?;
        if !self.ipc.subscribes(owner, "node.key") {
            return None;
        }
        Some((self.scene.focused_node()?.into(), owner.into()))
    }

    /// The layer surface with the keyboard went or lost it to a click: the
    /// node that had it before gets it again, unless another node took it meanwhile, the node went
    /// or its client did.
    fn node_gets_keyboard_back(&mut self) {
        let Some(id) = self.node_under_layer.take() else {
            return;
        };
        let owner = self.scene.node(&id).and_then(|n| n.owner.as_deref());
        let live = owner.is_some_and(|owner| self.ipc.live(owner));
        if live && self.scene.focused_node().is_none() {
            self.scene.refocus_node(&id);
        }
    }

    /// Moves the keyboard to the surface that should have it: the lock
    /// screen, a layer surface that takes it exclusively, none while a node
    /// has the focus, a layer surface after a click, or the focused surface
    /// node. A popup grab keeps the keyboard, unless the session locks, a
    /// layer surface takes it, a node gets the focus or the focus moves to
    /// another surface.
    /// A clicked layer surface keeps the keyboard only while it accepts it.
    /// A launcher ends a popup grab, for example of an open menu.
    pub fn update_focus(&mut self) {
        let keyboard = self.keyboard();
        if let Some(layer) = self.layer_focus.take() {
            self.layer_focus = self.keyboard_layer(&layer);
            if self.layer_focus.is_none() {
                self.node_gets_keyboard_back();
            }
        }

        if self.lock.is_some() {
            let target = self.lock_focus();
            self.close_grabbed_popups();
            keyboard.unset_grab(self);
            if keyboard.current_focus() != target {
                keyboard.set_focus(self, target, SERIAL_COUNTER.next_serial());
            }
            self.release_pointer_constraint();
            return;
        }
        let exclusive = self.exclusive_layer();
        let node = self.key_node().is_some();
        let taken = node || exclusive.is_some();
        if taken
            && self
                .menu_root()
                .is_some_and(|root| exclusive.as_ref() != Some(&root))
        {
            self.close_grabbed_popups();
        }
        if popup_grabbed(&keyboard) {
            if !taken {
                return;
            }
            keyboard.unset_grab(self);
        }
        let window = self
            .focus_wanted
            .as_ref()
            .and_then(|s| self.windows.get(s))
            .and_then(Window::toplevel)
            .map(|t| t.wl_surface().clone());
        let clicked = self.layer_focus.clone();
        let target = if node {
            None
        } else {
            exclusive.or(clicked).or(window)
        };
        if keyboard.current_focus() != target {
            let serial = self.enter_serial(target.as_ref());
            keyboard.set_focus(self, target, serial);
        }
        self.release_pointer_constraint();
    }

    /// The serial of the keyboard enter of `target`: that of the real button
    /// press that is still down when its client got that press, for the press
    /// brings the window into use. A client that starts a drag with the newest
    /// serial that it has, as GTK does, then names its press. Every other
    /// enter has a serial of its own, also that of a client on a client socket
    /// whose window had no keyboard: such a client starts no drag.
    fn enter_serial(&self, target: Option<&WlSurface>) -> Serial {
        self.last_real_button
            .map(|(press, _)| press)
            .filter(|press| target.is_some_and(|t| self.pressed(t, *press)))
            .unwrap_or_else(|| SERIAL_COUNTER.next_serial())
    }
}

/// Whether a popup grab holds the keyboard. The grab of an input method
/// starts without a focus and lets focus changes through, so it does not
/// count: it lasts as long as the input method runs.
pub fn popup_grabbed(keyboard: &KeyboardHandle<State>) -> bool {
    keyboard
        .grab_start_data()
        .is_some_and(|d| d.focus.is_some())
}

fn set_pending(toplevel: &ToplevelSurface, size: Option<[i32; 2]>, states: &[ToplevelState]) {
    toplevel.with_pending_state(|pending| {
        pending.size = size.map(|[w, h]| (w, h).into());
        for (state, xdg) in xdg_states() {
            set_xdg_states(&mut pending.states, xdg, states.contains(&state));
        }
    });
}

fn set_xdg_states(
    pending: &mut smithay::wayland::shell::xdg::ToplevelStateSet,
    xdg: &[xdg_toplevel::State],
    on: bool,
) {
    for s in xdg {
        if on {
            pending.set(*s);
        } else {
            pending.unset(*s);
        }
    }
}

/// The xdg states for each toplevel state of the API.
fn xdg_states() -> [(ToplevelState, &'static [xdg_toplevel::State]); 4] {
    use xdg_toplevel::State as X;
    [
        (ToplevelState::Activated, &[X::Activated]),
        (
            ToplevelState::Tiled,
            &[X::TiledLeft, X::TiledRight, X::TiledTop, X::TiledBottom],
        ),
        (ToplevelState::Maximized, &[X::Maximized]),
        (ToplevelState::Fullscreen, &[X::Fullscreen]),
    ]
}

/// Adds the display to the event loop, so that it dispatches the requests
/// of the clients.
#[allow(clippy::expect_used, reason = "a new event loop takes a source")]
fn add_display(
    display: Display<State>,
    loop_handle: &LoopHandle<'static, State>,
) -> Rc<RefCell<Display<State>>> {
    let waits = (display.as_fd().try_clone_to_owned()).expect("a second name of the poll fd");
    loop_handle
        .insert_source(
            Generic::new(waits, Interest::READ, Mode::Level),
            |_, _, state| state.read_clients().map(|()| PostAction::Continue),
        )
        .expect("the event loop accepts the display");
    Rc::new(RefCell::new(display))
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};
    use smithay::{
        backend::input::{ButtonState, InputTime, KeyState},
        output::Output,
    };
    use wayland_client::Proxy;
    use wayland_protocols::xdg::shell::client::xdg_toplevel::State as Xdg;
    use wayland_protocols_wlr::layer_shell::v1::client::{
        zwlr_layer_shell_v1::Layer, zwlr_layer_surface_v1::KeyboardInteractivity,
    };

    use crate::testing::{
        Client, Core, TempDir, alone, out_of_descriptors,
        wayland::{LayerSurface, Toplevel, Wayland},
    };

    /// The protocol id of the surface with the keyboard focus.
    fn keyboard(core: &Core) -> Option<u32> {
        let keyboard = core.state.seat.get_keyboard().expect("a keyboard");
        keyboard
            .current_focus()
            .map(|s| smithay::reexports::wayland_server::Resource::id(&s).protocol_id())
    }

    fn id(toplevel: &Toplevel) -> u32 {
        toplevel.surface.id().protocol_id()
    }

    fn apply(commands: &Value) -> Value {
        json!({ "commands": commands })
    }

    fn focus(surface: Option<&str>) -> Value {
        apply(&json!([{"focus": {"surface": surface}}]))
    }

    /// A layer surface on the output that accepts the keyboard on demand,
    /// with the keyboard as after a click.
    fn click_layer(core: &mut Core, wayland: &mut Wayland, output: &Output) -> LayerSurface {
        let panel = wayland.layer(core, Layer::Top, KeyboardInteractivity::OnDemand);
        let layer = smithay::desktop::layer_map_for_output(output)
            .layers()
            .next()
            .map(|l| l.wl_surface().clone());
        core.state.set_layer_focus(layer);
        panel
    }

    /// A core with a window manager that attached two toplevels `s1` and
    /// `s2` of one client.
    fn two_windows() -> (Core, Wayland, Client, Toplevel, Toplevel) {
        let mut core = Core::new();
        let mut wayland = Wayland::connect(&mut core);
        let first = wayland.toplevel(&mut core, "first");
        let second = wayland.toplevel(&mut core, "second");
        let mut wm = core.named("wm");
        wm.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["node.key"]}),
        );
        let attach = apply(&json!([
            {"attach": {"surface": "s1", "parent": "root"}},
            {"attach": {"surface": "s2", "parent": "root"}},
        ]));
        wm.ok(&mut core, "scene.apply", attach);
        (core, wayland, wm, first, second)
    }

    #[test]
    fn the_focused_surface_gets_the_keyboard() {
        let (mut core, _wayland, mut wm, first, second) = two_windows();
        assert_eq!(keyboard(&core), None);
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        assert_eq!(keyboard(&core), Some(id(&first)));
        assert_eq!(core.state.focused_surface(), Some("s1"));
        wm.ok(&mut core, "scene.apply", focus(Some("s2")));
        assert_eq!(keyboard(&core), Some(id(&second)));
        wm.ok(&mut core, "scene.apply", focus(None));
        assert_eq!(keyboard(&core), None);
    }

    /// The focus of a window of another client is only a request (D31).
    #[test]
    fn a_client_focuses_only_its_own_surfaces() {
        let (mut core, _wayland, mut wm, first, _second) = two_windows();
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let mut agent = core.named("agent");
        agent.ok(&mut core, "scene.apply", focus(Some("s2")));
        assert_eq!(keyboard(&core), Some(id(&first)));
    }

    #[test]
    fn a_client_that_cleared_the_focus_can_give_it_back() {
        let (mut core, _wayland, mut wm, first, _second) = two_windows();
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let mut launcher = core.named("launcher");
        launcher.ok(&mut core, "scene.apply", focus(None));
        assert_eq!(keyboard(&core), None);
        launcher.ok(&mut core, "scene.apply", focus(Some("s1")));
        assert_eq!(keyboard(&core), Some(id(&first)));
        launcher.ok(&mut core, "scene.apply", focus(Some("s2")));
        assert_eq!(
            keyboard(&core),
            Some(id(&first)),
            "only the surface that had it, the rest is a request"
        );
    }

    #[test]
    fn the_keyboard_leaves_a_destroyed_window() {
        let (mut core, mut wayland, mut wm, first, _second) = two_windows();
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let events = json!({"events": ["surface.destroyed"]});
        wm.ok(&mut core, "events.subscribe", events);
        wayland.destroy(&mut core, &first);
        assert_eq!(keyboard(&core), None);
        assert_eq!(wm.event_names(&mut core), ["surface.destroyed"]);
        let (_, message) = wm.fails(&mut core, "scene.apply", focus(Some("s1")));
        assert!(message.contains("s1"), "{message}");
    }

    #[test]
    fn an_exclusive_layer_surface_takes_the_keyboard_and_gives_it_back() {
        let (mut core, mut wayland, mut wm, first, second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        wayland.roundtrip(&mut core);
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let bar = wayland.layer(&mut core, Layer::Top, KeyboardInteractivity::None);
        assert_eq!(keyboard(&core), Some(id(&first)), "a bar takes no keyboard");
        let launcher = wayland.layer(&mut core, Layer::Overlay, KeyboardInteractivity::Exclusive);
        assert_eq!(keyboard(&core), Some(launcher.surface.id().protocol_id()));
        wm.ok(&mut core, "scene.apply", focus(Some("s2")));
        assert_eq!(
            keyboard(&core),
            Some(launcher.surface.id().protocol_id()),
            "the launcher keeps the keyboard"
        );
        wayland.destroy_layer(&mut core, &launcher);
        assert_eq!(keyboard(&core), Some(id(&second)));
        wayland.destroy_layer(&mut core, &bar);
        assert_eq!(keyboard(&core), Some(id(&second)));
    }

    #[test]
    fn a_clicked_layer_surface_takes_the_keyboard_from_a_focused_node() {
        let (mut core, mut wayland, mut wm, _first, _second) = two_windows();
        let output = core.add_output("HDMI-1", (800, 600));
        wayland.roundtrip(&mut core);
        let desk = apply(&json!([
            {"create": {"id": "desk", "kind": "rect", "parent": "root", "props": {"size": [1, 1]}}},
            {"focus_node": {"node": "desk"}},
        ]));
        wm.ok(&mut core, "scene.apply", desk);
        assert!(core.state.key_node().is_some());
        let panel = click_layer(&mut core, &mut wayland, &output);
        assert_eq!(keyboard(&core), Some(panel.surface.id().protocol_id()));
        assert_eq!(core.state.key_node(), None);
    }

    /// The chat over an open dialog: the dialog has the keyboard again when
    /// the field of the chat goes, unless another node took it meanwhile.
    #[test]
    fn a_node_gets_the_keyboard_back_when_the_layer_surface_goes() {
        let (mut core, mut wayland, mut wm, _first, _second) = two_windows();
        let output = core.add_output("HDMI-1", (800, 600));
        wayland.roundtrip(&mut core);
        let create = |id: &str| json!({"create": {"id": id, "kind": "rect", "parent": "root", "props": {"size": [1, 1]}}});
        let nodes = [create("desk"), create("dialog")];
        wm.ok(&mut core, "scene.apply", apply(&json!(nodes)));
        let to = |node: &str| apply(&json!([{"focus_node": {"node": node}}]));
        let holder = |core: &Core| core.state.key_node().map(|(node, _)| node);
        for (taken, back) in [(None, "dialog"), (Some("desk"), "desk")] {
            wm.ok(&mut core, "scene.apply", to("dialog"));
            let field = click_layer(&mut core, &mut wayland, &output);
            assert_eq!(holder(&core), None);
            if let Some(node) = taken {
                wm.ok(&mut core, "scene.apply", to(node));
            }
            wayland.destroy_layer(&mut core, &field);
            assert_eq!(holder(&core).as_deref(), Some(back));
        }
        wm.ok(&mut core, "scene.apply", to("dialog"));
        let field = click_layer(&mut core, &mut wayland, &output);
        wm.ok(&mut core, "scene.apply", focus(Some("s2")));
        wayland.destroy_layer(&mut core, &field);
        assert_eq!(holder(&core), None, "the window has the keyboard");
    }

    /// A click beside the field of the chat takes the keyboard from it: the
    /// node that had it before has it again, also when the press reaches no
    /// client that asks for the keys; a window that a click focuses keeps it.
    #[test]
    fn a_node_gets_the_keyboard_back_after_a_click_beside_the_layer_surface() {
        for (focuses, back) in [("nobody", Some("desk")), ("manager", None), ("core", None)] {
            let window = focuses != "nobody";
            let (mut core, mut wayland, mut wm, first, _second) = two_windows();
            let output = core.add_output("HDMI-1", (800, 600));
            wayland.roundtrip(&mut core);
            if window {
                wayland.attach(&mut core, &first, (800, 600));
                wm.ok(&mut core, "scene.apply", focus(Some("s1")));
            }
            let desk = json!([
                {"create": {"id": "desk", "kind": "rect", "parent": "root", "props": {"size": [1, 1]}}},
                {"focus_node": {"node": "desk"}},
            ]);
            wm.ok(&mut core, "scene.apply", apply(&desk));
            let _field = click_layer(&mut core, &mut wayland, &output);
            assert_eq!(core.state.key_node(), None, "the field has it");
            click(&mut core, (400.0, 300.0));
            match focuses {
                "manager" => drop(wm.ok(&mut core, "scene.apply", focus(Some("s1")))),
                "core" => core.state.focus(Some("s1")),
                _ => {}
            }
            let holder = core.state.key_node().map(|(node, _)| node);
            assert_eq!(holder.as_deref(), back, "{focuses}");
            assert_eq!(keyboard(&core), window.then(|| id(&first)));
        }
    }

    /// `focus.node` tells the node that has the keys (`key_node`): an
    /// exclusive layer surface takes them from the node of a client, so the
    /// clients hear that no node has them, and hear the node again when the
    /// layer surface goes (rw-4).
    #[test]
    fn an_exclusive_layer_surface_is_told_as_the_end_of_the_node_focus() {
        let (mut core, mut wayland, mut wm, _first, _second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        wayland.roundtrip(&mut core);
        wm.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["focus.node", "node.key"]}),
        );
        let desk = apply(&json!([
            {"create": {"id": "desk", "kind": "rect", "parent": "root", "props": {"size": [1, 1]}}},
            {"focus_node": {"node": "desk"}},
        ]));
        wm.ok(&mut core, "scene.apply", desk);
        let told = |wm: &mut Client, core: &mut Core| -> Vec<Value> {
            (wm.events_now(core).into_iter())
                .map(|e| e["params"].clone())
                .filter(|e| e["event"] == "focus.node")
                .map(|e| e["node"].clone())
                .collect()
        };
        assert_eq!(told(&mut wm, &mut core), [json!("desk")]);
        let launcher = wayland.layer(&mut core, Layer::Overlay, KeyboardInteractivity::Exclusive);
        assert_eq!(
            told(&mut wm, &mut core),
            [Value::Null],
            "the launcher has the keys, no node"
        );
        wayland.destroy_layer(&mut core, &launcher);
        assert_eq!(told(&mut wm, &mut core), [json!("desk")]);
    }

    #[test]
    fn a_click_on_an_exclusive_launcher_keeps_the_node_focus() {
        let (mut core, mut wayland, mut wm, _first, _second) = two_windows();
        let output = core.add_output("HDMI-1", (800, 600));
        wayland.roundtrip(&mut core);
        let desk = apply(&json!([
            {"create": {"id": "desk", "kind": "rect", "parent": "root", "props": {"size": [1, 1]}}},
            {"focus_node": {"node": "desk"}},
        ]));
        wm.ok(&mut core, "scene.apply", desk);
        wayland.layer(&mut core, Layer::Overlay, KeyboardInteractivity::Exclusive);
        let launcher = smithay::desktop::layer_map_for_output(&output)
            .layers()
            .next()
            .map(|l| l.wl_surface().clone());
        core.state.set_layer_focus(launcher);
        assert!(core.state.scene.focused_node().is_some());
    }

    #[test]
    fn a_clicked_layer_surface_gives_the_keyboard_back_when_it_cannot_keep_it() {
        for case in ["role", "interactivity", "output"] {
            let (mut core, mut wayland, mut wm, first, _second) = two_windows();
            let output = core.add_output("HDMI-1", (800, 600));
            wayland.roundtrip(&mut core);
            wm.ok(&mut core, "scene.apply", focus(Some("s1")));
            let panel = click_layer(&mut core, &mut wayland, &output);
            assert_eq!(keyboard(&core), Some(panel.surface.id().protocol_id()));
            match case {
                "role" => wayland.destroy_layer_role(&mut core, &panel),
                "interactivity" => {
                    wayland.set_layer_keyboard(&mut core, &panel, KeyboardInteractivity::None);
                }
                _ => {
                    core.state.remove_output(&output);
                    core.dispatch();
                }
            }
            assert_eq!(keyboard(&core), Some(id(&first)), "{case}");
            assert_eq!(core.state.layer_focus, None, "{case}");
        }
    }

    #[test]
    fn an_unmapped_toplevel_goes_with_the_keyboard_until_it_maps_again() {
        let (mut core, mut wayland, mut wm, first, _second) = two_windows();
        let events = json!({"events": ["surface.created", "surface.destroyed"]});
        wm.ok(&mut core, "events.subscribe", events);
        wayland.attach(&mut core, &first, (100, 100));
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        assert_eq!(keyboard(&core), Some(id(&first)));
        wayland.unmap(&mut core, &first);
        assert_eq!(keyboard(&core), None);
        assert_eq!(core.state.focused_surface(), None);
        assert!(core.state.scene.node("s1").is_none());
        assert_eq!(wm.event_names(&mut core), ["surface.destroyed"]);
        let configures = wayland.configures(&first).count;
        wayland.commit(&mut core, &first);
        assert_eq!(wayland.configures(&first).count, configures + 1);
        assert_eq!(wm.event_names(&mut core), ["surface.created"]);
        wayland.attach(&mut core, &first, (100, 100));
        assert!(core.state.scene.node("s1").is_some());
    }

    #[test]
    fn an_unmapped_toplevel_maps_again_without_its_old_configure() {
        let (mut core, mut wayland, mut wm, first, _second) = two_windows();
        let configure = apply(&json!([
            {"configure": {"surface": "s1", "size": [400, 300], "states": ["activated"]}},
        ]));
        let id = wm.send("scene.apply", configure);
        wayland.roundtrip(&mut core);
        wayland.answer(&mut core, &first);
        core.dispatch();
        assert_eq!(wm.answer(&mut core, id), Some(Ok(json!({"warnings": []}))));
        wayland.attach(&mut core, &first, (400, 300));
        wayland.unmap(&mut core, &first);
        wayland.commit(&mut core, &first);
        let configures = wayland.configures(&first);
        assert_eq!(configures.size, (0, 0));
        assert_eq!(configures.states, []);
    }

    #[test]
    fn a_clicked_layer_surface_keeps_the_keyboard_when_the_focused_toplevel_goes() {
        for unmap in [false, true] {
            let (mut core, mut wayland, mut wm, first, _second) = two_windows();
            let output = core.add_output("HDMI-1", (800, 600));
            wayland.roundtrip(&mut core);
            wayland.attach(&mut core, &first, (100, 100));
            wm.ok(&mut core, "scene.apply", focus(Some("s1")));
            let panel = click_layer(&mut core, &mut wayland, &output);
            if unmap {
                wayland.unmap(&mut core, &first);
            } else {
                wayland.destroy(&mut core, &first);
            }
            let panel = Some(panel.surface.id().protocol_id());
            assert_eq!(keyboard(&core), panel, "unmap={unmap}");
            assert_eq!(core.state.focused_surface(), None, "unmap={unmap}");
        }
    }

    fn mint(core: &mut Core, ctl: &mut Client) -> String {
        let answer = ctl.ok(core, "activation.token", Value::Null);
        answer["token"].as_str().expect("a token").to_owned()
    }

    fn token(core: &mut Core) -> String {
        let mut ctl = core.named("tiling");
        mint(core, &mut ctl)
    }

    const ALT: u32 = 64;
    const Y: u32 = 29;
    const TYPED: u32 = 38;

    fn press(core: &mut Core, scancode: u32, key_state: KeyState, injected: bool) {
        let keycode = smithay::input::keyboard::Keycode::new(scancode);
        crate::input::key(
            &mut core.state,
            keycode,
            key_state,
            InputTime::now(),
            injected,
        );
    }

    fn tap(core: &mut Core, scancode: u32, injected: bool) {
        press(core, scancode, KeyState::Pressed, injected);
        press(core, scancode, KeyState::Released, injected);
    }

    fn chord_down(core: &mut Core, injected: bool) {
        press(core, ALT, KeyState::Pressed, injected);
        press(core, Y, KeyState::Pressed, injected);
    }

    fn chord_up(core: &mut Core, injected: bool) {
        press(core, Y, KeyState::Released, injected);
        press(core, ALT, KeyState::Released, injected);
    }

    fn chord(core: &mut Core, injected: bool) {
        chord_down(core, injected);
        chord_up(core, injected);
    }

    fn grab_key(core: &mut Core) -> Client {
        let mut ctl = core.named("tiling");
        ctl.ok(core, "input.grab", json!({"binding": "Alt+y"}));
        ctl
    }

    fn act_token(core: &mut Core) -> String {
        let mut ctl = grab_key(core);
        chord(core, false);
        mint(core, &mut ctl)
    }

    fn stamped_tokens(core: &Core) -> usize {
        let stamped = |d: &smithay::wayland::xdg_activation::XdgActivationTokenData| {
            d.user_data.get::<crate::protocols::ActStamp>().is_some()
        };
        core.state
            .activation_state
            .tokens()
            .filter(|(_, d)| stamped(d))
            .count()
    }

    fn field_core() -> (Core, Wayland, Client, Toplevel, LayerSurface) {
        let (mut core, mut wayland, mut wm, first, _second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        wayland.roundtrip(&mut core);
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let field = wayland.layer(&mut core, Layer::Top, KeyboardInteractivity::OnDemand);
        assert_eq!(keyboard(&core), Some(id(&first)), "no token, no keyboard");
        (core, wayland, wm, first, field)
    }

    fn field_has_no_keyboard(core: &Core, first: &Toplevel, case: &str) {
        assert_eq!(keyboard(core), Some(id(first)), "{case}");
        assert_eq!(core.state.layer_focus, None, "{case}");
    }

    fn click(core: &mut Core, at: (f64, f64)) {
        crate::input::move_pointer(&mut core.state, at.into(), InputTime::now());
        for button_state in [ButtonState::Pressed, ButtonState::Released] {
            crate::input::press_button(&mut core.state, 272, button_state, InputTime::now(), false);
        }
    }

    /// A program that makes surfaces in a loop ends, long before their end
    /// would hold the core for seconds.
    #[test]
    fn a_client_with_too_many_surfaces_ends() {
        let mut core = Core::new();
        let mut honest = Wayland::connect(&mut core);
        honest.surfaces(3000);
        honest.roundtrip(&mut core);
        let mut leak = Wayland::connect(&mut core);
        let mut made = 0;
        while made < 20_000 && !leak.closed(&mut core) {
            leak.surfaces(1000);
            made += 1000;
        }
        assert!(made < 12_000, "{made} surfaces");
        for _ in 0..4 {
            honest.roundtrip(&mut core);
            honest.surfaces_that_go(3000);
        }
        honest.roundtrip(&mut core);
    }

    /// The keys go to the window while nobody hears those of the node: its
    /// client never subscribed, or its connection that did is gone.
    #[test]
    fn a_node_that_nobody_hears_has_no_keyboard() {
        let mut core = Core::new();
        let mut speaks = core.named("a");
        speaks.ok(&mut core, "scene.apply", crate::testing::rect("box"));
        let focus = json!({"commands": [{"focus_node": {"node": "box"}}]});
        speaks.ok(&mut core, "scene.apply", focus);
        assert_eq!(core.state.key_node(), None);
        let mut hears = core.named("a");
        let keys = json!({"events": ["node.key"]});
        hears.ok(&mut core, "events.subscribe", keys);
        assert!(core.state.key_node().is_some());
        drop(hears);
        core.dispatch();
        assert_eq!(core.state.key_node(), None);
    }

    /// One program that never waits must not cost everyone the session.
    #[test]
    fn a_client_that_sends_without_a_pause_ends_alone() {
        use std::io::Write as _;
        let mut core = Core::new();
        let (ours, theirs) = std::os::unix::net::UnixStream::pair().unwrap();
        core.state
            .display_handle
            .insert_client(
                theirs,
                std::sync::Arc::new(crate::client::ClientState::default()),
            )
            .unwrap();
        let mut raw = ours.try_clone().unwrap();
        let mut wayland = Wayland::from_socket(&mut core, ours);
        let window = wayland.toplevel(&mut core, "flood");
        let commit = [window.surface.id().protocol_id(), 8 << 16 | 6];
        let commits = commit.map(u32::to_ne_bytes).concat().repeat(512);
        raw.set_nonblocking(false).unwrap();
        let start = std::time::Instant::now();
        let flood = std::thread::spawn(move || {
            while start.elapsed().as_secs() < 8 {
                raw.write_all(&commits)?;
            }
            std::io::Result::Ok(())
        });
        while !flood.is_finished() {
            core.dispatch();
        }
        assert!(start.elapsed().as_secs() < 6, "{:?}", start.elapsed());
        assert!(flood.join().unwrap().is_err(), "the core hung up");
        Wayland::connect(&mut core).roundtrip(&mut core);
    }

    /// A program whose title runs on fills no output: each plugin hears of
    /// the newest title once a turn.
    #[test]
    fn many_titles_in_one_turn_are_one_event() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        wm.ok(&mut core, "events.subscribe", json!({"events": []}));
        let mut wayland = Wayland::connect(&mut core);
        let window = wayland.toplevel(&mut core, "titles");
        wm.events_now(&mut core);
        for n in 0..40 {
            window.set_title(&format!("{n}{}", "\u{1}".repeat(3990)));
        }
        wayland.roundtrip(&mut core);
        let events = wm.events_now(&mut core);
        let titles: Vec<&str> = (events.iter())
            .filter(|e| e["params"]["event"] == "surface.changed")
            .filter_map(|e| e["params"]["title"].as_str())
            .collect();
        assert!(titles.len() < 4, "{} events", titles.len());
        assert!(titles.last().is_some_and(|t| t.starts_with("39")));
    }

    /// The same for a window that changes its size, and one that goes in the
    /// turn of its change is told as gone only.
    #[test]
    fn many_sizes_in_one_turn_are_one_event() {
        let mut core = Core::new();
        let mut wm = core.named("wm");
        wm.ok(&mut core, "events.subscribe", json!({"events": []}));
        let mut wayland = Wayland::connect(&mut core);
        let window = wayland.toplevel(&mut core, "sizes");
        wayland.attach(&mut core, &window, (300, 300));
        let told = |wm: &mut Client, core: &mut Core| -> Vec<String> {
            (wm.events_now(core).into_iter())
                .filter_map(|e| e["params"]["event"].as_str().map(str::to_owned))
                .filter(|e| e.starts_with("surface."))
                .collect()
        };
        told(&mut wm, &mut core);
        for n in 0..200 {
            window.set_geometry((0, 0, 100 + n % 2, 100));
            window.surface.commit();
        }
        wayland.roundtrip(&mut core);
        assert_eq!(told(&mut wm, &mut core), ["surface.changed"]);
        window.set_title("last words");
        window.surface.attach(None, 0, 0);
        window.surface.commit();
        wayland.roundtrip(&mut core);
        assert_eq!(told(&mut wm, &mut core), ["surface.destroyed"]);
    }

    #[test]
    fn a_core_without_descriptors_serves_a_new_program_later() {
        if !alone("state::tests::a_core_without_descriptors_serves_a_new_program_later") {
            return;
        }
        let dir = TempDir::new("main-accept");
        let mut core = Core::new();
        core.state.listen_in(dir.path()).unwrap();
        let path = dir.path().join(&core.state.socket_name);
        out_of_descriptors(&mut core, &path);
    }

    #[test]
    fn an_on_demand_layer_with_a_token_of_a_real_press_gets_the_keyboard() {
        let (mut core, mut wayland, _wm, _first, field) = field_core();
        let token = act_token(&mut core);
        wayland.activate_layer(&mut core, &field, &token);
        assert_eq!(keyboard(&core), Some(field.surface.id().protocol_id()));
        assert!(core.state.layer_focus.is_some());
    }

    #[test]
    fn a_layer_without_a_token_gets_no_keyboard_on_map() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        wayland.activate_layer(&mut core, &field, "no-such-token");
        field_has_no_keyboard(&core, &first, "an unknown token");
    }

    #[test]
    fn a_named_client_gets_no_keyboard() {
        let dir = crate::testing::scratch_dir("chora-field");
        let mut core = Core::new();
        core.state.ipc.path = Some(dir.join("wayland-1.sock"));
        core.add_output("HDMI-1", (800, 600));
        let mut admin = core.admin();
        let created = admin.ok(&mut core, "clients.create", json!({"name": "agent"}));
        let path = std::path::PathBuf::from(created["wayland"].as_str().unwrap());
        let mut wayland = Wayland::connect_to(&mut core, &path);
        let field = wayland.layer(&mut core, Layer::Top, KeyboardInteractivity::OnDemand);
        let token = act_token(&mut core);
        assert_eq!(stamped_tokens(&core), 1, "the name rule must refuse");
        wayland.activate_layer(&mut core, &field, &token);
        assert_eq!(keyboard(&core), None);
        assert_eq!(core.state.layer_focus, None);
    }

    #[test]
    fn a_click_on_a_window_takes_the_keyboard_back() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        let token = act_token(&mut core);
        wayland.activate_layer(&mut core, &field, &token);
        assert_eq!(keyboard(&core), Some(field.surface.id().protocol_id()));
        click(&mut core, (400.0, 300.0));
        assert_eq!(keyboard(&core), Some(id(&first)));
    }

    #[test]
    fn a_token_minted_without_a_press_gives_no_keyboard() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        let token = token(&mut core);
        wayland.activate_layer(&mut core, &field, &token);
        field_has_no_keyboard(&core, &first, "no press at all");
    }

    #[test]
    fn a_token_minted_after_an_injected_press_gives_no_keyboard() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        let mut ctl = grab_key(&mut core);
        chord(&mut core, true);
        let token = mint(&mut core, &mut ctl);
        wayland.activate_layer(&mut core, &field, &token);
        field_has_no_keyboard(&core, &first, "an injected press");
    }

    #[test]
    fn the_test_mode_makes_an_injected_key_press_an_act() {
        let (mut core, mut wayland, _wm, _first, field) = field_core();
        core.state.injected_press_is_real = true;
        let mut ctl = grab_key(&mut core);
        chord(&mut core, true);
        let token = mint(&mut core, &mut ctl);
        wayland.activate_layer(&mut core, &field, &token);
        assert_eq!(keyboard(&core), Some(field.surface.id().protocol_id()));
    }

    #[test]
    fn an_injected_press_ends_the_act_of_the_person() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        let mut ctl = grab_key(&mut core);
        chord(&mut core, false);
        chord(&mut core, true);
        let token = mint(&mut core, &mut ctl);
        wayland.activate_layer(&mut core, &field, &token);
        field_has_no_keyboard(&core, &first, "real press, then injected press");
    }

    #[test]
    fn a_key_typed_into_a_window_is_no_act() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        tap(&mut core, TYPED, false);
        let token = token(&mut core);
        wayland.activate_layer(&mut core, &field, &token);
        field_has_no_keyboard(&core, &first, "a key typed into a window");
        assert!(core.state.last_act.is_none());
    }

    /// A launcher that started the program with the list, here the test
    /// itself, and the client of that list, which has the keyboard.
    fn launcher(core: &mut Core, interactivity: KeyboardInteractivity) -> (Client, Wayland) {
        let asker = core.named("launcher");
        let conn = core.state.ipc.conns_of("launcher")[0];
        let starter = std::os::unix::process::parent_id();
        let starter = i32::try_from(starter).expect("a pid");
        core.state.ipc.set_process(conn, starter);
        let mut list = Wayland::connect(core);
        list.layer(core, Layer::Overlay, interactivity);
        (asker, list)
    }

    /// Kim, 12-25: "Chat with a helper" of Programs opened the chat, and
    /// what they typed walked through the room.
    #[test]
    fn a_choice_in_a_launcher_gives_the_field_the_keyboard() {
        let (mut core, mut wayland, _wm, _first, field) = field_core();
        let (mut asker, list) = launcher(&mut core, KeyboardInteractivity::Exclusive);
        tap(&mut core, TYPED, false);
        drop(list);
        let token = mint(&mut core, &mut asker);
        assert_eq!(stamped_tokens(&core), 1, "the choice is an act");
        wayland.activate_layer(&mut core, &field, &token);
        assert!(core.state.layer_focus.is_some(), "the field has the keys");
    }

    #[test]
    fn an_injected_choice_in_a_launcher_is_no_act() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        let (mut asker, list) = launcher(&mut core, KeyboardInteractivity::Exclusive);
        tap(&mut core, TYPED, true);
        drop(list);
        let token = mint(&mut core, &mut asker);
        assert_eq!(stamped_tokens(&core), 0);
        wayland.activate_layer(&mut core, &field, &token);
        field_has_no_keyboard(&core, &first, "an injected choice");
    }

    #[test]
    fn a_key_typed_into_a_window_is_no_act_of_who_started_it() {
        let (mut core, _wayland, _wm, _first, _field) = field_core();
        let (mut asker, _list) = launcher(&mut core, KeyboardInteractivity::None);
        tap(&mut core, TYPED, false);
        mint(&mut core, &mut asker);
        assert_eq!(stamped_tokens(&core), 0, "a window is no launcher");
    }

    #[test]
    fn a_press_on_a_node_is_an_act_of_its_owner() {
        let (mut core, mut wayland, mut wm, _first, field) = field_core();
        wm.ok(&mut core, "scene.apply", crate::testing::rect("chat"));
        click(&mut core, (5.0, 5.0));
        let token = mint(&mut core, &mut wm);
        wayland.activate_layer(&mut core, &field, &token);
        assert_eq!(keyboard(&core), Some(field.surface.id().protocol_id()));
    }

    #[test]
    fn a_press_on_a_node_of_another_client_stamps_no_token() {
        let (mut core, mut wayland, mut wm, first, field) = field_core();
        wm.ok(&mut core, "scene.apply", crate::testing::rect("chat"));
        click(&mut core, (5.0, 5.0));
        let token = token(&mut core);
        assert_eq!(stamped_tokens(&core), 0, "tiling owns no node there");
        wayland.activate_layer(&mut core, &field, &token);
        field_has_no_keyboard(&core, &first, "a press on a node of wm");
    }

    #[test]
    fn a_key_grab_stamps_no_token_of_another_client() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        let _ctl = grab_key(&mut core);
        chord(&mut core, false);
        let mut other = core.named("xp");
        let token = mint(&mut core, &mut other);
        assert_eq!(stamped_tokens(&core), 0, "the grab is of tiling");
        wayland.activate_layer(&mut core, &field, &token);
        field_has_no_keyboard(&core, &first, "a mint of another client");
    }

    #[test]
    fn a_confined_method_call_gives_no_stamped_token() {
        let (mut core, _wayland, mut wm, _first, _field) = field_core();
        wm.ok(&mut core, "scene.apply", crate::testing::rect("scene"));
        wm.ok(
            &mut core,
            "methods.export",
            json!({"names": ["scene.show"]}),
        );
        let grant = json!({"client": "voice-mcp", "capabilities": ["methods.call"]});
        core.admin().ok(&mut core, "grants.set", grant);
        let mut confined = core.connect();
        let hello = json!({"name": "voice-mcp", "confined": true});
        confined.ok(&mut core, "hello", hello);
        click(&mut core, (5.0, 5.0));
        let call = json!({"client": "wm", "method": "scene.show", "params": {}});
        confined.send("methods.call", call);
        wm.events_now(&mut core);
        mint(&mut core, &mut wm);
        assert_eq!(stamped_tokens(&core), 0, "minted for a confined caller");
    }

    #[test]
    fn a_key_grab_stamps_no_token_of_another_connection_of_its_name() {
        let (mut core, _wayland, _wm, _first, _field) = field_core();
        let _ctl = grab_key(&mut core);
        chord(&mut core, false);
        let mut namesake = core.named("tiling");
        mint(&mut core, &mut namesake);
        assert_eq!(
            stamped_tokens(&core),
            0,
            "the grab is of the first connection"
        );
    }

    #[test]
    fn one_act_stamps_one_token() {
        let (mut core, _wayland, _wm, _first, _field) = field_core();
        let mut ctl = grab_key(&mut core);
        chord(&mut core, false);
        mint(&mut core, &mut ctl);
        mint(&mut core, &mut ctl);
        assert_eq!(stamped_tokens(&core), 1);
    }

    #[test]
    fn a_press_after_the_token_keeps_the_keyboard_with_the_window() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        let token = act_token(&mut core);
        tap(&mut core, TYPED, false);
        wayland.activate_layer(&mut core, &field, &token);
        field_has_no_keyboard(&core, &first, "the person kept typing");
    }

    /// `surface.created` says whether the person asked for the window, so
    /// that a look gives it the keyboard over what they type in.
    #[test]
    fn a_new_window_says_whether_the_person_asked_for_it() {
        let asked = |after: &dyn Fn(&mut Core) -> String| {
            let (mut core, mut wayland, mut wm, _first, _second) = two_windows();
            wm.ok(
                &mut core,
                "events.subscribe",
                json!({"events": ["surface.created"]}),
            );
            let token = after(&mut core);
            wayland.activated_toplevel(&mut core, "new", &token, true);
            let events = wm.events_now(&mut core);
            let created = events
                .iter()
                .find(|e| e["params"]["event"] == "surface.created");
            created.expect("a window")["params"]["asked"] == true
        };
        assert!(asked(&act_token), "their key started it");
        assert!(!asked(&token), "a start without a press");
        let typed = |core: &mut Core| {
            let token = act_token(core);
            tap(core, TYPED, false);
            token
        };
        assert!(!asked(&typed), "they went on typing");
    }

    #[test]
    fn a_release_after_the_token_does_not_cancel_it() {
        let (mut core, mut wayland, _wm, _first, field) = field_core();
        let mut ctl = grab_key(&mut core);
        chord_down(&mut core, false);
        let token = mint(&mut core, &mut ctl);
        chord_up(&mut core, false);
        wayland.activate_layer(&mut core, &field, &token);
        assert_eq!(keyboard(&core), Some(field.surface.id().protocol_id()));
    }

    #[test]
    fn a_token_minted_late_after_the_press_gives_no_keyboard() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        let mut ctl = grab_key(&mut core);
        chord(&mut core, false);
        core.advance(std::time::Duration::from_secs(3));
        let token = mint(&mut core, &mut ctl);
        wayland.activate_layer(&mut core, &field, &token);
        field_has_no_keyboard(&core, &first, "an old press");
    }

    #[test]
    fn a_token_used_after_ten_seconds_gives_no_keyboard() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        let token = act_token(&mut core);
        core.advance(std::time::Duration::from_secs(11));
        wayland.activate_layer(&mut core, &field, &token);
        field_has_no_keyboard(&core, &first, "an old token");
    }

    #[test]
    fn one_act_gives_the_keyboard_to_one_layer() {
        let (mut core, mut wayland, _wm, first, field) = field_core();
        let second = wayland.layer(&mut core, Layer::Top, KeyboardInteractivity::OnDemand);
        let mut ctl = grab_key(&mut core);
        chord(&mut core, false);
        let used = mint(&mut core, &mut ctl);
        let unused = mint(&mut core, &mut ctl);
        wayland.activate_layer(&mut core, &second, &used);
        assert_eq!(keyboard(&core), Some(second.surface.id().protocol_id()));
        wayland.activate_layer(&mut core, &field, &unused);
        assert_eq!(keyboard(&core), Some(second.surface.id().protocol_id()));
        assert_ne!(keyboard(&core), Some(id(&first)));
    }

    #[test]
    fn a_confined_mint_carries_no_act() {
        let dir = crate::testing::scratch_dir("chora-mint");
        let (mut core, mut wayland, _wm, first, field) = field_core();
        core.state.ipc.path = Some(dir.join("wayland-1.sock"));
        let mut admin = core.admin();
        let caps = json!({"name": "agent", "capabilities": ["activation.token"]});
        let created = admin.ok(&mut core, "clients.create", caps);
        let mut agent = core.connect_to(std::path::Path::new(created["path"].as_str().unwrap()));
        agent.ok(&mut core, "hello", json!({"name": "agent"}));
        let _ctl = grab_key(&mut core);
        chord(&mut core, false);
        let token = mint(&mut core, &mut agent);
        let stamped = stamped_tokens(&core);
        wayland.activate_layer(&mut core, &field, &token);
        field_has_no_keyboard(&core, &first, "a confined mint");
        drop(core);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(stamped, 0, "a confined mint carried the act");
    }

    #[test]
    fn a_locked_session_gives_the_layer_no_keyboard() {
        let (mut core, mut wayland, _wm, _first, field) = field_core();
        let token = act_token(&mut core);
        let _lock = wayland.lock(&mut core);
        wayland.activate_layer(&mut core, &field, &token);
        assert_eq!(core.state.layer_focus, None);
        assert_ne!(keyboard(&core), Some(field.surface.id().protocol_id()));
    }

    #[test]
    fn a_press_while_locked_is_no_act() {
        let (mut core, mut wayland, _wm, _first, _field) = field_core();
        let _lock = wayland.lock(&mut core);
        let serial = smithay::utils::SERIAL_COUNTER.next_serial();
        core.state.track_press(serial, false);
        core.state.note_act(vec![1]);
        assert!(core.state.last_act.is_none());
    }

    #[test]
    fn an_activation_of_an_exclusive_layer_waits_for_no_surface() {
        let (mut core, mut wayland, _wm, _first, _field) = field_core();
        let panel = wayland.layer(&mut core, Layer::Top, KeyboardInteractivity::Exclusive);
        let token = act_token(&mut core);
        wayland.activate_layer(&mut core, &panel, &token);
        assert_eq!(core.state.pending_activations.len(), 0);
    }

    #[test]
    fn the_emergency_reset_focuses_the_first_surface() {
        let (mut core, _wayland, mut wm, first, _second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        wm.ok(&mut core, "scene.apply", focus(Some("s2")));
        core.state.reset();
        core.dispatch();
        assert_eq!(core.state.focused_surface(), Some("s1"));
        assert_eq!(keyboard(&core), Some(id(&first)));
    }

    /// A launcher that hangs holds the keyboard and answers nothing: it
    /// never closes itself. The emergency reset takes the keyboard from it,
    /// and from a panel that a click gave it to or the menu of a bar.
    #[test]
    fn the_emergency_reset_takes_the_keyboard_from_a_hung_layer() {
        for holder in ["launcher", "clicked", "menu"] {
            let (mut core, mut wayland, mut wm, first, _second) = two_windows();
            core.add_output("HDMI-1", (800, 600));
            wm.ok(&mut core, "scene.apply", focus(Some("s1")));
            let serial = menu_key(&mut core, &mut wayland);
            match holder {
                "launcher" => drop(wayland.launcher(&mut core)),
                "clicked" => {
                    let panel =
                        wayland.layer(&mut core, Layer::Top, KeyboardInteractivity::OnDemand);
                    let layers = core.state.layer_shell_state.layer_surfaces();
                    let surface = layers.last().map(|l| l.wl_surface().clone());
                    core.state.set_layer_focus(surface);
                    assert_eq!(keyboard(&core), Some(panel.surface.id().protocol_id()));
                }
                _ => {
                    let bar = wayland.layer(&mut core, Layer::Top, KeyboardInteractivity::None);
                    wayland.layer_popup(&mut core, &bar, Some(serial));
                }
            }
            assert_ne!(keyboard(&core), Some(id(&first)), "{holder}");
            core.state.reset();
            assert_eq!(keyboard(&core), Some(id(&first)), "{holder}");
        }
    }

    /// The reset never opens the session of a person who is away.
    #[test]
    fn the_emergency_reset_leaves_the_keyboard_to_the_lock_screen() {
        let (mut core, _wayland, _wm, _first, _second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        let mut locker = Wayland::connect(&mut core);
        let lock = locker.lock(&mut core);
        locker.lock_surface(&mut core, &lock);
        let screen = core.state.lock_focus();
        core.state.reset();
        assert!(screen.is_some() && core.state.lock.is_some());
        assert_eq!(core.state.keyboard().current_focus(), screen);
    }

    #[test]
    fn a_configure_waits_for_the_commit_that_answers_it() {
        let (mut core, mut wayland, mut wm, first, _second) = two_windows();
        let configure = apply(&json!([
            {"configure": {"surface": "s1", "size": [400, 300], "states": ["activated"]}},
        ]));
        let id = wm.send("scene.apply", configure);
        wayland.roundtrip(&mut core);
        assert_eq!(wm.answer(&mut core, id), None, "the client did not commit");
        let configures = wayland.configures(&first);
        assert_eq!(configures.size, (400, 300));
        assert_eq!(configures.states, [Xdg::Activated]);
        wayland.answer(&mut core, &first);
        core.dispatch();
        assert_eq!(wm.answer(&mut core, id), Some(Ok(json!({"warnings": []}))));
    }

    #[test]
    fn a_client_that_misses_the_deadline_delays_one_transaction_only() {
        let (mut core, mut wayland, mut wm, first, _second) = two_windows();
        let size = |w: i32| apply(&json!([{"configure": {"surface": "s1", "size": [w, 300]}}]));
        let id = wm.send("scene.apply", size(400));
        assert_eq!(wm.answer(&mut core, id), None);
        core.advance(crate::transaction::DEADLINE);
        assert_eq!(wm.answer(&mut core, id), Some(Ok(json!({"warnings": []}))));
        let id = wm.send("scene.apply", size(500));
        assert_eq!(
            wm.answer(&mut core, id),
            Some(Ok(json!({"warnings": []}))),
            "a late surface"
        );
        wayland.roundtrip(&mut core);
        assert_eq!(wayland.configures(&first).size, (500, 300));
        wayland.answer(&mut core, &first);
        let id = wm.send("scene.apply", size(600));
        assert_eq!(wm.answer(&mut core, id), None, "the surface caught up");
    }

    /// A program with many windows that hangs delays the keyboard of all
    /// others once, not once for each window, until it commits again.
    #[test]
    fn a_hung_client_delays_one_transaction_for_all_its_windows() {
        let (mut core, mut hung, mut wm, first, _second) = two_windows();
        let third = hung.toplevel(&mut core, "third");
        hung.attach(&mut core, &third, (100, 100));
        let mut other = Wayland::connect(&mut core);
        let window = other.toplevel(&mut core, "other");
        other.attach(&mut core, &window, (100, 100));
        let size =
            |id: &str, w: i32| apply(&json!([{"configure": {"surface": id, "size": [w, 300]}}]));
        let attach = apply(&json!([
            {"attach": {"surface": "s3", "parent": "root"}},
            {"attach": {"surface": "s4", "parent": "root"}},
        ]));
        wm.ok(&mut core, "scene.apply", attach);
        let done = Some(Ok(json!({"warnings": []})));
        let id = wm.send("scene.apply", size("s1", 400));
        assert_eq!(wm.answer(&mut core, id), None);
        core.advance(crate::transaction::DEADLINE);
        assert_eq!(wm.answer(&mut core, id), done);
        for (window, waits) in [("s2", false), ("s3", false), ("s4", true)] {
            let id = wm.send("scene.apply", size(window, 400));
            let answer = wm.answer(&mut core, id);
            assert_eq!(answer, if waits { None } else { done.clone() }, "{window}");
            core.advance(crate::transaction::DEADLINE);
            core.dispatch();
        }
        hung.roundtrip(&mut core);
        hung.answer(&mut core, &first);
        hung.answer(&mut core, &third);
        let id = wm.send("scene.apply", size("s3", 500));
        assert_eq!(wm.answer(&mut core, id), None, "the client commits again");
    }

    #[test]
    fn a_popup_grabs_with_the_serial_of_a_key_release() {
        let (mut core, mut wayland, mut wm, first, _second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let f10 = smithay::input::keyboard::Keycode::new(76);
        for key_state in [KeyState::Pressed, KeyState::Released] {
            crate::input::key(&mut core.state, f10, key_state, InputTime::now(), false);
        }
        wayland.roundtrip(&mut core);
        let [press, release] = wayland.key_serials()[..] else {
            panic!("a press and a release: {:?}", wayland.key_serials());
        };
        let menu = wayland.popup(&mut core, &first, release);
        assert!(!wayland.popup_done(&menu), "the release opens the grab");
        let stale = wayland.popup(&mut core, &first, press.wrapping_sub(1));
        assert!(wayland.popup_done(&stale), "only an event of the client");
    }

    /// A launcher that got no keymap, as while the runtime directory is
    /// full, hears no key: the window keeps the keyboard, and the look its
    /// keys. With a keyboard the launcher takes it.
    #[test]
    fn a_launcher_without_a_keyboard_leaves_it_to_the_window() {
        let (mut core, _wayland, mut wm, first, _second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let mut fuzzel = Wayland::connect(&mut core);
        fuzzel.have_keyboard(&mut core, false);
        let launcher = fuzzel.launcher(&mut core);
        assert_eq!(keyboard(&core), Some(id(&first)));
        fuzzel.have_keyboard(&mut core, true);
        assert_eq!(keyboard(&core), Some(launcher.surface.id().protocol_id()));
    }

    /// A press and a release of F10: the serial of the release.
    fn menu_key(core: &mut Core, wayland: &mut Wayland) -> u32 {
        let f10 = smithay::input::keyboard::Keycode::new(76);
        for key_state in [KeyState::Pressed, KeyState::Released] {
            crate::input::key(&mut core.state, f10, key_state, InputTime::now(), false);
        }
        wayland.roundtrip(core);
        *wayland.key_serials().last().expect("a key in the window")
    }

    /// The person goes on to another window, or to an empty tag, by key
    /// while a menu is open: the menu closes and the letters go where the
    /// focus shows, not to an entry of a menu that is out of sight.
    #[test]
    fn a_change_of_the_focus_closes_the_menu_of_another_window() {
        for next in [Some("s2"), None] {
            let (mut core, mut wayland, mut wm, first, second) = two_windows();
            core.add_output("HDMI-1", (800, 600));
            wm.ok(&mut core, "scene.apply", focus(Some("s1")));
            let serial = menu_key(&mut core, &mut wayland);
            let menu = wayland.popup(&mut core, &first, serial);
            wm.ok(&mut core, "scene.apply", focus(Some("s1")));
            wayland.roundtrip(&mut core);
            assert!(!wayland.popup_done(&menu), "the focus stays on its window");
            wm.ok(&mut core, "scene.apply", focus(next));
            wayland.roundtrip(&mut core);
            assert!(wayland.popup_done(&menu), "{next:?} closes the menu");
            assert_eq!(keyboard(&core), next.map(|_| id(&second)), "{next:?}");
        }
    }

    /// A menu that lost its grab of the keyboard, as an input method that
    /// goes ends it, is still open and closes with the focus.
    #[test]
    fn a_menu_without_its_keyboard_grab_closes_with_the_focus_too() {
        let (mut core, mut wayland, mut wm, first, _second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let serial = menu_key(&mut core, &mut wayland);
        let menu = wayland.popup(&mut core, &first, serial);
        core.state.keyboard().unset_grab(&mut core.state);
        wm.ok(&mut core, "scene.apply", focus(Some("s2")));
        wayland.roundtrip(&mut core);
        assert!(wayland.popup_done(&menu));
    }

    /// The pointer slips from a menu over another window. The menu holds
    /// it, so no look that focuses the window under the pointer hears of
    /// it, and the menu stays; the next move after the menu tells it.
    #[test]
    fn a_pointer_that_slips_off_a_menu_enters_no_node() {
        let (mut core, mut wayland, mut wm, first, _second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let create = json!([{"create": {"id": "beside", "kind": "rect", "parent": "root",
            "props": {"size": [100, 100], "color": [1, 1, 1, 1]}}}]);
        wm.ok(&mut core, "scene.apply", apply(&create));
        wm.ok(
            &mut core,
            "events.subscribe",
            json!({"events": ["pointer.entered"]}),
        );
        let mut entered = |core: &mut Core, x: f64| {
            crate::input::move_pointer(&mut core.state, (x, 50.0).into(), InputTime::now());
            wm.events_now(core).len()
        };
        entered(&mut core, 500.0);
        let serial = menu_key(&mut core, &mut wayland);
        let _menu = wayland.popup(&mut core, &first, serial);
        assert_eq!(entered(&mut core, 50.0), 0, "the menu is open");
        core.state.focus(None);
        assert_eq!(entered(&mut core, 51.0), 1, "the menu is closed");
    }

    /// A click opens the menu of a window without the focus, and the look
    /// focuses that window a moment later: the menu stays.
    #[test]
    fn a_focus_that_follows_the_menu_to_its_window_leaves_it_open() {
        let (mut core, mut wayland, mut wm, first, _second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let serial = menu_key(&mut core, &mut wayland);
        wm.ok(&mut core, "scene.apply", focus(Some("s2")));
        let menu = wayland.popup(&mut core, &first, serial);
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        wayland.roundtrip(&mut core);
        assert!(!wayland.popup_done(&menu), "the menu of the clicked window");
    }

    /// A bar belongs to no tag: its menu stays when the look focuses no
    /// window, and closes when another window gets the focus.
    #[test]
    fn the_menu_of_a_bar_closes_only_for_the_focus_of_a_window() {
        let (mut core, mut wayland, mut wm, _first, _second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let bar = wayland.layer(&mut core, Layer::Top, KeyboardInteractivity::None);
        let serial = menu_key(&mut core, &mut wayland);
        let menu = wayland.layer_popup(&mut core, &bar, Some(serial));
        for (next, closes) in [(None, false), (Some("s2"), true)] {
            wm.ok(&mut core, "scene.apply", focus(next));
            wayland.roundtrip(&mut core);
            assert_eq!(wayland.popup_done(&menu), closes, "{next:?}");
        }
    }

    #[test]
    fn escape_closes_the_tooltip_of_a_bar_and_reaches_no_window_ti_76() {
        let (mut core, mut wayland, mut wm, _first, _second) = two_windows();
        core.add_output("HDMI-1", (800, 600));
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        let bar = wayland.layer(&mut core, Layer::Top, KeyboardInteractivity::None);
        let tooltip = wayland.layer_popup(&mut core, &bar, None);
        let press = |core: &mut Core, evdev: u32| {
            for key_state in [KeyState::Pressed, KeyState::Released] {
                let key = smithay::input::keyboard::Keycode::new(evdev);
                crate::input::key(&mut core.state, key, key_state, InputTime::now(), false);
            }
        };
        press(&mut core, 38);
        wayland.roundtrip(&mut core);
        assert!(!wayland.popup_done(&tooltip), "a letter leaves the tooltip");
        assert_eq!(
            wayland.key_serials().len(),
            2,
            "the letter reaches the window"
        );
        press(&mut core, 9);
        wayland.roundtrip(&mut core);
        assert!(wayland.popup_done(&tooltip), "Escape closes the tooltip");
        assert_eq!(
            wayland.key_serials().len(),
            2,
            "no Escape reaches the window"
        );
    }

    #[test]
    fn the_focus_moves_while_an_input_method_grabs_the_keyboard() {
        let (mut core, _wayland, mut wm, first, second) = two_windows();
        wm.ok(&mut core, "scene.apply", focus(Some("s1")));
        assert_eq!(keyboard(&core), Some(id(&first)));
        let keyboard_handle = core.state.seat.get_keyboard().unwrap();
        keyboard_handle.set_grab(
            &mut core.state,
            smithay::wayland::input_method::InputMethodKeyboardGrab::default(),
            smithay::utils::SERIAL_COUNTER.next_serial(),
        );
        wm.ok(&mut core, "scene.apply", focus(Some("s2")));
        assert_eq!(keyboard(&core), Some(id(&second)));
        assert!(keyboard_handle.is_grabbed());
    }

    #[test]
    fn the_last_step_of_an_animation_moves_the_pointer_to_what_lies_below() {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut look = core.named("look");
        let page = |id: &str| {
            json!({"create": {"id": id, "parent": "root", "kind": "rect",
                "props": {"size": [100, 100], "color": [1, 1, 1, 1]}}})
        };
        let pages = apply(&json!([page("below"), page("page")]));
        look.ok(&mut core, "scene.apply", pages);
        crate::input::move_pointer(&mut core.state, (50.0, 50.0).into(), InputTime::now());
        let turn = apply(&json!([{"animate": {"id": "page", "duration": 10_000.0,
            "props": {"transform": {"translate": [400, 0]}}}}]));
        look.ok(&mut core, "scene.apply", turn);
        look.ok(&mut core, "events.subscribe", json!({"events": []}));
        look.events_now(&mut core);
        let now = std::time::Instant::now();
        core.state.pointer_refreshed = now + super::POINTER_REFRESH;
        core.state.animated_at = now
            .checked_sub(std::time::Duration::from_secs(20))
            .expect("a machine that runs for 20 seconds");
        core.state.advance_animations();
        assert!(!core.state.scene.animating(), "that was the last step");
        let nodes: Vec<Value> = look
            .events_now(&mut core)
            .into_iter()
            .filter(|e| e["params"]["event"] == "pointer.entered")
            .map(|e| e["params"]["node"].clone())
            .collect();
        assert_eq!(nodes, [json!("below")]);
    }
}
