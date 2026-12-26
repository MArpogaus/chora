use super::super::tests::wm_on_fake_core;
use super::*;
use crate::{context::Act, control_panel::View, dialog::Hit};

fn at(wm: &Wm, kind: Tasked) -> usize {
    let at = wm.panels.iter().position(|p| kind.is(p));
    at.expect("the dialog is open")
}

fn click(wm: &mut Wm, name: &str) {
    let i = at(wm, Tasked::Control);
    let _ = wm.click_panel(i, &Hit::Control(name.into(), [1, 1]));
}

/// The window opens once, on the view that it had when it last closed, and
/// its button stands on the taskbar.
#[test]
fn the_window_keeps_its_view() {
    let (mut wm, _methods) = wm_on_fake_core("control-view");
    let open = |wm: &mut Wm| {
        let _ = wm.set(&Setting::Panel, None);
    };
    open(&mut wm);
    open(&mut wm);
    assert_eq!(wm.panels.len(), 1, "one window");
    let tasks: Vec<String> = wm.panel_tasks().into_iter().map(|(t, _)| t.title).collect();
    assert_eq!(tasks, ["Control Panel"]);
    let _ = wm.act(Act::Control(Row::Classic), [0, 0, 1280, 770]);
    let _ = wm.act(Act::Control(Row::Close), [0, 0, 1280, 770]);
    assert!(!wm.has_dialog(Tasked::Control));
    open(&mut wm);
    let view = wm.panels[0].control().map(|panel| panel.view);
    assert_eq!(view, Some(View::Classic));
}

/// A task opens its dialog on the tab that it names, over the window, and
/// also when the dialog is open on another tab.
#[test]
fn a_task_opens_the_tab_that_it_names() {
    let (mut wm, _methods) = wm_on_fake_core("control-task");
    let _ = wm.set(&Setting::Panel, None);
    for (category, task, tab) in [(0, 0, 1), (0, 2, 4)] {
        let _ = wm.act_control(Row::Categories);
        click(&mut wm, &format!("category-{category}"));
        click(&mut wm, &format!("task-{task}"));
        let i = at(&wm, Tasked::Display);
        let shown = wm.panels[i].display().map(|display| display.tab);
        assert_eq!(shown, Some(tab));
        assert!(wm.dialog_active(Tasked::Display), "it is on top");
    }
    let _ = wm.act_control(Row::Categories);
    click(&mut wm, "category-3");
    click(&mut wm, "task-1");
    let i = at(&wm, Tasked::Sound);
    assert_eq!(wm.panels[i].sound().map(|sound| sound.tab), Some(1));
    click(&mut wm, "help");
    assert!(wm.dialog_active(Tasked::Help));
}

/// The key of the settings brings the window up from under a dialog, and
/// closes it when it is on top.
#[test]
fn the_key_brings_the_window_up_before_it_closes_it() {
    let (mut wm, _methods) = wm_on_fake_core("control-key");
    let _ = wm.toggle_control();
    let _ = wm.set(&Setting::DateTime, None);
    let _ = wm.toggle_control();
    assert!(wm.dialog_active(Tasked::Control));
    let _ = wm.toggle_control();
    assert!(!wm.has_dialog(Tasked::Control) && wm.has_dialog(Tasked::Clock));
}
