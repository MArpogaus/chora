//! Sounds and Audio Devices Properties, 404 by 455 pixels as on XP, with
//! three of its tabs:
//!
//! - Volume: the level of the output, which the sound follows while the
//!   thumb moves, Mute, and the speaker of the taskbar;
//! - Sounds: the sound scheme, which is XP's or none, and the events with
//!   a sound, each of which plays;
//! - Voice: whether the helper listens to the microphone, at once.
//!
//! What chora-xp lacks is gray: the volume of each speaker and source,
//! other schemes and other sounds for an event. OK and Apply take the
//! scheme and the speaker of the taskbar; the volume changes at once.

use std::path::PathBuf;

use chora_kit::{
    volume::{Change, Reading, STEP},
    words::Language,
};

use crate::{
    context::{Act, Entry},
    dialog::{self, BLACK, BLUE, Click, Control, Dialog, Hit, Page, Stroke},
    level::{Shown, percent_at},
    sound::Sound,
    text::{Font, Text},
    theme::{Picture, Rect, Theme},
};

/// The client area.
const SIZE: [i32; 2] = [398, 423];
/// The white page below the tabs.
const PAGE: Rect = [6, 27, 384, 358];
const TABS: [&str; 3] = ["Volume", "Sounds", "Voice"];
/// The slider of the volume, with a tick for each tenth.
const SLIDER: Rect = [78, 116, 190, 26];
const TICKS: i32 = 11;
/// The scheme, the list of the events and the sound of the chosen one.
const SCHEME: Rect = [21, 97, 356, 21];
const LIST: Rect = [21, 215, 356, 92];
const ROW: i32 = 17;
const FILE: Rect = [21, 332, 241, 21];
const PLAY: Rect = [268, 331, 23, 23];
/// The names of the schemes: with sounds and without.
const SCHEMES: [(&str, bool); 2] = [("Windows Default", true), ("No Sounds", false)];

/// The title of the dialog, which its task button shows.
pub const WINDOW_TITLE: &str = "Sounds and Audio Devices Properties";

/// What OK and Apply take.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Choice {
    /// XP's sounds play.
    pub sounds: bool,
    /// The speaker shows in the taskbar.
    pub speaker: bool,
}

/// What a click asks the window manager to do.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    /// Change the volume, and show the page again.
    Volume(Change),
    /// Play the sound of an event.
    Play(Sound),
    /// Have the helper listen to the microphone or not.
    Listen(bool),
    /// Take the choice, and close the dialog or not.
    Apply(Choice, bool),
}

/// The open dialog.
pub struct SoundDialog {
    /// The window.
    pub dialog: Dialog,
    /// The tab that shows.
    pub tab: usize,
    applied: Choice,
    shown: Choice,
    /// What the mixer told last.
    reading: Reading,
    /// The level, while there is one.
    level: Option<Shown>,
    /// The event of the list that is chosen.
    event: Option<usize>,
    /// The events whose sound the session can play.
    playable: Vec<Sound>,
    /// The icon of the output.
    icon: Option<PathBuf>,
    /// Whether the helper listens to the microphone; none without a voice
    /// agent.
    hears: Option<bool>,
}

impl SoundDialog {
    /// The dialog for the choice of the session, in the middle of a work
    /// area.
    pub fn new(
        choice: Choice,
        reading: Reading,
        (icon, playable): (Option<PathBuf>, Vec<Sound>),
        area: Rect,
    ) -> Self {
        let mut panel = Self {
            dialog: Dialog::new("sound", WINDOW_TITLE, SIZE, area),
            tab: 0,
            applied: choice,
            shown: choice,
            reading,
            level: None,
            event: None,
            playable,
            icon,
            hears: None,
        };
        panel.told(reading);
        panel
    }

    /// The mixer has a reading. Whether the page changes.
    pub fn told(&mut self, reading: Reading) -> bool {
        let before = std::mem::replace(&mut self.reading, reading);
        let Reading::Level(level) = reading else {
            return self.level.take().is_some() || before != reading;
        };
        if let Some(shown) = &mut self.level {
            return shown.told(level);
        }
        self.level = Some(Shown::new(level));
        true
    }

    /// The voice agent hears the microphone, does not, or is not there.
    /// Whether the page changes.
    pub fn listens(&mut self, hears: Option<bool>) -> bool {
        std::mem::replace(&mut self.hears, hears) != hears
    }

    /// The settings took the choice.
    pub const fn applied(&mut self) {
        self.applied = self.shown;
    }

    /// A row of the list of the schemes.
    pub const fn set_scheme(&mut self, sounds: bool) {
        self.shown.sounds = sounds;
    }

    /// The page of the current tab.
    pub fn page(&self, theme: &Theme) -> Page {
        let body = dialog::face(SIZE).svg(dialog::tab_page(PAGE));
        let mut controls = dialog::tabs(theme, [PAGE[0], PAGE[1]], &TABS, self.tab);
        let body = match self.tab {
            0 => self.volume(theme, body, &mut controls),
            1 => self.sounds(theme, body, &mut controls),
            _ => self.voice(theme, body, &mut controls),
        };
        controls.extend(dialog::footer(
            [SIZE[0] - 6, SIZE[1] - 30],
            Some(self.shown != self.applied),
        ));
        Page {
            body: Some(body),
            controls,
        }
    }

    fn volume(&self, theme: &Theme, mut body: Picture, controls: &mut Vec<Control>) -> Picture {
        if let Some(icon) = &self.icon {
            body = body.file(icon, [21, 42, 32, 32]);
        }
        let language = Language::of_session();
        let words = match self.level {
            Some(_) => "Default sound output".to_owned(),
            None => (self.reading.why(language)).unwrap_or_else(|| self.reading.words(language)),
        };
        body = dialog::label(body, &words, [66, 52, 300, 13], true);
        body = dialog::group_box(theme, body, [16, 86, 366, 146], "Device volume");
        let heard = self.level.is_some();
        for (word, x) in [("Low", 46), ("High", 276)] {
            body = dialog::label(body, word, [x, 119, 30, 13], heard);
        }
        let percent = self.level.map_or(0, Shown::percent);
        let muted = self.level.is_some_and(Shown::muted);
        let slider = Control::slider("volume", SLIDER, TICKS, f64::from(percent) / 100.0);
        let place = "Place volume icon in the taskbar";
        controls.extend([
            slider.enabled(heard),
            Control::check("mute", "Mute", [46, 154, 80, ROW], muted).enabled(heard),
            Control::check("speaker", place, [46, 176, 220, ROW], self.shown.speaker),
            Control::push("advanced", "Advanced...", [291, 197]).enabled(false),
        ]);
        body = dialog::group_box(theme, body, [16, 244, 366, 104], "Speaker settings");
        body = dialog::lines(
            body,
            [46, 268, 330],
            &[
                "Use the settings below to change individual speaker",
                "volume and other settings.",
            ],
        );
        controls.extend([
            Control::push("each", "Speaker Volume...", [176, 313])
                .wide(109)
                .enabled(false),
            Control::push("speakers", "Advanced...", [291, 313]).enabled(false),
        ]);
        body
    }

    fn sounds(&self, theme: &Theme, body: Picture, controls: &mut Vec<Control>) -> Picture {
        let mut body = dialog::lines(
            body,
            [21, 38, 360],
            &[
                "A sound scheme is a set of sounds applied to events in Windows and",
                "programs. This session has one scheme with sounds and one without.",
            ],
        );
        body = dialog::label(body, "Sound scheme:", [21, 80, 200, 13], true);
        let scheme = SCHEMES[usize::from(!self.shown.sounds)].0;
        let combo = dialog::combo([SCHEME[2], SCHEME[3]], scheme, true);
        controls.extend([
            Control::area("scheme", SCHEME, combo),
            Control::push("save-as", "Save As...", [221, 124]).enabled(false),
            Control::push("delete", "Delete", [302, 124]).enabled(false),
        ]);
        body = dialog::lines(
            body,
            [21, 160, 360],
            &["To hear a sound, click its event in the list, and then click the arrow."],
        );
        body = dialog::label(body, "Program events:", [21, 198, 200, 13], true);
        body = dialog::label(body, "Sounds:", [21, 315, 200, 13], self.event.is_some());
        let chosen = self.event.map(|event| Sound::ALL[event]);
        let file = match chosen {
            Some(sound) if self.shown.sounds => sound.file(),
            Some(_) => "(None)",
            None => "",
        };
        controls.extend([
            Control::area("events", LIST, self.events(theme)),
            Control::area("file", FILE, dialog::combo([FILE[2], FILE[3]], file, false))
                .enabled(false),
            Control::area("play", PLAY, play_button(self.playing().is_some()))
                .enabled(self.playing().is_some()),
            Control::push("browse", "Browse...", [302, 331]).enabled(false),
        ]);
        body
    }

    fn voice(&self, theme: &Theme, body: Picture, controls: &mut Vec<Control>) -> Picture {
        let mut body = dialog::lines(
            body,
            [21, 38, 360],
            &["These settings control the microphone for the helper."],
        );
        body = dialog::group_box(theme, body, [16, 72, 366, 116], "Voice recording");
        body = dialog::lines(
            body,
            [46, 126, 320],
            &[
                "Other programs keep the microphone. The microphone key",
                "of the keyboard switches it off for every program.",
            ],
        );
        let listens = self.hears == Some(true);
        let word = "Let the helper listen to the microphone";
        let check = Control::check("listens", word, [46, 98, 290, ROW], listens);
        controls.push(check.enabled(self.hears.is_some()));
        body
    }

    /// The sound that the arrow plays: that of the chosen event, if the
    /// scheme has sounds and the session can play it.
    fn playing(&self) -> Option<Sound> {
        let sound = Sound::ALL[self.event?];
        (self.shown.sounds && self.playable.contains(&sound)).then_some(sound)
    }

    /// The list of the events, a speaker before each one with a sound.
    fn events(&self, theme: &Theme) -> Picture {
        let [.., w, h] = LIST;
        let mut picture = Picture::new(w, h).svg(dialog::field([0, 0, w, h]));
        for ((sound, row), y) in Sound::ALL.into_iter().zip(0..).zip((3..).step_by(17)) {
            if self.shown.sounds {
                picture = picture.svg(format!(
                    r##"<path transform="translate(8 {y})" d="M0 5h3l4-4v14l-4-4H0z" fill="#E9D27A" stroke="#6B5B1E"/><path transform="translate(8 {y})" d="M9.5 5q2 3 0 6M12 3q3.500 5 0 10" fill="none" stroke="#4A6EA9"/>"##
                ));
            }
            let mut color = BLACK;
            if self.event == Some(row) {
                let wide = theme.text_pixels(sound.event(), Font::Ui) + 4;
                picture = picture.svg(format!(
                    r#"<rect x="28" y="{y}" width="{wide}" height="16" fill="{BLUE}"/>"#
                ));
                color = [255; 4];
            }
            let place = [30, y, w - 40, ROW - 1];
            picture = picture.text(Text::new(sound.event(), Font::Ui, color, place));
        }
        picture
    }

    /// A click on a control, by the pointer or the keyboard.
    pub fn click(&mut self, hit: &Hit) -> Click<Ask> {
        match hit {
            Hit::Close => Click::Close,
            Hit::Key(name, key) => self.key(name, *key),
            Hit::Control(name, point) => self.control(name, *point),
        }
    }

    fn control(&mut self, name: &str, [x, y]: [i32; 2]) -> Click<Ask> {
        match name {
            "tab-0" => self.tab = 0,
            "tab-1" => self.tab = 1,
            "tab-2" => self.tab = 2,
            "listens" => {
                let hears = self.hears;
                return hears.map_or(Click::Redraw, |on| Click::Own(Ask::Listen(!on)));
            }
            "volume" => {
                return self.set(percent_at(dialog::along(x, SLIDER[2])));
            }
            "mute" => {
                let change = self.level.as_mut().map(Shown::mute);
                return change.map_or(Click::Redraw, |to| Click::Own(Ask::Volume(to)));
            }
            "speaker" => self.shown.speaker = !self.shown.speaker,
            "scheme" => return self.schemes(),
            "events" => {
                let row = usize::try_from((y - 3).max(0) / ROW).unwrap_or(0);
                if row < Sound::ALL.len() {
                    self.event = Some(row);
                }
            }
            "play" => {
                return self
                    .playing()
                    .map_or(Click::Redraw, |event| Click::Own(Ask::Play(event)));
            }
            "ok" => return Click::Own(Ask::Apply(self.shown, true)),
            "apply" => return Click::Own(Ask::Apply(self.shown, false)),
            "cancel" => return Click::Close,
            _ => {}
        }
        Click::Redraw
    }

    /// A key on a control that the dialog draws. The slider goes up to the
    /// right and with Up, as on XP.
    fn key(&mut self, name: &str, key: Stroke) -> Click<Ask> {
        match (name, key) {
            ("volume", Stroke::Right | Stroke::Up) => self.step(true),
            ("volume", Stroke::Left | Stroke::Down) => self.step(false),
            ("events", key) => {
                let last = Sound::ALL.len() - 1;
                self.event = Some(match (self.event, key.step()) {
                    (Some(row), 1) => (row + 1).min(last),
                    (Some(row), -1) => row.saturating_sub(1),
                    (row, _) => row.unwrap_or(0),
                });
                Click::Redraw
            }
            ("scheme", _) => self.schemes(),
            ("play", Stroke::Press) => self.control(name, [0, 0]),
            _ => Click::Redraw,
        }
    }

    fn step(&mut self, up: bool) -> Click<Ask> {
        let percent = self.level.map_or(0, Shown::percent);
        self.set(if up {
            percent + STEP
        } else {
            percent.saturating_sub(STEP)
        })
    }

    fn set(&mut self, percent: u32) -> Click<Ask> {
        let change = (self.level.as_mut()).and_then(|level| level.set(percent));
        change.map_or(Click::Redraw, |to| Click::Own(Ask::Volume(to)))
    }

    fn schemes(&self) -> Click<Ask> {
        let row = |(name, sounds)| {
            Entry::item(name, Act::Scheme(sounds)).checked(sounds == self.shown.sounds)
        };
        Click::List(SCHEME, SCHEMES.map(row).into())
    }
}

/// The button with the arrow that plays a sound.
fn play_button(enabled: bool) -> Picture {
    let [.., w, h] = PLAY;
    let color = if enabled { "#000" } else { "#ACA899" };
    let arrow = format!(r#"<path d="M9 7v9l5-4.500z" fill="{color}"/>"#);
    Picture::new(w, h).svg(dialog::push_face(w, h, enabled) + &arrow)
}

#[cfg(test)]
mod tests;
