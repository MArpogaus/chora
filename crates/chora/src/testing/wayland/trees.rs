//! Trees of surfaces as a hostile client builds them.

use super::{App, Configures, Popup, Wayland};
use wayland_client::{
    delegate_noop,
    protocol::{
        wl_subcompositor::WlSubcompositor, wl_subsurface::WlSubsurface, wl_surface::WlSurface,
    },
};

impl Wayland {
    /// Asks for one popup per entry, each with the surface at the index of
    /// its entry as its parent.
    pub fn popups(&mut self, parents: &[Option<usize>]) -> Vec<Popup> {
        let qh = self.queue.handle();
        let compositor = self.app.compositor.as_ref().expect("wl_compositor");
        let wm_base = self.app.wm_base.as_ref().expect("xdg_wm_base");
        let positioner = wm_base.create_positioner(&qh, ());
        positioner.set_size(9, 9);
        positioner.set_anchor_rect(0, 0, 9, 9);
        let first = self.app.surfaces.len();
        let mut popups = Vec::new();
        for index in first..first + parents.len() {
            self.app.surfaces.push(Configures::default());
            let surface = compositor.create_surface(&qh, ());
            let xdg = wm_base.get_xdg_surface(&surface, &qh, index);
            popups.push(Popup {
                index,
                surface,
                xdg,
            });
        }
        for (popup, parent) in popups.iter().zip(parents) {
            let parent = parent.map(|at| &popups[at].xdg);
            popup.xdg.get_popup(parent, &positioner, &qh, popup.index);
        }
        popups
    }

    /// Asks for `levels` surfaces, each a subsurface of the one before it,
    /// linked from the top down or from the bottom up.
    pub fn nest_subsurfaces(&mut self, levels: usize, upwards: bool) {
        let qh = self.queue.handle();
        let compositor = self.app.compositor.as_ref().expect("wl_compositor");
        let sub: &WlSubcompositor = (self.app.subcompositor.as_ref()).expect("wl_subcompositor");
        let surfaces: Vec<WlSurface> = (0..levels)
            .map(|_| compositor.create_surface(&qh, ()))
            .collect();
        let mut pairs: Vec<_> = surfaces.windows(2).collect();
        if upwards {
            pairs.reverse();
        }
        for pair in pairs {
            sub.get_subsurface(&pair[1], &pair[0], &qh, ());
        }
    }
}

delegate_noop!(App: WlSubcompositor);
delegate_noop!(App: WlSubsurface);
