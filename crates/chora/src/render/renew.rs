//! Tests of a new renderer in the place of one that a reset of the GPU
//! took: the next frame shows the session as before.

use crate::{
    backend::{
        Backend,
        headless::{Headless, render_all, screen_row},
    },
    testing::{Core, wayland::Wayland},
};

use serde_json::json;
use wayland_client::protocol::wl_shm::Format;

const PANE: &str = "#version 100
precision mediump float;
uniform sampler2D face;
varying vec2 v_uv;
void main() { gl_FragColor = texture2D(face, v_uv); }
";

/// Every eighth row of the screen after a frame.
fn screen(core: &mut Core) -> Vec<Vec<[u8; 4]>> {
    render_all(&mut core.state);
    let rows = (0..240).step_by(8);
    rows.map(|y| screen_row(&mut core.state, 0, y, (0, 320)))
        .collect()
}

/// A window in a tile with a clip, a round rect, a glass over both and the
/// frame of a virtual output on a shader node.
#[test]
fn a_new_renderer_shows_the_session_as_before() {
    let mut core = Core::with_renderer();
    let mut wm = core.named("wm");
    wm.ok(&mut core, "output.add", json!({"spec": "320x240"}));
    let face = json!({"spec": "80x60", "virtual": true});
    let face = wm.ok(&mut core, "output.add", face)["name"].clone();
    let mut wayland = Wayland::connect(&mut core);
    let window = wayland.toplevel(&mut core, "window");
    let red = (Format::Argb8888, 0xffff_0000);
    wayland.attach_filled(&mut core, &window, (100, 80), red);
    let dir = chora_scene::testing::TempDir::new("chora-renew");
    let shader = dir.join("pane.frag");
    std::fs::write(&shader, PANE).expect("a shader file");
    let commands = json!({"commands": [
        {"create": {"id": "tile", "kind": "group", "parent": "root", "props": {
            "size": [100, 80], "clip": {"radius": 10}, "transform": {"translate": [20, 20]}}}},
        {"attach": {"surface": "s1", "parent": "tile"}},
        {"create": {"id": "round", "kind": "rect", "parent": "root", "props": {
            "size": [90, 90], "radius": 20, "color": [0, 1, 0, 1],
            "transform": {"translate": [140, 20]}}}},
        {"create": {"id": "glass", "kind": "rect", "parent": "root", "props": {
            "size": [120, 60], "color": [0, 0, 0, 0], "backdrop": {"blur": 8},
            "transform": {"translate": [80, 60]}}}},
        {"create": {"id": "behind", "kind": "rect", "parent": "root", "props": {
            "size": [80, 60], "color": [0, 0, 1, 1],
            "transform": {"translate": [-262_144, -262_144]}}}},
        {"create": {"id": "pane", "kind": "shader", "parent": "root", "props": {
            "size": [80, 60], "shader": shader, "uniforms": {"face": {"output": face}},
            "transform": {"translate": [200, 150]}}}},
    ]});
    wm.ok(&mut core, "scene.apply", commands);
    screen(&mut core);
    let before = screen(&mut core);
    assert_eq!(before[7][40], [255, 0, 0, 255], "the window");
    assert_eq!(before[22][240], [0, 0, 255, 255], "the virtual output");
    let Some(Backend::Headless(headless)) = &mut core.state.backend else {
        panic!("a headless backend");
    };
    headless.renew();
    core.state.assets.renew();
    assert!(screen(&mut core) == before, "the first frame after");
    assert!(screen(&mut core) == before, "the second frame after");
}

/// A context that does not tell makes Mesa end the process at a reset.
#[test]
fn the_context_of_a_renderer_tells_of_a_reset() {
    const STRATEGY: u32 = 0x8256;
    const LOSE_CONTEXT_ON_RESET: i32 = 0x8252;
    let mut headless = Headless::new().expect("a software renderer");
    let strategy = crate::gl::integer(headless.gles(), STRATEGY);
    assert_eq!(strategy, Some(LOSE_CONTEXT_ON_RESET));
    assert!(!crate::gl::is_lost(headless.gles()), "it lives");
}
