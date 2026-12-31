//! Limits for the trees of surfaces that a client builds. The core walks
//! these trees at each request, commit and frame, so a ring would never let
//! it out, and a tree of thousands of levels would hold it for longer than
//! the watchdog waits. One client could end the session of all.

use std::sync::atomic::Ordering;

use smithay::{
    reexports::{
        wayland_protocols::xdg::shell::server::xdg_wm_base,
        wayland_server::{
            Client, Resource, backend::protocol::ProtocolError, protocol::wl_surface::WlSurface,
        },
    },
    wayland::{
        compositor::{get_children, get_parent, with_states},
        shell::xdg::{PopupSurface, XdgPopupSurfaceData},
    },
};

use crate::{client::ClientState, state::State};

/// The popups of one client at a time, nested or not. Menus and their
/// submenus come to a dozen.
const POPUPS: usize = 128;

/// The levels of subsurfaces below a surface. Browsers and video players
/// come to three or four.
const SUBSURFACES: usize = 64;

/// `wl_display.error.implementation`, which the server library names nowhere.
const WL_DISPLAY_IMPLEMENTATION: u32 = 3;

impl State {
    /// Whether the core takes a new popup. One whose parents lead back to
    /// itself ends its client, as the protocol wants for an invalid parent;
    /// one too many closes at once.
    pub fn takes_popup(&self, popup: &PopupSurface) -> bool {
        let surface = popup.wl_surface();
        if in_ring(surface) {
            set_popup_parent(surface, None);
            let error = xdg_wm_base::Error::InvalidPopupParent;
            (popup.xdg_popup()).post_error(error, "a popup is its own ancestor");
            return false;
        }
        let client = surface.client();
        let own = (self.xdg_shell_state.popup_surfaces().iter())
            .filter(|other| other.wl_surface().client() == client);
        let fits = own.count() <= POPUPS;
        if !fits {
            tell_flood(client.as_ref());
            popup.send_popup_done();
        }
        fits
    }

    /// Ends a client whose new subsurface makes a tree of too many levels.
    pub fn check_subsurface(&self, surface: &WlSurface, parent: &WlSurface) {
        let above = std::iter::successors(Some(parent.clone()), get_parent);
        let above = above.take(SUBSURFACES + 1).count();
        if above + levels_below(surface, SUBSURFACES) <= SUBSURFACES {
            return;
        }
        tracing::warn!(
            limit = SUBSURFACES,
            "a client nests its subsurfaces too deep"
        );
        if let Some(client) = surface.client() {
            let error = ProtocolError {
                code: WL_DISPLAY_IMPLEMENTATION,
                object_id: 1,
                object_interface: "wl_display".into(),
                message: "subsurfaces are nested too deep".into(),
            };
            client.kill(&self.display_handle, error);
        }
    }
}

/// Names a client with too many popups in the log, once.
fn tell_flood(client: Option<&Client>) {
    let data = client.and_then(|client| client.get_data::<ClientState>());
    if data.is_none_or(|data| !data.flooded.swap(true, Ordering::Relaxed)) {
        tracing::warn!(limit = POPUPS, "a client has too many popups");
    }
}

fn popup_parent(surface: &WlSurface) -> Option<WlSurface> {
    with_states(surface, |states| {
        let popup = states.data_map.get::<XdgPopupSurfaceData>()?;
        popup.lock().ok()?.parent.clone()
    })
}

fn set_popup_parent(surface: &WlSurface, parent: Option<WlSurface>) {
    with_states(surface, |states| {
        if let Some(popup) = states.data_map.get::<XdgPopupSurfaceData>()
            && let Ok(mut popup) = popup.lock()
        {
            popup.parent = parent;
        }
    });
}

/// Whether the parents of a new popup lead back to it. Each popup passes
/// here first, so no other ring exists that the walk could stay in.
fn in_ring(surface: &WlSurface) -> bool {
    std::iter::successors(popup_parent(surface), popup_parent).any(|parent| parent == *surface)
}

/// The levels of subsurfaces below a surface, itself among them, counted up
/// to one more than `most`.
fn levels_below(surface: &WlSurface, most: usize) -> usize {
    let mut level = vec![surface.clone()];
    let mut levels = 0;
    while !level.is_empty() && levels <= most {
        levels += 1;
        level = level.iter().flat_map(get_children).collect();
    }
    levels
}

#[cfg(test)]
mod tests {
    use super::{POPUPS, SUBSURFACES};
    use crate::testing::{Core, wayland::Wayland};

    /// The client that asks is gone, and another one still gets answers.
    fn ends_only(mut core: Core, mut hostile: Wayland) {
        let mut other = Wayland::connect(&mut core);
        assert!(hostile.closed(&mut core));
        other.toplevel(&mut core, "other");
    }

    #[test]
    fn a_ring_of_popups_ends_its_client_and_not_the_session() {
        for ring in [
            &[Some(0)][..],
            &[Some(1), Some(0)],
            &[Some(1), Some(2), Some(0)],
        ] {
            let mut core = Core::new();
            let mut hostile = Wayland::connect(&mut core);
            hostile.popups(ring);
            ends_only(core, hostile);
        }
    }

    /// Each popup lies in the one before it, the shape that costs most.
    #[test]
    fn one_popup_too_many_closes_at_once() {
        let mut core = Core::new();
        let mut client = Wayland::connect(&mut core);
        let parents: Vec<_> = (0..=POPUPS).map(|at| at.checked_sub(1)).collect();
        let popups = client.popups(&parents);
        client.roundtrip(&mut core);
        let closed = popups.iter().filter(|popup| client.popup_done(popup));
        assert_eq!(closed.count(), 1);
        assert!(client.popup_done(&popups[POPUPS]));
    }

    #[test]
    fn a_flood_of_popups_writes_one_line_for_its_client() {
        let log = crate::testing::logged(|| {
            let mut core = Core::new();
            let parents: Vec<_> = (0..=POPUPS + 20).map(|_| None).collect();
            for _ in 0..2 {
                let mut client = Wayland::connect(&mut core);
                client.popups(&parents);
                client.roundtrip(&mut core);
            }
        });
        assert_eq!(log.matches("too many popups").count(), 2, "{log}");
    }

    #[test]
    fn subsurfaces_nest_only_so_deep() {
        for upwards in [false, true] {
            let mut core = Core::new();
            let mut client = Wayland::connect(&mut core);
            client.nest_subsurfaces(SUBSURFACES, upwards);
            client.roundtrip(&mut core);
            let mut hostile = Wayland::connect(&mut core);
            hostile.nest_subsurfaces(SUBSURFACES + 1, upwards);
            ends_only(core, hostile);
        }
    }
}
