//! Tests of the timers, the effects and the start of mc on the fake core:
//! the reading of the volume, the clock, a parked surface, the write
//! animation without a batch, the grabs, and a start after a restart.

use chora_kit::{runtime::Plugin as _, testing::FakeCore};

use crate::{CLOCK, Mc, PARKED, Shaders, VOLUME, testing};

/// mc on a fake core that selects by any selector, as the core does.
fn selecting(dir: &str) -> (Mc, chora_kit::testing::Model, FakeCore) {
    let core = FakeCore::start().selecting();
    let mc = testing::mc_on(&core, dir, [1280, 800]);
    (mc, core.model(), core)
}

/// The volume tick counts each tick and asks the worker for a reading on
/// the first one; what the worker answers is not fixed here, so the test
/// asserts the count only.
#[test]
fn the_volume_tick_counts_each_tick() {
    let (mut mc, _model) = testing::mc("lifecycle-volume", [1280, 800]);
    mc.volume_tick().unwrap();
    mc.volume_tick().unwrap();
    assert_eq!(mc.volume_ticks, 2, "each tick is counted");
}

/// The clock timer shows the date of the clocks of the settings, and
/// stays quiet for the clocks it has not got.
#[test]
fn the_clock_timer_takes_the_clocks_and_renders_them() {
    let (mut mc, _model) = testing::mc("lifecycle-clock", [1280, 800]);
    mc.timer(CLOCK).unwrap();
    let clocks = mc.clocks.len();
    let wanted = mc
        .settings
        .value
        .contents
        .values()
        .filter(|c| c.kind == crate::Kind::Clock)
        .count();
    assert_eq!(clocks, wanted, "one date for each clock of the settings");
}

/// The parked timer fits every surface that waits for its fit, and the
/// fit takes the surface out of the waiting list.
#[test]
fn the_parked_timer_takes_the_waiting_surfaces_out_of_the_list() {
    let (mut mc, _model) = testing::mc("lifecycle-parked", [1280, 800]);
    mc.fitting
        .insert("s9".into(), ("agenda".into(), [640, 400]));
    mc.timer(PARKED).unwrap();
    assert!(
        !mc.fitting.contains_key("s9"),
        "the parked surface was fitted"
    );
}

/// A timer of a node that mc does not time ends the write animation of a
/// panel only when mc wrote it: a node without a batch changes nothing.
#[test]
fn an_animation_end_without_a_write_batch_changes_nothing() {
    let (mut mc, _model) = testing::mc("lifecycle-written", [1280, 800]);
    mc.written("mc-s-agenda-panels-nothing").unwrap();
    assert!(mc.writing.is_empty(), "no batch was written");
}

/// The watchdog of the core drops the effects once: the plugin then
/// shows its panels plain, and the shaders are off until a settings change.
#[test]
fn the_dropped_effects_leave_the_panels_plain() {
    let (mut mc, _model) = testing::mc("lifecycle-dropped", [1280, 800]);
    mc.shaders = Shaders::On;
    mc.effects_dropped().unwrap();
    assert!(
        matches!(mc.shaders, Shaders::Dropped),
        "the shaders are off after the drop"
    );
    assert!(mc.writing.is_empty(), "no write batch is left");
}

/// The claimed grabs wait for a window manager: a plugin that does not
/// manage windows grabs none of them and keeps its built nodes.
#[test]
fn a_plugin_that_manages_no_windows_grabs_no_claimed_binding() {
    let (mut mc, model) = testing::mc("lifecycle-claimed", [1280, 800]);
    assert!(!mc.manage_windows, "mc runs as a plugin of the default");
    mc.grab_claimed().unwrap();
    assert!(mc.built, "the build is kept");
    assert!(
        crate::testing::has(&model, "mc-s-agenda-chapter-head-hit")
            || crate::testing::has(&model, VOLUME),
        "the nodes of the build are still there"
    );
}

/// Grabbing all bindings after the build also asks for the claimed ones,
/// which a plugin that manages no windows leaves out.
#[test]
fn grabbing_all_after_the_build_keeps_the_plugin_running() {
    let (mut mc, _model) = testing::mc("lifecycle-grab-all", [1280, 800]);
    assert!(mc.built, "the build ran");
    mc.grab_all().unwrap();
    assert!(mc.built, "the build is kept by the grabs");
}

/// A start after a restart rebuilds the scene and shows a default scene
/// of the settings, as the core keeps no scene of mc over a restart.
#[test]
fn a_start_after_a_restart_shows_a_scene_of_its_own() {
    let (mut mc, _model, _core) = selecting("lifecycle-start");
    mc.start(Vec::new()).unwrap();
    assert!(mc.current.is_some(), "a scene is shown after the start");
    assert!(
        mc.scenes.contains_key(mc.current.as_deref().unwrap()),
        "the shown scene is one that mc built"
    );
}

/// mc as a window manager on a fake core with an output, its terminal
/// scene showing the window `s1` of the app with the pid of this test, as
/// after `launch_scene`.
fn with_terminal(dir: &str) -> (Mc, FakeCore) {
    let core = FakeCore::start().selecting();
    core.outputs(serde_json::json!([chora_kit::testing::output("test")]));
    let mut mc = testing::unbuilt_on(&core, dir, [800, 600]);
    mc.manage_windows = true;
    mc.build().unwrap();
    let pid = Some(std::process::id());
    mc.pids.insert("terminal".into(), pid);
    mc.launched.push(("terminal".into(), pid));
    chora_kit::testing::surface(&core.model(), "s1");
    mc.starting
        .insert("t1".into(), crate::Target::Scene("terminal".into()));
    assert!(mc.adopt("s1", Some("foot"), Some("t1"), true).unwrap());
    (mc, core)
}

/// A second mc on the core of the first, as keep.sh starts it after the
/// first ended; `start` builds it.
fn restarted(core: &FakeCore, dir: &str) -> Mc {
    let mut mc = testing::unbuilt_on(core, dir, [800, 600]);
    mc.manage_windows = true;
    mc
}

/// rmsr1-1: the terminal that mc started for its scene stays the window
/// of that scene over a restart of mc. The core detaches the windows of
/// a client that goes (D55); with no other window manager, the terminal
/// waits free. Before, the new mc took it into a scene `probe` of its own,
/// and the next show of the terminal scene started a second app.
#[test]
fn a_restart_gives_a_scene_back_the_window_it_started() {
    let (first, core) = with_terminal("restart-terminal");
    drop(first);
    chora_kit::testing::detach(&core.model(), "s1");
    let mut mc = restarted(&core, "restart-terminal");
    mc.start(Vec::new()).unwrap();
    assert_eq!(
        mc.windows.get("terminal").map(String::as_str),
        Some("s1"),
        "the terminal scene has its window back: {:?}",
        mc.windows
    );
    let log = core.record(|method, _| (method == "activation.token").then(String::new));
    mc.show("terminal", true).unwrap();
    assert!(log.lock().unwrap().is_empty(), "no second terminal starts");
}

/// rmsr1-1: when another window manager took the terminal as the first
/// mc went (D55, tiling in the kept core of W11), the app still runs: a
/// show of the terminal scene after the restart starts no second one,
/// as no show started one before the restart. A rebuild before it, as
/// the settings changes of W11 make, keeps what the group notes.
#[test]
fn a_restart_starts_no_second_app_while_the_first_runs() {
    let (mut first, core) = with_terminal("restart-running");
    first.build().unwrap();
    drop(first);
    core.model().lock().unwrap().scene.remove_surface("s1");
    let mut mc = restarted(&core, "restart-running");
    mc.start(Vec::new()).unwrap();
    let log = core.record(|method, _| (method == "activation.token").then(String::new));
    mc.show("terminal", true).unwrap();
    assert!(
        log.lock().unwrap().is_empty(),
        "the app of the scene runs: no second start"
    );
}

/// mc-60 (rpx1-8): a Super chord that mc binds to nothing is grabbed, so
/// no window page gets it; the chords that mc binds keep their action and
/// another modifier is left to the programs.
#[test]
fn an_unbound_super_chord_is_grabbed_and_a_bound_one_keeps_its_action() {
    let (mut mc, _model) = testing::mc("lifecycle-swallow", [1280, 800]);
    mc.rt.start_grabs();
    mc.grab_all().unwrap();
    mc.rt.end_grabs().unwrap();
    for chord in ["Super+x", "Super+k", "Super+m", "Super+q", "Shift+Super+x"] {
        assert!(
            mc.rt.action(chord).is_some(),
            "mc-60: {chord} is free, so it types into a window page"
        );
    }
    assert!(
        matches!(
            mc.rt.action("Super+space"),
            Some(chora_kit::actions::Action::System(
                chora_kit::actions::System::Run(_)
            ))
        ),
        "Super+space keeps its action"
    );
    assert_eq!(
        mc.rt.action("Super+Right"),
        Some(&chora_kit::actions::Action::Look(
            crate::config::Look::NextScene
        )),
        "Super+Right keeps its action"
    );
    assert!(
        matches!(
            mc.rt.action("Super+n"),
            Some(chora_kit::actions::Action::Look(
                crate::config::Look::Toggle(_)
            ))
        ),
        "Super+n keeps its action"
    );
    assert!(mc.rt.action("Alt+q").is_none(), "another modifier is left");
}

/// A pid that names no process: a child of this test that ended and was
/// reaped.
fn ended_pid() -> u32 {
    let mut child = std::process::Command::new("true").spawn().unwrap();
    let pid = child.id();
    child.wait().unwrap();
    pid
}

/// rmsr2-1 (a): the user closed the window of the terminal scene and its
/// app ended; after a restart of mc a show of the terminal scene starts its
/// app, as it would before the restart. Before, the closed window still
/// counted as one that waits for its scene, and the scene showed empty. The
/// restart itself shows the page that showed, not the default scene, and
/// starts no app that nobody asked for.
#[test]
fn a_restart_starts_the_app_of_a_scene_whose_window_the_user_closed() {
    let (mut first, core) = with_terminal("restart-closed");
    first.pids.insert("terminal".into(), Some(ended_pid()));
    core.model().lock().unwrap().scene.remove_surface("s1");
    first.forget("s1").unwrap();
    drop(first);
    let mut mc = restarted(&core, "restart-closed");
    mc.settings.value.default_scene = "terminal".into();
    let log = core.record(|method, _| (method == "activation.token").then(String::new));
    mc.start(Vec::new()).unwrap();
    assert_eq!(mc.current.as_deref(), Some("agenda"), "as before");
    assert!(log.lock().unwrap().is_empty(), "nobody asked for it");
    mc.show("terminal", true).unwrap();
    assert!(
        !log.lock().unwrap().is_empty(),
        "the terminal scene starts its app"
    );
}

/// rmsr2-1 (b): the user closed the window of the terminal scene, and
/// the pid that its app had names another live process after the
/// restart (pid reuse; here this test). A show of the terminal scene
/// starts its app: the scene waits for no process that is not its app.
#[test]
fn a_restart_waits_for_no_process_that_took_the_pid_of_a_closed_app() {
    let (mut first, core) = with_terminal("restart-reused");
    core.model().lock().unwrap().scene.remove_surface("s1");
    first.forget("s1").unwrap();
    drop(first);
    let mut mc = restarted(&core, "restart-reused");
    mc.start(Vec::new()).unwrap();
    let log = core.record(|method, _| (method == "activation.token").then(String::new));
    mc.show("terminal", true).unwrap();
    assert!(
        !log.lock().unwrap().is_empty(),
        "the terminal scene starts its app again"
    );
}

/// rmsr2-1 (c): the app of the terminal scene ended while no mc ran, and
/// its pid names another live process at the restart (pid reuse; here
/// this test, noted with another start time). A show of the terminal
/// scene starts its app.
#[test]
fn a_restart_counts_a_reused_pid_as_an_ended_app() {
    let (mut first, core) = with_terminal("restart-pid-reused");
    let mut meta = first.app_notes("terminal");
    meta.insert("app.window".into(), "s1".into());
    meta.insert("app.pid".into(), std::process::id().to_string());
    meta.insert("app.start".into(), "1".into());
    let update = crate::Command::Update {
        id: crate::scene_id("terminal"),
        props: crate::PropsUpdate {
            meta: Some(meta),
            ..crate::PropsUpdate::default()
        },
    };
    first.apply(vec![update]).unwrap();
    drop(first);
    core.model().lock().unwrap().scene.remove_surface("s1");
    let mut mc = restarted(&core, "restart-pid-reused");
    mc.start(Vec::new()).unwrap();
    let log = core.record(|method, _| (method == "activation.token").then(String::new));
    mc.show("terminal", true).unwrap();
    assert!(
        !log.lock().unwrap().is_empty(),
        "the terminal scene starts its app: the pid is not its app"
    );
}

/// rmsr3-1: the app of the terminal scene runs at the restart of mc, its
/// window is gone, and the app ends after the restart. The restart looks
/// at its launched apps again (the timer of `mc-wait`), so a show of the
/// terminal scene starts the app, once; before, nothing timed the look,
/// the scene showed empty and started nothing. While the app runs, a
/// show starts no second one. The first mc has no timer that outlives it
/// (its animations end), so the only timer is the one that the restart sets.
#[test]
fn a_restored_app_that_ends_after_a_restart_starts_again_on_a_show() {
    let (mut first, core) = with_terminal("restart-ends");
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    first.pids.insert("terminal".into(), Some(child.id()));
    let meta = first.app_meta("terminal");
    first.apply(vec![meta]).unwrap();
    drop(first);
    let _ = core.model().lock().unwrap().scene.advance(100_000.0);
    core.model().lock().unwrap().scene.remove_surface("s1");
    let mut mc = restarted(&core, "restart-ends");
    mc.start(Vec::new()).unwrap();
    let log = core.record(|method, _| (method == "activation.token").then(String::new));
    mc.show("terminal", true).unwrap();
    assert!(
        log.lock().unwrap().is_empty(),
        "the app runs: a show starts no second one"
    );
    child.kill().unwrap();
    child.wait().unwrap();
    let done = core.model().lock().unwrap().scene.advance(1000.0);
    for id in done.iter().filter(|id| *id == crate::WAIT) {
        mc.timer(id).unwrap();
    }
    mc.show("terminal", true).unwrap();
    assert_eq!(
        log.lock().unwrap().len(),
        1,
        "the app ended: a show starts it once"
    );
}

/// What the core gives a text whose colour fades and that then moves: the
/// move ends the fade where it is, so it takes the last colour along.
#[test]
fn a_text_that_moves_while_the_theme_changes_ends_in_its_new_color() {
    use chora_scene::{Command, PropsUpdate};
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "moves-in-a-fade", [1280, 800]);
    mc.show("agenda", true).unwrap();
    let id = "mc-s-agenda-chapter-title";
    let accent = mc.settings.value.colors()["accent"];
    let log = core.record(move |method, params| {
        let mut commands = params["commands"].as_array()?.iter().rev();
        let last = commands.find(|c| c["update"]["id"] == id);
        (method == "scene.apply")
            .then(|| last.map(|c| c["update"]["props"]["color"].to_string()))?
    });
    let last_color = move || log.lock().unwrap().last().cloned();
    let update = |props| Command::Update {
        id: id.into(),
        props,
    };
    let step = || PropsUpdate {
        transform: Some(crate::translate(1.0, 2.0)),
        ..PropsUpdate::default()
    };
    assert!(mc.recolor().unwrap());
    mc.apply(vec![update(step())]).unwrap();
    assert_eq!(
        last_color(),
        Some(serde_json::json!(accent).to_string()),
        "a move"
    );
    let green = Some([0.0, 1.0, 0.0, 1.0]);
    let tint = PropsUpdate {
        color: green,
        ..step()
    };
    mc.try_apply(&[update(tint), update(step())]).unwrap();
    assert_eq!(last_color().as_deref(), Some("null"), "the color stands");
}

/// An open dialog filled its page after a restart of mc, as mc did not know
/// it for one any more.
#[test]
fn a_restart_knows_the_dialogs_again() {
    use chora_kit::testing::{created_by, created_child, surface};
    let (mut mc, core) = with_terminal("restart-dialog");
    for (id, event) in [
        ("s2", created_by("s2", "writer", None, None)),
        ("s3", created_child("s3", "s2")),
    ] {
        surface(&core.model(), id);
        chora_kit::runtime::Plugin::event(&mut mc, event).unwrap();
    }
    assert_eq!(mc.dialogs["s3"], "s2");
    drop(mc);
    for id in ["s1", "s2", "s3"] {
        chora_kit::testing::detach(&core.model(), id);
    }
    let mut again = restarted(&core, "restart-dialog-2");
    again.start(Vec::new()).unwrap();
    assert_eq!(again.dialogs.get("s3").map(String::as_str), Some("s2"));
    let page = again.windows.iter().find(|(_, s)| *s == "s3").unwrap().0;
    let title = again.dialog_title("s3");
    assert!(title.is_some() && again.scenes[page].chapter.title == title);
}

/// The window `id` activates itself, `asked` when the person clicked.
fn activates(mc: &mut Mc, id: &str, asked: bool) {
    mc.event(chora_scene::Event::SurfaceRequested {
        surface: id.into(),
        request: chora_scene::SurfaceRequest::Activate,
        output: None,
        asked,
    })
    .unwrap();
}

/// A link that the person clicks in a terminal opens a tab in the browser
/// on another page, and nothing showed it. mc turns to that page, with the
/// keyboard, but not for a program that comes by itself or while the hand
/// holds a window.
#[test]
fn a_clicked_link_turns_to_the_page_of_the_browser() {
    for (asked, holds, goes) in [
        (true, false, true),
        (false, false, false),
        (true, true, false),
    ] {
        let tag = format!("link-{asked}-{holds}");
        let (mut mc, model) = crate::testing::mc(&tag, [1280, 800]);
        for id in ["s1", "s2"] {
            chora_kit::testing::surface(&model, id);
            mc.event(chora_kit::testing::created(id, None)).unwrap();
        }
        let page = |mc: &Mc| mc.windows.get(mc.current.as_ref().unwrap()).cloned();
        assert_eq!(page(&mc).as_deref(), Some("s2"));
        mc.dragged = holds.then(|| "s2".to_owned());
        activates(&mut mc, "s1", asked);
        let there = if goes { "s1" } else { "s2" };
        assert_eq!(page(&mc).as_deref(), Some(there), "{tag}");
        let model = model.lock().unwrap();
        assert_eq!(model.scene.focused_surface(), Some(there), "{tag}");
    }
}

/// After a restart of mc the column had no word for the microphone and no
/// helper until the voice agent said something: nobody could mute it there.
#[test]
fn a_restart_asks_the_voice_agent_for_its_state() {
    let core = FakeCore::start().selecting();
    core.outputs(serde_json::json!([chora_kit::testing::output("test")]));
    let agents = serde_json::json!([{"name": "atlas", "state": "working", "task": "Tidy up"}]);
    let state = serde_json::json!({"state": "listening", "agents": agents,
        "muted": {"mic": false, "speaker": false}});
    core.answer_with("methods.call", state);
    let mut mc = restarted(&core, "restart-voice");
    mc.start(Vec::new()).unwrap();
    assert_eq!(mc.mic, crate::mic::Mic::On);
    let names: Vec<&str> = mc.agents.iter().map(|agent| agent.name.as_str()).collect();
    assert_eq!(names, ["atlas"]);
}
