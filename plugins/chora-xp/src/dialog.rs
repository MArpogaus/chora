//! XP's dialog windows and their Luna controls, drawn by the plugin: the
//! window frame of the theme with the title and the close button, and on
//! the face tabs, group boxes, check boxes, radio buttons, push buttons,
//! text and pictures. The colors and sizes follow XP's Date and Time and
//! Display Properties: Tahoma 8 pt, the face `#ECE9D8`, the white tab
//! page, group boxes in `#D0D0BF` and buttons of 73 by 21 pixels.
//!
//! A dialog shows a [`Page`]: one picture of everything that does not
//! react, and the controls, each an image node of its own, so that the
//! one under the pointer changes alone. Its owner builds the page from
//! its state and shows it again after each click.

mod focus;
mod slider;

pub use focus::{Stroke, around};
pub use slider::along;

use std::{fmt::Write as _, path::PathBuf};

use crate::{
    context::Entry,
    decoration::{self, Button, Frame, SHADOW},
    sheets,
    text::{Font, Text},
    theme::{Picture, Rect, Theme},
};
use chora_draw::theme::Layer;
use chora_kit::zoom;
use chora_scene::{Command, InputMode, NodeKind, PropsUpdate, text_meta};

/// The face of dialogs.
pub const FACE: &str = "#ECE9D8";
/// Black text.
pub const BLACK: [u8; 4] = [0, 0, 0, 255];
/// White, the text on a selection.
pub const WHITE: [u8; 4] = [255, 255, 255, 255];
/// The ground of a selection.
pub const BLUE: &str = "#316AC5";
/// The text of a disabled control.
pub const GRAY: [u8; 4] = [161, 161, 146, 255];
/// The caption of a group box.
const CAPTION: [u8; 4] = [0, 70, 213, 255];
/// The size of OK, Cancel and Apply; their face lies a pixel inside it.
pub const BUTTON: [i32; 2] = [75, 23];
/// The height of a tab; the selected one is 2 pixels higher.
const TAB_HEIGHT: i32 = 18;
/// The box of a check box or a radio button.
const BOX: i32 = 13;

/// What a control is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    /// A push button; the default one has a blue rim.
    Push {
        /// Enter would press it.
        default: bool,
    },
    /// A check box, checked or not.
    Check(bool),
    /// A radio button, chosen or not.
    Radio(bool),
    /// A tab, selected or not.
    Tab(bool),
    /// A picture of the owner that takes clicks, such as a calendar.
    Area(Picture),
    /// A picture that takes clicks and looks different under the pointer,
    /// such as a link: as it is, and under the pointer.
    Link([Picture; 2]),
    /// A slider that goes from left to right.
    Slider {
        /// The x of its thumb.
        thumb: i32,
        /// The number of ticks below it.
        ticks: i32,
    },
}

/// A control of a page.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Control {
    /// The name that a click reports.
    pub name: String,
    /// What it is.
    pub kind: Kind,
    /// The label.
    pub label: String,
    /// The rectangle in the client area.
    pub rect: Rect,
    /// A disabled control is gray and takes no click.
    pub enabled: bool,
}

impl Control {
    fn new(name: &str, kind: Kind, label: &str, rect: Rect) -> Self {
        Self {
            name: name.into(),
            kind,
            label: label.into(),
            rect,
            enabled: true,
        }
    }

    /// A push button of XP's size at a place.
    pub fn push(name: &str, label: &str, [x, y]: [i32; 2]) -> Self {
        Self::new(
            name,
            Kind::Push { default: false },
            label,
            [x, y, BUTTON[0], BUTTON[1]],
        )
    }

    /// As wide as XP draws a control whose label is long.
    pub fn wide(mut self, width: i32) -> Self {
        self.rect[2] = width;
        self
    }

    /// A check box with its label in a rectangle.
    pub fn check(name: &str, label: &str, rect: Rect, on: bool) -> Self {
        Self::new(name, Kind::Check(on), label, rect)
    }

    /// A radio button with its label in a rectangle.
    pub fn radio(name: &str, label: &str, rect: Rect, on: bool) -> Self {
        Self::new(name, Kind::Radio(on), label, rect)
    }

    /// A tab; [`tabs`] lays out a row of them.
    pub fn tab(name: &str, label: &str, rect: Rect, selected: bool) -> Self {
        Self::new(name, Kind::Tab(selected), label, rect)
    }

    /// A picture that takes clicks.
    pub fn area(name: &str, rect: Rect, picture: Picture) -> Self {
        Self::new(name, Kind::Area(picture), "", rect)
    }

    /// A picture that takes clicks, with its look under the pointer.
    pub fn link(name: &str, rect: Rect, looks: [Picture; 2]) -> Self {
        Self::new(name, Kind::Link(looks), "", rect)
    }

    /// The default button.
    pub fn default(mut self) -> Self {
        if let Kind::Push { default } = &mut self.kind {
            *default = true;
        }
        self
    }

    /// Enabled or disabled.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// Whether another control looks the same, wherever it is.
    fn looks_like(&self, other: &Self) -> bool {
        self.kind == other.kind
            && self.label == other.label
            && self.enabled == other.enabled
            && self.rect[2..] == other.rect[2..]
    }

    /// The rectangle of the dotted frame of the focus in the control, for a label of a width: inside a button, around the label
    /// of a check box, a radio button and a tab, along the edge of a picture.
    fn focus_frame(&self, label: i32) -> Rect {
        let [_, _, w, h] = self.rect;
        match self.kind {
            Kind::Push { .. } => [4, 4, w - 8, h - 8],
            Kind::Check(_) | Kind::Radio(_) => [BOX + 3, 1, (label + 4).min(w - BOX - 3), h - 2],
            Kind::Tab(_) => [3, 4, w - 6, TAB_HEIGHT - 5],
            Kind::Area(_) | Kind::Link(_) | Kind::Slider { .. } => [1, 1, w - 2, h - 2],
        }
    }

    /// The control under the pointer, down or not.
    /// The label of the selected tab sits 1 pixel higher.
    pub fn picture(&self, hovered: bool, down: bool) -> Picture {
        let [_, _, w, h] = self.rect;
        let hot = hovered && self.enabled;
        let color = if self.enabled { BLACK } else { GRAY };
        let picture = Picture::new(w, h);
        match &self.kind {
            Kind::Push { default } => {
                let look = match (self.enabled, hot && down, hot, *default) {
                    (false, ..) => Look::Disabled,
                    (true, true, ..) => Look::Down,
                    (true, false, true, _) => Look::Hot,
                    (true, false, false, true) => Look::Default,
                    (true, false, false, false) => Look::Normal,
                };
                picture
                    .layers_of(
                        Picture::new(w - 2, h - 2).svg(button_svg(w - 2, h - 2, look)),
                        [1, 1],
                    )
                    .text(Text::new(&self.label, Font::Ui, color, [0, 0, w, h]).centered())
            }
            Kind::Check(on) | Kind::Radio(on) => {
                let radio = matches!(self.kind, Kind::Radio(_));
                let look = match (self.enabled, hot && down, hot) {
                    (false, ..) => Look::Disabled,
                    (true, true, _) => Look::Down,
                    (true, false, true) => Look::Hot,
                    (true, false, false) => Look::Normal,
                };
                let y = (h - BOX) / 2;
                let svg = if radio {
                    radio_svg(y, *on, look)
                } else {
                    check_svg(y, *on, look)
                };
                picture.svg(svg).text(Text::new(
                    &self.label,
                    Font::Ui,
                    color,
                    [BOX + 5, 0, w - BOX - 5, h],
                ))
            }
            Kind::Tab(selected) => {
                let top = i32::from(*selected);
                picture.svg(tab_svg(w, h, *selected, hot)).text(
                    Text::new(&self.label, Font::Ui, BLACK, [0, top, w, TAB_HEIGHT]).centered(),
                )
            }
            Kind::Area(picture) => picture.clone(),
            Kind::Link(looks) => looks[usize::from(hot)].clone(),
            Kind::Slider { thumb, ticks } => {
                let look = match (self.enabled, hovered || down) {
                    (false, _) => slider::Thumb::Gray,
                    (true, true) => slider::Thumb::Hot,
                    (true, false) => slider::Thumb::Normal,
                };
                slider::picture([w, h], *thumb, *ticks, look)
            }
        }
    }
}

/// The look of a push button, check box or radio button.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Look {
    Normal,
    /// The default button.
    Default,
    /// Under the pointer.
    Hot,
    Down,
    Disabled,
}

/// What a page shows: one picture of the client area, and the controls.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// The face, the tab page, group boxes and text.
    pub body: Option<Picture>,
    /// The controls, the lowest first.
    pub controls: Vec<Control>,
}

/// A row of tabs from the left edge of a page at `x`, `y` the top of the
/// page: each as wide as its label and 12 pixels, 1 pixel apart, the
/// selected one 2 pixels larger on each side and on top.
///
/// The selected tab lies above its neighbors.
pub fn tabs(theme: &Theme, [x, y]: [i32; 2], labels: &[&str], selected: usize) -> Vec<Control> {
    let mut left = x + 2;
    let mut out = Vec::new();
    for (i, label) in labels.iter().enumerate() {
        let w = theme.text_pixels(label, Font::Ui) + 12;
        let rect = if i == selected {
            [left - 2, y - TAB_HEIGHT - 2, w + 4, TAB_HEIGHT + 3]
        } else {
            [left, y - TAB_HEIGHT, w, TAB_HEIGHT]
        };
        out.push(Control::tab(
            &format!("tab-{i}"),
            label,
            rect,
            i == selected,
        ));
        left += w + 1;
    }
    out.sort_by_key(|c| matches!(c.kind, Kind::Tab(true)));
    out
}

/// The face of a client area of a size.
pub fn face([w, h]: [i32; 2]) -> Picture {
    Picture::new(w, h).svg(format!(r#"<rect width="{w}" height="{h}" fill="{FACE}"/>"#))
}

/// The white page of the tabs: a gray border, a gradient to the bottom
/// and a shadow of 2 pixels at the right and the bottom. `rect` is the
/// border.
pub fn tab_page([x, y, w, h]: Rect) -> String {
    format!(
        r##"<defs><linearGradient id="page" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#FCFCFE"/><stop offset="1" stop-color="#F4F3EE"/></linearGradient></defs><rect x="{x}" y="{y}" width="{w}" height="{h}" fill="url(#page)"/><rect x="{a}" y="{b}" width="{c}" height="{d}" fill="none" stroke="#919B9C"/><path d="M{e} {f}v{h}M{x} {g}h{w}" stroke="#D0CEBF"/><path d="M{i} {j}v{h}M{k} {l}h{w}" stroke="#E3E0D0"/>"##,
        a = f64::from(x) + 0.5,
        b = f64::from(y) + 0.5,
        c = w - 1,
        d = h - 1,
        e = f64::from(x + w) + 0.5,
        f = y + 1,
        g = f64::from(y + h) + 0.5,
        i = f64::from(x + w) + 1.5,
        j = y + 2,
        k = x + 2,
        l = f64::from(y + h) + 1.5,
    )
}

/// A group box: a rounded line around a rectangle with the caption in
/// blue at its top left, which breaks the line.
///
/// The line runs through the middle of the caption.
#[allow(clippy::many_single_char_names, reason = "coordinates")]
pub fn group_box(theme: &Theme, picture: Picture, [x, y, w, h]: Rect, caption: &str) -> Picture {
    let width = theme.text_pixels(caption, Font::Ui);
    let top = f64::from(y + 6) + 0.5;
    let [l, r, b] = [
        f64::from(x) + 0.5,
        f64::from(x + w) - 0.5,
        f64::from(y + h) - 0.5,
    ];
    let gap_start = x + 6;
    let gap_end = gap_start + width + 4;
    let svg = format!(
        r##"<path d="M{gs} {top}H{l3}Q{l} {top} {l} {t3}V{b3}Q{l} {b} {l3} {b}H{r3}Q{r} {b} {r} {b3}V{t3}Q{r} {top} {r3} {top}H{ge}" fill="none" stroke="#D0D0BF"/>"##,
        gs = gap_start,
        ge = gap_end,
        l3 = l + 3.0,
        t3 = top + 3.0,
        b3 = b - 3.0,
        r3 = r - 3.0,
    );
    picture.svg(svg).text(Text::new(
        caption,
        Font::Ui,
        CAPTION,
        [gap_start + 2, y, width + 2, 13],
    ))
}

/// A line of black text, gray when disabled.
pub fn label(picture: Picture, text: &str, rect: Rect, enabled: bool) -> Picture {
    picture.text(Text::new(
        text,
        Font::Ui,
        if enabled { BLACK } else { GRAY },
        rect,
    ))
}

/// Lines of text below each other, 13 pixels apart, from a point and of a
/// width.
pub fn lines(mut picture: Picture, [x, y, width]: [i32; 3], lines: &[&str]) -> Picture {
    for (line, i) in lines.iter().zip(0..) {
        picture = label(picture, line, [x, y + i * 13, width, 13], true);
    }
    picture
}

/// The height of a text field of Luna.
pub const FIELD_HEIGHT: i32 = 21;
/// The distance from the left edge of a field to its text: the border
/// of 1 px and a padding of 3 px.
const FIELD_PAD: i32 = 4;

/// The text of a field in a rectangle, 3 px inside its border, on the
/// middle of its height, with `right` px kept free at the right edge for a
/// button.
pub fn field_text(text: &str, color: [u8; 4], [x, y, w, h]: Rect, right: i32) -> Text {
    Text::new(
        text,
        Font::Ui,
        color,
        [x + FIELD_PAD, y, w - FIELD_PAD - right, h],
    )
}

/// A field with XP's blue-gray border, white inside.
pub fn field([x, y, w, h]: Rect) -> String {
    format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" fill="#fff" stroke="#7F9DB9"/>"##,
        f64::from(x) + 0.5,
        f64::from(y) + 0.5,
        w - 1,
        h - 1
    )
}

/// The two arrow buttons of a spin box of a size.
pub fn spin([_, _, w, h]: Rect) -> Picture {
    Picture::new(w, h).svg(arrow_button([0, 0, w, h], true))
}

/// The blue button of a drop-down list or of a spin box, in a
/// rectangle: a down arrow, or arrows up and down.
#[allow(clippy::many_single_char_names, reason = "coordinates")]
pub fn arrow_button([x, y, w, h]: Rect, spin: bool) -> String {
    let mut svg = format!(
        r##"<defs><linearGradient id="ab{x}{y}" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#D8E4FD"/><stop offset="1" stop-color="#B2C8FA"/></linearGradient></defs><rect x="{}" y="{}" width="{}" height="{}" rx="1.5" fill="url(#ab{x}{y})" stroke="#BACCF4"/>"##,
        f64::from(x) + 0.5,
        f64::from(y) + 0.5,
        w - 1,
        h - 1
    );
    let cx = f64::from(x) + f64::from(w) / 2.0;
    let chevron = |svg: &mut String, cy: f64, up: bool| {
        let d = if up { -2.0 } else { 2.0 };
        let _ = write!(
            svg,
            r##"<path d="M{} {}L{cx} {}L{} {}" fill="none" stroke="#4D6185" stroke-width="2"/>"##,
            cx - 3.5,
            cy - d,
            cy + d,
            cx + 3.5,
            cy - d,
        );
    };
    let mid = f64::from(y) + f64::from(h) / 2.0;
    if spin {
        chevron(&mut svg, mid - 3.5, true);
        chevron(&mut svg, mid + 3.5, false);
    } else {
        chevron(&mut svg, mid, false);
    }
    svg
}

/// The buttons at the bottom of a dialog, in the order of the keys: OK,
/// Cancel and, for a dialog that has it, Apply, enabled or gray. The last
/// one ends at a place, the top right corner of the row.
pub fn footer([right, top]: [i32; 2], apply: Option<bool>) -> Vec<Control> {
    let count = if apply.is_some() { 3 } else { 2 };
    let at = |place: i32| [right + 6 - (count - place) * (BUTTON[0] + 6), top];
    let mut row = vec![
        Control::push("ok", "OK", at(0)).default(),
        Control::push("cancel", "Cancel", at(1)),
    ];
    row.extend(apply.map(|enabled| Control::push("apply", "Apply", at(2)).enabled(enabled)));
    row
}

/// The face of a push button of a size, enabled or gray, without its
/// label, for controls that draw their own, such as a color button.
pub fn push_face(w: i32, h: i32, enabled: bool) -> String {
    button_svg(
        w,
        h,
        if enabled {
            Look::Normal
        } else {
            Look::Disabled
        },
    )
}

/// The face of a default button of a size, without its label.
pub fn default_face(w: i32, h: i32) -> String {
    button_svg(w, h, Look::Default)
}

/// A drop-down list of a size with its text, gray when disabled.
///
/// XP pales the button of a disabled list.
pub fn combo([w, h]: [i32; 2], text: &str, enabled: bool) -> Picture {
    let color = if enabled { BLACK } else { GRAY };
    let mut picture = Picture::new(w, h)
        .svg(field([0, 0, w, h]))
        .svg(arrow_button([w - 18, 2, 16, h - 4], false));
    if !enabled {
        picture = picture.svg(format!(
            r##"<rect x="{}" y="2" width="16" height="{}" fill="#fff" fill-opacity="0.55"/>"##,
            w - 18,
            h - 4
        ));
    }
    picture.text(field_text(text, color, [0, 0, w, h], 20))
}

/// The width of a scroll bar.
pub const SCROLL: i32 = 17;

/// The lines that a click scrolls on a scroll bar, at a height `y` from
/// its top, with a `track` between the two arrows and the `grip` as
/// (top, size) in the track: one line at an arrow, a `page` in the track
/// beside the grip, nothing on the grip.
pub fn bar_click(y: i32, track: i32, (grip, size): (i32, i32), page: i64) -> i64 {
    let y = y - SCROLL;
    if y < 0 {
        -1
    } else if y >= track {
        1
    } else if y < grip {
        -page
    } else if y >= grip + size {
        page
    } else {
        0
    }
}

/// The farthest the view scrolls: what does not fit.
fn max_scroll(height: i32, view: i32) -> i32 {
    (height - view).max(0)
}

/// The thumb of a scroll bar in a track of a height, for a view of a
/// height over content of a height, scrolled by an offset: its top in
/// the track and its height, at least 8 pixels.
pub fn thumb(track: i32, view: i32, height: i32, offset: i32) -> (i32, i32) {
    let max = max_scroll(height, view);
    if max == 0 || track <= 0 {
        return (0, track.max(0));
    }
    let size = (i64::from(track) * i64::from(view) / i64::from(height.max(1))).max(8);
    let size = i32::try_from(size).unwrap_or(track).min(track);
    let top = i64::from(track - size) * i64::from(offset.clamp(0, max)) / i64::from(max);
    (i32::try_from(top).unwrap_or(0), size)
}

/// The parts of XP's Luna scroll bar in a rectangle: the arrows at the
/// ends, the pale track and the blue thumb, as pictures with their
/// rectangles in the bar.
pub fn scroll_bar([w, h]: [i32; 2], (top, size): (i32, i32)) -> [(Rect, Picture); 4] {
    let track = Picture::new(w, h - 2 * w).svg(format!(
        r##"<rect width="{w}" height="{}" fill="#FEFEFB"/><rect width="1" height="{}" fill="#F3F1EC"/>"##,
        h - 2 * w,
        h - 2 * w
    ));
    let arrow = |down: bool| {
        let mut svg = arrow_button([0, 0, w, w], false);
        if !down {
            svg = format!(
                r#"<g transform="rotate(180 {c} {c})">{svg}</g>"#,
                c = f64::from(w) / 2.0
            );
        }
        Picture::new(w, w).svg(svg)
    };
    let thumb = Picture::new(w, size).svg(thumb_svg(w, size));
    [
        ([0, w, w, h - 2 * w], track),
        ([0, w + top, w, size], thumb),
        ([0, 0, w, w], arrow(false)),
        ([0, h - w, w, w], arrow(true)),
    ]
}

/// The blue thumb with its grip of four lines in the middle.
fn thumb_svg(w: i32, h: i32) -> String {
    let mut svg = format!(
        r##"<defs><linearGradient id="t" x1="0" y1="0" x2="1" y2="0"><stop offset="0" stop-color="#C9DAFC"/><stop offset="1" stop-color="#B1C8FA"/></linearGradient></defs><rect x="0.5" y="0.5" width="{}" height="{}" rx="2" fill="url(#t)" stroke="#9CB6F2"/>"##,
        w - 1,
        h - 1
    );
    if h > 14 {
        let mid = h / 2 - 4;
        for i in 0..4 {
            let _ = write!(
                svg,
                r##"<rect x="5" y="{}" width="7" height="1" fill="#EEF4FE"/><rect x="6" y="{}" width="7" height="1" fill="#8CB0F8"/>"##,
                mid + 2 * i,
                mid + 2 * i + 1
            );
        }
    }
    svg
}

/// A sunken frame around a rectangle, as around a sample picture: dark
/// lines at the top and the left, light ones at the bottom and the right.
#[allow(clippy::many_single_char_names, reason = "coordinates")]
pub fn sunken([x, y, w, h]: Rect) -> String {
    let [l, t] = [f64::from(x) + 0.5, f64::from(y) + 0.5];
    let [r, b] = [f64::from(x + w) - 0.5, f64::from(y + h) - 0.5];
    format!(
        r##"<path d="M{l} {b}V{t}H{r}" fill="none" stroke="#ACA899"/><path d="M{} {}V{}H{}" fill="none" stroke="#716F64"/><path d="M{r} {t}V{b}H{l}" fill="none" stroke="#FFFFFF"/><path d="M{} {}V{}H{}" fill="none" stroke="#F1EFE2"/>"##,
        l + 1.0,
        b - 1.0,
        t + 1.0,
        r - 1.0,
        r - 1.0,
        t + 1.0,
        b - 1.0,
        l + 1.0,
    )
}

/// The dotted frame of the focus: every second pixel of a rectangle.
pub(crate) fn dotted([x, y, w, h]: Rect) -> String {
    format!(
        r##"<rect x="{}" y="{}" width="{}" height="{}" fill="none" stroke="#000" stroke-dasharray="1 1" stroke-dashoffset="0.5" shape-rendering="crispEdges"/>"##,
        f64::from(x) + 0.5,
        f64::from(y) + 0.5,
        w - 1,
        h - 1
    )
}

/// A Luna push button: a dark blue rounded border and a white face that
/// grows gray to the bottom; a blue rim for the default button, an
/// orange one under the pointer, a darker face when down and pale colors
/// when disabled.
fn button_svg(w: i32, h: i32, look: Look) -> String {
    let (border, stops) = match look {
        Look::Disabled => ("#C9C7BA", "#F5F4EA:0,#F5F4EA:1"),
        Look::Down => ("#003C74", "#E5E4DD:0,#E3E2DA:0.8,#F1F0EB:1"),
        _ => (
            "#003C74",
            "#FFFFFF:0,#F6F6F3:0.35,#F0F0EA:0.8,#ECEBE6:0.88,#E2DFD6:0.94,#D6D0C5:1",
        ),
    };
    let mut svg = gradient("face", stops, false);
    let [fw, fh] = [w - 1, h - 1];
    let _ = write!(
        svg,
        r#"<rect x="0.5" y="0.5" width="{fw}" height="{fh}" rx="3" fill="url(#face)" stroke="{border}"/>"#
    );
    let rim = match look {
        Look::Default => Some(["#CEE7FF", "#BCD4F6", "#89ADE4", "#6982EE", "#A0BEEC"]),
        Look::Hot => Some(["#FFF0CF", "#FDD889", "#F8B330", "#E59700", "#FBC761"]),
        _ => None,
    };
    if let Some([top1, top2, bottom2, bottom1, side]) = rim {
        let [iw, ih] = [w - 4, h - 4];
        let _ = write!(
            svg,
            r#"<rect x="2" y="2" width="{iw}" height="{ih}" fill="none" stroke="{side}" stroke-width="2"/><rect x="2" y="1" width="{iw}" height="1" fill="{top1}"/><rect x="2" y="2" width="{iw}" height="1" fill="{top2}"/><rect x="2" y="{b2}" width="{iw}" height="1" fill="{bottom2}"/><rect x="2" y="{b1}" width="{iw}" height="1" fill="{bottom1}"/>"#,
            b2 = h - 3,
            b1 = h - 2,
        );
    }
    svg
}

/// A check box at the left, `y` from the top: XP's green check in a box
/// with a dark blue border and a face that grows white to the bottom
/// right.
///
/// Seven columns of three pixels: the hook of XP's check.
fn check_svg(y: i32, on: bool, look: Look) -> String {
    let mut svg = box_face(y, look, false);
    if on {
        let color = if look == Look::Disabled {
            "#CAC8BB"
        } else {
            "#21A121"
        };
        for (i, top) in [2, 3, 4, 3, 2, 1, 0].into_iter().enumerate() {
            let _ = write!(
                svg,
                r#"<rect x="{}" y="{}" width="1" height="3" fill="{color}"/>"#,
                3 + i,
                y + 3 + top
            );
        }
    }
    svg
}

/// A radio button at the left, `y` from the top, with a green dot when
/// chosen.
fn radio_svg(y: i32, on: bool, look: Look) -> String {
    let mut svg = box_face(y, look, true);
    if on {
        let (light, dark) = if look == Look::Disabled {
            ("#E0DFD4", "#CAC8BB")
        } else {
            ("#55D551", "#1A891A")
        };
        let _ = write!(
            svg,
            r#"<defs><radialGradient id="dot" cx="0.4" cy="0.35" r="0.7"><stop offset="0" stop-color="{light}"/><stop offset="1" stop-color="{dark}"/></radialGradient></defs><circle cx="6.5" cy="{}" r="2.6" fill="url(#dot)"/>"#,
            f64::from(y) + 6.5
        );
    }
    svg
}

/// The box of a check box or the circle of a radio button.
fn box_face(y: i32, look: Look, round: bool) -> String {
    let (border, stops) = match look {
        Look::Disabled => ("#CAC8BB", "#FFFFFF:0,#FFFFFF:1"),
        Look::Down => ("#1C5180", "#B0B0A7:0,#E3E1D4:1"),
        _ => ("#1C5180", "#DCDCD7:0,#FFFFFF:1"),
    };
    let mut svg = gradient("box", stops, true);
    let shape = |stroke: &str, fill: &str, inset: f64, width: f64| {
        let side = f64::from(BOX) - 1.0 - 2.0 * inset;
        let at = 0.5 + inset;
        if round {
            format!(
                r#"<circle cx="6.5" cy="{}" r="{}" fill="{fill}" stroke="{stroke}" stroke-width="{width}"/>"#,
                f64::from(y) + 6.5,
                side / 2.0
            )
        } else {
            format!(
                r#"<rect x="{at}" y="{}" width="{side}" height="{side}" fill="{fill}" stroke="{stroke}" stroke-width="{width}"/>"#,
                f64::from(y) + at
            )
        }
    };
    svg += &shape(border, "url(#box)", 0.0, 1.0);
    if look == Look::Hot {
        svg += &gradient("hot", "#FFF0CF:0,#F8B330:1", true);
        svg += &shape("url(#hot)", "none", 1.5, 2.0);
    }
    svg
}

/// A tab: rounded at the top, white growing gray to the bottom; the
/// selected one is white with XP's orange line on top, as is a tab under
/// the pointer.
///
/// Without a bottom edge: the selected tab joins its page.
#[allow(clippy::many_single_char_names, reason = "coordinates")]
fn tab_svg(w: i32, h: i32, selected: bool, hot: bool) -> String {
    let stops = if selected {
        "#FCFCFE:0,#FCFCFE:1"
    } else {
        "#FFFFFF:0,#F3F3EF:0.6,#ECEBE6:1"
    };
    let mut svg = gradient("tab", stops, false);
    let bottom = if selected { h } else { h - 1 };
    let [l, r] = [0.5, f64::from(w) - 0.5];
    let t = 0.5;
    let _ = write!(
        svg,
        r##"<path d="M{l} {bottom}V{t2}Q{l} {t} {l2} {t}H{r2}Q{r} {t} {r} {t2}V{bottom}" fill="url(#tab)" stroke="#919B9C"/>"##,
        t2 = t + 2.0,
        l2 = l + 2.0,
        r2 = r - 2.0,
    );
    if selected || hot {
        let inner = w - 2;
        let _ = write!(
            svg,
            r##"<rect x="1" y="0" width="{inner}" height="1" fill="#E68B2C"/><rect x="0" y="1" width="{w}" height="2" fill="#FFC73C"/>"##,
        );
    }
    svg
}

/// A linear gradient from `"#color:offset,..."`, down or to the bottom
/// right.
fn gradient(id: &str, stops: &str, diagonal: bool) -> String {
    let (x2, y2) = if diagonal { (1, 1) } else { (0, 1) };
    let mut svg = format!(r#"<defs><linearGradient id="{id}" x1="0" y1="0" x2="{x2}" y2="{y2}">"#);
    for stop in stops.split(',') {
        let (color, offset) = stop.split_once(':').unwrap_or((stop, "0"));
        let _ = write!(svg, r#"<stop offset="{offset}" stop-color="{color}"/>"#);
    }
    svg + "</linearGradient></defs>"
}

/// What a click on a dialog asks the window manager to do; `T` is what only
/// this dialog asks.
#[derive(Clone, Debug, PartialEq)]
pub enum Click<T> {
    /// Show the page again.
    Redraw,
    /// Close without a change.
    Close,
    /// Open a drop-down list below a rectangle of the client area.
    List(Rect, Vec<Entry>),
    /// The dialog's own.
    Own(T),
}

/// What a click in a dialog did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Hit {
    /// The close button of the title bar.
    Close,
    /// A control, by name, and the point in it.
    Control(String, [i32; 2]),
    /// A key on a control that its owner draws, by name.
    Key(String, Stroke),
}

/// The nodes of a page in a group of their own: the body and one image
/// node per control, by its name. A dialog shows its page in one.
pub struct Content {
    /// The id of the group, and the first part of the ids of its nodes.
    prefix: String,
    /// The parent of the group.
    parent: String,
    /// The place of the group in its parent.
    offset: [i32; 2],
    page: Page,
    /// The control under the pointer, by name.
    hovered: Option<String>,
    /// The control that is down.
    down: Option<slider::Held>,
    /// The control that the keyboard works, by name.
    focus: Option<String>,
    /// Whether the frame of the focus shows.
    cues: bool,
}

impl Content {
    /// The content of a group `prefix` in a parent, at a place in it.
    pub fn new(prefix: &str, parent: &str, offset: [i32; 2]) -> Self {
        Self {
            prefix: prefix.into(),
            parent: parent.into(),
            offset,
            page: Page::default(),
            hovered: None,
            down: None,
            focus: None,
            cues: false,
        }
    }

    fn id(&self, part: &str) -> String {
        format!("{}-{part}", self.prefix)
    }

    /// The node of a control.
    fn node(&self, control: &Control) -> String {
        self.id(&format!("c-{}", control.name))
    }

    /// The page that shows.
    #[cfg(test)]
    pub fn page(&self) -> &Page {
        &self.page
    }

    /// Creates the group with the nodes of a page.
    /// A click on the face stays in the window.
    pub fn create(&mut self, theme: &mut Theme, page: Page) -> Vec<Command> {
        self.page = page;
        let mut commands = vec![Command::Create {
            id: self.prefix.clone(),
            kind: NodeKind::Group,
            parent: self.parent.clone(),
            props: PropsUpdate::at(self.offset),
        }];
        if let Some(body) = &self.page.body {
            commands.push(Command::Create {
                id: self.id("body"),
                kind: NodeKind::Image,
                parent: self.prefix.clone(),
                props: PropsUpdate {
                    image: Some(theme.render(body)),
                    meta: Some(spoken(body)),
                    input: Some(InputMode::Accept),
                    ..PropsUpdate::default()
                },
            });
        }
        for i in 0..self.page.controls.len() {
            commands.extend(self.create_control(theme, i));
        }
        commands
    }

    /// The nodes of a new control.
    fn create_control(&self, theme: &mut Theme, i: usize) -> [Command; 2] {
        let control = &self.page.controls[i];
        [
            Command::Create {
                id: self.node(control),
                kind: NodeKind::Image,
                parent: self.prefix.clone(),
                props: PropsUpdate {
                    input: Some(InputMode::Accept),
                    ..PropsUpdate::at([control.rect[0], control.rect[1]])
                },
            },
            self.control_look(theme, i),
        ]
    }

    /// Shows a page: only the parts that changed. The controls keep their
    /// nodes while their names stay the same. Else the whole group shows
    /// again.
    pub fn show(&mut self, theme: &mut Theme, page: Page) -> Vec<Command> {
        let names =
            |p: &Page| -> Vec<String> { p.controls.iter().map(|c| c.name.clone()).collect() };
        let same =
            names(&page) == names(&self.page) && page.body.is_some() == self.page.body.is_some();
        if !same {
            let mut commands = vec![Command::Remove {
                id: self.prefix.clone(),
                to: None,
            }];
            commands.extend(self.create(theme, page));
            return commands;
        }
        let old = std::mem::replace(&mut self.page, page);
        let mut commands = Vec::new();
        if old.body != self.page.body
            && let Some(body) = &self.page.body
        {
            commands.push(Command::Update {
                id: self.id("body"),
                props: PropsUpdate {
                    image: Some(theme.render(body)),
                    meta: Some(spoken(body)),
                    ..PropsUpdate::default()
                },
            });
        }
        commands.extend(self.control_changes(theme, &old.controls));
        commands
    }

    /// The controls that moved or changed since the old ones, of the same
    /// names.
    fn control_changes(&self, theme: &mut Theme, old: &[Control]) -> Vec<Command> {
        let mut commands = Vec::new();
        for (i, (was, control)) in old.iter().zip(&self.page.controls).enumerate() {
            if was.rect[..2] != control.rect[..2] {
                commands.push(Command::Update {
                    id: self.node(control),
                    props: PropsUpdate::at([control.rect[0], control.rect[1]]),
                });
            }
            if !was.looks_like(control) {
                commands.push(self.control_look(theme, i));
            }
        }
        commands
    }

    fn index(&self, node: &str) -> Option<usize> {
        let name = node.strip_prefix(&self.prefix)?.strip_prefix("-c-")?;
        self.page.controls.iter().position(|c| c.name == name)
    }

    fn control_look(&self, theme: &mut Theme, i: usize) -> Command {
        let control = &self.page.controls[i];
        let hovered = self.hovered.as_deref() == Some(control.name.as_str());
        let down = (self.down.as_ref()).is_some_and(|held| held.name == control.name);
        let mut picture = self.as_default(control).picture(hovered, down);
        if self.cues && self.focus.as_ref() == Some(&control.name) {
            let label = theme.text_pixels(&control.label, Font::Ui);
            picture = picture.svg(dotted(control.focus_frame(label)));
        }
        update(self.node(control), theme.render(&picture))
    }

    /// The name of the enabled control that a node shows.
    pub fn name_of(&self, node: &str) -> Option<String> {
        let control = &self.page.controls[self.index(node)?];
        control.enabled.then(|| control.name.clone())
    }

    fn relook(&self, theme: &mut Theme, name: &str) -> Vec<Command> {
        self.page
            .controls
            .iter()
            .position(|c| c.name == name)
            .map(|i| self.control_look(theme, i))
            .into_iter()
            .collect()
    }

    /// The pointer came onto a node or left it.
    pub fn hover(&mut self, theme: &mut Theme, node: &str, on: bool) -> Vec<Command> {
        let Some(name) = self.name_of(node) else {
            return Vec::new();
        };
        if on {
            self.hovered = Some(name.clone());
        } else if self.hovered.as_ref() == Some(&name) {
            self.hovered = None;
        }
        self.relook(theme, &name)
    }

    /// A press on a node at a point of the group: an enabled control goes
    /// down. `None` when the node is no such control.
    pub fn press(
        &mut self,
        theme: &mut Theme,
        node: &str,
        [x, y]: [i32; 2],
    ) -> Option<Vec<Command>> {
        let name = self.name_of(node)?;
        let control = &self.page.controls[self.index(node)?];
        let [left, top, ..] = control.rect;
        self.down = Some(slider::Held::new(control, [x - left, y - top]));
        Some(self.focus_on(theme, &name, false))
    }

    /// Where the thumb of the slider that is down goes for the pointer at a
    /// point of the group. `None` without one.
    pub fn slide(&self, [px, py]: [i32; 2]) -> Option<Hit> {
        let held = self.down.as_ref()?;
        let control = (self.page.controls.iter())
            .find(|c| c.name == held.name && matches!(c.kind, Kind::Slider { .. }))?;
        let [x, y, ..] = control.rect;
        Some(Hit::Control(
            held.name.clone(),
            [held.thumb(px - x), py - y],
        ))
    }

    /// The heights in the control `name` where the button went down and
    /// where the pointer at a point of the group is now. `None` while it is
    /// not down.
    fn pull(&self, name: &str, [_, y]: [i32; 2]) -> Option<[i32; 2]> {
        let held = self.down.as_ref().filter(|held| held.name == name)?;
        let control = self.page.controls.iter().find(|c| c.name == name)?;
        Some([held.at[1], y - control.rect[1]])
    }

    /// The release of the button at a point of the group: what was
    /// clicked, if the pointer is still on what went down.
    pub fn release(&mut self, theme: &mut Theme, point: [i32; 2]) -> (Vec<Command>, Option<Hit>) {
        let Some(slider::Held { name, .. }) = self.down.take() else {
            return (Vec::new(), None);
        };
        let commands = self.relook(theme, &name);
        let hit = self
            .page
            .controls
            .iter()
            .find(|c| c.name == name && !matches!(c.kind, Kind::Slider { .. }))
            .and_then(|c| {
                let [x, y, w, h] = c.rect;
                let [px, py] = [point[0] - x, point[1] - y];
                ((0..w).contains(&px) && (0..h).contains(&py))
                    .then(|| Hit::Control(name.clone(), [px, py]))
            });
        (commands, hit)
    }

    /// The control under the pointer.
    #[cfg(test)]
    pub fn hovered(&self) -> Option<&str> {
        self.hovered.as_deref()
    }
}

/// What is down in the frame of a dialog.
#[derive(Clone, Debug, PartialEq)]
enum Down {
    Close,
    /// The title bar: the pointer and the origin at the press.
    Title([f64; 2], [i32; 2]),
}

/// A dialog window in the scene, with the page it shows.
pub struct Dialog {
    /// The first part of the ids of its nodes.
    prefix: String,
    title: String,
    /// The icon before the title, which a window has and a dialog of XP
    /// has not.
    icon: Option<PathBuf>,
    /// The edges: those of a dialog or of a window.
    frame: Frame,
    /// The client area.
    size: [i32; 2],
    /// The top-left corner of the frame in scene coordinates.
    origin: [i32; 2],
    /// How many times its own size it shows: the text size of the person,
    /// or less where it would not fit.
    zoom: f64,
    content: Content,
    /// It has the keyboard: it is on top, and no window is active.
    active: bool,
    /// The pointer is on the close button.
    close_hot: bool,
    down: Option<Down>,
}

impl Dialog {
    /// A dialog with a client area of a size in the middle of a work area.
    /// `name` is unique among the dialogs.
    pub fn new(name: &str, title: &str, size: [i32; 2], area: Rect) -> Self {
        Self::framed((name, title, None), Frame::Dialog, size, area)
    }

    /// A window with an icon before its title, and with the client area and
    /// the place of [`Self::new`].
    pub fn window(
        name: &str,
        title: &str,
        icon: Option<PathBuf>,
        (size, area): ([i32; 2], Rect),
    ) -> Self {
        Self::framed((name, title, icon), Frame::Window, size, area)
    }

    fn framed(
        (name, title, icon): (&str, &str, Option<PathBuf>),
        frame: Frame,
        size: [i32; 2],
        [x, y, w, h]: Rect,
    ) -> Self {
        let [ow, oh] = frame.outer(size);
        let prefix = format!("xp-dlg-{name}");
        Self {
            content: Content::new(
                &format!("{prefix}-content"),
                &prefix,
                frame.client().map(|side| side + SHADOW),
            ),
            prefix,
            title: title.into(),
            icon,
            frame,
            size,
            origin: [x + (w - ow) / 2, (y + (h - oh) / 2).max(y)],
            zoom: 1.0,
            active: true,
            close_hot: false,
            down: None,
        }
    }

    /// Whether a node belongs to the dialog.
    pub fn owns(&self, node: &str) -> bool {
        node.strip_prefix(&self.prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('-'))
    }

    /// Whether any dialog owns a node.
    pub fn any_owns(node: &str) -> bool {
        node.starts_with("xp-dlg-")
    }

    fn id(&self, part: &str) -> String {
        format!("{}-{part}", self.prefix)
    }

    /// The point of the scene at a point of the client area.
    pub fn point(&self, [x, y]: [i32; 2]) -> [i32; 2] {
        let [left, top] = self.frame.client();
        let [x, y, ..] = zoom::pixels([x + left, y + top, 0, 0], self.zoom);
        [self.origin[0] + x, self.origin[1] + y]
    }

    /// Takes the text size of the person as far as it fits a work area. It
    /// moves only as much as it must to stay whole in the area.
    pub fn grow(&mut self, zoom: f64, area: Rect) {
        let room = [f64::from(area[2]), f64::from(area[3])];
        self.zoom = zoom::fitting(zoom, self.outer().map(f64::from), room);
        let [left, top, w, h] = area;
        let [x, y, width, height] = self.frame();
        self.origin = [
            x.min(left + w - width).max(left),
            y.min(top + h - height).max(top),
        ];
    }

    /// Takes the text size of the person before it opens, in the middle of
    /// a work area.
    pub fn open_at(&mut self, zoom: f64, area: Rect) {
        if zoom > 1.0 {
            self.grow(zoom, area);
            let ([x, y, w, h], [_, _, ow, oh]) = (area, self.frame());
            self.origin = [x + (w - ow) / 2, (y + (h - oh) / 2).max(y)];
        }
    }

    /// Shows a page in a client area of another size, whole in the work
    /// area `area` as far as it fits.
    pub fn resize(
        &mut self,
        theme: &mut Theme,
        size: [i32; 2],
        page: Page,
        (zoom, area): (f64, Rect),
    ) -> Vec<Command> {
        self.size = size;
        self.grow(zoom, area);
        let mut commands = vec![self.place()];
        commands.extend(self.frame_look(theme));
        commands.extend(self.show(theme, page));
        commands
    }

    /// The mesh of an effect on the dialog, from the pixels of the scene
    /// into the units of its group.
    pub fn bend(&self, commands: &mut [Command]) {
        zoom::bend(commands, &self.prefix, self.zoom);
    }

    /// The update that puts the dialog at its place, in its size.
    pub fn place(&self) -> Command {
        Command::Update {
            id: self.prefix.clone(),
            props: self.placed(),
        }
    }

    /// The place of the group, the corner of the shadow, and its size.
    fn placed(&self) -> PropsUpdate {
        let shadow = zoom::pixels([SHADOW, 0, 0, 0], self.zoom)[0];
        let corner = self.origin.map(|side| f64::from(side - shadow));
        PropsUpdate {
            transform: Some(zoom::at(corner, self.zoom)),
            ..PropsUpdate::default()
        }
    }

    /// The group of the dialog: raise it with a move to the end.
    pub fn group(&self) -> String {
        self.prefix.clone()
    }

    /// The top-left corner of the group in the scene, the corner of the
    /// shadow, and its size: the frame with its shadow, so that a layer of
    /// the group holds the whole dialog, as for the effects.
    pub fn layer(&self) -> ([f64; 2], [f64; 2]) {
        let shadow = zoom::pixels([SHADOW, 0, 0, 0], self.zoom)[0];
        let [x, y] = self.origin.map(|n| f64::from(n - shadow));
        let size = decoration::area(self.outer());
        ([x, y], size.map(|side| side * self.zoom))
    }

    /// Creates the frame, the title and the close button, and shows a
    /// page.
    pub fn create(&mut self, theme: &mut Theme, parent: &str, page: Page) -> Vec<Command> {
        let image = |part: &str, props: PropsUpdate| Command::Create {
            id: self.id(part),
            kind: NodeKind::Image,
            parent: self.prefix.clone(),
            props,
        };
        let mut commands = vec![
            Command::Create {
                id: self.prefix.clone(),
                kind: NodeKind::Group,
                parent: parent.into(),
                props: self.placed(),
            },
            image("frame", PropsUpdate::default()),
            image(
                "title",
                PropsUpdate {
                    input: Some(InputMode::Accept),
                    ..PropsUpdate::at(shadowed([self.frame.margin(), 0], 1))
                },
            ),
            image("close", PropsUpdate::default()),
        ];
        commands.extend(self.frame_look(theme));
        commands.extend(self.content.create(theme, page));
        commands
    }

    /// Shows a page: only the parts that changed when the controls stay
    /// the same, else the whole content again.
    pub fn show(&mut self, theme: &mut Theme, page: Page) -> Vec<Command> {
        self.content.show(theme, page)
    }

    /// Whether it looks active.
    #[cfg(test)]
    pub fn active(&self) -> bool {
        self.active
    }

    /// Takes the keyboard or loses it: the frame shows which one.
    pub fn set_active(&mut self, theme: &mut Theme, active: bool) -> Vec<Command> {
        if std::mem::replace(&mut self.active, active) == active {
            return Vec::new();
        }
        self.frame_look(theme).into()
    }

    /// The frame, the title and the close button as they look now.
    fn frame_look(&self, theme: &mut Theme) -> [Command; 3] {
        let [ow, oh] = self.outer();
        let frame = self.frame.sliced(theme, self.active);
        let width = self.frame.button(ow, Button::Close)[0] - 2 * self.frame.margin();
        let mut title = Picture::new(width, self.frame.title());
        let mut left = 0;
        if let Some(icon) = &self.icon {
            let [_, y, w, h] = self.frame.icon();
            title = title.file(icon, [0, y, w, h]);
            left = w + 4;
        }
        let line = self.frame.line(left, width);
        let title = title.text(decoration::title_text(&self.title, line, self.active));
        [
            Command::Update {
                id: self.id("frame"),
                props: PropsUpdate {
                    image: Some(frame.image),
                    size: Some(decoration::area([ow, oh])),
                    slice: Some(frame.slice),
                    ..PropsUpdate::default()
                },
            },
            update(self.id("title"), theme.render(&title)),
            self.close_look(theme),
        ]
    }

    fn close_look(&self, theme: &mut Theme) -> Command {
        let state = match (&self.down, self.close_hot, self.active) {
            (Some(Down::Close), true, _) => "pressed",
            (_, true, _) => "hover",
            (_, _, true) => "active",
            _ => "inactive",
        };
        let [x, y, ..] = self.frame.button(self.outer()[0], Button::Close);
        let picture = decoration::button_picture(sheets::CLOSE, state);
        Command::Update {
            id: self.id("close"),
            props: PropsUpdate {
                image: Some(theme.render(&picture)),
                input: Some(InputMode::Accept),
                ..PropsUpdate::at(shadowed([x, y], 1))
            },
        }
    }

    /// The pointer came onto a node of the dialog or left it.
    pub fn hover(&mut self, theme: &mut Theme, node: &str, on: bool) -> Vec<Command> {
        if node == self.id("close") {
            self.close_hot = on;
            return vec![self.close_look(theme)];
        }
        self.content.hover(theme, node, on)
    }

    /// A press on a node of the dialog, at a point of the scene: the title
    /// bar starts a drag, a button goes down.
    pub fn press(&mut self, theme: &mut Theme, node: &str, position: [f64; 2]) -> Vec<Command> {
        if node == self.id("title") {
            self.down = Some(Down::Title(position, self.origin));
            return Vec::new();
        }
        if node == self.id("close") {
            self.down = Some(Down::Close);
            return vec![self.close_look(theme)];
        }
        let point = self.in_client(position);
        (self.content.press(theme, node, point)).unwrap_or_default()
    }

    /// A point of the scene in the client area.
    fn in_client(&self, position: [f64; 2]) -> [i32; 2] {
        let [left, top] = self.frame.client();
        let [x, y] = self.origin.map(f64::from);
        let at = [position[0] - x, position[1] - y];
        let [x, y] = crate::theme::pixel(at.map(|side| side / self.zoom));
        [x - left, y - top]
    }

    /// Where the slider that is down goes for the pointer at a point of the
    /// scene. `None` without one.
    pub fn slide(&self, position: [f64; 2]) -> Option<Hit> {
        self.content.slide(self.in_client(position))
    }

    /// The heights in the control `name` where the button went down and
    /// where the pointer at a point of the scene is now. `None` while it is
    /// not down.
    pub fn pull(&self, name: &str, position: [f64; 2]) -> Option<[i32; 2]> {
        self.content.pull(name, self.in_client(position))
    }

    /// The size of the frame.
    fn outer(&self) -> [i32; 2] {
        self.frame.outer(self.size)
    }

    /// The frame of the dialog in the scene.
    pub fn frame(&self) -> Rect {
        let [w, h] = self.outer();
        let [_, _, w, h] = zoom::pixels([0, 0, w, h], self.zoom);
        [self.origin[0], self.origin[1], w, h]
    }

    /// Whether the title bar is down.
    pub fn dragging(&self) -> bool {
        matches!(self.down, Some(Down::Title(..)))
    }

    /// The pointer moved while the title bar is down: the dialog follows,
    /// held in reach inside the work area `area` like a window (xp-50).
    pub fn drag(&mut self, [px, py]: [f64; 2], area: Rect) -> Vec<Command> {
        let Some(Down::Title([sx, sy], [ox, oy])) = self.down else {
            return Vec::new();
        };
        #[expect(
            clippy::cast_possible_truncation,
            reason = "a rounded pointer delta in pixels"
        )]
        let moved = [ox + (px - sx).round() as i32, oy + (py - sy).round() as i32];
        let title = zoom::pixels([Frame::Window.title(), 0, 0, 0], self.zoom)[0];
        self.move_to(crate::wm::reachable(moved, [self.frame()[2], title], area))
    }

    /// Moves the dialog, when it is not there already, to where all of it
    /// shows in the work area `area`, as far as it fits.
    pub fn keep_inside(&mut self, area: Rect, by: [i32; 2]) -> Vec<Command> {
        let [x, y, w, h] = self.frame();
        let [x, y, ..] = crate::window::inside([x + by[0], y + by[1], w, h], area);
        self.move_to([x, y])
    }

    fn move_to(&mut self, origin: [i32; 2]) -> Vec<Command> {
        if origin == self.origin {
            return Vec::new();
        }
        self.origin = origin;
        vec![self.place()]
    }

    /// The release of the button: what was clicked, if the pointer is
    /// still on what went down.
    pub fn release(
        &mut self,
        theme: &mut Theme,
        position: [f64; 2],
    ) -> (Vec<Command>, Option<Hit>) {
        let point = self.in_client(position);
        let [border, title] = self.frame.client();
        let [x, y] = [point[0] + border, point[1] + title];
        match self.down.take() {
            Some(Down::Close) => {
                let [bx, by, bw, bh] = self.frame.button(self.outer()[0], Button::Close);
                let inside = (bx..bx + bw).contains(&x) && (by..by + bh).contains(&y);
                (vec![self.close_look(theme)], inside.then_some(Hit::Close))
            }
            Some(Down::Title(..)) => (Vec::new(), None),
            None => self.content.release(theme, point),
        }
    }

    /// Removes the dialog.
    pub fn remove(&self) -> Command {
        Command::Remove {
            id: self.prefix.clone(),
            to: None,
        }
    }
}

/// The frame of a dialog.
const FRAME: Frame = Frame::Dialog;

/// The frame around a client area of a size.
pub fn outer(size: [i32; 2]) -> [i32; 2] {
    FRAME.outer(size)
}

/// The `text` of the body node: the lines of the picture, so that a
/// query of the scene reads what the page says.
fn spoken(body: &Picture) -> std::collections::BTreeMap<String, String> {
    let lines: Vec<&str> = body
        .layers
        .iter()
        .filter_map(|layer| match layer {
            Layer::Text(text) => Some(text.line.as_str()),
            _ => None,
        })
        .collect();
    text_meta(lines.join("\n"))
}

fn update(id: String, image: String) -> Command {
    Command::Update {
        id,
        props: PropsUpdate {
            image: Some(image),
            ..PropsUpdate::default()
        },
    }
}

/// A point moved by the shadow: the group sits at the corner of the
/// shadow, `-1`, and the parts of the frame lie inside it, `1`.
fn shadowed([x, y]: [i32; 2], sign: i32) -> [i32; 2] {
    [x + sign * SHADOW, y + sign * SHADOW]
}

#[cfg(test)]
pub mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn a_click_on_a_scroll_bar_is_a_line_at_an_arrow_and_a_page_in_the_track() {
        let click = |y| bar_click(y, 100, (20, 30), 5);
        assert_eq!(click(5), -1, "the up arrow");
        assert_eq!(click(17 + 100 + 3), 1, "the down arrow");
        assert_eq!(click(17 + 10), -5, "the track above the grip");
        assert_eq!(click(17 + 80), 5, "the track below the grip");
        assert_eq!(click(17 + 30), 0, "the grip");
    }

    /// The theme of the source tree, with a cache of its own for a test.
    pub fn theme(test: &str) -> (Theme, PathBuf) {
        crate::sheets::tests::theme(test)
    }

    /// The whole dialog as one picture, as the scene shows it, for a look
    /// at the result: `CHORA_XP_PREVIEW=dir cargo test` writes it there.
    pub fn preview(theme: &mut Theme, dialog: &Dialog, name: &str) {
        let Some(dir) = std::env::var_os("CHORA_XP_PREVIEW") else {
            return;
        };
        let [ow, oh] = dialog.outer();
        let mut picture = Picture::new(ow, oh)
            .svg(format!(
                r##"<rect width="{ow}" height="{oh}" fill="#3A6EA5"/>"##
            ))
            .layers_of(
                decoration::sample(
                    &dialog.title,
                    dialog.frame,
                    [ow, oh],
                    (true, &[Button::Close]),
                ),
                [0, 0],
            );
        let [left, top] = dialog.frame.client();
        let mut layers = Vec::new();
        let page = dialog.content.page();
        if let Some(body) = &page.body {
            layers.push((theme.render(body), [0, 0], body.size));
        }
        for c in &page.controls {
            let hovered = dialog.content.hovered() == Some(c.name.as_str());
            let p = c.picture(hovered, false);
            layers.push((theme.render(&p), [c.rect[0], c.rect[1]], p.size));
        }
        for (file, [x, y], [w, h]) in layers {
            picture = picture.file(Path::new(&file), [x + left, y + top, w, h]);
        }
        let out = theme.render(&picture);
        let target = PathBuf::from(dir).join(format!("{name}.png"));
        std::fs::copy(out, &target).expect("the preview is written");
    }

    /// The selected tab comes last, so that it lies on top.
    #[test]
    fn tabs_line_up_with_the_selected_one_on_top() {
        let (theme, cache) = theme("tabs");
        let tabs = tabs(&theme, [6, 27], &["Taskbar", "Start Menu"], 0);
        assert_eq!(tabs[1].kind, Kind::Tab(true));
        let [x, y, w, h] = tabs[1].rect;
        assert_eq!([x, y, h], [6, 7, 21]);
        let [nx, ny, ..] = tabs[0].rect;
        assert_eq!([nx, ny], [x + 2 + w - 4 + 1, 9]);
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The buttons took 7 pixels a letter, so that Customize... crossed
    /// the edge of its page (12-24).
    #[test]
    fn the_label_of_a_button_fits_the_width_of_xp() {
        let (theme, cache) = theme("button-width");
        for label in ["Customize...", "Save As...", "Browse...", "Effects..."] {
            let button = Control::push("b", label, [0, 0]);
            assert_eq!(button.rect[2..], BUTTON, "{label}");
            let ink = theme.text_width(label, Font::Ui);
            assert!(ink + 8.0 <= f64::from(BUTTON[0]), "{label}: {ink}");
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    /// A disabled button takes no click, and a release elsewhere
    /// clicks nothing.
    #[test]
    fn a_click_reports_the_control_and_the_point_in_it() {
        let (mut theme, cache) = theme("click");
        let mut dialog = Dialog::new("t", "Test", [398, 316], [0, 0, 1280, 800]);
        let page = Page {
            body: Some(face([398, 316])),
            controls: vec![
                Control::push("ok", "OK", [156, 287]).default(),
                Control::push("apply", "Apply", [318, 287]).enabled(false),
            ],
        };
        dialog.create(&mut theme, "root", page);
        let [ox, oy] = dialog.origin;
        let click = |d: &mut Dialog, theme: &mut Theme, node: &str, [x, y]: [i32; 2]| {
            let [left, top] = FRAME.client();
            let at = [f64::from(ox + left + x), f64::from(oy + top + y)];
            d.press(theme, node, at);
            d.release(theme, at).1
        };
        assert_eq!(
            click(&mut dialog, &mut theme, "xp-dlg-t-content-c-ok", [160, 290]),
            Some(Hit::Control("ok".into(), [4, 3]))
        );
        assert_eq!(
            click(
                &mut dialog,
                &mut theme,
                "xp-dlg-t-content-c-apply",
                [320, 290]
            ),
            None
        );
        assert_eq!(
            click(&mut dialog, &mut theme, "xp-dlg-t-content-c-ok", [10, 10]),
            None
        );
        assert!(dialog.owns("xp-dlg-t-content-c-ok") && !dialog.owns("xp-dlg-tt-c-ok"));
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The group sits at the corner of the shadow, for the layer of
    /// the wobble.
    #[test]
    fn the_title_bar_drags_the_dialog() {
        let (mut theme, cache) = theme("drag");
        let mut dialog = Dialog::new("t", "Test", [200, 100], [0, 0, 800, 600]);
        let origin = dialog.origin;
        dialog.press(&mut theme, "xp-dlg-t-title", [300.0, 260.0]);
        assert!(dialog.dragging());
        dialog.drag([350.0, 100.0], [0, 0, 800, 570]);
        assert_eq!(dialog.origin, [origin[0] + 50, origin[1] - 160]);
        let ([lx, ly], [lw, _]) = dialog.layer();
        assert_eq!(
            [lx, ly],
            [
                f64::from(origin[0] + 50 - SHADOW),
                f64::from(origin[1] - 160 - SHADOW)
            ]
        );
        assert_eq!(lw, f64::from(outer([200, 100])[0] + 2 * SHADOW));
        dialog.drag([350.0, -900.0], [0, 0, 800, 570]);
        assert_eq!(dialog.origin[1], 0);
        dialog.drag([350.0, 5000.0], [0, 0, 800, 570]);
        assert_eq!(dialog.origin[1], 570 - Frame::Window.title());
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The dialogs kept their size in a large text size; a click then has
    /// to find the control where it shows.
    #[test]
    fn a_dialog_takes_the_text_size_and_stays_on_the_screen() {
        let (mut theme, cache) = theme("grown");
        let area = [0, 0, 1366, 723];
        let mut dialog = Dialog::new("t", "Title", [394, 420], area);
        dialog.open_at(1.5, area);
        let outer = FRAME.outer([394, 420]).map(|side| side * 3 / 2);
        let [x, y, w, h] = dialog.frame();
        assert_eq!([w, h], outer);
        assert_eq!([x, y], [(1366 - w) / 2, (723 - h) / 2]);
        let page = Page {
            body: None,
            controls: vec![Control::push("ok", "OK", [300, 380])],
        };
        dialog.create(&mut theme, "root", page);
        let on = dialog.point([310, 390]).map(f64::from);
        let shadow = f64::from(SHADOW);
        let corner = dialog.placed().transform.unwrap().apply(shadow, shadow);
        assert_eq!(corner, (f64::from(x), f64::from(y)), "it shows there");
        dialog.press(&mut theme, "xp-dlg-t-content-c-ok", on);
        let (_, hit) = dialog.release(&mut theme, on);
        assert!(matches!(hit, Some(Hit::Control(name, _)) if name == "ok"));
        dialog.origin = [900, 500];
        dialog.grow(1.0, area);
        dialog.origin = [900, 500];
        dialog.grow(1.5, area);
        let [x, y, w, h] = dialog.frame();
        assert_eq!([x + w, y + h], [1366, 723], "it moves only to stay whole");
        dialog.grow(1.5, [0, 0, 500, 400]);
        assert!((dialog.zoom - 1.0).abs() < 1e-9, "no smaller than its size");
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_controls_look_like_xp() {
        let (mut theme, cache) = theme("kit");
        let mut dialog = Dialog::new("kit", "Display Properties", [398, 316], [0, 0, 800, 600]);
        let size = [398, 316];
        let mut body = face(size).svg(tab_page([6, 27, 384, 251]));
        body = group_box(&theme, body, [16, 38, 183, 196], "Date");
        body = label(
            body,
            "Current time zone:  Central European Time",
            [16, 250, 360, 13],
            true,
        );
        let mut controls = tabs(
            &theme,
            [6, 27],
            &["Date & Time", "Time Zone", "Internet Time"],
            0,
        );
        controls.extend([
            Control::check("a", "Lock the taskbar", [24, 60, 160, 17], true),
            Control::check("b", "Auto-hide the taskbar", [24, 80, 160, 17], false),
            Control::check("c", "Disabled", [24, 100, 160, 17], true).enabled(false),
            Control::radio("d", "Start menu", [24, 120, 160, 17], true),
            Control::radio("e", "Classic Start menu", [24, 140, 160, 17], false),
            Control::push("ok", "OK", [156, 285]).default(),
            Control::push("cancel", "Cancel", [237, 285]),
            Control::push("apply", "Apply", [318, 285]).enabled(false),
            Control::push("hot", "Hover", [237, 200]),
        ]);
        dialog.create(
            &mut theme,
            "root",
            Page {
                body: Some(body),
                controls,
            },
        );
        dialog.content.hovered = Some("hot".into());
        preview(&mut theme, &dialog, "kit");
        let _ = std::fs::remove_dir_all(cache);
    }
}
