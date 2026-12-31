//! The life of a window of tiling through `kit::wm::book` (slice WM1):
//! the book decides which windows are tiling's, tiling settles its
//! proposals and keeps where and how the windows show.

use crate::{NAME, Tiling, commands::GROUP, wm};
use chora_kit::wm::{Book, Change, Created, Origin, Phase, Why};
use chora_scene::{Event, ipc::ClientError};

use serde_json::Value;

/// The book of tiling: its windows carry groups `tw-`, and its meta keys
/// of before the versioned key stay its own.
pub(crate) fn book(filters: bool) -> Book {
    Book::new(NAME, filters)
        .with_groups(GROUP)
        .with_legacy(wm::legacy_key)
}

impl Tiling {
    /// An event of the life of a window: the outputs go to the model of
    /// tiling, then the book decides, and tiling settles and lays out.
    pub(crate) fn lifecycle(&mut self, event: &Event) -> Result<(), ClientError> {
        let current = self.wm.current_output();
        match event {
            Event::OutputChanged { output } => self.take_area(output),
            Event::OutputRemoved { name } => {
                self.bar_room.forget(name);
                self.wm.remove_output(name);
            }
            _ => {}
        }
        if let Event::NodeRequested {
            node, action, args, ..
        } = event
        {
            let hidden = args
                .get("opacity")
                .and_then(Value::as_f64)
                .map(|o| o <= 0.0);
            if action == "update" && hidden.is_some_and(|hidden| self.wm.vanish(node, hidden)) {
                self.focus.take();
            }
        }
        let changes = self.book.apply(event);
        self.settle(changes)?;
        self.float_dialog(event);
        self.bring_home(event);
        self.relayout()?;
        if matches!(event, Event::OutputChanged { .. }) && self.wm.current_output() != current {
            return self.place_sheets();
        }
        Ok(())
    }

    /// A new window that a window of tiling opened as its child, as the
    /// one that asks for a file, floats over it: it would take the place of
    /// what it asks about. One that cannot change its size floats as well,
    /// as it cannot fill a tile.
    fn float_dialog(&mut self, event: &Event) {
        let Some(new) = Created::of(event).filter(|new| self.wm.has(&new.surface)) else {
            return;
        };
        if let Some(parent) = new.parent.filter(|p| self.wm.has(p)) {
            self.wm.float_over(&new.surface, &parent);
        } else if new.fixed {
            self.wm.float_fixed(&new.surface);
        }
    }

    /// Takes in the size, the parent and whether the size is `fixed`, as the
    /// core tells them of a window.
    /// True when a window that does not tile must move.
    pub(crate) fn sized(
        &mut self,
        surface: &str,
        size: [i32; 2],
        parent: Option<&str>,
        fixed: bool,
    ) -> bool {
        let moves = self.float_new(surface, parent, fixed) | self.wm.set_size(surface, size);
        self.settle_size(surface, false);
        moves
    }

    /// The size that a window answered with counts as the one that it was
    /// asked for: asked for it again it would go back and forth between two
    /// sizes that are on the way.
    pub(crate) fn settle_size(&mut self, surface: &str, by_hand: bool) {
        let settled = self.wm.settled(surface, by_hand);
        if let (Some(size), Some(sent)) = (settled, self.sent.get_mut(surface)) {
            sent.size = Some(size);
        }
    }

    /// A window that gets its parent before it shows for the first time
    /// floats as well: the desktop portal names the window that asks right
    /// after the first commit, and GTK tells the bounds of a size with the
    /// first picture. One that shows already stays where the person has it.
    fn float_new(&mut self, surface: &str, parent: Option<&str>, fixed: bool) -> bool {
        let shows = |[w, h]: [i32; 2]| w > 0 && h > 0;
        if self.wm.committed(surface).is_some_and(shows) {
            return false;
        }
        let tiles = self.wm.floats(surface) == Some(false);
        match parent.filter(|parent| self.wm.has(parent)) {
            Some(parent) if tiles => self.wm.float_over(surface, parent),
            Some(parent) => self.wm.opened_by(surface, parent),
            None if fixed => self.wm.float_fixed(surface),
            None => return false,
        }
        tiles
    }

    /// Does what the book says, in order. A detached window of tiling
    /// leaves only the model: tiling adopts it anew in the same frame. A
    /// window given in while a window or the desktop of another look holds
    /// the keyboard comes without it ([`Focus::takes_given`], D119).
    ///
    /// [`Focus::takes_given`]: chora_kit::wm::focus::Focus::takes_given
    pub(crate) fn settle(&mut self, changes: Vec<Change>) -> Result<(), ClientError> {
        for change in changes {
            match change {
                Change::Adopt { id, origin } => {
                    let keys =
                        origin != Origin::Given || self.focus.takes_given(NAME, |s| self.wm.has(s));
                    let adopted = self.adopt(&id)?;
                    if adopted && !keys {
                        self.focus.lose();
                    }
                    let next = if adopted {
                        self.book.confirm_keys(&id, keys)
                    } else {
                        self.book.refused(&id)
                    };
                    self.settle(next)?;
                }
                Change::Forget {
                    id,
                    why: Why::Detached,
                } => self.wm.remove_window(&id),
                Change::Forget { id, why } => self.forget_window(&id, &why),
                Change::Phase { id, phase } => self.tell_phase(&id, phase)?,
                Change::Apply(commands) => self.apply(commands)?,
            }
        }
        Ok(())
    }

    /// Emits `tiling.window` for a phase, with the rect of the window
    /// where tiling placed it. A refused emit only logs.
    fn tell_phase(&mut self, id: &str, phase: Phase) -> Result<(), ClientError> {
        let placed = self.sent.get(id);
        let rect = placed.and_then(|p| {
            let [x, y] = p.at?;
            Some([x, y, p.frame[0], p.frame[1]].map(f64::from))
        });
        let emit = self.book.phase_event(id, phase, rect);
        match self.rt.conn.call::<_, Value>("events.emit", emit) {
            Err(ClientError::Rpc(err)) => {
                crate::log::log_warn!("chora-tiling: tiling.window: {err}");
                Ok(())
            }
            done => done.map(drop),
        }
    }
}

#[cfg(test)]
#[path = "lifecycle_tests.rs"]
mod tests;
