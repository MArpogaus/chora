//! The frame of XP around a window: its measures and its picture. The
//! caption is 26 pixels high in every frame, and all of it stands in from
//! the edge of the frame: 4 pixels in a window, 3 in a dialog, none in a
//! maximized window. The rows of the title bar and the lines of the edge
//! have the colours of Luna.

use std::fmt::Write as _;

use crate::{
    decoration::{Button, SHADOW},
    sheets,
    theme::{Picture, Rect, Theme},
};
use chora_draw::theme::Frame as Sliced;

/// The height of the caption, without the edge above it.
const CAPTION: i32 = 26;
/// The size of a button.
pub(crate) const BUTTON: i32 = 21;
/// The space between two buttons, and between them and the caption.
const GAP: i32 = 2;
/// How far a corner of the picture reaches along the title bar.
const CORNER: i32 = 16;
/// The pixels that each of the first rows loses at both ends, for the
/// round corners.
const CUT: [i32; 5] = [5, 3, 2, 1, 1];
/// The number of the rows of [`CUT`].
const CUT_ROWS: i32 = 5;
/// The row of a title bar of a window that the lower one of a dialog
/// leaves out.
const SPARE_ROW: usize = 14;

/// The kind of a frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Frame {
    /// A window that can change its size.
    Window,
    /// A dialog.
    Dialog,
    /// A window over the whole work area.
    Maximized,
}

impl Frame {
    /// The frame of a window.
    #[must_use]
    pub const fn of(maximized: bool) -> Self {
        if maximized {
            Self::Maximized
        } else {
            Self::Window
        }
    }

    /// The width of the left, right and bottom edges.
    #[must_use]
    pub const fn border(self) -> i32 {
        match self {
            Self::Window => 4,
            Self::Dialog => 3,
            Self::Maximized => 0,
        }
    }

    /// The frame in a text size, in percent.
    #[must_use]
    pub const fn sized(self, percent: i32) -> Sized {
        Sized {
            frame: self,
            percent,
        }
    }

    /// The height of the title bar, with the edge above it.
    #[must_use]
    pub const fn title(self) -> i32 {
        self.sized(100).title()
    }

    /// The width and height of the frame around a client.
    #[must_use]
    pub const fn outer(self, client: [i32; 2]) -> [i32; 2] {
        self.sized(100).outer(client)
    }

    /// The client size in a frame of a size.
    #[must_use]
    pub fn inner(self, outer: [i32; 2]) -> [i32; 2] {
        self.sized(100).inner(outer)
    }

    /// The place of the client in the frame.
    #[must_use]
    pub const fn client(self) -> [i32; 2] {
        self.sized(100).client()
    }

    /// The space between the edge of the frame and what stands in the
    /// caption.
    #[must_use]
    pub const fn margin(self) -> i32 {
        self.sized(100).margin()
    }

    /// The icon of the application in the title bar; a click on it opens
    /// the system menu.
    #[must_use]
    pub const fn icon(self) -> Rect {
        self.sized(100).icon()
    }

    /// The line of the title in the frame, `left` pixels from its edge and
    /// up to `right`: a pixel or two below the middle of the caption.
    #[must_use]
    pub const fn line(self, left: i32, right: i32) -> Rect {
        [left, self.border(), right - left, CAPTION]
    }

    /// The rectangle of a button in a frame of a width.
    #[must_use]
    pub const fn button(self, width: i32, button: Button) -> Rect {
        self.sized(100).button(width, button)
    }

    /// The frame with its shadow as one picture, with the insets for the
    /// `slice` of an image node.
    pub fn sliced(self, theme: &mut Theme, active: bool) -> Sliced {
        self.sized(100).sliced(theme, active)
    }

    /// The title bar of a maximized window as one column of pixels. Every
    /// row reaches to the bottom under the next ones, so that nothing
    /// shines through between two rows at a scale that is not whole.
    #[must_use]
    pub fn column(active: bool) -> Picture {
        let mut rows = String::new();
        for (y, colour) in (0..).zip(&Luna::of(active).rows[4..]) {
            bar(&mut rows, [0, y, 1, CAPTION - y], colour);
        }
        Picture::new(1, CAPTION).svg(rows)
    }

    /// The frame of an outer size as a picture, see [`Sized::picture`].
    #[must_use]
    pub fn picture(self, size: [i32; 2], active: bool) -> Picture {
        self.sized(100).picture(size, active)
    }
}

/// A frame in the text size of a person: the caption grows with what
/// stands in it, and the edges keep their width.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sized {
    frame: Frame,
    percent: i32,
}

impl Sized {
    /// A length of the caption in pixels.
    pub(crate) const fn pixels(self, length: i32) -> i32 {
        (length * self.percent + 50) / 100
    }

    /// The width of the left, right and bottom edges.
    #[must_use]
    pub const fn border(self) -> i32 {
        self.frame.border()
    }

    /// The height of the title bar, with the edge above it.
    #[must_use]
    pub const fn title(self) -> i32 {
        self.border() + self.pixels(CAPTION)
    }

    /// The width and height of the frame around a client.
    #[must_use]
    pub const fn outer(self, [w, h]: [i32; 2]) -> [i32; 2] {
        [w + 2 * self.border(), h + self.title() + self.border()]
    }

    /// The client size in a frame of a size.
    #[must_use]
    pub fn inner(self, [w, h]: [i32; 2]) -> [i32; 2] {
        let [edges, bars] = self.outer([0, 0]);
        [(w - edges).max(1), (h - bars).max(1)]
    }

    /// The place of the client in the frame.
    #[must_use]
    pub const fn client(self) -> [i32; 2] {
        [self.border(), self.title()]
    }

    /// The space between the edge of the frame and what stands in the
    /// caption.
    #[must_use]
    pub const fn margin(self) -> i32 {
        self.border() + self.pixels(GAP)
    }

    /// The icon of the application in the title bar.
    #[must_use]
    pub const fn icon(self) -> Rect {
        let side = self.pixels(16);
        [self.margin(), self.border() + self.pixels(3), side, side]
    }

    /// The rectangle of a button in a frame of a width.
    #[must_use]
    pub const fn button(self, width: i32, button: Button) -> Rect {
        let index = match button {
            Button::Close => 1,
            Button::Maximize => 2,
            Button::Minimize => 3,
        };
        let side = self.pixels(BUTTON);
        let left = width - self.border() - index * (side + self.pixels(GAP));
        [left, self.margin(), side, side]
    }

    /// The frame with its shadow as one picture, with the insets for the
    /// `slice` of an image node.
    pub fn sliced(self, theme: &mut Theme, active: bool) -> Sliced {
        let [end, top] = [SHADOW + CORNER, SHADOW + self.title()];
        let bottom = SHADOW + Frame::Window.border();
        let size = [2 * end + 1, top + 1 + bottom];
        let picture = Picture::new(size[0], size[1]).layers_of(
            self.picture(size.map(|side| side - 2 * SHADOW), active),
            [SHADOW, SHADOW],
        );
        Sliced {
            image: theme.render_flat(&picture),
            slice: [end, top, end, bottom].map(f64::from),
        }
    }

    /// Where a row of the title bar at its own size begins: the rows of
    /// the edge stay, those of the caption grow.
    const fn row(self, row: i32) -> i32 {
        let edge = self.border();
        if row <= edge {
            row
        } else {
            edge + self.pixels(row - edge)
        }
    }

    /// The frame of an outer size as a picture; its shadow lies outside. The
    /// frame of Exposé gives the shadow alone: it lies a pixel further in,
    /// so that its wider corners do not show.
    #[must_use]
    pub fn picture(self, [w, h]: [i32; 2], active: bool) -> Picture {
        let inactive = if active { "" } else { "-inactive" };
        Picture::new(w, h)
            .frame(
                sheets::DECORATION,
                &format!("decoration{inactive}"),
                [
                    1 - SHADOW,
                    1 - SHADOW,
                    w + 2 * SHADOW - 2,
                    h + 2 * SHADOW - 2,
                ],
            )
            .svg(self.lines([w, h], &Luna::of(active)))
    }

    /// The rows of the title bar, the edge beside and below it, and the
    /// shade of the title bar towards both ends.
    fn lines(self, [w, h]: [i32; 2], luna: &Luna) -> String {
        let (border, title) = (self.border(), self.title());
        let mut out = String::new();
        let rows = (luna.rows.iter().enumerate())
            .filter(|(row, _)| self.frame != Frame::Dialog || *row != SPARE_ROW);
        let cuts = CUT.into_iter().chain(std::iter::repeat(0));
        for ((y, (_, colour)), cut) in (0..).zip(rows).zip(cuts) {
            let (top, end) = (self.row(y), self.row(y + 1));
            bar(&mut out, [cut, top, w - 2 * cut, end - top], colour);
        }
        self.shade(&mut out, w, luna);
        for (y, cut) in (0..).zip(CUT) {
            bar(&mut out, [cut, y, 1, 1], luna.left[1]);
            bar(&mut out, [w - cut - 1, y, 1, 1], luna.right[2]);
        }
        let skip = usize::from(self.frame == Frame::Dialog);
        for (x, colour) in (0..).zip(&luna.left[skip..]) {
            bar(&mut out, [x, title, 1, h - title], colour);
        }
        for (x, colour) in (w - border..).zip(&luna.right[skip..]) {
            bar(&mut out, [x, title, 1, h - title], colour);
        }
        for (line, colour) in (0..).zip(&luna.bottom[skip..]) {
            let left = border - 1 - line;
            let y = h - border + line;
            bar(&mut out, [left, y, w - 2 * left, 1], colour);
        }
        out
    }

    /// The title bar is darker at both ends, below its light rows.
    fn shade(self, out: &mut String, w: i32, luna: &Luna) {
        let look = if luna.active { "active" } else { "inactive" };
        let (top, height) = (CUT_ROWS, self.title() - CUT_ROWS);
        let [edge, line, ..] = luna.left;
        let left = [(0.0, edge, 1.0), (0.35, line, 0.9), (1.0, line, 0.0)];
        fade(out, &format!("{look}-left"), [0, top, 8, height], left);
        let [.., line, edge] = luna.right;
        let right = [(0.0, line, 0.0), (0.8, line, 0.9), (1.0, edge, 1.0)];
        let ends = [w - CORNER, top, CORNER, height];
        fade(out, &format!("{look}-right"), ends, right);
    }
}

/// A rectangle that changes from one colour to the next, from the left.
/// Each stop has its place, its colour and its opacity.
fn fade(out: &mut String, id: &str, [x, y, w, h]: Rect, stops: [(f64, &str, f64); 3]) {
    let _ = write!(out, r#"<linearGradient id="{id}">"#);
    for (at, colour, opacity) in stops {
        let _ = write!(
            out,
            r#"<stop offset="{at}" stop-color="{colour}" stop-opacity="{opacity}"/>"#
        );
    }
    let _ = write!(
        out,
        r#"</linearGradient><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="url(#{id})"/>"#
    );
}

/// A rectangle of one colour.
fn bar(out: &mut String, [x, y, w, h]: Rect, colour: &str) {
    let _ = write!(
        out,
        r#"<rect x="{x}" y="{y}" width="{w}" height="{h}" fill="{colour}"/>"#
    );
}

/// The colours of a frame.
struct Luna {
    active: bool,
    /// The rows of the title bar of a window, from the top.
    rows: [&'static str; 30],
    /// The columns of the left edge, from the outside.
    left: [&'static str; 4],
    /// The columns of the right edge, from the inside.
    right: [&'static str; 4],
    /// The rows of the bottom edge, from the inside.
    bottom: [&'static str; 4],
}

impl Luna {
    const fn of(active: bool) -> Self {
        if active { Self::ACTIVE } else { Self::INACTIVE }
    }

    const ACTIVE: Self = Self {
        active: true,
        rows: [
            "#0058ee", "#3f97ff", "#2b90ff", "#0372ff", "#0365f1", "#005ce9", "#0058e6", "#0054e3",
            "#0054e3", "#0054e3", "#0055e5", "#0055e5", "#0055e5", "#0055e5", "#0055e5", "#0055ea",
            "#0055ea", "#0058ee", "#005bf2", "#005af5", "#0060f9", "#0164f9", "#026afe", "#026afe",
            "#026afe", "#026afe", "#0065fd", "#0060fc", "#004de3", "#0043cf",
        ],
        left: ["#0019cf", "#0831d9", "#166aee", "#0855dd"],
        right: ["#0048f1", "#003ddc", "#001da0", "#00138c"],
        bottom: ["#074fea", "#0441d8", "#001ea0", "#00138c"],
    };

    const INACTIVE: Self = Self {
        active: false,
        rows: [
            "#688de0", "#98b2e8", "#9db9eb", "#8aace7", "#7ea2e4", "#7b9de1", "#7a99e0", "#7996de",
            "#7996de", "#7996de", "#7a96df", "#7a96df", "#7a96df", "#7a96e0", "#7b97e0", "#7b99e1",
            "#7b99e1", "#7d9be3", "#7d9be3", "#7f9fe6", "#7fa2e6", "#80a5e7", "#81a7e8", "#82a9e9",
            "#82a9e9", "#81a7e8", "#80a5e7", "#7e9de5", "#7a93df", "#7a93df",
        ],
        left: ["#5b68cd", "#7480dc", "#758cdd", "#758cdc"],
        right: ["#7586dc", "#7587dd", "#6d74cd", "#4f53bc"],
        bottom: ["#7586dc", "#7587dd", "#6d74cd", "#4f53bc"],
    };
}
