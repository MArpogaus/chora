//! Tests of 2D sampling (#76): an image drawn smaller than its file shows
//! the mean of the covered pixels, and an image sized to whole physical
//! pixels at a fractional output scale stays sharp.

use super::planes::decode;
use crate::{
    backend::headless::render_all,
    testing::{Client, Core},
};

use serde_json::json;

const OUTPUT: &str = "HEADLESS-1";

fn checkerboard(name: &str, side: u32) -> (chora_scene::testing::TempDir, String) {
    let dir = chora_scene::testing::TempDir::new("chora-sampling");
    let path = dir.join(format!("{name}.png"));
    let file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut encoder = png::Encoder::new(file, side, side);
    encoder.set_color(png::ColorType::Grayscale);
    let mut writer = encoder.write_header().unwrap();
    let pixels: Vec<u8> = (0..side * side)
        .map(|i| {
            if (i % side + i / side).is_multiple_of(2) {
                0
            } else {
                255
            }
        })
        .collect();
    writer.write_image_data(&pixels).unwrap();
    let path = path.to_str().unwrap().to_owned();
    (dir, path)
}

fn show(core: &mut Core, wm: &mut Client, path: &str, size: [f64; 2], at: [f64; 2]) {
    let props = json!({"image": path, "size": size, "transform": {"translate": at}});
    show_with(core, wm, &props);
}

fn show_with(core: &mut Core, wm: &mut Client, props: &serde_json::Value) {
    let commands = json!({"commands": [{"create": {"id": "picture", "kind": "image",
        "parent": "root", "props": props}}]});
    let id = wm.send("scene.apply", commands);
    for _ in 0..1000 {
        if let Some(answer) = wm.answer(core, id) {
            answer.expect("the image loads");
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    panic!("no answer after the decode");
}

fn world(scale: f64) -> (Core, Client) {
    let mut core = Core::with_renderer();
    let mut wm = core.named("wm");
    let grant = json!({"client": "wm", "capabilities": ["screen.capture"]});
    core.admin().ok(&mut core, "grants.set", grant);
    wm.ok(&mut core, "output.add", json!({"spec": "640x480"}));
    let configure = json!({"output": OUTPUT, "scale": scale});
    wm.ok(&mut core, "output.configure", configure);
    (core, wm)
}

fn picture(core: &mut Core, wm: &mut Client) -> (usize, Vec<u8>) {
    let id = wm.send("screen.capture", json!({"output": OUTPUT}));
    let answer = (0..100)
        .find_map(|_| {
            render_all(&mut core.state);
            wm.answer(core, id)
        })
        .expect("a capture")
        .expect("the capture succeeds");
    decode(&answer)
}

fn region(core: &mut Core, wm: &mut Client, from: [usize; 2], side: usize) -> (f64, f64) {
    let (width, rgba) = picture(core, wm);
    let values: Vec<f64> = (from[1]..from[1] + side)
        .flat_map(|y| (from[0]..from[0] + side).map(move |x| (x, y)))
        .map(|(x, y)| f64::from(rgba[(y * width + x) * 4]))
        .collect();
    #[expect(clippy::cast_precision_loss, reason = "a sample count, exact in f64")]
    let count = values.len() as f64;
    let mean = values.iter().sum::<f64>() / count;
    let variance = values.iter().map(|v| (v - mean).powi(2)).sum::<f64>() / count;
    (mean, variance.sqrt())
}

#[test]
fn an_image_scaled_down_by_a_fraction_shows_the_mean() {
    let (mut core, mut wm) = world(1.0);
    let (_dir, path) = checkerboard("down", 512);
    show(&mut core, &mut wm, &path, [100.0, 100.0], [50.0, 50.0]);
    let (mean, deviation) = region(&mut core, &mut wm, [52, 52], 96);
    assert!((mean - 127.5).abs() < 4.0, "mean {mean}");
    assert!(deviation < 8.0, "standard deviation {deviation}");
}

#[test]
fn an_image_of_whole_physical_pixels_at_a_fractional_scale_stays_sharp() {
    let (mut core, mut wm) = world(1.25);
    let (_dir, path) = checkerboard("sharp", 512);
    show(&mut core, &mut wm, &path, [409.6, 409.6], [68.0, 20.0]);
    let (_, deviation) = region(&mut core, &mut wm, [85, 25], 400);
    assert!(deviation > 120.0, "standard deviation {deviation}");
}

/// A layer that clips shows its texture pixel for pixel, as a tile of a
/// window does: `at` puts its corner between two pixels, or `size` its
/// far edge.
fn a_clipped_picture_is_sharp(size: f64, at: f64) {
    let (mut core, mut wm) = world(1.25);
    let (_dir, path) = checkerboard("tile", 512);
    let commands = json!({"commands": [{"create": {"id": "tile", "kind": "group",
        "parent": "root", "props": {"size": [size, 380], "clip": {"radius": 10},
        "transform": {"translate": [at, at]}}}}]});
    wm.ok(&mut core, "scene.apply", commands);
    show(&mut core, &mut wm, &path, [409.6, 409.6], [0.0, 0.0]);
    let into = json!({"commands": [{"move": {"id": "picture", "parent": "tile"}}]});
    wm.ok(&mut core, "scene.apply", into);
    let (_, deviation) = region(&mut core, &mut wm, [40, 40], 400);
    assert!(deviation > 120.0, "standard deviation {deviation}");
}

#[test]
fn a_clip_between_two_pixels_of_a_fractional_scale_stays_sharp() {
    a_clipped_picture_is_sharp(420.0, 14.0);
}

#[test]
fn a_clip_of_a_fraction_of_a_pixel_at_a_fractional_scale_stays_sharp() {
    a_clipped_picture_is_sharp(413.0, 16.0);
}

fn colored(
    name: &str,
    side: u32,
    pixel: impl Fn(u32, u32) -> [u8; 3],
) -> (chora_scene::testing::TempDir, String) {
    let dir = chora_scene::testing::TempDir::new("chora-sampling");
    let path = dir.join(format!("{name}.png"));
    let file = std::io::BufWriter::new(std::fs::File::create(&path).unwrap());
    let mut encoder = png::Encoder::new(file, side, side);
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header().unwrap();
    let pixels: Vec<u8> = (0..side * side)
        .flat_map(|i| pixel(i % side, i / side))
        .collect();
    writer.write_image_data(&pixels).unwrap();
    let path = path.to_str().unwrap().to_owned();
    (dir, path)
}

#[test]
fn a_sliced_image_scaled_down_shows_no_color_of_the_next_slice() {
    let (mut core, mut wm) = world(1.0);
    let (_dir, path) = colored(
        "slice",
        256,
        |x, _| {
            if x < 6 { [255, 0, 0] } else { [0, 0, 255] }
        },
    );
    let props = json!({"image": path, "size": [64, 64], "slice": [6, 6, 6, 6],
        "transform": {"translate": [50, 50]}});
    show_with(&mut core, &mut wm, &props);
    let (width, rgba) = picture(&mut core, &mut wm);
    for x in 56..60 {
        let at = (80 * width + x) * 4;
        assert!(rgba[at] < 8, "red {} at column {x}", rgba[at]);
    }
}

fn damaged(core: &Core) -> u64 {
    core.state.assets.stats.damaged_frames
}

#[test]
fn a_moved_image_and_one_that_switches_step_damage_the_output() {
    let (mut core, mut wm) = world(1.0);
    let (_dir, path) = checkerboard("damage", 512);
    show(&mut core, &mut wm, &path, [100.0, 100.0], [50.0, 50.0]);
    for _ in 0..3 {
        render_all(&mut core.state);
    }
    let settled = damaged(&core);
    render_all(&mut core.state);
    assert_eq!(damaged(&core), settled, "a still image has no damage");
    let update = |props: serde_json::Value| json!({"commands": [{"update": {"id": "picture", "props": props}}]});
    wm.ok(
        &mut core,
        "scene.apply",
        update(json!({"transform": {"translate": [60, 50]}})),
    );
    render_all(&mut core.state);
    assert_eq!(damaged(&core), settled + 1, "a move");
    wm.ok(&mut core, "scene.apply", update(json!({"size": [40, 40]})));
    render_all(&mut core.state);
    assert_eq!(damaged(&core), settled + 2, "a step switch");
    let (mean, deviation) = region(&mut core, &mut wm, [62, 52], 36);
    assert!(
        (mean - 127.5).abs() < 4.0 && deviation < 8.0,
        "{mean} {deviation}"
    );
}

/// Shows white rects of 300x100 on the black output, each with the matrix
/// of its plane, and answers how much of a pixel shows, from 0 to 1.
fn planes(matrices: &[[f64; 16]]) -> impl Fn(usize, usize) -> f64 + use<> {
    let (mut core, mut wm) = world(1.0);
    let commands: Vec<serde_json::Value> = (matrices.iter().enumerate())
        .map(|(i, matrix)| {
            json!({"create": {"id": format!("plane-{i}"), "kind": "rect", "parent": "root",
                "props": {"size": [300, 100], "color": [1, 1, 1, 1],
                    "transform": {"matrix": matrix}}}})
        })
        .collect();
    wm.ok(&mut core, "scene.apply", json!({"commands": commands}));
    let (width, rgba) = picture(&mut core, &mut wm);
    move |x, y| f64::from(rgba[(y * width + x) * 4]) / 255.0
}

/// A plane turned in the screen, with its top left corner at a point.
fn turned(degrees: f64, [x, y]: [f64; 2]) -> [f64; 16] {
    let (sin, cos) = degrees.to_radians().sin_cos();
    [
        cos, sin, 0.0, 0.0, -sin, cos, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, x, y, 0.0, 1.0,
    ]
}

/// The slanted edges of the cube and of the panes stood like stairs
/// (round 1 of the simulated users, 12-24): the edge moves on by a part of
/// a pixel from column to column.
#[test]
fn a_slanted_edge_has_no_steps() {
    let shows = planes(&[turned(5.0, [150.0, 100.0])]);
    let edge = |x: usize| (60..160).map(|y| shows(x, y)).sum::<f64>();
    for x in 180..400 {
        let step = (edge(x) - edge(x + 1)).abs();
        assert!(step < 0.4, "a step of {step} at column {x}");
    }
}

/// An edge along the pixels stays sharp: no soft line beside a window.
#[test]
fn a_straight_edge_stays_sharp() {
    let shows = planes(&[turned(180.0, [400.0, 200.0])]);
    for (x, y) in (90..410).flat_map(|x| (90..210).map(move |y| (x, y))) {
        let inside = (100..400).contains(&x) && (100..200).contains(&y);
        assert!(
            (shows(x, y) - f64::from(u8::from(inside))).abs() < 0.01,
            "{} at {x}, {y}",
            shows(x, y)
        );
    }
}

/// Two planes that share an edge, as the faces of the cube do, show nothing
/// of the ground between them.
#[test]
fn no_seam_shows_between_two_planes_that_share_an_edge() {
    let (sin, cos) = 5_f64.to_radians().sin_cos();
    let below = [150.0 - 100.0 * sin, 100.0 + 100.0 * cos];
    let shows = planes(&[turned(5.0, [150.0, 100.0]), turned(5.0, below)]);
    for x in 160..420 {
        let least = (150..200).map(|y| shows(x, y)).fold(1.0, f64::min);
        assert!(least > 0.99, "{least} shows at column {x}");
    }
}

/// Text on a slanted pane fell apart (round 2 of the simulated users,
/// 12-25): a plane that shows several pixels of its picture in one pixel
/// of the screen shows their mean, not one of them.
#[test]
fn a_picture_squeezed_by_the_slant_of_its_plane_shows_the_mean() {
    let (mut core, mut wm) = world(1.0);
    let (_dir, path) = checkerboard("slant", 300);
    let (sin, cos) = 72_f64.to_radians().sin_cos();
    let matrix = [
        cos, 0.02, -sin, 0.0, 0.0, 1.0, 0.0, 0.0, sin, 0.0, cos, 0.0, 50.0, 50.0, 0.0, 1.0,
    ];
    let props = json!({"image": path, "size": [300, 300], "transform": {"matrix": matrix}});
    show_with(&mut core, &mut wm, &props);
    let (mean, deviation) = region(&mut core, &mut wm, [60, 70], 70);
    assert!((mean - 127.5).abs() < 6.0, "mean {mean}");
    assert!(deviation < 26.0, "standard deviation {deviation}");
}

/// A plane that shows its picture pixel by pixel stays as sharp as it was.
#[test]
fn a_picture_shown_pixel_by_pixel_on_a_plane_stays_sharp() {
    let (mut core, mut wm) = world(1.0);
    let (_dir, path) = checkerboard("still", 300);
    let props = json!({"image": path, "size": [300, 300],
        "transform": {"matrix": turned(180.0, [350.0, 350.0])}});
    show_with(&mut core, &mut wm, &props);
    let (_, deviation) = region(&mut core, &mut wm, [100, 100], 200);
    assert!(deviation > 120.0, "standard deviation {deviation}");
}
