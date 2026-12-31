use super::super::{
    tests::wm_on_fake_core,
    tests_moved::{fake_output, wire},
    *,
};
use chora_scene::ToplevelState;

/// A window of xp with a size, at a place of its desktop, and active.
fn placed(wm: &mut Wm, surface: &str, pos: [i32; 2], size: [i32; 2]) {
    let mut win = Window::new(surface, Some("probe".into()), Some(surface));
    (win.pos, win.size, win.shown) = (pos, Some(size), true);
    wm.windows.push(win);
    wm.focused = Some(surface.into());
}

/// The size and the states of the last configure of a window.
fn configured(commands: &[Command], id: &str) -> Option<(Option<[i32; 2]>, Vec<ToplevelState>)> {
    commands.iter().rev().find_map(|c| match c {
        Command::Configure {
            surface,
            size,
            states,
        } if surface == id => Some((*size, states.clone())),
        _ => None,
    })
}

/// Whether the last word of the commands about a node is that it shows.
fn shows(commands: &[Command], node: &str) -> Option<bool> {
    commands.iter().rev().find_map(|c| match c {
        Command::Update { id, props } if id == node => props.visible,
        _ => None,
    })
}

/// What `state.get` says of the only window.
fn told(wm: &Wm) -> Value {
    wm.state_value()["windows"][0].clone()
}

/// The full screen button of a video: the window fills the output, over
/// the place of the taskbar, without its frame, and the client hears it;
/// the end of it puts everything back.
#[test]
fn a_window_that_asks_for_the_full_screen_gets_the_whole_output() {
    let (mut wm, _methods) = wm_on_fake_core("full-asks");
    placed(&mut wm, "s1", [100, 100], [600, 400]);
    let before = told(&wm);
    let commands = wm.request("s1", SurfaceRequest::Fullscreen);
    let (size, states) = configured(&commands, "s1").expect("a configure");
    assert_eq!(size, Some([1280, 800]), "the size of the output");
    assert!(states.contains(&ToplevelState::Fullscreen), "{states:?}");
    let parts = ["xp-frame-s1", "xp-title-s1", "xp-grip0-s1"];
    let drawn = parts.map(|part| shows(&commands, part));
    assert_eq!(drawn, [Some(false); 3], "no frame and no edge");
    let full = told(&wm);
    assert_eq!(full["fullscreen"], true);
    assert_eq!(full["rect"], json!([0.0, 0.0, 1280.0, 800.0]));

    let commands = wm.request("s1", SurfaceRequest::Unfullscreen);
    let (size, states) = configured(&commands, "s1").expect("a configure");
    assert_eq!(size, Some([600, 400]), "its size of before");
    assert!(!states.contains(&ToplevelState::Fullscreen), "{states:?}");
    assert_eq!(shows(&commands, "xp-title-s1"), Some(true));
    assert_eq!(told(&wm), before);
}

/// A maximized browser that shows a video on the full screen is maximized
/// after it, and Restore finds its place of before.
#[test]
fn a_maximized_window_is_maximized_again_after_the_full_screen() {
    let (mut wm, _methods) = wm_on_fake_core("full-maximized");
    placed(&mut wm, "s1", [100, 100], [600, 400]);
    let normal = told(&wm);
    wm.request("s1", SurfaceRequest::Maximize);
    let maximized = told(&wm);
    wm.request("s1", SurfaceRequest::Fullscreen);
    assert_eq!(told(&wm)["rect"], json!([0.0, 0.0, 1280.0, 800.0]));
    let commands = wm.request("s1", SurfaceRequest::Unfullscreen);
    let (_, states) = configured(&commands, "s1").expect("a configure");
    assert!(states.contains(&ToplevelState::Maximized), "{states:?}");
    assert_eq!(told(&wm), maximized);
    wm.request("s1", SurfaceRequest::Unmaximize);
    assert_eq!(told(&wm), normal);
}

/// A focus change configures the window again, also after a client that
/// says its old size once more, with a new title, before it takes the new.
#[test]
fn a_window_on_the_full_screen_keeps_the_size_of_the_output() {
    let (mut wm, _methods) = wm_on_fake_core("full-focus");
    placed(&mut wm, "s1", [100, 100], [600, 400]);
    wm.request("s1", SurfaceRequest::Fullscreen);
    wm.resized("s1", [600, 400]);
    let commands = wm.focus(None);
    let (size, states) = configured(&commands, "s1").expect("a configure");
    assert_eq!(size, Some([1280, 800]));
    assert_eq!(states, [ToplevelState::Fullscreen]);
}

/// `foot --fullscreen`: the request comes before the first size.
#[test]
fn a_window_that_starts_on_the_full_screen_comes_back_beside_the_icons() {
    let (mut wm, _methods) = wm_on_fake_core("full-start");
    placed(&mut wm, "s1", [0, 0], [1, 1]);
    (wm.windows[0].size, wm.windows[0].shown) = (None, false);
    let commands = wm.request("s1", SurfaceRequest::Fullscreen);
    let (size, _) = configured(&commands, "s1").expect("a configure");
    assert_eq!(size, Some([1280, 800]));
    wm.resized("s1", [1280, 800]);
    assert_eq!(told(&wm)["rect"], json!([0.0, 0.0, 1280.0, 800.0]));
    let commands = wm.request("s1", SurfaceRequest::Unfullscreen);
    let (size, _) = configured(&commands, "s1").expect("a configure");
    assert_eq!(size, None, "the client chooses");
    wm.resized("s1", [600, 400]);
    let area = wm.work_area();
    let icons = wm.icon_strip(area);
    let [x, y] = wm.windows[0].pos;
    assert!(x >= icons && y > 0, "{x}, {y} right of {icons}");
}

/// A presentation names the second screen, before or after its window
/// shows: it fills that one, not the screen of the notes, and comes back
/// from there to its place, also a maximized one.
#[test]
fn the_full_screen_goes_to_the_output_that_the_program_names() {
    for (name, shown, maximized) in [
        ("full-named", true, false),
        ("full-named-first", false, false),
        ("full-named-max", true, true),
    ] {
        let (mut wm, _methods) = wm_on_fake_core(name);
        let mut second = fake_output();
        (second.name, second.position) = ("Y".into(), [1280, 0]);
        second.work_area = [1280, 0, 1280, 800];
        second.default_work_area = second.work_area;
        wm.output_changed(&second);
        placed(&mut wm, "s1", [100, 100], [600, 400]);
        if maximized {
            wm.request("s1", SurfaceRequest::Maximize);
        }
        if !shown {
            (wm.windows[0].size, wm.windows[0].shown) = (None, false);
        }
        let before = wm.windows[0].rect();
        for (output, x) in [("Y", 1280.0), ("X", 0.0), ("Y", 1280.0), ("Z", 1280.0)] {
            let asks = json!({"event": "surface.requested", "surface": "s1",
                "request": "fullscreen", "output": output});
            wm.handle(wire(asks)).unwrap();
            let rect = &told(&wm)["rect"];
            assert_eq!(*rect, json!([x, 0.0, 1280.0, 800.0]), "{name}: {output}");
        }
        wm.request("s1", SurfaceRequest::Unfullscreen);
        if shown {
            assert_eq!(wm.windows[0].rect(), before, "{name}");
        }
    }
}

/// What a person does over a window on the full screen.
type Act = fn(&mut Wm);

/// The taskbar is away while the window on the full screen is the top one
/// of its screen, and there for the start menu, for another window or a
/// dialog over it, and on every other screen.
#[test]
fn the_taskbar_is_away_under_the_full_screen_only() {
    let (mut wm, _methods) = wm_on_fake_core("full-taskbar");
    let mut second = fake_output();
    (second.name, second.position) = ("Y".into(), [1280, 0]);
    second.work_area = [1280, 0, 1280, 800];
    second.default_work_area = second.work_area;
    wm.output_changed(&second);
    placed(&mut wm, "s2", [200, 200], [300, 200]);
    placed(&mut wm, "s1", [100, 100], [600, 400]);
    let away = |wm: &mut Wm| -> Vec<bool> {
        let bars = serde_json::to_value(wm.bars()).unwrap();
        let bars = bars.as_array().unwrap().iter();
        bars.map(|bar| bar["covered"] == true).collect()
    };
    assert_eq!(away(&mut wm), [false, false]);
    wm.request("s1", SurfaceRequest::Fullscreen);
    assert_eq!(away(&mut wm), [true, false]);
    wm.press_start("X");
    assert_eq!(away(&mut wm), [false, false], "the start menu");
    wm.close_menu();
    assert_eq!(away(&mut wm), [true, false]);
    let over: [(&str, Act); 4] = [
        ("another window", |wm| drop(wm.activate("s2"))),
        ("a dialog", |wm| drop(wm.open_help(0, None))),
        ("minimized", |wm| drop(wm.minimize("s1"))),
        ("another desktop", |wm| drop(wm.show_desktop(1))),
    ];
    for (what, act) in over {
        act(&mut wm);
        assert_eq!(away(&mut wm), [false, false], "{what}");
        wm.activate("s1");
        assert_eq!(away(&mut wm), [true, false], "after {what}");
    }
}

/// The scale changes during a presentation: it fills the new size, and the
/// window is on the screen when it ends. So it is when its screen goes.
#[test]
fn the_full_screen_follows_its_output() {
    let (mut wm, _methods) = wm_on_fake_core("full-output");
    placed(&mut wm, "s1", [900, 500], [300, 200]);
    wm.request("s1", SurfaceRequest::Fullscreen);
    let mut small = fake_output();
    small.size = [640, 400];
    small.work_area = [0, 0, 640, 400];
    small.default_work_area = small.work_area;
    let commands = wm.output_changed(&small);
    let (size, states) = configured(&commands, "s1").expect("a configure");
    assert_eq!(size, Some([640, 400]));
    assert!(states.contains(&ToplevelState::Fullscreen), "{states:?}");

    let mut second = fake_output();
    (second.name, second.position) = ("Y".into(), [640, 0]);
    second.work_area = [640, 0, 1280, 800];
    second.default_work_area = second.work_area;
    wm.output_changed(&second);
    let commands = wm.output_removed("X");
    let (size, _) = configured(&commands, "s1").expect("a configure");
    assert_eq!(size, Some([1280, 800]));
    assert_eq!(told(&wm)["rect"], json!([640.0, 0.0, 1280.0, 800.0]));

    wm.request("s1", SurfaceRequest::Unfullscreen);
    let [x, y, w, h] = wm.windows[0].rect();
    assert!(
        x >= 640 && y >= 0 && x + w <= 1920 && y + h <= 770,
        "{x}, {y}"
    );
}

/// A window on the full screen that was maximized before: Restore after a
/// change of the scale still finds a place on the screen.
#[test]
fn restore_after_the_full_screen_is_on_the_smaller_output() {
    let (mut wm, _methods) = wm_on_fake_core("full-restore-place");
    placed(&mut wm, "s1", [900, 500], [300, 200]);
    wm.request("s1", SurfaceRequest::Maximize);
    wm.request("s1", SurfaceRequest::Fullscreen);
    let mut small = fake_output();
    (small.size, small.work_area) = ([640, 400], [0, 0, 640, 400]);
    small.default_work_area = small.work_area;
    wm.output_changed(&small);
    wm.request("s1", SurfaceRequest::Unfullscreen);
    wm.request("s1", SurfaceRequest::Unmaximize);
    let frame = wm.windows[0].rect();
    assert_eq!(window::inside(frame, wm.work_area()), frame);
}

/// A toolkit that goes from the full screen to maximized, or from both to
/// its normal size, says the one before it ends the other.
#[test]
fn a_maximize_during_the_full_screen_counts_after_it() {
    let (mut wm, _methods) = wm_on_fake_core("full-later");
    placed(&mut wm, "s1", [100, 100], [600, 400]);
    let normal = told(&wm);
    for (ask, maximized) in [
        (SurfaceRequest::Maximize, true),
        (SurfaceRequest::Unmaximize, false),
    ] {
        wm.request("s1", SurfaceRequest::Fullscreen);
        wm.request("s1", ask);
        assert_eq!(told(&wm)["rect"], json!([0.0, 0.0, 1280.0, 800.0]));
        wm.request("s1", SurfaceRequest::Unfullscreen);
        assert_eq!(told(&wm)["maximized"], maximized);
    }
    assert_eq!(told(&wm), normal);
}

/// The HUD host hears which screens a film covers, whoever has the keyboard:
/// at once when a window over it is minimized or dragged off, not when the
/// effect of that ended, once for each change, and again when it asks.
#[test]
fn the_hud_host_hears_which_screens_a_film_covers() {
    let core = chora_kit::testing::FakeCore::start();
    core.outputs(json!([fake_output()]));
    let mut wm = super::super::tests::wm_on_kit_core(&core, "full-tells");
    placed(&mut wm, "s1", [100, 100], [600, 400]);
    placed(&mut wm, "s2", [200, 200], [300, 200]);
    let model = core.model();
    let told = |wm: &mut Wm| -> Vec<Value> {
        model.lock().unwrap().emits.clear();
        wm.tell_parts();
        wm.tell_parts();
        let emits = std::mem::take(&mut model.lock().unwrap().emits);
        (emits.iter())
            .filter(|e| e["event"] == "look.view")
            .map(|e| e["data"]["covered"].clone())
            .collect()
    };
    wm.request("s1", SurfaceRequest::Fullscreen);
    wm.focused = None;
    wm.windows.sort_by_key(|w| w.surface.clone());
    assert_eq!(told(&mut wm), Vec::<Value>::new(), "a window over it");
    wm.minimize("s2");
    wm.focused = None;
    assert_eq!(told(&mut wm), [json!(["X"])], "the film alone");
    let ready = json!({"event": "assistant.ready", "client": "assistant", "data": {}});
    wm.event(wire(ready)).unwrap();
    assert_eq!(told(&mut wm), [json!(["X"])], "the host asks");
    wm.windows[1].minimized = false;
    assert_eq!(told(&mut wm), [json!([])], "a window over it again");
    wm.windows[1].pos = [3000, 0];
    wm.minimize("s1");
    assert_eq!(told(&mut wm), Vec::<Value>::new(), "the film is minimized");
}

/// A video over an open dialog of xp, seen again after another desktop,
/// and the dialog that a program opened over its own full screen: the
/// taskbar stays away.
#[test]
fn the_taskbar_stays_away_over_dialogs_below_and_of_the_window() {
    let (mut wm, _methods) = wm_on_fake_core("full-dialogs");
    wm.open_help(0, None);
    placed(&mut wm, "s1", [100, 100], [600, 400]);
    placed(&mut wm, "s2", [200, 200], [100, 100]);
    wm.windows[1].parent = Some("s1".into());
    wm.request("s1", SurfaceRequest::Fullscreen);
    assert!(wm.bars()[0].covered);
    wm.show_desktop(1);
    wm.open_date_dialog([0, 0, 1280, 770]);
    wm.show_desktop(0);
    assert!(wm.bars()[0].covered, "after another desktop");
}

/// Restore of the system menu ends the full screen, for a program that
/// hangs on it; the frame of a drag or a resize is not there.
#[test]
fn the_system_menu_restores_from_the_full_screen() {
    let (mut wm, _methods) = wm_on_fake_core("full-restore");
    placed(&mut wm, "s1", [100, 100], [600, 400]);
    wm.request("s1", SurfaceRequest::Fullscreen);
    assert!(wm.windows[0].edges([1.0, 300.0]).is_none(), "no edge");
    assert_eq!(wm.keep_title("s1"), []);
    wm.sys_window = Some("s1".into());
    wm.act_window(context::Sys::Restore);
    assert_eq!(told(&wm)["fullscreen"], false);
    assert_eq!(wm.windows[0].pos, [100, 100]);
}

/// Restart of xp keeps the full screen and the place that the window had
/// before.
#[test]
fn a_restart_keeps_the_place_from_before_the_full_screen() {
    let (mut wm, _methods) = wm_on_fake_core("full-restart");
    placed(&mut wm, "s1", [100, 100], [600, 400]);
    wm.request("s1", SurfaceRequest::Fullscreen);
    let kept = serde_json::to_string(&wm.keep_for_restart()).unwrap();
    assert!(kept.contains(r#"\"frame\":[100,100,"#), "{kept}");
    assert!(kept.contains(r#"\"fullscreen\":[0,0,1280,800]"#), "{kept}");
}

/// The person hears of it over the socket as well.
#[test]
fn the_event_of_the_core_reaches_the_window() {
    let (mut wm, _methods) = wm_on_fake_core("full-event");
    placed(&mut wm, "s1", [100, 100], [600, 400]);
    let asks = json!({"event": "surface.requested", "surface": "s1", "request": "fullscreen"});
    wm.event(wire(asks)).unwrap();
    assert_eq!(told(&wm)["fullscreen"], true);
}
