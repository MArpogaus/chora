//! The old picture of a tile that is resized (dj2-4, dj1-5, dj1-7).

use std::time::{Duration, Instant};

use super::tests::on_fake_core;
use crate::layout::Layout;
use chora_scene::{Command, NodeKind, Uniform};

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

fn snapshot_node(commands: &[Command], window: &str) -> Option<String> {
    commands.iter().find_map(|c| match c {
        Command::Create {
            id,
            kind: NodeKind::Shader,
            parent,
            props,
        } if parent == &format!("tc-{window}")
            && props.snapshot == Some(true)
            && matches!(props.uniforms.as_ref().and_then(|u| u.get("win")),
                Some(Uniform::Texture(texture)) if texture.node == window) =>
        {
            Some(id.clone())
        }
        _ => None,
    })
}

fn configures(commands: &[Command], window: &str) -> bool {
    commands
        .iter()
        .any(|c| matches!(c, Command::Configure { surface, .. } if surface == window))
}

fn committed(tiling: &mut crate::Tiling, commands: &[Command]) {
    for c in commands {
        if let Command::Configure {
            surface,
            size: Some(size),
            ..
        } = c
        {
            tiling.wm.set_size(surface, *size);
        }
    }
}

fn faded(commands: &[Command], node: &str) -> Option<f64> {
    commands.iter().find_map(|c| match c {
        Command::Animate {
            id,
            props,
            duration,
            ..
        } if id == node && props.opacity == Some(0.0) => Some(*duration),
        _ => None,
    })
}

fn removed(commands: &[Command], node: &str) -> bool {
    (commands.iter()).any(|c| matches!(c, Command::Remove { id, .. } if id == node))
}

fn with_one_window(tag: &str) -> (crate::Tiling, chora_kit::testing::Log) {
    let (mut tiling, methods) = on_fake_core(tag);
    tiling.still = false;
    tiling.snapshots = crate::snapshots::Snapshots::new(Some("/snapshot.frag".into()));
    tiling
        .wm
        .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
    tiling.wm.add_window("s1");
    tiling.wm.set_size("s1", [400, 300]);
    for _ in 0..2 {
        let before = since(&methods, 0).len();
        tiling.relayout().unwrap();
        let asked = since(&methods, before);
        committed(&mut tiling, &asked);
    }
    tiling.wm.add_window("s2");
    tiling.wm.set_size("s2", [200, 200]);
    (tiling, methods)
}

/// A snapshot that the core has to draw before its client is asked is a wake-up of the loop: without it the reflow waits for the next
/// event, seconds late, with the tiles where they were.
#[test]
fn the_loop_wakes_for_the_snapshot_that_waits_to_be_drawn() {
    let (mut tiling, _methods) = with_one_window("snapshot-wake");
    let start = Instant::now();
    tiling.relayout_at(start).unwrap();
    let wake = tiling
        .wake(Instant::now() + Duration::from_secs(60))
        .expect("the loop has a time to wake");
    assert!(
        wake <= Instant::now() + Duration::from_millis(200),
        "the loop wakes within the settle time of the snapshot, not in {:?}",
        wake.saturating_duration_since(Instant::now())
    );
}

/// dj2-4: the client commits the new size before the core has drawn it over the old box, and the box then showed the new buffer in
/// the old frame: a bare lower half (the glow and the shadow of the old frame) for one frame. A tile that is resized is covered by a
/// snapshot of its old picture first (a node over its surface, which the core draws once), then the client is asked, and the
/// snapshot stands, cropped by the box, when the tile is released, and fades out and goes after the box has its new size.
#[test]
fn a_tile_that_resizes_is_covered_by_its_old_picture_before_the_client_is_asked() {
    let (mut tiling, methods) = with_one_window("snapshot-cover");
    let start = Instant::now();
    let before = since(&methods, 0).len();
    tiling.relayout_at(start).unwrap();
    let covered = since(&methods, before);
    let node = snapshot_node(&covered, "s1")
        .unwrap_or_else(|| panic!("a snapshot of s1 over its surface: {covered:?}"));
    assert!(
        !configures(&covered, "s1"),
        "s1 is asked for the new size after the snapshot is drawn: {covered:?}"
    );
    let before = since(&methods, 0).len();
    tiling.release(start + Duration::from_millis(80)).unwrap();
    let asked = since(&methods, before);
    assert!(configures(&asked, "s1"), "s1 is asked: {asked:?}");
    assert!(
        !asked
            .iter()
            .any(|c| matches!(c, Command::Remove { id, .. } if *id == node)),
        "the snapshot stands until the tile is released: {asked:?}"
    );
    committed(&mut tiling, &covered);
    committed(&mut tiling, &asked);
    let before = since(&methods, 0).len();
    tiling
        .relayout_at(start + Duration::from_millis(100))
        .unwrap();
    let shown = since(&methods, before);
    assert!(
        !shown.iter().any(
            |c| matches!(c, Command::Animate { id, .. } | Command::Remove { id, .. } if *id == node)
        ),
        "the snapshot stands while the box takes its new size, dj3a-6: {shown:?}"
    );
    tiling.release(start + Duration::from_secs(2)).unwrap();
    let before = since(&methods, 0).len();
    tiling.release(start + Duration::from_secs(4)).unwrap();
    let gone = since(&methods, before);
    assert!(
        gone.iter()
            .any(|c| matches!(c, Command::Remove { id, .. } if *id == node)),
        "the faded snapshot goes: {gone:?}"
    );
}

/// dj1-4: a window that goes back to construct fades out while the tiles that make room for it grow: it did fade within 220 ms, and
/// the wallpaper showed in its place until the neighbour had grown into it.
#[test]
fn a_window_that_leaves_stays_until_the_tiles_have_grown_into_its_place() {
    let (mut tiling, methods) = with_one_window("leave-stays");
    tiling.relayout_at(Instant::now()).unwrap();
    for _ in 0..3 {
        let before = since(&methods, 0).len();
        tiling.relayout().unwrap();
        let asked = since(&methods, before);
        committed(&mut tiling, &asked);
    }
    tiling.groups.insert("s2".into());
    tiling.forget_window("s2", &chora_kit::wm::Why::Detached);
    let before = since(&methods, 0).len();
    tiling.relayout().unwrap();
    let asked = since(&methods, before);
    let fade = asked.iter().find_map(|c| match c {
        Command::Animate {
            id,
            props,
            duration,
            ..
        } if id == "tw-s2" && props.opacity == Some(0.0) => Some(*duration),
        _ => None,
    });
    assert!(
        fade.is_some_and(|ms| ms >= crate::dress::MOVE),
        "the group of s2 fades out over the time its neighbours take to grow: {fade:?} in {asked:?}"
    );
}

/// dj1-4: the surface of a window that goes back to construct is gone and its frame still shows: the glow and the shadow fill the
/// inside of the frame, a grey box that fades over the wallpaper. They go at once; the ring of the border fades.
#[test]
fn the_empty_frame_of_a_window_that_leaves_has_no_glow_and_no_shadow() {
    let (mut tiling, methods) = with_one_window("leave-grey");
    tiling.relayout_at(Instant::now()).unwrap();
    tiling.groups.insert("s2".into());
    tiling.forget_window("s2", &chora_kit::wm::Why::Detached);
    let before = since(&methods, 0).len();
    tiling.relayout().unwrap();
    let asked = since(&methods, before);
    for node in ["ts-s2", "tf-s2", "tc-s2"] {
        assert!(
            asked
                .iter()
                .any(|c| matches!(c, Command::Update { id, props }
                if id == node && props.visible == Some(false))),
            "{node} is hidden when s2 leaves: {asked:?}"
        );
    }
}

/// dj3a-6 (dj2-15, dm-23): the old picture of a tile hung under the fit of its surface, which scales a side that shrinks: the node had
/// the new, smaller side, the fit drew it at the old size and brought it down to the new one, and the text of the old picture came
/// out stretched, then condensed. The old picture hangs under the clip, never scaled, at its old size, and the box crops it.
#[test]
fn the_old_picture_of_a_tile_is_never_scaled_by_the_fit_of_its_surface() {
    let (mut tiling, methods) = with_one_window("snapshot-unscaled");
    let start = Instant::now();
    let before = since(&methods, 0).len();
    tiling.relayout_at(start).unwrap();
    let covered = since(&methods, before);
    let made = covered
        .iter()
        .find_map(|c| match c {
            Command::Create {
                id,
                kind: NodeKind::Shader,
                parent,
                props,
            } if props.snapshot == Some(true) => Some((id.clone(), parent.clone(), props.size)),
            _ => None,
        })
        .unwrap_or_else(|| panic!("a snapshot of s1: {covered:?}"));
    assert_eq!(
        made.1, "tc-s1",
        "the snapshot hangs under the clip, not the fit: {covered:?}"
    );
    let old = made.2.expect("the snapshot has a size");
    let before = since(&methods, 0).len();
    tiling.release(start + Duration::from_millis(80)).unwrap();
    let asked = since(&methods, before);
    committed(&mut tiling, &covered);
    committed(&mut tiling, &asked);
    let before = since(&methods, 0).len();
    tiling
        .relayout_at(start + Duration::from_millis(100))
        .unwrap();
    let shown = since(&methods, before);
    assert!(
        !shown
            .iter()
            .any(|c| matches!(c, Command::Update { id, props }
            if *id == made.0 && props.size.is_some_and(|size| size.map(f64::to_bits) != old.map(f64::to_bits)))),
        "the snapshot keeps its old size, {old:?}: {shown:?}"
    );
}

/// dj3a-6 (dj2-15): the old picture faded out over the new one in 200 ms while the box took 600 ms to its new size: a double image of
/// two layouts, then the box with a strip. The old picture stands, cropped by the box, until the box has its new size. It then went
/// in one frame and the text jumped (owner 12-24): it fades out over the new picture in the box that rests, and goes.
#[test]
fn the_old_picture_stands_until_the_box_has_its_new_size_and_then_fades_out() {
    let (mut tiling, methods) = with_one_window("snapshot-cut");
    let start = Instant::now();
    let before = since(&methods, 0).len();
    tiling.relayout_at(start).unwrap();
    let covered = since(&methods, before);
    let node = snapshot_node(&covered, "s1").or_else(|| {
        covered.iter().find_map(|c| match c {
            Command::Create { id, props, .. } if props.snapshot == Some(true) => Some(id.clone()),
            _ => None,
        })
    });
    let node = node.unwrap_or_else(|| panic!("a snapshot of s1: {covered:?}"));
    let before = since(&methods, 0).len();
    tiling.release(start + Duration::from_millis(80)).unwrap();
    let asked = since(&methods, before);
    committed(&mut tiling, &covered);
    committed(&mut tiling, &asked);
    let at = start + Duration::from_millis(100);
    let before = since(&methods, 0).len();
    tiling.relayout_at(at).unwrap();
    let released = since(&methods, before);
    let mid = at + Duration::from_secs_f64(crate::dress::MOVE / 2000.0);
    let before = since(&methods, 0).len();
    tiling.release(mid).unwrap();
    let during = since(&methods, before);
    let all: Vec<&Command> = released.iter().chain(&during).collect();
    assert!(
        !all.iter()
            .any(|c| matches!(c, Command::Remove { id, .. } if *id == node)),
        "the old picture stands while the box takes its new size: {all:?}"
    );
    assert!(
        !all.iter()
            .any(|c| matches!(c, Command::Animate { id, .. } if *id == node)),
        "the old picture does not fade while the box moves, a double image: {all:?}"
    );
    let end = at + Duration::from_secs_f64(crate::dress::MOVE / 1000.0 + 0.06);
    let step = |tiling: &mut crate::Tiling, at: Instant| {
        let before = since(&methods, 0).len();
        tiling.release(at).unwrap();
        since(&methods, before)
    };
    let fading = step(&mut tiling, end);
    assert_eq!(
        faded(&fading, &node),
        Some(150.0),
        "the old picture fades out when the box rests: {fading:?}"
    );
    assert!(!removed(&fading, &node), "it goes after the fade");
    let half = step(&mut tiling, end + Duration::from_millis(75));
    assert!(!removed(&half, &node), "it fades still: {half:?}");
    let gone = step(&mut tiling, end + Duration::from_millis(200));
    assert!(removed(&gone, &node), "the faded picture goes: {gone:?}");
}

/// Owner 12-23: at a reload with a new palette the bar starts again, so the
/// work area changes while the box still moves to its new gaps. The second
/// snapshot, of the new and smaller picture, lay over the first and strips
/// of the old text showed beside it. The old picture that stands covers the
/// second change too, and stands until the box has its last size.
#[test]
fn a_second_resize_while_the_old_picture_stands_takes_no_other() {
    let (mut tiling, methods) = with_one_window("snapshot-twice");
    let start = Instant::now();
    let ms = Duration::from_millis;
    let step = |tiling: &mut crate::Tiling, at: Duration| {
        let before = since(&methods, 0).len();
        tiling.relayout_at(start + at).unwrap();
        let asked = since(&methods, before);
        committed(tiling, &asked);
        asked
    };
    let node = snapshot_node(&step(&mut tiling, ms(0)), "s1").expect("a snapshot of s1");
    step(&mut tiling, ms(80));
    step(&mut tiling, ms(100));
    assert!(!tiling.snapshots.has("s1"), "the first change is released");
    tiling
        .wm
        .set_output("X", [0, 40, 400, 260], [0, 0, 400, 300]);
    let again = step(&mut tiling, ms(200));
    assert_eq!(snapshot_node(&again, "s1"), None, "a second one: {again:?}");
    assert!(
        configures(&again, "s1"),
        "the client is asked at once: {again:?}"
    );
    step(&mut tiling, ms(300));
    assert_eq!(
        faded(&step(&mut tiling, ms(400)), &node),
        None,
        "faded with the first change"
    );
    assert!(
        faded(&step(&mut tiling, ms(600)), &node).is_some(),
        "fades after the second"
    );
}

/// A third resize that comes while the old picture fades: the box rests with the new picture, so a new snapshot shows that one, and
/// the one that fades stays on top of it, else the fade is cut in one frame.
#[test]
fn a_resize_during_the_fade_keeps_the_fade_on_top_of_the_new_snapshot() {
    let (mut tiling, methods) = with_one_window("snapshot-fading");
    let start = Instant::now();
    let ms = Duration::from_millis;
    let step = |tiling: &mut crate::Tiling, at: u64| {
        let before = since(&methods, 0).len();
        tiling.relayout_at(start + ms(at)).unwrap();
        let asked = since(&methods, before);
        committed(tiling, &asked);
        asked
    };
    let node = snapshot_node(&step(&mut tiling, 0), "s1").expect("a snapshot of s1");
    step(&mut tiling, 80);
    step(&mut tiling, 100);
    assert!(faded(&step(&mut tiling, 1000), &node).is_some(), "it fades");
    tiling
        .wm
        .set_output("X", [0, 40, 400, 260], [0, 0, 400, 300]);
    let again = step(&mut tiling, 1050);
    let made = snapshot_node(&again, "s1").expect("a snapshot of the new picture");
    let place = |wanted: &dyn Fn(&Command) -> bool| again.iter().position(wanted);
    let created = place(&|c| matches!(c, Command::Create { id, .. } if *id == made));
    let raised = place(&|c| matches!(c, Command::Move { id, index: None, .. } if *id == node));
    assert!(created < raised, "the fade stays on top: {again:?}");
    assert!(removed(&step(&mut tiling, 1200), &node), "and it goes");
}

/// One relayout, the commands that it sent, and the commits of the clients that were asked.
fn laid(
    tiling: &mut crate::Tiling,
    methods: &chora_kit::testing::Log,
    now: Instant,
) -> Vec<Command> {
    let before = since(methods, 0).len();
    tiling.relayout_at(now).unwrap();
    let sent = since(methods, before);
    committed(tiling, &sent);
    sent
}

/// Two tiles with their sizes committed, the first with the focus.
fn two_tiles(tag: &str) -> (crate::Tiling, chora_kit::testing::Log, Instant) {
    let (mut tiling, methods) = with_one_window(tag);
    tiling.snapshots = crate::snapshots::Snapshots::default();
    let start = Instant::now();
    tiling.wm.focus("s1");
    for _ in 0..3 {
        laid(&mut tiling, &methods, start);
    }
    (tiling, methods, start)
}

/// A simulated user, 12-24: a window that went to an empty tag stood there at its old size in a tile of the whole output, the
/// rest bare, because the wait for its commit counted it as asked and nobody had asked it.
#[test]
fn a_window_that_comes_back_in_another_size_is_asked_for_it() {
    let (mut tiling, methods, start) = two_tiles("asked-on-return");
    tiling.wm.move_to_tag("s1", 2);
    laid(&mut tiling, &methods, start);
    tiling.wm.view_tag(2);
    let sent = laid(&mut tiling, &methods, start);
    let want = tiling.wm.arrange().into_iter().find(|p| p.id == "s1");
    assert!(configures(&sent, "s1"), "{sent:?}");
    assert_eq!(tiling.wm.committed("s1"), want.and_then(|p| p.size));
}

/// A simulated user, 12-24: the close button of a tile that lost the focus on a hidden tag showed when the tag came back, later
/// over another window, and a click on it closed the wrong one.
#[test]
fn a_tile_that_lost_the_focus_while_hidden_comes_back_without_its_close_button() {
    let (mut tiling, methods, start) = two_tiles("closer-on-return");
    tiling.wm.view_tag(2);
    laid(&mut tiling, &methods, start);
    tiling.wm.view_tag(1);
    tiling.wm.focus("s2");
    laid(&mut tiling, &methods, start);
    let last = since(&methods, 0).into_iter().rev().find_map(|c| match c {
        Command::Update { id, props } if id == "tx-s1" => props.visible,
        _ => None,
    });
    assert_eq!(last, Some(false));
}

/// A simulated user, 12-24: the borders were gone for good after a window was made fullscreen and back and the tiles changed within
/// the animation: `visible` of an animated node changes at the end only, and a change before the end left the borders hidden.
#[test]
fn a_border_that_comes_back_shows_from_the_start_of_its_animation() {
    let (mut tiling, methods, start) = two_tiles("border-back");
    tiling.border = Some("border.frag".into());
    for layout in [Layout::Tile, Layout::Fullscreen] {
        tiling.wm.set_layout(layout);
        for _ in 0..2 {
            laid(&mut tiling, &methods, start);
        }
    }
    tiling.wm.set_layout(Layout::Tile);
    let mut sent = laid(&mut tiling, &methods, start);
    sent.extend(laid(&mut tiling, &methods, start));
    for node in ["tb-s1", "tg-s1", "tb-s2"] {
        let first = sent.iter().find_map(|c| match c {
            Command::Update { id, props } if id == node && props.visible.is_some() => props.visible,
            Command::Animate { id, .. } if id == node => Some(false),
            _ => None,
        });
        assert_eq!(first, Some(true), "{node}");
    }
}

/// Tiling starts again while an old picture stands: the picture goes, and
/// the next one has a name that the core does not know.
#[test]
fn a_restart_takes_the_old_pictures_away() {
    let (mut tiling, methods) = on_fake_core("snapshot-restart");
    tiling.snapshots = crate::snapshots::Snapshots::new(Some("snapshot.frag".into()));
    let mut older = crate::snapshots::Snapshots::new(Some("snapshot.frag".into()));
    let made = older.take("s1", [10, 10], Instant::now());
    let old = snapshot_node(&made, "s1").unwrap();
    let state = serde_json::json!({"surface": "s1"});
    let kept = [
        serde_json::json!({"id": "tw-s1", "kind": "group"}),
        serde_json::json!({"id": old, "kind": "shader"}),
        serde_json::json!({"id": "tn-gone-7", "kind": "shader"}),
    ];
    let windows = [("s1".to_owned(), state.to_string())];
    tiling.keep_nodes(&kept, &windows);
    let from = since(&methods, 0).len();
    tiling
        .wm
        .set_output("X", [0, 0, 400, 300], [0, 0, 400, 300]);
    tiling.relayout().unwrap();
    let removed: Vec<_> = (since(&methods, from).into_iter())
        .filter_map(|c| match c {
            Command::Remove { id, .. } if id.starts_with("tn-") => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(
        removed,
        std::slice::from_ref(&old),
        "that of the gone window went with it"
    );
    let next = tiling.snapshots.take("s1", [10, 10], Instant::now());
    assert_ne!(snapshot_node(&next, "s1"), Some(old));
}
