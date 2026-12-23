//! A window that goes to another window manager (D55): the give out as a
//! proposal of the book, the pass-on of a surface that the core reserved
//! for a look without outputs, and whether the receiver shows where the
//! window was ([`claims_over`], D119). A window given in is
//! [`super::Origin::Given`].

use chora_scene::{Command, GivenGrab, Node, ipc::RpcError};
use serde_json::Value;

use super::book::{Book, Change, Pending};
use crate::conn::Conn;

impl Book {
    /// Proposes to give an own window to the window manager `to`; false
    /// when the window is not the look's. The look sends the give, then
    /// answers [`Book::confirm`], which forgets the window, or
    /// [`Book::refused`], which keeps it.
    pub fn give(&mut self, id: &str, to: &str) -> bool {
        if !self.has(id) || to == self.name {
            return false;
        }
        self.pending.insert(id.into(), Pending::Give(to.into()));
        true
    }

    /// Hands an own window to the window manager `to` over `conn`, with
    /// the drag `grab`: the answer of `window.give`, and the changes that
    /// the look settles. A give that the core refuses keeps the window.
    ///
    /// # Errors
    ///
    /// `to` is the look itself, the window is not the look's, or the core
    /// refuses.
    pub fn hand(
        &mut self,
        conn: &mut Conn,
        id: &str,
        to: &str,
        grab: Option<GivenGrab>,
    ) -> Result<(Value, Vec<Change>), RpcError> {
        if to == self.name {
            let known = format!("{id} is with {to} already");
            return Err(RpcError::new(RpcError::INVALID_PARAMS, known));
        }
        if !self.give(id, to) {
            let unknown = format!("{} has no window {id}", self.name);
            return Err(RpcError::new(RpcError::REJECTED, unknown));
        }
        match conn.give_dragged(id, to, grab) {
            Ok(answer) => Ok((answer, self.confirm(id))),
            Err(err) => {
                self.refused(id);
                Err(err)
            }
        }
    }
}

/// Whether a claim of the window manager `to` overlaps `area`, a box in
/// scene coordinates, such as the output of a window that goes to `to`
/// (D119): a receiver on another output gets the window without the
/// keyboard, which stays with the look where the person is. A box that
/// only touches the edge does not overlap.
#[must_use]
pub fn claims_over<'a>(
    nodes: impl IntoIterator<Item = &'a Node>,
    to: &str,
    area: [f64; 4],
) -> bool {
    let [ax, ay, aw, ah] = area;
    nodes
        .into_iter()
        .filter(|n| n.owner.as_deref() == Some(to))
        .filter_map(|n| n.props.claim)
        .any(|[x, y, w, h]| x < ax + aw && ax < x + w && y < ay + ah && ay < y + h)
}

/// Passes a surface that the core reserved for the look `parent` on to
/// any window manager: the look takes it and lets it go at once, without
/// `to`.
#[must_use]
pub fn pass_on(surface: &str, parent: &str) -> Vec<Command> {
    vec![
        Command::Attach {
            surface: surface.into(),
            parent: parent.into(),
        },
        Command::Remove {
            id: surface.into(),
            to: None,
        },
    ]
}
