//! The settings of the system (backlog N2): what holds for every look,
//! in one file, `chora/settings.yaml` in `$XDG_CONFIG_HOME`, by the
//! schema of [`System`]. Its one door is [`set`]: it checks a change by
//! the schema, saves the file, and the caller emits [`EVENT`] with
//! [`changed_event`], so that each look reads the file again with
//! [`load`] and applies the change at once. The file is the only truth:
//! a look takes no value from the event, so an event of anyone only
//! makes the looks read the file again. A look reads the file at its
//! start too, so a value survives a restart.
//!
//! `choractl set KEY VALUE` and the MCP tool `set_setting` call [`set`];
//! an edit by hand applies at the next start or the next change. A file
//! that does not parse or check gives the defaults, and [`set`] refuses
//! until it is fixed, as for the settings of a plugin
//! ([`crate::settings`]).
//!
//! The settings are in [`KEYS`]; sound and wallpaper join them as structs
//! of their own.

use std::path::PathBuf;

use crate::settings::{File, Settings, Store};
use chora_scene::{Event, ipc::RpcError};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

/// The event that tells the looks that the file changed: `data` has the
/// changed `key` and its new `value`, and the core adds `by`, the client
/// that emitted it. Any client may emit it.
pub const EVENT: &str = "setting.changed";

/// The name of the file in `$XDG_CONFIG_HOME/chora`, without `.yaml`.
pub const NAME: &str = "settings";

/// The default file: every setting unset.
const DEFAULT: &str = "appearance:\n  dark: null\n  text_size: null\nclock:\n  hours: null\ndisplay:\n  scales: {}\neffects:\n  motion: null\nprograms:\n  terminal: null\n";

/// The scales that the core takes, in percent.
const SCALES: std::ops::RangeInclusive<u32> = 10..=1000;

/// Every setting: its key, and what it is with the values that it takes.
pub const KEYS: [(&str, &str); 6] = [
    (
        "appearance.dark",
        "dark mode: true for dark, false for light, null for the theme of each look",
    ),
    (
        "appearance.text_size",
        "the size of the text of every look in percent: 100, 125, 150, null for 100",
    ),
    (
        "clock.hours",
        "the hours of every clock: 12, 24, null for the format of each look",
    ),
    (
        crate::display::KEY,
        "the scale of each screen in percent by its name, as {\"eDP-1\": 150}; null for a name forgets it",
    ),
    (
        "effects.motion",
        "the motion of windows: false for none, true or null for the effects of each look",
    ),
    (
        "programs.terminal",
        "the command of the terminal program, such as kitty; null for the terminal of each look",
    ),
];

/// The text sizes, in percent of the own size of a look.
pub const TEXT_SIZES: [u16; 3] = [100, 125, 150];

/// The settings of the system.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct System {
    /// How the looks look.
    #[serde(default)]
    pub appearance: Appearance,
    /// How the clocks of the looks read.
    #[serde(default)]
    pub clock: Clock,
    /// How the screens show.
    #[serde(default)]
    pub display: Display,
    /// How the windows move.
    #[serde(default)]
    pub effects: Effects,
    /// Which programs the looks start.
    #[serde(default)]
    pub programs: Programs,
}

impl System {
    /// [`Programs::terminal`], with the letters of foot in the text size
    /// of the person.
    #[must_use]
    pub fn terminal(&self, own: &str) -> String {
        crate::terminal::sized(&self.programs.terminal(own), self.appearance.percent())
    }

    /// [`Programs::shell`], with the letters of foot in the text size of
    /// the person.
    #[must_use]
    pub fn shell(&self, own: &str) -> String {
        crate::terminal::sized(&self.programs.shell(own), self.appearance.percent())
    }
}

/// Which programs the looks start.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Programs {
    /// The command of the terminal program; unset (`null`), each look
    /// starts the terminal of its own settings.
    #[serde(default)]
    pub terminal: Option<String>,
}

impl Programs {
    /// The command of the terminal in a look whose own is `own`: the one
    /// that the person chose. `own` stays where it starts the same program,
    /// since a look gives its terminal its colours and its margins.
    #[must_use]
    pub fn terminal(&self, own: &str) -> String {
        let chosen = self.terminal.as_deref().filter(|chosen| {
            crate::terminal::program(chosen) != crate::terminal::program(own)
                || chosen.split_whitespace().nth(1).is_some()
        });
        chosen.unwrap_or(own).to_owned()
    }

    /// The command line `own` of a look, or the terminal that the person
    /// chose in its place where it starts a terminal and nothing in it.
    #[must_use]
    pub fn shell(&self, own: &str) -> String {
        let run = crate::terminal::run_word(own);
        if crate::terminal::of(own).is_none() || own.split_whitespace().any(|word| word == run) {
            return own.to_owned();
        }
        self.terminal(own)
    }
}

/// How the looks look.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Appearance {
    /// Dark mode: `true` shows the dark variant of every look, `false`
    /// the light one; unset (`null`), each look keeps the theme of its
    /// own settings. A look without a dark variant (xp) keeps its look.
    #[serde(default)]
    pub dark: Option<bool>,
    /// The size of the text in percent, one of [`TEXT_SIZES`]; unset
    /// (`null`), each look keeps its own size, which is 100.
    #[serde(default)]
    pub text_size: Option<u16>,
}

impl Appearance {
    /// The size of the text in percent.
    #[must_use]
    pub fn percent(&self) -> u16 {
        self.text_size.unwrap_or(TEXT_SIZES[0])
    }

    /// The size of the text as a factor, for [`crate::zoom`].
    #[must_use]
    pub fn zoom(&self) -> f64 {
        f64::from(self.percent()) / 100.0
    }
}

/// How the screens show.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Display {
    /// The scale that the person chose for a screen, in percent, by the
    /// name of the output, such as `eDP-1`. [`crate::display`] applies it;
    /// a screen without one keeps the scale that it has.
    #[serde(default)]
    pub scales: std::collections::BTreeMap<String, u32>,
}

/// How the clocks of the looks read.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Clock {
    /// `12` or `24` hours; unset (`null`), each look keeps the format of
    /// its own settings.
    #[serde(default)]
    pub hours: Option<u8>,
}

impl Clock {
    /// The format `own` of a look, as in strftime, with the hours that the
    /// person wants: `%-I:%M %p` for 12 hours, `%H:%M` for 24.
    #[must_use]
    pub fn format(&self, own: &str) -> String {
        let read = match self.hours {
            Some(12) => twelve,
            Some(_) => twenty_four,
            None => return own.to_owned(),
        };
        own.split("%%").map(read).collect::<Vec<_>>().join("%%")
    }
}

/// A part of a format with the hours of a day of two halves. The half
/// follows the last number of the time.
fn twelve(part: &str) -> String {
    let long = part.replace("%T", "%H:%M:%S").replace("%R", "%H:%M");
    let time = ["%-H", "%k", "%H"]
        .iter()
        .fold(long.clone(), |s, hour| s.replace(hour, "%-I"));
    match time.rfind("%S").or_else(|| time.rfind("%M")) {
        Some(at) if time != long && !time.contains("%p") => {
            format!("{} %p{}", &time[..at + 2], &time[at + 2..])
        }
        _ => time,
    }
}

/// A part of a format with the hours of a whole day.
fn twenty_four(part: &str) -> String {
    let long = part.replace("%r", "%T");
    let time = ["%-I", "%l", "%I"]
        .iter()
        .fold(long, |s, hour| s.replace(hour, "%H"));
    [" %p", "%p", " %P", "%P"]
        .iter()
        .fold(time, |s, half| s.replace(half, ""))
}

/// How the windows move.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema,
)]
#[serde(deny_unknown_fields)]
pub struct Effects {
    /// `false`: no window wobbles, pours into its button or glides
    /// to its place, and no text writes itself. Set or unset, each look
    /// has the effects of its own settings.
    #[serde(default)]
    pub motion: Option<bool>,
}

impl Effects {
    /// Whether anything moves.
    #[must_use]
    pub fn moves(self) -> bool {
        self.motion != Some(false)
    }

    /// The effects `own` of a look, or none.
    #[must_use]
    pub fn kinds(self, own: &[crate::effects::Kind]) -> &[crate::effects::Kind] {
        if self.moves() { own } else { &[] }
    }
}

impl Settings for System {
    fn check(&self) -> Result<(), String> {
        if let Some(hours) = self.clock.hours.filter(|hours| ![12, 24].contains(hours)) {
            return Err(format!("clock.hours: {hours} is not 12 or 24"));
        }
        let sizes = |size: &u16| !TEXT_SIZES.contains(size);
        if let Some(size) = self.appearance.text_size.filter(sizes) {
            return Err(format!(
                "appearance.text_size: {size} is not 100, 125 or 150"
            ));
        }
        if let Some((name, scale)) = (self.display.scales.iter()).find(|(_, s)| !SCALES.contains(s))
        {
            return Err(format!(
                "display.scales: {name}: {scale} is outside of {SCALES:?}"
            ));
        }
        match &self.programs.terminal {
            Some(command) if command.trim().is_empty() => {
                Err("programs.terminal: the command is empty".into())
            }
            _ => Ok(()),
        }
    }
}

/// The settings file: `$XDG_CONFIG_HOME/chora/settings.yaml`.
///
/// # Errors
///
/// Neither `$XDG_CONFIG_HOME` nor `$HOME` is an absolute path.
pub fn path() -> Result<PathBuf, String> {
    File::<System>::path(None, NAME)
}

/// The settings of the file; the defaults without a file, or when it is
/// wrong (a warning on stderr then).
#[must_use]
pub fn load() -> System {
    path().map(load_at).unwrap_or_default()
}

/// The settings as JSON, or the value of `key`, a path of names with
/// dots, such as `appearance.dark`.
///
/// # Errors
///
/// No setting has the name `key`, or there is no config directory.
pub fn get(key: Option<&str>) -> Result<Value, String> {
    get_at(&load_at(path()?), key)
}

/// The one door of a change: sets `key` to `value` (`null` unsets it),
/// checks the result by the schema and saves the file; answers the new
/// value. The caller then emits [`EVENT`] with [`changed_event`].
///
/// # Errors
///
/// The key is unknown, the value is wrong, the file is broken or cannot
/// be written; the file stays.
pub fn set(key: &str, value: Value) -> Result<Value, String> {
    set_at(path()?, key, value).map_err(|err| err.message)
}

/// The settings of the file `settings.yaml` in the folder of `file`, which
/// is the settings file of a look: a look follows the system settings of
/// its own config folder, so that a test with a folder of its own reads
/// no file of the person.
#[must_use]
pub fn load_beside(file: &std::path::Path) -> System {
    load_at(beside(file))
}

/// [`set`] in the folder of `file`, as [`load_beside`] reads it.
///
/// # Errors
///
/// As for [`set`].
pub fn set_beside(file: &std::path::Path, key: &str, value: Value) -> Result<Value, RpcError> {
    set_at(beside(file), key, value)
}

fn beside(file: &std::path::Path) -> PathBuf {
    file.with_file_name(format!("{NAME}.yaml"))
}

fn load_at(path: PathBuf) -> System {
    File::<System>::load(path, DEFAULT)
        .map(|f| f.value)
        .unwrap_or_default()
}

fn get_at(system: &System, key: Option<&str>) -> Result<Value, String> {
    let all = serde_json::to_value(system).map_err(|e| e.to_string())?;
    let Some(key) = key else {
        return Ok(all);
    };
    key.split('.')
        .try_fold(&all, |v, name| v.get(name))
        .cloned()
        .ok_or_else(|| unknown(key))
}

fn set_at(path: PathBuf, key: &str, value: Value) -> Result<Value, RpcError> {
    let names: Vec<&str> = key.split('.').collect();
    if names.iter().any(|n| n.is_empty()) {
        return Err(RpcError::rejected(unknown(key)));
    }
    let mut file = File::<System>::load(path, DEFAULT).map_err(RpcError::rejected)?;
    get_at(&file.value, Some(key)).map_err(RpcError::rejected)?;
    let change = names.iter().rev().fold(value, |inner, name| {
        Value::Object(Map::from_iter([((*name).to_owned(), inner)]))
    });
    file.set(change)?;
    file.save()?;
    get_at(&file.value, Some(key)).map_err(RpcError::rejected)
}

/// The params of `events.emit` that tell the looks of a change.
#[must_use]
pub fn changed_event(key: &str, value: &Value) -> Value {
    json!({"event": EVENT, "data": {"key": key, "value": value}})
}

/// Whether the event tells that the settings changed, so that a look
/// reads them again.
#[must_use]
pub fn changed(event: &Event) -> bool {
    matches!(event, Event::Emitted { event, .. } if event == EVENT)
}

/// Every setting with its meaning in one line, for the help of a tool.
#[must_use]
pub fn known() -> String {
    KEYS.map(|(key, meaning)| format!("{key} ({meaning})"))
        .join("; ")
}

fn unknown(key: &str) -> String {
    let known = KEYS.map(|(key, _)| key).join(", ");
    format!("there is no setting {key:?}; the settings are: {known}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(name: &str) -> (crate::testing::TempDir, PathBuf) {
        let dir = crate::settings::tests::dir(name);
        let path = dir.path().join("chora/settings.yaml");
        (dir, path)
    }

    #[test]
    fn without_a_file_dark_mode_is_unset() {
        let (_dir, path) = file("system-none");
        let system = load_at(path);
        assert_eq!(system.appearance.dark, None);
        assert_eq!(
            get_at(&system, Some("appearance.dark")).unwrap(),
            Value::Null
        );
    }

    #[test]
    fn set_saves_the_value_and_a_new_load_reads_it() {
        let (_dir, path) = file("system-set");
        assert_eq!(
            set_at(path.clone(), "appearance.dark", json!(true)).unwrap(),
            json!(true)
        );
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "appearance:\n  dark: true\n");
        let system = load_at(path.clone());
        assert_eq!(system.appearance.dark, Some(true));
        assert_eq!(
            get_at(&system, None).unwrap(),
            json!({"appearance": {"dark": true, "text_size": null}, "clock": {"hours": null}, "display": {"scales": {}}, "effects": {"motion": null}, "programs": {"terminal": null}})
        );
        assert_eq!(
            set_at(path.clone(), "appearance.dark", Value::Null).unwrap(),
            Value::Null
        );
        assert_eq!(load_at(path).appearance.dark, None);
    }

    /// The cause of a failed save goes on, for the notice.
    #[test]
    fn a_failed_save_names_the_error_of_the_system() {
        let path = PathBuf::from("/proc/chora/settings.yaml");
        let err = set_at(path, "appearance.dark", json!(true)).unwrap_err();
        assert_eq!(err.data, Some(json!({"os_error": libc::ENOENT})));
    }

    #[test]
    fn the_terminal_of_the_person_takes_the_place_of_that_of_a_look() {
        let own = "foot -o pad=12x12";
        for (chosen, command) in [
            (None, own),
            (Some("foot"), own),
            (Some("/usr/bin/foot"), own),
            (Some("foot --maximized"), "foot --maximized"),
            (Some("kitty"), "kitty"),
        ] {
            let terminal = chosen.map(str::to_owned);
            assert_eq!(Programs { terminal }.terminal(own), command);
        }
    }

    #[test]
    fn a_terminal_that_runs_a_program_stays() {
        let programs = Programs {
            terminal: Some("kitty".into()),
        };
        for (own, command) in [
            ("foot -o pad=0x0", "kitty"),
            ("foot -e htop", "foot -e htop"),
            ("htop", "htop"),
        ] {
            assert_eq!(programs.shell(own), command);
        }
    }

    #[test]
    fn the_text_has_three_sizes_and_is_100_percent_without_one() {
        let (_dir, path) = file("system-text");
        assert_eq!(System::default().appearance.percent(), 100);
        for size in TEXT_SIZES {
            let kept = set_at(path.clone(), "appearance.text_size", json!(size));
            assert_eq!(kept, Ok(json!(size)));
        }
        let err = set_at(path.clone(), "appearance.text_size", json!(110)).unwrap_err();
        assert!(err.message.contains("100, 125 or 150"), "{err}");
        assert_eq!(load_at(path).appearance.percent(), 150, "the file stays");
    }

    #[test]
    fn the_terminal_of_every_look_has_the_text_size_of_the_person() {
        let own = "foot -o font=Mono:size=8";
        let mut system = System::default();
        assert_eq!(system.terminal(own), own);
        system.appearance.text_size = Some(150);
        assert_eq!(system.terminal(own), "foot -o font=Mono:size=12");
        assert_eq!(system.shell(own), "foot -o font=Mono:size=12");
        assert_eq!(system.shell("htop"), "htop");
    }

    #[test]
    fn an_empty_terminal_is_refused() {
        let (_dir, path) = file("system-terminal");
        let err = set_at(path.clone(), "programs.terminal", json!(" ")).unwrap_err();
        assert!(err.message.contains("empty"), "{err}");
        let set = set_at(path, "programs.terminal", json!("kitty"));
        assert_eq!(set, Ok(json!("kitty")));
    }

    #[test]
    fn a_wrong_key_or_value_is_refused_and_the_file_stays() {
        let (_dir, path) = file("system-wrong");
        set_at(path.clone(), "appearance.dark", json!(false)).unwrap();
        let err = set_at(path.clone(), "appearance.darkness", json!(true)).unwrap_err();
        assert!(err.message.contains("appearance.dark"), "{err}");
        assert!(set_at(path.clone(), "appearance", json!(true)).is_err());
        assert!(set_at(path.clone(), "appearance.dark", json!("yes")).is_err());
        assert!(set_at(path.clone(), "", json!(true)).is_err());
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "appearance:\n  dark: false\n");
    }

    #[test]
    fn every_key_is_a_setting_and_an_error_names_them() {
        let (_dir, path) = file("system-keys");
        for (key, _) in KEYS {
            let unset = get_at(&System::default(), Some(key)).unwrap();
            assert!([json!(null), json!({})].contains(&unset), "{key}: {unset}");
            let err = get_at(&System::default(), Some("sound")).unwrap_err();
            assert!(err.contains(key), "{err}");
        }
        for hours in [12, 24] {
            let kept = set_at(path.clone(), "clock.hours", json!(hours));
            assert_eq!(kept, Ok(json!(hours)));
        }
        let err = set_at(path.clone(), "clock.hours", json!(13)).unwrap_err();
        assert!(err.message.contains("12 or 24"), "{err}");
        assert_eq!(load_at(path).clock.hours, Some(24), "the file stays");
    }

    #[test]
    fn a_choice_for_one_screen_keeps_those_of_the_others() {
        let (_dir, path) = file("system-scales");
        let set = |value| set_at(path.clone(), crate::display::KEY, value);
        set(json!({"eDP-1": 150})).unwrap();
        assert_eq!(
            set(json!({"DP-1": 125})),
            Ok(json!({"DP-1": 125, "eDP-1": 150}))
        );
        assert!(
            set(json!({"DP-1": 5}))
                .unwrap_err()
                .message
                .contains("DP-1: 5")
        );
        assert_eq!(set(json!({"DP-1": null})), Ok(json!({"eDP-1": 150})));
        assert_eq!(set(Value::Null), Ok(json!({})));
    }

    #[test]
    fn a_format_takes_the_hours_of_the_person() {
        let read = |hours, own: &str| Clock { hours }.format(own);
        for (own, half, whole) in [
            ("%H:%M", "%-I:%M %p", "%H:%M"),
            ("%-I:%M %p", "%-I:%M %p", "%H:%M"),
            (
                "%A %-d %B  %H:%M",
                "%A %-d %B  %-I:%M %p",
                "%A %-d %B  %H:%M",
            ),
            ("%T Uhr", "%-I:%M:%S %p Uhr", "%T Uhr"),
            ("%-I:%M:%S %p", "%-I:%M:%S %p", "%H:%M:%S"),
            ("%%H %d", "%%H %d", "%%H %d"),
        ] {
            assert_eq!(read(Some(12), own), half, "{own}");
            assert_eq!(read(Some(24), own), whole, "{own}");
            assert_eq!(read(None, own), own);
        }
    }

    #[test]
    fn a_broken_file_is_not_written_over() {
        let (_dir, path) = file("system-broken");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "appearance: [\n").unwrap();
        assert_eq!(load_at(path.clone()), System::default());
        assert!(set_at(path.clone(), "appearance.dark", json!(true)).is_err());
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "appearance: [\n");
    }

    #[test]
    fn the_event_carries_the_key_and_the_value() {
        let emit = changed_event("appearance.dark", &json!(true));
        assert_eq!(emit["event"], EVENT);
        let event = Event::Emitted {
            event: EVENT.into(),
            client: "choractl".into(),
            data: emit["data"].clone(),
        };
        assert!(changed(&event));
        let other = Event::Emitted {
            event: "look.theme".into(),
            client: "mc".into(),
            data: Value::Null,
        };
        assert!(!changed(&other));
    }
}
