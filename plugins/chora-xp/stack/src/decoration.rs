//! Window decorations: the frame of Exposé around a window, with its title
//! and its buttons, as image nodes in the group of the window.
//!
//! The group sits at the top-left corner of the shadow of the frame, which
//! reaches [`SHADOW`] pixels beyond the frame. So a layer of the size of
//! the group, for the effects, holds the whole window. The layout follows
//! `exposerc`: 4 pixel borders, a 30 pixel title bar, 22 pixel buttons.

use std::path::Path;

use crate::{
    sheets,
    text::{Font, Text},
    theme::{Picture, Rect, Sheet, Theme},
    window::GRIP,
};
use chora_scene::{Command, InputMode, NodeKind, PropsUpdate};

/// The width of the left, right and bottom borders.
pub const BORDER: i32 = 4;
/// The height of the title bar.
pub const TITLE: i32 = 25;
/// The shadow around the frame in the frame elements.
pub const SHADOW: i32 = 10;
/// The size of a button.
const BUTTON: i32 = 21;
/// The space above the buttons.
const BUTTON_TOP: i32 = 2;
/// The space between the buttons and the right edge of the frame.
const BUTTON_EDGE: i32 = 4;
/// The space between two buttons.
const BUTTON_GAP: i32 = 2;
/// The space between the left edge of the frame and the title.
const EDGE: i32 = 6;
/// The icon of the application in the title bar, from the corner of the
/// frame; a click on it opens the system menu.
pub const ICON: Rect = [EDGE, 4, 16, 16];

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

    /// The left edge of the button in a frame of a width.
    fn x(self, width: i32) -> i32 {
        let index = match self {
            Self::Close => 1,
            Self::Maximize => 2,
            Self::Minimize => 3,
        };
        width - BUTTON_EDGE - index * BUTTON - (index - 1) * BUTTON_GAP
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
}

impl Look<'_> {
    /// The width and height of the frame.
    #[must_use]
    pub fn outer(&self) -> [i32; 2] {
        if self.framed {
            outer(self.size, self.maximized)
        } else {
            self.size
        }
    }
}

/// The width and height of the frame around a client.
#[must_use]
pub fn outer([w, h]: [i32; 2], maximized: bool) -> [i32; 2] {
    let border = if maximized { 0 } else { BORDER };
    [w + 2 * border, h + TITLE + border]
}

/// The client size in a frame of a size.
#[must_use]
pub fn inner([w, h]: [i32; 2], maximized: bool) -> [i32; 2] {
    let border = if maximized { 0 } else { BORDER };
    [(w - 2 * border).max(1), (h - TITLE - border).max(1)]
}

/// The rectangle of a button in the group of a frame of a width.
#[must_use]
pub fn button_rect(width: i32, button: Button) -> Rect {
    [button.x(width), BUTTON_TOP, BUTTON, BUTTON]
}

/// The position of the client in the group.
fn client_offset(maximized: bool) -> [f64; 2] {
    if maximized {
        [0.0, f64::from(TITLE)]
    } else {
        [f64::from(BORDER), f64::from(TITLE)]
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
            props: at(client_offset(look.maximized)),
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

/// A title bar without borders, stretched over the width.
fn frame(theme: &mut Theme, surface: &str, look: &Look<'_>) -> Command {
    let [w, h] = look.outer();
    let inactive = if look.active { "" } else { "-inactive" };
    let props = if look.maximized {
        let id = format!("decoration-maximized{inactive}-center");
        let [nw, nh] = theme.size(sheets::DECORATION, &id).unwrap_or([1, TITLE]);
        let picture = Picture::new(nw, nh).element(sheets::DECORATION, &id, [0, 0, nw, nh]);
        PropsUpdate {
            image: Some(theme.render(&picture)),
            size: Some([f64::from(w), f64::from(TITLE)]),
            slice: Some([0.0; 4]),
            ..at([0.0, 0.0])
        }
    } else {
        let frame = theme.frame(sheets::DECORATION, &format!("decoration{inactive}"));
        let shadow = f64::from(SHADOW);
        PropsUpdate {
            image: Some(frame.image),
            size: Some([f64::from(w) + 2.0 * shadow, f64::from(h) + 2.0 * shadow]),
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

/// The title of a frame, `left` pixels into a picture of a width: one look
/// for windows, dialogs and the samples of Display Properties, in XP's
/// Trebuchet when it is installed.
#[must_use]
pub fn title_text(title: &str, left: i32, width: i32, active: bool) -> Text {
    let rect = [left, 0, width - left, TITLE];
    Text::new(title, Font::Title, title_color(active), rect).shadow(TITLE_SHADOW)
}

/// The title bar left of the buttons: the text, and the handle to drag
/// the window.
fn title_picture(look: &Look<'_>) -> Picture {
    let [w, _] = look.outer();
    let width = (Button::Minimize.x(w) - 2 * EDGE).max(1);
    let mut picture = Picture::new(width, TITLE);
    let mut left = 2;
    if let Some(icon) = look.icon {
        let [_, y, w, h] = ICON;
        picture = picture.file(icon, [0, y, w, h]);
        left = 21;
    }
    picture.text(title_text(look.title, left, width, look.active))
}

fn title(theme: &mut Theme, surface: &str, look: &Look<'_>) -> Command {
    let picture = title_picture(look);
    Command::Update {
        id: title_id(surface),
        props: PropsUpdate {
            image: Some(theme.render(&picture)),
            visible: Some(true),
            ..at([f64::from(EDGE), 0.0])
        },
    }
}

fn button(theme: &mut Theme, surface: &str, look: &Look<'_>, button: Button) -> Command {
    let [w, _] = look.outer();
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
            ..at([f64::from(button.x(w)), f64::from(BUTTON_TOP)])
        },
    }
}

/// A whole frame of an outer size with its title and `buttons` as one
/// picture, for the samples of Display Properties: the shadow reaches
/// beyond the picture, so it shows where the sample lies on another one.
#[must_use]
pub fn sample(title: &str, [w, h]: [i32; 2], active: bool, buttons: &[Button]) -> Picture {
    let inactive = if active { "" } else { "-inactive" };
    let mut picture = Picture::new(w, h).frame(
        sheets::DECORATION,
        &format!("decoration{inactive}"),
        [-SHADOW, -SHADOW, w + 2 * SHADOW, h + 2 * SHADOW],
    );
    let first = buttons.iter().map(|b| b.x(w)).min().unwrap_or(w);
    let room = first - EDGE;
    picture = picture.text(title_text(title, EDGE + 2, room, active));
    let state = if active { "active" } else { "inactive" };
    for button in buttons {
        let rect = [button.x(w), BUTTON_TOP, BUTTON, BUTTON];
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

    #[test]
    fn the_frame_wraps_the_client() {
        assert_eq!(outer([640, 480], false), [648, 509]);
        assert_eq!(inner(outer([640, 480], false), false), [640, 480]);
        assert_eq!(outer([1280, 740], true), [1280, 765]);
    }

    #[test]
    fn the_caption_buttons_are_21_by_21_two_apart_and_4_from_the_edge() {
        let rects = Button::ALL.map(|b| button_rect(200, b));
        for [_, _, w, h] in rects {
            assert_eq!([w, h], [21, 21]);
        }
        assert_eq!(rects[0][0] + rects[0][2], 200 - 4);
        assert_eq!(rects[1][0] + rects[1][2] + 2, rects[0][0]);
        assert_eq!(rects[2][0] + rects[2][2] + 2, rects[1][0]);
        assert_eq!(rects[0][1] * 2 + rects[0][3], TITLE);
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
            assert_eq!(shown, line(sample("Mail", [200, 80], active, &Button::ALL)));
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
            let bar = Picture::new(w, TITLE)
                .frame(
                    sheets::DECORATION,
                    "decoration-inactive",
                    [-SHADOW, -SHADOW, w + 2 * SHADOW, 60 + 2 * SHADOW],
                )
                .layers_of(title_picture(&look), [EDGE, 0]);
            let image = crate::sheets::tests::draw(&mut theme, &bar);
            let ratio = contrast(&image, [EDGE + 2, 4, 60, 20]);
            assert!(
                ratio >= 4.5 * 1.1,
                "the inactive title {title:?} has {ratio:.2}:1, I6 wants 4.5:1 and a margin"
            );
        }
        let _ = std::fs::remove_dir_all(cache);
    }
}
