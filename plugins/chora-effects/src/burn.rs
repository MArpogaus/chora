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
        };
        assert_eq!(start(1, &found, &shaders, 900).1.len(), 2);
        assert_eq!(opacity(&found, true).len(), 4);
        let hidden = windows(&[json!({"id": "s5", "opacity": 0, "rects": {}})], &[]);
        assert!(hidden.is_empty(), "a hidden window does not burn again");
        assert_eq!(found[1].opacity, 0.5);
        assert_eq!(found[0].rect, [10.0, 20.0, 300.0, 200.0]);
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
