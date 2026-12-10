//! One placement rule while the cube stands back (design/beat3-cause.md, causes 2 and 3): a pane that the
//! construct shows then gets the nearest free slot, a box that holds the pane and its label, clear of the
//! cube and of every other pane with its label; a pane that has to move there glides over `LIFT_MS`, and no
//! pane is ever hidden to make room.

use chora_kit::runtime::Plugin;
use serde_json::json;

use super::{boxes, stepped_back, with_panes};
use crate::{Command, Construct, Content, Pane, space};

/// The box of the pane `name` on the screen together with its label: the pill that hangs a unit below
/// the middle of its bottom edge, inside the output (`voice.rs`, `place_neighbour`).
fn labelled(construct: &mut Construct, name: &str) -> [f64; 4] {
    let (b, _) = boxes(construct, name);
    let wide = construct.styled().neighbour_label(0, name).1;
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
    assert!(construct.lift.is_some(), "the pane glides");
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

/// Beat 4 stage 1 (RC 11, F7, sh-89): the panes were placed at the pose of the cube standing back; when the
/// pose then changes (the fly-out), a pane stands cut by the edge of the screen and another lies over it.
/// The glide that ends re-places them with the one rule: each pane with its label is on the screen, clear
/// of the cube and of the other panes with their labels.
#[test]
fn a_pose_change_at_the_fly_out_places_the_panes_again() {
    let long = "Index of /home/user/chora/docs/ and the files there";
    let mut construct = with_panes(
        "place-fly-out",
        &[
            ("mc", [-150.0, 700.0], [300.0, 200.0]),
            (long, [150.0, 700.0], [300.0, 200.0]),
            ("foot", [450.0, 700.0], [300.0, 200.0]),
        ],
    );
    for pane in &mut construct.panes {
        pane.content = Content::Plugin {
            plugin: "p".into(),
            scene: pane.name.clone(),
        };
    }
    stepped_back(&mut construct);
    let from = construct.pose;
    let mut to = from;
    to.x += 330.0;
    construct.glide = Some(crate::Glide {
        from,
        to,
        start: std::time::Instant::now(),
        ms: 1e-6,
        into: None,
        smooth: false,
    });
    construct.step_glide().unwrap();
    construct.step_asides();
    let names: Vec<String> = construct.panes.iter().map(|p| p.name.clone()).collect();
    let cube = cube_box(&mut construct);
    let width = construct.lens.w;
    let mut boxes = Vec::new();
    for name in &names {
        let mine = labelled(&mut construct, name);
        assert!(
            mine[0] >= 0.0 && mine[2] <= width,
            "{name} {mine:?} stands on the screen"
        );
        assert!(
            clear(cube, mine),
            "{name} {mine:?} is clear of the cube {cube:?}"
        );
        boxes.push((name, mine));
    }
    for (k, (a, ba)) in boxes.iter().enumerate() {
        for (b, bb) in &boxes[k + 1..] {
            assert!(
                clear(*ba, *bb),
                "{a} {ba:?} and {b} {bb:?} lie over each other"
            );
        }
    }
}

/// Beat 4 stage 1 (RC 11, F7, sh-89): a pane that stands cut by the edge of the screen at the pose of
/// the camera now, and another over it, were placed while the camera stood elsewhere; the step back of the
/// cube places them again with the one rule, though neither lies over the cube.
#[test]
fn the_step_back_places_panes_that_stand_cut_or_over_each_other_again() {
    let mut construct = with_panes(
        "place-step-back",
        &[
            ("foot", [-1100.0, 1100.0], [300.0, 200.0]),
            ("term", [-900.0, 1100.0], [300.0, 200.0]),
        ],
    );
    for pane in &mut construct.panes {
        pane.content = Content::Plugin {
            plugin: "p".into(),
            scene: pane.name.clone(),
        };
    }
    construct
        .mode_act(chora_kit::modes::Act::StepBack, crate::modes::By::Person)
        .unwrap();
    construct.cube.as_mut().unwrap().stand = 1.0;
    construct.step_asides();
    let cube = cube_box(&mut construct);
    let width = construct.lens.w;
    let (foot, term) = (
        labelled(&mut construct, "foot"),
        labelled(&mut construct, "term"),
    );
    for (name, b) in [("foot", foot), ("term", term)] {
        assert!(
            b[0] >= 0.0 && b[2] <= width,
            "{name} {b:?} stands on the screen"
        );
        assert!(clear(cube, b), "{name} {b:?} is clear of the cube {cube:?}");
    }
    assert!(
        clear(foot, term),
        "foot {foot:?} and term {term:?} lie over each other"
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
    construct.make_rooms(true).unwrap();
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
