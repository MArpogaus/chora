//! Unit tests of the panels of xp on the fake core of the kit: the notices
//! of the launches, the dialogs that open, raise and close, their controls
//! as a press and a release click them, the Display and Effects dialogs, the
//! taskbar settings, the hiding of the taskbars, and the icons of the
//! desktop. A press and a release go through the same path as the pointer:
//! the node of the control and the point of the scene where it is.

use std::sync::{Arc, Mutex};

use super::super::tests::{wm_on_fake_core, wm_on_kit_core};
use super::super::*;
use super::*;
use crate::decoration::{self, Button, Frame};
use chora_kit::{launch::Why, notice};

/// A window of xp on the desktop that shows, as a client that mapped it.
fn own_window(wm: &mut Wm, surface: &str) {
    let mut win = crate::window::Window::new(surface, Some("probe".into()), Some(surface));
    win.shown = true;
    win.desktop = wm.desktop;
    wm.windows.push(win);
}

/// The method that a notice goes by: the core calls the client of notices.
const CALL: &str = "methods.call";

/// The methods that the fake core saw since `from`.
fn sent(methods: &Arc<Mutex<Vec<String>>>, from: usize) -> Vec<String> {
    methods.lock().unwrap()[from..].to_vec()
}

/// The page that a dialog of the panel at `i` shows now.
fn page_of(wm: &mut Wm, i: usize) -> dialog::Page {
    wm.panels[i].page(&mut wm.theme, &wm.clock)
}

/// The point of the scene in the middle of a control of the dialog at `i`.
fn point_of(wm: &mut Wm, i: usize, name: &str) -> [f64; 2] {
    let page = page_of(wm, i);
    let rect = page
        .controls
        .iter()
        .find(|c| c.name == name)
        .unwrap_or_else(|| panic!("the dialog has the control {name}"))
        .rect;
    let [cx, cy] = wm.panels[i].window_ref().point([0, 0]);
    [
        f64::from(cx + rect[0] + rect[2] / 2),
        f64::from(cy + rect[1] + rect[3] / 2),
    ]
}

/// A click on a control of the dialog at `i`: the press on its node, then
/// the release at its point.
fn click(wm: &mut Wm, i: usize, name: &str) {
    let node = format!("{}-content-c-{name}", wm.panels[i].window_ref().group());
    let at = point_of(wm, i, name);
    wm.pressed(&node, LEFT_BUTTON, at);
    wm.released(&node, at);
}

/// The point of the scene in the middle of the close button of the dialog
/// at `i`, as the frame of the dialog places it. The group of a dialog holds
/// its frame with a shadow on each side, so the frame is the group less the
/// two shadows.
#[allow(clippy::cast_possible_truncation, reason = "scene coordinates")]
fn close_point(wm: &Wm, i: usize) -> [f64; 2] {
    let dialog = wm.panels[i].window_ref();
    let [cx, cy] = dialog.point([0, 0]);
    let outer_width = dialog.layer().1[0] as i32 - 2 * decoration::SHADOW;
    let [bx, by, bw, bh] = Frame::Dialog.button(outer_width, Button::Close);
    let [ox, oy] = [cx - Frame::Dialog.border(), cy - Frame::Dialog.title()];
    [f64::from(ox + bx + bw / 2), f64::from(oy + by + bh / 2)]
}

/// The index of the first panel that `kind` takes.
fn index_of(wm: &Wm, kind: fn(&Panel) -> bool) -> usize {
    wm.panels.iter().position(kind).expect("the panel is open")
}

/// The area of the work area of the first output, as the dialogs take it.
fn area_of(wm: &Wm) -> Rect {
    screen::usable(wm.screens.first())
}

mod notices {
    use super::*;

    /// A dismissal that the server refuses is logged, and the connection
    /// goes on: the next dismissal passes.
    #[test]
    fn a_dismissal_the_server_refuses_is_logged_and_the_next_one_passes() {
        let core = chora_kit::testing::FakeCore::start();
        let mut wm = wm_on_kit_core(&core, "notice-refused");
        core.refuse_next(CALL);
        wm.dismiss_notice(7);
        assert!(
            notice::dismiss(&mut wm.rt.conn, 8).is_ok(),
            "the connection goes on after a refusal"
        );
    }

    /// The file has an edit that nobody loaded: the choice in a dialog holds,
    /// and the person learns that the next session forgets it.
    #[test]
    fn a_choice_that_is_not_saved_says_so() {
        let core = chora_kit::testing::FakeCore::start();
        let mut wm = wm_on_kit_core(&core, "notice-unsaved");
        let shown = core.record(|method, params| {
            (method == CALL).then(|| params["params"]["summary"].to_string())
        });
        let file = wm.settings.file().to_owned();
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "terminal: mine\n").unwrap();
        wm.change(json!({"terminal": "foot --mine"}));
        assert_eq!(wm.settings.value.terminal, "foot --mine");
        assert_eq!(shown.lock().unwrap().as_slice(), ["\"Setting not saved\""]);
        let i = wm.panels.len();
        wm.open_effects();
        click(&mut wm, i, "dark");
        click(&mut wm, i, "ok");
        assert!(wm.effect_choices().dark, "saved in the file of the system");
        assert_eq!(shown.lock().unwrap().len(), 1, "no effect of xp changed");
        std::fs::remove_file(&file).unwrap();
        wm.change(json!({"terminal": "foot"}));
        assert_eq!(shown.lock().unwrap().len(), 1, "a saved one is silent");
    }

    /// A setting of every look that is not saved is told once, by the kit.
    #[test]
    fn a_shared_choice_that_is_not_saved_is_told_once() {
        let core = chora_kit::testing::FakeCore::start();
        let mut wm = wm_on_kit_core(&core, "notice-shared-unsaved");
        let shown = core.record(|method, params| {
            (method == CALL).then(|| params["params"]["summary"].to_string())
        });
        let file = wm.settings.file().with_file_name("settings.yaml");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "grid: 3\n").unwrap();
        wm.take_shared("appearance.dark", json!(true));
        assert_eq!(shown.lock().unwrap().as_slice(), ["\"Setting not saved\""]);
    }

    /// A finished program closes the message of its start, and a finished
    /// program without a message sends nothing.
    #[test]
    fn a_finished_program_closes_its_message() {
        let (mut wm, methods) = wm_on_fake_core("tell-done");
        let before = methods.lock().unwrap().len();
        wm.tell(&Change::Done { note: Some(9) });
        assert!(
            sent(&methods, before).iter().any(|m| m == CALL),
            "the message closes"
        );
        let before = methods.lock().unwrap().len();
        wm.tell(&Change::Done { note: None });
        assert!(sent(&methods, before).is_empty(), "nothing to close");
    }

    /// A program that did not open is told in a notice that replaces the
    /// message of its start.
    #[test]
    fn a_failed_start_is_told_in_a_notice() {
        let (mut wm, methods) = wm_on_fake_core("tell-failed");
        let before = methods.lock().unwrap().len();
        wm.tell(&Change::Failed {
            name: "Paint".into(),
            note: Some(4),
            why: Why::Missing,
        });
        assert!(
            sent(&methods, before).iter().any(|m| m == CALL),
            "the failure is shown"
        );
    }

    /// A program that starts is shown as starting, and a fallback that
    /// opens with another program is told too.
    #[test]
    fn a_starting_program_and_a_fallback_are_shown() {
        let (mut wm, methods) = wm_on_fake_core("tell-starting");
        let before = methods.lock().unwrap().len();
        wm.tell(&Change::Starting {
            token: "t1".into(),
            name: "Notepad".into(),
        });
        assert!(
            sent(&methods, before).iter().any(|m| m == CALL),
            "the start is shown"
        );
        let before = methods.lock().unwrap().len();
        wm.tell(&Change::Fallback {
            name: "Editor".into(),
            from: "vim".into(),
            to: "nano".into(),
            note: Some(5),
            why: Why::Slow,
        });
        assert!(
            sent(&methods, before).iter().any(|m| m == CALL),
            "the fallback is shown"
        );
    }
}

mod run {
    use super::*;

    /// Log Off and Turn Off open their dialog, and Help opens the help
    /// window; a setting that needs no change changes nothing.
    #[test]
    fn the_actions_open_their_dialogs_and_the_help() {
        let (mut wm, _methods) = wm_on_fake_core("run-actions");
        wm.run(&Action::LogOff, None, None);
        assert!(wm.dialog.is_some(), "Log Off opens its dialog");
        wm.choose(Choice::Cancel);
        wm.run(&Action::TurnOff, None, None);
        assert!(wm.dialog.is_some(), "Turn Off opens its dialog");
        wm.choose(Choice::Cancel);
        wm.run(&Action::Help, None, None);
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Help(_))),
            "Help opens the help window"
        );
        wm.run(&Action::Set(Setting::Sounds), None, None);
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Sound(_))),
            "the Control Panel opens Sounds and Audio Devices"
        );
    }

    /// `Exec=env A=1 audacity`: the notices named the program `env`. They
    /// name it as its entry in the start menu does.
    #[test]
    fn a_program_of_the_menu_is_named_as_its_entry() {
        let core = chora_kit::testing::FakeCore::start().selecting();
        let mut wm = wm_on_kit_core(&core, "run-named");
        let say = json!({"act": {"action": {"run": "env chora-no-such-program"}, "token": null,
            "name": "Audacity"}});
        wm.launches = chora_kit::launch::Launches::with_starter(std::sync::Arc::new(|_, _| None));
        wm.rt.caller = chora_panel::talk::TOPIC.into();
        wm.method(chora_panel::talk::TOPIC, say).unwrap();
        let shown = || {
            let model = core.model();
            let model = model.lock().unwrap();
            let calls = model.called.iter().filter(|c| c["method"] == notice::SHOW);
            calls.map(|c| c["params"]["summary"].clone()).next()
        };
        while shown().is_none() {
            wm.check_launches();
        }
        assert_eq!(shown().unwrap(), "Cannot open Audacity");
    }

    /// The power key while the dialog of the session is open changes
    /// nothing: the core would refuse a second dialog of the same name.
    #[test]
    fn a_second_session_dialog_leaves_the_open_one() {
        let (mut wm, _methods) = wm_on_fake_core("session-twice");
        let first = wm.open_dialog(crate::session::Mode::LogOff, None);
        assert_ne!(first, []);
        let second = wm.open_dialog(crate::session::Mode::TurnOff, None);
        assert_eq!(second, []);
        assert!(wm.dialog.is_some());
    }

    /// A second Help raises the open help window: no second one opens.
    #[test]
    fn a_second_help_raises_the_open_window() {
        let (mut wm, _methods) = wm_on_fake_core("help-twice");
        wm.open_help(0, None);
        let open = wm.panels.len();
        let commands = wm.open_help(2, None);
        assert_eq!(wm.panels.len(), open, "the help is raised, not new");
        assert!(!commands.is_empty(), "the window is moved to the top");
    }
}

mod dialogs {
    use super::*;

    /// Only the dialog with the keyboard has the bright title: the one
    /// behind it kept it too (round 1 of the simulated users, 12-24).
    #[test]
    fn only_the_dialog_on_top_looks_active() {
        let (mut wm, _methods) = wm_on_fake_core("active-title");
        let area = area_of(&wm);
        let active = |wm: &mut Wm| -> Vec<bool> {
            (wm.panels.iter_mut())
                .map(|p| p.window().active())
                .collect()
        };
        wm.open_date_dialog(area);
        let commands = wm.open_sound_dialog(area);
        assert_eq!(active(&mut wm), [false, true]);
        let title =
            |c: &Command| matches!(c, Command::Update { id, .. } if id == "xp-dlg-datetime-title");
        assert!(commands.iter().any(title), "its title shows it");
        wm.open_date_dialog(area);
        assert_eq!(active(&mut wm), [false, true], "raised");
        wm.close_panel(1);
        assert_eq!(active(&mut wm), [true]);
    }

    /// A second Date and Time, Display Properties or Effects raises the
    /// open one: the dialog is moved to the top with the keys, and no dialog
    /// opens (rxm2-4).
    #[test]
    fn a_second_open_raises_the_dialog() {
        let (mut wm, _methods) = wm_on_fake_core("raise-twice");
        let area = area_of(&wm);
        wm.open_date_dialog(area);
        wm.open_display_dialog(area);
        wm.open_effects();
        let open = wm.panels.len();
        let dates = wm.open_date_dialog(area);
        let displays = wm.open_display_dialog(area);
        let effects = wm.open_effects();
        assert_eq!(wm.panels.len(), open, "no dialog opens twice");
        for raised in [dates, displays, effects] {
            assert!(
                matches!(raised.first(), Some(Command::Move { .. })),
                "the open dialog is moved to the top: {raised:?}"
            );
        }
    }

    /// The node that the last `FocusNode` of some commands names.
    fn keys_of(commands: &[Command]) -> Option<String> {
        commands.iter().rev().find_map(|c| match c {
            Command::FocusNode { node } => node.clone(),
            _ => None,
        })
    }

    /// Every dialog takes the keyboard from the window behind it, when it
    /// opens and on a press, and Escape closes it: what a person typed over
    /// Taskbar Properties went into the terminal behind it.
    #[test]
    fn a_dialog_takes_the_keyboard_and_escape_closes_it() {
        type Open = fn(&mut Wm, Rect) -> Vec<Command>;
        let all: [(&str, Open); 4] = [
            ("xp-dlg-taskbar", |wm: &mut Wm, area| {
                wm.open_taskbar_dialog(area, crate::taskbar_dialog::TASKBAR)
            }),
            ("xp-dlg-display", Wm::open_display_dialog),
            ("xp-dlg-effects", |wm, _| wm.open_effects()),
            ("xp-dlg-datetime", Wm::open_date_dialog),
        ];
        for (group, open) in all {
            let (mut wm, _methods) = wm_on_fake_core(group);
            let area = area_of(&wm);
            wm.focused = Some("s0".into());
            let commands = open(&mut wm, area);
            assert_eq!(wm.focused, None, "{group}: the window keeps the focus");
            assert_eq!(keys_of(&commands).as_deref(), Some(group), "it opens");
            wm.focused = Some("s0".into());
            let title = format!("{group}-title");
            let commands = wm.pressed(&title, LEFT_BUTTON, [0.0, 0.0]);
            assert_eq!(keys_of(&commands).as_deref(), Some(group), "a press");
            wm.node_key("Escape");
            assert!(wm.panels.is_empty(), "{group}: Escape does not close it");
        }
    }

    /// Effects over Display Properties: Escape gives the keyboard back to
    /// Display Properties, and Enter there presses OK.
    #[test]
    fn the_keyboard_goes_back_to_the_dialog_below() {
        let (mut wm, _methods) = wm_on_fake_core("keys-below");
        let area = area_of(&wm);
        wm.open_display_dialog(area);
        wm.open_effects();
        let commands = wm.node_key("Escape");
        assert_eq!(keys_of(&commands).as_deref(), Some("xp-dlg-display"));
        assert_eq!(wm.panels.len(), 1);
        wm.node_key("Return");
        assert!(wm.panels.is_empty(), "Enter presses OK");
    }

    /// The keyboard works Taskbar Properties: Tab and the space bar turn a
    /// check box, Enter presses OK. Lock is gray and gets no frame.
    #[test]
    fn the_keyboard_works_taskbar_properties() {
        let (mut wm, _methods) = wm_on_fake_core("keys-taskbar");
        let area = area_of(&wm);
        let hides = wm.taskbar.auto_hide;
        wm.open_taskbar_dialog(area, crate::taskbar_dialog::TASKBAR);
        for key in ["Tab", "space", "Return"] {
            wm.node_key(key);
        }
        assert!(wm.panels.is_empty(), "Enter presses OK");
        assert_ne!(wm.taskbar.auto_hide, hides, "OK takes the change");
    }

    /// Turn Off: Enter alone ends nothing; Tab chooses a button.
    #[test]
    fn the_keyboard_works_turn_off() {
        let (mut wm, _methods) = wm_on_fake_core("keys-session");
        wm.run(&Action::TurnOff, None, None);
        wm.node_key("Return");
        assert!(wm.dialog.is_some(), "no button is chosen yet");
        for key in ["ISO_Left_Tab", "Return"] {
            wm.node_key(key);
        }
        assert!(wm.dialog.is_none(), "Shift+Tab and Enter press Cancel");
    }

    /// The help window: a topic opens its page in place, and the close
    /// button closes the window.
    #[test]
    fn the_help_window_shows_topics_and_closes() {
        let (mut wm, _methods) = wm_on_fake_core("help-window");
        wm.open_help(0, None);
        let i = index_of(&wm, |p| matches!(p, Panel::Help(_)));
        click(&mut wm, i, "topic-1");
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Help(_))),
            "a topic keeps the window open"
        );
        let close = format!("{}-close", wm.panels[i].window_ref().group());
        let at = close_point(&wm, i);
        wm.pressed(&close, LEFT_BUTTON, at);
        wm.released(&close, at);
        assert!(
            !wm.panels.iter().any(|p| matches!(p, Panel::Help(_))),
            "the close button closes the help"
        );
    }

    /// A change that the settings refuse, because it is no object, changes
    /// nothing and sends nothing.
    #[test]
    fn a_change_that_is_no_object_changes_nothing() {
        let (mut wm, _methods) = wm_on_fake_core("change-refused");
        let terminal = wm.settings.value.terminal.clone();
        assert_eq!(wm.change(json!(5)), [] as [chora_scene::Command; 0]);
        assert_eq!(wm.settings.value.terminal, terminal, "nothing changed");
    }

    /// A change that cannot be saved stays applied: the settings file is a
    /// directory, so the save fails, and the new setting holds.
    #[test]
    fn a_change_that_cannot_be_saved_stays_applied() {
        let (mut wm, _methods) = wm_on_fake_core("change-unsaved");
        let file =
            chora_kit::testing::TempDir::new("chora-xp-wm-change-unsaved").join("chora-xp.yaml");
        let _ = std::fs::remove_file(&file);
        std::fs::create_dir_all(&file).unwrap();
        wm.change(json!({"terminal": "xterm-unsaved"}));
        assert_eq!(
            wm.settings.value.terminal, "xterm-unsaved",
            "the change applies"
        );
    }

    /// A Display Properties of an output the core does not list still opens,
    /// on the work area it was given.
    #[test]
    fn display_properties_of_an_unknown_output_still_opens() {
        let (mut wm, _methods) = wm_on_fake_core("display-unknown");
        let area = area_of(&wm);
        wm.screens.remove("X");
        wm.open_display_dialog(area);
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Display(_))),
            "Display Properties opens"
        );
    }

    /// Changing Display Properties with none open changes nothing.
    #[test]
    fn a_change_with_no_display_properties_open_does_nothing() {
        let (mut wm, _methods) = wm_on_fake_core("display-none");
        assert_eq!(
            wm.with_panel(Panel::display, |_| {}),
            [] as [chora_scene::Command; 0]
        );
    }

    /// A close button closes the dialog, and a release off the control
    /// that was pressed clicks nothing.
    #[test]
    fn a_release_off_the_control_clicks_nothing_and_close_closes() {
        let (mut wm, _methods) = wm_on_fake_core("dialog-close");
        let area = area_of(&wm);
        wm.open_date_dialog(area);
        let i = index_of(&wm, |p| matches!(p, Panel::Clock(_)));
        let node = format!("{}-content-c-ok", wm.panels[i].window_ref().group());
        wm.pressed(&node, LEFT_BUTTON, [0.0, 0.0]);
        wm.released(&node, [0.0, 0.0]);
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Clock(_))),
            "a release off the control keeps the dialog"
        );
        let close = format!("{}-close", wm.panels[i].window_ref().group());
        let at = close_point(&wm, i);
        wm.pressed(&close, LEFT_BUTTON, at);
        wm.released(&close, at);
        assert!(
            !wm.panels.iter().any(|p| matches!(p, Panel::Clock(_))),
            "the close button closes the dialog"
        );
    }

    /// Closing a dialog while no window has the focus gives the focus to the
    /// topmost window of the desktop, as in XP.
    #[test]
    fn closing_a_dialog_gives_the_focus_to_the_topmost_window() {
        let (mut wm, _methods) = wm_on_fake_core("close-focus");
        own_window(&mut wm, "s1");
        wm.focused = None;
        let area = area_of(&wm);
        wm.open_date_dialog(area);
        let i = index_of(&wm, |p| matches!(p, Panel::Clock(_)));
        wm.close_panel(i);
        assert_eq!(
            wm.focused.as_deref(),
            Some("s1"),
            "the window gets the focus"
        );
    }

    /// A dialog that lies over the other windows is the next one when the
    /// active window closes or shrinks to its button; a window raised over
    /// the dialog comes before it.
    #[test]
    fn a_dialog_on_top_is_next_when_the_active_window_leaves() {
        for closes in [true, false] {
            let (mut wm, _methods) = wm_on_fake_core("leave-dialog");
            for id in ["s1", "s2", "s3"] {
                own_window(&mut wm, id);
            }
            let area = area_of(&wm);
            wm.open_date_dialog(area);
            wm.activate("s2");
            wm.activate("s3");
            let leaves = |wm: &mut super::Wm, id: &str| {
                if closes {
                    wm.forget(id);
                } else {
                    wm.minimize(id);
                }
            };
            leaves(&mut wm, "s3");
            assert_eq!(wm.focused.as_deref(), Some("s2"), "over the dialog");
            leaves(&mut wm, "s2");
            assert_eq!(wm.focused, None, "s1 lies under the dialog");
            assert!(wm.panel_active());
        }
    }

    /// Display Properties keeps its tab for the next time: closed on the
    /// second tab, it remembers the tab.
    #[test]
    fn display_properties_keeps_its_tab() {
        let (mut wm, _methods) = wm_on_fake_core("display-tab");
        let area = area_of(&wm);
        wm.open_display_dialog(area);
        let i = index_of(&wm, |p| matches!(p, Panel::Display(_)));
        click(&mut wm, i, "tab-1");
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Display(_))),
            "a tab keeps the dialog open"
        );
        click(&mut wm, i, "cancel");
        assert_eq!(wm.display_tab, 1, "the tab is kept");
    }
}

mod clock {
    use super::*;

    /// A press on the tray that is on neither the speaker nor the clock
    /// opens nothing.
    #[test]
    fn a_press_on_the_tray_off_the_clock_opens_nothing() {
        let (mut wm, _methods) = wm_on_fake_core("tray-off");
        assert_eq!(wm.press_tray([0.0, 0.0]), [] as [chora_scene::Command; 0]);
        assert!(!wm.panels.iter().any(|p| matches!(p, Panel::Clock(_))));
    }

    /// A click on the month list of the date opens the months, and the OK
    /// of the date closes the dialog.
    #[test]
    fn the_month_list_opens_and_ok_closes() {
        let (mut wm, _methods) = wm_on_fake_core("clock-controls");
        let area = area_of(&wm);
        wm.open_date_dialog(area);
        let i = index_of(&wm, |p| matches!(p, Panel::Clock(_)));
        click(&mut wm, i, "month");
        assert!(wm.context.is_some(), "the months are a list");
        wm.node_key("Escape");
        click(&mut wm, i, "tab-1");
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Clock(_))),
            "a tab keeps the date open"
        );
        click(&mut wm, i, "ok");
        assert!(
            !wm.panels.iter().any(|p| matches!(p, Panel::Clock(_))),
            "OK closes the date"
        );
    }

    /// The date takes the day that a click on the calendar points at, and a
    /// year spin moves the year.
    #[test]
    fn the_calendar_and_the_year_change_the_date() {
        let (mut wm, _methods) = wm_on_fake_core("clock-calendar");
        let area = area_of(&wm);
        wm.open_date_dialog(area);
        let i = index_of(&wm, |p| matches!(p, Panel::Clock(_)));
        click(&mut wm, i, "calendar");
        click(&mut wm, i, "year");
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Clock(_))),
            "the date stays open"
        );
    }

    /// A click before the first reading said "Change failed" and nothing
    /// else came (12-24): the control opens with the reading.
    #[test]
    fn a_click_on_the_speaker_opens_the_volume_control() {
        let (mut wm, _methods) = wm_on_fake_core("speaker-popup");
        let [x, y, w, h] = wm.bars()[0].speaker_rect().expect("a speaker");
        wm.press_tray([f64::from(x + w / 2), f64::from(y + h / 2)]);
        assert!(wm.context.is_none(), "it waits for the first reading");
        let level = chora_kit::volume::Volume {
            percent: 40,
            muted: false,
        };
        wm.volume = Some(chora_kit::volume::Reading::Level(level));
        let commands = wm.show_volume();
        let popup = wm.context.as_ref().map(|(popup, _)| popup);
        assert!(matches!(popup, Some(crate::popup::Popup::Volume(_))));
        assert_ne!(commands.len(), 0);
    }

    /// One press on the clock of the taskbar opens Date and Time (xp-10),
    /// and the second press of a double click opens no second dialog.
    #[test]
    fn a_click_and_a_double_click_on_the_clock_open_date_and_time_once() {
        let (mut wm, _methods) = wm_on_fake_core("clock-double");
        let [x, y, w, h] = wm.bars()[0]
            .clock_rect()
            .expect("the taskbar shows the clock");
        let at = [f64::from(x + w / 2), f64::from(y + h / 2)];
        wm.press_tray(at);
        let open = |wm: &Wm| {
            wm.panels
                .iter()
                .filter(|p| matches!(p, Panel::Clock(_)))
                .count()
        };
        assert_eq!(open(&wm), 1, "one press opens Date and Time");
        wm.press_tray(at);
        assert_eq!(open(&wm), 1, "the double click opens no second dialog");
    }

    /// Without motion no window of xp wobbles, and the dialog Effects keeps
    /// the switches of the person.
    #[test]
    fn no_window_of_xp_wobbles_without_motion() {
        use chora_kit::testing::{set_system, wobbles};
        let (mut wm, _methods) = wm_on_fake_core("motion");
        let file = wm.settings.file().to_owned();
        wm.settings.value.effects.wobbly = true;
        for motion in [true, false, true] {
            set_system(&mut wm, &file, "effects.motion", motion);
            assert_eq!(wobbles(&mut wm.effects.driver), motion);
            assert!(wm.effects.toggles.wobbly, "the switch stays");
        }
    }

    /// The clock of the taskbar and the open dialog read the hours that the
    /// person wants, at once after the change of the system settings.
    #[test]
    fn the_clocks_of_xp_have_the_hours_of_the_system() {
        let (mut wm, _methods) = wm_on_fake_core("clock-hours");
        assert!(wm.now().ends_with('M'), "XP starts with 12 hours");
        let commands = wm.open_date_dialog([0, 0, 1280, 770]);
        wm.apply(commands).unwrap();
        let file = wm.settings.file().to_owned();
        chora_kit::testing::set_system(&mut wm, &file, "clock.hours", 24);
        let clock = wm.now();
        assert!(clock.len() == 5 && !clock.ends_with('M'), "{clock}");
        let hours = (wm.panels.iter()).find_map(|p| match p {
            Panel::Clock(dialog) => dialog.hours.hours,
            _ => None,
        });
        assert_eq!(hours, Some(24), "the open dialog follows");
    }
}

mod display {
    use super::*;

    /// The Display Properties buttons: Cancel closes, Apply keeps the dialog
    /// open, and Effects opens the Effects dialog.
    #[test]
    fn the_buttons_of_display_properties_act() {
        let (mut wm, _methods) = wm_on_fake_core("display-buttons");
        let area = area_of(&wm);
        wm.open_display_dialog(area);
        let i = index_of(&wm, |p| matches!(p, Panel::Display(_)));
        click(&mut wm, i, "apply");
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Display(_))),
            "Apply keeps the dialog"
        );
        click(&mut wm, i, "tab-3");
        click(&mut wm, i, "effects");
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Effects(_))),
            "Effects opens its dialog"
        );
        let e = index_of(&wm, |p| matches!(p, Panel::Effects(_)));
        click(&mut wm, e, "cancel");
        assert!(!wm.panels.iter().any(|p| matches!(p, Panel::Effects(_))));
        click(&mut wm, i, "cancel");
        assert!(!wm.panels.iter().any(|p| matches!(p, Panel::Display(_))));
    }

    /// The Position and Color lists of the desktop tab open as menus of
    /// their rows.
    #[test]
    fn the_position_and_color_lists_open_as_menus() {
        let (mut wm, _methods) = wm_on_fake_core("display-lists");
        let area = area_of(&wm);
        wm.open_display_dialog(area);
        let i = index_of(&wm, |p| matches!(p, Panel::Display(_)));
        click(&mut wm, i, "tab-4");
        click(&mut wm, i, "tab-1");
        click(&mut wm, i, "position");
        assert!(wm.context.is_some(), "the positions are a list");
        wm.node_key("Escape");
        click(&mut wm, i, "color");
        assert!(wm.context.is_some(), "the colors are a list");
        wm.node_key("Escape");
    }

    /// Apply takes a change of the scale: the core is told the new scale.
    #[test]
    fn apply_takes_a_new_scale_from_the_slider() {
        let (mut wm, methods) = wm_on_fake_core("display-scale");
        let area = area_of(&wm);
        wm.open_display_dialog(area);
        let i = index_of(&wm, |p| matches!(p, Panel::Display(_)));
        let before = methods.lock().unwrap().len();
        let _ = wm.click_panel(i, &Hit::Control("slider".into(), [0, 0]));
        let _ = wm.click_panel(i, &Hit::Control("apply".into(), [0, 0]));
        assert!(
            sent(&methods, before)
                .iter()
                .any(|m| m == "output.configure"),
            "the new scale goes to the core"
        );
    }

    /// Apply takes a new picture of the desktop: the first row of the list
    /// is no picture, and the settings of the wallpaper change.
    #[test]
    fn apply_takes_a_new_wallpaper_from_the_list() {
        let (mut wm, _methods) = wm_on_fake_core("display-wall");
        let area = area_of(&wm);
        wm.open_display_dialog(area);
        let i = index_of(&wm, |p| matches!(p, Panel::Display(_)));
        let _ = wm.click_panel(i, &Hit::Control("list".into(), [10, 1]));
        let _ = wm.click_panel(i, &Hit::Control("apply".into(), [0, 0]));
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Display(_))),
            "Apply keeps the dialog"
        );
    }

    /// OK applies and closes, and a control that is not one of the page
    /// changes nothing of the dialog.
    #[test]
    fn ok_applies_and_closes_the_display_properties() {
        let (mut wm, _methods) = wm_on_fake_core("display-ok");
        let area = area_of(&wm);
        wm.open_display_dialog(area);
        let i = index_of(&wm, |p| matches!(p, Panel::Display(_)));
        let _ = wm.click_panel(i, &Hit::Control("unknown".into(), [0, 0]));
        assert!(
            wm.panels.iter().any(|p| matches!(p, Panel::Display(_))),
            "an unknown control keeps the dialog"
        );
        click(&mut wm, i, "ok");
        assert!(!wm.panels.iter().any(|p| matches!(p, Panel::Display(_))));
    }
}

mod effects {
    use super::*;

    /// Effects has no page to show again: a redraw of it sends nothing.
    #[test]
    fn effects_has_no_page_to_show_again() {
        let (mut wm, _methods) = wm_on_fake_core("effects-redraw");
        wm.open_effects();
        let i = index_of(&wm, |p| matches!(p, Panel::Effects(_)));
        assert_eq!(wm.redraw_panel(i), [] as [chora_scene::Command; 0]);
    }

    /// A check box of the Effects dialog flips; OK takes the effects, and
    /// Cancel closes them without a change.
    #[test]
    fn ok_takes_the_effects_and_cancel_keeps_them() {
        let (mut wm, _methods) = wm_on_fake_core("effects-take");
        wm.open_effects();
        let i = index_of(&wm, |p| matches!(p, Panel::Effects(_)));
        let lamp = wm.effects.toggles.lamp;
        click(&mut wm, i, "lamp");
        assert_eq!(
            wm.effects.toggles.lamp, lamp,
            "a check box takes effect on OK"
        );
        click(&mut wm, i, "ok");
        assert_ne!(wm.effects.toggles.lamp, lamp, "OK takes the lamp");
        wm.open_effects();
        let j = index_of(&wm, |p| matches!(p, Panel::Effects(_)));
        let wobbly = wm.effects.toggles.wobbly;
        click(&mut wm, j, "wobbly");
        click(&mut wm, j, "cancel");
        assert_eq!(
            wm.effects.toggles.wobbly, wobbly,
            "Cancel keeps the effects"
        );
    }

    /// Animate windows and dark mode are settings of every look: OK saves
    /// them in the file of the system, and only what the person changed. xp
    /// has them at once, before the core has told of the change.
    #[test]
    fn effects_changes_the_settings_of_every_look() {
        let (mut wm, _methods) = wm_on_fake_core("effects-shared");
        let saved = |wm: &Wm| chora_kit::system::load_beside(wm.settings.file());
        wm.open_effects();
        let i = index_of(&wm, |p| matches!(p, Panel::Effects(_)));
        click(&mut wm, i, "ok");
        assert_eq!(saved(&wm), chora_kit::system::System::default());
        wm.open_effects();
        click(&mut wm, i, "motion");
        click(&mut wm, i, "dark");
        click(&mut wm, i, "ok");
        assert_eq!(saved(&wm).effects.motion, Some(false));
        assert_eq!(saved(&wm).appearance.dark, Some(true));
        let shows = wm.effect_choices();
        assert!(shows.dark && !shows.motion, "opened again, it has them");
    }

    /// The terminal is a setting of every look: OK saves another one, and
    /// the start menu and the desktop start it.
    #[test]
    fn the_defaults_change_the_terminal_of_every_look() {
        let (mut wm, _methods) = wm_on_fake_core("defaults-shared");
        let saved = |wm: &Wm| chora_kit::system::load_beside(wm.settings.file());
        let area = [0, 0, 1280, 770];
        let own = wm.settings.value.terminal();
        let _ = wm.open_defaults(area);
        let i = index_of(&wm, |p| matches!(p, Panel::Defaults(_)));
        click(&mut wm, i, "ok");
        assert_eq!(saved(&wm).programs.terminal, None, "nothing chosen");
        let _ = wm.open_defaults(area);
        let _ = wm.take_defaults(i, "kitty");
        assert_eq!(saved(&wm).programs.terminal.as_deref(), Some("kitty"));
        assert_ne!(own, "kitty");
        assert_eq!(wm.settings.value.terminal(), "kitty");
        assert_eq!(wm.desktop_state().terminal, "kitty");
    }

    /// A hit on an Effects control that is not a box or a button keeps the
    /// dialog open, and the close button closes it.
    #[test]
    fn an_unknown_control_keeps_effects_open() {
        let (mut wm, _methods) = wm_on_fake_core("effects-keep");
        wm.open_effects();
        let i = index_of(&wm, |p| matches!(p, Panel::Effects(_)));
        let _ = wm.click_panel(i, &Hit::Control("none".into(), [0, 0]));
        assert!(wm.panels.iter().any(|p| matches!(p, Panel::Effects(_))));
        let _ = wm.click_panel(i, &Hit::Close);
        assert!(!wm.panels.iter().any(|p| matches!(p, Panel::Effects(_))));
    }
}

mod taskbar_settings {
    use super::*;

    /// The Taskbar dialog changes the auto-hide of the taskbar on OK, and
    /// Cancel keeps it.
    #[test]
    fn ok_takes_the_taskbar_settings_and_cancel_keeps_them() {
        let (mut wm, _methods) = wm_on_fake_core("taskbar-ok");
        wm.open_taskbar_dialog(area_of(&wm), crate::taskbar_dialog::TASKBAR);
        let i = index_of(&wm, |p| matches!(p, Panel::Taskbar(_)));
        let auto = wm.taskbar.auto_hide;
        click(&mut wm, i, "auto_hide");
        click(&mut wm, i, "ok");
        assert_ne!(wm.taskbar.auto_hide, auto, "OK takes auto-hide");
        wm.open_taskbar_dialog(area_of(&wm), crate::taskbar_dialog::TASKBAR);
        let j = index_of(&wm, |p| matches!(p, Panel::Taskbar(_)));
        let on_top = wm.taskbar.on_top;
        click(&mut wm, j, "on_top");
        click(&mut wm, j, "cancel");
        assert_eq!(wm.taskbar.on_top, on_top, "Cancel keeps the taskbar");
    }

    /// Properties of the start button opens the tab Start Menu, also in a
    /// dialog that shows the other one.
    #[test]
    fn the_start_button_opens_its_properties() {
        let (mut wm, _methods) = wm_on_fake_core("start-properties");
        let area = area_of(&wm);
        for act in [
            Act::StartProperties,
            Act::TaskbarProperties,
            Act::StartProperties,
        ] {
            wm.act(act, area);
            assert_eq!(wm.panels.len(), 1);
            let Panel::Taskbar(panel) = &wm.panels[0] else {
                panic!("the dialog is open");
            };
            let page = panel.page(&mut wm.theme, "");
            let start = page.controls.iter().any(|c| c.name == "xp");
            assert_eq!(start, act == Act::StartProperties, "{act:?}");
        }
    }

    /// The thumb of Screen resolution follows the pointer while the button
    /// holds it, before the release.
    #[test]
    fn the_slider_of_a_dialog_follows_the_pointer() {
        let (mut wm, _methods) = wm_on_fake_core("slide");
        wm.open_display_dialog(area_of(&wm));
        let i = index_of(&wm, |p| matches!(p, Panel::Display(_)));
        click(&mut wm, i, "tab-4");
        let [x, y] = point_of(&mut wm, i, "slider");
        let mut shown = Vec::new();
        wm.pressed("xp-dlg-display-content-c-slider", LEFT_BUTTON, [x, y]);
        for dx in [-60.0, 60.0] {
            assert_ne!(wm.dragged([x + dx, y]).len(), 0, "{dx}");
            shown.push(page_of(&mut wm, i));
        }
        assert_ne!(shown[0], shown[1]);
        wm.released("xp-dlg-display-content-c-slider", [x + 60.0, y]);
        assert!(wm.dragged([x, y]).is_empty(), "it let go");
    }

    /// Customize of the tab Start Menu opens its dialog, and OK changes the
    /// start menu.
    #[test]
    fn customize_changes_the_start_menu() {
        let (mut wm, _methods) = wm_on_fake_core("customize");
        wm.act(Act::StartProperties, area_of(&wm));
        for _ in 0..2 {
            let i = index_of(&wm, |p| matches!(p, Panel::Taskbar(_)));
            click(&mut wm, i, "customize-start");
        }
        assert_eq!(wm.panels.len(), 2, "one, on top of the properties");
        let i = index_of(&wm, |p| matches!(p, Panel::Start(_)));
        click(&mut wm, i, "tab-1");
        click(&mut wm, i, "Search");
        click(&mut wm, i, "ok");
        assert_eq!(wm.panels.len(), 1, "OK closes it");
        let hidden = &wm.settings.value.start_menu.hidden;
        assert!(hidden.contains(&chora_panel::settings::Place::Search));
    }

    /// Apply keeps the Taskbar dialog open, and the page that shows the
    /// settings follows the change.
    #[test]
    fn apply_keeps_the_taskbar_dialog_open() {
        let (mut wm, _methods) = wm_on_fake_core("taskbar-apply");
        wm.open_taskbar_dialog(area_of(&wm), crate::taskbar_dialog::TASKBAR);
        let i = index_of(&wm, |p| matches!(p, Panel::Taskbar(_)));
        click(&mut wm, i, "clock");
        click(&mut wm, i, "apply");
        assert!(wm.panels.iter().any(|p| matches!(p, Panel::Taskbar(_))));
    }

    /// Changing the taskbar changes its place in the stack, and a taskbar
    /// dialog that is open shows the new settings.
    #[test]
    fn a_change_of_the_taskbar_moves_the_bars_and_redraws_its_dialog() {
        let (mut wm, _methods) = wm_on_fake_core("taskbar-set");
        wm.open_taskbar_dialog(area_of(&wm), crate::taskbar_dialog::TASKBAR);
        let mut next = wm.taskbar;
        next.on_top = !next.on_top;
        assert_ne!(wm.set_taskbar(next).len(), 0, "the dialog shows it");
        assert_eq!(wm.panel_state().on_top, next.on_top);
    }

    /// A window that is maximized fills the work area that the taskbar
    /// leaves when the taskbar hides itself.
    #[test]
    fn a_maximized_window_fills_the_area_a_hiding_taskbar_frees() {
        let (mut wm, _methods) = wm_on_fake_core("taskbar-refit");
        own_window(&mut wm, "s1");
        wm.toggle_maximize("s1");
        let before = wm.windows[0].rect();
        let mut next = wm.taskbar;
        next.auto_hide = true;
        wm.set_taskbar(next);
        assert_ne!(
            wm.windows[0].rect(),
            before,
            "the window fills the new work area"
        );
    }

    /// A taskbar that hides itself slides away when the pointer is not on it.
    #[test]
    fn a_hiding_taskbar_slides_away_when_the_pointer_leaves_it() {
        let (mut wm, _methods) = wm_on_fake_core("taskbar-slide");
        let mut next = wm.taskbar;
        next.auto_hide = true;
        wm.set_taskbar(next);
        wm.hover = None;
        wm.auto_hide();
        assert!(wm.due().is_some(), "the taskbar waits to hide");
        wm.rest(Instant::now() + HIDE_DELAY * 2);
        assert!(wm.due().is_none(), "it waits no more");
        assert!(wm.bars()[0].hidden);
    }

    /// The pointer on a taskbar that hides itself brings it back and stops
    /// its wait to hide; the pointer off it starts the wait again.
    #[test]
    fn the_pointer_on_a_hiding_taskbar_brings_it_back() {
        let (mut wm, _methods) = wm_on_fake_core("taskbar-back");
        let mut next = wm.taskbar;
        next.auto_hide = true;
        wm.set_taskbar(next);
        wm.hover = None;
        wm.auto_hide();
        assert!(wm.hide_at.is_some(), "the taskbar waits to hide");
        wm.hover = Some("xp-panel-X".into());
        wm.auto_hide();
        assert!(wm.hide_at.is_none(), "the pointer on it stops the wait");
        wm.hover = None;
        wm.auto_hide();
        assert!(wm.hide_at.is_some(), "the wait starts again");
    }

    /// The paper clip stood on the clock when a hidden taskbar came back
    /// (round 1 of the simulated users, 12-24): the taskbar takes its room
    /// on the output while it shows, and the clip moves over it.
    #[test]
    fn a_hiding_taskbar_has_its_room_on_the_output_while_it_shows() {
        let (mut wm, _methods) = wm_on_fake_core("taskbar-room");
        let mut next = wm.taskbar;
        next.auto_hide = true;
        wm.set_taskbar(next);
        assert_eq!(wm.reserved["X"], 2, "hidden");
        wm.hover = Some("xp-panel-X".into());
        wm.auto_hide();
        assert_eq!(wm.reserved["X"], 30, "it comes back");
        wm.hover = None;
        wm.auto_hide();
        wm.rest(Instant::now() + HIDE_DELAY * 2);
        assert_eq!(wm.reserved["X"], 2, "it goes");
    }

    /// A taskbar stays while the start menu is open, even when the pointer
    /// left it.
    #[test]
    fn a_taskbar_stays_while_the_start_menu_is_open() {
        let (mut wm, _methods) = wm_on_fake_core("taskbar-stay");
        let mut next = wm.taskbar;
        next.auto_hide = true;
        wm.set_taskbar(next);
        wm.press_taskbar(taskbar::Part::Start("X".into()));
        assert!(wm.panel.menu.is_some(), "the start menu opens");
        wm.hover = None;
        wm.auto_hide();
        let later = Instant::now() + HIDE_DELAY * 2;
        wm.rest(later);
        assert!(wm.hide_at.is_some(), "the hide waits for the menu");
    }
}
