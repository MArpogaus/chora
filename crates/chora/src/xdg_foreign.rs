//! `xdg-foreign`: a program exports a window under a handle, and another
//! one, as the desktop portal, opens a dialog of it with that handle.
//!
//! The core answers the protocol itself. Smithay checks a parent while it
//! holds the lock of the child, so a window that is its own parent stops
//! the core for ever.

use std::collections::HashMap;

use smithay::{
    reexports::{
        wayland_protocols::xdg::foreign::zv2::server::{
            zxdg_exported_v2::{self, ZxdgExportedV2},
            zxdg_exporter_v2::{self, ZxdgExporterV2},
            zxdg_imported_v2::{self, ZxdgImportedV2},
            zxdg_importer_v2::{self, ZxdgImporterV2},
        },
        wayland_server::{
            Client, DataInit, DisplayHandle, New, Resource, backend::ClientId,
            protocol::wl_surface::WlSurface,
        },
    },
    wayland::{
        Dispatch2, GlobalDispatch2,
        compositor::{get_role, with_states},
        shell::{
            is_valid_parent,
            xdg::{XDG_TOPLEVEL_ROLE, XdgToplevelSurfaceData},
        },
    },
};

use crate::state::State;

/// The windows that programs export, by their handles.
#[derive(Default)]
pub struct Exports(HashMap<String, Export>);

/// An exported window, who imported it, and the dialogs that got it as
/// their parent, each with the import that asked.
struct Export {
    window: WlSurface,
    imports: Vec<ZxdgImportedV2>,
    dialogs: Vec<(WlSurface, ZxdgImportedV2)>,
}

/// The data of both globals and of their objects without a handle.
struct Foreign;

/// The handle of an exported or an imported window.
struct Handle(String);

/// Creates the globals.
pub fn create_globals(dh: &DisplayHandle) {
    dh.create_global::<State, ZxdgExporterV2, _>(1, Foreign);
    dh.create_global::<State, ZxdgImporterV2, _>(1, Foreign);
}

/// Sets the parent of a dialog, or takes `old` back when it is still that.
/// Whether the parent is another one now.
fn set_parent(dialog: &WlSurface, parent: Option<&WlSurface>, old: Option<&WlSurface>) -> bool {
    with_states(dialog, |states| {
        let Some(data) = states.data_map.get::<XdgToplevelSurfaceData>() else {
            return false;
        };
        let mut role = data
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        let changes = role.parent.as_ref() != parent;
        let ours = old.is_none() || role.parent.as_ref() == old;
        if changes && ours {
            role.parent = parent.cloned();
        }
        changes && ours
    })
}

impl Export {
    /// Takes the window back as the parent of the dialogs of an import, or
    /// of all, and answers those dialogs.
    fn leave(&mut self, import: Option<&ZxdgImportedV2>) -> Vec<WlSurface> {
        let window = &self.window;
        (self.dialogs)
            .extract_if(.., |(_, by)| import.is_none_or(|import| import == by))
            .map(|(dialog, _)| dialog)
            .filter(|dialog| set_parent(dialog, None, Some(window)))
            .collect()
    }
}

impl State {
    /// An unguessable name for an exported window, made as the activation
    /// tokens are.
    fn new_handle(&mut self) -> String {
        let (token, _) = self.activation_state.create_external_token(None);
        let token = token.clone();
        self.activation_state.remove_token(&token);
        token.into()
    }

    /// Tells the plugins the new parent of a dialog.
    fn tell_parent(&mut self, dialog: &WlSurface) {
        let toplevels = self.xdg_shell_state.toplevel_surfaces().iter();
        let toplevel = toplevels.into_iter().find(|t| t.wl_surface() == dialog);
        if let Some(toplevel) = toplevel.cloned() {
            self.surface_changed(&toplevel);
        }
    }
}

impl GlobalDispatch2<ZxdgExporterV2, State> for Foreign {
    fn bind(
        &self,
        _: &mut State,
        _: &DisplayHandle,
        _: &Client,
        exporter: New<ZxdgExporterV2>,
        data_init: &mut DataInit<'_, State>,
    ) {
        data_init.init(exporter, Self);
    }
}

impl GlobalDispatch2<ZxdgImporterV2, State> for Foreign {
    fn bind(
        &self,
        _: &mut State,
        _: &DisplayHandle,
        _: &Client,
        importer: New<ZxdgImporterV2>,
        data_init: &mut DataInit<'_, State>,
    ) {
        data_init.init(importer, Self);
    }

    /// The portal, which imports, runs outside of the sandbox of the
    /// program that exports.
    fn can_view(&self, client: &Client) -> bool {
        crate::security::unrestricted(client)
    }
}

impl Dispatch2<ZxdgExporterV2, State> for Foreign {
    fn request(
        &self,
        state: &mut State,
        _: &Client,
        exporter: &ZxdgExporterV2,
        request: zxdg_exporter_v2::Request,
        _: &DisplayHandle,
        data_init: &mut DataInit<'_, State>,
    ) {
        let zxdg_exporter_v2::Request::ExportToplevel { id, surface } = request else {
            return;
        };
        if get_role(&surface) != Some(XDG_TOPLEVEL_ROLE) {
            let error = zxdg_exporter_v2::Error::InvalidSurface;
            exporter.post_error(error, "only a toplevel can be exported");
            return;
        }
        let handle = state.new_handle();
        let shown = data_init.init(id, Handle(handle.clone()));
        shown.handle(handle.clone());
        let export = Export {
            window: surface,
            imports: Vec::new(),
            dialogs: Vec::new(),
        };
        state.exports.0.insert(handle, export);
    }
}

impl Dispatch2<ZxdgExportedV2, State> for Handle {
    fn request(
        &self,
        _: &mut State,
        _: &Client,
        _: &ZxdgExportedV2,
        _: zxdg_exported_v2::Request,
        _: &DisplayHandle,
        _: &mut DataInit<'_, State>,
    ) {
    }

    fn destroyed(&self, state: &mut State, _: ClientId, _: &ZxdgExportedV2) {
        if let Some(mut export) = state.exports.0.remove(&self.0) {
            for import in &export.imports {
                import.destroyed();
            }
            for dialog in export.leave(None) {
                state.tell_parent(&dialog);
            }
        }
    }
}

impl Dispatch2<ZxdgImporterV2, State> for Foreign {
    fn request(
        &self,
        state: &mut State,
        _: &Client,
        _: &ZxdgImporterV2,
        request: zxdg_importer_v2::Request,
        _: &DisplayHandle,
        data_init: &mut DataInit<'_, State>,
    ) {
        let zxdg_importer_v2::Request::ImportToplevel { id, handle } = request else {
            return;
        };
        let imported = data_init.init(id, Handle(handle.clone()));
        match state.exports.0.get_mut(&handle) {
            Some(export) => export.imports.push(imported),
            None => imported.destroyed(),
        }
    }
}

impl Dispatch2<ZxdgImportedV2, State> for Handle {
    /// The check of the parent takes the lock of each window on the way
    /// up, so the core holds none meanwhile, and a window that would be
    /// its own parent never gets there.
    fn request(
        &self,
        state: &mut State,
        _: &Client,
        import: &ZxdgImportedV2,
        request: zxdg_imported_v2::Request,
        _: &DisplayHandle,
        _: &mut DataInit<'_, State>,
    ) {
        let zxdg_imported_v2::Request::SetParentOf { surface: dialog } = request else {
            return;
        };
        let Some(export) = state.exports.0.get_mut(&self.0) else {
            return;
        };
        if dialog == export.window || !is_valid_parent(&dialog, &export.window) {
            let error = zxdg_imported_v2::Error::InvalidSurface;
            import.post_error(error, "a window cannot be above itself");
            return;
        }
        let changed = set_parent(&dialog, Some(&export.window), None);
        export.dialogs.retain(|(known, _)| *known != dialog);
        export.dialogs.push((dialog.clone(), import.clone()));
        if changed {
            state.tell_parent(&dialog);
        }
    }

    fn destroyed(&self, state: &mut State, _: ClientId, import: &ZxdgImportedV2) {
        if let Some(export) = state.exports.0.get_mut(&self.0) {
            export.imports.retain(|known| known != import);
            for dialog in export.leave(Some(import)) {
                state.tell_parent(&dialog);
            }
        }
    }
}

#[cfg(test)]
mod tests;
