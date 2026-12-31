//! The shared settings as a person changes them: one short list of rows,
//! the same in every look, which each look draws in its own style (owner,
//! 12-24). A row is a choice of two words, the volume, or a step through
//! names, such as those of the terminal programs. The settings of the system change by their one door
//! ([`crate::system`]), the volume by the mixer of the look, and the
//! microphone by the voice agent, which lets no helper switch it: a
//! setting of the system would. The list here holds no colour, no size and
//! no node.

pub mod places;

use crate::{
    conn::Conn,
    desktop_entry,
    helper::Helper,
    notice::{self, Notice, Urgency},
    runtime::{Plugin, follow_system},
    system,
    terminal::{self, Terminal},
    volume::{self, Mixer, Reading},
    words::{Language, Word},
};

use serde_json::{Value, json};

/// A row of the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    /// Light or dark (`appearance.dark`).
    Look,
    /// The size of the text (`appearance.text_size`).
    Text,
    /// The volume of the default sound output.
    Sound,
    /// 24 or 12 hours (`clock.hours`).
    Clock,
    /// Whether windows move (`effects.motion`).
    Motion,
    /// The terminal program (`programs.terminal`).
    Terminal,
    /// Whether the voice agent hears the microphone.
    Hears,
}

/// How a row changes, which says how a look draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    /// A choice of two words.
    Choice([&'static str; 2]),
    /// The volume, from 0 to 100 percent.
    Level,
    /// One name of several, and a step to the next or the one before.
    Steps,
}

impl Row {
    /// Every row, in the order of the list.
    pub const ALL: [Self; 7] = [
        Self::Look,
        Self::Text,
        Self::Sound,
        Self::Clock,
        Self::Motion,
        Self::Terminal,
        Self::Hears,
    ];

    /// The word of the row in the ids of the nodes that draw it.
    #[must_use]
    pub const fn id(self) -> &'static str {
        match self {
            Self::Look => "look",
            Self::Text => "text",
            Self::Sound => "sound",
            Self::Clock => "clock",
            Self::Motion => "motion",
            Self::Terminal => "terminal",
            Self::Hears => "hears",
        }
    }

    /// The name of the row.
    #[must_use]
    pub const fn name(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::Look, Language::En) => "Theme",
            (Self::Look, Language::De) => "Aussehen",
            (Self::Text, Language::En) => "Text size",
            (Self::Text, Language::De) => "Schriftgröße",
            (Self::Sound, Language::En) => "Sound",
            (Self::Sound, Language::De) => "Ton",
            (Self::Clock, Language::En) => "Clock",
            (Self::Clock, Language::De) => "Uhr",
            (Self::Motion, Language::En) => "Window motion",
            (Self::Motion, Language::De) => "Bewegte Fenster",
            (Self::Terminal, _) => "Terminal",
            (Self::Hears, Language::En) => "Helper listens",
            (Self::Hears, Language::De) => "Helfer hört zu",
        }
    }

    /// How the row changes.
    #[must_use]
    pub const fn control(self, language: Language) -> Control {
        Control::Choice(match (self, language) {
            (Self::Look, Language::En) => ["Light", "Dark"],
            (Self::Look, Language::De) => ["Hell", "Dunkel"],
            (Self::Clock, Language::En) => ["24 hours", "12 hours"],
            (Self::Clock, Language::De) => ["24 Stunden", "12 Stunden"],
            (Self::Motion | Self::Hears, Language::En) => ["On", "Off"],
            (Self::Motion | Self::Hears, Language::De) => ["An", "Aus"],
            (Self::Sound, _) => return Control::Level,
            (Self::Text | Self::Terminal, _) => return Control::Steps,
        })
    }

    /// The change to the word `i` of a choice.
    fn choose(self, i: usize) -> Option<Change> {
        let second = i == 1;
        Some(match self {
            Self::Look => Change::Setting("appearance.dark", json!(second)),
            Self::Clock => Change::Setting("clock.hours", json!(if second { 12 } else { 24 })),
            Self::Motion => Change::Setting("effects.motion", json!(!second)),
            Self::Hears => Change::Hears(!second),
            Self::Text | Self::Sound | Self::Terminal => return None,
        })
    }
}

/// What the look shows now, also where the settings of the system leave it
/// to the look.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Now {
    /// The dark variant shows.
    pub dark: bool,
    /// The size of the text in percent.
    pub text: u16,
    /// The clock reads 12 hours.
    pub twelve: bool,
    /// Windows move.
    pub motion: bool,
    /// What the mixer said last.
    pub sound: Option<Reading>,
    /// The terminal program.
    pub terminal: Terminals,
    /// Whether the voice agent hears the microphone.
    pub microphone: Microphone,
}

/// The microphone of the voice agent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Microphone {
    /// The agent hears it.
    On,
    /// It is muted, or there is no agent.
    #[default]
    Off,
}

/// The terminal programs that a person can take.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Terminals {
    /// The installed ones.
    pub installed: Vec<&'static Terminal>,
    /// The program that starts now.
    pub program: String,
}

impl Terminals {
    /// The installed ones, with that of the command line `command` as the
    /// one that starts.
    #[must_use]
    pub fn of(command: &str) -> Self {
        Self {
            installed: terminal::installed(desktop_entry::on_path),
            program: terminal::program(command).to_owned(),
        }
    }

    /// The place of the program that starts among the installed ones; none
    /// for a program that chora does not know.
    #[must_use]
    pub fn place(&self) -> Option<usize> {
        (self.installed.iter()).position(|known| known.program == self.program)
    }

    /// The name of the program that starts.
    #[must_use]
    pub fn name(&self) -> &str {
        terminal::of(&self.program).map_or(&self.program, |known| known.name)
    }

    /// Whether there is a program one step to the left or `right`. From a
    /// program that chora does not know, each step goes to the first.
    #[must_use]
    pub fn step(&self, right: bool) -> Option<&'static Terminal> {
        let to = match (self.place(), right) {
            (None, _) => 0,
            (Some(at), true) => at + 1,
            (Some(at), false) => at.checked_sub(1)?,
        };
        self.installed.get(to).copied()
    }

    /// The program after the one that starts, and the first after the last.
    fn next(&self) -> Option<&'static Terminal> {
        let first = self.installed.first().copied();
        (self.step(true).or(first)).filter(|next| next.program != self.program)
    }
}

/// The change to a terminal program.
fn start(terminal: &Terminal) -> Act {
    Act::Change(Change::Setting(
        "programs.terminal",
        json!(terminal.program),
    ))
}

impl Now {
    /// What holds by the settings of the `system` in a look that shows
    /// `dark`, reads 24 hours if nobody chose, and whose own terminal is
    /// the command line `terminal`, with what the open `list` knows.
    #[must_use]
    pub fn of(
        system: &system::System,
        dark: bool,
        sound: Option<Reading>,
        (terminal, list): (&str, List),
    ) -> Self {
        Self {
            dark,
            text: system.appearance.percent(),
            twelve: system.clock.hours == Some(12),
            motion: system.effects.moves(),
            sound,
            terminal: Terminals::of(&system.programs.terminal(terminal)),
            microphone: list.microphone,
        }
    }

    /// The word of a choice that holds: 0 or 1.
    #[must_use]
    pub const fn chosen(&self, row: Row) -> usize {
        let second = match row {
            Row::Look => self.dark,
            Row::Clock => self.twelve,
            Row::Motion => !self.motion,
            Row::Hears => matches!(self.microphone, Microphone::Off),
            Row::Text | Row::Sound | Row::Terminal => false,
        };
        second as usize
    }

    /// The name that holds in a row with steps; empty in another row.
    #[must_use]
    pub fn name(&self, row: Row, language: Language) -> &str {
        match row {
            Row::Text => text_name(self.text, language),
            Row::Terminal => self.terminal.name(),
            _ => "",
        }
    }

    /// The place of what holds among the steps of a row, and how many there
    /// are; no place for a program that chora does not know.
    #[must_use]
    pub fn place(&self, row: Row) -> (Option<usize>, usize) {
        match row {
            Row::Text => (Some(self.text_place()), system::TEXT_SIZES.len()),
            _ => (self.terminal.place(), self.terminal.installed.len()),
        }
    }

    /// Whether a row with steps has one to the left or `right`.
    #[must_use]
    pub fn steps(&self, row: Row, right: bool) -> bool {
        step(row, right, self).is_some()
    }

    /// The place of the text size among [`system::TEXT_SIZES`].
    fn text_place(&self) -> usize {
        let place = (system::TEXT_SIZES.iter()).position(|size| *size == self.text);
        place.unwrap_or(0)
    }

    /// The change to the text size one step to the left or `right`.
    fn text_step(&self, right: bool) -> Option<Act> {
        let at = self.text_place();
        let to = if right { at + 1 } else { at.checked_sub(1)? };
        system::TEXT_SIZES.get(to).copied().map(resize)
    }
}

/// The name of a text size.
const fn text_name(percent: u16, language: Language) -> &'static str {
    match (percent, language) {
        (125, Language::En) => "Large",
        (125, Language::De) => "Groß",
        (150, Language::En) => "Extra large",
        (150, Language::De) => "Sehr groß",
        _ => "Normal",
    }
}

/// The change to a text size.
fn resize(percent: u16) -> Act {
    Act::Change(Change::Setting("appearance.text_size", json!(percent)))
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
    /// The voice agent hears the microphone, or does not.
    Hears(bool),
}

impl Change {
    /// Does the change: the volume by the `mixer` of the look, a setting
    /// by the door of the system, which tells every look. The look itself
    /// follows at once, so that the next key or press finds the change.
    ///
    /// # Errors
    ///
    /// The setting is not saved, the core does not tell the looks, or the
    /// voice agent does not switch the microphone, which a notice says.
    pub fn apply<P: Plugin>(self, look: &mut P, mixer: fn(&P) -> &Mixer) -> Result<(), String> {
        match self {
            Self::Sound(change) => {
                mixer(look).change(change, false);
                Ok(())
            }
            Self::Hears(on) => hear(&mut look.runtime().conn, on),
            Self::Setting(key, value) => {
                let store = look.settings().ok_or("the look has no settings")?;
                let value = match store.set_system(key, value) {
                    Ok(value) => value,
                    Err(err) => {
                        not_saved(&mut look.runtime().conn, "settings.yaml");
                        return Err(err);
                    }
                };
                let event = system::changed_event(key, &value);
                let told = look.runtime().conn.call::<_, Value>("events.emit", event);
                follow_system(look);
                told.map(drop).map_err(|e| e.to_string())
            }
        }
    }
}

/// Tells the person that a choice is not in the settings file `file`.
pub fn not_saved(conn: &mut Conn, file: &str) {
    let shown = Notice {
        app: "settings",
        icon: "",
        summary: Word::NotSaved.text(Language::of_session()),
        body: file,
        expire_ms: -1,
        urgency: Urgency::Normal,
    };
    notice::show_or_log(conn, None, &shown);
}

/// The voice agent.
const VOICE: &str = "voice";

/// Has the voice agent hear the microphone or not.
///
/// # Errors
///
/// The voice agent does not switch it, which a notice says.
pub fn hear(conn: &mut Conn, on: bool) -> Result<(), String> {
    let done = conn.call_agent::<Value>(VOICE, "mute", json!({"mic": !on}));
    done.map(drop).map_err(|err| {
        let shown = Notice {
            app: "settings",
            icon: "",
            summary: Word::MicError.text(Language::of_session()),
            body: "",
            expire_ms: -1,
            urgency: Urgency::Normal,
        };
        notice::show_or_log(conn, None, &shown);
        err.to_string()
    })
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
    microphone: Microphone,
}

impl List {
    /// The list as it opens.
    #[must_use]
    pub fn open(conn: &mut Conn) -> Self {
        Self::default().listen(conn)
    }

    /// The list with what the voice agent says of the microphone, as it is
    /// after a change: without an agent nobody hears it.
    #[must_use]
    pub fn listen(self, conn: &mut Conn) -> Self {
        let state = conn.call_method::<Value>(VOICE, "state", json!({}));
        let hears = state
            .is_ok_and(|state| state["state"].is_string() && state["muted"]["mic"] != json!(true));
        let microphone = if hears {
            Microphone::On
        } else {
            Microphone::Off
        };
        Self { microphone, ..self }
    }

    /// Follows what the look `heard` of the microphone, whoever switched
    /// it; whether the list changes.
    pub fn follow(&mut self, heard: &Helper) -> bool {
        let microphone = match heard.hears() {
            Some(true) => Microphone::On,
            _ => Microphone::Off,
        };
        std::mem::replace(&mut self.microphone, microphone) != microphone
    }

    /// The row that the keys act on.
    #[must_use]
    pub const fn marked(self) -> Row {
        Row::ALL[self.marked]
    }

    /// Acts on a key of the keyboard while the list has it: the arrows up
    /// and down mark a row, left and right change it, Return and the space
    /// bar take the other word, the next name or mute, Escape closes the
    /// list.
    pub fn key(&mut self, key: &str, now: &Now) -> Option<Act> {
        let row = self.marked();
        match key {
            "Up" => self.mark(self.marked.checked_sub(1)?),
            "Down" | "Tab" => self.mark(self.marked + 1),
            "Left" | "Right" => step(row, key == "Right", now),
            "Return" | "space" => match row {
                Row::Sound => Some(Act::Change(Change::Sound(volume::Change::Mute))),
                Row::Text => (now.text_step(true)).or_else(|| Some(resize(system::TEXT_SIZES[0]))),
                Row::Terminal => now.terminal.next().map(start),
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
    /// the left or the right word of a choice, a step to that side, or a
    /// place on the track of the volume. None when nothing changes but the mark.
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
        Row::Text => return now.text_step(right),
        Row::Terminal => return now.terminal.step(right).map(start),
        Row::Sound if right => Change::Sound(volume::Change::Up),
        Row::Sound => Change::Sound(volume::Change::Down),
        _ if usize::from(right) == now.chosen(row) => return None,
        _ => row.choose(usize::from(right))?,
    };
    Some(Act::Change(change))
}

#[cfg(test)]
mod tests;
