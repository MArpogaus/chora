//! The close button of the focused tile: a small round button on the top
//! edge, near the right corner, with a cross in it. A click closes the tile
//! (ti-58: the mouse reaches everything that the keys do). It shows on the
//! tile that has the focus and nowhere else, so that the desktop stays calm,
//! and shows in fullscreen too, inside the corner of the screen (ti-64).
//!
//! The nodes of a window, in its group above the clip: the group `tx-ID`,
//! which shows, hides and fades the button, and in it the clear square
//! `txd-ID`, which takes the click, over the disc `txc-ID` and the strokes
//! `txa-ID` and `txb-ID` of the cross. Left of the button sits the grip: the
//! clear `txg-ID` over a pill `txp-ID` with two bars `txh-ID` and `txi-ID`.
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

/// The size of the grip, and the gap between it and the button.
const GRIP_SIZE: [f64; 2] = [36.0, 20.0];
const GRIP_GAP: f64 = 4.0;

/// The length and the thickness of a bar of the grip, which sit one over
/// the other in its middle.
const BARS: [f64; 2] = [14.0, 2.0];

/// The diameter of the button, on the grid of 4.
const SIZE: f64 = 20.0;

/// How far the targets reach over the button and the grip on each side.
const REACH: f64 = 2.0;

/// How far the button sits from the right edge of the frame, and how far
/// it reaches over the top edge: half its height, so that it straddles the
/// border and takes 10 px of the gap, which is 12.
const INSET: f64 = 16.0;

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

fn bar_of(surface: &str, second: bool) -> String {
    format!("tx{}-{surface}", if second { 'i' } else { 'h' })
}

/// The place of a bar of the grip, relative to the button.
fn bar_at(second: bool) -> Transform {
    let middle = GRIP_SIZE[1] / 2.0;
    Transform::translate(
        -GRIP_GAP - GRIP_SIZE[0] / 2.0 - BARS[0] / 2.0,
        middle + if second { 2.0 } else { -4.0 },
        0.0,
    )
}

/// Whether a placement shows the button: the window with the focus, placed.
fn shows(placement: &Placement) -> bool {
    placement.at.is_some() && placement.mark == Mark::Focus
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
/// two bars.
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
    for second in [false, true] {
        commands.push(create(
            bar_of(surface, second),
            PropsUpdate {
                size: Some(BARS),
                radius: Some(BARS[1] / 2.0),
                input: Some(InputMode::Pass),
                transform: Some(bar_at(second)),
                ..PropsUpdate::default()
            },
        ));
    }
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
/// screen's.
fn place(placement: &Placement) -> Transform {
    let top = if fills(placement) {
        INSET / 2.0
    } else {
        -SIZE / 2.0
    };
    Transform::translate(f64::from(placement.frame[0]) - SIZE - INSET, top, 0.0)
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
    let on = shows(placement);
    let was = sent.is_some_and(shows);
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
    let reshaped = sent.is_none_or(|s| s.frame != placement.frame || fills(s) != fills(placement));
    if was && !reshaped {
        return Vec::new();
    }
    let fade = !was && animate && sent.is_some();
    let mut commands = vec![Command::Update {
        id: id.clone(),
        props: PropsUpdate {
            visible: Some(true),
            opacity: Some(if fade { 0.0 } else { 1.0 }),
            transform: Some(place(placement)),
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
    let bars = [false, true].map(|second| Command::Update {
        id: bar_of(surface, second),
        props: PropsUpdate {
            color: Some(rgba(look.cross)),
            ..PropsUpdate::default()
        },
    });
    let mut commands = vec![pill(disc_of(surface)), pill(pill_of(surface))];
    commands.extend(strokes(surface, look.cross));
    commands.extend(bars);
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
mod tests {
    use super::*;
    use crate::wm::States;

    const LOOK: Look = Look {
        fill: [0.1; 3],
        line: [0.2; 3],
        cross: [0.5; 3],
        hot: [0.9, 0.2, 0.2],
    };

    fn placed(mark: Mark) -> Placement {
        Placement {
            id: "s1".into(),
            at: Some([20, 20]),
            size: Some([300, 200]),
            states: States::default(),
            radius: 10,
            frame: [300, 200],
            border: 2,
            mark,
        }
    }

    fn visible(commands: &[Command]) -> Option<bool> {
        commands.iter().find_map(|c| match c {
            Command::Update { id, props } if id == "tx-s1" => props.visible,
            _ => None,
        })
    }

    #[test]
    fn only_the_focused_tile_shows_the_button() {
        let line = placed(Mark::Line);
        assert_eq!(visible(&updates(None, &line, &LOOK, true)), Some(false));
        assert_eq!(updates(Some(&line), &line, &LOOK, true), []);
        let focus = placed(Mark::Focus);
        assert_eq!(visible(&updates(None, &focus, &LOOK, true)), Some(true));
        assert_eq!(
            visible(&updates(Some(&focus), &line, &LOOK, true)),
            Some(false)
        );
        assert_eq!(updates(Some(&focus), &focus, &LOOK, true), []);
    }

    #[test]
    fn the_button_sits_on_the_top_edge_near_the_right_corner() {
        let commands = updates(None, &placed(Mark::Focus), &LOOK, true);
        let Command::Update { props, .. } = &commands[0] else {
            panic!("{commands:?}")
        };
        let at = props.transform.as_ref().expect("a place").translation_2d();
        assert_eq!(at, (300.0 - 20.0 - 16.0, -10.0));
    }

    #[test]
    fn a_window_has_a_grip_that_is_named_by_its_node_ti_60() {
        let ids: Vec<_> = nodes("s1", "g")
            .into_iter()
            .filter_map(|c| match c {
                Command::Create { id, .. } => Some(id),
                _ => None,
            })
            .collect();
        assert!(ids.contains(&"txg-s1".to_owned()), "{ids:?}");
        assert_eq!(grip_window_of("txg-s1"), Some("s1"));
        assert_eq!(grip_window_of("txd-s1"), None);
    }

    /// The button was 20 pixels wide and high for the pointer, the grip 20
    /// high (12-24); a target has 24 at least and keeps to itself.
    #[test]
    fn the_targets_of_the_pointer_have_24_pixels() {
        let boxes: Vec<_> = nodes("s1", "g")
            .into_iter()
            .filter_map(|c| match c {
                Command::Create { id, props, .. } if props.input != Some(InputMode::Pass) => {
                    let (x, y) = props.transform?.translation_2d();
                    Some((id, [x, y], props.size?))
                }
                _ => None,
            })
            .collect();
        let ids: Vec<_> = boxes.iter().map(|(id, ..)| id.as_str()).collect();
        assert_eq!(ids, ["txg-s1", "txd-s1"]);
        assert!(boxes.iter().all(|(.., [w, h])| *w >= 24.0 && *h >= 24.0));
        let [grip, close] = [&boxes[0], &boxes[1]];
        assert!(grip.1[0] + grip.2[0] <= close.1[0], "{boxes:?}");
    }

    #[test]
    fn a_tile_without_a_border_has_the_button_inside_its_corner_ti_64() {
        let mut full = placed(Mark::Focus);
        (full.border, full.radius) = (0, 0);
        let commands = updates(None, &full, &LOOK, true);
        let Command::Update { props, .. } = &commands[0] else {
            panic!("{commands:?}")
        };
        let at = props.transform.as_ref().expect("a place").translation_2d();
        assert_eq!(at, (300.0 - 20.0 - 16.0, 8.0));
        assert_eq!(props.visible, Some(true));
    }

    #[test]
    fn the_focus_fades_the_button_in_only_on_a_tile_that_showed_before() {
        let line = placed(Mark::Line);
        let focus = placed(Mark::Focus);
        let fades = |sent| {
            updates(sent, &focus, &LOOK, true)
                .iter()
                .any(|c| matches!(c, Command::Animate { id, .. } if id == "tx-s1"))
        };
        assert!(fades(Some(&line)));
        assert!(!fades(None));
    }

    #[test]
    fn a_reshaped_focused_tile_moves_the_button() {
        let focus = placed(Mark::Focus);
        let mut wide = focus.clone();
        wide.frame = [600, 200];
        assert_eq!(
            visible(&updates(Some(&focus), &wide, &LOOK, true)),
            Some(true)
        );
    }

    #[test]
    fn the_cross_turns_urgent_under_the_pointer_and_back() {
        let colors = |over| -> Vec<Option<[f64; 4]>> {
            hover("s1", &LOOK, over)
                .iter()
                .map(|c| match c {
                    Command::Update { props, .. } => props.color,
                    _ => None,
                })
                .collect()
        };
        assert_eq!(colors(true), [Some(rgba(LOOK.hot)); 2]);
        assert_eq!(colors(false), [Some(rgba(LOOK.cross)); 2]);
    }

    #[test]
    fn the_button_is_found_by_its_id() {
        assert_eq!(window_of("txd-s7"), Some("s7"));
        assert_eq!(window_of(&button_of("s7")), None);
        assert_eq!(window_of(&disc_of("s7")), None);
    }
}
