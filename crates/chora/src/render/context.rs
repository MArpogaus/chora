//! Tests of 3D contexts: a group with a size and a `perspective` sorts,
//! splits and clips the planes of its descendants, and the nearest plane
//! under a ray from the eye takes the input (D75).

use super::planes::{click, close, decode, local, motions, move_to, node_events};
use crate::testing::{Client, Core, wayland::Wayland};

use serde_json::{Value, json};

/// The distance of the eye in front of the centre of the context.
pub(super) const EYE: f64 = 800.0;

pub(super) type Matrix = [f64; 16];

pub(super) fn translate(x: f64, y: f64, z: f64) -> Matrix {
    [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, z, 1.0,
    ]
}

pub(super) fn turn_y(degrees: f64) -> Matrix {
    let (s, c) = degrees.to_radians().sin_cos();
    [
        c, 0.0, -s, 0.0, 0.0, 1.0, 0.0, 0.0, s, 0.0, c, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

fn times(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|i| {
        let (col, row) = (i / 4, i % 4);
        (0..4).map(|k| a[k * 4 + row] * b[col * 4 + k]).sum()
    })
}

pub(super) fn chain(matrices: &[Matrix]) -> Matrix {
    matrices
        .iter()
        .fold(translate(0.0, 0.0, 0.0), |a, b| times(&a, b))
}

/// Where a point of a plane with a transform in a context of a size
/// shows: w = 1 + z / d around the centre of the context.
pub(super) fn shown(m: &Matrix, [cx, cy]: [f64; 2], u: f64, v: f64) -> (f64, f64) {
    let at: Vec<f64> = (0..3)
        .map(|r| m[r] * u + m[4 + r] * v + m[12 + r])
        .collect();
    let w = 1.0 + at[2] / EYE;
    (cx + (at[0] - cx) / w, cy + (at[1] - cy) / w)
}

pub(super) fn space(core: &mut Core, size: [f64; 2]) -> crate::testing::Client {
    let mut wm = core.named("wm");
    let grant = json!({"client": "wm", "capabilities": ["screen.capture"]});
    core.admin().ok(core, "grants.set", grant);
    let commands = json!({"commands": [
        {"create": {"id": "space", "kind": "group", "parent": "root",
                    "props": {"size": size, "perspective": EYE}}},
        {"create": {"id": "eye", "kind": "group", "parent": "space"}},
    ]});
    wm.ok(core, "scene.apply", commands);
    wm
}

pub(super) fn rect(id: &str, size: [f64; 2], color: [f64; 4], matrix: &Matrix) -> Value {
    json!({"create": {"id": id, "kind": "rect", "parent": "eye", "props": {
        "size": size, "color": color, "transform": {"matrix": matrix}}}})
}

pub(super) const RED: [u8; 4] = [255, 0, 0, 255];
const BLACK: [u8; 4] = [0, 0, 0, 255];

pub(super) fn capture(
    core: &mut Core,
    wm: &mut crate::testing::Client,
) -> impl Fn(f64, f64) -> [u8; 4] + use<> {
    let picture = wm.ok(core, "screen.capture", json!({"output": "test-1"}));
    let (width, rgba) = decode(&picture);
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "x and y are pixel positions inside the frame, so non-negative"
    )]
    move |x: f64, y: f64| {
        let at = (y as usize * width + x as usize) * 4;
        rgba[at..at + 4].try_into().expect("a pixel")
    }
}

/// The rect of 200 by 100 shows inside and not outside where the math of
/// the context puts it: 4 points inside, 4 outside.
fn assert_shows(pixel: &impl Fn(f64, f64) -> [u8; 4], m: &Matrix) {
    let centre = [320.0, 240.0];
    let inside = [(20.0, 10.0), (180.0, 10.0), (180.0, 90.0), (20.0, 90.0)];
    let outside = [(-20.0, 50.0), (220.0, 50.0), (100.0, -15.0), (100.0, 115.0)];
    for ((u, v), want) in inside
        .iter()
        .map(|p| (p, RED))
        .chain(outside.iter().map(|p| (p, BLACK)))
    {
        let (x, y) = shown(m, centre, *u, *v);
        assert_eq!(pixel(x, y), want, "the point {u}, {v} at {x:.1}, {y:.1}");
    }
}

fn turned_rect() -> Matrix {
    chain(&[
        translate(320.0, 240.0, 200.0),
        turn_y(60.0),
        translate(-100.0, -50.0, 0.0),
    ])
}

#[test]
fn a_rect_at_depth_turned_about_y_shows_where_the_math_puts_it() {
    let mut core = Core::with_renderer();
    core.add_output("test-1", (640, 480));
    let mut wm = space(&mut core, [640.0, 480.0]);
    let m = turned_rect();
    let commands = json!({"commands": [rect("r", [200.0, 100.0], [1.0, 0.0, 0.0, 1.0], &m)]});
    wm.ok(&mut core, "scene.apply", commands);
    assert_shows(&capture(&mut core, &mut wm), &m);
}

#[test]
fn one_update_of_the_camera_moves_the_plane() {
    let mut core = Core::with_renderer();
    core.add_output("test-1", (640, 480));
    let mut wm = space(&mut core, [640.0, 480.0]);
    let m = turned_rect();
    let commands = json!({"commands": [rect("r", [200.0, 100.0], [1.0, 0.0, 0.0, 1.0], &m)]});
    wm.ok(&mut core, "scene.apply", commands);
    assert_shows(&capture(&mut core, &mut wm), &m);
    let camera = chain(&[translate(-60.0, 20.0, -100.0), turn_y(-10.0)]);
    let update = json!({"commands": [
        {"update": {"id": "eye", "props": {"transform": {"matrix": camera}}}},
    ]});
    wm.ok(&mut core, "scene.apply", update);
    assert_shows(&capture(&mut core, &mut wm), &times(&camera, &m));
}

/// Two rects that cross in the middle: the blue one, later in the scene,
/// is in front on the left only.
fn crossing(core: &mut Core) -> crate::testing::Client {
    core.add_output("test-1", (640, 480));
    let mut wm = space(core, [640.0, 480.0]);
    let at = |degrees| {
        chain(&[
            translate(320.0, 240.0, 0.0),
            turn_y(degrees),
            translate(-150.0, -100.0, 0.0),
        ])
    };
    let commands = json!({"commands": [
        rect("a", [300.0, 200.0], [0.0, 1.0, 0.0, 1.0], &at(30.0)),
        rect("b", [300.0, 200.0], [0.0, 0.0, 1.0, 1.0], &at(-30.0)),
    ]});
    wm.ok(core, "scene.apply", commands);
    wm
}

#[test]
fn two_crossing_planes_each_show_in_front_on_their_half() {
    let mut core = Core::with_renderer();
    let mut wm = crossing(&mut core);
    let pixel = capture(&mut core, &mut wm);
    assert_eq!(
        pixel(260.0, 240.0),
        [0, 0, 255, 255],
        "b in front on the left"
    );
    assert_eq!(
        pixel(380.0, 240.0),
        [0, 255, 0, 255],
        "a in front on the right"
    );
    assert!(core.state.assets.stats.splits >= 2, "the planes split");
}

#[test]
fn two_crossing_planes_each_take_the_input_on_their_half() {
    let mut core = Core::new();
    crossing(&mut core);
    let under = |core: &Core, x: f64, y: f64| {
        let spot = core.state.spot((x, y).into()).expect("a spot");
        crate::render::node_under(&core.state, &spot)
    };
    assert_eq!(under(&core, 260.0, 240.0).as_deref(), Some("b"));
    assert_eq!(under(&core, 380.0, 240.0).as_deref(), Some("a"));
    assert_eq!(under(&core, 20.0, 20.0), None, "the empty context");
}

#[test]
fn a_window_in_a_context_takes_input_through_the_ray() {
    let mut core = Core::new();
    core.add_output("test-1", (800, 600));
    let mut wayland = Wayland::connect(&mut core);
    let window = wayland.toplevel(&mut core, "window");
    wayland.attach(&mut core, &window, (100, 80));
    let mut wm = space(&mut core, [800.0, 600.0]);
    let m = chain(&[
        translate(400.0, 300.0, 200.0),
        turn_y(40.0),
        translate(-50.0, -40.0, 0.0),
    ]);
    let centre = [400.0, 300.0];
    let (sx, sy) = shown(&m, centre, 25.0, 40.0);
    let commands = json!({"commands": [
        rect("shield", [20.0, 20.0], [1.0, 1.0, 1.0, 1.0],
             &translate(sx - 10.0, sy - 10.0, 0.0)),
        {"attach": {"surface": "s1", "parent": "eye"}},
        {"update": {"id": "s1", "props": {"transform": {"matrix": m}}}},
    ]});
    wm.ok(&mut core, "scene.apply", commands);
    wm.ok(&mut core, "events.subscribe", json!({"events": []}));
    motions(&mut wayland, &mut core);
    let (x, y) = shown(&m, centre, 75.0, 40.0);
    move_to(&mut core, (x, y).into());
    let entered = motions(&mut wayland, &mut core);
    assert!(
        entered.last().is_some_and(|at| close(*at, (75.0, 40.0))),
        "the window gets the point of the ray: {entered:?}"
    );
    click(&mut core, true);
    click(&mut core, false);
    move_to(&mut core, (sx, sy).into());
    click(&mut core, true);
    click(&mut core, false);
    let events = node_events(&mut wm, &mut core);
    let pressed: Vec<&Value> = events
        .iter()
        .filter(|e| e["event"] == "pointer.pressed")
        .collect();
    let nodes: Vec<&Value> = pressed.iter().map(|e| &e["node"]).collect();
    assert_eq!(nodes, [&json!("s1"), &json!("shield")], "the nearer plane");
    assert!(close(local(pressed[0]), (75.0, 40.0)), "{pressed:?}");
    assert!(close(local(pressed[1]), (10.0, 10.0)), "{pressed:?}");
}

#[test]
fn the_rects_of_a_query_follow_the_projection() {
    let mut core = Core::new();
    core.add_output("test-1", (640, 480));
    let mut wm = space(&mut core, [640.0, 480.0]);
    let m = turned_rect();
    let commands = json!({"commands": [rect("r", [200.0, 100.0], [1.0, 0.0, 0.0, 1.0], &m)]});
    wm.ok(&mut core, "scene.apply", commands);
    let found = wm.ok(&mut core, "scene.query", json!({"selector": "id:r"}));
    let got: Vec<f64> = found[0]["rects"]["test-1"]
        .as_array()
        .expect("a rect")
        .iter()
        .map(|v| v.as_f64().unwrap())
        .collect();
    let corners = [(0.0, 0.0), (200.0, 0.0), (200.0, 100.0), (0.0, 100.0)]
        .map(|(u, v)| shown(&m, [320.0, 240.0], u, v));
    let left = corners.iter().map(|c| c.0).fold(f64::MAX, f64::min);
    let right = corners.iter().map(|c| c.0).fold(f64::MIN, f64::max);
    let top = corners.iter().map(|c| c.1).fold(f64::MAX, f64::min);
    let bottom = corners.iter().map(|c| c.1).fold(f64::MIN, f64::max);
    for (got, want) in got.iter().zip([left, top, right - left, bottom - top]) {
        assert!((got - want).abs() < 1e-6, "{got} != {want}");
    }
}

#[test]
fn a_shader_in_a_context_reads_depth_and_facing() {
    let dir = crate::testing::scratch_dir("chora-facing");
    let shader = dir.join("facing.frag");
    std::fs::write(
        &shader,
        "precision mediump float;\nuniform float depth;\nuniform float facing;\n\
         void main() { gl_FragColor = vec4(depth * 0.5, facing, 0.0, 1.0); }\n",
    )
    .unwrap();
    let mut core = Core::with_renderer();
    core.add_output("test-1", (640, 480));
    let mut wm = space(&mut core, [640.0, 480.0]);
    let flat = translate(270.0, 190.0, 0.0);
    let commands = json!({"commands": [
        {"create": {"id": "glow", "kind": "shader", "parent": "eye", "props": {
            "size": [100, 100], "shader": shader, "transform": {"matrix": flat}}}},
    ]});
    wm.ok(&mut core, "scene.apply", commands);
    let near = |got: [u8; 4], want: [u8; 4]| {
        got.iter()
            .zip(want)
            .all(|(g, w)| (i16::from(*g) - i16::from(w)).abs() <= 3)
    };
    let got = capture(&mut core, &mut wm)(320.0, 240.0);
    assert!(near(got, [128, 255, 0, 255]), "at 1:1: {got:?}");
    let far = chain(&[
        translate(320.0, 240.0, EYE),
        turn_y(60.0),
        translate(-50.0, -50.0, 0.0),
    ]);
    let update = json!({"commands": [
        {"update": {"id": "glow", "props": {"transform": {"matrix": far}}}},
    ]});
    wm.ok(&mut core, "scene.apply", update);
    let got = capture(&mut core, &mut wm)(320.0, 240.0);
    assert!(
        near(got, [255, 128, 0, 255]),
        "twice as far, turned 60: {got:?}"
    );
    std::fs::remove_dir_all(&dir).unwrap();
}

pub(super) fn turn_x(degrees: f64) -> Matrix {
    let (s, c) = degrees.to_radians().sin_cos();
    [
        1.0, 0.0, 0.0, 0.0, 0.0, c, s, 0.0, 0.0, -s, c, 0.0, 0.0, 0.0, 0.0, 1.0,
    ]
}

/// A floor one pixel below the eye from 200 behind the eye to 1000 in
/// front of the centre, and a blue wall far behind it. The floor shows
/// below the horizon down to w = 1/64, at y = 240 + 64 = 304; below that
/// the near plane cuts it and the wall shows.
pub(super) fn floor(core: &mut Core) -> crate::testing::Client {
    core.add_output("test-1", (640, 480));
    let mut wm = space(core, [640.0, 480.0]);
    let floor = chain(&[translate(-680.0, 241.0, -1000.0), turn_x(90.0)]);
    let commands = json!({"commands": [
        rect("wall", [4000.0, 4000.0], [0.0, 0.0, 1.0, 1.0],
             &translate(-1700.0, -1700.0, 2000.0)),
        rect("floor", [2000.0, 2000.0], [1.0, 0.0, 0.0, 1.0], &floor),
    ]});
    wm.ok(core, "scene.apply", commands);
    wm
}

#[test]
fn a_plane_through_the_near_plane_shows_and_takes_input_only_in_front_of_it() {
    let mut core = Core::with_renderer();
    let mut wm = floor(&mut core);
    let pixel = capture(&mut core, &mut wm);
    assert_eq!(
        pixel(320.0, 280.0),
        RED,
        "the floor in front of the near plane"
    );
    assert_eq!(
        pixel(320.0, 400.0),
        [0, 0, 255, 255],
        "the wall past the cut"
    );
    let under = |core: &Core, x: f64, y: f64| {
        let spot = core.state.spot((x, y).into()).expect("a spot");
        crate::render::node_hit(&core.state, &spot)
    };
    let (node, at) = under(&core, 320.0, 280.0).expect("the floor");
    assert_eq!(node, "floor");
    assert!(close((at.x, at.y), (1000.0, 220.0)), "{at:?}");
    assert_eq!(
        under(&core, 320.0, 400.0).map(|(node, _)| node).as_deref(),
        Some("wall")
    );
    let found = wm.ok(&mut core, "scene.query", json!({"selector": "id:floor"}));
    let height = found[0]["rects"]["test-1"][3].as_f64().expect("a rect");
    assert!(
        (63.0..64.0).contains(&height),
        "the box ends at the cut: {height}"
    );
}

#[test]
fn a_drag_toward_the_horizon_tells_a_clamped_local_point() {
    let mut core = Core::new();
    let mut wm = floor(&mut core);
    wm.ok(&mut core, "events.subscribe", json!({"events": []}));
    move_to(&mut core, (320.0, 280.0).into());
    click(&mut core, true);
    move_to(&mut core, (320.0, 240.000_01).into());
    click(&mut core, false);
    let events = node_events(&mut wm, &mut core);
    let moved = events
        .iter()
        .find(|e| e["event"] == "pointer.moved")
        .expect("a motion");
    assert!(close(local(moved), (1000.0, 1e6)), "{moved:?}");
}

#[test]
fn a_piece_that_the_budget_leaves_out_takes_input_and_gives_it_to_nobody() {
    let mut core = Core::with_renderer();
    let mut wm = space(&mut core, [640.0, 480.0]);
    wm.ok(&mut core, "output.add", json!({"spec": "640x480"}));
    let at = |degrees| {
        chain(&[
            translate(320.0, 240.0, 0.0),
            turn_y(degrees),
            translate(-2048.0, -2048.0, 0.0),
        ])
    };
    let big = |id: &str, degrees: f64| {
        json!({"create": {"id": id, "kind": "rect", "parent": "eye", "props": {
            "size": [4096, 4096], "color": [1, 1, 1, 1], "radius": 8,
            "clip": {"radius": 8}, "transform": {"matrix": at(degrees)}}}})
    };
    let commands = json!({"commands": [big("a", 30.0), big("b", -30.0)]});
    wm.ok(&mut core, "scene.apply", commands);
    crate::backend::headless::render_all(&mut core.state);
    let left_out = core.state.assets.frame_left_out["HEADLESS-1"].clone();
    assert_eq!(left_out.len(), 1, "{left_out:?}");
    let (hidden, shown, hidden_at, shown_at) = if left_out[0] == "a" {
        ("a", "b", 380.0, 260.0)
    } else {
        ("b", "a", 260.0, 380.0)
    };
    let under = |core: &Core, x: f64| {
        let spot = core.state.spot((x, 240.0).into()).expect("a spot");
        crate::render::node_under(&core.state, &spot)
    };
    assert_eq!(under(&core, shown_at).as_deref(), Some(shown));
    assert_eq!(
        under(&core, hidden_at),
        None,
        "{hidden} shows nothing there"
    );
}

/// The pieces of the context `space` with the list they index.
fn pieces_of(core: &Core) -> (Vec<String>, Vec<crate::space::Piece>, Vec<Matrix>) {
    let scene = &core.state.scene;
    let roots = scene.layer_list(chora_scene::ROOT);
    let context = roots
        .iter()
        .find(|p| p.node.id == "space")
        .expect("a context");
    let list = scene.context_list(context);
    let (windows, assets) = (&core.state.windows, &core.state.assets);
    let pieces = crate::space::order(context, &list, |p| super::flat(windows, assets, p));
    let ids = list.iter().map(|p| p.node.id.clone()).collect();
    let transforms = list.iter().map(|p| *p.transform.matrix()).collect();
    (ids, pieces, transforms)
}

/// Each part of a piece draws its corners where the hit test takes them.
fn assert_parts_draw_where_they_hit(core: &Core) {
    let (_, pieces, transforms) = pieces_of(core);
    for piece in &pieces {
        let Some(part) = &piece.part else { continue };
        let m = &transforms[piece.plane];
        for ([u, v], [x, y]) in part.corners.iter().zip(part.shown) {
            let w = m[3] * u + m[7] * v + m[15];
            let drawn = (
                (m[0] * u + m[4] * v + m[12]) / w,
                (m[1] * u + m[5] * v + m[13]) / w,
            );
            assert!(
                (drawn.0 - x).abs() < 1e-6 && (drawn.1 - y).abs() < 1e-6,
                "a corner draws at {drawn:?} and hits at {:?}",
                (x, y)
            );
        }
    }
}

/// The soft rim of a plane covers a part of the pixel beside it, so a pixel
/// shows the plane that a click there hits, or a mix with the planes that a
/// click one pixel beside it hits.
#[test]
fn two_hundred_crossing_planes_stay_fast_and_draw_where_they_hit() {
    let mut core = Core::with_renderer();
    core.add_output("test-1", (640, 480));
    let mut wm = space(&mut core, [640.0, 480.0]);
    let commands: Vec<Value> = (0..200)
        .map(|i| {
            let m = chain(&[
                translate(320.0, 240.0, 0.0),
                turn_y(f64::from(i) * 0.9),
                translate(-150.0, -100.0, 0.0),
            ]);
            rect(
                &format!("p{i}"),
                [300.0, 200.0],
                [f64::from(i) / 255.0, 1.0, 0.0, 1.0],
                &m,
            )
        })
        .collect();
    wm.ok(&mut core, "scene.apply", json!({"commands": commands}));
    let start = std::time::Instant::now();
    let (_, pieces, _) = pieces_of(&core);
    assert!(pieces.len() <= 4 * 200, "{} pieces", pieces.len());
    let pixel = capture(&mut core, &mut wm);
    let number = |x: f64, y: f64| -> Option<u8> {
        let spot = core.state.spot((x + 0.5, y + 0.5).into()).expect("a spot");
        let hit = crate::render::node_under(&core.state, &spot)?;
        Some(hit[1..].parse().expect("a number"))
    };
    let mut wrong = Vec::new();
    for x in (170..470).step_by(7) {
        for y in [180, 240, 300] {
            let (x, y) = (f64::from(x), f64::from(y));
            let near = [-1.0, 0.0, 1.0].map(|by| number(x + by, y));
            let [r, g, ..] = pixel(x, y);
            let mut hits = near.iter().flatten();
            let first = *hits.next().unwrap_or(&0);
            let (least, most) = hits.fold((first, first), |(a, b), n| (a.min(*n), b.max(*n)));
            let same = if g == 255 {
                near != [None; 3] && (least..=most).contains(&r)
            } else {
                near.contains(&None)
            };
            if !same {
                wrong.push((x, y, near, r, g));
            }
        }
    }
    assert!(start.elapsed().as_secs() < 20, "{:?}", start.elapsed());
    assert!(wrong.is_empty(), "draw and hit differ at {wrong:?}");
}

/// The colours at the places `at` of a cube of two sides, seen on its
/// corner, with two wobbling panes that bend as a mesh: a near one before
/// the corner and a far one behind the cube, created in the order `ids`.
fn before_and_behind_a_corner(ids: &[&str], at: &[f64]) -> Vec<[u8; 4]> {
    let mut core = Core::with_renderer();
    core.add_output("test-1", (640, 480));
    let mut wm = space(&mut core, [640.0, 480.0]);
    let side = |degrees| {
        chain(&[
            translate(280.0, 240.0, 300.0),
            turn_y(degrees),
            translate(-150.0, -100.0, -150.0),
        ])
    };
    let bent = |id: &str, color: [f64; 4], z: f64| {
        let mut pane = rect(id, [300.0, 200.0], color, &translate(200.0, 140.0, z));
        pane["create"]["props"]["mesh"] = json!({"cols": 1, "rows": 1,
            "points": [[0, 0], [300, 0], [0, 200], [300, 200]]});
        pane
    };
    let commands: Vec<Value> = (ids.iter())
        .map(|id| match *id {
            "front" => rect(id, [300.0, 200.0], [0.0, 1.0, 0.0, 1.0], &side(30.0)),
            "side" => rect(id, [300.0, 200.0], [0.0, 0.0, 1.0, 1.0], &side(-60.0)),
            "near" => bent(id, [1.0, 0.0, 0.0, 1.0], 20.0),
            _ => bent("far", [1.0, 1.0, 1.0, 1.0], 700.0),
        })
        .collect();
    wm.ok(&mut core, "scene.apply", json!({"commands": commands}));
    let pixel = capture(&mut core, &mut wm);
    at.iter().map(|x| pixel(*x, 240.0)).collect()
}

/// The film of 12-22 at 62 s: a pane that was dragged past a corner of the
/// cube showed before the one side and behind the other. The splitter cuts
/// along the whole plane of a side, also far beyond the side, and a mesh
/// drew at the place of the part that lay behind that plane.
#[test]
fn a_bent_pane_shows_whole_before_the_corner_of_a_cube_and_none_of_it_behind() {
    let places = [160.0, 230.0, 330.0, 400.0, 470.0];
    let sides = before_and_behind_a_corner(&["front", "side"], &places);
    let (green, blue) = ([0, 255, 0, 255], [0, 0, 255, 255]);
    assert_eq!(sides, [green, green, green, blue, BLACK], "the bare corner");
    for ids in [
        ["front", "side", "near", "far"],
        ["near", "front", "side", "far"],
        ["far", "side", "front", "near"],
        ["side", "near", "far", "front"],
    ] {
        let shown = before_and_behind_a_corner(&ids, &places);
        assert_eq!(shown, [green, RED, RED, RED, RED], "{ids:?}");
        let ids: Vec<&str> = ids.into_iter().filter(|id| *id != "near").collect();
        let shown = before_and_behind_a_corner(&ids, &places);
        assert_eq!(shown[..4], [green, green, green, blue], "{ids:?}");
    }
}

/// A front plane, created first, and a back plane, created second, both
/// over the centre of a context `parent`.
fn front_and_back(parent: &str) -> Vec<Value> {
    let at = |z: f64| translate(220.0, 140.0, z);
    vec![
        json!({"create": {"id": "front", "kind": "rect", "parent": parent, "props": {
            "size": [200, 200], "color": [0, 1, 0, 1], "transform": {"matrix": at(0.0)}}}}),
        json!({"create": {"id": "back", "kind": "rect", "parent": parent, "props": {
            "size": [200, 200], "color": [0, 0, 1, 1], "transform": {"matrix": at(300.0)}}}}),
    ]
}

#[test]
fn a_nested_context_gives_the_input_to_its_front_plane() {
    let mut core = Core::new();
    core.add_output("test-1", (640, 480));
    let mut wm = space(&mut core, [640.0, 480.0]);
    let mut commands = vec![
        json!({"create": {"id": "inner", "kind": "group", "parent": "eye",
        "props": {"size": [640, 480], "perspective": EYE,
                  "transform": {"matrix": translate(0.0, 0.0, 100.0)}}}}),
    ];
    commands.extend(front_and_back("inner"));
    wm.ok(&mut core, "scene.apply", json!({"commands": commands}));
    let spot = core.state.spot((320.0, 240.0).into()).expect("a spot");
    assert_eq!(
        crate::render::node_under(&core.state, &spot).as_deref(),
        Some("front")
    );
}

#[test]
fn a_rotated_context_gives_the_input_to_its_front_plane() {
    let mut core = Core::new();
    core.add_output("test-1", (640, 480));
    let mut wm = core.named("wm");
    let mut commands = vec![
        json!({"create": {"id": "tilted", "kind": "group", "parent": "root",
        "props": {"size": [640, 480], "perspective": EYE,
                  "transform": {"translate": [40, 0], "rotate": 5}}}}),
    ];
    commands.extend(front_and_back("tilted"));
    wm.ok(&mut core, "scene.apply", json!({"commands": commands}));
    let (s, c) = 5_f64.to_radians().sin_cos();
    let at = (40.0 + 320.0 * c - 240.0 * s, 320.0 * s + 240.0 * c);
    let spot = core.state.spot(at.into()).expect("a spot");
    assert_eq!(
        crate::render::node_under(&core.state, &spot).as_deref(),
        Some("front")
    );
}

#[test]
fn a_split_plane_under_its_own_projective_matrix_draws_where_it_hits() {
    let mut core = Core::new();
    let mut wm = crossing(&mut core);
    let mut own = translate(0.0, 0.0, 0.0);
    own[3] = 0.002;
    let m = chain(&[
        translate(320.0, 240.0, 0.0),
        turn_y(-30.0),
        own,
        translate(-150.0, -100.0, 0.0),
    ]);
    let update = json!({"commands": [
        {"update": {"id": "b", "props": {"transform": {"matrix": m}}}},
    ]});
    wm.ok(&mut core, "scene.apply", update);
    let (ids, pieces, _) = pieces_of(&core);
    assert!(
        pieces
            .iter()
            .any(|p| p.part.is_some() && ids[p.plane] == "b"),
        "the plane with its own w splits"
    );
    assert_parts_draw_where_they_hit(&core);
}

#[test]
fn coplanar_planes_keep_the_order_of_the_scene() {
    let mut core = Core::with_renderer();
    core.add_output("test-1", (640, 480));
    let mut wm = space(&mut core, [640.0, 480.0]);
    let pane = chain(&[
        translate(320.0, 240.0, 100.0),
        turn_y(30.0),
        translate(-100.0, -100.0, 0.0),
    ]);
    let glow = times(&pane, &translate(-10.0, -10.0, 0.0));
    let across = chain(&[
        translate(320.0, 240.0, 100.0),
        turn_y(-30.0),
        translate(-150.0, -100.0, 0.0),
    ]);
    let commands = json!({"commands": [
        rect("glow", [220.0, 220.0], [1.0, 0.0, 0.0, 1.0], &glow),
        rect("pane", [200.0, 200.0], [0.0, 1.0, 0.0, 1.0], &pane),
        rect("across", [300.0, 200.0], [0.0, 0.0, 1.0, 1.0], &across),
    ]});
    wm.ok(&mut core, "scene.apply", commands);
    let pixel = capture(&mut core, &mut wm);
    let centre = [320.0, 240.0];
    let (x, y) = shown(&pane, centre, 180.0, 100.0);
    assert_eq!(pixel(x, y), [0, 255, 0, 255], "the pane over its glow");
    let (x, y) = shown(&pane, centre, 205.0, 100.0);
    assert_eq!(pixel(x, y), RED, "the glow around the pane");
    let spot = core.state.spot((x, y).into()).expect("a spot");
    assert_eq!(
        crate::render::node_under(&core.state, &spot).as_deref(),
        Some("glow")
    );
}

#[test]
fn a_context_keeps_its_perspective_when_the_watchdog_drops_the_effects() {
    let mut core = Core::new();
    core.add_output("test-1", (640, 480));
    let mut wm = space(&mut core, [640.0, 480.0]);
    let commands = json!({"commands": [
        rect("behind", [200.0, 200.0], [1.0, 0.0, 0.0, 1.0],
             &translate(220.0, 140.0, -3.0 * EYE)),
    ]});
    wm.ok(&mut core, "scene.apply", commands);
    core.state.scene.drop_effects("wm");
    assert!(
        core.state
            .scene
            .node("space")
            .is_some_and(|n| n.props.perspective.is_some()),
        "the space stays 3D"
    );
    let spot = core.state.spot((320.0, 240.0).into()).expect("a spot");
    assert_eq!(
        crate::render::node_under(&core.state, &spot),
        None,
        "a pane behind the eye takes no click"
    );
}

/// A core with a screen, a window manager that may capture it, and a
/// shader that paints all green.
fn shaded(name: &str) -> (Core, Client, std::path::PathBuf) {
    let green = crate::testing::scratch_dir(name).join("green.frag");
    let body = "precision mediump float; void main() { gl_FragColor = vec4(0.0, 1.0, 0.0, 1.0); }";
    std::fs::write(&green, body).unwrap();
    let mut core = Core::with_renderer();
    core.add_output("test-1", (640, 480));
    let wm = core.named("wm");
    let grant = json!({"client": "wm", "capabilities": ["screen.capture"]});
    core.admin().ok(&mut core, "grants.set", grant);
    (core, wm, green)
}

/// Tiling on a slow machine lost every sign of the focus: the watchdog took
/// the shaders of its borders and nothing was left (round 1 of the
/// simulated users, 12-24).
#[test]
fn a_shader_node_without_its_shader_draws_its_plain_border() {
    let (mut core, mut wm, green) = shaded("chora-plain");
    let props = json!({"size": [200.0, 100.0], "shader": green,
        "transform": {"translate": [100.0, 100.0]},
        "radius": 4.0, "border": {"width": 10.0, "color": [1.0, 0.0, 0.0, 1.0]}});
    let node = json!({"id": "ring", "kind": "shader", "parent": "root", "props": props});
    wm.ok(
        &mut core,
        "scene.apply",
        json!({"commands": [{"create": node}]}),
    );
    let pixel = capture(&mut core, &mut wm);
    assert_eq!(pixel(105.0, 150.0), [0, 255, 0, 255], "the shader draws");
    assert!(core.state.scene.drop_effects("wm"));
    let pixel = capture(&mut core, &mut wm);
    assert_eq!(pixel(105.0, 150.0), RED, "the border along the edge");
    assert_ne!(pixel(200.0, 150.0), RED, "nothing inside it");
}

/// A desktop on a face of the cube and the picture of a window in a list
/// are shader nodes too: without the shader they show what they read, and
/// not an empty place.
#[test]
fn a_shader_node_without_its_shader_shows_the_node_that_it_reads() {
    let (mut core, mut wm, green) = shaded("chora-picture");
    let shows = |id: &str, x: f64, uniforms: serde_json::Value| {
        json!({"create": {"id": id, "kind": "shader", "parent": "root",
            "props": {"size": [100.0, 100.0], "shader": green, "uniforms": uniforms,
                "transform": {"translate": [x, 100.0]}}}})
    };
    let hidden = |id: &str, color: [f64; 4]| {
        json!({"create": {"id": id, "kind": "rect", "parent": "root",
            "props": {"size": [50.0, 50.0], "color": color, "opacity": 0.0}}})
    };
    let commands = json!({"commands": [
        hidden("red", [1.0, 0.0, 0.0, 1.0]),
        hidden("blue", [0.0, 0.0, 1.0, 1.0]),
        shows("one", 100.0, json!({"win": {"node": "red"}, "glow": 1.0})),
        shows("two", 300.0, json!({"from": {"node": "red"}, "to": {"node": "blue"}})),
    ]});
    wm.ok(&mut core, "scene.apply", commands);
    let pixel = capture(&mut core, &mut wm);
    assert_eq!(pixel(150.0, 150.0), [0, 255, 0, 255], "the shader draws");
    assert!(core.state.scene.drop_effects("wm"));
    let pixel = capture(&mut core, &mut wm);
    assert_eq!(pixel(150.0, 150.0), RED, "the node that it reads");
    let bare = pixel(20.0, 20.0);
    assert_eq!(pixel(350.0, 150.0), bare, "of two, none is the picture");
}
