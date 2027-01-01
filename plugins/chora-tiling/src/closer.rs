//! The close button of the focused tile: a small round button on the top
//! edge, near the right corner, with a cross in it. A click closes the tile
//! (ti-58: the mouse reaches everything that the keys do). It shows on the
//! tile that has the focus and nowhere else, so that the desktop stays calm,
//! and shows in fullscreen too, inside the corner of the screen (ti-64).
//! A maximized window whose program draws a title bar of its own shows none:
//! the button would lie on those of the program.
//!
//! The nodes of a window, in its group above the clip: the group `tx-ID`,
//! which shows, hides and fades the button, and in it the clear square
//! `txd-ID`, which takes the click, over the disc `txc-ID` and the strokes
//! `txa-ID` and `txb-ID` of the cross. Left of the button sits the grip: the
//! clear `txg-ID` over a pill `txp-ID` with six dots `txh0-ID` to `txh5-ID`.
//! A drag from it onto another tile swaps the two (ti-60, the mouse's way to
//! move a tile). The clear parts are 24 pixels high, the least size of a
//! target of the pointer, and what is drawn stays smaller.

use chora_scene::{Border, Command, Easing, InputMode, NodeKind, PropsUpdate, Transform};

use crate::{
    dress::FOCUS,
    wm::{Mark, Placement},
};

/// The id prefix of the target of the button of a window.
const DISC: &str = "txd-";

/// The id prefix of the target of the grip of a window.
const GRIP: &str = "txg-";

/// How long after a press on a close button the button of another window
/// takes none: the second press of a double click, as long as GTK takes two
/// presses for one.
pub(crate) const AGAIN: std::time::Duration = std::time::Duration::from_millis(400);

/// The size of the grip, and the gap between it and the button.
const GRIP_SIZE: [f64; 2] = [36.0, 20.0];
const GRIP_GAP: f64 = 4.0;

/// The dots of the grip: how many there are in its two rows, the diameter
/// of one, and how far the middles of two are apart.
const DOTS: u8 = 6;
const DOT: f64 = 3.0;
const DOT_STEP: f64 = 6.0;

/// The diameter of the button, on the grid of 4.
const SIZE: f64 = 20.0;

/// How far the targets reach over the button and the grip on each side.
const REACH: f64 = 2.0;

/// How far the button sits from the right edge of the frame, and how far
/// it reaches over the top edge: half its height, so that it straddles the
/// border and takes 10 px of the gap, which is 12. In a larger size it
/// reaches lower, and goes aside for the close button of the program.
const INSET: f64 = 16.0;

/// The gap between two windows, which the button may fill.
const GAP: f64 = 12.0;

/// The length and the thickness of a stroke of the cross.
const STROKE: [f64; 2] = [10.0, 2.0];

/// The colours of the button: its fill and hairline, the cross, and the
/// cross under the pointer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub fill: [f64; 3],
    pub line: [f64; 3],
    pub cross: [f64; 3],
    pub hot: [f64; 3],
    /// How many times their own size the button and the grip show: the text
    /// size of the person.
    pub zoom: f64,
}

/// The id of the group of the button of a window.
fn button_of(surface: &str) -> String {
    format!("tx-{surface}")
}

fn disc_of(surface: &str) -> String {
    format!("txc-{surface}")
}

fn pill_of(surface: &str) -> String {
    format!("txp-{surface}")
}

/// The clear node over a part of the button that takes the pointer.
fn target(id: String, parent: &str, [x, y]: [f64; 2], [w, h]: [f64; 2]) -> Command {
    Command::Create {
        id,
        kind: NodeKind::Rect,
        parent: parent.into(),
        props: PropsUpdate {
            size: Some([w + 2.0 * REACH, h + 2.0 * REACH]),
            color: Some([0.0; 4]),
            transform: Some(Transform::translate(x - REACH, y - REACH, 0.0)),
            ..PropsUpdate::default()
        },
    }
}

fn stroke_of(surface: &str, second: bool) -> String {
    format!("tx{}-{surface}", if second { 'b' } else { 'a' })
}

/// The window that a click on `node` closes.
#[must_use]
pub fn window_of(node: &str) -> Option<&str> {
    node.strip_prefix(DISC)
}

/// The window whose grip is the node `node`.
#[must_use]
pub fn grip_window_of(node: &str) -> Option<&str> {
    node.strip_prefix(GRIP)
}

fn dot_of(surface: &str, dot: u8) -> String {
    format!("txh{dot}-{surface}")
}

/// The place of a dot of the grip, relative to the button: three in a row,
/// about the middle of the pill.
fn dot_at(dot: u8) -> Transform {
    let [column, row] = [f64::from(dot % 3) - 1.0, f64::from(dot / 3) - 0.5];
    Transform::translate(
        -GRIP_GAP - GRIP_SIZE[0] / 2.0 + column * DOT_STEP - DOT / 2.0,
        GRIP_SIZE[1] / 2.0 + row * DOT_STEP - DOT / 2.0,
        0.0,
    )
}

/// The room above a window that the button needs to lie wholly above it.
#[must_use]
pub fn headroom(zoom: f64) -> f64 {
    (SIZE + 2.0 * REACH) * zoom
}

/// Whether a placement shows the button: the window with the focus, placed,
/// a dialog only with room above it, and no window that fills the work area
/// with a title bar of its own.
fn shows(placement: &Placement, zoom: f64) -> bool {
    let room = placement.room.map(f64::from);
    let fits = room.is_none_or(|room| room >= headroom(zoom));
    let covers = placement.titled && fills(placement) && !placement.states.fullscreen;
    placement.at.is_some() && placement.mark == Mark::Focus && fits && !covers
}

/// Whether a window fills its output or the work area, with no border and
/// no gap: over its top edge is the bar or the end of the output.
fn fills(placement: &Placement) -> bool {
    placement.border == 0 && placement.radius == 0
}

fn rgba(rgb: [f64; 3]) -> [f64; 4] {
    [rgb[0], rgb[1], rgb[2], 1.0]
}

/// The nodes of a new window's button, hidden until the window has the
/// focus.
#[must_use]
pub fn nodes(surface: &str, parent: &str) -> Vec<Command> {
    let create = |id: String, kind, parent: &str, props: PropsUpdate| Command::Create {
        id,
        kind,
        parent: parent.into(),
        props,
    };
    let button = button_of(surface);
    let mut commands = vec![
        create(
            button.clone(),
            NodeKind::Group,
            parent,
            PropsUpdate {
                size: Some([SIZE, SIZE]),
                opacity: Some(0.0),
                visible: Some(false),
                ..PropsUpdate::default()
            },
        ),
        create(
            disc_of(surface),
            NodeKind::Rect,
            &button,
            PropsUpdate {
                size: Some([SIZE, SIZE]),
                radius: Some(SIZE / 2.0),
                input: Some(InputMode::Pass),
                ..PropsUpdate::default()
            },
        ),
    ];
    for second in [false, true] {
        commands.push(create(
            stroke_of(surface, second),
            NodeKind::Rect,
            &button,
            PropsUpdate {
                size: Some(STROKE),
                radius: Some(STROKE[1] / 2.0),
                input: Some(InputMode::Pass),
                transform: Some(cross(second)),
                ..PropsUpdate::default()
            },
        ));
    }
    commands.extend(grip_nodes(surface, &button));
    let left = -GRIP_SIZE[0] - GRIP_GAP;
    commands.extend([
        target(format!("{GRIP}{surface}"), &button, [left, 0.0], GRIP_SIZE),
        target(format!("{DISC}{surface}"), &button, [0.0; 2], [SIZE; 2]),
    ]);
    commands
}

/// The drawn nodes of the grip in the group of the button: the pill and its
/// dots.
fn grip_nodes(surface: &str, button: &str) -> Vec<Command> {
    let create = |id: String, props: PropsUpdate| Command::Create {
        id,
        kind: NodeKind::Rect,
        parent: button.into(),
        props,
    };
    let mut commands = vec![create(
        pill_of(surface),
        PropsUpdate {
            size: Some(GRIP_SIZE),
            radius: Some(GRIP_SIZE[1] / 2.0),
            input: Some(InputMode::Pass),
            transform: Some(Transform::translate(-GRIP_SIZE[0] - GRIP_GAP, 0.0, 0.0)),
            ..PropsUpdate::default()
        },
    )];
    commands.extend((0..DOTS).map(|dot| {
        let props = PropsUpdate {
            size: Some([DOT; 2]),
            radius: Some(DOT / 2.0),
            input: Some(InputMode::Pass),
            transform: Some(dot_at(dot)),
            ..PropsUpdate::default()
        };
        create(dot_of(surface, dot), props)
    }));
    commands
}

/// A stroke of the cross: turned 45 degrees about the middle of the button,
/// one way for the first, the other for the second.
fn cross(second: bool) -> Transform {
    let turn = if second { -45.0 } else { 45.0 };
    Transform::translate(SIZE / 2.0, SIZE / 2.0, 0.0).then(&Transform::rotate_z(turn).then(
        &Transform::translate(-STROKE[0] / 2.0, -STROKE[1] / 2.0, 0.0),
    ))
}

/// Where the button sits in the frame of the window: at the top right, half
/// over the top edge, or 8 px down in fullscreen, where the edge is the
/// screen's. A large one grows into the window and stays in the gap above.
/// With `room` it lies wholly above the edge: a dialog of GTK has its main
/// button there, a password window the end of its text. Over a title bar of
/// the program it keeps its own size, which ends above the buttons there.
fn place(placement: &Placement, zoom: f64) -> Transform {
    let over = placement.titled && placement.room.is_none() && !fills(placement);
    let zoom = if over { 1.0 } else { zoom };
    let top = if placement.room.is_some() {
        -(SIZE + REACH) * zoom
    } else if fills(placement) {
        INSET / 2.0
    } else {
        (-SIZE * zoom / 2.0).max(-GAP)
    };
    let inset = INSET * (2.0 * zoom - 1.0);
    let left = f64::from(placement.frame[0]) - SIZE * zoom - inset;
    chora_kit::zoom::at([left, top], zoom)
}

/// The updates that bring the button and the grip to another size of the
/// look: a dialog may have room for them now, or no more.
#[must_use]
pub fn resize(placement: &Placement, look: &Look) -> Vec<Command> {
    let shows = shows(placement, look.zoom);
    let mut commands = vec![Command::Update {
        id: button_of(&placement.id),
        props: PropsUpdate {
            transform: Some(place(placement, look.zoom)),
            visible: Some(shows),
            opacity: Some(if shows { 1.0 } else { 0.0 }),
            ..PropsUpdate::default()
        },
    }];
    if shows {
        commands.extend(colours(&placement.id, look));
    }
    commands
}

/// The updates that bring the button from what was sent to the placement:
/// it shows on a focused tile, at the top right of its frame, and fades in
/// when the focus comes to a tile that showed before. Without `sent` nothing
/// is known of it, so it is set also where it hides.
#[must_use]
pub fn updates(
    sent: Option<&Placement>,
    placement: &Placement,
    look: &Look,
    animate: bool,
) -> Vec<Command> {
    let id = button_of(&placement.id);
    let on = shows(placement, look.zoom);
    let was = sent.is_some_and(|sent| shows(sent, look.zoom));
    if !on {
        if sent.is_some() && !was {
            return Vec::new();
        }
        return vec![Command::Update {
            id,
            props: PropsUpdate {
                visible: Some(false),
                opacity: Some(0.0),
                ..PropsUpdate::default()
            },
        }];
    }
    let reshaped = sent.is_none_or(|s| {
        let place = |p: &Placement| (p.frame, fills(p), p.room.is_some(), p.titled);
        place(s) != place(placement)
    });
    if was && !reshaped {
        return Vec::new();
    }
    let fade = !was && animate && sent.is_some();
    let mut commands = vec![Command::Update {
        id: id.clone(),
        props: PropsUpdate {
            visible: Some(true),
            opacity: Some(if fade { 0.0 } else { 1.0 }),
            transform: Some(place(placement, look.zoom)),
            ..PropsUpdate::default()
        },
    }];
    commands.extend(colours(&placement.id, look));
    if fade {
        commands.push(Command::Animate {
            id,
            props: PropsUpdate {
                opacity: Some(1.0),
                ..PropsUpdate::default()
            },
            duration: FOCUS,
            easing: Easing::EaseOut,
        });
    }
    commands
}

/// The fill, hairline and marks of the button and of the grip.
fn colours(surface: &str, look: &Look) -> Vec<Command> {
    let pill = |id: String| Command::Update {
        id,
        props: PropsUpdate {
            color: Some(rgba(look.fill)),
            border: Some(Some(Border {
                width: 1.0,
                color: rgba(look.line),
            })),
            ..PropsUpdate::default()
        },
    };
    let dots = (0..DOTS).map(|dot| Command::Update {
        id: dot_of(surface, dot),
        props: PropsUpdate {
            color: Some(rgba(look.cross)),
            ..PropsUpdate::default()
        },
    });
    let mut commands = vec![pill(disc_of(surface)), pill(pill_of(surface))];
    commands.extend(strokes(surface, look.cross));
    commands.extend(dots);
    commands
}

/// The two strokes of the cross in a colour.
fn strokes(surface: &str, rgb: [f64; 3]) -> impl Iterator<Item = Command> {
    let id = surface.to_owned();
    [false, true]
        .into_iter()
        .map(move |second| Command::Update {
            id: stroke_of(&id, second),
            props: PropsUpdate {
                color: Some(rgba(rgb)),
                ..PropsUpdate::default()
            },
        })
}

/// The pointer comes over the button or leaves it: the cross turns to the
/// urgent colour, which says that this closes, and back.
#[must_use]
pub fn hover(surface: &str, look: &Look, over: bool) -> Vec<Command> {
    strokes(surface, if over { look.hot } else { look.cross }).collect()
}

#[cfg(test)]
mod tests;
