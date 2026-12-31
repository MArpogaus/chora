//! Outputs that come and go.

use super::super::{Layout, Own, Wm, tests::wm};

const B: [i32; 4] = [100, 0, 100, 60];

/// `a` on the output `A`; on `B`, which shows tag 2 in the layout fair,
/// `mail` on tag 1 and `edit` on tag 2.
fn desk() -> Wm {
    let mut wm = wm(&["a"]);
    wm.set_output("B", B, B);
    wm.act(&Own::FocusNextOutput);
    wm.add_window("mail");
    wm.act(&Own::ViewTag(2));
    wm.add_window("edit");
    wm.set_layout(Layout::Fair);
    wm
}

fn place(wm: &Wm, id: &str) -> (String, u16) {
    let window = wm.window(id).unwrap();
    (window.output.clone(), window.tags)
}

fn on(output: &str, tags: u16) -> (String, u16) {
    (output.to_owned(), tags)
}

/// A trip to a meeting: the cable goes, and all ten windows of the
/// monitor lay on the tag that the laptop showed, for good.
#[test]
fn the_windows_of_an_output_keep_their_tags_and_go_back_with_it() {
    let mut wm = desk();
    wm.remove_output("B");
    assert_eq!(place(&wm, "edit"), on("A", 1), "it showed, so it shows");
    assert_eq!(wm.focused(), Some("edit"));
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "a"), on("A", 1));
    assert_eq!(place(&wm, "mail"), on("B", 1));
    assert_eq!(place(&wm, "edit"), on("B", 2));
    assert_eq!(wm.focused(), Some("edit"), "the keys stay with it");
    assert_eq!(wm.current().unwrap().0, Layout::Fair);
    assert_eq!(wm.current_tag_index(), 1);
}

/// The key for the other screen takes the keyboard there without a click.
/// The cable went, and the words went into a window of the laptop.
#[test]
fn the_window_with_the_keyboard_keeps_it_when_its_output_goes() {
    let mut wm = desk();
    wm.focus("a");
    wm.act(&Own::FocusNextOutput);
    assert_eq!(wm.focused(), Some("edit"));
    wm.remove_output("B");
    assert_eq!(wm.focused(), Some("edit"));
}

/// Text on the other screen, reached by its key, then the picture beside it:
/// Alt+Tab went to the terminal of the first screen, and the words with it.
#[test]
fn the_window_that_a_key_reached_on_another_output_is_the_last_used_one() {
    let mut wm = desk();
    wm.add_window("picture");
    wm.focus("edit");
    wm.focus("a");
    wm.act(&Own::FocusNextOutput);
    assert_eq!(wm.focused(), Some("edit"));
    wm.focus("picture");
    wm.switch_window(1);
    assert_eq!(wm.focused(), Some("edit"));
}

/// The key for the other screen while Alt is still down after Alt+Tab.
#[test]
fn a_key_for_another_output_ends_the_walk_of_alt_tab() {
    let mut wm = desk();
    wm.focus("a");
    wm.add_window("b");
    wm.switch_window(1);
    assert_eq!(wm.focused(), Some("a"));
    wm.act(&Own::FocusNextOutput);
    wm.switched();
    assert_eq!(wm.history.last().map(String::as_str), Some("edit"));
}

#[test]
fn a_window_of_a_hidden_tag_stays_hidden_on_the_other_output() {
    let mut wm = desk();
    wm.act(&Own::ViewTag(1));
    wm.remove_output("B");
    assert_eq!(place(&wm, "edit"), on("A", 2));
    assert_eq!(wm.shown_windows(), ["mail", "a"]);
}

/// A person who put a window elsewhere meanwhile finds it there.
#[test]
fn a_window_that_the_person_moved_meanwhile_stays() {
    let mut wm = desk();
    wm.remove_output("B");
    wm.move_to_tag("edit", 4);
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "edit"), on("A", 8));
}

/// A floating window that the person dragged on the laptop.
#[test]
fn a_floating_window_that_the_person_dragged_stays() {
    let mut wm = desk();
    wm.act(&Own::ToggleFloating);
    wm.remove_output("B");
    let window = wm.windows.iter_mut().find(|w| w.id == "edit").unwrap();
    window.at = Some([20, 10]);
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "edit"), on("A", 1));
}

/// The dock gives the monitor another connector; at home another monitor
/// has the one that it had.
#[test]
fn an_output_comes_back_whole_under_another_name() {
    let mut wm = desk();
    wm.remove_output("B");
    wm.rename_gone("B", "C");
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "mail"), on("A", 1), "another monitor");
    wm.set_output("C", B, B);
    assert_eq!(place(&wm, "mail"), on("C", 1));
    assert_eq!(place(&wm, "edit"), on("C", 2));
    assert_eq!(wm.current().unwrap().0, Layout::Fair);
}

/// A window on the full screen comes back so.
#[test]
fn a_window_comes_back_on_the_full_screen() {
    let mut wm = desk();
    wm.act(&Own::ToggleFullscreen);
    wm.remove_output("B");
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "edit"), on("B", 2));
    assert!(wm.window("edit").unwrap().fullscreen);
}

/// The internal screen goes before the monitor of the dock comes: the
/// monitor takes over what it showed, and gives it back.
#[test]
fn the_only_output_gives_its_tags_to_the_next_one() {
    let mut wm = desk();
    wm.remove_output("A");
    wm.remove_output("B");
    wm.set_output("C", B, B);
    assert_eq!(place(&wm, "mail"), on("C", 1));
    assert_eq!(place(&wm, "edit"), on("C", 2));
    assert_eq!(wm.current_tag_index(), 1);
    assert_eq!(wm.shown_windows(), ["edit", "a"], "what showed");
    wm.remove_output("C");
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "mail"), on("B", 1));
    assert_eq!(place(&wm, "edit"), on("B", 2));
}

/// A window that stayed belongs there: the next trip takes it nowhere.
#[test]
fn a_window_that_stayed_once_is_not_taken_away_later() {
    let mut wm = desk();
    wm.remove_output("B");
    wm.move_to_tag("edit", 4);
    wm.set_output("B", B, B);
    wm.move_to_tag("edit", 1);
    wm.remove_output("B");
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "edit"), on("A", 1));
}

/// "Save as" opened on the train, and the cable came: the letter went back
/// to the monitor and left its dialog, with the keyboard, on the laptop.
#[test]
fn a_dialog_that_opened_meanwhile_goes_back_with_its_window() {
    let mut wm = desk();
    wm.remove_output("B");
    for (id, parent) in [("save", "edit"), ("replace", "save"), ("about", "a")] {
        wm.add_window(id);
        wm.float_over(id, parent);
    }
    wm.focus("replace");
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "save"), on("B", 2));
    assert_eq!(place(&wm, "replace"), on("B", 2), "a dialog of a dialog");
    assert_eq!(place(&wm, "about"), on("A", 1), "of a window that stays");
    assert_eq!(wm.focused(), Some("replace"));
    assert_eq!(wm.current().unwrap().0, Layout::Fair, "on the monitor");
}

/// The person had put it on the laptop before the trip.
#[test]
fn a_dialog_that_was_there_before_stays_where_the_person_put_it() {
    let mut wm = desk();
    wm.add_window("tools");
    wm.float_over("tools", "edit");
    wm.act(&Own::MoveToNextOutput);
    assert_eq!(place(&wm, "tools"), on("A", 1));
    wm.remove_output("B");
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "edit"), on("B", 2));
    assert_eq!(place(&wm, "tools"), on("A", 1));
}

/// A dialog that waits for an answer stays in sight.
#[test]
fn a_dialog_does_not_go_out_of_sight_with_its_window() {
    let mut wm = desk();
    wm.act(&Own::ViewTag(1));
    wm.act(&Own::ViewTag(3));
    wm.remove_output("B");
    wm.add_window("save");
    wm.float_over("save", "edit");
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "edit"), on("B", 2));
    assert_eq!(place(&wm, "save"), on("A", 1));
    assert_eq!(wm.focused(), Some("save"));
}

/// The window with the keyboard goes back to a tag that does not show:
/// the keyboard stays on the output where the person is.
#[test]
fn a_window_that_goes_back_out_of_sight_takes_no_keyboard_along() {
    let mut wm = desk();
    wm.act(&Own::ViewTag(3));
    wm.remove_output("B");
    wm.focus("mail");
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "mail"), on("B", 1));
    assert_eq!(wm.focused(), Some("a"));
}

/// Tiling starts again while the output is away, which comes back
/// after or before the start.
#[test]
fn an_output_comes_back_whole_after_a_restart_of_tiling() {
    for before in [false, true] {
        let mut old = desk();
        let mut group = old.group_meta();
        old.remove_output("B");
        group.extend(old.group_meta());
        let mut new = wm(&[]);
        if before {
            new.set_output("B", B, B);
        }
        new.restore(&group, &old.window_meta());
        new.set_output("B", B, B);
        assert_eq!(place(&new, "mail"), on("B", 1), "{before}");
        assert_eq!(place(&new, "edit"), on("B", 2), "{before}");
        assert_eq!(new.focused(), Some("edit"), "{before}");
        assert_eq!(new.current().unwrap().0, Layout::Fair, "{before}");
    }
}

/// The screen goes while tiling is down, and nobody tells it: its
/// windows showed nowhere, for good.
#[test]
fn a_window_of_an_output_that_went_during_a_restart_shows() {
    let old = desk();
    let mut new = wm(&[]);
    new.restore(&old.group_meta(), &old.window_meta());
    assert_eq!(place(&new, "edit"), on("A", 1));
    assert!(new.shown_windows().contains(&"edit".to_owned()));
    new.set_output("B", B, B);
    assert_eq!(place(&new, "edit"), on("B", 2), "and back again");
}

/// The configuration has fewer tags when the output is back.
#[test]
fn an_output_comes_back_with_the_tags_of_the_configuration() {
    let mut wm = desk();
    wm.remove_output("B");
    let mut config = wm.config.clone();
    config.tags = 1;
    wm.reconfigure(config);
    wm.set_output("B", B, B);
    assert_eq!(place(&wm, "edit"), on("B", 1));
    assert_eq!(wm.current_tag_index(), 0);
}

/// The rects of the windows that show, the lowest first.
fn shown(wm: &mut Wm) -> Vec<(String, [i32; 2], [i32; 2], bool)> {
    wm.end_covered();
    let placed = wm.arrange().into_iter();
    placed
        .filter_map(|p| Some((p.id, p.at?, p.frame, p.states.fullscreen)))
        .collect()
}

/// `film` fills the output `full` and the keyboard is in the window of the
/// other one, by the pointer or by a click.
fn cinema(full: &str, clicked: bool) -> Wm {
    let mut wm = wm(&[]);
    wm.set_output("B", B, B);
    for (id, output) in [
        ("text", if full == "A" { "B" } else { "A" }),
        ("film", full),
    ] {
        wm.current = wm.outputs.iter().position(|o| o.name == output).unwrap();
        wm.add_window(id);
    }
    wm.act(&Own::ToggleFullscreen);
    wm.pointer_focus("text", clicked, true, false);
    wm
}

/// The only output that is left shows `text` in front, with the keyboard.
fn types_in_front(wm: &mut Wm, what: &str) {
    if wm.outputs.len() != 1 {
        return;
    }
    let top = shown(wm).pop();
    assert_eq!(top.map(|t| t.0).as_deref(), Some("text"), "{what}");
    assert_eq!(wm.focused(), Some("text"), "{what}");
}

/// The outputs `go` and `come` back in these orders.
fn trip(mut wm: Wm, go: &str, come: &str, what: &str) {
    let sorted = |wm: &mut Wm| {
        let mut shown = shown(wm);
        shown.sort();
        shown
    };
    let before = sorted(&mut wm);
    for name in go.split(' ') {
        wm.remove_output(name);
        types_in_front(&mut wm, what);
    }
    for name in come.split(' ') {
        let left = if name == "A" { 0 } else { 100 };
        let bar = if name == "A" { 80 } else { 60 };
        wm.set_output(name, [left, 0, 100, 60], [left, 0, 100, bar]);
        types_in_front(&mut wm, what);
    }
    assert_eq!(sorted(&mut wm), before, "{what}");
    assert_eq!(wm.focused(), Some("text"), "{what}");
}

/// A film in full screen lay over the window in which the person typed when
/// a monitor went, and the keys went on into the hidden one. The focus that
/// follows the pointer raises nothing. With the monitors back in any order
/// all is as before.
#[test]
fn what_has_the_keyboard_is_in_front_while_an_output_is_away() {
    let trips = [
        ("B", "B"),
        ("A", "A"),
        ("A B", "A B"),
        ("A B", "B A"),
        ("B A", "A B"),
        ("B A", "B A"),
    ];
    for (full, clicked) in [("A", false), ("A", true), ("B", false), ("B", true)] {
        for (go, come) in trips {
            let what = format!("{full} {clicked} {go} {come}");
            trip(cinema(full, clicked), go, come, &what);
        }
    }
}

/// What the person does meanwhile counts: a film that they took out of the
/// full screen stays so, and a window that they raised stays raised.
#[test]
fn the_person_changes_the_desk_while_a_monitor_is_away() {
    let mut wm = cinema("B", false);
    wm.remove_output("B");
    shown(&mut wm);
    wm.focus("film");
    shown(&mut wm);
    wm.act(&Own::ToggleFullscreen);
    wm.act(&Own::ToggleFullscreen);
    wm.set_output("B", B, B);
    assert_eq!(wm.raised.last().map(String::as_str), Some("film"));
    assert!(!wm.window("film").unwrap().fullscreen);
}

/// Another monitor is another desk: the next trip starts anew.
#[test]
fn another_monitor_starts_another_desk() {
    let mut wm = cinema("B", false);
    wm.remove_output("B");
    shown(&mut wm);
    wm.set_output("C", B, B);
    assert!(wm.desk.is_none());
    wm.remove_output("C");
    assert_eq!(wm.desk.as_ref().unwrap().gone, ["C"]);
}

/// A row of numbers that looks like chance and is the same each time.
struct Dice(u32);

impl Dice {
    fn roll(&mut self, sides: usize) -> usize {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 16) as usize % sides
    }
}

/// Up to six windows on two or three outputs in any state, the last focus by
/// the pointer or by a click.
fn any_desk(dice: &mut Dice) -> Wm {
    let mut wm = wm(&[]);
    wm.set_output("B", B, B);
    if dice.roll(2) == 0 {
        wm.set_output("C", [200, 0, 100, 60], [200, 0, 100, 60]);
    }
    for id in ["1", "2", "3", "4", "5", "6"].iter().take(2 + dice.roll(5)) {
        wm.current = dice.roll(wm.outputs.len());
        wm.add_window(id);
        wm.set_size(id, [30, 20]);
        match dice.roll(6) {
            0 => drop(wm.act(&Own::ToggleFullscreen)),
            1 => drop(wm.act(&Own::ToggleMaximized)),
            2 => drop(wm.act(&Own::ToggleFloating)),
            _ => {}
        }
        shown(&mut wm);
    }
    let on: Vec<String> = shown(&mut wm).into_iter().map(|(id, ..)| id).collect();
    let id = on[dice.roll(on.len())].clone();
    wm.pointer_focus(&id, dice.roll(2) == 0, true, false);
    shown(&mut wm);
    wm
}

/// Outputs go and come in any order, from any desk: the window with the
/// keyboard is on top of its output all the time, and all is as before.
#[test]
fn any_desk_is_the_same_after_its_outputs_were_away() {
    let mut dice = Dice(7);
    for round in 0..1000 {
        let mut wm = any_desk(&mut dice);
        let (before, focused) = (shown(&mut wm), wm.focused().map(String::from));
        let full = format!("{before:?} {focused:?}");
        let areas: Vec<_> = (wm.outputs.iter())
            .map(|o| (o.name.clone(), o.area, o.full))
            .collect();
        let mut away: Vec<_> = Vec::new();
        for _ in 0..=dice.roll(areas.len()) {
            let at = dice.roll(wm.outputs.len());
            let name = wm.outputs[at].name.clone();
            wm.remove_output(&name);
            away.push(areas.iter().find(|a| a.0 == name).unwrap().clone());
            keyed_on_top(&mut wm, &format!("{round} {full}"));
        }
        while !away.is_empty() {
            let (name, area, whole) = away.remove(dice.roll(away.len()));
            wm.set_output(&name, area, whole);
            if !away.is_empty() {
                keyed_on_top(&mut wm, &format!("{round} {full}"));
            }
        }
        let by_id = |mut shown: Vec<_>| {
            shown.sort();
            shown
        };
        let after = shown(&mut wm);
        assert_eq!(by_id(after), by_id(before), "{round} {full}");
        assert_eq!(wm.focused(), focused.as_deref(), "{round} {full}");
    }
}

/// No window lies over the one with the keyboard, but a dialog or one that
/// floats beside it may.
fn keyed_on_top(wm: &mut Wm, what: &str) {
    let shown = shown(wm);
    let Some(focused) = wm.focused().map(String::from) else {
        return;
    };
    let at = shown.iter().position(|(id, ..)| *id == focused);
    let (_, [x, y], [w, h], _) = &shown[at.expect(what)];
    let hides = |(_, [x2, y2], [w2, h2], _): &&(String, [i32; 2], [i32; 2], bool)| {
        x2 <= x && y2 <= y && x2 + w2 >= x + w && y2 + h2 >= y + h
    };
    let over = shown[at.unwrap() + 1..].iter().find(hides);
    assert_eq!(over, None, "{what}: over {focused}");
}

/// A window that lies over the one with the keyboard lies there again.
#[test]
fn a_monitor_that_goes_changes_no_order() {
    let mut wm = wm(&[]);
    wm.set_output("B", B, B);
    wm.act(&Own::FocusNextOutput);
    wm.add_window("wide");
    wm.act(&Own::ToggleMaximized);
    wm.add_window("small");
    wm.set_size("small", [20, 10]);
    wm.act(&Own::ToggleFloating);
    wm.pointer_focus("wide", false, true, false);
    let before = shown(&mut wm);
    wm.remove_output("B");
    wm.set_output("B", B, B);
    assert_eq!(shown(&mut wm), before);
}
