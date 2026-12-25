//! Tiles that keep their box until their client has drawn the new size
//! (dm-23, dj1-4, dj1-5, dj1-7).

use super::tests::on_fake_core;
use chora_scene::{Command, Transform};
use serde_json::Value;

fn since(methods: &chora_kit::testing::Log, from: usize) -> Vec<Command> {
    let calls = methods.lock().unwrap().clone();
    calls
        .iter()
        .filter_map(|m| m.strip_prefix("scene.apply "))
        .flat_map(|params| {
            let params: Value = serde_json::from_str(params).unwrap();
            params["commands"].as_array().cloned().unwrap_or_default()
        })
        .skip(from)
        .map(|c| serde_json::from_value(c).unwrap())
        .collect()
}

fn touches(commands: &[Command], node: &str) -> bool {
    commands.iter().any(|c| {
        matches!(c, Command::Update { id, props } | Command::Animate { id, props, .. }
            if id == node && (props.size.is_some() || props.transform.is_some()))
    })
}

/// dm-23: the clients redraw in real time and the scene does not wait
/// for them. A tile that gets a new size is configured, and its box,
/// its place and its borders stay where they are until the client has
/// committed the new size: it then reflows with the new buffer in it.
/// A window that tiles in is shown the same way.
#[test]
fn a_window_that_resizes_keeps_its_box_until_it_commits_the_new_size() {
    let (mut tiling, methods) = on_fake_core("hold");
    tiling.still = false;
    tiling
        .wm
        .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
    tiling.wm.add_window("s1");
    tiling.wm.set_size("s1", [400, 300]);
    tiling.relayout().unwrap();
    let first = since(&methods, 0)
        .into_iter()
        .find_map(|c| match c {
            Command::Configure { size, .. } => size,
            _ => None,
        })
        .unwrap();
    tiling.wm.set_size("s1", first);
    tiling.relayout().unwrap();
    tiling.wm.add_window("s2");
    tiling.wm.set_size("s2", [200, 200]);
    let before = since(&methods, 0).len();
    tiling.relayout().unwrap();
    let asked = since(&methods, before);
    let configured = |node: &str| {
        asked.iter().find_map(|c| match c {
            Command::Configure { surface, size, .. } if surface == node => *size,
            _ => None,
        })
    };
    let (one, two) = (configured("s1").unwrap(), configured("s2").unwrap());
    assert!(one[0] < 400, "s1 is asked to a smaller size: {asked:?}");
    for node in ["tc-s1", "tw-s1", "tc-s2", "tw-s2", "s1", "tz-s1"] {
        assert!(
            !touches(&asked, node),
            "{node} waits for its commit: {asked:?}"
        );
    }
    assert!(
        !asked.iter().any(|c| matches!(c, Command::Update { id, props } if id == "tw-s2" && props.visible == Some(true))),
        "the new window stays hidden until it commits: {asked:?}"
    );
    tiling.wm.set_size("s1", one);
    tiling.wm.set_size("s2", two);
    let before = since(&methods, 0).len();
    tiling.relayout().unwrap();
    let shown = since(&methods, before);
    for node in ["tc-s1", "tw-s2"] {
        assert!(
            touches(&shown, node),
            "{node} moves after the commit: {shown:?}"
        );
    }
    assert!(
        shown.iter().any(|c| matches!(c, Command::Update { id, props }
            if id == "tz-s1" && props.transform.as_ref().is_some_and(|t| *t != Transform::IDENTITY))),
        "the new buffer is scaled into the old box: {shown:?}"
    );
}

/// dj1-4, dj1-7: the scale that fits a new buffer to the box animates a node of its own: an update of the surface (its meta,
/// its style) ends an animation of it where it stands, and the tile stayed squeezed to the old height with a bare lower half.
#[test]
fn the_fit_of_a_window_that_grows_runs_on_a_node_no_update_cuts() {
    let (mut tiling, methods) = on_fake_core("fit-leave");
    tiling.still = false;
    tiling
        .wm
        .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
    let commit = |tiling: &mut super::Tiling, from: usize| {
        for c in since(&methods, from) {
            if let Command::Configure {
                surface,
                size: Some(size),
                ..
            } = c
            {
                tiling.wm.set_size(&surface, size);
            }
        }
    };
    for id in ["s1", "s2", "s3"] {
        tiling.wm.add_window(id);
        tiling.wm.set_size(id, [400, 300]);
        for _ in 0..3 {
            let before = since(&methods, 0).len();
            tiling.relayout().unwrap();
            commit(&mut tiling, before);
        }
    }
    let before = since(&methods, 0).len();
    tiling.forget_window("s3", &chora_kit::wm::Why::Detached);
    tiling.relayout().unwrap();
    commit(&mut tiling, before);
    let before = since(&methods, 0).len();
    tiling.relayout().unwrap();
    let asked = since(&methods, before);
    let fits: Vec<usize> = asked
        .iter()
        .enumerate()
        .filter(|(_, c)| {
            matches!(c, Command::Animate { id, props, .. }
            if id.starts_with("tz-") && props.transform.is_some())
        })
        .map(|(i, _)| i)
        .collect();
    assert!(!fits.is_empty(), "the fit animates a node tz-: {asked:?}");
    for at in fits {
        let Command::Animate { id, .. } = &asked[at] else {
            continue;
        };
        assert!(
            !asked[at + 1..]
                .iter()
                .any(|c| matches!(c, Command::Update { id: other, .. } if other == id)),
            "{id} is updated after its fit starts: {asked:?}"
        );
    }
}

/// dj1-5: a window that tiles in waits for the tiles that are asked to make room, as long as they are held: it did cover the
/// lower half of its neighbour in the frame it committed, and the neighbour came out from behind it 7 frames later.
#[test]
fn a_new_window_waits_for_the_tiles_that_make_room() {
    let (mut tiling, methods) = on_fake_core("new-waits");
    tiling.still = false;
    tiling
        .wm
        .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
    tiling.wm.add_window("s1");
    tiling.wm.set_size("s1", [400, 300]);
    for _ in 0..2 {
        let before = since(&methods, 0).len();
        tiling.relayout().unwrap();
        for c in since(&methods, before) {
            if let Command::Configure {
                surface,
                size: Some(size),
                ..
            } = c
            {
                tiling.wm.set_size(&surface, size);
            }
        }
    }
    tiling.wm.add_window("s2");
    tiling.wm.set_size("s2", [200, 200]);
    let before = since(&methods, 0).len();
    tiling.relayout().unwrap();
    let asked = since(&methods, before);
    let size_of = |node: &str| {
        asked.iter().find_map(|c| match c {
            Command::Configure { surface, size, .. } if surface == node => *size,
            _ => None,
        })
    };
    tiling.wm.set_size("s2", size_of("s2").unwrap());
    let before = since(&methods, 0).len();
    tiling.relayout().unwrap();
    let shown = since(&methods, before);
    assert!(
        !shown.iter().any(|c| matches!(c, Command::Update { id, props } if id == "tw-s2" && props.visible == Some(true))),
        "s2 committed, s1 has not: s2 stays hidden: {shown:?}"
    );
    tiling.wm.set_size("s1", size_of("s1").unwrap());
    let before = since(&methods, 0).len();
    tiling.relayout().unwrap();
    let shown = since(&methods, before);
    assert!(
        shown.iter().any(|c| matches!(c, Command::Update { id, props } if id == "tw-s2" && props.visible == Some(true))),
        "both committed: s2 shows with s1 moving: {shown:?}"
    );
}

/// dj1-4: the tile of a window that goes (to construct, or closed) does not vanish in one frame: its frame fades out while the
/// others make room, and it goes when the fade is over.
#[test]
fn the_frame_of_a_window_that_goes_fades_before_it_is_removed() {
    let (mut tiling, methods) = on_fake_core("leave-fade");
    tiling.still = false;
    tiling
        .wm
        .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
    for id in ["s1", "s2"] {
        tiling.wm.add_window(id);
        tiling.wm.set_size(id, [200, 200]);
        tiling.groups.insert(id.into());
        tiling.relayout().unwrap();
    }
    let before = since(&methods, 0).len();
    tiling.forget_window("s2", &chora_kit::wm::Why::Detached);
    tiling.relayout().unwrap();
    let asked = since(&methods, before);
    assert!(
        asked
            .iter()
            .any(|c| matches!(c, Command::Animate { id, props, .. }
            if id == "tw-s2" && props.opacity == Some(0.0))),
        "the group of s2 fades out: {asked:?}"
    );
    assert!(
        !asked
            .iter()
            .any(|c| matches!(c, Command::Remove { id, .. } if id == "tw-s2")),
        "and stays until the fade is over: {asked:?}"
    );
    let before = since(&methods, 0).len();
    tiling
        .release(chora_kit::clock::now() + std::time::Duration::from_secs(1))
        .unwrap();
    assert!(
        since(&methods, before)
            .iter()
            .any(|c| matches!(c, Command::Remove { id, .. } if id == "tw-s2")),
        "removed after the fade"
    );
}

/// A reload that changes the gaps shows the new frames in a fade (dm-24),
/// not in the frame of the reload.
#[test]
fn a_reload_that_changes_the_gaps_fades_the_clips_to_the_new_size() {
    let (mut tiling, methods) = on_fake_core("reload-fade");
    tiling.still = false;
    tiling
        .wm
        .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
    tiling.wm.add_window("s1");
    tiling.wm.set_size("s1", [400, 300]);
    tiling.relayout().unwrap();
    let first = since(&methods, 0)
        .into_iter()
        .find_map(|c| match c {
            Command::Configure { size, .. } => size,
            _ => None,
        })
        .unwrap();
    tiling.wm.set_size("s1", first);
    tiling.relayout().unwrap();
    tiling.settings.value.look.gap_outer = Some(40);
    let before = since(&methods, 0).len();
    tiling.reconfigure().unwrap();
    let new = since(&methods, before)
        .into_iter()
        .find_map(|c| match c {
            Command::Configure { size, .. } => size,
            _ => None,
        })
        .unwrap();
    tiling.wm.set_size("s1", new);
    tiling.relayout().unwrap();
    let asked = since(&methods, before);
    assert!(
        asked
            .iter()
            .any(|c| matches!(c, Command::Animate { id, props, .. }
            if id == "tc-s1" && props.size.is_some())),
        "the clip of s1 changes its size in a fade: {asked:?}"
    );
    assert!(
        !asked
            .iter()
            .any(|c| matches!(c, Command::Update { id, props }
            if id == "tc-s1" && props.size.is_some())),
        "the clip of s1 does not jump to the new size: {asked:?}"
    );
}

/// Without its shaders a window keeps a plain border that marks the
/// focus; a change of the settings brings the shaders back.
#[test]
fn a_reload_gives_the_borders_their_shaders_back() {
    let (mut tiling, methods) = on_fake_core("reload-shaders");
    tiling.border = Some("border.frag".into());
    tiling.groups.insert("s1".into());
    let shaders = |tiling: &mut super::Tiling| {
        let before = since(&methods, 0).len();
        tiling.reconfigure().unwrap();
        let asked = since(&methods, before).into_iter();
        asked
            .filter(|c| matches!(c, Command::Update { props, .. } if props.shader.is_some()))
            .count()
    };
    assert_eq!(shaders(&mut tiling), 0, "nothing was dropped");
    tiling.effects_dropped().unwrap();
    assert_eq!(shaders(&mut tiling), 2, "the ring and the focus");
    assert_eq!(shaders(&mut tiling), 0, "once");
}

/// A reload with new colours and the same gaps fades the borders to
/// them (dm-24).
#[test]
fn a_reload_that_changes_only_the_colours_fades_the_borders() {
    let (mut tiling, methods) = on_fake_core("reload-colours");
    tiling.border = Some("border.frag".into());
    tiling.still = false;
    tiling
        .wm
        .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
    tiling.wm.add_window("s1");
    tiling.wm.set_size("s1", [400, 300]);
    tiling.relayout().unwrap();
    let first = since(&methods, 0)
        .into_iter()
        .find_map(|c| match c {
            Command::Configure { size, .. } => size,
            _ => None,
        })
        .unwrap();
    tiling.wm.set_size("s1", first);
    tiling.relayout().unwrap();
    tiling.settings.value.look.palette.line = Some("#ff0000".into());
    let before = since(&methods, 0).len();
    tiling.reconfigure().unwrap();
    let asked = since(&methods, before);
    assert!(
        asked
            .iter()
            .any(|c| matches!(c, Command::Animate { id, .. } if id.starts_with("tb-s1"))),
        "the ring of s1 fades to the new line colour: {asked:?}"
    );
    let last = asked.iter().rposition(|c| match c {
        Command::Animate { id, .. } | Command::Update { id, .. } => id == "tg-s1",
        _ => false,
    });
    assert!(
        matches!(last.map(|i| &asked[i]), Some(Command::Animate { .. })),
        "no update ends the fade of the focus ring of s1: {asked:?}"
    );
}

/// A client that never commits (it ignores the size, or is gone) does
/// not hold the reflow for ever.
#[test]
fn a_window_that_never_commits_is_let_go_after_a_moment() {
    let (mut tiling, methods) = on_fake_core("hold-late");
    tiling.still = false;
    tiling
        .wm
        .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
    tiling.wm.add_window("s1");
    tiling.wm.set_size("s1", [400, 300]);
    tiling.relayout().unwrap();
    let first = since(&methods, 0)
        .into_iter()
        .find_map(|c| match c {
            Command::Configure { size, .. } => size,
            _ => None,
        })
        .unwrap();
    tiling.wm.set_size("s1", first);
    tiling.relayout().unwrap();
    tiling.wm.add_window("s2");
    tiling.wm.set_size("s2", [200, 200]);
    let before = since(&methods, 0).len();
    tiling.relayout().unwrap();
    assert!(!touches(&since(&methods, before), "tc-s1"));
    let late = std::time::Instant::now() + std::time::Duration::from_secs(2);
    tiling.release(late).unwrap();
    assert!(touches(&since(&methods, before), "tc-s1"), "let go");
}

/// dm-27: a recording shows a frame each 150 ms or more of the wall
/// clock while a client commits in real time, so the wait of 300 ms is
/// on the clock of the recording: the wall clock lets go of a window
/// that has not committed after two frames and the frame shows a bare
/// tile.
#[test]
fn a_held_window_waits_on_the_clock_of_a_recording() {
    let (mut tiling, methods) = on_fake_core("hold-clock");
    tiling.still = false;
    tiling
        .wm
        .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
    tiling.wm.add_window("s1");
    tiling.wm.set_size("s1", [400, 300]);
    tiling.relayout().unwrap();
    let first = since(&methods, 0)
        .into_iter()
        .find_map(|c| match c {
            Command::Configure { size, .. } => size,
            _ => None,
        })
        .unwrap();
    tiling.wm.set_size("s1", first);
    tiling.relayout().unwrap();
    tiling.wm.add_window("s2");
    tiling.wm.set_size("s2", [200, 200]);
    tiling
        .run("clock.step", serde_json::json!({"ms": 0.0}))
        .unwrap();
    let before = since(&methods, 0).len();
    tiling.relayout().unwrap();
    assert!(!touches(&since(&methods, before), "tc-s1"));
    std::thread::sleep(std::time::Duration::from_millis(450));
    tiling.release(chora_kit::clock::now()).unwrap();
    assert!(
        !touches(&since(&methods, before), "tc-s1"),
        "the clock of the recording stands, so the window is held"
    );
    tiling
        .run("clock.step", serde_json::json!({"ms": 400.0}))
        .unwrap();
    assert!(touches(&since(&methods, before), "tc-s1"), "let go");
    chora_kit::clock::set(None);
}
