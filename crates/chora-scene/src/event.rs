//! Events that the core sends to subscribed clients.

use crate::{Decoration, Transform};

use serde::{Deserialize, Serialize};

/// One event. The JSON form carries the name in the field `event`, for
/// example `{"event": "surface.created", "surface": "s1", ...}`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "event")]
pub enum Event {
    /// A toplevel committed its first buffer state and waits for a plugin.
    #[serde(rename = "surface.created")]
    SurfaceCreated {
        /// The surface node.
        surface: String,
        /// The application id.
        app_id: Option<String>,
        /// The window title.
        title: Option<String>,
        /// Who draws the frame of the window.
        #[serde(default)]
        decoration: Option<Decoration>,
        /// The only client that can attach it, if the core reserved it
        /// (D55).
        #[serde(default, skip_serializing_if = "Option::is_none")]
        to: Option<String>,
        /// The process that made the surface, as the socket reports it; a
        /// pid namespace can hide it and a pid can be reused, so it is a
        /// hint, not a check.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pid: Option<u32>,
        /// The activation token that mapped the surface, when one did.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        token: Option<String>,
        /// Whether the person asked for the window: `token` carries their
        /// last press, and they pressed nothing since.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        asked: bool,
        /// How long ago the person last pressed a key or a button, in
        /// milliseconds; none when they never did and behind the lock.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        pressed_ms: Option<u64>,
        /// The surface of the xdg parent, for a dialog or a window that
        /// the app of another window opened as its child.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parent: Option<String>,
        /// Whether its smallest and its largest size are one, so that it
        /// cannot change its size.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        fixed: bool,
    },
    /// The title, the application id, the size, the decoration, the parent
    /// or the bounds of the size of a surface changed.
    #[serde(rename = "surface.changed")]
    SurfaceChanged {
        /// The surface node.
        surface: String,
        /// The application id.
        app_id: Option<String>,
        /// The window title.
        title: Option<String>,
        /// The size of the window geometry, in logical pixels.
        #[serde(default)]
        size: Option<[i32; 2]>,
        /// Who draws the frame of the window.
        #[serde(default)]
        decoration: Option<Decoration>,
        /// The surface of the xdg parent now: a program, as the desktop
        /// portal, may name or change it after `surface.created`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        parent: Option<String>,
        /// Whether its smallest and its largest size are one, so that it
        /// cannot change its size.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        fixed: bool,
    },
    /// The client destroyed or unmapped a surface.
    #[serde(rename = "surface.destroyed")]
    SurfaceDestroyed {
        /// The surface node.
        surface: String,
    },
    /// A surface lost its parent and its owner.
    #[serde(rename = "surface.detached")]
    SurfaceDetached {
        /// The surface node.
        surface: String,
    },
    /// A plugin or the core moved the keyboard focus to another surface,
    /// so that window managers draw their frames active or not (D55).
    #[serde(rename = "focus.changed")]
    FocusChanged {
        /// The focused surface node; `None` without a focus.
        surface: Option<String>,
    },
    /// A node took the keyboard with `focus_node`, or no node has it any
    /// more: the focused surface stays, so that a window manager learns
    /// here that another client holds the keyboard meanwhile (I3).
    #[serde(rename = "focus.node")]
    FocusNode {
        /// The node with the keyboard; `None` when no node has it.
        node: Option<String>,
        /// The client that owns the node.
        owner: Option<String>,
    },
    /// A client, or a taskbar for it, asks for a change that a plugin
    /// decides, for example fullscreen.
    #[serde(rename = "surface.requested")]
    SurfaceRequested {
        /// The surface node.
        surface: String,
        /// The change.
        request: SurfaceRequest,
        /// The output that the client names for a `fullscreen`, when it
        /// names one. A plugin may use it.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        output: Option<String>,
        /// Whether the person stands behind an `activate`: a taskbar asks,
        /// or a client with a press of theirs, and they pressed nothing
        /// since. Else the client asks on its own, maybe in the middle of
        /// a word that they type elsewhere.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        asked: bool,
    },
    /// A client asks to change a node that another client owns (D31).
    /// Only the owner of the node gets it; it decides by doing the
    /// change or not.
    #[serde(rename = "node.requested")]
    NodeRequested {
        /// The node.
        node: String,
        /// The client that asked.
        client: String,
        /// `focus`, `move`, `resize`, `close` or `update`.
        action: String,
        /// The arguments of the command, for example `{"parent": "g"}`.
        args: serde_json::Value,
    },
    /// The key of a grabbed binding went down, or up again.
    #[serde(rename = "input.key")]
    InputKey {
        /// The binding as the client grabbed it.
        binding: String,
        /// Pressed or released.
        #[serde(default)]
        state: crate::ipc::PressState,
        /// The key came from `input.inject`, not from a keyboard. A
        /// client that takes a key for the user must ignore it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        injected: bool,
    },
    /// A grab ended: by `input.ungrab`, with its connection or with the
    /// revoke of `input.grab-any`. A client that the
    /// core refused the binding can ask for it again; the core does not
    /// know who waits, so every subscriber hears it (D117).
    #[serde(rename = "input.ungrabbed")]
    InputUngrabbed {
        /// The binding as the client grabbed it.
        binding: String,
    },
    /// The button of a grabbed binding, such as `Super+BTN_LEFT`, went
    /// down or up. Only the connection of the grab gets it, subscribed or
    /// not; `input.moved` follows each move until the button goes up.
    #[serde(rename = "input.button")]
    InputButton {
        /// The binding as the client grabbed it.
        binding: String,
        /// Pressed or released.
        #[serde(default)]
        state: crate::ipc::PressState,
        /// The pointer in scene coordinates.
        position: [f64; 2],
        /// The output under the pointer.
        output: String,
        /// The pointer in the logical coordinates of the output.
        local: [f64; 2],
        /// The window that asked for the drag: only at the press of the
        /// binding `move`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        surface: Option<String>,
        /// The state of a drag that another window manager gave with the
        /// window (`give_grab`): only at such a press of `move`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        grab: Option<crate::GivenGrab>,
        /// The event came from `input.inject`, not from a button. A
        /// client that takes a click for the user must ignore it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        injected: bool,
    },
    /// The pointer moved while the button of a grabbed binding is down.
    #[serde(rename = "input.moved")]
    InputMoved {
        /// The binding as the client grabbed it.
        binding: String,
        /// The pointer in scene coordinates.
        position: [f64; 2],
        /// The output under the pointer.
        output: String,
        /// The pointer in the logical coordinates of the output.
        local: [f64; 2],
        /// The event came from `input.inject`, not from a pointer. A
        /// client that takes a drag for the user must ignore it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        injected: bool,
    },
    /// A key went down or up while a node of the client has the keyboard
    /// focus of `focus_node`. Only the connections of the owner of the node
    /// that subscribed get it.
    #[serde(rename = "node.key")]
    NodeKey {
        /// The node with the focus.
        node: String,
        /// The keysym name with the modifiers applied, for example `Return`,
        /// `a` or `A`.
        key: String,
        /// The Linux key code, for example 28 for Return.
        code: u32,
        /// Pressed or released.
        #[serde(default)]
        state: crate::ipc::PressState,
        /// The modifiers that are down: `Ctrl`, `Alt`, `Shift`, `Super`.
        #[serde(default)]
        modifiers: Vec<String>,
        /// The text that the press types, if any; never with Ctrl, Alt or
        /// Super, and not for a dead key.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        text: Option<String>,
        /// The key came from `input.inject`, not from a keyboard. A
        /// client that takes a key for the user must ignore it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        injected: bool,
    },
    /// A button went down over a node that takes pointer input: a surface,
    /// a rect or an image. Over a rect or an image, `pointer.moved` and
    /// `pointer.released` follow until the button goes up, for example for
    /// the drag of a title bar; the clients see nothing of it.
    #[serde(rename = "pointer.pressed")]
    PointerPressed {
        /// The node.
        node: String,
        /// The Linux button code, for example 272 for the left button.
        button: u32,
        /// The pointer in scene coordinates, or in output coordinates for a
        /// node under `screen:NAME`.
        position: [f64; 2],
        /// The pointer in the coordinates of the node: the point of its
        /// own plane that the pointer shows; for a window, relative to the
        /// origin of its geometry.
        #[serde(default)]
        local: [f64; 2],
        /// The modifiers that are down: `Ctrl`, `Alt`, `Shift`, `Super`.
        #[serde(default)]
        modifiers: Vec<String>,
        /// The press came from `input.inject`, not from a pointer. A
        /// client that takes a press for the user must ignore it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        injected: bool,
    },
    /// The pointer came over a node that takes pointer input: the top one
    /// under it, a surface, a rect or an image. Not during a drag of a
    /// node, nor while the session is locked.
    #[serde(rename = "pointer.entered")]
    PointerEntered {
        /// The node.
        node: String,
        /// Whether the pointer moved; false when the scene moved under a
        /// pointer that stood still.
        #[serde(default)]
        moved: bool,
        /// The event came from `input.inject`, not from a pointer. A
        /// client that takes a hover for the user must ignore it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        injected: bool,
    },
    /// The pointer left the node of the last `pointer.entered`.
    #[serde(rename = "pointer.left")]
    PointerLeft {
        /// The node.
        node: String,
    },
    /// The pointer moved while a button that went down over a rect or an
    /// image is still down.
    #[serde(rename = "pointer.moved")]
    PointerMoved {
        /// The node of the press.
        node: String,
        /// The pointer in scene coordinates, or in output coordinates for a
        /// node under `screen:NAME`.
        position: [f64; 2],
        /// The pointer in the coordinates of the node: the point of its
        /// own plane that the pointer shows, also while a drag leaves the
        /// node. A plane that shows the pointer behind the eye keeps the
        /// last point.
        #[serde(default)]
        local: [f64; 2],
        /// The modifiers that are down: `Ctrl`, `Alt`, `Shift`, `Super`.
        #[serde(default)]
        modifiers: Vec<String>,
        /// The event came from `input.inject`, not from a pointer. A
        /// client that takes a drag for the user must ignore it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        injected: bool,
        /// The time of the input in milliseconds of the monotonic clock,
        /// for the speed of a drag: the time between two events is the
        /// time between their inputs, not between their deliveries. It
        /// is a 32-bit count, which starts again at 0 after about 49.7
        /// days. 0 also stands for a time that the sender does not know.
        #[serde(default)]
        time: u64,
    },
    /// The button of a press over a rect or an image went up.
    #[serde(rename = "pointer.released")]
    PointerReleased {
        /// The node of the press.
        node: String,
        /// The Linux button code.
        button: u32,
        /// The pointer in scene coordinates, or in output coordinates for a
        /// node under `screen:NAME`.
        position: [f64; 2],
        /// The pointer in the coordinates of the node: the point of its
        /// own plane that the pointer shows, also while a drag leaves the
        /// node. A plane that shows the pointer behind the eye keeps the
        /// last point.
        #[serde(default)]
        local: [f64; 2],
        /// The modifiers that are down: `Ctrl`, `Alt`, `Shift`, `Super`.
        #[serde(default)]
        modifiers: Vec<String>,
        /// The event came from `input.inject`, not from a pointer. A
        /// client that takes a drag for the user must ignore it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        injected: bool,
        /// The time of the input in milliseconds of the monotonic clock,
        /// for the speed of a drag: the time between two events is the
        /// time between their inputs, not between their deliveries. It
        /// is a 32-bit count, which starts again at 0 after about 49.7
        /// days. 0 also stands for a time that the sender does not know.
        #[serde(default)]
        time: u64,
    },
    /// The wheel or the touchpad scrolled over a rect, an image or a shader
    /// node that takes pointer input. Only the connections of the owner of
    /// the node that subscribed get it; a surface gets its scrolling
    /// through Wayland.
    #[serde(rename = "pointer.scroll")]
    PointerScroll {
        /// The node under the pointer.
        node: String,
        /// The pointer in scene coordinates, or in output coordinates for a
        /// node under `screen:NAME`.
        position: [f64; 2],
        /// Horizontal, in logical pixels.
        dx: f64,
        /// Vertical, in logical pixels; positive scrolls down.
        dy: f64,
        /// The steps of a wheel, horizontal and vertical: 1 for one notch,
        /// fractions for a wheel with fine steps, 0 for a touchpad.
        discrete: [f64; 2],
        /// Where the scrolling comes from.
        source: ScrollSource,
        /// The modifiers that are down: `Ctrl`, `Alt`, `Shift`, `Super`.
        #[serde(default)]
        modifiers: Vec<String>,
        /// The event came from `input.inject`, not from a wheel. A
        /// client that takes a scroll for the user must ignore it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        injected: bool,
    },
    /// Frames took too long again and again, so the watchdog of the core
    /// removed the effects of the nodes of the client whose nodes cost the
    /// most. If frames stay slow, the core disconnects that client.
    #[serde(rename = "effects.dropped")]
    EffectsDropped {
        /// The name of the client.
        client: String,
    },
    /// The layers of nodes did not fit into the pixel budget of a frame and
    /// stay out of the output, or are back. Sent when the list of an
    /// output changes; an empty list means that all layers show again.
    #[serde(rename = "layers.dropped")]
    LayersDropped {
        /// The output.
        output: String,
        /// The nodes whose layers stay out.
        nodes: Vec<String>,
        /// The surface node with the keyboard focus, when one of these
        /// nodes holds it, so that it shows nothing; the keyboard stays
        /// with it, and its window manager may move the focus.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        keyboard: Option<String>,
    },
    /// The shader of an effect failed after a change of its file. The
    /// effect keeps its last working version, or shows nothing.
    #[serde(rename = "effect.failed")]
    EffectFailed {
        /// The path and the log of the compiler.
        error: String,
    },
    /// An animation reached its targets: of a node or of the camera of an
    /// output.
    #[serde(rename = "animation.done")]
    AnimationDone {
        /// The node.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        node: Option<String>,
        /// The output of the camera.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        output: Option<String>,
    },
    /// An output appeared, or its mode, scale, position, camera or work
    /// area changed.
    #[serde(rename = "output.changed")]
    OutputChanged {
        /// The output.
        output: OutputInfo,
    },
    /// An output disappeared.
    #[serde(rename = "output.removed")]
    OutputRemoved {
        /// The output name.
        name: String,
    },
    /// A button went down on an output, over whatever is there: a window, a
    /// panel or nothing. A window manager picks the output for the next
    /// window from it.
    #[serde(rename = "output.pressed")]
    OutputPressed {
        /// The connector name; the virtual output under a pane.
        output: String,
        /// The press came from `input.inject`, not from a pointer. A client
        /// that takes a press for the user must ignore it.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        injected: bool,
    },
    /// The session locked or unlocked. `session.state` answers the same
    /// for a client that connects later.
    #[serde(rename = "session.lock")]
    SessionLock {
        /// Whether the session is locked now.
        locked: bool,
    },
    /// A client named itself.
    #[serde(rename = "client.connected")]
    ClientConnected {
        /// The client name.
        name: String,
    },
    /// The last connection of a client name closed.
    #[serde(rename = "client.disconnected")]
    ClientDisconnected {
        /// The client name.
        name: String,
    },
    /// Another client calls a method that this connection exported. Only
    /// the exporting connection gets this event, subscribed or not. It
    /// answers with `methods.return` and the same `call`.
    #[serde(rename = "method.called")]
    MethodCalled {
        /// The id of the call.
        call: u64,
        /// The client name of the caller.
        caller: String,
        /// The method name, without the client name.
        method: String,
        /// The parameters of the caller.
        #[serde(default)]
        params: serde_json::Value,
        /// Whether the connection of the caller is confined. Absent means
        /// `false`.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        confined: bool,
        /// The number of the connection of the caller, unique while the
        /// core runs: a plugin can tell two connections of one name apart.
        #[serde(default)]
        connection: u64,
    },
    /// An event that a client emitted with `events.emit` (D65). Its name
    /// starts with the name of the client and a dot, for example
    /// `voice.state`; no core event has that form, so it is not in
    /// `NAMES`. Any event name that no other variant has lands here.
    #[serde(untagged)]
    Emitted {
        /// The name, for example `voice.state`.
        event: String,
        /// The client name of the emitter.
        client: String,
        /// The data of the emitter.
        #[serde(default)]
        data: serde_json::Value,
    },
}

/// The source of scrolling.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScrollSource {
    /// A mouse wheel.
    Wheel,
    /// A finger on a touchpad.
    Finger,
    /// Continuous scrolling, for example of a trackpoint or of
    /// `input.inject`.
    Continuous,
    /// The tilt of a wheel to the side.
    WheelTilt,
}

/// A change that a client asks for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SurfaceRequest {
    /// Focus and raise the surface, for example after a click on a
    /// notification.
    Activate,
    /// Close the surface, for example from a taskbar.
    Close,
    /// Show the surface fullscreen.
    Fullscreen,
    /// End fullscreen.
    Unfullscreen,
    /// Maximize the surface.
    Maximize,
    /// End the maximized state.
    Unmaximize,
    /// Minimize the surface; Wayland has no state for it.
    Minimize,
}

/// An output and the part of the scene that it shows.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OutputInfo {
    /// The connector name, for example `DP-1`.
    pub name: String,
    /// The position in the output layout, in logical pixels.
    pub position: [i32; 2],
    /// The size in logical pixels.
    pub size: [i32; 2],
    /// The scale factor.
    pub scale: f64,
    /// The camera: the transform from scene coordinates to the logical
    /// coordinates of the output.
    pub camera: Transform,
    /// The part of the scene that the output shows, without the areas that
    /// panels and `output.reserve` reserve: x, y, width and height in scene
    /// coordinates.
    pub work_area: [i32; 4],
    /// The work area as the default camera shows it: the place of the
    /// windows of a plugin, which a camera move or a zoom does not change.
    #[serde(default)]
    pub default_work_area: [i32; 4],
    /// Whether no screen shows the output: its frames go into a texture
    /// that a shader node of its owner reads.
    #[serde(default, rename = "virtual", skip_serializing_if = "Option::is_none")]
    pub is_virtual: Option<bool>,
    /// The client that added a virtual output.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
}

/// An output as `output.list` answers it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ListedOutput {
    /// The output.
    #[serde(flatten)]
    pub info: OutputInfo,
    /// Whether the person works on it: it has the keyboard after a key,
    /// else the pointer. One screen at most.
    #[serde(default)]
    pub in_use: bool,
    /// The monitor: its make, model and serial number, the same on every
    /// connector. None when it does not tell its serial number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub monitor: Option<String>,
}

impl OutputInfo {
    /// The area for the windows of a plugin: `default_work_area`, or the
    /// `work_area` of a core that does not send it yet.
    #[must_use]
    pub fn layout_area(&self) -> [i32; 4] {
        if self.default_work_area == [0; 4] {
            self.work_area
        } else {
            self.default_work_area
        }
    }
}

/// Every event name, as the `event` field of a notification and as the
/// argument of `events.subscribe`.
pub const NAMES: &[&str] = &[
    "surface.created",
    "surface.changed",
    "surface.destroyed",
    "surface.detached",
    "focus.changed",
    "focus.node",
    "surface.requested",
    "node.requested",
    "input.key",
    "input.ungrabbed",
    "input.button",
    "input.moved",
    "node.key",
    "pointer.pressed",
    "pointer.entered",
    "pointer.left",
    "pointer.moved",
    "pointer.released",
    "pointer.scroll",
    "effects.dropped",
    "layers.dropped",
    "effect.failed",
    "animation.done",
    "output.changed",
    "output.removed",
    "output.pressed",
    "session.lock",
    "client.connected",
    "client.disconnected",
    "method.called",
];

#[cfg(test)]
mod tests {
    use super::NAMES;

    /// `NAMES` lists the rename of every event variant and nothing else.
    #[test]
    fn names_lists_every_event() {
        let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/event.rs"))
            .expect("the source of the events");
        let found: Vec<&str> = source
            .lines()
            .filter_map(|l| l.strip_prefix("    #[serde(rename = \""))
            .filter_map(|l| l.strip_suffix("\")]"))
            .collect();
        assert_eq!(found, NAMES);
    }

    #[test]
    fn an_emitted_event_keeps_its_form() {
        use super::Event;
        let params = serde_json::json!({"event": "voice.state", "client": "voice",
            "data": {"state": "listening"}});
        let event: Event = serde_json::from_value(params.clone()).expect("an emitted event");
        assert!(matches!(&event, Event::Emitted { client, .. } if client == "voice"));
        assert_eq!(serde_json::to_value(&event).unwrap(), params);
        let core = serde_json::json!({"event": "output.removed", "name": "DP-1"});
        assert_eq!(
            serde_json::from_value::<Event>(core).unwrap(),
            Event::OutputRemoved {
                name: "DP-1".into()
            }
        );
    }

    #[test]
    fn a_move_and_a_release_carry_the_time_of_their_input() {
        use super::Event;
        for name in ["pointer.moved", "pointer.released"] {
            let params = serde_json::json!({"event": name, "node": "face", "button": 272,
                "position": [440.0, 400.0], "time": 81_234});
            let event: Event = serde_json::from_value(params).expect("a pointer event");
            assert_eq!(
                serde_json::to_value(&event).unwrap()["time"],
                81_234,
                "{name} lost the time of the input"
            );
        }
    }
}
