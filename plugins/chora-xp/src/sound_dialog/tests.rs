use chora_kit::volume::Volume;

use super::*;
use crate::dialog::tests::{preview, theme};

const LEVEL: Reading = Reading::Level(Volume {
    percent: 40,
    muted: false,
});

fn open(reading: Reading) -> SoundDialog {
    let choice = Choice {
        sounds: true,
        speaker: true,
    };
    let sources = (None, vec![Sound::Logon]);
    SoundDialog::new(choice, reading, sources, [0, 0, 1280, 770])
}

fn click(panel: &mut SoundDialog, name: &str) -> Click<Ask> {
    panel.click(&Hit::Control(name.into(), [1, 1]))
}

/// The slider, its keys and Mute change the sound at once; OK does not take
/// the volume a second time.
#[test]
fn the_volume_changes_while_the_dialog_is_open() {
    let mut panel = open(LEVEL);
    let end = Hit::Control("volume".into(), [SLIDER[2], 5]);
    assert_eq!(panel.click(&end), Click::Own(Ask::Volume(Change::Set(100))));
    assert_eq!(panel.click(&end), Click::Redraw, "the same place");
    let key = |stroke| Hit::Key("volume".into(), stroke);
    let less = Click::Own(Ask::Volume(Change::Set(100 - STEP)));
    assert_eq!(panel.click(&key(Stroke::Down)), less);
    assert_eq!(
        panel.click(&key(Stroke::Up)),
        Click::Own(Ask::Volume(Change::Set(100)))
    );
    assert_eq!(
        click(&mut panel, "mute"),
        Click::Own(Ask::Volume(Change::Mute))
    );
    let same = panel.applied;
    assert_eq!(click(&mut panel, "ok"), Click::Own(Ask::Apply(same, true)));
}

/// Without a level the slider and Mute are gray, and they come back with
/// the next reading.
#[test]
fn a_mixer_without_a_level_grays_the_volume() {
    let (theme, cache) = theme("sound-gray");
    let grays = |panel: &SoundDialog| -> Vec<bool> {
        let page = panel.page(&theme);
        let of = |name: &str| page.controls.iter().find(|c| c.name == name);
        ["volume", "mute"]
            .map(|name| of(name).expect("a control").enabled)
            .into()
    };
    let mut panel = open(Reading::NoOutput);
    assert_eq!(grays(&panel), [false, false]);
    assert_eq!(click(&mut panel, "mute"), Click::Redraw);
    assert!(panel.told(LEVEL));
    assert!(!panel.told(LEVEL), "nothing new");
    assert_eq!(grays(&panel), [true, true]);
    assert!(panel.told(Reading::NoWpctl));
    assert_eq!(grays(&panel), [false, false]);
    let _ = std::fs::remove_dir_all(cache);
}

/// The box on Voice switches the helper at once, and is gray without a
/// voice agent.
#[test]
fn the_voice_tab_lets_the_helper_listen_or_not() {
    let (theme, cache) = theme("sound-voice");
    let mut panel = open(LEVEL);
    assert_eq!(click(&mut panel, "tab-2"), Click::Redraw);
    let enabled = |panel: &SoundDialog| {
        let page = panel.page(&theme);
        (page.controls.iter()).any(|c| c.name == "listens" && c.enabled)
    };
    assert!(!enabled(&panel));
    assert_eq!(click(&mut panel, "listens"), Click::Redraw);
    assert!(panel.listens(Some(true)) && enabled(&panel));
    let off = Click::Own(Ask::Listen(false));
    assert_eq!(click(&mut panel, "listens"), off);
    assert!(panel.listens(Some(false)));
    let on = Click::Own(Ask::Listen(true));
    assert_eq!(click(&mut panel, "listens"), on);
    let _ = std::fs::remove_dir_all(cache);
}

/// The arrow plays the chosen event, if the session has its sound and the
/// scheme has sounds.
#[test]
fn an_event_of_the_list_plays() {
    let mut panel = open(LEVEL);
    assert_eq!(click(&mut panel, "play"), Click::Redraw, "none is chosen");
    let row = |row: i32| Hit::Control("events".into(), [40, 4 + row * ROW]);
    panel.click(&row(2));
    assert_eq!(
        click(&mut panel, "play"),
        Click::Own(Ask::Play(Sound::Logon))
    );
    panel.click(&Hit::Key("events".into(), Stroke::Up));
    assert_eq!(panel.event, Some(1));
    assert_eq!(click(&mut panel, "play"), Click::Redraw, "no such file");
    panel.click(&row(2));
    panel.set_scheme(false);
    assert_eq!(click(&mut panel, "play"), Click::Redraw, "no sounds");
    panel.click(&row(4));
    assert_eq!(panel.event, Some(2), "a place below the rows chooses none");
}

/// Apply takes the scheme and the speaker, and is gray until one changes.
#[test]
fn apply_takes_the_scheme_and_the_speaker() {
    let (theme, cache) = theme("sound-apply");
    let ready = |panel: &SoundDialog| {
        let page = panel.page(&theme);
        page.controls.iter().any(|c| c.name == "apply" && c.enabled)
    };
    let mut panel = open(LEVEL);
    assert!(!ready(&panel));
    let Click::List(_, rows) = click(&mut panel, "scheme") else {
        panic!("the schemes open");
    };
    let row = |name, sounds| Entry::item(name, Act::Scheme(sounds));
    let want = [
        row("Windows Default", true).checked(true),
        row("No Sounds", false),
    ];
    assert_eq!(rows, want);
    panel.set_scheme(false);
    click(&mut panel, "speaker");
    assert!(ready(&panel));
    let want = Choice {
        sounds: false,
        speaker: false,
    };
    assert_eq!(
        click(&mut panel, "apply"),
        Click::Own(Ask::Apply(want, false))
    );
    panel.applied();
    assert!(!ready(&panel));
    assert_eq!(click(&mut panel, "cancel"), Click::Close);
    assert_eq!(panel.click(&Hit::Close), Click::Close);
    let _ = std::fs::remove_dir_all(cache);
}

/// No text of the page ends in an ellipsis.
#[test]
fn the_texts_fit_their_places() {
    let (theme, cache) = theme("sound-texts");
    let mut panel = open(LEVEL);
    for tab in [0, 1] {
        panel.tab = tab;
        let body = panel.page(&theme).body.expect("a page has a body");
        let cut = crate::sheets::tests::clipped_text_findings(&theme, &body);
        assert!(cut.is_empty(), "{cut:?}");
    }
    let _ = std::fs::remove_dir_all(cache);
}

#[test]
fn the_tabs_look_like_xp() {
    let (mut theme, cache) = theme("sound-dialog");
    let mut panel = open(LEVEL);
    panel.event = Some(2);
    for (tab, name) in [(0, "sound-volume"), (1, "sound-events")] {
        panel.tab = tab;
        let page = panel.page(&theme);
        panel.dialog.create(&mut theme, "root", page);
        preview(&mut theme, &panel.dialog, name);
    }
    let _ = std::fs::remove_dir_all(cache);
}
