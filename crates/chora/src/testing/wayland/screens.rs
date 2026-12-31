//! A client that keeps the object of every `wl_output`, also when its global
//! went: a player that never sends the release.

use super::{App, Core, Wayland, WlOutput, WlRegistry, WlSurface};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle, delegate_noop,
    protocol::{wl_output, wl_surface},
};
use wayland_protocols::xdg::xdg_output::zv1::client::{
    zxdg_output_manager_v1::ZxdgOutputManagerV1, zxdg_output_v1::ZxdgOutputV1,
};

/// The outputs of the client, and those that its surfaces entered.
#[derive(Default)]
pub struct Screens {
    /// The globals of the outputs that are there, by their number.
    pub there: Vec<u32>,
    kept: Vec<WlOutput>,
    /// The global of each output that a surface entered, in order.
    entered: Vec<u32>,
    manager: Option<ZxdgOutputManagerV1>,
}

impl Screens {
    /// Binds an output, whose object it keeps, and the manager of the
    /// `xdg_output` objects.
    pub fn bind(
        &mut self,
        registry: &WlRegistry,
        (name, interface): (u32, &str),
        qh: &QueueHandle<App>,
    ) {
        match interface {
            "wl_output" => {
                self.there.push(name);
                self.kept.push(registry.bind(name, 4, qh, name));
            }
            "zxdg_output_manager_v1" => self.manager = Some(registry.bind(name, 3, qh, ())),
            _ => {}
        }
    }
}

impl Wayland {
    /// The globals of the outputs that a surface of the client entered since
    /// the last call.
    pub fn entered(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.app.screens.entered)
    }

    /// Asks for the `xdg_output` of every output that the client ever bound.
    pub fn asks_for_xdg_outputs(&mut self, core: &mut Core) {
        let screens = &self.app.screens;
        let manager = screens.manager.as_ref().expect("zxdg_output_manager_v1");
        for output in &screens.kept {
            manager.get_xdg_output(output, &self.queue.handle(), ());
        }
        self.roundtrip(core);
    }
}

impl Dispatch<WlOutput, u32> for App {
    fn event(
        _: &mut Self,
        _: &WlOutput,
        _: wl_output::Event,
        _: &u32,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}

delegate_noop!(App: ZxdgOutputManagerV1);
delegate_noop!(App: ignore ZxdgOutputV1);

impl Dispatch<WlSurface, ()> for App {
    fn event(
        app: &mut Self,
        _: &WlSurface,
        event: wl_surface::Event,
        (): &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let wl_surface::Event::Enter { output } = event {
            app.screens.entered.extend(output.data::<u32>());
        }
    }
}
