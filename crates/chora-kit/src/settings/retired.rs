//! The keys of a settings file that an earlier version knew: a look reads
//! past them, so that one of them does not cost the person all the others,
//! and tells their new place. No value moves, and a save keeps them, so that
//! the person can still look them up.

use super::{Settings, resolve, schema};
use crate::words::Language;

use serde_json::Value;

/// A key that no look reads any more.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Retired {
    /// The names down to the key.
    path: &'static [&'static str],
    /// The values that a look with this key does not read any more.
    values: &'static [&'static str],
    /// Where the person finds it now.
    en: &'static str,
    de: &'static str,
}

const THEME_EN: &str = "is one choice for every look now, in the settings (Super+,)";
const THEME_DE: &str = "ist jetzt eine Wahl für alles, in den Einstellungen (Super+,)";

/// Every key that went since the release 0.9.0-rc.3.
const ALL: [Retired; 7] = [
    Retired {
        path: &["theme"],
        values: &[],
        en: THEME_EN,
        de: THEME_DE,
    },
    Retired {
        path: &["dark"],
        values: &[],
        en: THEME_EN,
        de: THEME_DE,
    },
    Retired {
        path: &["look", "theme"],
        values: &[],
        en: THEME_EN,
        de: THEME_DE,
    },
    Retired {
        path: &["keys"],
        values: &[],
        en: "is `bindings` now, and the keys of the old list do not apply",
        de: "heißt jetzt `bindings`, und die Tasten der alten Liste gelten nicht",
    },
    Retired {
        path: &["assistant"],
        values: &[],
        en: "is a file of its own now, chora-assistant.yaml, with the key `enabled`",
        de: "ist jetzt eine eigene Datei, chora-assistant.yaml, mit dem Schlüssel `enabled`",
    },
    Retired {
        path: &["voice_hud"],
        values: &["true", "false", "\"own\""],
        en: "is no choice any more: `enabled` in chora-assistant.yaml turns the helper off",
        de: "ist keine Wahl mehr: `enabled` in chora-assistant.yaml schaltet den Helfer ab",
    },
    Retired {
        path: &["effects", "cube"],
        values: &["false"],
        en: "does nothing any more: xp has no cube of its own",
        de: "tut nichts mehr: xp hat keinen eigenen Würfel",
    },
];

impl Retired {
    /// The key with the names above it.
    pub(super) fn key(&self) -> String {
        self.path.join(".")
    }

    /// The key and its new place as a sentence.
    pub(super) fn sentence(&self, language: Language) -> String {
        let key = self.key();
        match language {
            Language::En => format!("`{key}` {}.", self.en),
            Language::De => format!("`{key}` {}.", self.de),
        }
    }

    /// Takes the key out of the settings of a file, if it is there and the
    /// schema `root` does not know it, or not with its value.
    fn leaves(&self, value: &mut Value, root: &Value) -> bool {
        let mut known = Some(root);
        let mut value = Some(value);
        let (key, above) = self.path.split_last().unwrap_or((&"", &[]));
        for name in above {
            known = known.and_then(|k| resolve(k, root)["properties"].get(name));
            value = value.and_then(|v| v.get_mut(name));
        }
        let known = known.is_some_and(|k| resolve(k, root)["properties"].get(key).is_some());
        let Some(map) = value.and_then(Value::as_object_mut) else {
            return false;
        };
        let old = |value: &Value| !known || self.values.contains(&value.to_string().as_str());
        map.get(*key).is_some_and(old) && map.remove(*key).is_some()
    }
}

/// Takes the retired keys out of the settings of the file of a look, which has
/// `bindings`, and answers them. No other file ever had one.
pub(super) fn drop_from<S: Settings>(value: &mut Value) -> Vec<&'static Retired> {
    let root = schema::<S>();
    if root["properties"].get("bindings").is_none() {
        return Vec::new();
    }
    (ALL.iter())
        .filter(|retired| retired.leaves(value, &root))
        .collect()
}

/// Puts the retired keys of the file, whose settings are `old`, into those
/// that a save writes, where these have no value of their own.
pub(super) fn keep<S: Settings>(old: &Value, saved: &mut Value) {
    for retired in drop_from::<S>(&mut old.clone()) {
        let value = retired.path.iter().fold(old, |at, name| &at[*name]);
        let place = retired.path.iter().fold(&mut *saved, |at, n| &mut at[*n]);
        if place.is_null() {
            place.clone_from(value);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{
        File, Store as _,
        tests::{DEFAULT, Demo},
        written,
    };
    use super::*;

    /// The rest of the file applies, the person reads where each of the old
    /// ones went, and a typing error is still one.
    #[test]
    fn a_retired_key_costs_no_other_setting() {
        let dir = crate::testing::TempDir::new("retired");
        let path = dir.path().join("demo.yaml");
        let text = "theme: dark\ngap: 9\nassistant: {enabled: false}\nvoice_hud: true\n";
        std::fs::write(&path, text).unwrap();
        let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        assert_eq!((file.broken(), file.value.gap), (None, 9));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), text, "untouched");
        let (_, retired) = written::<Demo>(text).unwrap();
        let told: Vec<String> = (retired.iter()).map(|r| r.sentence(Language::En)).collect();
        assert!(told[0].starts_with("`theme` is one choice"), "{told:?}");
        assert!(told[1].contains("chora-assistant.yaml"), "{told:?}");
        assert_eq!(told.len(), 3);
        let change = serde_json::json!({"theme": "dark"});
        assert!(file.set(change).is_err(), "no change brings one back");
        file.set(serde_json::json!({"gap": 11})).unwrap();
        file.save().unwrap();
        let saved = std::fs::read_to_string(&path).unwrap();
        let again: Value = serde_saphyr::from_str(&saved).unwrap();
        let all = serde_json::json!({
            "theme": "dark", "gap": 11, "assistant": {"enabled": false}, "voice_hud": true
        });
        assert_eq!(again, all, "a save loses no value of the person");
        std::fs::write(&path, "themes: dark\ngap: 9\n").unwrap();
        assert!(file.reload().is_err(), "a typing error");
    }

    /// A `theme` at the top of `settings.yaml` is an error of the person, as
    /// it always was, and no old setting.
    #[test]
    fn only_the_file_of_a_look_has_retired_keys() {
        let wrong = written::<crate::system::System>("theme: dark\n").unwrap();
        assert_eq!(wrong.0, serde_json::json!({"theme": "dark"}));
        assert_eq!(wrong.1.len(), 0);
    }
}
