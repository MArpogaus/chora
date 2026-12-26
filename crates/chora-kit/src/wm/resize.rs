//! A window that the pointer resizes: which edges move, which size the
//! client is asked for, and where its commit leaves the window. A client
//! commits a size of its own, as a terminal whole cells, so the window is
//! placed by what it commits and never by what it was asked for.

/// A frame: x, y, width and height in the scene.
pub type Rect = [i32; 4];

/// The edges of a window that move with the pointer.
#[allow(clippy::struct_excessive_bools, reason = "four edges")]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Edges {
    /// The left edge.
    pub left: bool,
    /// The right edge.
    pub right: bool,
    /// The top edge.
    pub top: bool,
    /// The bottom edge.
    pub bottom: bool,
}

impl Edges {
    /// The two edges of the corner that is nearest to a point.
    #[must_use]
    pub fn nearest([x, y, w, h]: Rect, [px, py]: [f64; 2]) -> Self {
        let left = px < f64::from(x) + f64::from(w) / 2.0;
        let top = py < f64::from(y) + f64::from(h) / 2.0;
        Self {
            left,
            right: !left,
            top,
            bottom: !top,
        }
    }
}

/// A frame after its edges moved by a distance: the opposite edges stay,
/// and the frame keeps a smallest size.
#[must_use]
pub fn resized([x, y, w, h]: Rect, edges: Edges, [dx, dy]: [i32; 2], [mw, mh]: [i32; 2]) -> Rect {
    let (x, w) = edge([x, w], dx, [edges.left, edges.right], mw);
    let (y, h) = edge([y, h], dy, [edges.top, edges.bottom], mh);
    [x, y, w, h]
}

/// One axis of [`resized`]: the low edge moves with the far edge fixed,
/// or the high edge moves.
fn edge([pos, size]: [i32; 2], d: i32, [low, high]: [bool; 2], min: i32) -> (i32, i32) {
    if low {
        let new = (size - d).max(min);
        (pos + size - new, new)
    } else if high {
        (pos, (size + d).max(min))
    } else {
        (pos, size)
    }
}

/// The resize of one window, from the press until the client committed the
/// last size.
#[derive(Clone, Debug)]
pub struct Resize {
    /// The window.
    pub surface: String,
    edges: Edges,
    /// The pointer at the press.
    start: [f64; 2],
    /// The frame at the press.
    from: Rect,
    /// The last frame that the pointer wanted. The core reports the
    /// pointer again after each transaction, also when it did not move.
    target: Rect,
    /// The target was not asked for yet.
    due: bool,
    /// The last client size that was asked for.
    asked: Option<[i32; 2]>,
    /// Where the last commit left the window: elsewhere means that
    /// something else moved it since.
    placed: Option<[i32; 2]>,
    /// The button went up; the last commit of the client may follow.
    released: bool,
}

impl Resize {
    /// The pointer pressed at `start` on a window with the frame `from`.
    #[must_use]
    pub fn new(surface: &str, edges: Edges, from: Rect, start: [f64; 2]) -> Self {
        Self {
            surface: surface.into(),
            edges,
            start,
            from,
            target: from,
            due: false,
            asked: None,
            placed: None,
            released: false,
        }
    }

    /// The pointer moved to `point`; `min` is the smallest frame.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "a rounded pointer delta in pixels"
    )]
    pub fn pull(&mut self, point: [f64; 2], min: [i32; 2]) {
        let delta = [0, 1].map(|axis| (point[axis] - self.start[axis]).round() as i32);
        let target = resized(self.from, self.edges, delta, min);
        self.due |= target != self.target;
        self.target = target;
    }

    /// The button went up.
    pub const fn release(&mut self) {
        self.released = true;
    }

    /// Whether the button is still down.
    #[must_use]
    pub const fn pulls(&self) -> bool {
        !self.released
    }

    /// Whether the client was not asked yet for what the pointer wants.
    #[must_use]
    pub const fn due(&self) -> bool {
        self.due
    }

    /// The frame that the pointer wants, once per change.
    pub fn take(&mut self) -> Option<Rect> {
        std::mem::take(&mut self.due).then_some(self.target)
    }

    /// Notes that the client is asked for a size. False when it was the
    /// last one asked for.
    pub fn ask(&mut self, size: [i32; 2]) -> bool {
        self.asked.replace(size) != Some(size)
    }

    /// Where a window at `at` goes after its client committed, so that the
    /// edges that the pointer does not move stay; `outer` is the size of its
    /// frame now. `None` when something else placed the window since the
    /// button went up: the resize is over.
    pub fn follow(&mut self, at: [i32; 2], outer: [i32; 2]) -> Option<[i32; 2]> {
        if self.released && self.placed.is_some_and(|placed| placed != at) {
            return None;
        }
        let [x, y, w, h] = self.from;
        let to = [
            if self.edges.left { x + w - outer[0] } else { x },
            if self.edges.top { y + h - outer[1] } else { y },
        ];
        self.placed = Some(to);
        Some(to)
    }

    /// Whether the commit of `size` was the last one of the resize. A
    /// client that rounds its size never commits the one asked for: its
    /// resize ends in [`Self::follow`].
    #[must_use]
    pub fn ends_with(&self, size: Option<[i32; 2]>) -> bool {
        self.released && (self.asked.is_none() || self.asked == size)
    }
}
