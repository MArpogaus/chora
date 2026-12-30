//! The popups of the windows in a clip: which group they leave, so that a
//! menu shows past the edge of its window.

use crate::{Node, NodeKind, Transform};

use super::Placed;

/// A clip that the popups of the windows in it leave.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Freed<'a> {
    /// The id of the group with the clip.
    pub from: &'a str,
    /// How many of the clips of a node in it are outside the group and
    /// still cut the popups.
    pub outer: usize,
    /// Whether the popups of the node itself leave the clip: a node between
    /// them that draws its content as one picture keeps them.
    pub leaves: bool,
}

impl Placed<'_> {
    /// Whether the popups of the windows below the node show in front of
    /// it, outside its clip.
    #[must_use]
    pub fn frees_popups(&self) -> bool {
        self.freed.is_some_and(|f| f.from == self.node.id)
    }
}

impl Node {
    /// The clip that the popups of the node leave, from that of its parent,
    /// its place in the list and the number of clips above it. A node that
    /// draws its content as one picture keeps the popups in it, except a
    /// group that only clips.
    ///
    /// A node with no window and no children, as each text and each rect,
    /// has no popups: it takes the value of its parent unread, since a
    /// scene has thousands of them in each frame.
    pub(super) fn freed<'a>(
        &'a self,
        parent: Option<Freed<'a>>,
        transform: &Transform,
        outer: usize,
    ) -> Option<Freed<'a>> {
        let holds = self.kind == NodeKind::Surface || !self.children.is_empty();
        if !holds && !self.is_layer() {
            return parent;
        }
        let props = &self.props;
        let clips = self.kind == NodeKind::Group
            && props.clip.is_some()
            && props.mesh.is_none()
            && props.effects.is_empty();
        if !transform.is_plain() || self.is_context() || (self.is_layer() && !clips) {
            return parent.map(|p| Freed { leaves: false, ..p });
        }
        let own = self.is_layer().then_some(Freed {
            from: &self.id,
            outer,
            leaves: true,
        });
        parent.filter(|p| p.leaves).or(own).or(parent)
    }
}
