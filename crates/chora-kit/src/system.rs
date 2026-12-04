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
//! Today the schema has one setting, `appearance.dark`; sound, display
//! and wallpaper join it as structs of their own.

use std::path::PathBuf;

use chora_scene::Event;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value, json};

use crate::settings::{File, Settings, Store};

/// The event that tells the looks that the file changed: `data` has the
/// changed `key` and its new `value`, and the core adds `by`, the client
/// that emitted it. Any client may emit it.
pub const EVENT: &str = "setting.changed";

/// The name of the file in `$XDG_CONFIG_HOME/chora`, without `.yaml`.
pub const NAME: &str = "settings";

/// The default file: every setting unset.
const DEFAULT: &str = "appearance:\n  dark: null\n";

/// The settings of the system.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct System {
    /// How the looks look.
    #[serde(default)]
    pub appearance: Appearance,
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
}

impl Settings for System {
    fn check(&self) -> Result<(), String> {
        Ok(())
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
    set_at(path()?, key, value)
}

/// The settings of the file `settings.yaml` in the folder of `file`, which
/// is the settings file of a look: a look follows the system settings of
/// its own config folder, so that a test with a folder of its own reads
/// no file of the person.
#[must_use]
pub fn load_beside(file: &std::path::Path) -> System {
    load_at(file.with_file_name(format!("{NAME}.yaml")))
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

fn set_at(path: PathBuf, key: &str, value: Value) -> Result<Value, String> {
    let names: Vec<&str> = key.split('.').collect();
    if names.iter().any(|n| n.is_empty()) {
        return Err(unknown(key));
    }
    let mut file = File::<System>::load(path, DEFAULT)?;
    get_at(&file.value, Some(key))?;
    let change = names.iter().rev().fold(value, |inner, name| {
        Value::Object(Map::from_iter([((*name).to_owned(), inner)]))
    });
    file.set(change)
        .and_then(|_| file.save())
        .map_err(|e| e.message)?;
    get_at(&file.value, Some(key))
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

fn unknown(key: &str) -> String {
    let known = "appearance.dark";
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
            json!({"appearance": {"dark": true}})
        );
        assert_eq!(
            set_at(path.clone(), "appearance.dark", Value::Null).unwrap(),
            Value::Null
        );
        assert_eq!(load_at(path).appearance.dark, None);
    }

    #[test]
    fn a_wrong_key_or_value_is_refused_and_the_file_stays() {
        let (_dir, path) = file("system-wrong");
        set_at(path.clone(), "appearance.dark", json!(false)).unwrap();
        let err = set_at(path.clone(), "appearance.darkness", json!(true)).unwrap_err();
        assert!(err.contains("appearance.dark"), "{err}");
        assert!(set_at(path.clone(), "appearance", json!(true)).is_err());
        assert!(set_at(path.clone(), "appearance.dark", json!("yes")).is_err());
        assert!(set_at(path.clone(), "", json!(true)).is_err());
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, "appearance:\n  dark: false\n");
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
