//! Layer surfaces of `wlr-layer-shell`: panels, launchers, wallpapers and
//! notifications.
//!
//! The core places layer surfaces by the protocol, in the logical
//! coordinates of their output and not through its camera, so a panel stays
//! in place when a plugin pans the scene. Panels reserve exclusive zones;
//! the rest of an output is its work area.

use std::sync::PoisonError;

use crate::state::{Hand, State};

use smithay::{
    desktop::{LayerSurface, PopupKind, PopupManager, WindowSurfaceType, layer_map_for_output},
    output::Output,
    reexports::wayland_server::protocol::{wl_output::WlOutput, wl_surface::WlSurface},
    utils::{Logical, Point, Rectangle},
    wayland::{
        compositor::with_states,
        shell::{
            wlr_layer::{
                KeyboardInteractivity, Layer, LayerSurface as WlrLayerSurface, LayerSurfaceData,
                WlrLayerShellHandler, WlrLayerShellState,
            },
            xdg::PopupSurface,
        },
    },
};

/// The layers above the scene, front first.
pub const ABOVE: [Layer; 2] = [Layer::Overlay, Layer::Top];
/// The layers below the scene, front first.
pub const BELOW: [Layer; 2] = [Layer::Bottom, Layer::Background];

/// Some layers, front first, and the kind of surface on them.
pub type Part = ([Layer; 2], WindowSurfaceType);
/// The layer surfaces above the scene with their popups.
pub const FRONT: Part = (ABOVE, WindowSurfaceType::ALL);
/// The popups of the layers below the scene, such as the calendar of a
/// panel: above the windows, since a person opened them last.
pub const POPUPS: Part = (
    BELOW,
    WindowSurfaceType::POPUP.union(WindowSurfaceType::SUBSURFACE),
);
/// The layer surfaces below the scene without their popups.
pub const BACK: Part = (
    BELOW,
    WindowSurfaceType::TOPLEVEL.union(WindowSurfaceType::SUBSURFACE),
);

impl WlrLayerShellHandler for State {
    fn shell_state(&mut self) -> &mut WlrLayerShellState {
        &mut self.layer_shell_state
    }

    fn new_layer_surface(
        &mut self,
        surface: WlrLayerSurface,
        output: Option<WlOutput>,
        layer: Layer,
        namespace: String,
    ) {
        if layer == Layer::Overlay
            && crate::security::named(&self.display_handle, surface.wl_surface())
        {
            surface.send_close();
            return;
        }
        let output = output
            .as_ref()
            .and_then(Output::from_resource)
            .or_else(|| self.output_in_use())
            .filter(|o| self.all_outputs().contains(o));
        let Some(output) = output else {
            surface.send_close();
            return;
        };
        let mapped =
            layer_map_for_output(&output).map_layer(&LayerSurface::new(surface, namespace));
        if let Err(err) = mapped {
            tracing::warn!(?err, "a layer surface failed");
        }
    }

    fn new_popup(&mut self, _parent: WlrLayerSurface, popup: PopupSurface) {
        self.unconstrain_popup(&popup);
    }

    /// The unmap places the other layers again, so the zone
    /// before it decides whether the work area changed.
    fn layer_destroyed(&mut self, surface: WlrLayerSurface) {
        for output in self.all_outputs() {
            let mut map = layer_map_for_output(&output);
            let layer = map
                .layers()
                .find(|l| l.layer_surface() == &surface)
                .cloned();
            if let Some(layer) = layer {
                let before = map.non_exclusive_zone();
                map.unmap_layer(&layer);
                drop(map);
                self.announce_zone(&output, before);
            }
        }
    }
}

impl State {
    /// Handles a commit of a layer surface: the initial configure and the
    /// new placement. Returns `false` for other surfaces.
    /// A client of a client socket that moves its layer surface to the
    /// overlay layer loses it.
    /// The placement comes first, so that the initial configure has a
    /// size.
    pub fn layer_committed(&mut self, surface: &WlSurface) -> bool {
        let Some(output) = self.output_of_layer(surface) else {
            return false;
        };
        let configured = with_states(surface, |states| {
            states.data_map.get::<LayerSurfaceData>().is_some_and(|d| {
                d.lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .initial_configure_sent
            })
        });
        let overlay = layer_map_for_output(&output)
            .layer_for_surface(surface, WindowSurfaceType::TOPLEVEL)
            .filter(|l| l.layer() == Layer::Overlay)
            .cloned();
        if let Some(layer) =
            overlay.filter(|_| crate::security::named(&self.display_handle, surface))
        {
            layer.layer_surface().send_close();
            layer_map_for_output(&output).unmap_layer(&layer);
        }
        self.layers_changed(&output);
        if !configured
            && let Some(layer) = layer_map_for_output(&output)
                .layer_for_surface(surface, WindowSurfaceType::TOPLEVEL)
        {
            layer.layer_surface().send_configure();
        }
        true
    }

    /// The output of a layer surface that names none, such as a launcher,
    /// and the one `in_use` of `output.list`: where the person works. That is the output of the window or
    /// node with the keyboard after a key, else the one under the pointer.
    pub fn output_in_use(&self) -> Option<Output> {
        let keyboard = (self.scene.focused_node()).or(self.focused_surface());
        let typed = (keyboard.filter(|_| self.last_hand == Hand::Keys))
            .and_then(|id| self.output_showing(id));
        typed
            .or_else(|| self.screen_spot(self.pointer_layout).map(|s| s.output))
            .filter(|output| self.outputs.contains(output))
            .or_else(|| self.outputs.first().cloned())
    }

    /// The output that shows a layer surface.
    pub fn output_of_layer(&self, surface: &WlSurface) -> Option<Output> {
        self.all_outputs()
            .iter()
            .find(|o| {
                layer_map_for_output(o)
                    .layer_for_surface(surface, WindowSurfaceType::ALL)
                    .is_some()
            })
            .cloned()
    }

    /// Places the layers of an output again, for example after a mode
    /// change, and announces a new work area.
    pub fn layers_changed(&mut self, output: &Output) {
        let before = layer_map_for_output(output).non_exclusive_zone();
        self.announce_zone(output, before);
    }

    /// Places the layers of an output and announces a work area that
    /// differs from the zone before.
    fn announce_zone(&mut self, output: &Output, before: Rectangle<i32, Logical>) {
        let mut map = layer_map_for_output(output);
        map.arrange();
        let changed = map.non_exclusive_zone() != before;
        drop(map);
        if changed {
            self.output_changed();
        }
        self.update_focus();
    }

    /// The layer surface of a surface, or of the root of a popup, if it
    /// accepts the keyboard.
    pub fn keyboard_layer(&self, surface: &WlSurface) -> Option<WlSurface> {
        self.layer_keyboard(surface)
            .filter(|(_, k)| *k != KeyboardInteractivity::None)
            .map(|(l, _)| l)
    }

    /// Whether a surface is a layer surface or a popup of one.
    pub fn is_layer_surface(&self, surface: &WlSurface) -> bool {
        self.layer_keyboard(surface).is_some()
    }

    /// Whether a surface is a layer surface that takes the keyboard on
    /// demand, as the search field of a panel does.
    pub fn on_demand_layer(&self, surface: &WlSurface) -> bool {
        self.layer_keyboard(surface)
            .is_some_and(|(_, k)| k == KeyboardInteractivity::OnDemand)
    }

    /// The layer surface of a surface, or of the root of a popup, and how
    /// it takes the keyboard.
    fn layer_keyboard(&self, surface: &WlSurface) -> Option<(WlSurface, KeyboardInteractivity)> {
        self.all_outputs().iter().find_map(|output| {
            let map = layer_map_for_output(output);
            map.layer_for_surface(surface, WindowSurfaceType::ALL)
                .map(|l| (l.wl_surface().clone(), self.interactivity(l)))
        })
    }

    /// How a layer surface takes the keyboard: a client of a client socket
    /// gets it on demand at most.
    fn interactivity(&self, layer: &LayerSurface) -> KeyboardInteractivity {
        let wanted = layer.cached_state().keyboard_interactivity;
        if wanted == KeyboardInteractivity::Exclusive
            && crate::security::named(&self.display_handle, layer.wl_surface())
        {
            KeyboardInteractivity::OnDemand
        } else {
            wanted
        }
    }

    /// Closes the popups of the layer surfaces, as the tooltip of the clock
    /// of a bar that shows the calendar, and tells whether one was open. A
    /// tooltip owns no keyboard: the Escape of a person who wants it gone
    /// would reach the window under it (ti-76). A popup that grabbed the
    /// input has the keys and ends by itself.
    pub fn dismiss_layer_popups(&mut self) -> bool {
        let open: Vec<PopupSurface> = self
            .all_outputs()
            .iter()
            .flat_map(|output| {
                let map = layer_map_for_output(output);
                map.layers()
                    .flat_map(|layer| PopupManager::popups_for_surface(layer.wl_surface()))
                    .filter_map(|(popup, _)| match popup {
                        PopupKind::Xdg(popup) => Some(popup),
                        PopupKind::InputMethod(_) => None,
                    })
                    .filter(|popup| popup.alive() && popup.is_initial_configure_sent())
                    .collect::<Vec<_>>()
            })
            .collect();
        for popup in &open {
            popup.send_popup_done();
        }
        !open.is_empty()
    }

    /// The topmost layer surface that takes the keyboard as long as it is
    /// mapped, as a launcher does. A layer whose client has no keyboard
    /// takes none, since nobody would hear a key, Escape too: Smithay
    /// gives a client with an old `wl_seat` no keyboard when the runtime
    /// directory is full.
    pub fn exclusive_layer(&self) -> Option<WlSurface> {
        self.all_outputs().iter().find_map(|output| {
            let map = layer_map_for_output(output);
            ABOVE.iter().find_map(|layer| {
                map.layers_on(*layer)
                    .rev()
                    .find(|l| {
                        self.interactivity(l) == KeyboardInteractivity::Exclusive
                            && self.hears_keys(l.wl_surface())
                    })
                    .map(|l| l.wl_surface().clone())
            })
        })
    }

    /// Takes the keyboard from every layer surface and menu, for the
    /// emergency reset. A launcher that hangs answers no request to close,
    /// so it leaves its output at once, and the person can type again.
    pub fn free_keyboard(&mut self) {
        for output in self.all_outputs() {
            let map = layer_map_for_output(&output);
            let holds = |l: &&LayerSurface| {
                self.interactivity(l) == KeyboardInteractivity::Exclusive
                    && ABOVE.contains(&l.layer())
            };
            let launchers: Vec<LayerSurface> = map.layers().filter(holds).cloned().collect();
            drop(map);
            for launcher in &launchers {
                launcher.layer_surface().send_close();
                layer_map_for_output(&output).unmap_layer(launcher);
            }
            if !launchers.is_empty() {
                self.layers_changed(&output);
            }
        }
        self.set_layer_focus(None);
        self.close_menu();
    }

    /// Whether the client of a surface has a keyboard that Smithay knows.
    fn hears_keys(&self, surface: &WlSurface) -> bool {
        let client = smithay::reexports::wayland_server::Resource::client(surface);
        client.is_some_and(|client| self.keyboard().client_keyboards(&client).next().is_some())
    }
}

/// The layer surface of an output under a point in logical output
/// coordinates, in one part of them: the surface and its position in
/// output coordinates.
pub fn surface_under(
    output: &Output,
    (layers, kind): Part,
    point: Point<f64, Logical>,
) -> Option<(WlSurface, Point<i32, Logical>)> {
    let map = layer_map_for_output(output);
    let mut found = layers.iter().flat_map(|layer| map.layers_on(*layer).rev());
    found.find_map(|layer| {
        let geo = map.layer_geometry(layer)?;
        let (surface, loc) = layer.surface_under(point - geo.loc.to_f64(), kind)?;
        Some((surface, geo.loc + loc))
    })
}

#[cfg(test)]
mod tests;
