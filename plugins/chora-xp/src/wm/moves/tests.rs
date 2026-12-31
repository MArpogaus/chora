use super::super::{
    tests::wm_on_fake_core,
    tests_moved::{fake_output, wire},
    *,
};

/// A window that draws its own frame, as Firefox does.
fn own_frame(wm: &mut Wm, surface: &str, pos: [i32; 2], size: [i32; 2]) {
    let mut win = Window::new(surface, Some("firefox".into()), Some(surface));
    (win.pos, win.size, win.shown, win.framed) = (pos, Some(size), true, false);
    wm.windows.push(win);
}

/// The press or the release of the binding `move`, as the core sends it.
fn button(state: &str, at: [f64; 2], surface: Option<&str>) -> Event {
    let mut event = json!({"event": "input.button", "binding": "move", "state": state,
        "position": at, "output": "X", "local": at});
    if let Some(surface) = surface {
        event["surface"] = json!(surface);
    }
    wire(event)
}

fn moved(at: [f64; 2]) -> Event {
    wire(
        json!({"event": "input.moved", "binding": "move", "position": at,
        "output": "X", "local": at}),
    )
}

#[test]
fn xp_grabs_the_moves_that_its_windows_ask_for() {
    let (wm, methods) = wm_on_fake_core("move-grab");
    assert!(wm.rt.action("move").is_some());
    let methods = methods.lock().unwrap();
    assert!(methods.iter().any(|m| m.starts_with("input.grab")));
}

/// The title bar of Firefox moves its window, which has the focus then,
/// and the window stays where the button goes up.
#[test]
fn a_window_moves_by_the_title_bar_that_it_draws() {
    let (mut wm, _methods) = wm_on_fake_core("move-own");
    own_frame(&mut wm, "s1", [100, 100], [600, 400]);
    own_frame(&mut wm, "s2", [300, 300], [600, 400]);
    wm.event(button("pressed", [150.0, 110.0], Some("s1")))
        .unwrap();
    assert_eq!(wm.focused.as_deref(), Some("s1"));
    wm.event(moved([250.0, 160.0])).unwrap();
    let pos = |wm: &Wm| wm.windows[wm.index("s1").unwrap()].pos;
    assert_eq!(pos(&wm), [200, 150]);
    wm.event(button("released", [260.0, 160.0], None)).unwrap();
    wm.event(moved([500.0, 500.0])).unwrap();
    assert_eq!(pos(&wm), [200, 150], "the button is up");
}

/// Pulled off the top, a maximized window has its old size again and the
/// pointer stays at the same part of its title bar.
#[test]
fn a_maximized_window_is_pulled_off_by_its_title_bar() {
    let (mut wm, _methods) = wm_on_fake_core("move-maximized");
    own_frame(&mut wm, "s1", [100, 100], [640, 400]);
    wm.toggle_maximize("s1");
    let commands = wm.client_drag(Some("s1"), PressState::Pressed, [960.0, 10.0], None);
    let asked = |c: &Command| matches!(c, Command::Configure { size: Some([640, 400]), states, .. } if states.len() == 1);
    assert!(commands.iter().any(asked), "{commands:?}");
    wm.event(moved([960.0, 60.0])).unwrap();
    assert_eq!(wm.windows[0].rect(), [480, 50, 640, 400]);
}

/// A program that was never smaller chooses its size while the pointer
/// holds it or after a quick drag, as Firefox: it does not jump to the
/// place of a new window.
#[test]
fn a_window_that_takes_its_size_during_the_drag_stays_under_the_pointer() {
    let (mut wm, _methods) = wm_on_fake_core("move-chooses");
    own_frame(&mut wm, "s1", [0, 0], [1280, 770]);
    wm.windows[0].restore = Some([0, 0, 0, 0]);
    wm.client_drag(Some("s1"), PressState::Pressed, [640.0, 10.0], None);
    wm.event(moved([700.0, 200.0])).unwrap();
    wm.event(button("released", [700.0, 200.0], None)).unwrap();
    let pos = wm.windows[0].pos;
    wm.resized("s1", [700, 500]);
    assert_eq!(wm.windows[0].pos, pos);
}

/// The full screen has no title bar to pull.
#[test]
fn a_window_on_the_full_screen_stays() {
    let (mut wm, _methods) = wm_on_fake_core("move-full");
    own_frame(&mut wm, "s1", [100, 100], [640, 400]);
    wm.request("s1", SurfaceRequest::Fullscreen);
    wm.client_drag(Some("s1"), PressState::Pressed, [640.0, 10.0], None);
    wm.event(moved([700.0, 200.0])).unwrap();
    assert_eq!(wm.windows[0].rect(), [0, 0, 1280, 800]);
}

/// A window that comes with its drag from another window manager: the
/// pointer holds the point that the giver names.
#[test]
fn a_drag_goes_on_that_another_window_manager_gave() {
    let (mut wm, _methods) = wm_on_fake_core("move-given");
    let mut far = fake_output();
    (far.name, far.position) = ("Y".into(), [1280, 0]);
    far.work_area = [1280, 0, 1280, 800];
    far.default_work_area = far.work_area;
    wm.output_changed(&far);
    own_frame(&mut wm, "s1", [100, 100], [640, 400]);
    let grab = chora_scene::GivenGrab {
        point: [40.0, 10.0],
        velocity: [0.0; 2],
        wobble: None,
    };
    wm.client_drag(Some("s1"), PressState::Pressed, [1400.0, 300.0], Some(grab));
    assert_eq!(wm.windows[0].pos, [1360, 290]);
    wm.event(moved([1500.0, 320.0])).unwrap();
    assert_eq!(wm.windows[0].pos, [1460, 310]);
}

/// A second output `Y` right of the first one, 1280 pixels away and smaller.
fn with_a_smaller_output(wm: &mut Wm) {
    let mut far = fake_output();
    (far.name, far.position, far.size) = ("Y".into(), [1280, 0], [800, 600]);
    far.work_area = [1280, 0, 800, 600];
    far.default_work_area = far.work_area;
    wm.output_changed(&far);
}

/// A window that a drag took to another screen is where the person works:
/// the next program opens there, though the pointer entered no new node.
#[test]
fn the_next_window_opens_on_the_screen_of_the_last_drop() {
    let (mut wm, _methods) = wm_on_fake_core("move-next");
    with_a_smaller_output(&mut wm);
    own_frame(&mut wm, "s1", [100, 100], [300, 200]);
    assert_eq!(wm.home()[0], 0);
    wm.client_drag(Some("s1"), PressState::Pressed, [150.0, 110.0], None);
    wm.event(moved([1500.0, 200.0])).unwrap();
    wm.event(button("released", [1500.0, 200.0], None)).unwrap();
    assert_eq!(wm.home()[0], 1280);
}

/// A maximized window that a drag takes to a smaller screen is no larger
/// than that screen; on its own screen it has its size of before.
#[test]
fn a_maximized_window_fits_the_smaller_screen_that_it_is_dragged_to() {
    let (mut wm, _methods) = wm_on_fake_core("move-smaller");
    with_a_smaller_output(&mut wm);
    let mut drop_at = |x: f64| {
        wm.windows.clear();
        own_frame(&mut wm, "s1", [10, 10], [1200, 700]);
        wm.toggle_maximize("s1");
        wm.client_drag(Some("s1"), PressState::Pressed, [640.0, 10.0], None);
        wm.event(moved([x, 60.0])).unwrap();
        wm.event(button("released", [x, 60.0], None)).unwrap();
        wm.windows[0].rect()
    };
    assert_eq!(drop_at(660.0)[2..], [1200, 700]);
    let area = [1280, 0, 800, 600];
    let frame = drop_at(1600.0);
    assert_eq!(crate::window::inside(frame, area), frame, "in {area:?}");
}
