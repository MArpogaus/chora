//! One placement rule while the cube stands back (design/beat3-cause.md, causes 2 and 3): a pane that the
//! construct shows then gets the nearest free slot, a box that holds the pane and its label, clear of the
//! cube and of every other pane with its label; a pane that has to move there glides over `LIFT_MS`, and no
//! pane is ever hidden to make room.

use super::{boxes, cube_core, laid, on_core, stepped_back, with_panes};
use crate::{Command, Construct, Content, Pane, space};
use chora_kit::runtime::Plugin;

use serde_json::json;

/// The box of the pane `name` on the screen together with its label: the pill that hangs a unit below
/// the middle of its bottom edge, inside the output (`voice.rs`, `place_neighbour`).
fn labelled(construct: &mut Construct, name: &str) -> [f64; 4] {
    let (b, _) = boxes(construct, name);
    let wide = construct
        .styled()
        .neighbour_label(0, name, (b[2] - b[0]).floor())
        .1;
    let unit = construct.settings.value.style.unit;
    let x = (f64::midpoint(b[0], b[2]) - wide / 2.0)
        .clamp(8.0, (construct.lens.w - wide - 8.0).max(8.0));
    [
        b[0].min(x),
        b[1],
        b[2].max(x + wide),
        b[3] + unit + chora_kit::glass::LABEL_CAPSULE,
    ]
}

/// The cube box once it stands back.
fn cube_box(construct: &mut Construct) -> [f64; 4] {
    let name = construct.panes[0].name.clone();
    boxes(construct, &name).1
}

fn clear(a: [f64; 4], b: [f64; 4]) -> bool {
    !crate::frame::overlaps(a, b)
}

/// Beat 4 stage 1 (cause 3): `pane.manager` places its pane with `place` while the cube stands back, and
/// the pane showed dead ahead, in front of the cube, where `covers_cube` hid it. It now shows, clear of
/// the cube with its label, and on the screen.
#[test]
fn a_manager_pane_opened_while_the_cube_stands_back_shows_clear_of_it() {
    let mut construct = with_panes("place-manager", &[]);
    stepped_back(&mut construct);
    let at = construct
        .place(None, [1280.0, 720.0], true)
        .expect("a place");
    let eye = [construct.pose.x, construct.pose.z];
    construct.panes.push(Pane {
        name: "tiling".into(),
        source: "VIRTUAL-9".into(),
        content: Content::Manager {
            manager: "tiling".into(),
        },
        at,
        yaw: space::facing(eye, at),
        size: [1280.0, 720.0],
        taken: false,
        attached: false,
        placed: false,
    });
    construct.frame().unwrap();
    assert!(
        !construct.backs.contains("tiling"),
        "the manager pane is not hidden"
    );
    let (cube, mine) = (cube_box(&mut construct), labelled(&mut construct, "tiling"));
    assert!(
        clear(cube, mine),
        "tiling {mine:?} with its label is clear of the cube {cube:?}"
    );
    assert!(
        mine[0] >= 0.0 && mine[2] <= construct.lens.w,
        "and on the screen: {mine:?}"
    );
}

/// Beat 3 stage 8 (I5): two panes that give way at the step back go beside the cube, and the label of one,
/// which is wider than its pane, does not lie over the other or its label.
#[test]
fn panes_beside_the_cube_keep_their_labels_clear_of_each_other() {
    let long = "Index of /home/user/chora/docs/ and the files there";
    let mut construct = with_panes(
        "place-labels",
        &[
            ("mc", [150.0, 700.0], [300.0, 200.0]),
            (long, [250.0, 700.0], [300.0, 200.0]),
        ],
    );
    for pane in &mut construct.panes {
        pane.content = Content::Plugin {
            plugin: "p".into(),
            scene: pane.name.clone(),
        };
    }
    stepped_back(&mut construct);
    let cube = cube_box(&mut construct);
    let (mc, index) = (
        labelled(&mut construct, "mc"),
        labelled(&mut construct, long),
    );
    assert!(
        clear(mc, index),
        "mc {mc:?} and its label clear of the index {index:?} and its label"
    );
    for b in [mc, index] {
        assert!(clear(cube, b), "{b:?} is clear of the cube {cube:?}");
    }
}

/// The left edge of the node of pane `i` in the commands of a read, if they place it.
fn left_of(construct: &Construct, i: usize, commands: &[Command]) -> Option<f64> {
    let node = construct.panes[i].node();
    commands.iter().find_map(|command| match command {
        Command::Update { id, props } if *id == node => {
            let world = *props.transform.as_ref()?.matrix();
            let m = space::screen_matrix(&construct.lens, &construct.pose, &world);
            Some(space::project(&m, 0.0, 0.0)[0])
        }
        _ => None,
    })
}

/// Reads the pane `i` every 0.1 s for 1.5 s as the frames of the construct place it: it has a place in
/// every read, is never hidden, and its left edge moves by at most 150 px per read (P3: no window lost,
/// no one-frame snap). Answers the reads.
fn read_glide(construct: &mut Construct, i: usize, from: f64) -> Vec<f64> {
    let start = chora_kit::clock::now();
    let mut last = from;
    let mut reads = Vec::new();
    for k in 1..=15_u64 {
        let now = start + std::time::Duration::from_millis(100 * k);
        let commands = match construct.lift_frame(now) {
            lifting if !lifting.is_empty() => lifting,
            _ => construct.placed_with(&construct.panes[i], false),
        };
        let at = left_of(construct, i, &commands)
            .unwrap_or_else(|| panic!("no place for the pane at {k}00 ms"));
        assert!(
            !construct.backs.contains(&construct.panes[i].name),
            "hidden at {k}00 ms"
        );
        assert!(
            (at - last).abs() <= 150.0,
            "the left edge jumps from {last} to {at} at {k}00 ms"
        );
        reads.push(at);
        last = at;
    }
    reads
}

/// The point on the line of sight of the camera at the depth of `at`.
fn ahead_at(construct: &Construct, at: [f64; 2]) -> [f64; 2] {
    let pose = construct.pose;
    let [fx, fz] = pose.forward();
    let depth = space::depth(&pose, at);
    [pose.x + fx * depth, pose.z + fz * depth]
}

/// Pair cell rv-1 (`lies over face 1`): `pane.move` while the cube stands back that would leave the pane
/// over the cube glides it to the nearest free slot over `LIFT_MS`, with a place in every frame.
#[test]
fn a_pane_moved_over_the_cube_glides_to_a_free_slot() {
    let mut construct = with_panes("place-move", &[("p", [200.0, 700.0], [400.0, 300.0])]);
    stepped_back(&mut construct);
    let cube = cube_box(&mut construct);
    assert!(
        clear(cube, boxes(&mut construct, "p").0),
        "p gave way at the step back"
    );
    let at = construct.panes[0].at;
    let to = ahead_at(&construct, at);
    let [fx, fz] = construct.pose.forward();
    let right = (to[0] - at[0]) * fz - (to[1] - at[1]) * fx;
    let before = construct.placed_with(&construct.panes[0], false);
    let from = left_of(&construct, 0, &before).expect("placed");
    construct
        .method("pane.move", json!({"name": "p", "right": right}))
        .unwrap();
    assert!(construct.lifts.contains_key("p"), "the pane glides");
    read_glide(&mut construct, 0, from);
    let mine = labelled(&mut construct, "p");
    assert!(
        clear(cube, mine),
        "p {mine:?} ends clear of the cube {cube:?}"
    );
}

/// Beat 3 stage 9 (the drop gap) and stage 4: a pane dropped over the cube that stands back is never
/// hidden; it glides to a free slot with a place in every read and no step over 150 px per 0.1 s.
#[test]
fn a_pane_dropped_over_the_cube_glides_to_a_free_slot_and_stays_shown() {
    let mut construct = with_panes("place-drop", &[("p", [200.0, 700.0], [400.0, 300.0])]);
    stepped_back(&mut construct);
    construct.panes[0].placed = false;
    let cube = cube_box(&mut construct);
    let at = construct.panes[0].at;
    let to = ahead_at(&construct, at);
    let eye = [construct.pose.x, construct.pose.z];
    construct.panes[0].at = to;
    construct.panes[0].yaw = space::facing(eye, to);
    construct.panes[0].placed = false;
    let before = construct.placed_with(&construct.panes[0], false);
    let from = left_of(&construct, 0, &before).expect("placed");
    let moving = crate::Moving::starting("p", [640.0, 360.0], at, 0.0);
    construct.drop_pane(&moving, [640.0, 360.0]).unwrap();
    assert!(
        !construct.backs.contains("p"),
        "the dropped pane is not hidden"
    );
    read_glide(&mut construct, 0, from);
    let mine = labelled(&mut construct, "p");
    assert!(
        clear(cube, mine),
        "p {mine:?} ends clear of the cube {cube:?}"
    );
}

/// Beat 4 stage 1 (sh-89): five panes stand around the cube, three of them where only 372 px lie left of
/// the cube: a pane shows narrower when the full width has no free slot, so that none lies over another or
/// over the cube, and none is cut by the screen.
#[test]
fn panes_show_narrower_when_the_full_width_has_no_free_slot() {
    let long = "Index of /home/user/chora/docs/ - Google Chrome";
    let names = ["mc", "foot", "sunset", long, "tiling"];
    let mut construct = with_panes(
        "place-crowded",
        &[
            ("mc", [-300.0, 1100.0], [1280.0, 720.0]),
            ("foot", [-500.0, 1100.0], [1280.0, 720.0]),
            ("sunset", [-700.0, 1100.0], [1280.0, 720.0]),
            (long, [500.0, 1100.0], [1280.0, 720.0]),
            ("tiling", [700.0, 1100.0], [1280.0, 720.0]),
        ],
    );
    for pane in &mut construct.panes {
        pane.content = Content::Plugin {
            plugin: "p".into(),
            scene: pane.name.clone(),
        };
    }
    stepped_back(&mut construct);
    laid(&mut construct);
    let cube = cube_box(&mut construct);
    let width = construct.lens.w;
    let boxes: Vec<_> = names
        .iter()
        .map(|name| (*name, labelled(&mut construct, name)))
        .collect();
    for (k, (a, ba)) in boxes.iter().enumerate() {
        assert!(
            ba[0] >= 0.0 && ba[2] <= width,
            "{a} {ba:?} stands on the screen"
        );
        assert!(clear(cube, *ba), "{a} {ba:?} is clear of the cube {cube:?}");
        for (b, bb) in &boxes[k + 1..] {
            assert!(
                clear(*ba, *bb),
                "{a} {ba:?} and {b} {bb:?} lie over each other"
            );
        }
    }
}

/// PM round 2 of beat4-replace (sh-89): a pane label is never wider than its pane. The 36-character title
/// of the Index in the 372 px strip beside the cube gets a label that ends with an ellipsis inside its pane.
#[test]
fn a_pane_label_is_never_wider_than_its_pane() {
    let long = "Index of /home/user/chora/docs/ - Google Chrome";
    let mut construct = with_panes(
        "place-label-clamp",
        &[(long, [500.0, 1100.0], [1280.0, 720.0])],
    );
    construct.panes[0].content = Content::Plugin {
        plugin: "p".into(),
        scene: long.into(),
    };
    stepped_back(&mut construct);
    let (pane, _) = boxes(&mut construct, long);
    let with_label = labelled(&mut construct, long);
    assert!(
        with_label[2] - with_label[0] <= pane[2] - pane[0] + 0.5,
        "the label with its pane {with_label:?} is wider than the pane {pane:?}"
    );
}

/// Gives every pane of `construct` the content of a plugin, as the panes of a construct file have.
fn plugin_panes(construct: &mut Construct) {
    for pane in &mut construct.panes {
        pane.content = Content::Plugin {
            plugin: "p".into(),
            scene: pane.name.clone(),
        };
    }
}

/// A pane of 1280 by 720 that opened at `at` while the cube stands back.
fn opened(construct: &mut Construct, name: &str, at: [f64; 2]) -> usize {
    let eye = [construct.pose.x, construct.pose.z];
    construct.panes.push(Pane {
        name: name.into(),
        source: format!("s-{name}"),
        content: Content::Plugin {
            plugin: "p".into(),
            scene: name.into(),
        },
        at,
        yaw: space::facing(eye, at),
        size: [1280.0, 720.0],
        taken: true,
        attached: false,
        placed: false,
    });
    construct.panes.len() - 1
}

/// The centre of the cube on the screen, across.
fn middle(construct: &mut Construct) -> f64 {
    let cube = cube_box(construct);
    f64::midpoint(cube[0], cube[2])
}

/// Whether each of `names` lies left of the cube, its centre and its width on the screen.
fn sided(construct: &mut Construct, names: &[&str]) -> Vec<(bool, f64, f64)> {
    let across = middle(construct);
    (names.iter())
        .map(|n| {
            let b = boxes(construct, n).0;
            let x = f64::midpoint(b[0], b[2]);
            (x < across, x, b[2] - b[0])
        })
        .collect()
}

/// Every pane of `names` with its label is on the screen, clear of the cube and of the others.
fn assert_all_clear(construct: &mut Construct, names: &[&str]) {
    let cube = cube_box(construct);
    let width = construct.lens.w;
    let laid: Vec<_> = (names.iter())
        .map(|name| (*name, labelled(construct, name)))
        .collect();
    for (k, (a, ba)) in laid.iter().enumerate() {
        assert!(ba[0] >= 0.0 && ba[2] <= width, "{a} {ba:?} is cut");
        assert!(clear(cube, *ba), "{a} {ba:?} is over the cube {cube:?}");
        for (b, bb) in &laid[k + 1..] {
            assert!(
                clear(*ba, *bb),
                "{a} {ba:?} and {b} {bb:?} lie over each other"
            );
        }
    }
}

/// Beat 3 stage 8 (rc 11, F7, sh-89; act 15): four panes beside the cube, two on a side, each side with no
/// free slot at full width. A fifth pane that opens joins a side, and that row is laid again: all five are on
/// the screen and clear of the cube and of each other, the panes of a side at one width, and the panes that
/// shared a side before keep their order across it.
#[test]
fn a_third_pane_on_a_full_side_lays_the_row_again() {
    let long = "Index of /home/user/chora/docs/ - Google Chrome";
    let mut construct = with_panes(
        "place-third",
        &[
            ("mc", [-300.0, 1100.0], [1280.0, 720.0]),
            ("foot", [-500.0, 1100.0], [1280.0, 720.0]),
            (long, [500.0, 1100.0], [1280.0, 720.0]),
            ("tiling", [700.0, 1100.0], [1280.0, 720.0]),
        ],
    );
    plugin_panes(&mut construct);
    stepped_back(&mut construct);
    laid(&mut construct);
    let four = ["mc", "foot", long, "tiling"];
    let before = sided(&mut construct, &four);
    let third = opened(&mut construct, "sunset", [-700.0, 1100.0]);
    construct.make_room(third, None).unwrap();
    let names = ["mc", "foot", long, "tiling", "sunset"];
    assert_all_clear(&mut construct, &names);
    let after = sided(&mut construct, &names);
    for left in [true, false] {
        let wides: Vec<f64> = (after.iter())
            .filter(|p| p.0 == left)
            .map(|p| p.2)
            .collect();
        assert!(
            wides.iter().all(|w| (w - wides[0]).abs() <= 1.5),
            "the panes of a side share one width: {wides:?}"
        );
    }
    let pairs = (0..four.len()).flat_map(|a| (a + 1..four.len()).map(move |b| (a, b)));
    for (a, b) in pairs.filter(|(a, b)| before[*a].0 == before[*b].0 && after[*a].0 == after[*b].0)
    {
        assert_eq!(
            before[a].1 < before[b].1,
            after[a].1 < after[b].1,
            "{} and {} keep their order: {before:?} then {after:?}",
            four[a],
            four[b]
        );
    }
}

/// 0:59 (P3): the row that is laid again for a window that comes out of the cube moves its panes there on
/// a glide. The morning page left of the cube went to its narrower place in one frame.
#[test]
fn the_panes_of_a_row_laid_again_glide_to_their_places() {
    let mut construct = with_panes(
        "place-glide",
        &[
            ("mc", [-300.0, 1100.0], [1280.0, 720.0]),
            ("foot", [500.0, 1100.0], [1280.0, 720.0]),
            ("index", [700.0, 1100.0], [1280.0, 720.0]),
        ],
    );
    plugin_panes(&mut construct);
    stepped_back(&mut construct);
    laid(&mut construct);
    let rest = chora_kit::clock::now() + std::time::Duration::from_secs(5);
    let _ = (construct.lift_frame(rest), construct.lift_end(rest));
    let shown: Vec<f64> = (0..3)
        .map(|i| {
            let place = construct.placed_with(&construct.panes[i], false);
            left_of(&construct, i, &place).expect("placed")
        })
        .collect();
    let wide = boxes(&mut construct, "mc").0;
    let new = opened(&mut construct, "sunset", [-100.0, 1100.0]);
    construct.make_room(new, None).unwrap();
    let laid = boxes(&mut construct, "mc").0;
    assert!(
        laid[2] - laid[0] < wide[2] - wide[0] - 50.0,
        "the row of mc is laid again: {wide:?} then {laid:?}"
    );
    let first = construct.lift_frame(chora_kit::clock::now());
    let at = left_of(&construct, 0, &first).expect("mc is on its way");
    assert!(
        (at - shown[0]).abs() < 20.0,
        "mc jumps from {} to {at}",
        shown[0]
    );
    read_glide(&mut construct, 0, shown[0]);
    assert!(
        left_of(&construct, new, &first).is_none(),
        "the pane that just opened is in its place at once"
    );
}

/// Owner 12-23 (56.9 s of rec60): mc shrank and went aside by itself as the person took a window of the
/// cube in the hand. A window in the hand needs no place yet: the panes stand still until the drop.
#[test]
fn a_window_in_the_hand_moves_no_pane() {
    let mut construct = with_panes(
        "place-hand",
        &[
            ("mc", [-300.0, 1100.0], [1280.0, 720.0]),
            ("foot", [500.0, 1100.0], [1280.0, 720.0]),
            ("index", [700.0, 1100.0], [1280.0, 720.0]),
        ],
    );
    plugin_panes(&mut construct);
    stepped_back(&mut construct);
    laid(&mut construct);
    let stands = |construct: &Construct| {
        let of_three = |p: &Pane| (p.at, p.yaw);
        construct.panes[..3]
            .iter()
            .map(of_three)
            .collect::<Vec<_>>()
    };
    let before = stands(&construct);
    let new = opened(&mut construct, "sunset", [-100.0, 1100.0]);
    let in_hand = crate::file::PaneFile {
        size: Some([1280.0, 720.0]),
        placed: true,
        ..Default::default()
    };
    construct.show_new_pane(Some(&in_hand)).unwrap();
    assert_eq!(stands(&construct), before, "a pane moved for the hand");
    construct.make_room(new, None).unwrap();
    assert_ne!(stands(&construct), before, "the drop finds room");
}

/// Beat 3 stage 8 (rc 11, F7, sh-89): two panes beside the cube on the left and a wide Index on the right.
/// A pane that opens over the cube joins the side with fewer panes, the right, though it opened nearer the
/// left.
#[test]
fn a_pane_goes_to_the_side_with_fewer_panes() {
    let long = "Index of /home/user/chora/docs/ - Google Chrome";
    let mut construct = with_panes(
        "place-fewer",
        &[
            ("mc", [-300.0, 1100.0], [300.0, 200.0]),
            ("foot", [-500.0, 1100.0], [300.0, 200.0]),
            (long, [500.0, 1100.0], [1280.0, 720.0]),
        ],
    );
    plugin_panes(&mut construct);
    stepped_back(&mut construct);
    laid(&mut construct);
    let three = ["mc", "foot", long];
    let sides: Vec<bool> = sided(&mut construct, &three).iter().map(|p| p.0).collect();
    assert_eq!(
        sides,
        [true, true, false],
        "two panes left, the Index right"
    );
    let new = opened(&mut construct, "sunset", [-100.0, 1100.0]);
    construct.make_room(new, None).unwrap();
    let names = ["mc", "foot", long, "sunset"];
    assert_all_clear(&mut construct, &names);
    let after = sided(&mut construct, &names);
    assert!(!after[3].0, "sunset lies right of the cube: {after:?}");
}

/// Beat 3 stage 8 (rc 11, F7, sh-89): a side that has room for another pane keeps the panes that stand clear
/// where they are: foot is not moved, not even by a pixel, by a pane that opens on its side.
#[test]
fn a_side_with_room_keeps_its_panes_still() {
    let mut construct = with_panes(
        "place-still",
        &[
            ("foot", [-500.0, 1100.0], [300.0, 200.0]),
            ("term", [500.0, 1100.0], [300.0, 200.0]),
        ],
    );
    plugin_panes(&mut construct);
    stepped_back(&mut construct);
    laid(&mut construct);
    let held: Vec<([f64; 2], f64)> = construct.panes.iter().map(|p| (p.at, p.yaw)).collect();
    let new = opened(&mut construct, "sunset", [-100.0, 1100.0]);
    construct.make_room(new, None).unwrap();
    let names = ["foot", "term", "sunset"];
    assert_all_clear(&mut construct, &names);
    let now: Vec<([f64; 2], f64)> = construct.panes[..2].iter().map(|p| (p.at, p.yaw)).collect();
    assert_eq!(held, now, "the panes that stood clear did not move");
}

/// Beat 4 stage 3 (rc 11, F7, sh-89 round 2; act 34, the pull cell, tests/gate-construct-pull.sh rv-1): two
/// panes lie beside the cube that stands back, both on the left; the person scales the nearer one by 3 with
/// `pane.resize` (the cell moves it `right -700` first). The pane grows over the other: it is placed again
/// as a pane that moves is, so that both stay clear of the cube and of each other, with their labels.
#[test]
fn a_pane_scaled_beside_the_cube_that_stands_back_lays_clear_of_the_others() {
    let mut construct = with_panes(
        "place-scaled",
        &[
            ("first", [-150.0, 700.0], [300.0, 200.0]),
            ("second", [-250.0, 700.0], [300.0, 200.0]),
        ],
    );
    plugin_panes(&mut construct);
    stepped_back(&mut construct);
    let names = ["first", "second"];
    assert_all_clear(&mut construct, &names);
    construct.resize_pane(0, 3.0).unwrap();
    assert_all_clear(&mut construct, &names);
}

/// The drawn neighbour labels of `construct` as the construct draws them while the cube stands back: for
/// each pane `k` that has one, the rect `[x, y, w, h]` of its glass on the screen.
fn drawn_labels(construct: &mut Construct) -> Vec<(usize, [f64; 4])> {
    let commands = construct.label_commands();
    let mut size = std::collections::BTreeMap::new();
    let mut place = std::collections::BTreeMap::new();
    for command in &commands {
        match command {
            Command::Create { id, props, .. } => {
                if let Some(k) = id
                    .strip_prefix("construct-label-n-")
                    .and_then(|r| r.strip_suffix("-glass"))
                    .and_then(|k| k.parse::<usize>().ok())
                {
                    size.insert(k, props.size.expect("a size"));
                }
            }
            Command::Update { id, props } => {
                if let Some(k) = id
                    .strip_prefix("construct-label-n-")
                    .and_then(|k| k.parse::<usize>().ok())
                    && let Some(transform) = &props.transform
                {
                    let m = *transform.matrix();
                    place.insert(k, [m[12], m[13]]);
                }
            }
            _ => {}
        }
    }
    size.into_iter()
        .map(|(k, [w, h])| {
            let [x, y] = place[&k];
            (k, [x, y, w, h])
        })
        .collect()
}

/// Beat 6 stage 2 (rc 11, F7; act 34, I2): the labels of a laid row take the width of their pane, so the
/// pills of two neighbours stand a whole number of units (8) apart, as their panes do, whatever their
/// titles are. A short title no longer makes a short pill that leaves a gap of 35.
#[test]
fn the_labels_of_a_laid_row_take_the_width_of_their_panes() {
    let mut construct = with_panes(
        "place-label-gap",
        &[
            ("mc", [-300.0, 1100.0], [1280.0, 720.0]),
            ("Foot", [-500.0, 1100.0], [1280.0, 720.0]),
            ("Doc", [500.0, 1100.0], [1280.0, 720.0]),
            ("tiling", [700.0, 1100.0], [1280.0, 720.0]),
        ],
    );
    plugin_panes(&mut construct);
    stepped_back(&mut construct);
    laid(&mut construct);
    let labels = drawn_labels(&mut construct);
    assert_eq!(labels.len(), 4, "every pane has a label: {labels:?}");
    let across = middle(&mut construct);
    let mut sorted: Vec<&[f64; 4]> = labels.iter().map(|(_, a)| a).collect();
    sorted.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
    let mut facing = 0;
    for pair in sorted.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        if (a[0] < across) != (b[0] < across) {
            continue;
        }
        let gap = b[0] - (a[0] + a[2]);
        if gap <= 0.5 {
            continue;
        }
        facing += 1;
        assert!(
            (gap / 8.0 - (gap / 8.0).round()).abs() * 8.0 <= 0.5,
            "the pills {a:?} and {b:?} are {gap} apart, no whole number of 8"
        );
    }
    assert!(facing >= 2, "a row of two on each side faces: {labels:?}");
    for (k, rect) in &labels {
        let name = construct.panes[*k].name.clone();
        let (pane, _) = boxes(&mut construct, &name);
        assert!(
            (rect[2] - (pane[2] - pane[0])).abs() <= 4.0,
            "the pill {rect:?} of pane {k} is as wide as its pane {pane:?}, to half a unit"
        );
    }
}

/// The pills of the neighbour panes keep the unit of the guide between
/// them, whether the cube stands back or not: a row cut at two pixels is
/// no row of the guide (hud-audit, the gaps).
#[test]
fn the_neighbour_pills_keep_the_unit_whether_the_cube_stands_back() {
    let mut construct = with_panes(
        "label-gap",
        &[
            ("a", [-500.0, 700.0], [400.0, 300.0]),
            ("b", [0.0, 700.0], [400.0, 300.0]),
            ("c", [500.0, 700.0], [400.0, 300.0]),
        ],
    );
    construct.pose = crate::Pose::default();
    let unit = construct.settings.value.style.unit;
    for stood in [false, true] {
        let commands = construct.neighbour_labels(Some(2), false, stood);
        let pills: Vec<(f64, f64)> = (0..2)
            .map(|k| {
                let x = commands
                    .iter()
                    .find_map(|c| match c {
                        Command::Update { id, props }
                            if id.as_str() == crate::hud::neighbour_id(k).as_str() =>
                        {
                            props.transform.map(|t| t.translation_2d().0)
                        }
                        _ => None,
                    })
                    .expect("the pill is placed");
                (x, construct.neighbours[&k].2)
            })
            .collect();
        let gap = pills[1].0 - (pills[0].0 + pills[0].1);
        let share = gap / unit;
        assert!(
            (share - share.round()).abs() * unit <= 0.5,
            "the pills stand {gap} apart, no whole number of {unit} with the cube {} back",
            if stood { "stands" } else { "does not stand" }
        );
    }
}

/// A window that waits for its first buffer is a window of the space: the
/// person or the voice gives it away like any other, and the give does not
/// refuse it for having no buffer yet.
#[test]
fn a_pending_window_can_be_given_while_it_waits() {
    let (mut construct, core, _lines) = on_core("give-pending", cube_core(json!([])));
    let model = core.model();
    {
        let mut scene = model.lock().unwrap();
        scene
            .scene
            .add_surface("s1", chora_scene::SurfaceInfo::default());
    }
    construct
        .event(chora_kit::testing::created("s1", None))
        .unwrap();
    let mut receiver = core.connect("xp");
    receiver
        .apply(vec![chora_scene::Command::Create {
            id: "xp".into(),
            kind: chora_scene::NodeKind::Group,
            parent: chora_scene::ROOT.into(),
            props: chora_scene::PropsUpdate {
                claim: Some(Some([0.0, 0.0, 800.0, 600.0])),
                ..chora_scene::PropsUpdate::default()
            },
        }])
        .unwrap();
    let answer = construct.give("s1", "xp");
    assert!(
        answer.is_ok(),
        "a pending window is a window of the space: {answer:?}"
    );
}

/// The film of 12-22 at 131 s: the labels of the panes stayed white in the
/// dark space, until something else drew them again. Each frame of the
/// cross-fade draws them in the glass of that frame, and a frame without a
/// change draws none of them.
#[test]
fn the_labels_of_the_panes_fade_with_the_theme() {
    let mut construct = with_panes(
        "label-theme",
        &[
            ("a", [-500.0, 700.0], [400.0, 300.0]),
            ("b", [0.0, 700.0], [400.0, 300.0]),
        ],
    );
    construct.pose = crate::Pose::default();
    construct.cube = None;
    let drawn = |construct: &mut Construct| {
        let commands = construct.label_commands();
        let names = [crate::hud::LABEL.into(), crate::hud::neighbour_id(0)];
        names.map(|name: String| {
            commands.iter().any(|c| {
                matches!(c, Command::Create { id, .. } if id.as_str().starts_with(name.as_str()))
            })
        })
    };
    assert_eq!(drawn(&mut construct), [true, true], "the first labels");
    assert_eq!(drawn(&mut construct), [false, false], "nothing changed");
    let from = construct.settings.value.theme();
    let other = match from {
        crate::config::Theme::Dark => crate::config::Theme::Light,
        crate::config::Theme::Light => crate::config::Theme::Dark,
    };
    construct.theme_fade = Some(crate::ThemeFade::new(other));
    assert_eq!(drawn(&mut construct), [true, true], "the glass of before");
    std::thread::sleep(std::time::Duration::from_millis(60));
    assert_eq!(drawn(&mut construct), [true, true], "on the way");
    construct.theme_fade = None;
    assert_eq!(
        drawn(&mut construct),
        [true, true],
        "the glass of the theme"
    );
    assert_eq!(drawn(&mut construct), [false, false], "nothing changed");
}

/// The row of the pills lies in the lens: a pill of a pane that passes the
/// edge of the screen ends there, under the part of its pane that shows,
/// and the gap stays on the unit of the guide (the cylinder of beat 7).
#[test]
fn the_row_of_the_pills_lies_in_the_lens() {
    let mut construct = with_panes(
        "label-row",
        &[
            ("a", [-100.0, 700.0], [400.0, 300.0]),
            ("b", [300.0, 700.0], [400.0, 300.0]),
            ("c", [700.0, 700.0], [400.0, 300.0]),
        ],
    );
    construct.pose = crate::Pose::default();
    let unit = construct.settings.value.style.unit;
    let commands = construct.neighbour_labels(Some(2), false, false);
    let pills: Vec<(f64, f64)> = (0..2)
        .map(|k| {
            let x = commands
                .iter()
                .find_map(|c| match c {
                    Command::Update { id, props }
                        if id.as_str() == crate::hud::neighbour_id(k).as_str() =>
                    {
                        props.transform.map(|t| t.translation_2d().0)
                    }
                    _ => None,
                })
                .expect("the pill is placed");
            (x, construct.neighbours[&k].2)
        })
        .collect();
    assert!(pills[0].0 >= 8.0, "the row stands left of the lens");
    let gap = pills[1].0 - (pills[0].0 + pills[0].1);
    let share = gap / unit;
    assert!(
        (share - share.round()).abs() * unit <= 0.5,
        "the pills stand {gap} apart, no whole number of {unit}"
    );
    let lens_w = construct.lens.w;
    let end = pills[1].0 + pills[1].1;
    assert!(end <= lens_w - 8.0, "the row ends at {end} of {lens_w}");
}

/// co-80c, the merge gate of 12-24: a program that the person started stood back while xp still came up
/// opened in a pane of its own and the camera flew into it. It waits for the desktop ahead as every other
/// put does; only a face that failed takes no program.
#[test]
fn a_program_started_stood_back_waits_for_a_face_that_starts() {
    use crate::cube::Health;
    let mut construct = with_panes("place-starting", &[]);
    stepped_back(&mut construct);
    for (health, ahead) in [
        (Health::Up, true),
        (Health::Starting, true),
        (Health::Failed("gone".into()), false),
    ] {
        let host = construct.cube.as_mut().unwrap();
        host.health = vec![health.clone(); 4];
        assert_eq!(construct.stood_back_at_a_cube(), ahead, "{health:?}");
    }
}

/// The film of 12-23, 22.2 s and 129.7 s: the capsule stood in one frame over the bar of the pane that
/// still filled the screen. It fades in from nothing when the person steps back, goes on where it was when
/// it is made anew on the way, and fades out before it goes.
#[test]
fn the_capsule_of_the_doors_fades_with_the_step() {
    let (mut construct, core, _lines) = on_core("doors-fade", cube_core(json!([])));
    construct.active = true;
    core.model().lock().unwrap().scene.add_overlay("test");
    construct.output = Some(chora_kit::testing::output("test"));
    construct.metrics.keep_estimates();
    let group = Command::Create {
        id: crate::NAME.into(),
        kind: chora_scene::NodeKind::Group,
        parent: super::ROOT.into(),
        props: chora_scene::PropsUpdate::default(),
    };
    construct.rt.conn.apply(vec![group]).unwrap();
    let doors = || {
        let model = core.model();
        let scene = &model.lock().unwrap().scene;
        scene.node(crate::doors::DOORS).map(|n| n.props.opacity)
    };
    let sent = |construct: &mut Construct| {
        construct.doors.stale = true;
        construct.draw_doors().unwrap();
        doors()
    };
    chora_kit::clock::set(Some(0.0));
    construct.flown = None;
    let start = sent(&mut construct).expect("it is made");
    assert!(start < 0.01, "it pops in at {start:?}");
    chora_kit::clock::set(Some(240.0));
    let half = sent(&mut construct).unwrap();
    assert!((half - 0.5).abs() < 0.01, "made anew on the way at {half}");
    chora_kit::clock::set(Some(1000.0));
    assert!(construct.doors.shown.is_some());
    construct.help = true;
    construct.draw_doors().unwrap();
    assert!(doors().is_some(), "it goes in one frame");
    chora_kit::clock::set(Some(1200.0));
    construct.draw_doors().unwrap();
    assert!(doors().is_none(), "it stays after its fade");
    chora_kit::clock::set(None);
}

/// A pane `p` that covers the place of the cube of `construct`, which opens, and glides away from it.
fn giving_way(tag: &str) -> Construct {
    let mut construct = with_panes(tag, &[("p", [0.0, 700.0], [400.0, 300.0])]);
    construct.output = Some(chora_kit::testing::output("test"));
    chora_kit::clock::set(Some(0.0));
    stepped_back(&mut construct);
    let to = (construct.panes[0].at, construct.panes[0].yaw);
    construct.panes[0].at = ahead_at(&construct, to.0);
    let from = construct.placed_with(&construct.panes[0], false);
    construct.glide_pane(0, to, from).expect("a glide");
    construct
}

/// The film of 12-24, 26.8 s: as a pane gave way to a new cube, its glow and its shadow stood at the end of
/// its way at once, a pale frame that the pane then flew into. They go with the pane.
#[test]
fn the_glow_and_the_shadow_of_a_pane_go_with_it() {
    let mut construct = giving_way("way-glow");
    let node = construct.panes[0].node();
    for ms in [0.0, 200.0, 400.0, 800.0] {
        chora_kit::clock::set(Some(ms));
        let pane = &construct.panes[0];
        let commands = construct.lift_frame(chora_kit::clock::now());
        let drawn = (commands.iter())
            .find_map(|c| match c {
                Command::Update { id, props } if *id == node => props.transform,
                _ => None,
            })
            .map(|t| *t.matrix())
            .expect("the pane is on its way");
        let glow = construct.focus_glow(pane);
        let (size, glow) = (glow.size.unwrap(), *glow.transform.unwrap().matrix());
        let middle = |m: &[f64; 16], [w, h]: [f64; 2]| {
            [0, 2].map(|k| m[k] * w / 2.0 + m[4 + k] * h / 2.0 + m[12 + k])
        };
        let (pane_at, glow_at) = (middle(&drawn, pane.size), middle(&glow, size));
        let (shadow, _) = construct.shadow_at(pane);
        for k in 0..2 {
            assert!(
                (pane_at[k] - glow_at[k]).abs() < 1e-6,
                "the glow at {ms} ms: {glow_at:?}, the pane {pane_at:?}"
            );
            assert!(
                (pane_at[k] - shadow[k]).abs() < 1e-6,
                "the shadow at {ms} ms: {shadow:?}, the pane {pane_at:?}"
            );
        }
    }
    construct.moving_frame().unwrap();
    chora_kit::clock::set(None);
}

/// The film of 12-24, 26.8 to 27.2 s: a new cube faded in where a pane still stood, and the two went through
/// each other. The cube comes in once the way is free, and is whole soon after.
#[test]
fn a_new_cube_fades_in_once_the_way_is_free() {
    let mut construct = giving_way("way-free");
    construct.cube.as_mut().unwrap().opened = Some(chora_kit::clock::now());
    let mut free = None;
    for step in 0..100_u32 {
        let ms = f64::from(step) * 16.0;
        chora_kit::clock::set(Some(ms));
        construct.moving_frame().unwrap();
        let left = construct
            .lift_frame(chora_kit::clock::now())
            .iter()
            .find_map(|c| left_of(&construct, 0, std::slice::from_ref(c)));
        let cube = cube_box(&mut construct);
        let right = left.map(|x| x + 100.0);
        let shown = construct.cube.as_ref().unwrap().faded_in();
        if construct.in_the_way() {
            assert!(shown < 1e-9, "at {ms} ms: {right:?} in {cube:?}, {shown}");
        } else {
            free.get_or_insert(ms);
        }
    }
    let free = free.expect("the way gets free");
    assert!(free > 0.0, "the pane stood in the way");
    let shown = construct.cube.as_ref().unwrap().faded_in();
    assert!((shown - 1.0).abs() < 1e-9, "the cube is whole");
    chora_kit::clock::set(None);
}

/// The film of 12-24, 66.4 s: the words of the hint bar went in one frame while their keys still faded,
/// as the redraw of the mode hid the chips that the bar holds.
#[test]
fn the_words_of_the_hint_bar_fade_with_their_keys() {
    let (mut construct, core, _lines) = super::with_hint_bar("hints-words");
    let turn = crate::modes::chip_node(chora_kit::words::Word::TurnLeft);
    chora_kit::clock::set(Some(0.0));
    construct.draw_hints().unwrap();
    let host = construct.cube.as_mut().unwrap();
    assert!(host.act(chora_kit::modes::Act::StepIn, std::time::Instant::now()));
    construct.draw_modes().unwrap();
    let model = core.model();
    let scene = &model.lock().unwrap().scene;
    let word = scene.node(&format!("{turn}-text")).map(|n| n.props.visible);
    assert_eq!(word, Some(true), "a word goes before its keys");
    chora_kit::clock::set(None);
}

/// The film of 12-24, 66.8 s: the hint bar and the label of the face lay on the taskbar of xp until the
/// flight into the face was over, and went in one frame. They fade out as the step in begins, take no
/// click from then on, and stand whole at the next step back.
#[test]
fn the_hint_bar_fades_as_a_step_in_begins() {
    use chora_kit::modes::Act;
    let (mut construct, core, _lines) = super::with_hint_bar("hints-fade");
    let turn = crate::modes::chip_node(chora_kit::words::Word::TurnLeft);
    let see = |id: &str| {
        let model = core.model();
        let scene = &model.lock().unwrap().scene;
        scene.node(id).map(|n| (n.props.opacity, n.props.visible))
    };
    let act = |construct: &mut Construct, act: Act| {
        let host = construct.cube.as_mut().unwrap();
        assert!(host.act(act, std::time::Instant::now()));
    };
    chora_kit::clock::set(Some(0.0));
    construct.draw_hints().unwrap();
    assert_eq!(see(crate::hints::HINTS), Some((1.0, true)), "stood back");
    act(&mut construct, Act::StepIn);
    construct.draw_hints().unwrap();
    assert_eq!(see(crate::hints::HINTS), Some((1.0, true)), "it is not cut");
    core.model().lock().unwrap().scene.advance(1000.0);
    let hidden = Some((0.0, false));
    assert_eq!(see(crate::hints::HINTS), hidden, "it fades");
    assert_eq!(see(crate::modes::MODES), hidden, "and its chips");
    assert_eq!(see(crate::hints::HITS), None, "no click");
    chora_kit::clock::set(Some(200.0));
    construct.draw_hints().unwrap();
    assert_eq!(see(crate::hints::HINTS), None, "it stays after its fade");
    assert_eq!(see(crate::modes::MODES), Some((1.0, true)));
    assert_eq!(see(&turn).map(|(_, visible)| visible), Some(false));
    act(&mut construct, Act::StepBack);
    construct.cube.as_mut().unwrap().step = None;
    construct.draw_hints().unwrap();
    assert_eq!(see(crate::hints::HINTS), Some((1.0, true)), "back again");
    chora_kit::clock::set(None);
}
