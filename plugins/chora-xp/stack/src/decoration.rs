//! Window decorations: the frame of Luna around a window, with its title
//! and its buttons, as image nodes in the group of the window.
//!
//! The group sits at the top-left corner of the shadow of the frame, which
//! reaches [`SHADOW`] pixels beyond the frame. So a layer of the size of
//! the group, for the effects, holds the whole window. [`Frame`] has the
//! measures.

pub use crate::frame::{Frame, Sized};

use std::path::Path;

use crate::{
    frame::BUTTON,
    sheets,
    text::{Font, Text},
    theme::{Picture, Rect, Sheet, Theme},
    window::GRIP,
};
use chora_kit::zoom;
use chora_scene::{Command, InputMode, NodeKind, PropsUpdate};

/// The shadow around the frame in the frame elements.
pub const SHADOW: i32 = 10;
/// The shadow of the title text, active or not, one pixel to the bottom
/// right: the inactive title, light on light blue, is 2.2:1 without it.
pub const TITLE_SHADOW: [u8; 4] = [0x04, 0x10, 0x38, 255];

/// A button of the title bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// Closes the window.
    Close,
    /// Maximizes or restores the window.
    Maximize,
    /// Minimizes the window.
    Minimize,
}

impl Button {
    /// All buttons, from the right.
    pub const ALL: [Self; 3] = [Self::Close, Self::Maximize, Self::Minimize];

    fn name(self) -> &'static str {
        match self {
            Self::Close => "close",
            Self::Maximize => "max",
            Self::Minimize => "min",
        }
    }

    fn sheet(self, maximized: bool) -> chora_draw::theme::Sheet {
        match self {
            Self::Close => sheets::CLOSE,
            Self::Maximize if maximized => sheets::RESTORE,
            Self::Maximize => sheets::MAXIMIZE,
            Self::Minimize => sheets::MINIMIZE,
        }
    }
}

/// The prefix of the id of the group of a window.
pub const GROUP: &str = "xp-win-";

/// The id of the group of a window.
#[must_use]
pub fn group_id(surface: &str) -> String {
    format!("{GROUP}{surface}")
}

/// The surface of a group of [`group_id`].
#[must_use]
pub fn surface_of(group: &str) -> Option<&str> {
    group.strip_prefix(GROUP)
}

fn frame_id(surface: &str) -> String {
    format!("xp-frame-{surface}")
}

fn title_id(surface: &str) -> String {
    format!("xp-title-{surface}")
}

fn button_id(surface: &str, button: Button) -> String {
    format!("xp-{}-{surface}", button.name())
}

/// The invisible strips around a window that draws its own frame, which
/// take the presses on its edges: top, bottom, left and right.
fn grip_id(surface: &str, side: usize) -> String {
    format!("xp-grip{side}-{surface}")
}

/// A node of a decoration, by its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// The frame of a surface.
    Frame(String),
    /// The title bar of a surface.
    Title(String),
    /// A button of a surface.
    Button(String, Button),
    /// A strip around a surface that draws its own frame.
    Grip(String),
}

impl Part {
    /// The part that a node id names.
    #[must_use]
    pub fn of(node: &str) -> Option<Self> {
        let rest = node.strip_prefix("xp-")?;
        let (kind, surface) = rest.split_once('-')?;
        let surface = surface.to_string();
        match kind {
            "frame" => Some(Self::Frame(surface)),
            "title" => Some(Self::Title(surface)),
            grip if grip.starts_with("grip") => Some(Self::Grip(surface)),
            name => Button::ALL
                .into_iter()
                .find(|b| b.name() == name)
                .map(|b| Self::Button(surface, b)),
        }
    }
}

/// How a decoration looks.
pub struct Look<'a> {
    /// The window title.
    pub title: &'a str,
    /// The icon of the application, left of the title.
    pub icon: Option<&'a Path>,
    /// The size of the client.
    pub size: [i32; 2],
    /// The window has the focus.
    pub active: bool,
    /// The window is maximized: no borders and no shadow.
    pub maximized: bool,
    /// The button that is down.
    pub pressed: Option<Button>,
    /// The button under the pointer.
    pub hovered: Option<Button>,
    /// The plugin draws the frame; a client that draws its own gets none.
    pub framed: bool,
    /// The text size of the caption, in percent.
    pub percent: i32,
}

impl Look<'_> {
    fn frame(&self) -> Sized {
        Frame::of(self.maximized).sized(self.percent)
    }

    /// The factor of the text size of the caption.
    fn zoom(&self) -> f64 {
        f64::from(self.percent) / 100.0
    }

    /// The width and height of the frame.
    #[must_use]
    pub fn outer(&self) -> [i32; 2] {
        if self.framed {
            self.frame().outer(self.size)
        } else {
            self.size
        }
    }
}

/// Creates the nodes of a decoration in a hidden group, bottom to top.
/// The surface follows them, so that it lies above them; for a window of
/// the plugin, `own`, a group of that id takes its place.
///
/// Above the surface, so that they win over the shadow of a client.
#[must_use]
pub fn create(surface: &str, parent: &str, own: bool) -> Vec<Command> {
    let group = Command::Create {
        id: group_id(surface),
        kind: NodeKind::Group,
        parent: parent.into(),
        props: PropsUpdate {
            visible: Some(false),
            meta: Some([("xp".to_string(), "window".to_string())].into()),
            ..PropsUpdate::default()
        },
    };
    let ids = [frame_id(surface), title_id(surface)]
        .into_iter()
        .chain(Button::ALL.iter().rev().map(|b| button_id(surface, *b)));
    let mut commands = vec![group];
    commands.extend(ids.map(|id| Command::Create {
        id,
        kind: NodeKind::Image,
        parent: group_id(surface),
        props: PropsUpdate::default(),
    }));
    let surface_node = if own {
        Command::Create {
            id: surface.into(),
            kind: NodeKind::Group,
            parent: group_id(surface),
            props: PropsUpdate::default(),
        }
    } else {
        Command::Attach {
            surface: surface.into(),
            parent: group_id(surface),
        }
    };
    commands.push(surface_node);
    commands.extend((0..4).map(|side| Command::Create {
        id: grip_id(surface, side),
        kind: NodeKind::Rect,
        parent: group_id(surface),
        props: PropsUpdate {
            visible: Some(false),
            color: Some([0.0; 4]),
            input: Some(InputMode::Accept),
            ..PropsUpdate::default()
        },
    }));
    commands
}

/// The updates that give a decoration its look.
pub fn update(theme: &mut Theme, surface: &str, look: &Look<'_>) -> Vec<Command> {
    if !look.framed {
        return unframed(surface, look);
    }
    let mut commands = vec![
        frame(theme, surface, look),
        title(theme, surface, look),
        Command::Update {
            id: surface.into(),
            props: at(look.frame().client().map(f64::from)),
        },
    ];
    for button in Button::ALL {
        commands.push(self::button(theme, surface, look, button));
    }
    commands.extend((0..4).map(|side| Command::Update {
        id: grip_id(surface, side),
        props: PropsUpdate {
            visible: Some(false),
            ..PropsUpdate::default()
        },
    }));
    commands
}

/// A window that draws its own frame: the parts of the frame hide, and the
/// client sits at the corner of the frame.
///
/// The strips just outside the client, the corners on the top and
/// the bottom one.
fn unframed(surface: &str, look: &Look<'_>) -> Vec<Command> {
    let hide = |id: String| Command::Update {
        id,
        props: PropsUpdate {
            visible: Some(false),
            ..PropsUpdate::default()
        },
    };
    let mut commands = vec![
        hide(frame_id(surface)),
        hide(title_id(surface)),
        Command::Update {
            id: surface.into(),
            props: at([0.0, 0.0]),
        },
    ];
    commands.extend(Button::ALL.map(|b| hide(button_id(surface, b))));
    let ([w, h], g) = (look.size, GRIP);
    let strips = [
        [-g, -g, w + 2 * g, g],
        [-g, h, w + 2 * g, g],
        [-g, 0, g, h],
        [w, 0, g, h],
    ];
    for (side, [x, y, sw, sh]) in strips.into_iter().enumerate() {
        commands.push(Command::Update {
            id: grip_id(surface, side),
            props: PropsUpdate {
                visible: Some(!look.maximized),
                size: Some([f64::from(sw), f64::from(sh)]),
                ..at([f64::from(x), f64::from(y)])
            },
        });
    }
    commands
}

/// The frame with its shadow, or the title bar of a maximized window,
/// stretched over the width.
fn frame(theme: &mut Theme, surface: &str, look: &Look<'_>) -> Command {
    let props = if look.maximized {
        let title = f64::from(look.frame().title());
        PropsUpdate {
            image: Some(theme.render(&Frame::column(look.active))),
            size: Some([f64::from(look.outer()[0]), title]),
            slice: Some([0.0; 4]),
            ..at([0.0, 0.0])
        }
    } else {
        let frame = look.frame().sliced(theme, look.active);
        let shadow = f64::from(SHADOW);
        PropsUpdate {
            image: Some(frame.image),
            size: Some(area(look.outer())),
            slice: Some(frame.slice),
            ..at([-shadow, -shadow])
        }
    };
    Command::Update {
        id: frame_id(surface),
        props: PropsUpdate {
            visible: Some(true),
            ..props
        },
    }
}

/// The color of the title of a window, by whether it has the keyboard.
fn title_color(active: bool) -> [u8; 4] {
    if active {
        [255, 255, 255, 255]
    } else {
        [216, 228, 248, 255]
    }
}

/// The title of a window in the line `rect` of its caption: one look for
/// windows, dialogs and the samples of Display Properties, in XP's
/// Trebuchet when it is installed.
#[must_use]
pub fn title_text(title: &str, rect: Rect, active: bool) -> Text {
    Text::new(title, Font::Title, title_color(active), rect).shadow(TITLE_SHADOW)
}

/// The title bar left of the buttons, from the margin of the caption: the
/// text, and the handle to drag the window. It is laid out at the size of
/// XP, and its node shows it in the text size.
fn title_picture(look: &Look<'_>) -> Picture {
    let (sized, frame) = (look.frame(), Frame::of(look.maximized));
    let [buttons, ..] = sized.button(look.outer()[0], Button::Minimize);
    let width = zoom::units(buttons - 2 * sized.margin(), look.zoom()).max(1);
    let mut picture = Picture::new(width, frame.title());
    let mut left = 0;
    if let Some(icon) = look.icon {
        let [_, y, w, h] = frame.icon();
        picture = picture.file(icon, [0, y, w, h]);
        left = w + 3;
    }
    picture.text(title_text(look.title, frame.line(left, width), look.active))
}

fn title(theme: &mut Theme, surface: &str, look: &Look<'_>) -> Command {
    let picture = title_picture(look);
    let border = f64::from(look.frame().border());
    Command::Update {
        id: title_id(surface),
        props: PropsUpdate {
            image: Some(theme.render(&picture)),
            visible: Some(true),
            ..grown(
                [
                    f64::from(look.frame().margin()),
                    border * (1.0 - look.zoom()),
                ],
                look.zoom(),
            )
        },
    }
}

fn button(theme: &mut Theme, surface: &str, look: &Look<'_>, button: Button) -> Command {
    let [x, y, ..] = look.frame().button(look.outer()[0], button);
    let state = if look.pressed == Some(button) {
        "pressed"
    } else if look.hovered == Some(button) {
        "hover"
    } else {
        "active"
    };
    let state = match (state, look.active) {
        ("active", false) => "inactive".to_string(),
        (state, true) => state.to_string(),
        (state, false) => format!("{state}-inactive"),
    };
    let picture = button_picture(button.sheet(look.maximized), &state);
    Command::Update {
        id: button_id(surface, button),
        props: PropsUpdate {
            image: Some(theme.render(&picture)),
            input: Some(InputMode::Accept),
            visible: Some(true),
            ..grown([x, y].map(f64::from), look.zoom())
        },
    }
}

/// A whole frame of an outer size with its title and `buttons` as one
/// picture, for the samples of Display Properties: the shadow reaches
/// beyond the picture, so it shows where the sample lies on another one.
#[must_use]
pub fn sample(title: &str, frame: Frame, size: [i32; 2], look: (bool, &[Button])) -> Picture {
    let (active, buttons) = look;
    let places = buttons.iter().map(|b| (b, frame.button(size[0], *b)));
    let first = (places.clone().map(|(_, rect)| rect[0]).min()).unwrap_or(size[0]);
    let line = frame.line(frame.margin(), first);
    let mut picture = (frame.picture(size, active)).text(title_text(title, line, active));
    let state = if active { "active" } else { "inactive" };
    for (button, rect) in places {
        picture = picture.frame(button.sheet(false), state, button_art(rect, state));
    }
    picture
}

/// The picture of a caption button of a state.
#[must_use]
pub fn button_picture(sheet: Sheet, state: &str) -> Picture {
    Picture::new(BUTTON, BUTTON).frame(sheet, state, button_art([0, 0, BUTTON, BUTTON], state))
}

/// The rect that the art of a button of a state fills: the inactive art
/// has a margin of a pixel, so it is drawn a pixel larger.
fn button_art([x, y, w, h]: Rect, state: &str) -> Rect {
    if state.ends_with("inactive") {
        [x - 1, y - 1, w + 2, h + 2]
    } else {
        [x, y, w, h]
    }
}

/// Props that put a node at a position relative to the top-left corner of
/// the frame.
fn at([x, y]: [f64; 2]) -> PropsUpdate {
    let shadow = f64::from(SHADOW);
    PropsUpdate::at([x + shadow, y + shadow])
}

/// As [`at`], with a picture that shows `zoom` times as large.
fn grown([x, y]: [f64; 2], zoom: f64) -> PropsUpdate {
    let shadow = f64::from(SHADOW);
    PropsUpdate {
        transform: Some(zoom::at([x + shadow, y + shadow], zoom)),
        ..PropsUpdate::default()
    }
}

/// The size of the group of a frame of a size: the frame with its shadow.
#[must_use]
pub fn area([w, h]: [i32; 2]) -> [f64; 2] {
    [f64::from(w + 2 * SHADOW), f64::from(h + 2 * SHADOW)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn node_ids_name_their_part() {
        assert_eq!(Part::of("xp-title-s3"), Some(Part::Title("s3".into())));
        assert_eq!(
            Part::of(&button_id("s12", Button::Minimize)),
            Some(Part::Button("s12".into(), Button::Minimize))
        );
        assert_eq!(Part::of("xp-grip2-s3"), Some(Part::Grip("s3".into())));
        assert_eq!(Part::of("xp-win-s3"), None);
        assert_eq!(Part::of("s3"), None);
    }

    /// The measures of XP, from its pictures: a window has 4 pixels of
    /// edge and a title bar of 30, a dialog 3 and 29, a maximized window
    /// only the caption of 26.
    #[test]
    fn the_frame_has_the_measures_of_xp() {
        assert_eq!(Frame::Window.outer([640, 480]), [648, 514]);
        assert_eq!(Frame::Dialog.outer([640, 480]), [646, 512]);
        assert_eq!(Frame::Maximized.outer([1280, 740]), [1280, 766]);
        for frame in [Frame::Window, Frame::Dialog, Frame::Maximized] {
            assert_eq!(frame.inner(frame.outer([640, 480])), [640, 480]);
        }
    }

    /// The caption and what stands in it grow with the text size, the edges
    /// do not. At 100 percent every measure and every row is that of XP.
    #[test]
    fn the_caption_grows_and_the_edges_stay() {
        let (own, large) = (Frame::Window.sized(100), Frame::Window.sized(150));
        assert_eq!(own.outer([640, 480]), Frame::Window.outer([640, 480]));
        assert_eq!(large.outer([640, 480]), [648, 480 + 4 + 39 + 4]);
        assert_eq!(large.client(), [4, 43]);
        assert_eq!(large.button(684, Button::Close), [645, 7, 32, 32]);
        assert_eq!(large.icon(), [7, 9, 24, 24]);
        assert_eq!(large.inner(large.outer([640, 480])), [640, 480]);
        let (mut theme, cache) = crate::sheets::tests::theme("luna-large");
        let image = crate::sheets::tests::draw(&mut theme, &large.picture([200, 80], true));
        let row = |y| crate::sheets::tests::rgb(&image, 100, y);
        assert_eq!(row(0), [0x00, 0x58, 0xee], "the light edge");
        assert_eq!(row(42), [0x00, 0x43, 0xcf], "the dark line over the client");
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The desktop shone through between the rows of the title bar of a
    /// maximized window at a scale of 1.5.
    #[test]
    fn the_title_bar_of_a_maximized_window_is_opaque_at_every_scale() {
        let (mut theme, cache) = crate::sheets::tests::theme("luna-column");
        for scale in [1.0, 1.25, 1.5, 2.0] {
            theme.set_scale(scale);
            let image = crate::sheets::tests::draw(&mut theme, &Frame::column(true));
            let rows = 0..image.height() - 1;
            let clear = rows.filter(|y| image.pixel(0, *y).is_none_or(|p| p.alpha() < 255));
            assert_eq!(clear.count(), 0, "at {scale}");
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The buttons of the pictures of XP, and the icon beside the title.
    #[test]
    fn the_caption_buttons_stand_where_xp_has_them() {
        assert_eq!(Frame::Window.button(684, Button::Close), [657, 6, 21, 21]);
        assert_eq!(
            Frame::Window.button(684, Button::Maximize),
            [634, 6, 21, 21]
        );
        assert_eq!(
            Frame::Window.button(684, Button::Minimize),
            [611, 6, 21, 21]
        );
        assert_eq!(Frame::Dialog.button(404, Button::Close), [378, 5, 21, 21]);
        assert_eq!(Frame::Window.icon(), [6, 7, 16, 16]);
    }

    /// The frame as the core draws it, without what lies in it.
    #[test]
    fn a_title_bar_ends_in_the_dark_line_of_xp_and_has_its_round_corners() {
        let (mut theme, cache) = crate::sheets::tests::theme("luna-frame");
        for (frame, last) in [(Frame::Window, 29), (Frame::Dialog, 28)] {
            let image = crate::sheets::tests::draw(&mut theme, &frame.picture([200, 80], true));
            let row = |y| crate::sheets::tests::rgb(&image, 100, y);
            assert_eq!(row(0), [0x00, 0x58, 0xee], "{frame:?}");
            assert_eq!(row(1), [0x3f, 0x97, 0xff], "{frame:?}");
            assert_eq!(row(last), [0x00, 0x43, 0xcf], "{frame:?}");
            for (y, cut) in [5, 3, 2, 1, 1, 0].into_iter().enumerate() {
                let y = u32::try_from(y).expect("a row");
                let full = |x: u32| image.pixel(x, y).is_some_and(|p| p.alpha() == 255);
                let first = (0..200).find(|x| full(*x));
                assert_eq!(first, Some(cut), "row {y} of {frame:?}");
                assert_eq!((0..200).rfind(|x| full(*x)), Some(199 - cut), "row {y}");
            }
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The look of a window with a title and no icon.
    fn look(title: &str, active: bool) -> Look<'_> {
        Look {
            title,
            icon: None,
            size: [300, 200],
            active,
            maximized: false,
            pressed: None,
            hovered: None,
            framed: true,
            percent: 100,
        }
    }

    #[test]
    fn a_window_and_its_sample_have_the_same_title() {
        let line = |picture: Picture| {
            let found = picture.layers.into_iter().find_map(|layer| match layer {
                chora_draw::theme::Layer::Text(text) => Some((text.font, text.color, text.shadow)),
                _ => None,
            });
            found.unwrap()
        };
        for active in [true, false] {
            let shown = line(title_picture(&look("Mail", active)));
            assert_eq!(
                shown,
                line(sample(
                    "Mail",
                    Frame::Window,
                    [200, 80],
                    (active, &Button::ALL)
                ))
            );
            assert_eq!((shown.0, shown.2), (Font::Title, Some(TITLE_SHADOW)));
        }
    }

    fn visible(image: &chora_draw::testing::Pixmap) -> [u32; 4] {
        let mut found = [u32::MAX, u32::MAX, 0, 0];
        let seen = (0..image.height())
            .flat_map(|y| (0..image.width()).map(move |x| [x, y]))
            .filter(|[x, y]| image.pixel(*x, *y).is_some_and(|p| p.alpha() > 100));
        for [x, y] in seen {
            found = [
                found[0].min(x),
                found[1].min(y),
                found[2].max(x),
                found[3].max(y),
            ];
        }
        found
    }

    #[test]
    fn every_caption_button_fills_its_21_pixels_active_or_not() {
        let (mut theme, cache) = crate::sheets::tests::theme("caption-fill");
        let sheets = [
            sheets::CLOSE,
            sheets::MAXIMIZE,
            sheets::MINIMIZE,
            sheets::RESTORE,
        ];
        for step in [1_u32, 2] {
            theme.set_scale(f64::from(step));
            let side = 21 * step - 1;
            for (sheet, state) in sheets
                .iter()
                .flat_map(|s| ["active", "inactive", "hover", "pressed"].map(|t| (*s, t)))
            {
                let image = crate::sheets::tests::draw(&mut theme, &button_picture(sheet, state));
                assert_eq!(
                    visible(&image),
                    [0, 0, side, side],
                    "{} {state} at scale {step}",
                    sheet.0
                );
            }
        }
        let _ = std::fs::remove_dir_all(cache);
    }

    #[test]
    fn the_inactive_close_button_stays_red() {
        let (mut theme, cache) = crate::sheets::tests::theme("caption-red");
        let picture = button_picture(sheets::CLOSE, "inactive");
        let image = crate::sheets::tests::draw(&mut theme, &picture);
        let [r, g, b] = crate::sheets::tests::rgb(&image, 10, 5);
        assert!(
            i32::from(r) - i32::from(g.max(b)) >= 60,
            "the inactive close button is {r},{g},{b}"
        );
        let _ = std::fs::remove_dir_all(cache);
    }

    /// The contrast the act checks measure (tests/png-contrast.py): the
    /// commonest colour of the box is the back, the colour farthest from it
    /// the text.
    fn contrast(image: &chora_draw::testing::Pixmap, [left, top, width, height]: [i32; 4]) -> f64 {
        let pixels: Vec<[u8; 3]> = (top..top + height)
            .flat_map(|y| (left..left + width).map(move |x| (x, y)))
            .map(|(x, y)| crate::sheets::tests::rgb(image, x, y))
            .collect();
        let mut count = std::collections::HashMap::new();
        for p in &pixels {
            *count.entry(*p).or_insert(0_u32) += 1;
        }
        let back = *count.iter().max_by_key(|(_, n)| **n).expect("pixels").0;
        let far = |p: &[u8; 3]| -> i32 {
            (0..3)
                .map(|i| (i32::from(p[i]) - i32::from(back[i])).pow(2))
                .sum()
        };
        let fore = *pixels.iter().max_by_key(|p| far(p)).expect("pixels");
        chora_kit::wcag::contrast(
            back.map(|c| f64::from(c) / 255.0),
            fore.map(|c| f64::from(c) / 255.0),
        )
    }

    /// The capture of a face of the cube scales the title and takes 5 %
    /// off (4.55 on the frame is 4.31 there): 10 % to spare.
    #[test]
    fn an_inactive_title_reads_at_4_5_to_1_on_its_bar() {
        let (mut theme, cache) = crate::sheets::tests::theme("title-contrast");
        for title in ["Notepad", "chart", "Help and Support"] {
            let look = look(title, false);
            let [w, _] = look.outer();
            let bar = (Frame::Window.picture([w, 60], false))
                .layers_of(title_picture(&look), [Frame::Window.margin(), 0]);
            let image = crate::sheets::tests::draw(&mut theme, &bar);
            let ratio = contrast(&image, [6, 8, 60, 18]);
            assert!(
                ratio >= 4.5 * 1.1,
                "the inactive title {title:?} has {ratio:.2}:1, I6 wants 4.5:1 and a margin"
            );
        }
        let _ = std::fs::remove_dir_all(cache);
    }
}
