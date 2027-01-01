//! The life of a window of tiling through `kit::wm::book` (slice WM1):
//! the book decides which windows are tiling's, tiling settles its
//! proposals and keeps where and how the windows show.

use crate::{NAME, Tiling, commands::GROUP, wm};
use chora_kit::wm::{Book, Change, Created, Origin, Phase, Why};
use chora_scene::{Decoration, Event, ipc::ClientError};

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
        let mut free = Vec::new();
        match event {
            Event::OutputChanged { output } => {
                free = self.book.output_back(&output.name, &mut self.rt.conn)?;
                if !self.wm.outputs.iter().any(|o| o.name == output.name) {
                    self.meet_monitors()?;
                    self.bar_room.watch.comes(&output.name);
                }
                self.take_area(output);
            }
            Event::OutputRemoved { name } => {
                self.bar_room.forget(name);
                if self.wm.outputs.iter().any(|output| output.name == *name) {
                    self.renew_bar();
                }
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
        let in_use = self.focus.core().is_some() || self.starts.in_use();
        let lost = self.focus.lost;
        let changes = self.book.apply(event);
        self.settle(changes)?;
        self.float_dialog(event);
        if let Some(late) = self.bring_home(event).filter(|_| in_use) {
            let process = Created::of(event).and_then(|new| new.pid);
            self.wm.waits(&late, process);
            if lost {
                self.focus.lose();
            }
        }
        self.relayout()?;
        for event in &free {
            self.lifecycle(event)?;
        }
        if matches!(event, Event::OutputChanged { .. }) && self.wm.current_output() != current {
            return self.redraw_sheets();
        }
        Ok(())
    }

    /// Knows a monitor again that comes back on another connector.
    pub(crate) fn meet_monitors(&mut self) -> Result<(), ClientError> {
        let outputs = self.rt.listed_outputs()?;
        self.wm.meet_monitors(&outputs);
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
            self.wm.set_floating(&new.surface, true);
        }
    }

    /// Takes in what the core tells anew of a window: its size, who draws
    /// its title bar, its parent and whether its size is fixed. True when
    /// the windows must be placed again.
    pub(crate) fn told(&mut self, event: &Event) -> bool {
        let Event::SurfaceChanged {
            surface,
            size: Some(size),
            decoration,
            parent,
            fixed,
            ..
        } = event
        else {
            return false;
        };
        let titled = *decoration == Some(Decoration::Client);
        self.float_new(surface, parent.as_deref(), *fixed)
            | self.wm.set_size(surface, *size)
            | self.wm.set_titled(surface, titled)
            | self.held.contains_key(surface)
    }

    /// A window that gets its parent before it shows for the first time
    /// floats as well: the desktop portal names the window that asks right
    /// after the first commit, and GTK tells the bounds of a size with the
    /// first picture. One that shows already stays where the person has it.
    fn float_new(&mut self, surface: &str, parent: Option<&str>, fixed: bool) -> bool {
        let shows = |[w, h]: [i32; 2]| w > 0 && h > 0;
        let seen = self.wm.committed(surface).is_some_and(shows);
        if seen {
            return false;
        }
        let parent = parent.filter(|parent| self.wm.has(parent));
        if self.wm.floats(surface) != Some(false) {
            if let Some(parent) = parent {
                self.wm.opened_by(surface, parent);
            }
            return false;
        }
        match parent {
            Some(parent) => self.wm.float_over(surface, parent),
            None if fixed => self.wm.set_floating(surface, true),
            None => return false,
        }
        true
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
pub(crate) mod tests;
