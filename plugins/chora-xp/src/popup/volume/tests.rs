use super::*;

const LEVEL: Level = Level {
    percent: 40,
    muted: false,
};

fn open(tag: &str) -> (Volume, Theme, std::path::PathBuf) {
    let (theme, cache) = crate::dialog::tests::theme(tag);
    let area = [0, 0, 1280, 800];
    (Volume::new(LEVEL, [1200, 770], area), theme, cache)
}

fn point(volume: &Volume, [x, y]: [i32; 2]) -> [f64; 2] {
    [f64::from(volume.at[0] + x), f64::from(volume.at[1] + y)]
}

#[test]
fn the_control_stands_on_the_taskbar_and_stays_on_the_screen() {
    let area = [0, 0, 1280, 800];
    assert_eq!(Volume::new(LEVEL, [1200, 770], area).at, [1119, 634]);
    assert_eq!(Volume::new(LEVEL, [40, 770], area).at, [0, 634]);
}

/// The popup set the level at the release: the thumb stood still under
/// the pointer until then (12-24).
#[test]
fn the_sound_follows_the_thumb_during_the_drag() {
    let (mut volume, mut theme, _cache) = open("volume-drag");
    let thumb = volume.thumb_top();
    let grip = point(&volume, [40, thumb + 2]);
    assert_eq!(volume.press(&mut theme, grip).act, None, "taken, not moved");
    assert!(volume.dragging());
    let half = point(&volume, [40, thumb + 2 - WAY / 2]);
    let done = volume.drag(&mut theme, half);
    assert_eq!(done.act, Some(Act::Volume(Change::Set(90))));
    assert_eq!(volume.drag(&mut theme, half).act, None, "once a level");
    let above = point(&volume, [300, -200]);
    let done = volume.drag(&mut theme, above);
    assert_eq!(done.act, Some(Act::Volume(Change::Set(100))));
    let done = volume.release(&mut theme, above);
    assert_eq!((done.act, done.closes), (None, false), "it stays open");
    assert!(!volume.dragging());
}

#[test]
fn a_press_on_the_groove_brings_the_thumb() {
    let (mut volume, mut theme, _cache) = open("volume-groove");
    let foot = point(&volume, [40, GROOVE[1] + GROOVE[3] - 1]);
    let done = volume.press(&mut theme, foot);
    assert_eq!(done.act, Some(Act::Volume(Change::Set(0))));
    let beside = point(&volume, [4, 60]);
    let _ = volume.release(&mut theme, beside);
    assert_eq!(volume.press(&mut theme, beside), Done::default());
}

#[test]
fn mute_turns_at_the_release_on_its_box() {
    let (mut volume, mut theme, _cache) = open("volume-mute");
    let mute = point(&volume, [15, 122]);
    assert_eq!(volume.press(&mut theme, mute).act, None);
    let away = point(&volume, [40, 60]);
    assert_eq!(volume.release(&mut theme, away).act, None, "let go beside");
    let _ = volume.press(&mut theme, mute);
    let done = volume.release(&mut theme, mute);
    assert_eq!(done.act, Some(Act::Volume(Change::Mute)));
    assert!(volume.level.muted());
    let _ = volume.key(&mut theme, "Tab");
    let done = volume.key(&mut theme, "Up");
    assert_eq!(done.act, Some(Act::Volume(Change::Set(45))), "it unmutes");
}

#[test]
fn the_keys_of_a_slider_and_of_a_check_box_work() {
    let (mut volume, mut theme, _cache) = open("volume-keys");
    for (key, level) in [
        ("Up", 45),
        ("Next", 25),
        ("Home", 100),
        ("Prior", 100),
        ("End", 0),
        ("Down", 0),
    ] {
        let _ = volume.key(&mut theme, key);
        assert_eq!(volume.level.percent(), level, "{key}");
    }
    let _ = volume.key(&mut theme, "Tab");
    let done = volume.key(&mut theme, "space");
    assert_eq!(done.act, Some(Act::Volume(Change::Mute)));
    assert!(volume.key(&mut theme, "Escape").closes);
}

/// The answers to the levels on the way come after the last one was
/// set: they moved the thumb back and forth.
#[test]
fn a_late_answer_does_not_move_the_thumb_back() {
    let (mut volume, mut theme, _cache) = open("volume-late");
    let level = |percent| {
        Reading::Level(Level {
            percent,
            muted: false,
        })
    };
    let _ = volume.set(&mut theme, 80);
    assert_eq!(volume.show(&mut theme, level(60)), Vec::new());
    assert_eq!(volume.level.percent(), 80);
    assert_eq!(volume.show(&mut theme, level(80)), Vec::new());
    assert_eq!(volume.show(&mut theme, level(30)).len(), 2, "a new one");
    assert_eq!(volume.level.percent(), 30);
    assert_eq!(volume.show(&mut theme, Reading::Failed), Vec::new());
}
