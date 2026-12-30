//! The gestures of a touchpad reach the client under the pointer.

use serde_json::json;
use smithay::backend::input::{
    Device, DeviceCapability, Event, GestureBeginEvent, GestureEndEvent, GestureHoldBeginEvent,
    GestureHoldEndEvent, GesturePinchBeginEvent, GesturePinchEndEvent, GesturePinchUpdateEvent,
    GestureSwipeBeginEvent, GestureSwipeEndEvent, GestureSwipeUpdateEvent, InputBackend,
    InputEvent, InputTime, UnusedEvent,
};

use crate::testing::{Core, wayland::Wayland};

/// A touchpad whose events the test makes.
struct Touchpad;

#[derive(PartialEq, Eq, Hash)]
struct Pad;

impl Device for Pad {
    fn id(&self) -> String {
        "pad".into()
    }
    fn name(&self) -> String {
        "pad".into()
    }
    fn has_capability(&self, capability: DeviceCapability) -> bool {
        capability == DeviceCapability::Gesture
    }
    fn usb_id(&self) -> Option<(u32, u32)> {
        None
    }
    fn syspath(&self) -> Option<std::path::PathBuf> {
        None
    }
}

/// Two fingers that move by 3 and 4 and spread to the scale 1.5.
struct Fingers;

impl Event<Touchpad> for Fingers {
    fn time(&self) -> InputTime {
        InputTime::now()
    }
    fn device(&self) -> Pad {
        Pad
    }
}

impl GestureBeginEvent<Touchpad> for Fingers {
    fn fingers(&self) -> u32 {
        2
    }
}

impl GestureEndEvent<Touchpad> for Fingers {
    fn cancelled(&self) -> bool {
        false
    }
}

impl GestureSwipeBeginEvent<Touchpad> for Fingers {}
impl GestureSwipeEndEvent<Touchpad> for Fingers {}
impl GesturePinchBeginEvent<Touchpad> for Fingers {}
impl GesturePinchEndEvent<Touchpad> for Fingers {}
impl GestureHoldBeginEvent<Touchpad> for Fingers {}
impl GestureHoldEndEvent<Touchpad> for Fingers {}

impl GestureSwipeUpdateEvent<Touchpad> for Fingers {
    fn delta_x(&self) -> f64 {
        3.0
    }
    fn delta_y(&self) -> f64 {
        4.0
    }
}

impl GesturePinchUpdateEvent<Touchpad> for Fingers {
    fn delta_x(&self) -> f64 {
        3.0
    }
    fn delta_y(&self) -> f64 {
        4.0
    }
    fn scale(&self) -> f64 {
        1.5
    }
    fn rotation(&self) -> f64 {
        0.0
    }
}

impl InputBackend for Touchpad {
    type Device = Pad;
    type KeyboardKeyEvent = UnusedEvent;
    type PointerAxisEvent = UnusedEvent;
    type PointerButtonEvent = UnusedEvent;
    type PointerMotionEvent = UnusedEvent;
    type PointerMotionAbsoluteEvent = UnusedEvent;
    type GestureSwipeBeginEvent = Fingers;
    type GestureSwipeUpdateEvent = Fingers;
    type GestureSwipeEndEvent = Fingers;
    type GesturePinchBeginEvent = Fingers;
    type GesturePinchUpdateEvent = Fingers;
    type GesturePinchEndEvent = Fingers;
    type GestureHoldBeginEvent = Fingers;
    type GestureHoldEndEvent = Fingers;
    type TouchDownEvent = UnusedEvent;
    type TouchUpEvent = UnusedEvent;
    type TouchMotionEvent = UnusedEvent;
    type TouchCancelEvent = UnusedEvent;
    type TouchFrameEvent = UnusedEvent;
    type TabletToolAxisEvent = UnusedEvent;
    type TabletToolProximityEvent = UnusedEvent;
    type TabletToolTipEvent = UnusedEvent;
    type TabletToolButtonEvent = UnusedEvent;
    type SwitchToggleEvent = UnusedEvent;
    type SpecialEvent = UnusedEvent;
}

/// A pinch over a page zooms it, and a swipe and a rest of the fingers
/// reach the program too; beside its window it hears nothing.
#[test]
fn the_gestures_of_a_touchpad_reach_the_window_under_the_pointer() {
    let mut core = Core::new();
    core.add_output("HDMI-1", (800, 600));
    let mut browser = Wayland::connect(&mut core);
    let window = browser.toplevel(&mut core, "browser");
    browser.attach(&mut core, &window, (200, 100));
    browser.listen_for_gestures(&mut core);
    let mut wm = core.named("wm");
    let attach = json!({"commands": [{"attach": {"surface": "s1", "parent": "root"}}]});
    wm.ok(&mut core, "scene.apply", attach);
    for (x, heard) in [
        (
            50.0,
            &[
                "pinch begin 2",
                "pinch 1.5 by 3 4",
                "pinch end",
                "swipe begin 2",
                "swipe by 3 4",
                "swipe end",
                "hold begin 2",
                "hold end",
            ][..],
        ),
        (500.0, &[]),
    ] {
        crate::input::move_pointer(&mut core.state, (x, 50.0).into(), InputTime::now());
        for event in [
            InputEvent::GesturePinchBegin { event: Fingers },
            InputEvent::GesturePinchUpdate { event: Fingers },
            InputEvent::GesturePinchEnd { event: Fingers },
            InputEvent::GestureSwipeBegin { event: Fingers },
            InputEvent::GestureSwipeUpdate { event: Fingers },
            InputEvent::GestureSwipeEnd { event: Fingers },
            InputEvent::GestureHoldBegin { event: Fingers },
            InputEvent::GestureHoldEnd { event: Fingers },
        ] {
            crate::input::process::<Touchpad>(&mut core.state, event);
        }
        browser.roundtrip(&mut core);
        assert_eq!(browser.take_gestures(), heard, "at {x}");
    }
}
