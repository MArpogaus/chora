//! The burn: for each window a snapshot of it burns to ashes over its
//! place, while the window itself is hidden. The commands of one burn are
//! built here, from the windows that a query found.

use std::collections::BTreeMap;

use chora_scene::{Command, Easing, NodeKind, NodeTexture, PropsUpdate, Transform, Uniform};

use serde::{Deserialize, Serialize};
use serde_json::Value;

/// What becomes of the windows after the burn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum After {
    /// They stay hidden, listed by `state.get`, until `restore`.
    #[default]
    Hide,
    /// They are asked to close.
    Close,
    /// They show again: a dry run.
    Keep,
}

/// A window to burn.
#[derive(Clone, Debug, PartialEq)]
pub struct Window {
    /// The surface node.
    pub id: String,
    /// The output that shows it, with its box on that output.
    pub output: String,
    /// `[x, y, width, height]` in logical pixels of the output.
    pub rect: [f64; 4],
    /// Its opacity before the burn, which `Keep` and `restore` set again.
    pub opacity: f64,
}

/// The hidden windows as the state file keeps them: the id and the opacity
/// to show again, with the `session` of the core that has them (the ids
/// start again with a new core).
#[must_use]
pub fn kept(windows: &[Window], session: &str) -> Value {
    let windows: Vec<Value> = (windows.iter())
        .map(|w| serde_json::json!({"id": w.id, "opacity": w.opacity}))
        .collect();
    serde_json::json!({"session": session, "windows": windows})
}

/// The windows of a state file of the same `session`; what is not a
/// window of it is left out.
#[must_use]
pub fn unkept(text: &str, session: &str) -> Vec<Window> {
    let Ok(file) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    if file["session"].as_str() != Some(session) {
        return Vec::new();
    }
    let Some(items) = file["windows"].as_array() else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|item| {
            Some(Window {
                id: item["id"].as_str()?.to_owned(),
                output: String::new(),
                rect: [0.0; 4],
                opacity: item["opacity"].as_f64().unwrap_or(1.0),
            })
        })
        .collect()
}

/// The path of the shader of a burn: it reads the snapshot `win` of a
/// window and burns it to ashes by `progress`.
#[derive(Clone, Debug)]
pub struct Shaders {
    /// The path of the fragment shader.
    pub burn: String,
    /// The path of the shader of the fire of a pane.
    pub fire: String,
}

/// The windows of the nodes of a `scene.query`, the named ones only when
/// `only` is not empty. A window that shows on no output (a card of mc
/// behind the shown one) has no box: it burns no flame, but it hides and
/// closes with the others. A window at opacity 0 is hidden already.
#[must_use]
pub fn windows(nodes: &[Value], only: &[String]) -> Vec<Window> {
    let mut found = Vec::new();
    for node in nodes {
        let Some(id) = node["id"].as_str() else {
            continue;
        };
        if !only.is_empty() && !only.iter().any(|name| name == id) {
            continue;
        }
        let opacity = node["opacity"].as_f64().unwrap_or(1.0);
        if opacity <= 0.0 {
            continue;
        }
        let (output, rect) = node["rects"]
            .as_object()
            .and_then(|rects| {
                rects.iter().find_map(|(output, rect)| {
                    let rect: Vec<f64> =
                        rect.as_array()?.iter().filter_map(Value::as_f64).collect();
                    let rect: [f64; 4] = rect.try_into().ok()?;
                    (rect[2] > 0.0 && rect[3] > 0.0).then(|| (output.clone(), rect))
                })
            })
            .unwrap_or_default();
        found.push(Window {
            id: id.to_owned(),
            output,
            rect,
            opacity,
        });
    }
    found
}

impl Window {
    /// It has a box on an output, so a flame burns over it.
    #[must_use]
    pub fn seen(&self) -> bool {
        self.rect[2] > 0.0 && self.rect[3] > 0.0
    }
}

/// The id of the node over the window `index` of burn `burn`.
#[must_use]
pub fn node_id(burn: u32, index: usize) -> String {
    format!("fx-{burn}-{index}")
}

fn uniforms(window: &str, progress: f64) -> BTreeMap<String, Uniform> {
    BTreeMap::from([
        ("progress".to_owned(), Uniform::Float(progress)),
        (
            "win".to_owned(),
            Uniform::Texture(NodeTexture {
                node: window.to_owned(),
            }),
        ),
    ])
}

/// The commands that start a burn: a shader node over each window, which
/// keeps a snapshot of the window and burns it by an animated `progress`
/// from 0 to 1. Returns the ids of the nodes.
#[must_use]
pub fn start(
    burn: u32,
    windows: &[Window],
    shaders: &Shaders,
    duration_ms: u64,
) -> (Vec<Command>, Vec<String>) {
    let windows: Vec<&Window> = windows.iter().filter(|w| w.seen()).collect();
    let mut commands = Vec::new();
    let mut nodes = Vec::new();
    for (index, window) in windows.iter().enumerate() {
        let id = node_id(burn, index);
        let [x, y, width, height] = window.rect;
        commands.push(Command::Create {
            id: id.clone(),
            kind: NodeKind::Shader,
            parent: format!("screen:{}", window.output),
            props: PropsUpdate {
                size: Some([width, height]),
                transform: Some(Transform::translate(x, y, 0.0)),
                shader: Some(shaders.burn.clone()),
                snapshot: Some(true),
                uniforms: Some(uniforms(&window.id, 0.0)),
                ..PropsUpdate::default()
            },
        });
        nodes.push(id);
    }
    for (id, window) in nodes.iter().zip(&windows) {
        commands.push(Command::Animate {
            id: id.clone(),
            props: PropsUpdate {
                uniforms: Some(uniforms(&window.id, 1.0)),
                ..PropsUpdate::default()
            },
            duration: f64::from(u32::try_from(duration_ms).unwrap_or(u32::MAX)),
            easing: Easing::Linear,
        });
    }
    (commands, nodes)
}

/// The requests that set the opacity of windows, through their owners
/// (D58): `hidden` sets 0, else each one back to what it was.
#[must_use]
pub fn opacity(windows: &[Window], hidden: bool) -> Vec<Command> {
    windows
        .iter()
        .map(|window| Command::Update {
            id: window.id.clone(),
            props: PropsUpdate {
                opacity: Some(if hidden { 0.0 } else { window.opacity }),
                ..PropsUpdate::default()
            },
        })
        .collect()
}

/// The commands that end a burn: its nodes go, and with them the
/// snapshots.
#[must_use]
pub fn end(nodes: &[String]) -> Vec<Command> {
    nodes
        .iter()
        .map(|id| Command::Remove {
            id: id.clone(),
            to: None,
        })
        .collect()
}

/// The windows of the surfaces `ids`, to close.
#[must_use]
pub fn surfaces(ids: &[String]) -> Vec<Window> {
    (ids.iter())
        .map(|id| Window {
            id: id.clone(),
            output: String::new(),
            rect: [0.0; 4],
            opacity: 1.0,
        })
        .collect()
}

/// The apps that a burn of the panes and the `standing` windows closes:
/// the surfaces behind the panes and the windows that stand.
#[must_use]
pub fn to_close(nodes: &[Value], panes: &[Pane], standing: &[Window]) -> Vec<String> {
    let mut apps: Vec<String> = panes.iter().flat_map(|p| p.surfaces(nodes)).collect();
    apps.extend(standing.iter().map(|w| w.id.clone()));
    apps.sort();
    apps.dedup();
    apps
}

/// The end of a burn that played: the commands, and the windows and panes
/// that stay hidden until `restore`. `close` asks the apps of `surfaces`
/// (else the windows) to close and keeps all that burned hidden: a burned
/// pane never shows again, and a window whose app does not close stays
/// out of sight instead of showing whole for a frame.
#[must_use]
pub fn ended(after: After, windows: &[Window], surfaces: &[String]) -> (Vec<Command>, Vec<Window>) {
    match after {
        After::Hide => (Vec::new(), windows.to_vec()),
        After::Keep => (opacity(windows, false), Vec::new()),
        After::Close if surfaces.is_empty() => (close(windows), windows.to_vec()),
        After::Close => (close(&self::surfaces(surfaces)), windows.to_vec()),
    }
}

/// The requests that close windows.
#[must_use]
pub fn close(windows: &[Window]) -> Vec<Command> {
    windows
        .iter()
        .map(|window| Command::Close {
            surface: window.id.clone(),
        })
        .collect()
}

/// The id prefixes of the panes of a look in 3D (construct, dm-3): the
/// faces of its cube, the windows that float on them, the cards of a
/// cylinder, the notes, the panes of windows in the space, the panes
/// of window managers (their output) and of plugins (their scene). A burn of
/// everything burns them where they stand, in the plane of each, with a
/// glow around them; their owner hides them on request (D58).
pub const PANES: [&str; 7] = [
    "construct-cube-face-",
    "construct-cube-float-",
    "construct-cylinder-",
    "construct-note-",
    "construct-pane-",
    "construct-manager-",
    "construct-plugin-",
];

/// A pane of a look in 3D to burn.
#[derive(Clone, Debug, PartialEq)]
pub struct Pane {
    /// The node of the pane, its parent and its size.
    pub id: String,
    pub parent: String,
    pub size: [f64; 2],
    /// Its transform in the parent, as the matrix of the scene.
    pub matrix: [f64; 16],
    /// The node whose picture the pane shows: the node that its shader
    /// reads, else the pane itself.
    pub source: String,
    /// The output whose picture the pane or a node in it shows (a face of
    /// the cube and the pane of a window manager show a virtual output):
    /// the windows on it are behind the pane.
    pub output: Option<String>,
    /// Whether it shows on a screen now, and its opacity before the burn.
    pub seen: bool,
    pub opacity: f64,
}

/// The panes among the nodes of a `scene.query`: the nodes of `PANES`, not their mirror images
/// or the shader nodes that show their source, with a size, a transform and
/// a parent. What a pane is made of, such as the surface and the word of a
/// free seat, burns with it. A pane that shows on no screen
/// (a face turned away) burns no fire, but it hides with the others.
#[must_use]
pub fn panes(nodes: &[Value]) -> Vec<Pane> {
    nodes
        .iter()
        .filter_map(|node| {
            let id = node["id"].as_str()?;
            let names_a_pane = |id: &str| PANES.iter().any(|p| id.starts_with(p));
            if !names_a_pane(id)
                || node["parent"].as_str().is_some_and(names_a_pane)
                || id.ends_with("-mirror")
                || id.ends_with("-source")
            {
                return None;
            }
            let opacity = node["opacity"].as_f64().unwrap_or(1.0);
            if opacity <= 0.0 {
                return None;
            }
            let size: Vec<f64> = node["size"]
                .as_array()?
                .iter()
                .filter_map(Value::as_f64)
                .collect();
            let size: [f64; 2] = size.try_into().ok()?;
            let matrix: Vec<f64> = node["transform"]["matrix"].as_array().map_or_else(
                || Transform::IDENTITY.matrix().to_vec(),
                |m| m.iter().filter_map(Value::as_f64).collect(),
            );
            let matrix: [f64; 16] = matrix.try_into().ok()?;
            let source = (node["uniforms"].as_object())
                .and_then(|u| u.values().find_map(|v| v["node"].as_str()))
                .unwrap_or(id);
            let output_of = |node: &Value| {
                (node["uniforms"].as_object())
                    .and_then(|u| u.values().find_map(|v| v["output"].as_str()))
                    .map(str::to_owned)
            };
            let output = output_of(node).or_else(|| {
                (nodes.iter())
                    .filter(|n| n["parent"] == id)
                    .find_map(output_of)
            });
            let seen = node["visible"].as_bool() != Some(false)
                && node["rects"].as_object().is_some_and(|rects| {
                    rects.iter().any(|(output, rect)| {
                        let wide = |i: usize| rect[i].as_f64().unwrap_or(0.0) > 0.0;
                        !output.starts_with("VIRTUAL") && wide(2) && wide(3)
                    })
                });
            Some(Pane {
                id: id.to_owned(),
                parent: node["parent"].as_str()?.to_owned(),
                size,
                matrix,
                source: source.to_owned(),
                output,
                seen,
                opacity,
            })
        })
        .collect()
}

impl Pane {
    /// The margin of the fire around the pane, in its pixels: where its
    /// glow lights the space and its sparks and ash drift.
    #[must_use]
    pub fn margin(&self) -> f64 {
        (0.3 * self.size[0].min(self.size[1])).round()
    }

    /// The windows behind the pane, among the nodes of a `scene.query`:
    /// what closes when the burn closes (the pane is a node of its
    /// owner, and only a surface closes): the surface of a pane of the
    /// walk, which the pane is named after, the surface that a node of a
    /// float holds, and the windows on the output that a face shows.
    #[must_use]
    pub fn surfaces(&self, nodes: &[Value]) -> Vec<String> {
        let of = |n: &&Value| n["kind"] == "surface";
        let surfaces: Vec<&Value> = nodes.iter().filter(of).collect();
        let named = |id: &str| surfaces.iter().any(|n| n["id"] == id);
        let tail = self.id.strip_prefix("construct-pane-");
        if let Some(own) = [Some(self.source.as_str()), tail]
            .into_iter()
            .flatten()
            .find(|id| named(id))
        {
            return vec![own.to_owned()];
        }
        let on_output = |n: &&&Value| {
            (self.output.as_deref()).is_some_and(|o| n["rects"].get(o).is_some_and(Value::is_array))
        };
        (surfaces.iter())
            .filter(|n| n["parent"] == self.source.as_str() || on_output(n))
            .filter_map(|n| n["id"].as_str().map(str::to_owned))
            .collect()
    }

    /// The pane as a window of the burn: its id and opacity, which hide
    /// and show through its owner.
    #[must_use]
    pub fn window(&self) -> Window {
        Window {
            id: self.id.clone(),
            output: String::new(),
            rect: [0.0; 4],
            opacity: self.opacity,
        }
    }
}

/// The windows that stand in a look in 3D outside every pane: the
/// surfaces among the nodes of a `scene.query` that show on a screen
/// (not on a virtual output, whose picture a face shows) and that no
/// pane of `panes` shows. A burn of everything burns them with the
/// panes, each in its box on the screen.
#[must_use]
pub fn standing(nodes: &[Value], panes: &[Pane]) -> Vec<Window> {
    let behind: Vec<String> = panes.iter().flat_map(|p| p.surfaces(nodes)).collect();
    let surfaces: Vec<Value> = (nodes.iter())
        .filter(|n| n["kind"] == "surface")
        .filter(|n| {
            !n["id"]
                .as_str()
                .is_some_and(|id| behind.iter().any(|b| b == id))
        })
        .cloned()
        .collect();
    let mut found = windows(&surfaces, &[]);
    found.retain(|w| w.seen() && !w.output.starts_with("VIRTUAL"));
    found
}

fn fire_uniforms(pane: &Pane, index: usize, progress: f64) -> BTreeMap<String, Uniform> {
    let [w, h] = pane.size;
    let seed = f64::from(u32::try_from(index).unwrap_or(0)).mul_add(1.37, 0.5);
    BTreeMap::from([
        ("progress".to_owned(), Uniform::Float(progress)),
        (
            "win".to_owned(),
            Uniform::Texture(NodeTexture {
                node: pane.source.clone(),
            }),
        ),
        ("size".to_owned(), Uniform::Vector(vec![w, h])),
        ("margin".to_owned(), Uniform::Float(pane.margin())),
        ("seed".to_owned(), Uniform::Float(seed)),
    ])
}

/// The commands that set the panes on fire: a shader node beside each
/// pane that shows, in its parent at its transform, larger by the margin
/// on each side, which keeps a snapshot of the pane and burns it by an
/// animated `progress` from 0 to 1. Returns the ids of the nodes.
#[must_use]
pub fn start_fire(
    burn: u32,
    panes: &[Pane],
    shader: &str,
    duration_ms: u64,
) -> (Vec<Command>, Vec<String>) {
    let shown: Vec<&Pane> = panes.iter().filter(|p| p.seen).collect();
    let mut commands = Vec::new();
    let mut nodes = Vec::new();
    for (index, pane) in shown.iter().enumerate() {
        let id = node_id(burn, index);
        let m = pane.margin();
        let [w, h] = pane.size;
        let at = Transform::from_matrix(pane.matrix).then(&Transform::translate(-m, -m, 0.0));
        commands.push(Command::Create {
            id: id.clone(),
            kind: NodeKind::Shader,
            parent: pane.parent.clone(),
            props: PropsUpdate {
                size: Some([2.0f64.mul_add(m, w), 2.0f64.mul_add(m, h)]),
                transform: Some(at),
                shader: Some(shader.to_owned()),
                snapshot: Some(true),
                uniforms: Some(fire_uniforms(pane, index, 0.0)),
                ..PropsUpdate::default()
            },
        });
        nodes.push(id);
    }
    for (index, (id, pane)) in nodes.iter().zip(&shown).enumerate() {
        commands.push(Command::Animate {
            id: id.clone(),
            props: PropsUpdate {
                uniforms: Some(fire_uniforms(pane, index, 1.0)),
                ..PropsUpdate::default()
            },
            duration: f64::from(u32::try_from(duration_ms).unwrap_or(u32::MAX)),
            easing: Easing::Linear,
        });
    }
    (commands, nodes)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn nodes() -> Vec<Value> {
        vec![
            json!({"id": "s1", "rects": {"HEADLESS-1": [10, 20, 300, 200]}}),
            json!({"id": "s2", "opacity": 0.5, "rects": {"HEADLESS-1": [320, 20, 100, 100]}}),
            json!({"id": "s3", "rects": {}}),
            json!({"id": "s4", "rects": {"HEADLESS-1": [0, 0, 0, 40]}}),
        ]
    }

    #[test]
    fn the_hidden_windows_come_back_from_the_state_file() {
        let windows = windows(&nodes(), &[]);
        let text = kept(&windows, "core-1").to_string();
        let back = unkept(&text, "core-1");
        let ids = |list: &[Window]| list.iter().map(|w| w.id.clone()).collect::<Vec<_>>();
        assert_eq!(ids(&back), ids(&windows));
        assert!((back[1].opacity - 0.5).abs() < 1e-9, "s2 keeps its opacity");
        assert_eq!(unkept("not json", "core-1").len(), 0);
        assert_eq!(unkept(&text, "core-2").len(), 0, "another core");
    }

    #[test]
    fn a_window_with_no_box_hides_but_burns_no_flame() {
        let found = windows(&nodes(), &[]);
        let ids: Vec<_> = found.iter().map(|w| w.id.as_str()).collect();
        assert_eq!(ids, ["s1", "s2", "s3", "s4"]);
        let seen: Vec<_> = found.iter().map(Window::seen).collect();
        assert_eq!(seen, [true, true, false, false]);
        let shaders = Shaders {
            burn: "/b.frag".into(),
            fire: "/f.frag".into(),
        };
        assert_eq!(start(1, &found, &shaders, 900).1.len(), 2);
        assert_eq!(opacity(&found, true).len(), 4);
        let hidden = windows(&[json!({"id": "s5", "opacity": 0, "rects": {}})], &[]);
        assert!(hidden.is_empty(), "a hidden window does not burn again");
        assert_eq!(found[1].opacity, 0.5);
        assert_eq!(found[0].rect, [10.0, 20.0, 300.0, 200.0]);
    }

    fn construct() -> Vec<Value> {
        let m = |x: f64| json!({"matrix": [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, x, 0, 0, 1]});
        vec![
            json!({"id": "construct-cube-face-0", "parent": "construct-cube", "size": [1280, 720],
                   "transform": m(-640.0), "uniforms": {"win": {"output": "VIRTUAL-1"}},
                   "rects": {"HEADLESS-1": [400, 200, 400, 260]}}),
            json!({"id": "construct-cube-face-2", "parent": "construct-cube", "size": [1280, 720],
                   "transform": m(0.0), "visible": false, "rects": {}}),
            json!({"id": "construct-cube-float-0-s2", "parent": "construct-cube", "size": [548, 449],
                   "transform": m(10.0), "uniforms": {"win": {"node": "xp-win-s2"}},
                   "rects": {"HEADLESS-1": [500, 300, 100, 80]}}),
            json!({"id": "construct-cube-mirror-0", "parent": "construct-mirrors", "size": [10, 10],
                   "rects": {"HEADLESS-1": [0, 0, 10, 10]}}),
            json!({"id": "s2", "parent": "xp-win-s2", "rects": {"VIRTUAL-1": [0, 0, 520, 400]}}),
        ]
    }

    #[test]
    fn a_burn_that_closes_closes_the_surfaces_behind_the_panes() {
        let mut nodes = construct();
        nodes.extend([
            json!({"id": "construct-pane-s3", "parent": "construct-panes", "size": [640, 400],
                   "rects": {"HEADLESS-1": [100, 100, 640, 400]}}),
            json!({"id": "s3", "kind": "surface", "parent": "construct-pane-s3"}),
            json!({"id": "s2", "kind": "surface", "parent": "xp-win-s2"}),
        ]);
        let found = panes(&nodes);
        let closing: Vec<Vec<String>> = found.iter().map(|p| p.surfaces(&nodes)).collect();
        let want: [&[&str]; 4] = [&[], &[], &["s2"], &["s3"]];
        assert_eq!(closing, want);
    }

    /// Playbook beat 9 (take 6, `after: close`): the windows of xp on the
    /// faces of the cube stayed open; a face shows a virtual output, and
    /// the windows on it are its apps.
    #[test]
    fn a_face_of_the_cube_closes_the_windows_on_its_output() {
        let mut nodes = construct();
        nodes.extend([
            json!({"id": "s5", "kind": "surface", "parent": "xp-win-s5",
                   "rects": {"VIRTUAL-1": [0, 0, 400, 300]}}),
            json!({"id": "s6", "kind": "surface", "parent": "xp-win-s6",
                   "rects": {"VIRTUAL-2": [0, 0, 400, 300]}}),
        ]);
        let found = panes(&nodes);
        let face = found.iter().find(|p| p.id == "construct-cube-face-0");
        assert_eq!(face.unwrap().surfaces(&nodes), ["s5"]);
        let stand = standing(&nodes, &found);
        assert_eq!(to_close(&nodes, &found, &stand), ["s5"]);
    }

    /// Playbook beat 9 (take 8, `after: close`): the windows of the
    /// tiling desktop stayed open; construct shows a manager's output on
    /// a manager pane and a plugin's scene on a plugin pane, and both burn.
    #[test]
    fn a_manager_pane_and_a_plugin_pane_burn_and_the_managed_windows_close() {
        let mut nodes = construct();
        nodes.extend([
            json!({"id": "construct-manager-tiling", "kind": "group", "parent": "construct-panes",
                   "size": [1280, 720],
                   "rects": {"HEADLESS-1": [700, 100, 400, 230]}}),
            json!({"id": "construct-plugin-agenda", "parent": "construct-panes", "size": [600, 400],
                   "rects": {"HEADLESS-1": [100, 400, 300, 200]}}),
            json!({"id": "construct-manager-tiling-source", "parent": "construct-manager-tiling",
                   "size": [1280, 720], "uniforms": {"win": {"output": "VIRTUAL-6"}},
                   "rects": {"HEADLESS-1": [700, 100, 400, 230]}}),
            json!({"id": "s1", "kind": "surface", "parent": "tiling-s1",
                   "rects": {"VIRTUAL-6": [0, 0, 640, 720]}}),
            json!({"id": "s4", "kind": "surface", "parent": "tiling-s4",
                   "rects": {"VIRTUAL-6": [640, 0, 640, 720]}}),
        ]);
        let found = panes(&nodes);
        let ids: Vec<&str> = found.iter().map(|p| p.id.as_str()).collect();
        assert!(ids.contains(&"construct-manager-tiling"), "{ids:?}");
        assert!(ids.contains(&"construct-plugin-agenda"), "{ids:?}");
        assert!(!ids.contains(&"construct-manager-tiling-source"), "{ids:?}");
        let stand = standing(&nodes, &found);
        assert_eq!(to_close(&nodes, &found, &stand), ["s1", "s4"]);
    }

    /// Playbook beat 9 (take 5, `after: close`): the burned panes showed
    /// again at the end and the cube went in one frame; a window that
    /// stood in the space burned but stayed open.
    #[test]
    fn a_burn_that_closes_closes_every_app_and_keeps_what_burned_hidden() {
        let mut nodes = construct();
        nodes.extend([
            json!({"id": "construct-pane-s3", "parent": "construct-panes", "size": [640, 400],
                   "rects": {"HEADLESS-1": [100, 100, 640, 400]}}),
            json!({"id": "s3", "kind": "surface", "parent": "construct-pane-s3"}),
            json!({"id": "s2", "kind": "surface", "parent": "xp-win-s2"}),
            json!({"id": "s7", "kind": "surface", "parent": "construct-space",
                   "rects": {"HEADLESS-1": [900, 120, 300, 200]}}),
        ]);
        let found = panes(&nodes);
        let stand = standing(&nodes, &found);
        let apps = to_close(&nodes, &found, &stand);
        assert_eq!(apps, ["s2", "s3", "s7"]);
        let mut burned: Vec<Window> = found.iter().map(Pane::window).collect();
        burned.extend(stand);
        let (commands, hidden) = ended(After::Close, &burned, &apps);
        let closed: Vec<&str> = (commands.iter())
            .map(|c| match c {
                Command::Close { surface } => surface.as_str(),
                other => panic!("only closes, nothing shows again: {other:?}"),
            })
            .collect();
        assert_eq!(closed, ["s2", "s3", "s7"]);
        assert_eq!(hidden, burned, "what burned stays hidden until restore");
        let (commands, hidden) = ended(After::Keep, &burned, &apps);
        assert_eq!(commands, opacity(&burned, false));
        assert_eq!(hidden, []);
        let (commands, hidden) = ended(After::Hide, &burned, &apps);
        assert_eq!(commands, []);
        assert_eq!(hidden, burned);
    }

    #[test]
    fn a_window_that_stands_outside_the_panes_burns_with_them() {
        let mut nodes = construct();
        nodes.extend([
            json!({"id": "construct-pane-s3", "parent": "construct-panes", "size": [640, 400],
                   "rects": {"HEADLESS-1": [100, 100, 640, 400]}}),
            json!({"id": "s3", "kind": "surface", "parent": "construct-pane-s3",
                   "rects": {"HEADLESS-1": [100, 100, 640, 400]}}),
            json!({"id": "s2", "kind": "surface", "parent": "xp-win-s2",
                   "rects": {"VIRTUAL-1": [0, 0, 520, 400]}}),
            json!({"id": "s7", "kind": "surface", "parent": "construct-space",
                   "rects": {"HEADLESS-1": [900, 120, 300, 200]}}),
            json!({"id": "s8", "kind": "surface", "parent": "construct-space", "rects": {}}),
        ]);
        let ids: Vec<String> = standing(&nodes, &panes(&nodes))
            .into_iter()
            .map(|w| w.id)
            .collect();
        assert_eq!(
            ids,
            ["s7"],
            "behind a pane, on a face or off the screen it burns with its pane"
        );
    }

    #[test]
    fn a_pane_of_the_walk_burns_and_its_mirror_image_does_not() {
        let nodes = [
            json!({"id": "construct-pane-s3", "parent": "construct-panes", "size": [640, 400],
                   "rects": {"HEADLESS-1": [100, 100, 640, 400]}}),
            json!({"id": "construct-pane-s3-mirror", "parent": "construct-mirrors", "size": [640, 400],
                   "rects": {"HEADLESS-1": [100, 500, 640, 400]}}),
        ];
        let ids: Vec<_> = panes(&nodes).into_iter().map(|p| p.id).collect();
        assert_eq!(ids, ["construct-pane-s3"], "the mirror is no window");
    }

    /// A free seat of a cylinder is a card with a surface and a word in it:
    /// one fire, not three.
    #[test]
    fn a_part_of_a_pane_burns_with_it() {
        let card = "construct-cylinder-cylinder-0";
        let node = |id: String, parent: &str| {
            json!({"id": id, "parent": parent, "size": [640, 400],
                   "rects": {"HEADLESS-1": [100, 100, 640, 400]}})
        };
        let nodes = [
            node(card.into(), "construct-panes"),
            node(format!("{card}-fill"), card),
            node(format!("{card}-word"), card),
        ];
        let ids: Vec<_> = panes(&nodes).into_iter().map(|p| p.id).collect();
        assert_eq!(ids, [card]);
    }

    #[test]
    fn every_pane_of_a_look_in_3d_catches_fire_in_its_own_plane() {
        let found = panes(&construct());
        let ids: Vec<_> = found.iter().map(|p| p.id.as_str()).collect();
        assert_eq!(
            ids,
            [
                "construct-cube-face-0",
                "construct-cube-face-2",
                "construct-cube-float-0-s2"
            ],
            "the panes, not the mirrors nor the windows inside the faces"
        );
        assert_eq!(
            found[0].source, "construct-cube-face-0",
            "a face shows itself"
        );
        assert_eq!(
            found[2].source, "xp-win-s2",
            "a float shows the window it reads"
        );
        assert!(!found[1].seen, "a face turned away burns no fire");
    }

    #[test]
    fn the_fire_of_a_pane_stands_in_its_plane_larger_by_the_glow() {
        let found = panes(&construct());
        let (commands, nodes) = start_fire(4, &found, "/f.frag", 3000);
        assert_eq!(
            nodes,
            ["fx-4-0", "fx-4-1"],
            "one fire for each pane that shows"
        );
        let json = serde_json::to_value(&commands).unwrap();
        let face = &json[0]["create"];
        assert_eq!(
            face["parent"], "construct-cube",
            "beside the pane, in its 3D context"
        );
        assert_eq!(face["props"]["snapshot"], true);
        assert_eq!(
            face["props"]["uniforms"]["win"]["node"],
            "construct-cube-face-0"
        );
        let m = found[0].margin();
        assert!(m >= 200.0, "a margin that the glow lights: {m}");
        assert_eq!(
            face["props"]["size"],
            json!([1280.0 + 2.0 * m, 720.0 + 2.0 * m])
        );
        let matrix = &face["props"]["transform"]["matrix"];
        assert_eq!(
            matrix[12],
            json!(-640.0 - m),
            "moved out by the margin in the plane"
        );
        assert_eq!(json[2]["animate"]["props"]["uniforms"]["progress"], 1.0);
        let hidden = serde_json::to_value(opacity(
            &found.iter().map(Pane::window).collect::<Vec<_>>(),
            true,
        ))
        .unwrap();
        assert_eq!(
            hidden.as_array().unwrap().len(),
            3,
            "every pane hides, also the one turned away"
        );
    }

    #[test]
    fn named_windows_burn_alone() {
        let found = windows(&nodes(), &["s2".to_owned()]);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, "s2");
    }

    #[test]
    fn a_burn_makes_a_snapshot_node_and_an_animation_for_each_window() {
        let shaders = Shaders {
            burn: "/b.frag".into(),
            fire: "/f.frag".into(),
        };
        let found = windows(&nodes(), &[]);
        let (commands, nodes) = start(3, &found, &shaders, 900);
        assert_eq!(nodes, ["fx-3-0", "fx-3-1"]);
        assert_eq!(commands.len(), 4);
        let json = serde_json::to_value(&commands).unwrap();
        assert_eq!(json[0]["create"]["props"]["snapshot"], true);
        assert_eq!(json[0]["create"]["props"]["uniforms"]["win"]["node"], "s1");
        assert_eq!(json[0]["create"]["parent"], "screen:HEADLESS-1");
        assert_eq!(json[2]["animate"]["duration"], 900.0);
        assert_eq!(json[2]["animate"]["props"]["uniforms"]["progress"], 1.0);
        assert_eq!(end(&nodes).len(), 2);
    }

    #[test]
    fn hiding_and_showing_keep_the_opacity_of_before() {
        let found = windows(&nodes(), &[]);
        let hidden = serde_json::to_value(opacity(&found, true)).unwrap();
        assert_eq!(hidden[1]["update"]["props"]["opacity"], 0.0);
        let shown = serde_json::to_value(opacity(&found, false)).unwrap();
        assert_eq!(shown[0]["update"]["props"]["opacity"], 1.0);
        assert_eq!(shown[1]["update"]["props"]["opacity"], 0.5);
    }
}
