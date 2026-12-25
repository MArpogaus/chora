//! The rim of a tilted plane: a strip one pixel wide along its outer edges
//! that fades out, so that a slanted edge has no steps.
//!
//! The strip lies outside of the plane. Where two planes share an edge, as
//! the faces of a cube, both reach it in full and no ground shows between
//! them.

use super::{NEAR, Shape, Vertex};
use smithay::utils::{Physical, Rectangle, Size};

/// The width of the rim in pixels.
const WIDTH: f32 = 1.0;
/// The most pixels that an edge along the pixels leaves its row or column.
const STRAIGHT: f32 = 1e-2;

/// Adds the rim to a shape, unless all its outer edges run along the
/// pixels: such a plane stays sharp. The new vertices come after the ones
/// of the shape; each has the depth and the texture coordinates of its
/// vertex of the edge.
pub(super) fn add(shape: &mut Shape) {
    let edges: Vec<[u16; 3]> = (shape.indices.as_chunks().0.iter())
        .flat_map(|[a, b, c]| [[*a, *b, *c], [*b, *c, *a], [*c, *a, *b]])
        .filter(|edge| is_outer(&shape.vertices, *edge))
        .collect();
    let slanted = |[a, b, _]: &[u16; 3]| {
        let [a, b] = [a, b].map(|i| screen(shape.vertices[usize::from(*i)]));
        (a[0] - b[0]).abs() > STRAIGHT && (a[1] - b[1]).abs() > STRAIGHT
    };
    let vertices = shape.vertices.len() + 2 * edges.len();
    if !edges.iter().any(slanted) || u16::try_from(vertices).is_err() {
        return;
    }
    for edge in edges {
        add_strip(shape, edge);
    }
    let grown = Size::<i32, Physical>::from((2, 2));
    let corner = shape.bounds.loc - grown.to_point().downscale(2);
    shape.bounds = Rectangle::new(corner, shape.bounds.size + grown);
}

/// Whether the first two vertices of a triangle lie on one side of the
/// texture, in front of the eye. The cuts of a plane lie inside of it.
fn is_outer(vertices: &[Vertex], [a, b, _]: [u16; 3]) -> bool {
    let [(at, uv), (to, other)] = [a, b].map(|i| vertices[usize::from(i)]);
    let side = |axis: usize| {
        uv[axis].to_bits() == other[axis].to_bits() && (uv[axis] <= 0.0 || uv[axis] >= 1.0)
    };
    f64::from(at[2].min(to[2])) > NEAR && (side(0) || side(1))
}

/// The point of the screen of a vertex.
fn screen(([x, y, w], _): Vertex) -> [f32; 2] {
    [x / w, y / w]
}

/// Adds the strip along the first two vertices of a triangle, on the other
/// side than the third, which may lie behind the eye.
fn add_strip(shape: &mut Shape, [start, end, inside]: [u16; 3]) {
    let [from, to] = [start, end].map(|i| screen(shape.vertices[usize::from(i)]));
    let ([x, y, w], _) = shape.vertices[usize::from(inside)];
    let along = [to[0] - from[0], to[1] - from[1]];
    let length = along[0].hypot(along[1]);
    if length <= STRAIGHT {
        return;
    }
    let normal = [-along[1] / length, along[0] / length];
    let across = normal[0] * (x - from[0] * w) + normal[1] * (y - from[1] * w);
    let out = if across > 0.0 { -WIDTH } else { WIDTH };
    let Ok(first) = u16::try_from(shape.vertices.len()) else {
        return;
    };
    for index in [start, end] {
        let ([x, y, w], uv) = shape.vertices[usize::from(index)];
        let moved = [x + normal[0] * out * w, y + normal[1] * out * w, w];
        shape.vertices.push((moved, uv));
    }
    shape
        .indices
        .extend([start, end, first, end, first + 1, first]);
}
