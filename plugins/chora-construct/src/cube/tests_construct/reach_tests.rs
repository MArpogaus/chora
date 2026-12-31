//! Unit tests of the reach of C2 from a face (co-79): the hint bar of a
//! face names the pull key where it acts, and the close key while the
//! camera flies back out of a pane (rcc2-2), on the fake core of
//! `tests_construct`.

use chora_kit::testing::{focus_changed, has};

use super::close_tests::{closed, in_a_face_beside_a_pane};

/// co-79: stepped into a face, the pull key acts with the keyboard in a
/// window of the face and gives nothing with it in the pane in front; the
/// hint bar names it on the cube stood back only, never over the face
/// (owner 12-05, dm-1).
#[test]
fn the_pull_key_is_named_in_a_face_where_it_acts() {
    let (mut construct, core, _lines) = in_a_face_beside_a_pane("reach-face", false);
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s1"))).unwrap();
    assert!(
        !construct.pull_acts(),
        "the keyboard is in the pane: the key gives nothing"
    );
    core.model().lock().unwrap().scene.set_focused(Some("s2"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s2"))).unwrap();
    for timed in [true, false] {
        construct.hints.until = timed.then(|| std::time::Instant::now() + crate::hints::FLOWN);
        construct.draw_hints().unwrap();
        let model = core.model();
        assert!(construct.pull_acts(), "the key pulls the face window out");
        assert!(
            !has(&model, "construct-hint-pull-out") && !has(&model, "construct-hint-step-back"),
            "no hint bar over the face (dm-1, timed {timed})"
        );
    }
}

/// rcc2-2 (review r2 of co-close): flown into the pane from the face and
/// on the way back out (`Alt+Escape`, the glide not yet at its end),
/// `Super+x` closes nothing: the camera left the pane at the key, as the
/// face it lands in closes no pane (co-75), so the pane being left keeps
/// its program.
#[test]
fn super_x_while_flying_out_of_a_pane_into_a_face_closes_nothing() {
    let (mut construct, core, lines) = in_a_face_beside_a_pane("close-flying-out", false);
    construct.fly_in(0).unwrap();
    construct.flown = crate::camera::take_flight(&mut construct.glide);
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s1"))).unwrap();
    construct.fly_out().unwrap();
    assert!(construct.glide.is_some(), "the camera glides back out");
    assert!(!construct.in_pane(), "the camera is no longer in the pane");
    lines.lock().unwrap().clear();
    chora_kit::actions::perform::Host::close(&mut construct).unwrap();
    assert_eq!(
        closed(&lines),
        Vec::<String>::new(),
        "Super+x on the way out of the pane closes nothing"
    );
}

/// co-79 (pane path): stood back with the keyboard in the window of a
/// pane, as after `Alt+Escape` out of a program started from Programs,
/// the give key of the face manager puts that window into the face, so
/// the bar names it beside the cube's hints; the pull key gives nothing
/// there and is not named (co-68). With the keyboard in a window of the
/// face it is the other way round.
#[test]
fn stood_back_out_of_a_pane_the_bar_names_the_way_into_the_face() {
    let (mut construct, core, _lines) = super::with_hint_bar("reach-put");
    construct.cube.as_mut().unwrap().program = "xp".into();
    construct.core_focus = Some("s1".into());
    construct.draw_hints().unwrap();
    assert_eq!(
        construct.put_window().as_deref(),
        Some("s1"),
        "the key puts the pane's window"
    );
    assert!(
        has(&core.model(), "construct-hint-put-in"),
        "the bar names the way into the face"
    );
    assert!(
        !construct.pull_acts() && !has(&core.model(), "construct-hint-pull-out"),
        "the pull key gives nothing there and is not named"
    );
    construct.core_focus = Some("s7".into());
    construct.draw_hints().unwrap();
    assert_eq!(
        construct.put_window(),
        None,
        "a window of the face is in the face already"
    );
    assert!(
        !has(&core.model(), "construct-hint-put-in"),
        "the way into the face is not named"
    );
    assert!(
        has(&core.model(), "construct-hint-pull-out"),
        "the pull key is named"
    );
}

/// co-79 r6: walking with no cube open, the window of a pane with the
/// keyboard (the state after `Alt+Escape` out of the pane of the Terminal
/// row) has `Super C Cube` named, the way to a face; with the keyboard in
/// no pane window it is not, as the walk names the cube nowhere else.
#[test]
fn stepped_out_of_a_pane_without_a_cube_the_walk_names_the_cube() {
    let (mut construct, core, _lines) = super::with_hint_bar("reach-walk");
    construct.cube = None;
    construct.hints.until = Some(std::time::Instant::now() + crate::hints::WALK);
    construct.core_focus = Some("s1".into());
    assert_eq!(construct.cube_window().as_deref(), Some("s1"));
    construct.draw_hints().unwrap();
    assert!(
        has(&core.model(), "construct-hint-cube"),
        "the walk names the way to a cube"
    );
    construct.core_focus = None;
    construct.draw_hints().unwrap();
    assert_eq!(construct.cube_window(), None);
    assert!(
        !has(&core.model(), "construct-hint-cube"),
        "with no pane window holding the keys the cube is not named"
    );
}

/// co-79 r7: right after `Alt+Escape` out of a pane with no cube open, the
/// walk names `Super Alt 2 Into face`, the one key that puts that pane's
/// window into a face; in a pane, flown in (from a face or by its `Fly
/// in` click), the bar names the same key, beside `Step back`.
#[test]
fn out_of_a_pane_and_in_one_the_bar_names_the_key_into_a_face() {
    let (mut construct, core, _lines) = super::with_hint_bar("reach-r7-walk");
    construct.cube = None;
    construct.hints.until = Some(std::time::Instant::now() + crate::hints::WALK);
    construct.core_focus = Some("s1".into());
    construct.draw_hints().unwrap();
    assert!(
        has(&core.model(), "construct-hint-put-in"),
        "stepped out of the pane with no cube, the walk names the key into a face"
    );
    let (mut construct, core, _lines) = super::with_hint_bar("reach-r7-pane");
    construct.cube.as_mut().unwrap().program = "xp".into();
    construct.fly_in(0).unwrap();
    construct.flown = crate::camera::take_flight(&mut construct.glide);
    construct.core_focus = Some("s1".into());
    construct.draw_hints().unwrap();
    assert!(
        has(&core.model(), "construct-hint-step-back"),
        "the pane fills the screen: the bar says the way out"
    );
    assert!(
        !has(&core.model(), "construct-hint-put-in") && !has(&core.model(), "construct-hint-keys"),
        "and nothing else"
    );
    let deadline = construct.hint_deadline().expect("for its time");
    let left = deadline.saturating_duration_since(std::time::Instant::now());
    assert!(left <= crate::hints::FLOWN && !left.is_zero(), "{left:?}");
    construct.hints.until = None;
    construct.draw_hints().unwrap();
    assert_eq!(construct.hints.shown, None, "then the program has it all");
}

/// co-79 r7: the key into a face waits for a face manager that cannot
/// place the window yet (a cube just opened by the key, whose xp exports
/// no `window.move` yet), and the construct looks again soon; the wait
/// ends unput once the person stepped into a face.
#[test]
fn the_key_into_a_face_waits_for_the_face_manager_and_ends_at_a_step_in() {
    let (mut construct, _core, _lines) = super::with_hint_bar("reach-r7-wait");
    construct.cube.as_mut().unwrap().program = "xp".into();
    construct.core_focus = Some("s1".into());
    assert_eq!(construct.pane_to_face().as_deref(), Some("s1"));
    construct.put_pane("s1").unwrap();
    assert!(
        construct.cube.as_ref().unwrap().put_later.is_some(),
        "no window.move is exported: the put waits"
    );
    let soon = std::time::Instant::now() + std::time::Duration::from_secs(1);
    assert!(
        construct.cube_deadline().is_some_and(|at| at <= soon),
        "the construct looks again soon"
    );
    let host = construct.cube.as_mut().unwrap();
    assert!(host.act(crate::view::Act::StepIn, std::time::Instant::now()));
    host.put_later.as_mut().unwrap().at = std::time::Instant::now();
    construct.put_when_ready().unwrap();
    assert!(
        construct.cube.as_ref().unwrap().put_later.is_none(),
        "stepped into a face, the put ends"
    );
}

/// rcrr7-1 (review r7, MAJOR): with the face manager running already
/// and no cube open (xp as a client the construct did not start, or in a
/// manager pane), the give key from a pane gives the window to it, as
/// before r7, and the bar tells that give: the cube that `Into face` and
/// `Super C Cube` open cannot start beside that xp, so neither is told.
#[test]
fn with_the_face_manager_running_the_key_from_a_pane_gives_to_it() {
    let xp = serde_json::json!([{"name": "xp", "methods": []}]);
    let (mut construct, core, lines) = super::with_hint_bar_beside("reach-r8-runs", xp);
    the_pane_window(&mut construct, &core);
    construct.book.keep("s1");
    construct.cube = None;
    let connected = chora_scene::Event::ClientConnected { name: "xp".into() };
    chora_kit::runtime::Plugin::event(&mut construct, connected).unwrap();
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    construct.core_focus = Some("s1".into());
    construct.hints.until = Some(std::time::Instant::now() + crate::hints::WALK);
    construct.draw_hints().unwrap();
    let model = core.model();
    assert!(
        !has(&model, "construct-hint-put-in") && !has(&model, "construct-hint-cube"),
        "with xp running beside, no cube can open: no key into a face, no cube is told"
    );
    assert!(
        has(&model, "construct-hint-give-to"),
        "the bar tells what the key does there: it gives the window to XP"
    );
    lines.lock().unwrap().clear();
    construct.give_key("xp").unwrap();
    let said = lines.lock().unwrap().join("\n");
    assert!(!said.contains("output.add"), "no cube opens: {said}");
    assert!(
        said.contains(r#""id":"s1","to":"xp""#),
        "the window of the pane goes to the running xp: {said}"
    );
}

/// rcrr7-2 (review r7): the put that waits ends when the person moved
/// on: flown into another pane, or another window noted at the cube
/// (chosen there), so that no later put glides the camera out of where
/// the person went.
#[test]
fn the_wait_ends_when_the_person_moves_on() {
    for moves in ["fly", "note"] {
        let (mut construct, _core, _lines) = super::with_hint_bar(&format!("reach-r8-on-{moves}"));
        construct.cube.as_mut().unwrap().program = "xp".into();
        let size = construct.panes[0].size;
        construct.panes.push(crate::Pane {
            name: "notes".into(),
            source: "s2".into(),
            content: crate::Content::Window { command: None },
            at: [400.0, 700.0],
            yaw: 0.0,
            size,
            taken: false,
            attached: true,
            placed: false,
        });
        construct.core_focus = Some("s1".into());
        construct.put_pane("s1").unwrap();
        assert!(
            waits(&construct),
            "no window.move is exported: the put waits"
        );
        if moves == "fly" {
            construct.fly_in(1).unwrap();
            construct.flown = crate::camera::take_flight(&mut construct.glide);
            assert!(construct.in_pane(), "flown into the other pane");
        } else {
            let host = construct.cube.as_mut().unwrap();
            host.note_focus(Some("s7".into()));
        }
        due(&mut construct);
        construct.put_when_ready().unwrap();
        assert!(!waits(&construct), "moved on ({moves}): the put ends");
    }
}

/// rcrr7-3 (review r7): a second Super+Alt+2 while the cube that the
/// key opened still starts keeps the same put: no give to a face manager
/// that cannot place the window yet, and no refusal while the cube
/// visibly opens.
#[test]
fn a_second_key_while_the_cube_starts_keeps_the_same_put() {
    let (mut construct, core, lines) = super::with_hint_bar("reach-r8-again");
    (core.model().lock().unwrap().scene).add_surface("s1", chora_scene::SurfaceInfo::default());
    let attach = chora_scene::Command::Attach {
        surface: "s1".into(),
        parent: crate::PANES.into(),
    };
    construct.rt.conn.apply(vec![attach]).unwrap();
    construct.book.keep("s1");
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    construct.cube.as_mut().unwrap().program = "xp".into();
    construct.core_focus = Some("s1".into());
    construct.put_pane("s1").unwrap();
    let host = construct.cube.as_mut().unwrap();
    host.health.fill(crate::faces::Health::Starting);
    assert_eq!(waiting(&construct).as_deref(), Some("s1"));
    lines.lock().unwrap().clear();
    construct.give_key("xp").unwrap();
    let said = lines.lock().unwrap().join("\n");
    assert_eq!(
        waiting(&construct).as_deref(),
        Some("s1"),
        "the second key keeps the put: {said}"
    );
    assert!(
        !said.contains(r#""to":"xp""#) && !said.contains("notify.show"),
        "no give to an xp that still starts, nothing refused: {said}"
    );
}

/// rcrr7-4 (review r7): every end of a put that waits without the put
/// tells the person why in a notice, after the told key: the 20 s, a
/// move on (a step into a face, a fly into a pane, another window noted
/// at the cube), the window gone, the face at the front failed, the cube
/// closed.
#[test]
fn every_end_of_the_wait_without_the_put_is_told() {
    let failure = "the manager stopped after 2 s: it needs foot 1.26 or later.";
    let cases = [
        ("late", "XP did not place the window in time."),
        (
            "step-in",
            "XP did not place the window: you stepped into a face.",
        ),
        ("pane", "XP did not place the window: you flew into a pane."),
        (
            "note",
            "XP did not place the window: another window has the keyboard.",
        ),
        ("gone", "XP did not place the window: the window closed."),
        (
            "failed",
            "XP did not place the window: the manager stopped after 2 s: it needs foot 1.26 or later.",
        ),
        ("closed", "XP did not place the window: the cube closed."),
    ];
    for (end, told) in cases {
        let (mut construct, _core, lines) = super::with_hint_bar(&format!("reach-r8-told-{end}"));
        construct.cube.as_mut().unwrap().program = "xp".into();
        construct.core_focus = Some("s1".into());
        construct.put_pane("s1").unwrap();
        assert!(waits(&construct), "{end}: the put waits");
        let now = std::time::Instant::now();
        let host = construct.cube.as_mut().unwrap();
        match end {
            "late" => host.put_later.as_mut().unwrap().until = now,
            "step-in" => assert!(host.act(crate::view::Act::StepIn, now)),
            "note" => host.note_focus(Some("s7".into())),
            "failed" => host
                .health
                .fill(crate::faces::Health::Failed(failure.into())),
            "pane" => {
                construct.fly_in(0).unwrap();
                construct.flown = crate::camera::take_flight(&mut construct.glide);
            }
            "gone" => construct.panes[0].attached = false,
            _ => {}
        }
        lines.lock().unwrap().clear();
        due(&mut construct);
        if end == "closed" {
            construct.close_cube().unwrap();
        } else {
            construct.put_when_ready().unwrap();
        }
        assert!(!waits(&construct), "{end}: the put ends");
        let said = lines.lock().unwrap().join("\n");
        assert!(
            said.contains(&format!(r#""summary":"{told}""#)),
            "{end}: the end is told as {told:?}: {said}"
        );
    }
}

/// rcrr7-5 (review r7): the put that waits never waits on the face
/// manager: with an xp that exports `window.move` but answers a call only
/// after a second (as one that starts), the key and each look of the put
/// return at once, so the frame loop goes on.
#[test]
fn the_wait_never_waits_on_the_face_manager() {
    let (mut construct, core, lines) = super::with_hint_bar("reach-r8-slow");
    core.respond(|method, params| match method {
        "methods.list" => Some(serde_json::json!([{"name": "window.move", "client": "xp"}])),
        "methods.call" if params["method"] == "state.get" => {
            std::thread::sleep(std::time::Duration::from_secs(1));
            Some(serde_json::json!({}))
        }
        _ => None,
    });
    construct.cube.as_mut().unwrap().program = "xp".into();
    construct.core_focus = Some("s1".into());
    construct.socket = Some(core.socket().to_owned());
    (core.model().lock().unwrap().scene).add_surface("s1", chora_scene::SurfaceInfo::default());
    let attach = chora_scene::Command::Attach {
        surface: "s1".into(),
        parent: crate::PANES.into(),
    };
    construct.rt.conn.apply(vec![attach]).unwrap();
    construct.book.keep("s1");
    let mut xp = core.connect("xp");
    let desk = chora_scene::Command::Create {
        id: "xp-desk-0".into(),
        kind: chora_scene::NodeKind::Group,
        parent: chora_scene::ROOT.into(),
        props: chora_scene::PropsUpdate {
            claim: Some(Some([0.0, 0.0, 1280.0, 800.0])),
            ..chora_scene::PropsUpdate::default()
        },
    };
    xp.apply(vec![desk]).unwrap();
    let began = std::time::Instant::now();
    construct.put_pane("s1").unwrap();
    for _ in 0..3 {
        due(&mut construct);
        construct.put_when_ready().unwrap();
    }
    let took = began.elapsed();
    assert!(
        took < std::time::Duration::from_millis(100),
        "the key and three looks waited {took:?} on xp"
    );
    assert!(waits(&construct), "xp has not answered: the put waits");
    let until = began + std::time::Duration::from_secs(4);
    while waits(&construct) && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(50));
        due(&mut construct);
        construct.put_when_ready().unwrap();
    }
    let said = lines.lock().unwrap().join("\n");
    assert!(
        !waits(&construct) && said.contains("window.move"),
        "once xp answered, a later look puts the window: {said}"
    );
}

/// The key in the walk, where no window has the keyboard: the window ahead
/// went to an xp that did not run, and the core refused it.
#[test]
fn the_key_with_no_cube_and_a_pane_ahead_opens_the_cube_for_it() {
    let (mut construct, core, lines) = super::with_hint_bar("reach-ahead");
    the_pane_window(&mut construct, &core);
    construct.book.keep("s1");
    construct.cube = None;
    construct.core_focus = None;
    core.model().lock().unwrap().scene.set_focused(None);
    assert_eq!(construct.pane_ahead(), Some(0));
    lines.lock().unwrap().clear();
    construct.give_key("xp").unwrap();
    let said = lines.lock().unwrap().join("\n");
    assert!(!said.contains(r#""to":"xp""#), "no xp runs: {said}");
    assert!(said.contains("output.add"), "the cube opens: {said}");
}

/// The same key as the camera flies into a pane, right after `Alt+Tab`: the
/// window has the keyboard by then, and the camera is not in it yet.
#[test]
fn the_key_on_the_way_into_a_pane_opens_the_cube_for_it() {
    let (mut construct, core, lines) = super::with_hint_bar("reach-on-the-way");
    the_pane_window(&mut construct, &core);
    construct.book.keep("s1");
    construct.cube = None;
    construct.core_focus = None;
    construct.fly_in(0).unwrap();
    assert!(construct.flown.is_none() && construct.in_pane());
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    lines.lock().unwrap().clear();
    construct.give_key("xp").unwrap();
    let said = lines.lock().unwrap().join("\n");
    assert!(!said.contains(r#""to":"xp""#), "no xp runs: {said}");
    assert!(said.contains("output.add"), "the cube opens: {said}");
}

/// The window of the put that waits.
fn waiting(construct: &crate::Construct) -> Option<String> {
    let host = construct.cube.as_ref()?;
    host.put_later.as_ref().map(|put| put.surface.clone())
}

/// Whether a put waits (`put_pane`).
fn waits(construct: &crate::Construct) -> bool {
    (construct.cube.as_ref()).is_some_and(|host| host.put_later.is_some())
}

/// The put that waits looks again now.
fn due(construct: &mut crate::Construct) {
    if let Some(put) = (construct.cube.as_mut()).and_then(|host| host.put_later.as_mut()) {
        put.at = std::time::Instant::now();
    }
}

/// The window `s1` of the pane of `with_hint_bar`, which exists and sits in
/// the panes, so that the core can focus it and answers the query for the
/// window with the keyboard.
fn the_pane_window(construct: &mut crate::Construct, core: &chora_kit::testing::FakeCore) {
    core.model()
        .lock()
        .unwrap()
        .scene
        .add_surface("s1", chora_scene::SurfaceInfo::default());
    construct
        .rt
        .conn
        .apply(vec![chora_scene::Command::Attach {
            surface: "s1".into(),
            parent: crate::PANES.into(),
        }])
        .unwrap();
    let model = core.model();
    core.respond(move |method, params| {
        (method == "scene.query" && params["filter"]["focused"].as_bool() == Some(true)).then(
            || {
                let model = model.lock().unwrap();
                let focused = model.scene.focused_surface();
                serde_json::json!(
                    focused
                        .and_then(|id| model.scene.node(id))
                        .map(|node| serde_json::to_value(node).unwrap())
                        .into_iter()
                        .collect::<Vec<_>>()
                )
            },
        )
    });
}

/// Every text of the key sheet on the screen, one string.
fn sheet_texts(core: &chora_kit::testing::FakeCore) -> String {
    let model = core.model();
    let model = model.lock().unwrap();
    (model.scene.nodes())
        .filter(|n| n.id.starts_with(crate::hud::HELP))
        .filter_map(|n| n.props.text.clone())
        .collect::<Vec<_>>()
        .join("|")
}

/// The sheet opened with the camera flown into the pane of `with_hint_bar`
/// and its window `s1` on the keyboard, by `open`; its texts.
fn sheet_in_a_pane(tag: &str, open: impl FnOnce(&mut crate::Construct)) -> String {
    let (mut construct, core, _lines) = super::with_hint_bar(tag);
    the_pane_window(&mut construct, &core);
    construct.fly_in(0).unwrap();
    construct.flown = crate::camera::take_flight(&mut construct.glide);
    assert!(construct.in_pane(), "the camera is in the pane");
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s1"))).unwrap();
    open(&mut construct);
    assert!(construct.help, "the sheet is open");
    sheet_texts(&core)
}

/// What the sheet of a pane does not list: it types into the window.
fn assert_only_the_keys_that_work_in_a_window(sheet: &str) {
    for typed in [
        "Fly into the marked pane",
        "Walk forward, back, sideways",
        "Step into the face",
        "Close the cube, stood back",
        "Show these keys, stood back",
        "Back out one step",
    ] {
        assert!(
            !sheet.contains(typed),
            "{typed:?} reaches the window, not the sheet: {sheet}"
        );
    }
    assert!(
        sheet.contains("Step back out of a pane"),
        "the way out of the pane is listed: {sheet}"
    );
}

/// rpc2-1 (rc 1b pass r2, MINOR): the key sheet opened while a pane's
/// window has the keyboard lists only the keys that work there: the
/// chords the construct holds for the window. A walk key (`Return Fly in`,
/// `W A S D`) or a key of the cube (`Return Step into the face`, `Esc`
/// close the cube) types into the window, so the sheet under "Only the keys
/// that work now are listed." does not list it; the way out of the pane does.
/// The hint `All keys` opens it with the camera still in the pane.
#[test]
fn the_key_sheet_in_a_pane_lists_only_the_keys_that_work_there() {
    let sheet = sheet_in_a_pane("sheet-pane", |c| c.toggle_help().unwrap());
    assert_only_the_keys_that_work_in_a_window(&sheet);
}

/// rpc2-1, by the key: `Super+F1` flies out of the pane first and then
/// shows the sheet, and the window gets the keyboard back when it closes,
/// so it lists the same keys.
#[test]
fn the_key_sheet_opened_by_its_key_in_a_pane_lists_the_same_keys() {
    let sheet = sheet_in_a_pane("sheet-pane-key", |c| {
        c.grabbed_key(&chora_kit::actions::System::Keys).unwrap();
    });
    assert_only_the_keys_that_work_in_a_window(&sheet);
}

/// rpc2-2 (rc 1b pass r2, MINOR): a cube stood back, the camera flown into
/// a pane, the key sheet opened and closed: the window of the pane has the
/// keyboard again, so the step back names `Super Alt 2 Into face` as it
/// does without the sheet (co-79).
#[test]
fn after_the_key_sheet_in_a_pane_the_step_back_names_the_way_into_the_face() {
    let (mut construct, core, _lines) = super::with_hint_bar("sheet-then-back");
    the_pane_window(&mut construct, &core);
    construct.cube.as_mut().unwrap().program = "xp".into();
    construct.fly_in(0).unwrap();
    construct.flown = crate::camera::take_flight(&mut construct.glide);
    assert!(construct.in_pane(), "the camera is in the pane");
    let focus = |construct: &mut crate::Construct, to: Option<&str>| {
        core.model().lock().unwrap().scene.set_focused(to);
        chora_kit::runtime::Plugin::event(construct, focus_changed(to)).unwrap();
    };
    focus(&mut construct, Some("s1"));
    construct.toggle_help().unwrap();
    focus(&mut construct, None);
    construct.toggle_help().unwrap();
    let given = core.model().lock().unwrap().focuses.last().cloned();
    assert_eq!(
        given,
        Some(Some("s1".into())),
        "closing the sheet gives the pane's window the keyboard back"
    );
    focus(&mut construct, Some("s1"));
    construct.step_out().unwrap();
    construct.glide = None;
    construct.draw_hints().unwrap();
    assert!(
        has(&core.model(), "construct-hint-put-in"),
        "the way into the face is named after the sheet, as without it"
    );
}

/// The bar of the walk as it stands: which of the two keys it names.
fn walk_names(core: &chora_kit::testing::FakeCore) -> (bool, bool) {
    let model = core.model();
    (
        has(&model, "construct-hint-put-in"),
        has(&model, "construct-hint-give-to"),
    )
}

/// rcrr8-1 (review r8, MINOR): the face manager connecting or going while
/// the bar stands (no cube open, the window of a pane with the keyboard)
/// changes what the key does, so the bar follows at once: `Into face`
/// becomes `To XP` when xp connects and back when it goes, with no other
/// event and no redraw by the test.
#[test]
fn the_bar_follows_the_face_manager_connecting_and_going() {
    let (mut construct, core, _lines) = super::with_hint_bar("reach-r8-follow");
    the_pane_window(&mut construct, &core);
    construct.cube = None;
    construct.core_focus = Some("s1".into());
    construct.hints.until = Some(std::time::Instant::now() + crate::hints::WALK);
    construct.draw_hints().unwrap();
    assert_eq!(
        walk_names(&core),
        (true, false),
        "no xp: the key puts into a face"
    );
    let connected = chora_scene::Event::ClientConnected { name: "xp".into() };
    chora_kit::runtime::Plugin::event(&mut construct, connected).unwrap();
    assert_eq!(
        walk_names(&core),
        (false, true),
        "xp connected: the key gives to it and the bar says so, with no other event"
    );
    let gone = chora_scene::Event::ClientDisconnected { name: "xp".into() };
    chora_kit::runtime::Plugin::event(&mut construct, gone).unwrap();
    assert_eq!(
        walk_names(&core),
        (true, false),
        "xp gone: the key puts into a face again and the bar says so"
    );
}

/// rcrr8-1 (review r8): the xp of the cube that closed stays in `clients`
/// until its disconnect arrives, and in that gap the face manager is
/// not beside the construct: nothing runs it but the cube that went.
#[test]
fn closing_the_cube_leaves_its_own_xp_out_of_the_clients() {
    let (mut construct, _core, _lines) = super::with_hint_bar("reach-r8-closed");
    construct.cube.as_mut().unwrap().program = "xp".into();
    let own = construct.cube.as_ref().unwrap().client().to_owned();
    let connected = chora_scene::Event::ClientConnected { name: own.clone() };
    chora_kit::runtime::Plugin::event(&mut construct, connected).unwrap();
    assert!(construct.clients.contains(&own), "the cube's xp connected");
    construct.close_cube().unwrap();
    assert!(
        !construct.face_manager_elsewhere(),
        "the cube closed: its own xp is not a manager running beside"
    );
}

/// rcrr8-2 (review r8, MINOR): the give key from a pane to an xp that runs
/// in a manager pane gives the window away, and the camera glides to the
/// pane of that xp, as the put steps into the face: the given window
/// keeps the keyboard, and the person sees where it went.
#[test]
fn giving_a_window_to_the_xp_of_a_manager_pane_flies_to_that_pane() {
    let (mut construct, core, _lines) = super::with_hint_bar("reach-r8-fly-to");
    the_pane_window(&mut construct, &core);
    construct.cube = None;
    construct.book.keep("s1");
    construct
        .settings
        .value
        .managers
        .insert("xp".into(), "true".into());
    construct.open_manager("xp", None, None).unwrap();
    construct.glide = None;
    let mut xp = core.connect("xp");
    let desk = chora_scene::Command::Create {
        id: "xp-desk-0".into(),
        kind: chora_scene::NodeKind::Group,
        parent: chora_scene::ROOT.into(),
        props: chora_scene::PropsUpdate {
            claim: Some(Some([0.0, 0.0, 1280.0, 800.0])),
            ..chora_scene::PropsUpdate::default()
        },
    };
    xp.apply(vec![desk]).unwrap();
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    construct.core_focus = Some("s1".into());
    assert_eq!(construct.pane_to_manager().as_deref(), Some("s1"));
    construct.give_key("xp").unwrap();
    let shown = construct.panes.iter().position(
        |pane| matches!(&pane.content, crate::Content::Manager { manager } if manager == "xp"),
    );
    let pane = &construct.panes[shown.expect("xp keeps its pane")];
    let wanted = crate::space::fly_in(&construct.lens, pane.at, pane.yaw);
    assert!(
        construct.glide.is_some() && construct.target() == wanted,
        "the camera glides to the manager pane of xp: {:?}, wanted {wanted:?}",
        construct.target()
    );
}

/// take-metrics cause 1 (beat0-flight): the fly-in to the pane of a window
/// manager notes no pane to fly back from, so the fly-out key (`Alt+Escape`)
/// left the camera in the pane. The fly-out flies back to the pose where the
/// fly-in began, in the time of every fly-out.
#[test]
fn the_fly_out_of_a_manager_pane_flies_back_to_where_the_fly_in_began() {
    let (mut construct, core, _lines) = super::with_hint_bar("reach-fly-out-manager");
    the_pane_window(&mut construct, &core);
    construct.cube = None;
    construct
        .settings
        .value
        .managers
        .insert("xp".into(), "true".into());
    construct.open_manager("xp", None, None).unwrap();
    construct.glide = None;
    let began = construct.target();
    let shown = construct.panes.iter().position(
        |pane| matches!(&pane.content, crate::Content::Manager { manager } if manager == "xp"),
    );
    construct.fly_in(shown.expect("xp keeps its pane")).unwrap();
    let into = (construct.glide.take()).and_then(|glide| glide.into);
    construct
        .snap(into.expect("the fly-in notes the manager pane it flies into"))
        .unwrap();
    assert!(construct.in_pane(), "the camera is in the pane");
    construct.fly_out().unwrap();
    assert_eq!(construct.target(), began, "the camera flies back");
    let glide = construct.glide.as_ref().expect("the fly-out glides");
    assert_eq!(glide.ms, crate::FLY_OUT_MS);
}

/// The step out of the last of six windows brings the person before that
/// one, on every output; each stands within the space.
#[test]
fn the_step_out_of_one_of_many_windows_turns_to_it() {
    for size in [[1280.0, 800.0], [1920.0, 1200.0]] {
        let (mut construct, core) = crate::state::tests::construct("reach-many", false);
        the_pane_window(&mut construct, &core);
        construct.panes.clear();
        construct.lens = crate::space::Lens::new(size[0], size[1]);
        for n in 0..6 {
            let (at, yaw) = construct.beside_spot(construct.target());
            let far = at[0].hypot(at[1]);
            assert!(far < construct.radius(), "window {n} is {far} away");
            construct.panes.push(window_at(n, (at, yaw), size));
        }
        let stood = construct.target();
        construct.fly_in(0).unwrap();
        construct.fly_in(5).unwrap();
        construct.fly_out().unwrap();
        let back = construct.target();
        assert_eq!([back.x, back.z], [stood.x, stood.z], "at the same place");
        assert_eq!(construct.pane_ahead(), Some(5), "before the window left");
        construct.glide = None;
        construct.pose = back;
        assert!(construct.in_sight(&construct.panes[5]));
    }
}

/// The window `n` of a test, at a place in the space.
fn window_at(n: usize, (at, yaw): ([f64; 2], f64), size: [f64; 2]) -> crate::Pane {
    let content = crate::Content::Window { command: None };
    let (name, surface) = (format!("w{n}"), format!("s{n}"));
    let mut pane = crate::state::tests::pane(&name, &surface, content, false);
    (pane.at, pane.yaw, pane.size) = (at, yaw, size);
    pane
}

/// The step out of a window that the edge of the screen would cut off turns
/// to it: the window just used shows whole, not half with another one in
/// the middle.
#[test]
fn the_step_out_shows_the_window_left_whole() {
    let (mut construct, core) = crate::state::tests::construct("reach-whole", false);
    the_pane_window(&mut construct, &core);
    construct.panes.clear();
    let size = [1920.0, 1200.0];
    construct.lens = crate::space::Lens::new(size[0], size[1]);
    let stood = construct.target();
    let aside = crate::Pose {
        yaw: stood.yaw - 0.62,
        ..stood
    };
    let places = [stood, aside].map(|pose| construct.beside_spot(pose));
    construct.panes = vec![window_at(0, places[0], size), window_at(1, places[1], size)];
    let cut = construct.box_from(&stood, &construct.panes[1]);
    assert!(cut[0] < 0.0 || cut[2] > size[0], "at the edge: {cut:?}");
    construct.fly_in(0).unwrap();
    construct.fly_in(1).unwrap();
    construct.fly_out().unwrap();
    let [left, _, right, _] = construct.box_from(&construct.target(), &construct.panes[1]);
    assert!(left >= 0.0 && right <= size[0], "{left} to {right}");
}

/// The list shows the picture of a window behind the person too: three
/// terminals are told apart by nothing else.
#[test]
fn the_window_list_shows_the_picture_of_a_window_behind() {
    let (mut construct, core) = crate::state::tests::construct("reach-thumb", false);
    the_pane_window(&mut construct, &core);
    let window = crate::Content::Window { command: None };
    construct.panes = vec![crate::state::tests::pane("w", "s1", window, false)];
    construct.glass.plain = false;
    construct.open_list().unwrap();
    construct.pose.yaw += std::f64::consts::PI;
    let rows = construct.window_rows().unwrap();
    assert_eq!(rows[0].thumb, Some(("s1".into(), [640.0, 400.0])));
}

/// I3 of beat 4 (beat0-flight r2): the window of a window manager had the
/// core focus while the camera was in its pane; the fly-out gives the
/// keyboard to the look node of the walk, so the construct holds the focus
/// again, not that window of another client (`state.get` focus).
#[test]
fn the_fly_out_of_a_manager_pane_leaves_the_focus_with_the_look() {
    use chora_kit::runtime::Plugin as _;
    let (mut construct, core, _lines) = super::with_hint_bar("reach-fly-out-focus");
    the_pane_window(&mut construct, &core);
    construct.cube = None;
    construct
        .settings
        .value
        .managers
        .insert("xp".into(), "true".into());
    construct.open_manager("xp", None, None).unwrap();
    construct.glide = None;
    let shown = construct.panes.iter().position(
        |pane| matches!(&pane.content, crate::Content::Manager { manager } if manager == "xp"),
    );
    construct.fly_in(shown.expect("xp keeps its pane")).unwrap();
    let into = (construct.glide.take()).and_then(|glide| glide.into);
    construct
        .snap(into.expect("the fly-in notes the manager pane it flies into"))
        .unwrap();
    construct.active = true;
    construct.core_focus = Some("xp-window".into());
    construct.fly_out().unwrap();
    assert_eq!(
        construct.state().unwrap()["focus"],
        serde_json::json!({"holder": "construct"}),
        "the walk holds the focus after the fly-out"
    );
}

/// beat0-flight r2: `pane.fly` takes an optional `ms`, the time of the
/// fly-in; without it the fly-in takes `FLY_MS`, as every other fly-in.
#[test]
fn pane_fly_takes_the_time_of_the_flight_and_keeps_the_default_without() {
    use chora_kit::runtime::Plugin as _;
    let (mut construct, core, _lines) = super::with_hint_bar("reach-pane-fly-ms");
    the_pane_window(&mut construct, &core);
    let name = construct.panes[0].name.clone();
    construct
        .method("pane.fly", serde_json::json!({"name": name, "ms": 700}))
        .unwrap();
    assert_eq!(construct.glide.as_ref().map(|g| g.ms), Some(700.0));
    construct.fly_out().unwrap();
    construct.glide = None;
    construct
        .method("pane.fly", serde_json::json!({"name": name}))
        .unwrap();
    assert_eq!(construct.glide.as_ref().map(|g| g.ms), Some(crate::FLY_MS));
}

/// rcrr8-3 (review r8, NIT): an answer false that comes at once (the
/// face manager refuses the call) is asked again no sooner than
/// `ASK_LIMIT` after the question, not on the next look: the looks of a
/// put come every 150 ms and each question is a thread and a connection.
#[test]
fn a_fast_false_answer_is_asked_again_no_sooner_than_the_ask_limit() {
    let core = chora_kit::testing::FakeCore::start();
    for _ in 0..200 {
        core.refuse_next("methods.call");
    }
    let asked = core.record(|method, params| {
        (method == "methods.call" && params["method"] == "state.get").then(|| "asked".to_owned())
    });
    let began = std::time::Instant::now();
    let mut put = crate::put::Put::new("s1", began, std::time::Duration::from_secs(20));
    while began.elapsed() < std::time::Duration::from_millis(700) {
        assert!(
            !put.answered(Some(core.socket()), "xp"),
            "the face manager refuses: no answer"
        );
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let questions = asked.lock().unwrap().len();
    assert_eq!(
        questions, 1,
        "one question in 700 ms, the next after the ask limit, not {questions}"
    );
}

/// co-81b (rc 9, MAJOR; p2-r16 Max run 1, I3): a window that opens while
/// the camera is in another pane, as the T5 probe did, is out of sight:
/// the core focuses the new window, but no key may go into a window the
/// person does not see, so the window of the pane in view keeps the
/// keyboard.
#[test]
fn a_window_that_opens_out_of_sight_never_takes_the_keyboard() {
    let (mut construct, core, _lines) = super::with_hint_bar("r9-aside");
    the_pane_window(&mut construct, &core);
    construct.fly_in(0).unwrap();
    construct.flown = crate::camera::take_flight(&mut construct.glide);
    assert!(construct.in_pane(), "the camera is in the pane of s1");
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s1"))).unwrap();
    (core.model().lock().unwrap().scene).add_surface("s2", chora_scene::SurfaceInfo::default());
    let created = chora_kit::testing::created("s2", Some(crate::NAME));
    chora_kit::runtime::Plugin::event(&mut construct, created).unwrap();
    core.model().lock().unwrap().scene.set_focused(Some("s2"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s2"))).unwrap();
    let focused = core
        .model()
        .lock()
        .unwrap()
        .scene
        .focused_surface()
        .map(String::from);
    assert_eq!(
        focused.as_deref(),
        Some("s1"),
        "the window that opened out of sight took the keyboard from the pane in view"
    );
}

/// co-80c (r10): a window pulled out of the face by Super+Alt+4 takes the
/// camera into its pane by a glide; Alt+Escape during that glide, where
/// the key of the cube holds the step back as no pane is flown into yet,
/// steps out of the pane too: the person stands back from the cube, the
/// camera out of the pane, and the bar can name the way into the face
/// (co-79), never stood back with the camera gliding on into the pane.
#[test]
fn a_step_back_while_the_camera_glides_into_a_pane_leaves_the_pane() {
    let (mut construct, core, _lines) = super::with_hint_bar("step-back-gliding-in");
    the_pane_window(&mut construct, &core);
    let host = construct.cube.as_mut().unwrap();
    assert!(host.act(crate::view::Act::StepIn, std::time::Instant::now()));
    host.step = None;
    construct.fly_in(0).unwrap();
    assert!(
        construct.flown.is_none() && construct.flying_into(),
        "the camera glides into the pane"
    );
    construct
        .mode_act(crate::view::Act::StepBack, crate::modes::By::Person)
        .unwrap();
    let mode = construct.cube.as_ref().unwrap().view().mode();
    assert_eq!(mode, crate::view::Mode::Navigate, "the person stands back");
    assert!(
        !construct.in_pane(),
        "the camera leaves the pane it glided into"
    );
}

/// Round 88 (gate-construct-drop): a window pulled out of the face stands
/// behind the cube, and Alt+Escape comes while the camera still glides to
/// it, so that it looks past the cube at that moment. The person steps back
/// from the cube all the same: the pane comes out beside it.
#[test]
fn a_step_back_on_the_way_to_a_pane_behind_the_cube_brings_the_pane_beside_it() {
    let (mut construct, core, _lines) = super::with_hint_bar("step-back-behind");
    the_pane_window(&mut construct, &core);
    let host = construct.cube.as_mut().unwrap();
    assert!(host.act(crate::view::Act::StepIn, std::time::Instant::now()));
    host.step = None;
    let (centre, home) = (host.centre(), host.home());
    construct.pose = home;
    let [fx, fz] = home.forward();
    construct.panes[0].at = [centre[0] + fx * 900.0, centre[1] + fz * 900.0];
    construct.fly_in(0).unwrap();
    construct.pose.yaw += 1.4;
    construct
        .mode_act(crate::view::Act::StepBack, crate::modes::By::Person)
        .unwrap();
    construct.pose = construct.glide.take().expect("the step back").to;
    assert!(
        construct.pane_beside(),
        "the pane stands at {:?}, the cube at {centre:?}",
        construct.panes[0].at
    );
}

/// co-80c (r10), co-79: stood back by Alt+Escape or the hint `Step back`
/// out of the pane of a window pulled out of face 0, and turned to face
/// 1: the window of the pane is on no face, so the bar still names
/// `Super Alt 2` for it, and the key puts it in the face at the front.
#[test]
fn stood_back_out_of_a_pane_and_turned_the_bar_names_the_put_in_key() {
    for by_hint in [false, true] {
        let (mut construct, core, _lines) = super::with_hint_bar("put-in-gliding-in");
        the_pane_window(&mut construct, &core);
        let host = construct.cube.as_mut().unwrap();
        host.program = "xp".into();
        assert!(host.act(crate::view::Act::StepIn, std::time::Instant::now()));
        host.step = None;
        construct.fly_in(0).unwrap();
        if by_hint {
            construct.step_out().unwrap();
        } else {
            construct
                .mode_act(crate::view::Act::StepBack, crate::modes::By::Person)
                .unwrap();
        }
        construct.glide = None;
        construct.cube.as_mut().unwrap().step = None;
        construct
            .mode_act(crate::view::Act::Turn(1), crate::modes::By::Person)
            .unwrap();
        let host = construct.cube.as_mut().unwrap();
        host.step = None;
        assert_eq!(host.front_face().0, 1, "the cube turned to face 1");
        assert_eq!(
            construct.put_window().as_deref(),
            Some("s1"),
            "by hint {by_hint}"
        );
        construct.draw_hints().unwrap();
        assert!(
            has(&core.model(), "construct-hint-put-in"),
            "the bar names the way into the face (by hint {by_hint})"
        );
    }
}

/// co-80c (r10), rpc2-2: the key sheet opened by a click while the camera
/// still glides into the pane of a pulled window keeps the keyboard when
/// the flight ends, so Escape reaches the sheet and not the window; the
/// close gives the window of the pane the keyboard.
#[test]
fn the_key_sheet_opened_while_gliding_into_a_pane_keeps_the_keyboard() {
    let (mut construct, core, _lines) = super::with_hint_bar("sheet-gliding-in");
    the_pane_window(&mut construct, &core);
    let host = construct.cube.as_mut().unwrap();
    assert!(host.act(crate::view::Act::StepIn, std::time::Instant::now()));
    host.step = None;
    construct.fly_in(0).unwrap();
    construct.toggle_help().unwrap();
    assert!(construct.help, "the sheet shows");
    let flight = crate::camera::take_flight(&mut construct.glide).unwrap();
    construct.snap(flight).unwrap();
    let last = || core.model().lock().unwrap().focuses.last().cloned();
    assert_ne!(
        last(),
        Some(Some("s1".into())),
        "the end of the flight keeps the keyboard with the sheet"
    );
    construct.toggle_help().unwrap();
    assert_eq!(
        last(),
        Some(Some("s1".into())),
        "the close gives the window the keyboard"
    );
}

/// rcrr10-2 (review r10): stood back with the window just pulled out of
/// face 0 into a pane, the give key puts it back, so the bar tells
/// `Put back`. After a turn to face 1 the key puts the window on face 1,
/// where it never was: the bar tells `Into face`, and `Put back` again
/// once face 0 is at the front.
#[test]
fn put_back_is_told_only_while_its_face_is_at_the_front() {
    let (mut construct, core, _lines) = super::with_hint_bar("put-back-face");
    construct.cube.as_mut().unwrap().program = "xp".into();
    construct.core_focus = Some("s1".into());
    construct.moved_by_hand("s1", crate::pull::Back::Put);
    let word = |construct: &mut crate::Construct| {
        construct.draw_hints().unwrap();
        super::drop_tests::word_of(&core, "construct-hints-put-in-word")
    };
    assert_eq!(word(&mut construct).as_deref(), Some("Put back"), "face 0");
    construct.cube.as_mut().unwrap().front = 1;
    assert_eq!(
        word(&mut construct).as_deref(),
        Some("Into face"),
        "after the turn to face 1 the key puts the window on a face it never was on"
    );
    construct.cube.as_mut().unwrap().front = 0;
    assert_eq!(
        word(&mut construct).as_deref(),
        Some("Put back"),
        "back on face 0"
    );
}

/// rcrr10-3 (review r10): a window that opened out of sight
/// (`opened_aside`) and that the person flies into within its 3 s keeps
/// the keyboard when the core focuses it: the fly-in is a deliberate act,
/// and the window it ends in is in sight.
#[test]
fn a_fly_into_a_window_opened_aside_keeps_its_focus() {
    let (mut construct, core, _lines) = in_a_face_beside_a_pane("aside-fly-in", true);
    construct.opened_aside = Some(("s1".into(), std::time::Instant::now()));
    construct.fly_in(0).unwrap();
    if let Some(flown) = crate::camera::take_flight(&mut construct.glide) {
        construct.snap(flown).unwrap();
    }
    core.model().lock().unwrap().focuses.clear();
    core.model().lock().unwrap().scene.set_focused(Some("s1"));
    chora_kit::runtime::Plugin::event(&mut construct, focus_changed(Some("s1"))).unwrap();
    let given = core.model().lock().unwrap().focuses.clone();
    assert!(
        !given.contains(&Some("s2".into())),
        "the window flown into lost the keyboard to the face window out of sight: {given:?}"
    );
}

/// The place of a manager pane right of the cube and far enough behind it
/// that the straight line from the camera to the front of the pane grazes
/// the cube, at 0.8 of its reach from the centre: the flight of the take
/// was about 7 focal lengths long and passed the corner of the cube.
fn a_pane_behind_the_cube(
    construct: &mut crate::Construct,
    centre: [f64; 2],
    reach: f64,
) -> [f64; 2] {
    let (focal, size) = (construct.lens.focal, [construct.lens.w, construct.lens.h]);
    let beside = reach + size[0] / 2.0;
    let behind = ((centre[1] * beside / (0.8 * reach)).powi(2) - beside * beside).sqrt();
    let at = [centre[0] + beside, behind + focal];
    construct.panes.clear();
    construct.panes.push(crate::Pane {
        name: "xp".into(),
        source: "xp-output".into(),
        content: crate::Content::Manager {
            manager: "xp".into(),
        },
        at,
        yaw: 0.0,
        size,
        taken: false,
        attached: false,
        placed: true,
    });
    at
}

/// Steps the glide of `construct` in frames of 33.3 ms from `ms` on, and
/// asserts after each that the camera is at least `reach` from `centre`
/// and that the pane at `at` changes by at most a factor of 1.25. The
/// corners of the cube reach 1.41 times its faces, so the camera keeps 1.5
/// reach away: nearer, the cube fills the picture for a frame.
fn steps_evenly(
    construct: &mut crate::Construct,
    (centre, reach, at): ([f64; 2], f64, [f64; 2]),
    ms: &mut f64,
    what: &str,
) {
    let distance = |pose: &crate::Pose| (pose.x - at[0]).hypot(pose.z - at[1]);
    let mut last = distance(&construct.pose);
    let mut frames = 0;
    while construct.glide.is_some() {
        *ms += 33.3;
        chora_kit::clock::set(Some(*ms));
        construct.step_glide().unwrap();
        frames += 1;
        let pose = construct.pose;
        let cube = (pose.x - centre[0]).hypot(pose.z - centre[1]);
        assert!(
            cube >= reach * 1.5,
            "{what}, frame {frames}: {cube:.0} from the cube"
        );
        let now = distance(&pose);
        let factor = (last / now).max(now / last);
        assert!(
            factor <= 1.25,
            "{what}, frame {frames}: the pane changes by {factor:.2} ({last:.0} to {now:.0})"
        );
        last = now;
    }
    assert!(frames > 5, "{what}: {frames} frames");
}

/// co-95 (beat0-take, flight tiling.in and tiling.out of the take): a
/// flight between the stood back cube and a manager pane right of it is
/// even. The camera never comes nearer to the cube than its reach (the
/// straight line passed the corner of the cube, which filled the picture
/// for one frame), and the pane in the picture changes by at most a
/// factor of 1.25 from one frame to the next (the line was linear in the
/// distance, the picture is 1/distance: a jump of 40 in the first frames
/// of a fly-out). Frames of 33.3 ms on a stepped clock, in and out.
#[test]
fn a_flight_between_the_stood_back_cube_and_a_pane_is_even() {
    let (mut construct, _core, _lines) = super::with_hint_bar("reach-flight-even");
    let (centre, reach) = {
        let host = construct.cube.as_ref().unwrap();
        (host.centre(), host.shape.reach())
    };
    let at = a_pane_behind_the_cube(&mut construct, centre, reach);
    let (from, to) = (
        [construct.pose.x, construct.pose.z],
        [at[0], at[1] - construct.lens.focal],
    );
    let line = |s: f64| {
        [
            from[0] + (to[0] - from[0]) * s,
            from[1] + (to[1] - from[1]) * s,
        ]
    };
    let near = (0..=100)
        .map(|n| f64::from(n) / 100.0)
        .map(|s| (line(s)[0] - centre[0]).hypot(line(s)[1] - centre[1]))
        .fold(f64::MAX, f64::min);
    assert!(near < reach, "the straight line passes the cube: {near}");
    let mut ms = 0.0;
    chora_kit::clock::set(Some(ms));
    construct.fly_in_for(0, 700.0).unwrap();
    steps_evenly(&mut construct, (centre, reach, at), &mut ms, "fly-in");
    assert!(construct.in_pane(), "the camera is in the pane");
    construct.fly_out().unwrap();
    steps_evenly(&mut construct, (centre, reach, at), &mut ms, "fly-out");
    chora_kit::clock::set(None);
}
