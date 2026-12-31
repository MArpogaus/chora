//! Which start a new window belongs to.

use super::*;
use crate::{
    testing::{created_by, focus_changed},
    wm::LATE,
};

const EDITOR: u32 = 1;
const SLOW: u32 = 2;

fn ago(time: Duration) -> Instant {
    Instant::now().checked_sub(time).unwrap()
}

/// The window `id` of a process comes: the home of its start, and whether
/// it is late.
fn comes(starts: &mut Starts<u8>, id: &str, pid: u32, token: Option<&str>) -> Option<(u8, bool)> {
    let mut event = created_by(id, "app", None, token);
    if let Event::SurfaceCreated { pid: of, .. } = &mut event {
        *of = Some(pid);
    }
    starts.hear(&event);
    let new = Created::of(&event).unwrap();
    (starts.comes(&new)).map(|(late, home)| (home, late))
}

fn goes(starts: &mut Starts<u8>, id: &str) {
    starts.hear(&Event::SurfaceDestroyed { surface: id.into() });
}

/// A person types in the editor `e`, and a program that they started so
/// long ago from the program list at home 7 shows the window `a`.
fn typing(took: Duration) -> Starts<u8> {
    let mut starts = Starts::default();
    assert_eq!(comes(&mut starts, "e", EDITOR, None), None);
    starts.hear(&focus_changed(Some("e")));
    starts.note("list", ago(took), 1);
    starts.note("t", ago(took), 7);
    let late = took >= LATE;
    assert_eq!(comes(&mut starts, "a", SLOW, Some("t")), Some((7, late)));
    starts
}

#[test]
fn each_window_of_a_late_program_is_late_until_the_person_goes_to_it() {
    let mut starts = typing(LATE);
    assert_eq!(comes(&mut starts, "b", SLOW, None), Some((7, true)));
    assert_eq!(comes(&mut starts, "f", EDITOR, None), None, "a dialog");
    assert_eq!(comes(&mut starts, "x", 3, None), None, "not known");
    starts.hear(&focus_changed(Some("b")));
    starts.hear(&focus_changed(Some("e")));
    assert_eq!(comes(&mut starts, "d", SLOW, None), None, "seen");
}

/// Inkscape shows a picture and closes it, and its window brings the same
/// token: it belongs to the start, also when the picture came soon and
/// had the keyboard for its moment.
#[test]
fn the_window_after_a_picture_belongs_to_the_start() {
    for (took, token) in [(LATE, Some("t")), (LATE, None), (LATE / 2, None)] {
        let mut starts = typing(took);
        if took < LATE {
            starts.hear(&focus_changed(Some("a")));
        }
        goes(&mut starts, "a");
        starts.hear(&focus_changed(Some("e")));
        starts.last[1].at = ago(LATE);
        assert_eq!(comes(&mut starts, "b", SLOW, token), Some((7, true)));
    }
}

/// The person waits: they asked for the picture, and the window that
/// takes its place brings no token to tell so. When it takes long again, they
/// went on typing meanwhile, as far as anybody knows.
#[test]
fn a_person_who_waits_gets_the_window_after_the_picture() {
    let soon = LATE / 2;
    for (pid, since) in [(SLOW, soon), (3, soon), (SLOW, LATE), (3, LATE)] {
        let mut starts = Starts::default();
        starts.note("t", ago(LATE), 7);
        let mut event = created_by("a", "app", None, Some("t"));
        if let Event::SurfaceCreated { pid, asked, .. } = &mut event {
            (*pid, *asked) = (Some(SLOW), true);
        }
        starts.hear(&event);
        let picture = starts.comes(&Created::of(&event).unwrap());
        assert_eq!(picture, Some((false, 7)));
        starts.hear(&focus_changed(Some("a")));
        goes(&mut starts, "a");
        starts.last[0].picture = Some(ago(since));
        let late = since == LATE;
        assert_eq!(comes(&mut starts, "b", pid, None), Some((7, late)));
    }
}

/// The picture of `LibreOffice` comes from a process of its own; its next
/// window names no start.
#[test]
fn the_first_window_of_another_process_follows_a_picture() {
    let picture = || {
        let mut starts = typing(LATE);
        goes(&mut starts, "a");
        starts
    };
    let mut starts = picture();
    assert_eq!(comes(&mut starts, "f", EDITOR, None), None, "a dialog");
    assert_eq!(comes(&mut starts, "b", 3, None), Some((7, true)));
    assert_eq!(comes(&mut starts, "c", 3, None), Some((7, true)));
    assert_eq!(comes(&mut starts, "d", 4, None), None, "one process");

    let mut starts = picture();
    starts.last[1].picture = Some(ago(NEXT));
    assert_eq!(comes(&mut starts, "b", 3, None), None, "long after it");

    let mut starts = picture();
    starts.note("u", Instant::now(), 8);
    assert_eq!(comes(&mut starts, "b", 3, None), None, "another waits");
    assert_eq!(comes(&mut starts, "c", 4, Some("v")), None, "a token");
}

#[test]
fn a_start_is_forgotten_after_its_time() {
    let mut starts = typing(LATE);
    starts.note("old", ago(KNOWN), 8);
    assert_eq!(comes(&mut starts, "b", 3, Some("old")), None);
    starts.last[1].at = ago(KNOWN);
    let dialog = comes(&mut starts, "c", SLOW, None);
    assert_eq!(dialog, Some((7, true)), "nobody was there yet");
}

/// A program that runs already gets another start: that one counts now.
#[test]
fn a_new_start_of_the_program_counts() {
    let mut starts = typing(LATE);
    starts.note("again", Instant::now(), 9);
    let again = Some((9, false));
    assert_eq!(comes(&mut starts, "b", SLOW, Some("again")), again);
    assert_eq!(comes(&mut starts, "c", SLOW, None), again);
}

/// The person works in one window of a program and starts another one,
/// which comes late: the dialogs of the first go on as before.
#[test]
fn a_program_in_use_is_not_late() {
    let mut starts = typing(LATE);
    starts.hear(&focus_changed(Some("a")));
    starts.note("u", ago(LATE), 9);
    assert_eq!(comes(&mut starts, "b", SLOW, Some("u")), Some((9, true)));
    assert_eq!(comes(&mut starts, "c", SLOW, None), None);
}
