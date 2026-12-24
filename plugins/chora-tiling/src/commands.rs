//! Scene commands that place, dress and hide the windows of tiling.

use std::collections::BTreeMap;

use crate::{
    NAME, closer, config,
    dress::{self, Dress},
    wm::{Mark, Placement, States, Wm},
};
use chora_scene::{
    Border, Clip, Command, Easing, InputMode, NodeKind, PropsUpdate, ToplevelState, Transform,
    Uniform,
};

use serde_json::Value;

/// The window that a drag takes: the window of tiling that asked for a
/// move, from its title bar for example, else the window `under` the
/// pointer, which may be another window where windows overlap.
pub(super) fn taken(
    asked: Option<String>,
    ours: impl Fn(&str) -> bool,
    under: impl FnOnce() -> Option<String>,
) -> Option<String> {
    match asked {
        Some(id) => ours(&id).then_some(id),
        None => under(),
    }
}

/// The prefix of the id of the group that frames a window.
pub(super) const GROUP: &str = "tw-";

/// The id of the node that clips a window to its corners.
pub(super) fn clip_of(surface: &str) -> String {
    format!("tc-{surface}")
}

/// The id of the node that scales the surface of a window to its box: no update of the surface itself ends the animation of the scale.
pub(super) fn fit_of(surface: &str) -> String {
    format!("tz-{surface}")
}

/// The id of the node that draws the border of a window.
pub(super) fn border_of(surface: &str) -> String {
    format!("tb-{surface}")
}

/// The nodes of a new window: the group that carries it, the border, the
/// clip and the node that fits the surface to it.
pub(super) fn frame_nodes(
    surface: &str,
    border: Option<&str>,
    shadow: Option<&str>,
) -> Vec<Command> {
    let create = |id: String, kind, parent: String, props| Command::Create {
        id,
        kind,
        parent,
        props,
    };
    let hidden = PropsUpdate {
        size: Some([1.0, 1.0]),
        visible: Some(false),
        ..PropsUpdate::default()
    };
    let mut nodes = vec![create(
        group_of(surface),
        NodeKind::Group,
        NAME.into(),
        hidden.clone(),
    )];
    if let Some(shader) = shadow {
        nodes.extend(dress::shadow_nodes(surface, shader, &group_of(surface)));
    }
    if let Some(shader) = border {
        let props = PropsUpdate {
            shader: Some(shader.into()),
            input: Some(InputMode::Pass),
            ..hidden
        };
        nodes.push(create(
            border_of(surface),
            NodeKind::Shader,
            group_of(surface),
            props.clone(),
        ));
        let focus = PropsUpdate {
            opacity: Some(0.0),
            ..props
        };
        nodes.push(create(
            dress::focus_of(surface),
            NodeKind::Shader,
            group_of(surface),
            focus,
        ));
    }
    let sized = PropsUpdate {
        size: Some([1.0, 1.0]),
        ..PropsUpdate::default()
    };
    for (id, parent) in [
        (clip_of(surface), group_of(surface)),
        (fit_of(surface), clip_of(surface)),
    ] {
        nodes.push(create(id, NodeKind::Group, parent, sized.clone()));
    }
    nodes.extend(closer::nodes(surface, &group_of(surface)));
    nodes
}

/// A shader of the plugin, written into the runtime directory of the user;
/// none when there is none.
pub(super) fn runtime_shader(name: &str, text: &str) -> Option<String> {
    let path = chora_kit::runtime_file("chora-tiling", name, text).ok()?;
    Some(path.to_string_lossy().into_owned())
}

/// The id of the group of a window: it holds the surface, clips it to the
/// rounded corners and carries its position.
pub(super) fn group_of(surface: &str) -> String {
    format!("{GROUP}{surface}")
}

/// Whether an answered request takes the window out of tiling: the core
/// accepted a `move` to a parent that is not the tiling group. A rejected
/// transaction leaves the window managed (D31).
pub(super) fn leaves_tiling(applied: bool, action: &str, args: &Value) -> bool {
    applied
        && action == "move"
        && args
            .get("parent")
            .and_then(Value::as_str)
            .is_some_and(|parent| parent != NAME)
}

/// The answer to a request of another client for one of the windows
/// (D31): the commands that do it. `focus` goes through the model and
/// answers without commands. `None`: the action, for example `resize`,
/// stays unanswered; `kit::wm::book` answers `update` (D58).
pub(super) fn answers(wm: &mut Wm, node: &str, action: &str, args: &Value) -> Option<Vec<Command>> {
    match action {
        "focus" => {
            wm.focus(node);
            Some(Vec::new())
        }
        "close" => Some(vec![Command::Close {
            surface: node.into(),
        }]),
        "move" => Some(vec![Command::Move {
            id: node.into(),
            parent: args.get("parent").and_then(Value::as_str).map(|p| {
                if p == NAME {
                    group_of(node)
                } else {
                    p.to_owned()
                }
            }),
            index: args
                .get("index")
                .and_then(Value::as_u64)
                .and_then(|i| usize::try_from(i).ok()),
        }]),
        _ => None,
    }
}

/// The update that gives a new window a style.
pub(super) fn styled(style: &config::Style, surface: &str) -> Command {
    Command::Update {
        id: surface.into(),
        props: PropsUpdate {
            opacity: Some(style.opacity),
            effects: Some(style.effects.clone()),
            ..PropsUpdate::default()
        },
    }
}

/// The commands that bring a window from what was sent to its placement. A
/// window that was hidden gets its whole dress again, since nothing of it
/// followed the focus and the theme meanwhile.
/// `colors` are the colours of the palette when the window has a border.
pub(super) fn changes(
    sent: Option<&Placement>,
    placement: &Placement,
    dress: &Dress,
) -> Vec<Command> {
    let id = &placement.id;
    let Some(at) = placement.at else {
        return hide(sent, id);
    };
    let mut commands = Vec::new();
    if sent.is_none_or(|s| s.size != placement.size || s.states != placement.states) {
        commands.push(configure(id, placement.size, placement.states));
    }
    if sent.is_none_or(|s| s.at != placement.at) {
        commands.extend(dress::place(sent, placement, at, dress));
    }
    let sent = sent.filter(|s| s.at.is_some());
    let reshaping = reshaping(sent, placement, dress);
    commands.extend(clip_updates(sent, placement, reshaping));
    commands.extend(surface_fit(sent, placement, reshaping));
    if let Some(look) = dress.button {
        commands.extend(closer::updates(sent, placement, look, dress.animate));
    }
    if let Some(colors) = dress.colors {
        commands.extend(border_commands(sent, placement, dress, colors, reshaping));
    }
    commands
}

/// Whether a window that shows already gets new gaps, a new border width or new corners, which its frame, borders and
/// shadows fade to.
fn reshaping(sent: Option<&Placement>, placement: &Placement, dress: &Dress) -> bool {
    dress.animate
        && sent.is_some_and(|s| {
            s.frame != placement.frame
                || s.border != placement.border
                || s.radius != placement.radius
        })
}

/// The updates of the clip of a window: its size (over `dress::RESHAPE` when `reshaping`) and its corners.
fn clip_updates(sent: Option<&Placement>, placement: &Placement, reshaping: bool) -> Vec<Command> {
    let id = &placement.id;
    let reshaped = sent.is_none_or(|s| s.frame != placement.frame);
    let rounded = sent.is_none_or(|s| s.radius != placement.radius);
    let size = PropsUpdate {
        size: Some(placement.frame.map(f64::from)),
        ..PropsUpdate::default()
    };
    let mut props = PropsUpdate::default();
    if reshaped && !reshaping {
        props.size = size.size;
    }
    if rounded {
        props.clip = Some((placement.radius > 0).then(|| Clip {
            radius: f64::from(placement.radius),
        }));
    }
    let mut commands = Vec::new();
    if props.size.is_some() || rounded {
        commands.push(update(clip_of(id), props));
    }
    if reshaped && reshaping {
        commands.push(dress::change(clip_of(id), size, Some(dress::RESHAPE)));
    }
    commands
}

/// A window that gets a new frame shows its surface, which the client has
/// redrawn at the new size, fitted to the box that animates: along an axis
/// that shrinks it starts at the old frame over the new and comes to 1 with
/// the box, so that the box never holds a bare strip (dm-23); along an axis
/// that grows the buffer is resized, not scaled, and the box reveals it
/// (dj2-15).
fn surface_fit(sent: Option<&Placement>, placement: &Placement, reshaping: bool) -> Vec<Command> {
    let Some(old) = sent.filter(|s| reshaping && s.frame != placement.frame) else {
        return Vec::new();
    };
    let [sx, sy] = [0, 1].map(|axis| {
        (f64::from(old.frame[axis]) / f64::from(placement.frame[axis].max(1))).max(1.0)
    });
    let to = |transform| PropsUpdate {
        transform: Some(transform),
        ..PropsUpdate::default()
    };
    vec![
        update(fit_of(&placement.id), to(Transform::scale(sx, sy, 1.0))),
        dress::change(
            fit_of(&placement.id),
            to(Transform::IDENTITY),
            Some(dress::RESHAPE),
        ),
    ]
}

/// The commands of the borders, the shadows and the mark of a window: set at once, or the old colours on the old frame and
/// then an animation of every node to the new ones.
fn border_commands(
    sent: Option<&Placement>,
    placement: &Placement,
    dress: &Dress,
    colors: &[[f64; 3]; 4],
    reshaping: bool,
) -> Vec<Command> {
    let first = dress
        .fade_from
        .filter(|old| *old != colors)
        .unwrap_or(colors);
    let restyled = first != colors
        || sent.is_none_or(|s| {
            s.frame != placement.frame
                || s.radius != placement.radius
                || s.border != placement.border
                || s.mark != placement.mark
        });
    let fading = restyled && (first != colors || reshaping);
    let from = sent.filter(|_| reshaping).unwrap_or(placement);
    let mut commands = Vec::new();
    if restyled && (!fading || first != colors) {
        commands.extend(border_updates(from, first));
        commands.extend(dress::shadow_updates(from, dress.shadows, first[0]));
    }
    if fading {
        commands.extend(recolor(placement, colors, dress.shadows));
    } else {
        commands.extend(dress::fade(sent, placement, dress.animate, restyled));
    }
    commands
}

/// The animations that take the borders of a window, which show the old
/// colours, to `colors` in `dress::RECOLOR` ms: the updates of the ring,
/// the gradient of the focus and the glow, each as an animation (an
/// animation ends with the whole set of its uniforms). A border that shows
/// is visible from the first frame of it, since an animation sets `visible`
/// at its end only and an update may cut it short.
fn recolor(placement: &Placement, colors: &[[f64; 3]; 4], shadows: bool) -> Vec<Command> {
    let mut updates = border_updates(placement, colors);
    updates.extend(dress::shadow_updates(placement, shadows, colors[0]));
    updates
        .into_iter()
        .flat_map(|command| match command {
            Command::Update { id, mut props } => {
                let shown = PropsUpdate {
                    visible: props.visible.take_if(|on| *on),
                    ..PropsUpdate::default()
                };
                if id == dress::focus_of(&placement.id) || id == dress::glow_of(&placement.id) {
                    props.opacity = Some(f64::from(
                        placement.mark == Mark::Focus && placement.border > 0,
                    ));
                }
                let show = shown.visible.map(|_| update(id.clone(), shown));
                let fade = Command::Animate {
                    id,
                    props,
                    duration: dress::RECOLOR,
                    easing: Easing::EaseInOut,
                };
                show.into_iter().chain([fade]).collect()
            }
            _ => Vec::new(),
        })
        .collect()
}

pub(super) fn update(id: String, props: PropsUpdate) -> Command {
    Command::Update { id, props }
}

/// The updates of the two border nodes of a window: the ring in the line
/// colour (urgent for a window that asked for attention) and the gradient
/// of the focus, which shows through its opacity.
pub(super) fn border_updates(placement: &Placement, colors: &[[f64; 3]; 4]) -> Vec<Command> {
    let line = match placement.mark {
        Mark::Urgent => colors[3],
        Mark::Line | Mark::Focus => colors[2],
    };
    vec![
        ring_update(border_of(&placement.id), placement, [line, line]),
        ring_update(
            dress::focus_of(&placement.id),
            placement,
            [colors[0], colors[1]],
        ),
    ]
}

/// The update of a border node: its size and place around the window, its
/// colours and whether it shows. The plain border in the first colour shows
/// when the watchdog of the core took the shader.
pub(super) fn ring_update(
    node: String,
    placement: &Placement,
    [from, to]: [[f64; 3]; 2],
) -> Command {
    let width = f64::from(placement.border);
    let color = |[r, g, b]: [f64; 3]| Uniform::Vector(vec![r, g, b, 1.0]);
    let [w, h] = placement.frame.map(f64::from);
    update(
        node,
        PropsUpdate {
            visible: Some(placement.border > 0),
            size: Some([w + 2.0 * width, h + 2.0 * width]),
            transform: Some(Transform::translate(-width, -width, 0.0)),
            radius: Some(f64::from(placement.radius) + width),
            border: Some(Some(Border {
                width,
                color: [from[0], from[1], from[2], 1.0],
            })),
            uniforms: Some(BTreeMap::from([
                ("from".to_owned(), color(from)),
                ("to".to_owned(), color(to)),
                (
                    "radius".to_owned(),
                    Uniform::Float(f64::from(placement.radius) + width),
                ),
                ("width".to_owned(), Uniform::Float(width)),
                (
                    "logical".to_owned(),
                    Uniform::Vector(vec![w + 2.0 * width, h + 2.0 * width]),
                ),
            ])),
            ..PropsUpdate::default()
        },
    )
}

/// The update from the saved meta of a node to its new meta. A key that
/// went stays in the core; the restore skips it.
pub(super) fn meta_change(
    saved: Option<&BTreeMap<String, String>>,
    id: &str,
    meta: &BTreeMap<String, String>,
) -> Option<Command> {
    (saved != Some(meta)).then(|| Command::Update {
        id: id.into(),
        props: PropsUpdate {
            meta: Some(meta.clone()),
            ..PropsUpdate::default()
        },
    })
}

/// Hides a window that showed or is new to the core, and takes its focus
/// state away.
pub(super) fn hide(sent: Option<&Placement>, id: &str) -> Vec<Command> {
    if sent.is_some_and(|s| s.at.is_none()) {
        return Vec::new();
    }
    let mut commands = Vec::new();
    if let Some(sent) = sent.filter(|s| s.states.activated) {
        let states = States {
            activated: false,
            ..sent.states
        };
        commands.push(configure(id, sent.size, states));
    }
    commands.push(Command::Update {
        id: group_of(id),
        props: PropsUpdate {
            visible: Some(false),
            ..PropsUpdate::default()
        },
    });
    commands
}

pub(super) fn configure(id: &str, size: Option<[i32; 2]>, states: States) -> Command {
    let states = [
        (states.tiled, ToplevelState::Tiled),
        (states.maximized, ToplevelState::Maximized),
        (states.fullscreen, ToplevelState::Fullscreen),
        (states.activated, ToplevelState::Activated),
    ];
    Command::Configure {
        surface: id.into(),
        size,
        states: states
            .into_iter()
            .filter(|(on, _)| *on)
            .map(|(_, s)| s)
            .collect(),
    }
}
