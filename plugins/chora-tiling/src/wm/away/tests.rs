//! Outputs that come and go.

use super::super::{Layout, Own, Placement, Wm, tests::wm};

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

/// A film in full screen came from the monitor that went, over the window
/// in which the person typed, and the keys went on into the hidden one. The
/// focus that follows the pointer raises nothing.
#[test]
fn what_has_the_keyboard_is_in_front_when_an_output_goes() {
    for clicked in [false, true] {
        let mut wm = wm(&["a", "b"]);
        wm.set_output("B", B, B);
        wm.act(&Own::FocusNextOutput);
        wm.add_window("film");
        wm.act(&Own::ToggleFullscreen);
        wm.pointer_focus("a", clicked, true, false);
        let relaid = |wm: &mut Wm| {
            wm.end_covered();
            wm.arrange()
        };
        let film = |placed: &[Placement]| placed.iter().find(|p| p.id == "film").cloned();
        let before = film(&relaid(&mut wm)).unwrap();
        assert!(before.states.fullscreen);
        wm.remove_output("B");
        assert_eq!(wm.focused(), Some("a"));
        let placed = relaid(&mut wm);
        assert!(
            !film(&placed).unwrap().states.fullscreen,
            "clicked {clicked}"
        );
        wm.set_output("B", B, B);
        let after = film(&relaid(&mut wm));
        assert_eq!(after, Some(before), "it fills its monitor again");
        assert_eq!(wm.focused(), Some("a"));
    }
}

/// A film that has the keyboard stays in front, and one that the person
/// took out of the full screen meanwhile does not fill the monitor again.
#[test]
fn a_film_with_the_keyboard_stays_in_front() {
    let mut wm = wm(&["a", "b"]);
    wm.set_output("B", B, B);
    wm.act(&Own::FocusNextOutput);
    wm.add_window("film");
    wm.act(&Own::ToggleFullscreen);
    wm.remove_output("B");
    wm.end_covered();
    let top = wm.arrange().pop().unwrap();
    assert!(top.id == "film" && top.states.fullscreen);
    wm.act(&Own::ToggleFullscreen);
    wm.set_output("B", B, B);
    assert!(wm.arrange().iter().all(|p| !p.states.fullscreen));
}
