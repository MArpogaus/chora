//! Tests that an element draws only inside the damage that the damage
//! tracker gives it. The tracker clears the damage and nothing else; an
//! element that draws past it blends its translucent pixels a second time
//! over the frame before.

use crate::{
    backend::headless::{render_all, screen_row},
    testing::{Client, Core, scratch_dir},
};

use serde_json::json;

const VEIL_PIXEL: [i32; 2] = [200, 200];

fn world() -> (Core, Client) {
    let mut core = Core::with_renderer();
    let mut wm = core.named("wm");
    let grant = json!({"client": "wm", "capabilities": ["screen.capture"]});
    core.admin().ok(&mut core, "grants.set", grant);
    wm.ok(&mut core, "output.add", json!({"spec": "640x480"}));
    (core, wm)
}

fn red_channel(core: &mut Core, [x, y]: [i32; 2]) -> u8 {
    screen_row(&mut core.state, 0, y, (x, 1))[0][0]
}

#[test]
fn a_translucent_shader_blends_once_when_only_a_corner_of_it_changes() {
    let dir = scratch_dir("chora-damage");
    let shader = dir.join("veil.frag");
    std::fs::write(
        &shader,
        "precision mediump float;\nvoid main() { gl_FragColor = vec4(0.5, 0.0, 0.0, 0.5); }\n",
    )
    .unwrap();
    let (mut core, mut wm) = world();
    let commands = json!({"commands": [
        {"create": {"id": "dot", "kind": "rect", "parent": "root",
            "props": {"size": [20, 20], "color": [0, 0, 1, 1],
                      "transform": {"translate": [400, 300]}}}},
        {"create": {"id": "veil", "kind": "shader", "parent": "root",
            "props": {"size": [400, 300], "shader": shader,
                      "transform": {"translate": [100, 100]}}}},
    ]});
    wm.ok(&mut core, "scene.apply", commands);
    render_all(&mut core.state);
    render_all(&mut core.state);
    let first = red_channel(&mut core, VEIL_PIXEL);
    assert!(
        (126..=130).contains(&first),
        "the veil over black is half red: {first}"
    );
    let recolor = json!({"commands": [
        {"update": {"id": "dot", "props": {"color": [0, 1, 0, 1]}}},
    ]});
    wm.ok(&mut core, "scene.apply", recolor);
    render_all(&mut core.state);
    let second = red_channel(&mut core, VEIL_PIXEL);
    assert_eq!(second, first, "the veil blended again outside the damage");
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The film of 12-24, 4.6 s: the hairline of the head of an mc page stayed
/// at the edge of the page, over the text, while the page scrolled. The
/// layer made the whole length of an opaque rect opaque, also the part
/// over its edge.
#[test]
fn an_opaque_rect_that_scrolls_over_the_edge_of_its_layer_is_cut_there() {
    let (mut core, mut wm) = world();
    let page = json!({"commands": [
        {"create": {"id": "paper", "kind": "rect", "parent": "root",
            "props": {"size": [640, 480], "color": [1, 1, 1, 1]}}},
        {"create": {"id": "page", "kind": "group", "parent": "root", "props": {
            "size": [320, 300], "clip": {"radius": 0},
            "transform": {"translate": [320, 40]}}}},
        {"create": {"id": "panels", "kind": "group", "parent": "page", "props": {}}},
        {"create": {"id": "bar", "kind": "rect", "parent": "panels", "props": {
            "size": [1, 30], "color": [0, 0, 0, 1],
            "transform": {"translate": [50, 20]}}}},
    ]});
    wm.ok(&mut core, "scene.apply", page);
    render_all(&mut core.state);
    for scroll in (15..=60).step_by(15) {
        let up = json!({"commands": [{"update": {"id": "panels",
            "props": {"transform": {"translate": [0, -scroll]}}}}]});
        wm.ok(&mut core, "scene.apply", up);
        render_all(&mut core.state);
        let dark: Vec<i32> = (40..340)
            .filter(|y| red_channel(&mut core, [370, *y]) < 128)
            .collect();
        let bar = (60 - scroll).max(40)..(90 - scroll).max(40);
        assert_eq!(dark, bar.collect::<Vec<_>>(), "scrolled by {scroll}");
    }
}
