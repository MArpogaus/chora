//! What the layers with content of a frame take of its budget, before the
//! frame draws: when the budget is short, the decorations stay out, and
//! not a window, a picture or the desktop.

use super::{
    Node, NodeKind, Parts, Placed, Placing, Rectangle, Scene, Transform, View, content_size, mesh,
    space,
    textures::{area, source_size, texture_scale},
};
use chora_scene::{Order, Uniform};

/// Whether a layer only decorates: a shape or a shader without children
/// that reads no node and no output, as a shadow, a glow or a border. One
/// in the band of the backgrounds is the desktop.
pub(super) fn is_decoration(scene: &Scene, node: &Node) -> bool {
    let reads = |u: &Uniform| matches!(u, Uniform::Texture(_) | Uniform::Output(_));
    matches!(node.kind, NodeKind::Rect | NodeKind::Shader)
        && node.children.is_empty()
        && !node.props.uniforms.values().any(reads)
        && scene.root_order(&node.id) != Some(Order::Background)
}

/// Whether a layer is fully transparent, so that it need not render.
pub(super) fn is_unseen(placed: &Placed<'_>) -> bool {
    placed.opacity <= 0.0 && !placed.node.props.snapshot
}

/// The pixels that the layers with content of a list take, with the
/// layers and the node textures inside them, as the draw counts them.
/// `max` is the largest side of a texture.
pub(super) fn content_pixels(
    parts: &mut Parts<'_>,
    list: &[Placed<'_>],
    view: &View,
    max: f64,
) -> u64 {
    let entries = list.iter();
    entries
        .map(|placed| entry_pixels(parts, placed, view, max).unwrap_or(0))
        .fold(0, u64::saturating_add)
}

fn entry_pixels(parts: &mut Parts<'_>, placed: &Placed<'_>, view: &View, max: f64) -> Option<u64> {
    let scene = parts.scene;
    let transform = view.camera.then(&placed.transform);
    if !placed.node.is_layer() && transform.is_plain() {
        let context = placed
            .node
            .is_context()
            .then(|| scene.context_list(placed))?;
        let near = View {
            near: space::NEAR_W,
            ..*view
        };
        return Some(content_pixels(parts, &context, &near, max));
    }
    if is_unseen(placed) || is_decoration(scene, placed.node) {
        return None;
    }
    let mut node = placed.node.clone();
    node.props.size = if node.is_layer() {
        node.props.size
    } else {
        content_size(parts.windows, parts.assets, &node)
    };
    let at = Placing {
        transform: &transform,
        scale: view.scale,
        near: view.near,
    };
    let shape = mesh::shape(&node, &at)?;
    if !shape.bounds.overlaps(Rectangle::from_size(view.size)) {
        return None;
    }
    let scale = texture_scale(&mut parts.assets.layers, &node, &transform, view);
    let scale = mesh::fit_scale(node.props.size?, scale, max);
    let size = mesh::texture_size(&node, scale, max)?;
    let own = mesh::layer_pixels(&node, size, scale);
    let inside = inner_pixels(parts, &node.id, (scale, (size.w, size.h)), max);
    let read = read_pixels(parts, &node, scale, max);
    Some(own.saturating_add(inside).saturating_add(read))
}

/// The pixels of the layers with content inside the texture of a node, of
/// a scale and a size.
fn inner_pixels(
    parts: &mut Parts<'_>,
    id: &str,
    (scale, size): (f64, (i32, i32)),
    max: f64,
) -> u64 {
    let scene = parts.scene;
    let list = scene.layer_list(id);
    let Some((first, rest)) = list.split_first() else {
        return 0;
    };
    let view = View {
        camera: Transform::IDENTITY,
        scale,
        size: size.into(),
        near: mesh::NEAR,
        stepped: true,
        freed: false,
    };
    if first.node.is_context() {
        let near = View {
            near: space::NEAR_W,
            ..view
        };
        return content_pixels(parts, &scene.context_list(first), &near, max);
    }
    content_pixels(parts, rest, &view, max)
}

/// The pixels of the node textures that a shader node reads; a snapshot
/// draws each once.
fn read_pixels(parts: &mut Parts<'_>, node: &Node, scale: f64, max: f64) -> u64 {
    if node.kind != NodeKind::Shader || parts.depth > 0 {
        return 0;
    }
    let mut total: u64 = 0;
    for (name, uniform) in &node.props.uniforms {
        let Uniform::Texture(source) = uniform else {
            continue;
        };
        let drawn = node.props.snapshot && parts.assets.layers.frozen(&node.id, name).is_some();
        let Some(logical) = source_size(parts, &source.node).filter(|_| !drawn) else {
            continue;
        };
        let scale = mesh::fit_scale(logical, scale, max);
        let Some(size) = mesh::pixel_size(logical, scale, max) else {
            continue;
        };
        parts.depth += 1;
        let inside = inner_pixels(parts, &source.node, (scale, (size.w, size.h)), max);
        parts.depth -= 1;
        total = total.saturating_add(area(size)).saturating_add(inside);
    }
    total
}
