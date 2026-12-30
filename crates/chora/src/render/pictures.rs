//! The windows that an output shows: themselves, or only as a picture,
//! through a shader node that reads the window, or a node above it, as a
//! node texture.

use super::{State, bounding_box, output_area, scene_rect, window_rect};

use chora_scene::{NodeKind, Placed, Scene, Uniform};
use smithay::{
    output::Output,
    utils::{Logical, Rectangle},
};
use std::collections::HashSet;

/// The surface nodes whose rectangle overlaps the output, and those that a
/// shader node on the output reads. A snapshot keeps its first picture, so
/// it reads nothing any more. The overlay sits in output coordinates.
pub(super) fn surfaces_in_sight(
    state: &State,
    output: &Output,
) -> (HashSet<String>, HashSet<String>) {
    let screen = Rectangle::from_size(output_area(output).size);
    let area = scene_rect(&state.camera(output), screen);
    let overlay = state.scene.overlay_draw_list(&output.name());
    let draw_list = state.scene.draw_list();
    let placed = draw_list.iter().map(|p| (p, area));
    let fixed = overlay.iter().map(|p| (p, screen.to_f64()));
    let (mut shown, mut read) = (HashSet::new(), HashSet::new());
    for (placed, within) in placed.chain(fixed) {
        let node = placed.node;
        if node.kind == NodeKind::Surface {
            let window = state.windows.get(&node.id);
            if window.is_some_and(|w| within.overlaps(window_rect(w, &placed.transform))) {
                shown.insert(node.id.clone());
            }
        } else if reads_within(placed, within) {
            add_sources(&state.scene, placed, &mut read);
        }
    }
    (shown, read)
}

/// Whether a node is a shader node in `area` whose node textures follow
/// their sources.
fn reads_within(placed: &Placed<'_>, area: Rectangle<f64, Logical>) -> bool {
    let props = &placed.node.props;
    let reads = |uniform| matches!(uniform, &Uniform::Texture(_));
    placed.node.kind == NodeKind::Shader
        && !props.snapshot
        && props.uniforms.values().any(reads)
        && (props.size).is_some_and(|size| area.overlaps(bounding_box(&placed.transform, size)))
}

/// Adds the surfaces of each node texture of a shader node.
fn add_sources(scene: &Scene, placed: &Placed<'_>, read: &mut HashSet<String>) {
    for uniform in placed.node.props.uniforms.values() {
        if let Uniform::Texture(source) = uniform {
            add_surfaces(scene, &source.node, read);
        }
    }
}

/// Adds the visible surfaces of the tree of a node.
fn add_surfaces(scene: &Scene, id: &str, read: &mut HashSet<String>) {
    let Some(node) = scene.node(id).filter(|n| n.props.visible) else {
        return;
    };
    if node.kind == NodeKind::Surface {
        read.insert(id.to_owned());
    }
    for child in &node.children {
        add_surfaces(scene, child, read);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::super::send_frames;
    use crate::testing::{Core, wayland::Wayland};

    const SHADER: &str = "precision mediump float;\nvarying vec2 v_uv;\nuniform sampler2D win;\n\
                          void main() { gl_FragColor = texture2D(win, v_uv); }\n";

    /// The frame callbacks of three frames of the second of two screens,
    /// of a window whose node lies on no screen, with a shader node of
    /// `props` on the second one.
    fn frames_of_a_read_window(name: &str, props: &Value) -> usize {
        let mut core = Core::new();
        core.add_output("one", (800, 600));
        let second = core.add_output("two", (800, 600));
        let mut wayland = Wayland::connect(&mut core);
        let window = wayland.toplevel(&mut core, "window");
        wayland.attach(&mut core, &window, (100, 100));
        let dir = crate::testing::scratch_dir(name);
        let shader = dir.join("picture.frag");
        std::fs::write(&shader, SHADER).unwrap();
        let mut picture = json!({"size": [100, 100], "shader": shader,
            "uniforms": {"win": {"node": "pane"}}});
        for (key, value) in props.as_object().unwrap() {
            picture[key] = value.clone();
        }
        let mut wm = core.named("wm");
        let commands = json!({"commands": [
            {"create": {"id": "pane", "kind": "group", "parent": "screen:one",
                        "props": {"size": [100, 100], "transform": {"translate": [-5000, 0]}}}},
            {"attach": {"surface": "s1", "parent": "pane"}},
            {"create": {"id": "picture", "kind": "shader", "parent": "screen:two",
                        "props": picture}},
        ]});
        wm.ok(&mut core, "scene.apply", commands);
        for _ in 0..3 {
            wayland.frame(&mut core, &window);
            send_frames(&mut core.state, &second);
            wayland.roundtrip(&mut core);
        }
        wayland.configures(&window).frames
    }

    /// A window that a screen shows only as a picture draws at the pace of
    /// that screen, not once a second.
    #[test]
    fn a_window_seen_only_as_a_picture_gets_a_frame_callback_each_frame() {
        assert_eq!(frames_of_a_read_window("picture-seen", &json!({})), 3);
    }

    #[test]
    fn a_picture_out_of_sight_or_hidden_asks_for_no_frames() {
        let away = json!({"transform": {"translate": [-5000, 0]}});
        assert!(frames_of_a_read_window("picture-away", &away) <= 1);
        let hidden = json!({"visible": false});
        assert!(frames_of_a_read_window("picture-hidden", &hidden) <= 1);
    }

    #[test]
    fn a_snapshot_asks_for_no_frames() {
        let kept = json!({"snapshot": true});
        assert!(frames_of_a_read_window("picture-kept", &kept) <= 1);
    }
}
