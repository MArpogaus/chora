//! Tests of the pointer of xp on the fake core of the kit: the presses on the
//! parts of windows, the taskbar and the desktop, the drags, the releases, and
//! the hand-over of a dragged window. A press and a release go through the
//! path of the pointer: the node and the point are those of the scene.

use super::super::*;
use super::super::{
    tests::{wm_on_fake_core, wm_on_kit_core},
    tests_moved::fake_output,
};
use crate::decoration::{Button, Frame};

/// A window of xp on the desktop that shows, as a client that mapped it.
fn own_window(wm: &mut Wm, surface: &str) {
    let mut win = crate::window::Window::new(surface, Some("probe".into()), Some(surface));
    win.shown = true;
    win.desktop = wm.desktop;
    wm.windows.push(win);
}

/// A window of xp at a place and a size, framed as a client draws it.
fn placed(wm: &mut Wm, surface: &str, pos: [i32; 2], size: [i32; 2]) {
    own_window(wm, surface);
    let win = wm.windows.last_mut().unwrap();
    win.pos = pos;
    win.size = Some(size);
    win.framed = true;
}

/// The point of the scene in the middle of a button of the window `surface`.
fn button_at(wm: &Wm, surface: &str, button: Button) -> [f64; 2] {
    let win = wm.windows.iter().find(|w| w.surface == surface).unwrap();
    let [bx, by, bw, bh] = win.frame().button(win.outer()[0], button);
    [
        f64::from(win.pos[0] + bx + bw / 2),
        f64::from(win.pos[1] + by + bh / 2),
    ]
}

/// A release on no claim keeps the dragged window with xp: the window
/// stays in the list, and its commands only move it back to the desktop.
#[test]
fn a_release_on_no_claim_keeps_the_window_with_xp() {
    let core = chora_kit::testing::FakeCore::start();
    let mut wm = wm_on_kit_core(&core, "pointer-hand-over");
    own_window(&mut wm, "s1");
    let commands = wm.hand_over("s1", [10.0, 10.0]);
    assert_eq!(wm.windows.len(), 1, "the window stays with xp");
    assert_eq!(wm.index("s1"), Some(0), "the window is still the first");
    for command in &commands {
        assert!(
            matches!(command, Command::Update { id, .. } if id == "s1"),
            "only the window moves back: {command:?}"
        );
    }
}

mod parts {
    use super::*;

    /// A press on the frame of a window activates it; a right press on the
    /// frame does nothing, and a press on a window that is gone is nothing.
    #[test]
    fn a_press_on_the_frame_activates_the_window_and_a_right_press_does_not() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-frame");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.press_decoration(&Part::Frame("s1".into()), LEFT_BUTTON, [150.0, 150.0]);
        assert_eq!(wm.focused.as_deref(), Some("s1"), "the frame activates s1");
        wm.press_decoration(&Part::Frame("s1".into()), RIGHT_BUTTON, [150.0, 150.0]);
        assert!(wm.drag.is_none(), "a right press starts no drag");
        wm.press_decoration(&Part::Frame("gone".into()), LEFT_BUTTON, [0.0, 0.0]);
        assert!(wm.drag.is_none(), "a window that is gone starts no drag");
    }

    /// A press on the icon of a title bar opens the system menu below the
    /// icon, and a second press on it closes the window, as on XP.
    #[test]
    fn the_icon_of_a_title_bar_opens_the_system_menu_and_a_double_click_closes() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-icon");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.windows[0].icon = Some("icon.png".into());
        let [ix, iy, iw, ih] = Frame::Window.icon();
        let at = [f64::from(100 + ix + iw / 2), f64::from(100 + iy + ih / 2)];
        wm.press_decoration(&Part::Title("s1".into()), LEFT_BUTTON, at);
        assert!(wm.context.is_some(), "the icon opens the system menu");
        wm.node_key("Escape");
        let closed = wm.press_icon_of("s1");
        assert!(
            closed
                .iter()
                .any(|c| matches!(c, Command::Close { surface } if surface == "s1")),
            "a double click on the icon closes s1: {closed:?}"
        );
    }

    /// A system menu of a window that is gone opens nothing; a title bar of a
    /// maximized window does not start a drag; a taskbar part that is not a
    /// start or a pager part of an output is nothing.
    #[test]
    fn a_part_of_nothing_or_of_a_maximized_window_does_nothing() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-nothing");
        assert_eq!(
            wm.system_below_icon("gone"),
            [] as [chora_scene::Command; 0]
        );
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.toggle_maximize("s1");
        assert_eq!(
            wm.press_title("s1", [150.0, 110.0]),
            [] as [chora_scene::Command; 0]
        );
        assert!(wm.drag.is_none(), "a maximized window is not dragged");
        assert_eq!(
            wm.press_taskbar(taskbar::Part::Start("nowhere".into())),
            [] as [chora_scene::Command; 0]
        );
        assert_eq!(
            wm.press_taskbar(taskbar::Part::Speaker("X".into())),
            [] as [chora_scene::Command; 0]
        );
    }

    /// The tray and the menu take their own presses: the tray a press on its
    /// speaker or clock.
    #[test]
    fn the_left_press_goes_to_the_part_it_is_on() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-left");
        assert_eq!(
            wm.press_left("xp-tray-X", [0.0, 0.0]),
            [] as [chora_scene::Command; 0]
        );
        wm.press_taskbar(taskbar::Part::Start("X".into()));
        assert!(wm.panel.menu.is_some(), "the start menu opens");
        wm.press_left("xp-menu-X", [0.0, 0.0]);
        assert!(wm.panel.menu.is_some(), "a press on the menu keeps it open");
    }

    /// The release of a button of a window acts when the pointer goes up on
    /// the same button, and a release of a button of a window that is gone
    /// does nothing.
    #[test]
    fn a_release_on_a_window_button_maximizes_it() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-button");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        let at = button_at(&wm, "s1", Button::Maximize);
        wm.press_decoration(
            &Part::Button("s1".into(), Button::Maximize),
            LEFT_BUTTON,
            at,
        );
        wm.released("xp-max-s1", at);
        assert!(wm.windows[0].maximized(), "the release maximizes s1");
        assert!(
            wm.release_button("gone", Button::Close, at).is_empty(),
            "a button of a window that is gone"
        );
    }

    /// The taskbar of a dialog that is dragged moves the dialog, and its
    /// release ends the drag without a click.
    #[test]
    fn a_dialog_dragged_by_its_title_moves_and_its_release_ends_it() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-dialog-drag");
        let area = screen::usable(wm.screens.first());
        wm.open_date_dialog(area);
        let i = wm
            .panels
            .iter()
            .position(|p| matches!(p, Panel::Clock(_)))
            .unwrap();
        let [cx, cy] = wm.panels[i].window_ref().point([0, 0]);
        let start = [f64::from(cx + 40), f64::from(cy - 10)];
        let title = format!("{}-title", wm.panels[i].window_ref().group());
        wm.pressed(&title, LEFT_BUTTON, start);
        wm.dragged([start[0] + 30.0, start[1] + 20.0]);
        let [moved_x, moved_y] = wm.panels[i].window_ref().point([0, 0]);
        assert_eq!([moved_x - cx, moved_y - cy], [30, 20], "the dialog follows");
        wm.released(&title, [start[0] + 30.0, start[1] + 20.0]);
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Clock(_))),
            "the drag ends and the dialog stays"
        );
    }

    /// A drag moves the window with xp; one that does not
    /// move changes nothing, and a window that is gone is not moved.
    #[test]
    fn a_drag_moves_the_window_only_when_it_moves() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-drag");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.press_node("xp-title-s1", LEFT_BUTTON, [150.0, 110.0]);
        assert!(wm.drag.is_some(), "the drag began");
        assert!(wm.dragged([150.0, 110.0]).is_empty(), "no move, no command");
        wm.dragged([200.0, 160.0]);
        assert_eq!(wm.windows[0].pos, [150, 150], "a kept drag moves in xp");
        wm.windows.clear();
        assert!(
            wm.dragged([250.0, 200.0]).is_empty(),
            "a window that is gone is not moved"
        );
    }

    /// Owner call 12-08: no drag-out of xp in use. A title drag that goes past the edge of its face
    /// stays in xp: the window follows the pointer to the edge and stops there (it does not vanish
    /// from the face and come back), is never given to the construct, and the drag goes on. The
    /// person flies out and pulls the window from the face of the cube instead.
    #[test]
    fn a_title_drag_past_the_edge_of_its_face_keeps_the_window_in_xp() {
        let (mut wm, methods) = wm_on_fake_core("pointer-drag-face");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        let mut face = crate::wm::tests_moved::fake_output();
        face.is_virtual = Some(true);
        face.owner = Some("construct".into());
        wm.screens = vec![Screen::new(&face, taskbar::HEIGHT)].into();
        wm.press_node("xp-title-s1", LEFT_BUTTON, [150.0, 110.0]);
        assert!(wm.drag.is_some(), "the drag began");
        let before = methods.lock().unwrap().len();
        let [x, _, w, _] = screen::usable(wm.screens.first());
        wm.dragged([f64::from(x + w - 1), 110.0]);
        wm.dragged([1500.0, 110.0]);
        assert!(wm.index("s1").is_some(), "s1 is still a window of xp");
        assert!(
            wm.drag.as_ref().is_some_and(|d| d.surface == "s1"),
            "the drag goes on in xp"
        );
        assert_eq!(
            wm.windows[0].pos,
            [100 + (x + w - 1 - 150), 100],
            "0:50 of the take: the window stops at the edge of its face and does not leave it, \
             the drag point stays on the last pixel of the face"
        );
        let calls = methods.lock().unwrap()[before..].to_vec();
        assert!(
            calls.is_empty(),
            "xp asked the core for nothing, it gave nothing: {calls:?}"
        );
    }

    /// 0:50 of the take, with the faces of a cube: a pointer that leaves
    /// the face of the drag onto another screen holds the window on the
    /// face it is dragged on, even when another face of xp is nearer to
    /// that point. It does not jump onto that face.
    #[test]
    fn a_title_drag_off_every_face_keeps_the_window_on_the_face_of_the_drag() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-drag-own-face");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        let mut face = crate::wm::tests_moved::fake_output();
        face.is_virtual = Some(true);
        face.owner = Some("construct".into());
        let mut other = face.clone();
        other.name = "Y".into();
        other.position = [1400, 0];
        other.work_area = [1400, 0, 1280, 800];
        other.default_work_area = other.work_area;
        wm.screens = [&face, &other]
            .map(|o| Screen::new(o, taskbar::HEIGHT))
            .to_vec()
            .into();
        wm.press_node("xp-title-s1", LEFT_BUTTON, [150.0, 110.0]);
        wm.dragged([600.0, 300.0]);
        wm.dragged([1350.0, 110.0]);
        let [x, y, w, h] = screen::area(wm.screens.first());
        let [wx, wy] = wm.windows[0].pos;
        assert!(
            wx >= x && wx < x + w && wy >= y && wy < y + h,
            "the window stays on the face of the drag, not on the nearer face beside it: {:?}",
            wm.windows[0].pos
        );
    }

    /// A screen and a screen `Y` right of it.
    fn two_screens() -> crate::screen::Screens {
        let first = crate::wm::tests_moved::fake_output();
        let mut second = first.clone();
        second.name = "Y".into();
        second.position = [1400, 0];
        second.work_area = [1400, 0, 1280, 800];
        second.default_work_area = second.work_area;
        [&first, &second]
            .map(|o| Screen::new(o, taskbar::HEIGHT))
            .to_vec()
            .into()
    }

    /// tests/gate-xp-faces.sh: a window dropped on the second output with
    /// its middle past the right edge jumped to the first output. It stays
    /// where it was dropped, on the output that shows most of it.
    #[test]
    fn a_window_dropped_over_the_edge_of_its_output_stays_there() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-drop-edge");
        placed(&mut wm, "s1", [100, 100], [700, 300]);
        wm.screens = two_screens();
        let title = "xp-title-s1";
        wm.press_node(title, LEFT_BUTTON, [150.0, 110.0]);
        wm.dragged([2500.0, 210.0]);
        wm.released(title, [2500.0, 210.0]);
        assert_eq!(wm.windows[0].pos, [2450, 200]);
        let shown = wm
            .screens
            .at(wm.windows[0].rect())
            .map(|b| b.output.clone());
        assert_eq!(shown.as_deref(), Some("Y"));
    }

    /// tests/gate-mc-handover.sh: the title bar pulled onto the screen of
    /// another manager. The window follows the pointer there, right of the
    /// screen of xp as well as under and over it, for a drop that gives it
    /// away.
    #[test]
    fn a_title_drag_goes_onto_the_screen_of_another_manager() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-drag-screen");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.press_node("xp-title-s1", LEFT_BUTTON, [150.0, 110.0]);
        for [x, y] in [[1900, 400], [600, 1200], [600, -400]] {
            wm.dragged([f64::from(x), f64::from(y)]);
            assert_eq!(wm.windows[0].pos, [x - 50, y - 10], "at {x}, {y}");
        }
    }

    /// A window that filled the second output before a restart of xp fills
    /// it after the restart, wherever the pointer is.
    #[test]
    fn a_maximized_window_comes_back_on_its_own_output() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-kept");
        own_window(&mut wm, "s1");
        wm.windows[0].shown = false;
        wm.screens = two_screens();
        let kept = json!({"frame": [1400, 0, 1280, 770], "desktop": 0, "z": 0, "opened": 0,
            "restore": [1500, 100, 300, 200], "minimized": false});
        let kept = serde_json::from_value(kept).unwrap();
        wm.kept.insert("s1".into(), kept);
        wm.resized("s1", [1280, 740]);
        assert_eq!(wm.windows[0].pos[0], 1400);
    }

    /// A browser that was maximized when it closed asks for it before its
    /// first size: it opens on the screen of the pointer, and Restore finds
    /// a place for it there, right of the icons, as for any new window.
    #[test]
    fn a_window_that_starts_maximized_opens_where_the_pointer_is() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-starts-maximized");
        wm.screens = two_screens();
        wm.pointer_output = Some("Y".into());
        own_window(&mut wm, "s1");
        wm.windows[0].shown = false;
        wm.request("s1", SurfaceRequest::Maximize);
        let size = wm.windows[0].size.expect("the size to take");
        wm.resized("s1", size);
        assert_eq!(wm.windows[0].rect(), [1400, 0, 1280, 770]);
        let commands = wm.request("s1", SurfaceRequest::Unmaximize);
        let drawn = |c: &Command| matches!(c, Command::Update { .. });
        assert!(!commands.iter().any(drawn), "no frame of one pixel");
        wm.pointer_output = Some("X".into());
        wm.resized("s1", [900, 600]);
        let area = [1400, 0, 1280, 770];
        let frame = wm.windows[0].rect();
        assert_eq!(crate::window::inside(frame, area), frame, "in {area:?}");
        let icons = wm.icon_strip(area);
        assert!(frame[0] > 1400 + icons && frame[1] > 0, "{frame:?}");
    }

    /// A dialog opens over the middle of the window that opened it, on the
    /// screen of that window, wherever the pointer is, and all of it shows.
    #[test]
    fn a_dialog_opens_in_the_middle_of_its_window() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-dialog");
        wm.screens = two_screens();
        wm.pointer_output = Some("X".into());
        own_window(&mut wm, "s1");
        own_window(&mut wm, "s2");
        wm.windows[1].parent = Some("s1".into());
        let mut opens = |parent: [i32; 4], size: [i32; 2]| {
            wm.windows[0].pos = [parent[0], parent[1]];
            wm.windows[0].size = Some([parent[2], parent[3]]);
            let outer = wm.windows[0].outer();
            wm.windows[1].shown = false;
            wm.windows[1].size = None;
            wm.resized("s2", size);
            let [x, y, w, h] = wm.windows[1].rect();
            [
                2 * x + w - 2 * parent[0] - outer[0],
                2 * y + h - 2 * parent[1] - outer[1],
                x,
                y,
            ]
        };
        let [dx, dy, ..] = opens([1700, 100, 600, 400], [300, 200]);
        assert!(dx.abs() <= 1 && dy.abs() <= 1, "{dx} {dy}");
        let [.., x, y] = opens([1400, 0, 200, 100], [700, 500]);
        assert_eq!([x, y], [1400, 0]);
    }

    /// A window that hangs over the left edge of an output is one of its
    /// windows: it moves to the output that is left when that one goes.
    #[test]
    fn a_window_over_the_left_edge_goes_with_its_output() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-left-edge");
        placed(&mut wm, "s1", [1350, 100], [700, 300]);
        wm.screens = two_screens();
        wm.output_removed("Y");
        assert!(wm.windows[0].pos[0] < 1280, "{:?}", wm.windows[0].pos);
    }

    /// A release off every output hands the window over, and with no window
    /// manager there the window stays with xp.
    #[test]
    fn a_release_outside_the_taskbars_keeps_a_window_without_a_claim() {
        let (mut wm, _methods) = wm_on_fake_core("pointer-release-outside");
        placed(&mut wm, "s1", [100, 100], [300, 200]);
        wm.press_node("xp-title-s1", LEFT_BUTTON, [150.0, 110.0]);
        wm.released("xp-title-s1", [5000.0, 5000.0]);
        assert!(wm.drag.is_none(), "the drag ends");
        assert_eq!(wm.windows.len(), 1, "s1 stays with xp");
    }

    /// The launch check, with nothing started, says nothing to the user.
    #[test]
    fn nothing_is_told_without_a_started_program() {
        let (mut wm, methods) = wm_on_fake_core("pointer-launches");
        let before = methods.lock().unwrap().len();
        wm.check_launches();
        assert_eq!(methods.lock().unwrap().len(), before, "nothing is sent");
    }
}

/// A terminal `s1` whose left border was dragged. It committed the next
/// smaller size of whole cells, not the one asked.
fn resized_terminal(tag: &str) -> Wm {
    let (mut wm, _methods) = wm_on_fake_core(tag);
    placed(&mut wm, "s1", [200, 100], [400, 300]);
    let from = wm.windows[0].rect();
    let edges = chora_kit::wm::resize::Edges {
        left: true,
        ..Default::default()
    };
    wm.start_resize("s1", edges, from, [200.0, 200.0]);
    wm.release_resize([150.0, 200.0]).expect("a resize");
    wm.resized("s1", [445, 300]);
    let [x, _, w, _] = wm.windows[0].rect();
    assert_eq!(x + w, from[0] + from[2], "the right border stays");
    wm
}

/// A commit after the terminal was moved does not pull it back to the place
/// of the resize.
#[test]
fn a_resized_terminal_stays_where_it_is_moved() {
    let mut wm = resized_terminal("resize-moved");
    wm.windows[0].pos = [600, 400];
    wm.resized("s1", [440, 300]);
    assert_eq!(wm.windows[0].pos, [600, 400]);
}

/// The commit of the maximized size does not place the terminal by the
/// resize before it.
#[test]
fn a_resized_terminal_maximizes_to_its_whole_area() {
    let mut wm = resized_terminal("resize-maximized");
    wm.toggle_maximize("s1");
    let at = wm.windows[0].pos;
    wm.resized("s1", [1280, 660]);
    assert_eq!(wm.windows[0].pos, at);
}

/// The core tells the pointer over a menu in the coordinates of its
/// output, so a row acts on a click on any screen, not only on the
/// one at the origin.
#[test]
fn a_menu_row_acts_on_a_click_on_a_second_screen() {
    for origin in [0, 1280] {
        let core = chora_kit::testing::FakeCore::start();
        let mut second = fake_output();
        second.name = "Y".into();
        second.position = [1280, 0];
        second.work_area[0] = 1280;
        second.default_work_area[0] = 1280;
        core.outputs(serde_json::json!([fake_output(), second]));
        core.respond(|method, _| (method == "scene.apply").then_some(serde_json::Value::Null));
        let mut wm = wm_on_kit_core(&core, "menu-second-screen");
        own_window(&mut wm, "s1");
        wm.open_system("s1", [origin + 150, 110]);
        let minimize = [170.0, 190.0];
        wm.pressed("xp-ctx-0-3", LEFT_BUTTON, minimize);
        wm.released("xp-ctx-0-3", minimize);
        assert!(wm.context.is_none(), "the menu at {origin} stays open");
        assert!(wm.windows[0].minimized, "Minimize at {origin} does nothing");
    }
}

/// A dialog of the desktop portal that has its size when it comes names its
/// window right after: it goes to the middle then, but not once the person
/// moved it.
#[test]
fn a_dialog_that_names_its_window_late_goes_to_the_middle() {
    let (mut wm, _methods) = wm_on_fake_core("dialog-names-later");
    own_window(&mut wm, "s1");
    own_window(&mut wm, "s2");
    let mut names = |moved: bool| {
        (wm.windows[0].pos, wm.windows[0].size) = ([600, 300], Some([600, 400]));
        (wm.windows[1].shown, wm.windows[1].size) = (false, None);
        wm.windows[1].parent = None;
        wm.resized("s2", [300, 200]);
        if moved {
            wm.windows[1].pos = [5, 7];
        }
        let commands = wm.reparent("s2", Some("s1".into()));
        let placed = |c: &Command| matches!(c, Command::Update { id, .. } if *id == decoration::group_id("s2"));
        assert_eq!(commands.iter().any(placed), !moved, "{commands:?}");
        let [x, _, w, _] = wm.windows[1].rect();
        let [ox, _, ow, _] = wm.windows[0].rect();
        (x, (2 * x + w - 2 * ox - ow).abs() <= 1)
    };
    assert!(names(false).1, "in the middle");
    assert_eq!(names(true), (5, false));
}

/// A dialog of the desktop portal names its window after it came, together
/// with its first size.
#[test]
fn a_dialog_that_names_its_window_with_its_size_opens_in_the_middle() {
    let (mut wm, _methods) = wm_on_fake_core("dialog-names-late");
    own_window(&mut wm, "s1");
    own_window(&mut wm, "s2");
    (wm.windows[0].pos, wm.windows[0].size) = ([600, 300], Some([600, 400]));
    (wm.windows[1].shown, wm.windows[1].size) = (false, None);
    let changed = serde_json::json!({"event": "surface.changed", "surface": "s2",
        "size": [300, 200], "parent": "s1"});
    wm.event(serde_json::from_value(changed).unwrap()).unwrap();
    let place = |s: &str| wm.windows[wm.index(s).unwrap()].rect();
    let ([x, _, w, _], [ox, _, ow, _]) = (place("s2"), place("s1"));
    assert!((2 * x + w - 2 * ox - ow).abs() <= 1, "{x} beside {ox}");
}

/// A dialog that has its size by the time xp takes it opens in the middle of
/// its window too.
#[test]
fn a_dialog_that_came_with_its_size_opens_in_the_middle() {
    let core = chora_kit::testing::FakeCore::start();
    let mut dialog = serde_json::json!(chora_scene::Props::default());
    dialog["id"] = "s2".into();
    dialog["kind"] = "surface".into();
    dialog["children"] = serde_json::json!([]);
    dialog["surface"] = serde_json::json!({"size": [300, 200]});
    core.respond(move |method, params| match method {
        "scene.apply" => Some(serde_json::Value::Null),
        "scene.query" if params["selector"] == "id:s2" => Some(serde_json::json!([dialog])),
        _ => None,
    });
    let mut wm = wm_on_kit_core(&core, "dialog-with-size");
    own_window(&mut wm, "s1");
    (wm.windows[0].pos, wm.windows[0].size) = ([600, 300], Some([600, 400]));
    let created = serde_json::json!({"event": "surface.created", "surface": "s2", "app_id": "a",
        "title": "Save As", "decoration": "client", "to": "xp", "pid": 1, "parent": "s1"});
    wm.event(serde_json::from_value(created).unwrap()).unwrap();
    let middle = |i: usize| {
        let [x, y, w, h] = wm.windows[i].rect();
        [x + w / 2, y + h / 2]
    };
    let (dialog, window) = (middle(1), middle(0));
    let near = |axis: usize| (dialog[axis] - window[axis]).abs() <= 1;
    assert!(near(0) && near(1), "{dialog:?} {window:?}");
}
