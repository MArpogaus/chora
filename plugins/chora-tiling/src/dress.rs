//! What a window wears besides its surface: the shadows under it, the
//! cross-fade of the focus mark and the motion of its group. The group of
//! a window holds, from the bottom: `ts` the shadow of an unfocused
//! window, `tf` the glow of the focused one in the accent colour, `tb` the border in
//! the line colour (or urgent), `tg` the gradient of the focus, and `tc`
//! the clip with the surface. `tf` and `tg` fade in and out with the mark.

use std::collections::BTreeMap;

use chora_scene::{Command, Easing, NodeKind, PropsUpdate, Transform, Uniform};

use crate::{
    closer,
    wm::{Mark, Placement},
};

/// The text of the shader of the shadows.
pub const SHADOW_SHADER: &str = include_str!("../shadow.frag");

/// How long a window takes to open, to move and to change its mark, and a
/// panel to fade in, in milliseconds.
pub const OPEN: f64 = 300.0;
pub const MOVE: f64 = 300.0;
pub const FOCUS: f64 = 120.0;
pub const FADE: f64 = 140.0;
/// How long the colours of the borders take to change when the config or
/// the theme gives them new ones, in milliseconds.
pub const RECOLOR: f64 = 600.0;
/// How long the frame, the borders and the shadows of a window take to reach new gaps, a new border width or new corners, and
/// the window to slide with them, in milliseconds.
pub const RESHAPE: f64 = RECOLOR;

/// The scale from which a window opens, about its centre, from no opacity at all (dj3a-6).
const OPEN_SCALE: f64 = 0.6;

/// Blur, offset down and opacity of the shadow of a window without the
/// focus and of the glow of the one with it; the glow has the accent colour
/// and no offset, so that it shows on a dark wallpaper too.
const SHADES: [(f64, f64, f64); 2] = [(12.0, 4.0, 0.25), (24.0, 0.0, 0.5)];

/// What `changes` needs besides the placement.
#[derive(Clone, Copy, Default)]
pub struct Dress<'a> {
    /// The colours of the border: accent, accent 2, line and urgent; none
    /// when the borders have no shader.
    pub colors: Option<&'a [[f64; 3]; 4]>,
    /// The colours of the close button of the focused tile; none leaves it
    /// hidden.
    pub button: Option<&'a closer::Look>,
    /// The colours the borders show now, when new `colors` come and the
    /// borders change over `RECOLOR` instead of at once; none sets them at
    /// once.
    pub fade_from: Option<&'a [[f64; 3]; 4]>,
    /// Whether the windows have shadows (`look.shadows`).
    pub shadows: bool,
    /// Whether changes move over time (`look.animations`).
    pub animate: bool,
    /// How far a window that a tag switch brings in slides, in pixels; the
    /// sign is the direction.
    pub slide: f64,
}

/// The id of the shadow of a window without the focus.
#[must_use]
pub fn shadow_of(surface: &str) -> String {
    format!("ts-{surface}")
}

/// The id of the glow of the focused window.
#[must_use]
pub fn glow_of(surface: &str) -> String {
    format!("tf-{surface}")
}

/// The id of the gradient border of the focused window.
#[must_use]
pub fn focus_of(surface: &str) -> String {
    format!("tg-{surface}")
}

/// The nodes of the two shadows of a window, hidden until it has a place;
/// the deep one starts transparent.
#[must_use]
pub fn shadow_nodes(surface: &str, shader: &str, parent: &str) -> Vec<Command> {
    let node = |id: String, opacity: f64| Command::Create {
        id,
        kind: NodeKind::Shader,
        parent: parent.into(),
        props: PropsUpdate {
            shader: Some(shader.into()),
            size: Some([1.0, 1.0]),
            visible: Some(false),
            opacity: Some(opacity),
            input: Some(chora_scene::InputMode::Pass),
            ..PropsUpdate::default()
        },
    };
    vec![node(shadow_of(surface), 1.0), node(glow_of(surface), 0.0)]
}

/// The updates of the geometry of the shadow and of the glow around a
/// placement; `accent` is the colour of the glow.
#[must_use]
pub fn shadow_updates(placement: &Placement, on: bool, accent: [f64; 3]) -> Vec<Command> {
    let width = f64::from(placement.border);
    let show = on && placement.border > 0;
    let [fw, fh] = placement.frame.map(f64::from);
    let boxed = [fw + 2.0 * width, fh + 2.0 * width];
    let radius = f64::from(placement.radius) + width;
    [
        (shadow_of(&placement.id), SHADES[0], [0.0; 3]),
        (glow_of(&placement.id), SHADES[1], accent),
    ]
    .into_iter()
    .map(|(id, (blur, down, opacity), [r, g, b])| {
        let pad = (blur * 1.5).ceil();
        let size = [boxed[0] + 2.0 * pad, boxed[1] + 2.0 * pad];
        Command::Update {
            id,
            props: PropsUpdate {
                visible: Some(show),
                size: Some(size),
                transform: Some(Transform::translate(-width - pad, -width - pad + down, 0.0)),
                uniforms: Some(BTreeMap::from([
                    ("color".to_owned(), Uniform::Vector(vec![r, g, b, opacity])),
                    ("radius".to_owned(), Uniform::Float(radius)),
                    ("blur".to_owned(), Uniform::Float(blur)),
                    ("box".to_owned(), Uniform::Vector(boxed.to_vec())),
                    ("logical".to_owned(), Uniform::Vector(size.to_vec())),
                ])),
                ..PropsUpdate::default()
            },
        }
    })
    .collect()
}

/// The change that opens a window: over `duration`, quick at first and settling, so that a tile grows and fades in and does not pop.
#[must_use]
pub fn open(id: String, props: PropsUpdate, duration: f64) -> Command {
    Command::Animate {
        id,
        props,
        duration,
        easing: Easing::EaseOut,
    }
}

/// A change of `props` of a node: at once, or over `duration`.
#[must_use]
pub fn change(id: String, props: PropsUpdate, animate: Option<f64>) -> Command {
    match animate {
        Some(duration) => Command::Animate {
            id,
            props,
            duration,
            easing: Easing::EaseInOut,
        },
        None => Command::Update { id, props },
    }
}

fn opacity(value: f64) -> PropsUpdate {
    PropsUpdate {
        opacity: Some(value),
        ..PropsUpdate::default()
    }
}

/// The cross-fade of the gradient border and of the deep shadow when the
/// mark of a window changes (or a window is new). `restyled` tells that
/// the border and the glow were updated: an update ends a fade that still
/// runs, so the opacity of the mark comes again at once.
#[must_use]
pub fn fade(
    sent: Option<&Placement>,
    placement: &Placement,
    animate: bool,
    restyled: bool,
) -> Vec<Command> {
    let focus = |p: &Placement| p.mark == Mark::Focus && p.border > 0;
    let now = focus(placement);
    let marked = sent.is_none_or(|s| focus(s) != now);
    if !marked && !restyled {
        return Vec::new();
    }
    let value = if now { 1.0 } else { 0.0 };
    let how = (marked && animate && sent.is_some_and(|s| s.at.is_some())).then_some(FOCUS);
    [focus_of(&placement.id), glow_of(&placement.id)]
        .into_iter()
        .map(|id| change(id, opacity(value), how))
        .collect()
}

/// The transform of a window group at a place, scaled about the middle of
/// its frame.
#[must_use]
pub fn scaled(at: [f64; 2], frame: [f64; 2], scale: f64) -> Transform {
    let centre = [frame[0] / 2.0, frame[1] / 2.0];
    Transform::translate(at[0] + centre[0], at[1] + centre[1], 0.0).then(
        &Transform::scale(scale, scale, 1.0)
            .then(&Transform::translate(-centre[0], -centre[1], 0.0)),
    )
}

/// The commands that put a window group at its place: a new window opens
/// from 60 % and from no opacity, eased out (dj3a-6: it popped in at 60 % in one frame; a tile that
/// is not ready is held until the ones that make room for it are, so that it never lies over them), a window that a tag switch brings back
/// slides in, a window that moved slides, and without `animate` every one
/// jumps. Every branch that is not an open carries the opacity 1: an update
/// ends an open that still runs where it stands (a rebuild after a reload
/// does this), and the window must not stay half transparent.
#[must_use]
pub fn place(
    sent: Option<&Placement>,
    placement: &Placement,
    at: [i32; 2],
    dress: &Dress,
) -> Vec<Command> {
    let group = format!("tw-{}", placement.id);
    let target = [f64::from(at[0]), f64::from(at[1])];
    let frame = placement.frame.map(f64::from);
    let end = Transform::translate(target[0], target[1], 0.0);
    let shown = |transform: Transform, opacity: Option<f64>| PropsUpdate {
        transform: Some(transform),
        visible: Some(true),
        opacity,
        ..PropsUpdate::default()
    };
    let to = |transform: Transform, opacity: Option<f64>| PropsUpdate {
        transform: Some(transform),
        opacity,
        ..PropsUpdate::default()
    };
    if !dress.animate || (placement.border == 0 && sent.is_none()) {
        return vec![Command::Update {
            id: group,
            props: shown(end, Some(1.0)),
        }];
    }
    match sent {
        None => vec![
            Command::Update {
                id: group.clone(),
                props: shown(scaled(target, frame, OPEN_SCALE), Some(0.0)),
            },
            open(group, to(end, Some(1.0)), OPEN),
        ],
        Some(s) if s.at.is_none() && dress.slide != 0.0 => vec![
            Command::Update {
                id: group.clone(),
                props: shown(
                    Transform::translate(target[0] + dress.slide, target[1], 0.0),
                    Some(1.0),
                ),
            },
            change(group, to(end, Some(1.0)), Some(MOVE)),
        ],
        Some(s) if s.at.is_none() => vec![Command::Update {
            id: group,
            props: shown(end, Some(1.0)),
        }],
        Some(s) => {
            let span = if s.frame == placement.frame && s.border == placement.border {
                MOVE
            } else {
                RESHAPE
            };
            vec![change(group, to(end, Some(1.0)), Some(span))]
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::wm::States;

    fn placed(at: Option<[i32; 2]>, mark: Mark) -> Placement {
        Placement {
            id: "s1".into(),
            at,
            size: Some([100, 80]),
            states: States::default(),
            radius: 10,
            frame: [100, 80],
            border: 2,
            mark,
        }
    }

    const ON: Dress<'static> = Dress {
        colors: None,
        fade_from: None,
        button: None,
        shadows: true,
        animate: true,
        slide: 0.0,
    };

    fn animated(commands: &[Command]) -> Vec<(&str, f64)> {
        commands
            .iter()
            .filter_map(|c| match c {
                Command::Animate { id, duration, .. } => Some((id.as_str(), *duration)),
                _ => None,
            })
            .collect()
    }

    /// An update of a node ends an animation of it that runs, so the focus
    /// mark that fades must come after the update of the ring.
    #[test]
    fn the_focus_fade_comes_after_the_ring_update_of_its_node() {
        let colors = [
            [0.5, 0.5, 0.9],
            [0.4, 0.4, 0.8],
            [0.2, 0.2, 0.4],
            [0.9, 0.2, 0.2],
        ];
        let dress = Dress {
            colors: Some(&colors),
            ..ON
        };
        let before = placed(Some([20, 20]), Mark::Focus);
        let after = placed(Some([20, 20]), Mark::Line);
        let commands = crate::commands::changes(Some(&before), &after, &dress);
        let node = focus_of("s1");
        let fade = commands
            .iter()
            .position(|c| matches!(c, Command::Animate { id, .. } if *id == node))
            .expect("the focus mark fades");
        let update = commands
            .iter()
            .rposition(|c| matches!(c, Command::Update { id, .. } if *id == node))
            .expect("the ring is updated");
        assert!(update < fade, "{commands:?}");
    }

    #[test]
    fn a_new_window_opens_over_the_open_time_from_its_open_scale() {
        let new = placed(Some([20, 20]), Mark::Focus);
        let commands = place(None, &new, [20, 20], &ON);
        assert_eq!(animated(&commands), [("tw-s1", OPEN)]);
        let Command::Update { props, .. } = &commands[0] else {
            panic!("{commands:?}")
        };
        assert_eq!(props.opacity, Some(0.0), "dj3a-6: it opens from nothing");
        assert_eq!(props.visible, Some(true));
    }

    /// dj1-5: a new tile grows in, it does not pop in at 94 % of its size.
    #[test]
    fn a_new_window_grows_in_from_well_below_its_tile() {
        let new = placed(Some([20, 20]), Mark::Focus);
        let commands = place(None, &new, [20, 20], &ON);
        let Command::Update { props, .. } = &commands[0] else {
            panic!("{commands:?}")
        };
        let (sx, sy) = props
            .transform
            .as_ref()
            .and_then(Transform::scale_2d)
            .unwrap();
        assert!(sx <= 0.75 && sy <= 0.75, "opens at {sx} x {sy} of its tile");
    }

    /// dj3a-6 (dm-23, dj2-15, dj1-6): a new tile grows and fades in, eased out, from its start rect: it did appear opaque at 60 % of its
    /// size in one frame (f2101), a pop.
    #[test]
    fn a_new_window_grows_and_fades_in_eased_out_from_nothing() {
        let new = placed(Some([20, 20]), Mark::Focus);
        let commands = place(None, &new, [20, 20], &ON);
        let Command::Update { props, .. } = &commands[0] else {
            panic!("{commands:?}")
        };
        assert!(
            props.opacity.is_some_and(|o| o <= 0.1),
            "the tile starts at an opacity of {:?}, not nothing: a pop",
            props.opacity
        );
        let Some(Command::Animate {
            props,
            easing,
            duration,
            ..
        }) = commands.get(1)
        else {
            panic!("{commands:?}")
        };
        assert_eq!(props.opacity, Some(1.0));
        assert!(*duration >= OPEN, "{duration}");
        assert!(
            matches!(easing, Easing::EaseOut),
            "a tile that opens starts fast and settles, {easing:?}"
        );
    }

    #[test]
    fn a_moved_window_slides_over_the_move_time_and_the_size_is_not_animated() {
        let before = placed(Some([20, 20]), Mark::Line);
        let after = placed(Some([300, 20]), Mark::Line);
        let commands = place(Some(&before), &after, [300, 20], &ON);
        assert_eq!(animated(&commands), [("tw-s1", MOVE)]);
        assert!(commands.iter().all(|c| match c {
            Command::Animate { props, .. } => props.size.is_none(),
            _ => true,
        }));
    }

    #[test]
    fn a_move_ends_an_open_that_still_runs_with_the_opacity_1() {
        let before = placed(Some([20, 20]), Mark::Line);
        let after = placed(Some([300, 20]), Mark::Line);
        let commands = place(Some(&before), &after, [300, 20], &ON);
        assert!(matches!(&commands[..], [Command::Animate { props, .. }]
            if props.opacity == Some(1.0)));
    }

    #[test]
    fn a_jump_ends_an_open_that_still_runs_with_the_opacity_1() {
        let off = Dress {
            animate: false,
            ..ON
        };
        let first = placed(Some([20, 20]), Mark::Focus);
        let hidden = placed(None, Mark::Line);
        for (sent, dress) in [(None, &off), (Some(&hidden), &ON)] {
            let commands = place(sent, &first, [20, 20], dress);
            assert!(
                matches!(&commands[..], [Command::Update { props, .. }]
                if props.opacity == Some(1.0) && props.visible == Some(true)),
                "{commands:?}"
            );
        }
    }

    #[test]
    fn a_window_that_a_tag_switch_brings_in_slides_from_the_side() {
        let away = placed(None, Mark::Line);
        let back = placed(Some([20, 20]), Mark::Line);
        let dress = Dress {
            slide: 1280.0,
            ..ON
        };
        let commands = place(Some(&away), &back, [20, 20], &dress);
        let Command::Update { props, .. } = &commands[0] else {
            panic!("{commands:?}")
        };
        let matrix = serde_json::to_value(props.transform.as_ref().unwrap()).unwrap();
        let from = matrix["matrix"][12].as_f64().unwrap();
        assert!((from - 1300.0).abs() < 1e-9, "{from}");
        assert_eq!(animated(&commands), [("tw-s1", MOVE)]);
    }

    #[test]
    fn without_animations_everything_jumps() {
        let off = Dress {
            animate: false,
            ..ON
        };
        let first = placed(Some([20, 20]), Mark::Focus);
        let other = placed(Some([30, 20]), Mark::Line);
        for (sent, now) in [(None, &first), (Some(&first), &other)] {
            let at = now.at.unwrap();
            let mut all = place(sent, now, at, &off);
            all.extend(fade(sent, now, false, false));
            assert!(animated(&all).is_empty(), "{all:?}");
        }
    }

    fn from_of(commands: &[Command], node: &str, animated: bool) -> Vec<[f64; 3]> {
        commands
            .iter()
            .filter_map(|c| match (c, animated) {
                (Command::Animate { id, props, .. }, true)
                | (Command::Update { id, props }, false)
                    if id == node =>
                {
                    match props.uniforms.as_ref()?.get("from")? {
                        Uniform::Vector(v) => Some([v[0], v[1], v[2]]),
                        _ => None,
                    }
                }
                _ => None,
            })
            .collect()
    }

    #[test]
    fn new_colours_fade_in_over_300_ms_from_the_old_ones() {
        let (old, new) = ([[0.1; 3]; 4], [[0.9; 3]; 4]);
        let window = placed(Some([20, 20]), Mark::Focus);
        let dress = Dress {
            colors: Some(&new),
            fade_from: Some(&old),
            ..ON
        };
        let commands = crate::commands::changes(None, &window, &dress);
        assert_eq!(from_of(&commands, "tg-s1", false), [[0.1; 3]]);
        assert_eq!(from_of(&commands, "tg-s1", true), [[0.9; 3]]);
        let fades: Vec<f64> = commands
            .iter()
            .filter_map(|c| match c {
                Command::Animate {
                    props, duration, ..
                } if props.uniforms.is_some() => Some(*duration),
                _ => None,
            })
            .collect();
        assert!(fades.len() >= 3, "{fades:?}");
        assert!(fades.iter().all(|d| *d >= 300.0), "{fades:?}");
        let at_once = Dress {
            fade_from: None,
            ..dress
        };
        let commands = crate::commands::changes(None, &window, &at_once);
        assert_eq!(from_of(&commands, "tg-s1", false), [[0.9; 3]]);
        assert_eq!(from_of(&commands, "tg-s1", true), Vec::<[f64; 3]>::new());
    }

    /// Demo-fix-b dm-23: a tile-in is a motion that a viewer reads: at least 250 ms and eased. dj3a-6: it fades in from nothing (the
    /// tile is held until the ones that make room for it have, so it is not see-through over a neighbour); a move stays opaque.
    #[test]
    fn a_tile_in_lasts_250_ms_or_more_is_eased_and_a_move_stays_opaque() {
        let new = placed(Some([20, 20]), Mark::Focus);
        let opened = place(None, &new, [20, 20], &ON);
        let before = placed(Some([20, 20]), Mark::Line);
        let after = placed(Some([300, 20]), Mark::Line);
        let moved = place(Some(&before), &after, [300, 20], &ON);
        for (commands, eased) in [(&opened, Easing::EaseOut), (&moved, Easing::EaseInOut)] {
            let [
                ..,
                Command::Animate {
                    duration,
                    easing,
                    props,
                    ..
                },
            ] = &commands[..]
            else {
                panic!("{commands:?}")
            };
            assert!(*duration >= 250.0, "{duration} ms");
            assert_eq!(*easing, eased);
            assert_eq!(props.opacity, Some(1.0));
        }
        let Command::Update { props, .. } = &opened[0] else {
            panic!("{opened:?}")
        };
        assert_eq!(
            props.opacity,
            Some(0.0),
            "dj3a-6: a window opens from nothing"
        );
    }

    /// Demo-fix-b dm-24: a change of the gaps, of the border width or of the corners is a fade of the frame, the borders and the
    /// shadows over at least 300 ms, never a jump; the window slides with them.
    #[test]
    fn a_reshape_fades_the_frame_the_borders_and_the_shadows_over_300_ms_or_more() {
        let old = placed(Some([20, 20]), Mark::Focus);
        let new = Placement {
            frame: [140, 100],
            border: 6,
            ..placed(Some([32, 32]), Mark::Focus)
        };
        let colours = [[0.9; 3]; 4];
        let dress = Dress {
            colors: Some(&colours),
            ..ON
        };
        let commands = crate::commands::changes(Some(&old), &new, &dress);
        let moves: Vec<(&str, f64)> = animated(&commands);
        for node in ["tw-s1", "tc-s1", "tb-s1", "tg-s1", "ts-s1", "tf-s1"] {
            let got = moves.iter().find(|(id, _)| *id == node);
            assert!(got.is_some_and(|(_, d)| *d >= 300.0), "{node}: {moves:?}");
        }
        let at_once_sizes = commands.iter().filter(|c| matches!(c, Command::Update { id, props } if id != "s1" && props.size.is_some() && props.visible.is_none() && !id.starts_with("ts-") ));
        assert_eq!(at_once_sizes.count(), 0, "{commands:?}");
        let off = Dress {
            animate: false,
            ..dress
        };
        assert_eq!(
            animated(&crate::commands::changes(Some(&old), &new, &off)),
            Vec::<(&str, f64)>::new()
        );
    }

    /// dm-23, dj2-15: a tile that gets a new size shows its surface (the
    /// buffer the client committed at the new size) fitted to the animated
    /// box, never a box with a bare strip in it: along an axis that shrinks
    /// the surface starts at old frame / new frame and comes to 1 with the
    /// box; along an axis that grows the buffer is resized, not scaled (the
    /// glyphs of a terminal that grows are not squashed), and the box
    /// reveals it.
    #[test]
    fn a_resized_window_shows_its_surface_scaled_to_the_animated_box() {
        let old = placed(Some([20, 20]), Mark::Line);
        let new = Placement {
            frame: [50, 160],
            size: Some([50, 160]),
            ..placed(Some([20, 20]), Mark::Line)
        };
        let commands = crate::commands::changes(Some(&old), &new, &ON);
        let on_surface: Vec<&Command> = commands
            .iter()
            .filter(|c| matches!(c, Command::Update { id, .. } | Command::Animate { id, .. } if id == "tz-s1"))
            .collect();
        let scale = |c: &&Command| match c {
            Command::Update { props, .. } | Command::Animate { props, .. } => {
                props.transform.as_ref().and_then(Transform::scale_2d)
            }
            _ => None,
        };
        assert_eq!(
            on_surface.first().and_then(scale),
            Some((2.0, 1.0)),
            "starts at the old frame over the new: {commands:?}"
        );
        assert!(
            matches!(on_surface.last(), Some(Command::Animate { duration, .. }) if *duration >= 300.0),
            "{commands:?}"
        );
        assert_eq!(on_surface.last().and_then(scale), Some((1.0, 1.0)));
        let same = crate::commands::changes(Some(&old), &placed(Some([40, 20]), Mark::Line), &ON);
        assert!(
            same.iter().all(|c| !matches!(c, Command::Update { id, .. } | Command::Animate { id, .. } if id == "tz-s1")),
            "a move alone leaves the surface: {same:?}"
        );
    }

    #[test]
    fn the_mark_cross_fades_in_120_ms() {
        let line = placed(Some([20, 20]), Mark::Line);
        let focus = placed(Some([20, 20]), Mark::Focus);
        let commands = fade(Some(&line), &focus, true, false);
        assert_eq!(animated(&commands), [("tg-s1", 120.0), ("tf-s1", 120.0)]);
        assert_eq!(fade(Some(&focus), &focus, true, false), []);
    }

    #[test]
    fn the_shadows_are_as_the_design_has_them() {
        let updates = shadow_updates(&placed(Some([0, 0]), Mark::Focus), true, [0.5; 3]);
        let sizes: Vec<[f64; 2]> = updates
            .iter()
            .filter_map(|c| match c {
                Command::Update { props, .. } => props.size,
                _ => None,
            })
            .collect();
        assert_eq!(sizes, [[140.0, 120.0], [176.0, 156.0]]);
        let none = shadow_updates(&placed(Some([0, 0]), Mark::Focus), false, [0.5; 3]);
        assert!(none.iter().all(|c| matches!(c,
            Command::Update { props, .. } if props.visible == Some(false))));
    }
}
