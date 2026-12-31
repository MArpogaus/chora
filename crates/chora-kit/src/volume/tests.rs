use std::os::unix::fs::PermissionsExt;

use super::*;

#[test]
fn the_answer_of_wpctl_reads_as_a_volume() {
    let volume = |percent, muted| Some(Volume { percent, muted });
    assert_eq!(parse("Volume: 0.40\n"), volume(40, false));
    assert_eq!(parse("Volume: 0.55 [MUTED]\n"), volume(55, true));
    assert_eq!(parse("Volume: 1.00"), volume(100, false));
    assert_eq!(parse(""), None);
    assert_eq!(parse("Translate ID error"), None);
}

#[test]
fn every_reading_has_plain_words_in_english_and_german() {
    let level = |percent, muted| Reading::Level(Volume { percent, muted });
    for (reading, en, de) in [
        (level(40, false), "40%", "40%"),
        (level(40, true), "Muted", "Stumm"),
        (Reading::NoWpctl, "Sound unavailable", "Ton nicht verfügbar"),
        (
            Reading::NoOutput,
            "Sound unavailable",
            "Ton nicht verfügbar",
        ),
        (
            Reading::NoAnswer,
            "Sound unavailable",
            "Ton nicht verfügbar",
        ),
        (Reading::Failed, "Change failed", "Änderung fehlgeschlagen"),
    ] {
        assert_eq!(reading.words(Language::En), en);
        assert_eq!(reading.words(Language::De), de);
    }
}

#[test]
fn the_reason_of_no_sound_is_a_detail() {
    assert_eq!(
        Reading::NoWpctl.why(Language::En).as_deref(),
        Some("wpctl not found")
    );
    assert_eq!(
        Reading::NoOutput.why(Language::De).as_deref(),
        Some("Kein Ausgabegerät")
    );
    assert_eq!(
        Reading::NoAnswer.why(Language::En).as_deref(),
        Some("No answer")
    );
    assert_eq!(Reading::Failed.why(Language::En), None);
}

#[test]
fn a_change_never_goes_past_full() {
    let sink = |args: &[&str]| args.iter().map(|a| (*a).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        calls(Change::Up),
        [
            sink(&["set-mute", SINK, "0"]),
            sink(&["set-volume", "-l", "1.0", SINK, "5%+"])
        ]
    );
    assert_eq!(calls(Change::Down), [sink(&["set-volume", SINK, "5%-"])]);
    assert_eq!(calls(Change::Mute), [sink(&["set-mute", SINK, "toggle"])]);
    assert_eq!(
        calls(Change::Set(150)),
        [
            sink(&["set-mute", SINK, "0"]),
            sink(&["set-volume", SINK, "100%"])
        ]
    );
}

#[test]
fn the_last_level_of_a_drag_takes_the_place_of_the_others() {
    let set = |percent| Job::Change(Change::Set(percent), false);
    let jobs = [
        set(10),
        set(20),
        Job::Change(Change::Mute, false),
        set(30),
        set(40),
        Job::Read,
    ];
    let left: Vec<_> = worth(jobs.into_iter().zip(1..))
        .into_iter()
        .map(|(job, _)| match job {
            Job::Read => None,
            Job::Change(change, _) => Some(change),
        })
        .collect();
    let want = [Change::Set(20), Change::Mute, Change::Set(40)];
    assert_eq!(left, [want.map(Some).as_slice(), &[None]].concat());
}

#[test]
fn a_call_ends_after_its_wait() {
    let sh = PathBuf::from("/bin/sh");
    let args = |code: &str| vec!["-c".to_owned(), code.to_owned()];
    let wait = Duration::from_millis(300);
    assert_eq!(run(&sh, &args("echo hi"), wait), Ran::Done("hi\n".into()));
    assert_eq!(run(&sh, &args("exit 3"), wait), Ran::Refused);
    let start = Instant::now();
    assert_eq!(run(&sh, &args("sleep 5"), wait), Ran::Hung);
    assert!(
        start.elapsed() < Duration::from_secs(2),
        "{:?}",
        start.elapsed()
    );
    let missing = PathBuf::from("/no/such/wpctl");
    assert_eq!(run(&missing, &[], wait), Ran::Missing);
}

/// A stand-in of `wpctl` in a directory of its own: `code` runs for
/// every call.
fn fake_wpctl(name: &str, code: &str) -> (crate::testing::TempDir, PathBuf) {
    let dir = crate::testing::TempDir::new(&format!("chora-wpctl-{name}"));
    let path = dir.join("wpctl");
    std::fs::write(&path, format!("#!/bin/sh\n{code}\n")).expect("a stand-in");
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).expect("mode");
    (dir, path)
}

fn next(mixer: &Mixer) -> Option<Reading> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(3) {
        if let Some(reading) = mixer.take() {
            return Some(reading);
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    None
}

#[test]
fn the_mixer_reads_off_the_main_loop_and_names_each_failure() {
    let wait = Duration::from_millis(300);
    let (_ok_dir, ok) = fake_wpctl(
        "ok",
        r#"case "$1" in get-volume) echo 'Volume: 0.30' ;; esac"#,
    );
    let mixer = Mixer::with(ok, "test", wait);
    let start = Instant::now();
    mixer.refresh();
    assert!(
        start.elapsed() < Duration::from_millis(50),
        "returns at once"
    );
    let thirty = Volume {
        percent: 30,
        muted: false,
    };
    assert_eq!(next(&mixer), Some(Reading::Level(thirty)));
    assert_eq!(mixer.take(), None, "a reading comes once");
    let (_none_dir, none) = fake_wpctl("none", "echo 'Translate ID error' >&2; exit 1");
    let mixer = Mixer::with(none, "test", wait);
    mixer.refresh();
    assert_eq!(next(&mixer), Some(Reading::NoOutput));
    let (_refused_dir, refused) = fake_wpctl(
        "refused",
        r#"case "$1" in get-volume) echo 'Volume: 0.30' ;; *) exit 1 ;; esac"#,
    );
    let mixer = Mixer::with(refused, "test", wait);
    mixer.change(Change::Up, false);
    assert_eq!(next(&mixer), Some(Reading::Failed));
    let (_hung_dir, hung) = fake_wpctl("hung", "sleep 5");
    let mixer = Mixer::with(hung, "test", wait);
    mixer.refresh();
    assert_eq!(next(&mixer), Some(Reading::NoAnswer));
    let mixer = Mixer::with("/no/such/wpctl".into(), "test", wait);
    mixer.refresh();
    assert_eq!(next(&mixer), Some(Reading::NoWpctl));
}

/// Every view was a step behind: a click on Mute showed the old level until
/// the next look at the mixer (round 1 of the simulated users, 12-24).
#[test]
fn a_change_tells_its_level_at_once_and_an_older_reading_is_not_heard() {
    let level = |percent, muted| Reading::Level(Volume { percent, muted });
    let mut shared = Shared::default();
    shared.change(Change::Mute);
    assert_eq!(shared.newest, None, "the level is not known yet");
    shared.read(level(30, false), 1);
    for (change, want) in [
        (Change::Mute, level(30, true)),
        (Change::Down, level(25, true)),
        (Change::Up, level(30, false)),
        (Change::Set(98), level(98, false)),
        (Change::Up, level(100, false)),
    ] {
        shared.change(change);
        assert_eq!(shared.newest.take(), Some(want), "{change:?}");
    }
    shared.read(level(30, false), 5);
    assert_eq!(shared.newest, None, "it began before the last change");
    shared.read(level(100, false), 6);
    assert_eq!(shared.newest, Some(level(100, false)));
    shared.read(Reading::Failed, 6);
    shared.change(Change::Up);
    assert_eq!(shared.newest, None, "no guess after a failure");
}

/// Who shows the volume elsewhere hears of a change once `wpctl` made it,
/// and nothing of a reading.
#[test]
fn a_change_is_told_after_wpctl_made_it() {
    static TOLD: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let told = || TOLD.load(std::sync::atomic::Ordering::SeqCst);
    let (dir, program) = fake_wpctl(
        "telling",
        "case $1 in get-volume) echo 'Volume: 0.40' ;; *) read -r _ <\"$(dirname \"$0\")/go\" ;; esac",
    );
    let fifo = dir.join("go");
    let made = Command::new("mkfifo").arg(&fifo).status().unwrap();
    assert!(made.success());
    let mixer = Mixer::start(program, "test", Duration::from_secs(10), || {
        TOLD.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    });
    mixer.refresh();
    assert!(next(&mixer).is_some());
    mixer.change(Change::Down, false);
    assert_eq!(told(), 0, "wpctl still works on it");
    std::fs::write(&fifo, "go\n").unwrap();
    let end = Instant::now() + Duration::from_secs(10);
    while told() == 0 && Instant::now() < end {
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(told(), 1);
}
