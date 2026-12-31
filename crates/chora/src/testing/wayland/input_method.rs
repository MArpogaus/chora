//! An input method of the test client, with the popup of its candidates.

use wayland_client::{
    QueueHandle, delegate_noop,
    protocol::{wl_registry::WlRegistry, wl_shm, wl_surface::WlSurface},
};
use wayland_protocols_misc::zwp_input_method_v2::client::{
    zwp_input_method_manager_v2::ZwpInputMethodManagerV2, zwp_input_method_v2::ZwpInputMethodV2,
    zwp_input_popup_surface_v2::ZwpInputPopupSurfaceV2,
};

use super::{App, Wayland};
use crate::testing::Core;

/// The popup of an input method.
pub struct InputPopup {
    surface: WlSurface,
    _method: ZwpInputMethodV2,
    _role: ZwpInputPopupSurfaceV2,
}

impl App {
    /// Binds the manager of the text inputs or of the input methods.
    pub(super) fn bind_text(
        &mut self,
        registry: &WlRegistry,
        (name, version): (u32, u32),
        interface: &str,
        qh: &QueueHandle<Self>,
    ) {
        if interface == "zwp_input_method_manager_v2" {
            self.input_methods = Some(registry.bind(name, version, qh, ()));
        } else {
            self.text_manager = Some(registry.bind(name, version, qh, ()));
        }
    }
}

impl Wayland {
    /// Becomes the input method of the seat, with a popup of a size.
    pub fn input_popup(&mut self, core: &mut Core, size: (i32, i32)) -> InputPopup {
        let qh = self.queue.handle();
        let manager = self.app.input_methods.as_ref().expect("an input method");
        let seat = self.app.seat.as_ref().expect("wl_seat");
        let method = manager.get_input_method(seat, &qh, ());
        let compositor = self.app.compositor.as_ref().expect("wl_compositor");
        let surface = compositor.create_surface(&qh, ());
        let role = method.get_input_popup_surface(&surface, &qh, ());
        let popup = InputPopup {
            surface,
            _method: method,
            _role: role,
        };
        self.resize_input_popup(core, &popup, size);
        popup
    }

    /// Commits a buffer of a size to the popup of an input method.
    pub fn resize_input_popup(&mut self, core: &mut Core, popup: &InputPopup, size: (i32, i32)) {
        let white = (wl_shm::Format::Argb8888, u32::MAX);
        self.show(core, &popup.surface, size, white);
    }

    /// The text input says where its cursor stands: x, y, width, height.
    pub fn text_cursor_at(&mut self, core: &mut Core, [x, y, w, h]: [i32; 4]) {
        let text_input = self.app.text_input.as_ref().expect("a text input");
        text_input.set_cursor_rectangle(x, y, w, h);
        text_input.commit();
        self.roundtrip(core);
    }
}

delegate_noop!(App: ZwpInputMethodManagerV2);
delegate_noop!(App: ignore ZwpInputMethodV2);
delegate_noop!(App: ignore ZwpInputPopupSurfaceV2);
