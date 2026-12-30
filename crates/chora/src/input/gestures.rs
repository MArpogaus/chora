//! The gestures of a touchpad: they go to the surface under the pointer
//! through `pointer-gestures`, as the pinch that zooms a page.

use smithay::backend::input::{
    Event, GestureBeginEvent, GestureEndEvent, GesturePinchUpdateEvent as _,
    GestureSwipeUpdateEvent as _, InputBackend, InputEvent,
};

use super::{
    GestureHoldBeginEvent, GestureHoldEndEvent, GesturePinchBeginEvent, GesturePinchEndEvent,
    GesturePinchUpdateEvent, GestureSwipeBeginEvent, GestureSwipeEndEvent, GestureSwipeUpdateEvent,
    SERIAL_COUNTER, State,
};

/// Passes the begin of a gesture to the pointer.
macro_rules! begin {
    ($state:ident, $event:ident, $method:ident, $name:ident) => {{
        let begin = $name {
            serial: SERIAL_COUNTER.next_serial(),
            time: $event.time(),
            fingers: $event.fingers(),
        };
        $state.pointer().$method($state, &begin);
    }};
}

/// Passes the end of a gesture to the pointer.
macro_rules! end {
    ($state:ident, $event:ident, $method:ident, $name:ident) => {{
        let end = $name {
            serial: SERIAL_COUNTER.next_serial(),
            time: $event.time(),
            cancelled: $event.cancelled(),
        };
        $state.pointer().$method($state, &end);
    }};
}

/// Sends a gesture to the surface that has the pointer. Any other event
/// goes nowhere.
pub(super) fn gesture<I: InputBackend>(state: &mut State, event: InputEvent<I>) {
    match event {
        InputEvent::GestureSwipeBegin { event } => {
            begin!(state, event, gesture_swipe_begin, GestureSwipeBeginEvent);
        }
        InputEvent::GestureSwipeUpdate { event } => {
            let update = GestureSwipeUpdateEvent {
                time: event.time(),
                delta: event.delta(),
            };
            state.pointer().gesture_swipe_update(state, &update);
        }
        InputEvent::GestureSwipeEnd { event } => {
            end!(state, event, gesture_swipe_end, GestureSwipeEndEvent);
        }
        InputEvent::GesturePinchBegin { event } => {
            begin!(state, event, gesture_pinch_begin, GesturePinchBeginEvent);
        }
        InputEvent::GesturePinchUpdate { event } => {
            let update = GesturePinchUpdateEvent {
                time: event.time(),
                delta: event.delta(),
                scale: event.scale(),
                rotation: event.rotation(),
            };
            state.pointer().gesture_pinch_update(state, &update);
        }
        InputEvent::GesturePinchEnd { event } => {
            end!(state, event, gesture_pinch_end, GesturePinchEndEvent);
        }
        InputEvent::GestureHoldBegin { event } => {
            begin!(state, event, gesture_hold_begin, GestureHoldBeginEvent);
        }
        InputEvent::GestureHoldEnd { event } => {
            end!(state, event, gesture_hold_end, GestureHoldEndEvent);
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests;
