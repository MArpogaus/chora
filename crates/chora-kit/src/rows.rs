//! The shared settings as a person changes them: one short list of rows,
//! the same in every look, which each look draws in its own style (owner,
//! 12-24). A row is a choice of two words or the volume. The settings of
//! the system change by their one door ([`crate::system`]), the volume by
//! the mixer of the look; the list here holds no colour, no size and no
//! node.

pub mod places;

use std::path::Path;

use crate::{
    conn::Conn,
    system,
    volume::{self, Mixer, Reading},
    words::Language,
};

use serde_json::{Value, json};

/// A row of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// Light or dark (`appearance.dark`).
    Look,
    /// The volume of the default sound output.
    Sound,
    /// 24 or 12 hours (`clock.hours`).
    Clock,
    /// Whether windows move (`effects.motion`).
    Motion,
}

impl Row {
    /// Every row, in the order of the list.
    pub const ALL: [Self; 4] = [Self::Look, Self::Sound, Self::Clock, Self::Motion];

    /// The word of the row in the ids of the nodes that draw it.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Look => "look",
            Self::Sound => "sound",
            Self::Clock => "clock",
            Self::Motion => "motion",
        }
    }

    /// The name of the row.
    #[must_use]
    pub const fn name(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Look, Language::En) => "Look",
            (Self::Look, Language::De) => "Aussehen",
            (Self::Sound, Language::En) => "Sound",
            (Self::Sound, Language::De) => "Ton",
            (Self::Clock, Language::En) => "Clock",
            (Self::Clock, Language::De) => "Uhr",
            (Self::Motion, Language::En) => "Window motion",
            (Self::Motion, Language::De) => "Bewegte Fenster",
        }
    }

    /// The two words of a choice; none for the volume.
    #[must_use]
    pub const fn words(self, language: Language) -> Option<[&'static str; 2]> {
        Some(match (self, language) {
            (Self::Look, Language::En) => ["Light", "Dark"],
            (Self::Look, Language::De) => ["Hell", "Dunkel"],
            (Self::Clock, Language::En) => ["24 hours", "12 hours"],
            (Self::Clock, Language::De) => ["24 Stunden", "12 Stunden"],
            (Self::Motion, Language::En) => ["On", "Off"],
            (Self::Motion, Language::De) => ["An", "Aus"],
            (Self::Sound, _) => return None,
        })
    }

    /// The change to the word `i` of a choice.
    fn choose(self, i: usize) -> Option<Change> {
        let second = i == 1;
        Some(match self {
            Self::Look => Change::Setting("appearance.dark", json!(second)),
            Self::Clock => Change::Setting("clock.hours", json!(if second { 12 } else { 24 })),
            Self::Motion => Change::Setting("effects.motion", json!(!second)),
            Self::Sound => return None,
        })
    }
}

/// What the look shows now, also where the settings of the system leave it
/// to the look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Now {
    /// The dark variant shows.
    pub dark: bool,
    /// The clock reads 12 hours.
    pub twelve: bool,
    /// Windows move.
    pub motion: bool,
    /// What the mixer said last.
    pub sound: Option<Reading>,
}

impl Now {
    /// What holds by the settings of the `system` in a look that shows
    /// `dark` and whose clock reads 12 hours if nobody chose (`twelve`).
    #[must_use]
    pub fn of(system: &system::System, dark: bool, twelve: bool, sound: Option<Reading>) -> Self {
        Self {
            dark,
            twelve: system.clock.hours.map_or(twelve, |hours| hours == 12),
            motion: system.effects.moves(),
            sound,
        }
    }

    /// The word of a choice that holds: 0 or 1.
    #[must_use]
    pub const fn chosen(&self, row: Row) -> usize {
        let second = match row {
            Row::Look => self.dark,
            Row::Clock => self.twelve,
            Row::Motion => !self.motion,
            Row::Sound => false,
        };
        second as usize
    }
}

/// The level in percent that a place on the track of the volume stands
/// for: `share` of its length, to a step of the volume keys.
#[must_use]
pub fn level(share: f64) -> u32 {
    let scaled = share.clamp(0.0, 1.0) * 100.0 / f64::from(volume::STEP);
    let most = 100 / volume::STEP;
    let steps = (0..=most).find(|n| f64::from(*n) + 0.5 > scaled);
    steps.unwrap_or(most) * volume::STEP
}

/// A change that a person made in the list.
#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// A setting of the system gets a value.
    Setting(&'static str, Value),
    /// The volume.
    Sound(volume::Change),
}

impl Change {
    /// Does the change: the volume by the `mixer`, a setting by the door
    /// of the system beside the settings file `look`, which then tells
    /// every look.
    ///
    /// # Errors
    ///
    /// The setting is not saved, or the core does not tell the looks.
    pub fn apply(self, look: &Path, conn: &mut Conn, mixer: &Mixer) -> Result<(), String> {
        match self {
            Self::Sound(change) => {
                mixer.change(change, false);
                Ok(())
            }
            Self::Setting(key, value) => {
                let value = system::set_beside(look, key, value)?;
                conn.call::<_, Value>("events.emit", system::changed_event(key, &value))
                    .map(drop)
                    .map_err(|e| e.to_string())
            }
        }
    }
}

/// What a key or a press did to the open list.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// Another row is marked.
    Moved,
    /// The person changed something.
    Change(Change),
    /// The list closes.
    Close,
}

/// The open list: the row that the keys act on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct List {
    marked: usize,
}

impl List {
    /// The row that the keys act on.
    #[must_use]
    pub const fn marked(self) -> Row {
        Row::ALL[self.marked]
    }

    /// Acts on a key of the keyboard while the list has it: the arrows up
    /// and down mark a row, left and right change it, Return and the space
    /// bar take the other word or mute, Escape closes the list.
    pub fn key(&mut self, key: &str, now: &Now) -> Option<Act> {
        let row = self.marked();
        match key {
            "Up" => self.mark(self.marked.checked_sub(1)?),
            "Down" | "Tab" => self.mark(self.marked + 1),
            "Left" | "Right" => step(row, key == "Right", now),
            "Return" | "space" => match row {
                Row::Sound => Some(Act::Change(Change::Sound(volume::Change::Mute))),
                _ => row.choose(1 - now.chosen(row)).map(Act::Change),
            },
            "Escape" => Some(Act::Close),
            _ => None,
        }
    }

    /// Marks a row, as a press on its name does.
    pub fn point(&mut self, row: Row) {
        self.marked = Row::ALL.iter().position(|r| *r == row).unwrap_or(0);
    }

    /// Acts on a press at `share` of the width of the control of a row:
    /// the left or the right word of a choice, or a place on the track of
    /// the volume. None when nothing changes but the mark.
    pub fn press(&mut self, row: Row, share: f64, now: &Now) -> Option<Act> {
        self.point(row);
        if row != Row::Sound {
            return step(row, share >= 0.5, now);
        }
        let percent = level(share);
        let sounds =
            |r: Reading| matches!(r, Reading::Level(v) if v.percent == percent && !v.muted);
        let change = Change::Sound(volume::Change::Set(percent));
        (!now.sound.is_some_and(sounds)).then_some(Act::Change(change))
    }

    fn mark(&mut self, i: usize) -> Option<Act> {
        (i < Row::ALL.len()).then(|| {
            self.marked = i;
            Act::Moved
        })
    }
}

/// The change of an arrow key to the left or `right` in a row; none at the
/// end of a choice.
fn step(row: Row, right: bool, now: &Now) -> Option<Act> {
    let change = match row {
        Row::Sound if right => Change::Sound(volume::Change::Up),
        Row::Sound => Change::Sound(volume::Change::Down),
        _ if usize::from(right) == now.chosen(row) => return None,
        _ => row.choose(usize::from(right))?,
    };
    Some(Act::Change(change))
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: Now = Now {
        dark: false,
        twelve: false,
        motion: true,
        sound: None,
    };

    #[test]
    fn every_row_but_the_volume_is_a_choice() {
        for row in Row::ALL {
            for language in [Language::En, Language::De] {
                assert_eq!(row.words(language).is_none(), row == Row::Sound);
            }
        }
        assert_eq!(Row::Sound.choose(0), None);
    }

    #[test]
    fn every_choice_changes_a_setting_that_the_system_has() {
        for row in [Row::Look, Row::Clock, Row::Motion] {
            let Some(Change::Setting(key, _)) = row.choose(1) else {
                panic!("{row:?} changes no setting");
            };
            assert!(system::KEYS.iter().any(|(known, _)| *known == key), "{key}");
        }
    }

    /// What the keys do to the list, one after the other.
    fn acts(list: &mut List, keys: &[&str]) -> Vec<Option<Act>> {
        keys.iter().map(|key| list.key(key, &NOW)).collect()
    }

    #[test]
    fn the_arrows_mark_a_row_and_stop_at_the_ends() {
        let mut list = List::default();
        let moved = || Some(Act::Moved);
        let seen = acts(&mut list, &["Up", "Down", "Down", "Down", "Down", "x"]);
        assert_eq!(seen, [None, moved(), moved(), moved(), None, None]);
        assert_eq!(list.marked(), Row::Motion);
        assert_eq!(acts(&mut list, &["Escape"]), [Some(Act::Close)]);
    }

    #[test]
    fn the_keys_change_the_marked_row() {
        let mut list = List::default();
        let dark = || Some(Act::Change(Change::Setting("appearance.dark", json!(true))));
        let seen = acts(&mut list, &["Left", "Right", "Return"]);
        assert_eq!(seen, [None, dark(), dark()], "light is on already");
        let sound = |change| Some(Act::Change(Change::Sound(change)));
        let seen = acts(&mut list, &["Down", "Right", "Left", "space"]);
        let changes = [
            volume::Change::Up,
            volume::Change::Down,
            volume::Change::Mute,
        ];
        assert_eq!(seen[1..], changes.map(sound));
    }

    #[test]
    fn a_press_marks_its_row_and_takes_the_word_or_the_level() {
        let mut list = List::default();
        let act = list.press(Row::Clock, 0.7, &NOW);
        let twelve = Change::Setting("clock.hours", json!(12));
        assert_eq!(act, Some(Act::Change(twelve)));
        assert_eq!(list.marked(), Row::Clock);
        assert_eq!(list.press(Row::Clock, 0.2, &NOW), None, "24 is on");
        let act = list.press(Row::Sound, 1.4, &NOW);
        let full = Change::Sound(volume::Change::Set(100));
        assert_eq!(act, Some(Act::Change(full)));
        let now = Now {
            sound: Some(Reading::Level(volume::Volume {
                percent: 40,
                muted: false,
            })),
            ..NOW
        };
        assert_eq!(list.press(Row::Sound, 0.41, &now), None, "40 it is");
    }

    #[test]
    fn a_place_on_the_track_is_a_step_of_the_volume_keys() {
        for (share, percent) in [(-1.0, 0), (0.0, 0), (0.02, 0), (0.41, 40), (0.99, 100)] {
            assert_eq!(level(share), percent, "{share}");
        }
    }
}
