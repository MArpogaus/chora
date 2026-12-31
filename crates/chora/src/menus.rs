//! The menu that is open: the popup of a program that took the input, and
//! when the core closes it.

use smithay::{
    desktop::PopupUngrabStrategy, reexports::wayland_server::protocol::wl_surface::WlSurface,
};

use crate::state::{State, popup_grabbed};

impl State {
    /// Closes the menus of a window when the focus moves on, to another
    /// surface or to none: the keys go where the focus shows. The menu of
    /// a layer surface, such as a bar, stays when no surface is next.
    pub(crate) fn leave_menu(&mut self, next: Option<&str>) {
        let Some(root) = self.menu_root() else {
            return;
        };
        let stays = match next {
            Some(next) => self.surface_id(&root).as_deref() == Some(next),
            None => self.is_layer_surface(&root),
        };
        if !stays {
            self.close_menu();
        }
    }

    /// Closes the open menu and ends its grab of the keyboard.
    pub(crate) fn close_menu(&mut self) {
        self.close_grabbed_popups();
        let keyboard = self.keyboard();
        if popup_grabbed(&keyboard) {
            keyboard.unset_grab(self);
        }
    }

    /// The window or the layer surface of the open menu that took the
    /// input, also when an input method ended its grab of the keyboard.
    pub(crate) fn menu_root(&self) -> Option<WlSurface> {
        let menu = self.popup_grab.as_ref().filter(|menu| !menu.has_ended())?;
        menu.keyboard_grab_start_data().focus.clone()
    }

    /// Closes the popups that hold the input, before their grab ends. A
    /// popup that only lost its grab stays the topmost one for the
    /// protocol, and the next menu of another program is then an error
    /// that ends that program.
    pub(crate) fn close_grabbed_popups(&mut self) {
        if let Some(mut grab) = self.popup_grab.take() {
            grab.ungrab(PopupUngrabStrategy::All);
        }
    }
}
