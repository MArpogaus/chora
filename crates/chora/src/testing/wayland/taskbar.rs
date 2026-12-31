//! A taskbar that asks for changes of the windows of others.

use super::{App, Core, Wayland};
use wayland_client::{Connection, Dispatch, QueueHandle, delegate_noop, event_created_child};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::ZwlrForeignToplevelHandleV1,
    zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1},
};

impl Wayland {
    /// Activates the newest window as a taskbar.
    pub fn activates_the_newest(&mut self, core: &mut Core) {
        let window = self.app.taskbar.last().expect("a window in the taskbar");
        window.activate(self.app.seat.as_ref().expect("wl_seat"));
        self.roundtrip(core);
    }

    /// Asks as a taskbar for the full screen of the newest window on the
    /// output of the client.
    pub fn asks_full_screen_for_the_newest(&mut self, core: &mut Core) {
        let window = self.app.taskbar.last().expect("a window in the taskbar");
        window.set_fullscreen(self.app.output.as_ref());
        self.roundtrip(core);
    }
}

impl Dispatch<ZwlrForeignToplevelManagerV1, ()> for App {
    fn event(
        app: &mut Self,
        _: &ZwlrForeignToplevelManagerV1,
        event: zwlr_foreign_toplevel_manager_v1::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zwlr_foreign_toplevel_manager_v1::Event::Toplevel { toplevel } = event {
            app.taskbar.push(toplevel);
        }
    }

    event_created_child!(App, ZwlrForeignToplevelManagerV1, [
        zwlr_foreign_toplevel_manager_v1::EVT_TOPLEVEL_OPCODE => (ZwlrForeignToplevelHandleV1, ()),
    ]);
}

delegate_noop!(App: ignore ZwlrForeignToplevelHandleV1);
