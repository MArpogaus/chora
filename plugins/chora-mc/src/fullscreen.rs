//! The full screen: a window over its whole output, without the header, the
//! footer and the column of its page. A client that asks for it waits for a
//! configure that carries the state, and so does one that ends it.
//!
//! What a person or a helper calls into the column still shows there: the
//! chat, a question, the settings and the full key list. The window then
//! ends at the column and stays in the state.

use chora_scene::{Command, SurfaceRequest, ipc::ClientError};

use crate::{
    Mc, keys,
    region::{self, Region},
};

impl Mc {
    /// Whether the window of a page has the full screen.
    pub(crate) fn is_full(&self, name: &str) -> bool {
        (self.windows.get(name)).is_some_and(|surface| self.full.contains(surface))
    }

    /// Whether something that a person or a helper called stands in the
    /// column.
    fn column_called(&self) -> bool {
        let sheet = self.rows.is_some() || self.keys == keys::List::All;
        sheet || self.chat.open || self.asked.is_some()
    }

    /// Whether a region has a place on a page: a full screen leaves none but
    /// the column that something was called into.
    pub(crate) fn has_place(&self, region: Region, name: &str) -> bool {
        !self.is_full(name) || (region == Region::Right && self.column_called())
    }

    /// Whether what a person calls into the column has to bring it back: it
    /// is hidden, and not only away for a full screen.
    pub(crate) fn column_is_off(&self) -> bool {
        let page = self.main_page().filter(|name| self.is_full(name));
        page.map_or_else(
            || self.column_box().is_none(),
            |name| !self.shown(Region::Right, name),
        )
    }

    /// The box of the window of a page on the full screen: the output, up to the column
    /// `[left, ...]` while that shows.
    pub(crate) fn full_box(&self, name: &str, column: bool, [left, ..]: [f64; 4]) -> [f64; 4] {
        let size = self.home(name).map_or([0; 2], |o| o.size);
        let [w, h] = size.map(f64::from);
        let baseline = self.settings.value.scale.baseline;
        let end = if column { left - 2.0 * baseline } else { w };
        [0.0, 0.0, end.max(baseline), h]
    }

    /// The window of a page at its box, with the state that it has.
    pub(crate) fn window_at(&self, name: &str, surface: &str, at: [f64; 4]) -> [Command; 2] {
        region::place(surface, at, self.is_full(name))
    }

    /// A client asks for the full screen, or ends it: its window gets the
    /// answer at once, also on a page that does not show.
    pub(crate) fn requested(
        &mut self,
        surface: &str,
        request: SurfaceRequest,
    ) -> Result<(), ClientError> {
        let page = self.windows.iter().find(|(_, s)| *s == surface);
        let Some(name) = page.map(|(name, _)| name.clone()) else {
            return Ok(());
        };
        match request {
            SurfaceRequest::Fullscreen => self.full.insert(surface.into()),
            SurfaceRequest::Unfullscreen => self.full.remove(surface),
            _ => return Ok(()),
        };
        self.answer_full(&name)
    }

    /// Ends the full screen of the page `name`. Whether it had one.
    pub(crate) fn end_full(&mut self, name: &str) -> Result<bool, ClientError> {
        let surface = self.windows.get(name).cloned().unwrap_or_default();
        if !self.full.remove(&surface) {
            return Ok(false);
        }
        self.answer_full(name).map(|()| true)
    }

    /// Tells the window of a page its size and its state, and draws the
    /// regions that show beside it.
    fn answer_full(&mut self, name: &str) -> Result<(), ClientError> {
        let window = self.windows.get(name).zip(self.window_box(name));
        let commands = window.map(|(surface, at)| self.window_at(name, surface, at));
        self.apply(commands.into_iter().flatten().collect())?;
        self.render()
    }
}

#[cfg(test)]
mod tests;
