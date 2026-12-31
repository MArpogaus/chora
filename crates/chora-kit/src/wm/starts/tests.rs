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
    let new = Created::of(&event)?;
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
/// takes its place brings no token to tell so. It is theirs, however long it
/// takes, unless the core tells of a press since the picture came. A core
/// before `pressed_ms` tells nothing.
#[test]
fn a_person_who_waits_gets_the_window_after_the_picture() {
    let long = LATE * 4;
    for (pid, pressed, late) in [
        (SLOW, None, false),
        (3, None, false),
        (3, Some(long * 2), false),
        (3, Some(long / 2), true),
        (SLOW, Some(long / 2), true),
    ] {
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
        starts.last[0].picture = Some((ago(long), ago(long / 2)));
        let window = Created {
            pid: Some(pid),
            pressed,
            ..Created::of(&created_by("b", "app", None, None)).unwrap()
        };
        starts.windows.insert("b".into(), (pid, Instant::now()));
        assert_eq!(starts.comes(&window), Some((late, 7)), "{pressed:?}");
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
    starts.last[1].picture = Some((ago(NEXT), ago(NEXT)));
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

/// What `surface.created` says of a window: its id and process, its token,
/// `asked` and `pressed_ms`.
type Says<'a> = (&'a str, u32, Option<&'a str>, bool, Option<u64>);

/// A start as the core tells it, moment by moment: `t` is the time since the
/// start, in milliseconds.
struct Moments {
    starts: Starts<u8>,
    t: u64,
}

impl Moments {
    fn new() -> Self {
        let mut starts = Starts::default();
        assert_eq!(comes(&mut starts, "e", EDITOR, None), None);
        starts.hear(&focus_changed(Some("e")));
        starts.note("t", Instant::now(), 7);
        Self { starts, t: 0 }
    }

    /// The time goes on to `t`: everything before it lies further back.
    fn at(&mut self, t: u64) {
        let by = Duration::from_millis(t - self.t);
        self.t = t;
        let back = |at: &mut Instant| *at = at.checked_sub(by).unwrap();
        for start in &mut self.starts.last {
            back(&mut start.at);
            if let Some((came, went)) = &mut start.picture {
                back(came);
                back(went);
            }
        }
        for (_, came) in self.starts.windows.values_mut() {
            back(came);
        }
    }

    /// A window comes; whether it is late. It has the keyboard when not.
    fn comes(&mut self, t: u64, (id, process, token, press, ago): Says<'_>) -> Option<bool> {
        self.at(t);
        let mut event = created_by(id, "app", None, token);
        if let Event::SurfaceCreated {
            pid,
            asked,
            pressed_ms,
            ..
        } = &mut event
        {
            (*pid, *asked, *pressed_ms) = (Some(process), press, ago);
        }
        self.starts.hear(&event);
        let new = Created::of(&event).unwrap();
        let late = self.starts.comes(&new).map(|(late, _)| late);
        if late != Some(true) {
            self.starts.hear(&focus_changed(Some(id)));
        }
        late
    }

    fn goes(&mut self, t: u64, id: &str) {
        self.at(t);
        goes(&mut self.starts, id);
        self.starts.hear(&focus_changed(Some("e")));
    }
}

/// A warm Writer, as measured: its first picture came before the first key
/// of a person who then typed on, its document 0.9 s after the start. Each
/// later window took the keyboard. A person who only waits gets them all.
#[test]
fn a_warm_writer_leaves_the_words_where_they_are() {
    let start = 10;
    for types in [true, false] {
        let mut writer = Moments::new();
        let ago = |t: u64, key: u64| Some(if types { t - key } else { t + start });
        let picture = ("a", 2, Some("t"), true, Some(330 + start));
        assert_eq!(writer.comes(330, picture), Some(false), "they waited");
        writer.goes(560, "a");
        let second = writer.comes(720, ("b", 3, None, false, ago(720, 450)));
        assert_eq!(second, Some(types), "the second picture");
        writer.goes(800, "b");
        let document = writer.comes(910, ("c", 3, None, false, ago(910, 450)));
        assert_eq!(document, Some(types), "the document");
        let welcome = writer.comes(1750, ("d", 3, None, false, ago(1750, 1650)));
        let theirs = if types { Some(true) } else { None };
        assert_eq!(welcome, theirs, "Welcome goes with the document");
    }
}

/// The document comes before the look has given the keyboard back from the
/// picture: the window before it is still in use. One that the person left
/// for the desktop is not.
#[test]
fn a_window_is_in_use_while_it_waits_for_its_keyboard() {
    let mut starts = typing(Duration::ZERO);
    assert!(starts.in_use());
    starts.hear(&focus_changed(Some("a")));
    starts.hear(&focus_changed(None));
    assert!(!starts.in_use(), "nothing went yet");
    goes(&mut starts, "a");
    assert!(starts.in_use(), "the picture went");
    let mut starts = typing(Duration::ZERO);
    starts.hear(&focus_changed(None));
    goes(&mut starts, "a");
    assert!(!starts.in_use(), "the picture had no keyboard");
}
