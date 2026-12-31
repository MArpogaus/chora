//! A client that keeps the object of every `wl_output`, also when its global
//! went: a player that never sends the release.

use super::{App, Wayland, WlOutput, WlRegistry, WlSurface};
use wayland_client::{
    Connection, Dispatch, Proxy, QueueHandle,
    protocol::{wl_output, wl_surface},
};

/// The outputs of the client, and those that its surfaces entered.
#[derive(Default)]
pub struct Screens {
    /// The globals of the outputs that are there, by their number.
    pub there: Vec<u32>,
    kept: Vec<WlOutput>,
    /// The global of each output that a surface entered, in order.
    entered: Vec<u32>,
}

impl Screens {
    /// Binds an output and keeps its object.
    pub fn bind(
        &mut self,
        registry: &WlRegistry,
        (name, interface): (u32, &str),
        qh: &QueueHandle<App>,
    ) {
        if interface == "wl_output" {
            self.there.push(name);
            self.kept.push(registry.bind(name, 4, qh, name));
        }
    }
}

impl Wayland {
    /// The globals of the outputs that a surface of the client entered since
    /// the last call.
    pub fn entered(&mut self) -> Vec<u32> {
        std::mem::take(&mut self.app.screens.entered)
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
