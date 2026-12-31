//! The settings of a plugin (D62): a serde type that the plugin checks,
//! kept in a YAML file. The plugin reads the file at its start and is its
//! only writer: `settings.set` checks a change, hands it to the plugin to
//! apply and then writes the file. A change that the plugin cannot apply
//! is not saved; a change that cannot be saved stays applied, and the
//! caller gets the error. Edits by hand apply with `settings.reload`, which
//! reads the file again, or at the next start.
//!
//! A file that does not parse or check, for example after an update that
//! removed a key, does not stop the plugin: it starts with the default
//! settings, logs the error and leaves the file as it is. As long as the
//! last read of the file, at the start or by `settings.reload`, failed,
//! `settings.set` and every other save refuse, so that no save writes the
//! defaults and a change over the edits of the user; a `settings.reload`
//! that succeeds ends that.
//!
//! A key of a struct that the file leaves out takes its value of the
//! default file; a map in the file replaces the default map. A change of
//! `settings.set` is a JSON merge patch (RFC 7386): structs and maps merge,
//! lists and other values replace, also an enum in an object, and `null`
//! removes the key, so that a map loses the entry and a field of a struct
//! takes its default again.
//!
//! A save writes only the keys that differ from the default file: a
//! changed map whole, and `null` for an option that the user cleared. A
//! key that an update removes or renames then stays out of most files.

use std::path::{Path, PathBuf};

mod retired;
mod told;
pub(crate) mod unsaved;

pub use told::tell_once;
pub use unsaved::tell_unsaved;

use crate::runtime;
use chora_scene::ipc::{DescribedMethod, ExportMethod, RpcError};

use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Map, Value, json};

/// The settings that every look has (C10): the bindings, in the spelling
/// of [`crate::actions`], the switch of the tests and the settings of the
/// system. A look puts it in its own settings with `#[serde(flatten)]` and
/// keeps its other keys.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, Serialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields, bound(deserialize = "L: DeserializeOwned"))]
pub struct Common<L> {
    /// For tests only: take the keys and the pointer presses of
    /// `input.inject` as the user's. Off, the bindings ignore injected
    /// keys.
    #[serde(default)]
    pub test_accept_injected_keys: bool,
    /// A binding and its action.
    pub bindings: std::collections::BTreeMap<String, crate::actions::Action<L>>,
    /// The settings of the system ([`crate::system`]), such as dark mode:
    /// one value for every look. Not in the file of the look:
    /// [`Store::follow_system`] reads them, so that a change of one of them
    /// reaches every look.
    #[serde(skip)]
    pub system: crate::system::System,
}

impl<L: std::fmt::Debug> Common<L> {
    /// Drops each binding that `unfit` gives a reason against, for
    /// [`Settings::refuse`] of the plugin `name`; answers one warning each.
    pub fn drop_unfit(
        &mut self,
        name: &str,
        unfit: impl Fn(&str, &crate::actions::Action<L>) -> Option<String>,
    ) -> Vec<String> {
        let mut warnings = Vec::new();
        self.bindings.retain(|key, action| {
            let reason = unfit(key, action);
            warnings.extend(
                (reason.iter()).map(|r| format!("{name}: the binding {key} is dropped: {r}")),
            );
            reason.is_none()
        });
        warnings
    }
}

/// The settings type of a plugin.
pub trait Settings: Serialize + DeserializeOwned + schemars::JsonSchema {
    /// Checks what serde cannot, for example a range.
    ///
    /// # Errors
    ///
    /// A value is wrong; the message names it.
    fn check(&self) -> Result<(), String>;

    /// The old names of keys of the top level, as `(old, new)`: a file or
    /// a change that has the old name and not the new one is read as if it
    /// had the new one, for one release.
    #[must_use]
    fn renamed() -> &'static [(&'static str, &'static str)] {
        &[]
    }

    /// Where the settings keep those of the system: `Some` for a look that
    /// has [`Common`], which [`Store::follow_system`] then fills.
    fn system_mut(&mut self) -> Option<&mut crate::system::System> {
        None
    }

    /// A binding in the one spelling of the core, to compare it with others;
    /// one that the core cannot read stays as it is.
    fn spelled(&self, binding: &str) -> String {
        (binding.parse::<chora_scene::Binding>())
            .map_or_else(|_| binding.to_owned(), |known| known.to_string())
    }

    /// Drops what the plugin cannot act on, before [`Settings::check`];
    /// answers one warning for each thing dropped, which the load logs.
    fn refuse(&mut self) -> Vec<String> {
        Vec::new()
    }
}

/// The settings of a plugin and their file.
pub struct File<S> {
    /// The settings as the plugin applies them.
    pub value: S,
    path: PathBuf,
    /// The default file, for the keys that a change or a file leaves out.
    default: &'static str,
    /// The text of the file that the settings come from, as last read or
    /// written; none without a file.
    text: Option<String>,
    /// The settings and the text before the last `set` or `reload`, for
    /// `undo`.
    previous: Option<(S, Option<String>)>,
    /// The error of the last read of the file, while it is broken; then
    /// `set` refuses, so that a save keeps the file.
    broken: Option<String>,
}

/// The settings behind `settings.get` and `settings.set`, for the runtime.
pub trait Store {
    /// The settings as JSON.
    fn get(&self) -> Value;

    /// Merges `changes` as a JSON merge patch, checks the result and
    /// takes it, without a save; answers the new settings.
    ///
    /// # Errors
    ///
    /// A change is wrong, or the file is broken; the settings stay.
    fn set(&mut self, changes: Value) -> Result<Value, RpcError>;

    /// Writes the settings to the file.
    ///
    /// # Errors
    ///
    /// The file cannot be written, is broken since its last read failed,
    /// or has an edit that no `reload` took.
    fn save(&mut self) -> Result<(), RpcError>;

    /// Reads the file and the settings of the system again and takes them;
    /// answers those of the file.
    ///
    /// # Errors
    ///
    /// The file cannot be read, or its settings are wrong; the settings
    /// stay.
    fn reload(&mut self) -> Result<Value, RpcError>;

    /// Takes back the last `set` or `reload`, after the plugin failed to
    /// apply it.
    fn undo(&mut self);

    /// Reads the settings of the system again, the file `settings.yaml` in
    /// the folder of this file, into [`Common::system`]; answers whether
    /// one changed. The runtime calls it on [`crate::system::EVENT`].
    fn follow_system(&mut self) -> bool;

    /// The settings of the system as the plugin has them; none for a plugin
    /// without [`Common`].
    fn system(&mut self) -> Option<&crate::system::System>;

    /// Saves a setting of the system by its one door, beside the own file,
    /// and answers the value as the file has it.
    ///
    /// # Errors
    ///
    /// As for [`crate::system::set_beside`].
    fn set_system(&self, key: &str, value: Value) -> Result<Value, RpcError>;
}

impl<S: Settings> File<S> {
    /// Reads the settings at `path`, or `default` without a file there.
    /// A key that the file leaves out takes its value of `default`. A
    /// file that cannot be read, or has wrong settings, gives `default`
    /// and a warning on stderr; [`File::broken`] then has the error.
    ///
    /// # Errors
    ///
    /// The settings of `default` are wrong.
    pub fn load(path: PathBuf, default: &'static str) -> Result<Self, String> {
        let (value, text, broken) = match read(&path, default) {
            Ok((value, text)) => (value, text, None),
            Err(err) => {
                eprintln!("{err}; the default settings apply, the file stays as it is");
                (parse(default)?, None, Some(err))
            }
        };
        let mut file = Self {
            value,
            path,
            default,
            text,
            previous: None,
            broken,
        };
        file.follow_system();
        Ok(file)
    }

    /// Takes new settings; those of the system stay.
    fn take(&mut self, mut value: S) {
        if let (Some(new), Some(kept)) = (value.system_mut(), self.value.system_mut()) {
            new.clone_from(kept);
        }
        let old = std::mem::replace(&mut self.value, value);
        self.previous = Some((old, self.text.clone()));
    }

    /// Refuses a change while the file is broken, so that no save writes
    /// over it.
    /// The fix comes first, since the answer may be cut.
    fn unbroken(&self) -> Result<(), RpcError> {
        let Some(err) = &self.broken else {
            return Ok(());
        };
        Err(RpcError::rejected(format!(
            "the settings file {} is broken and stays: fix it and call \
                 settings.reload; {err}",
            self.path.display()
        )))
    }

    /// Refuses a save over an edit by hand that no `reload` took: the
    /// file has other settings than the plugin last read or wrote. A file
    /// that is gone has no edit to lose.
    fn unedited(&self) -> Result<(), RpcError> {
        let path = self.path.display();
        match crate::read_text(&self.path, crate::MAX_TEXT) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Ok(_) if self.locked() => Err(RpcError {
                data: Some(unsaved::cause(libc::EACCES)),
                ..RpcError::rejected(format!(
                    "the settings file {path} is read-only and stays: allow writing to save"
                ))
            }),
            Ok(text) if self.has_settings_of(&text) => Ok(()),
            Ok(_) => Err(RpcError::rejected(format!(
                "the settings file {path} has an edit and stays: call settings.reload to take it"
            ))),
            Err(e) => Err(unsaved::error(&self.path, &e)),
        }
    }

    /// Whether the person made the file read-only: a save puts a new file in
    /// its place, which the mode of the old one does not stop.
    fn locked(&self) -> bool {
        std::fs::metadata(&self.path).is_ok_and(|file| file.permissions().readonly())
    }

    /// Whether a text has the settings that the plugin last read or wrote.
    fn has_settings_of(&self, text: &str) -> bool {
        let settings = |text: &str| {
            let value = settings_of::<S>(text, self.default).ok()?;
            serde_json::to_value(value).ok()
        };
        let known = self.text.as_deref().unwrap_or(self.default);
        known == text || settings(text).is_some_and(|new| settings(known) == Some(new))
    }

    /// The error of the settings file while it is broken: the plugin
    /// runs with other settings than the file has, and `settings.set`
    /// refuses.
    #[must_use]
    pub fn broken(&self) -> Option<&str> {
        self.broken.as_deref()
    }

    /// The file that `--config` names, else `chora/NAME.yaml` in
    /// `$XDG_CONFIG_HOME`.
    ///
    /// # Errors
    ///
    /// Neither `$XDG_CONFIG_HOME` nor `$HOME` is an absolute path.
    pub fn path(arg: Option<PathBuf>, name: &str) -> Result<PathBuf, String> {
        arg.map_or_else(
            || chora_scene::paths::config_dir(&format!("chora/{name}.yaml")),
            Ok,
        )
    }

    /// The file of the settings.
    #[must_use]
    pub fn file(&self) -> &Path {
        &self.path
    }

    /// `settings.get` and `settings.set`, with the schema of `S`.
    /// `settings.set` takes the keys to change only, also of a
    /// nested struct.
    #[must_use]
    pub fn methods() -> Vec<ExportMethod> {
        let mut schema = schema::<S>();
        if let Some(root) = schema.as_object_mut() {
            root.remove("$schema");
            root.remove("title");
            root.remove("required");
            let defs = root.get_mut("$defs").and_then(Value::as_object_mut);
            for def in defs.into_iter().flat_map(|d| d.values_mut()) {
                def.as_object_mut().map(|d| d.remove("required"));
            }
        }
        vec![
            runtime::method("settings.get", "Answers the settings.", json!({}), &[]),
            runtime::privileged(
                [
                    "Shall I read the settings again?",
                    "Soll ich die Einstellungen neu lesen?",
                ],
                runtime::method(
                    "settings.reload",
                    "Reads the settings file again, after an edit by hand, and applies it.",
                    json!({}),
                    &[],
                ),
            ),
            ExportMethod::Described(DescribedMethod {
                name: "settings.set".into(),
                description: Some(
                    "Changes the settings at once and saves them, as a JSON merge patch: \
                     structs and maps merge, other values replace, null resets a key to \
                     its default or removes a map entry."
                        .into(),
                ),
                input_schema: Some(schema),
                privileged: true,
                ask: None,
            }),
        ]
    }

    /// Writes the changes with [`crate::write_file`].
    fn write(&mut self) -> Result<(), RpcError> {
        let value = serde_json::to_value(&self.value).map_err(RpcError::rejected)?;
        let default = parse::<S>(self.default).map_err(RpcError::rejected)?;
        let default = serde_json::to_value(default).map_err(RpcError::rejected)?;
        let schema = schema::<S>();
        let mut saved = diff(value, &default, &schema, &schema);
        if let Some(Ok(old)) = self.text.as_deref().map(value_of) {
            retired::keep::<S>(&old, &mut saved);
        }
        let text = serde_saphyr::to_string(&saved).map_err(RpcError::rejected)?;
        crate::write_file(&self.path, text.as_bytes())
            .map_err(|e| unsaved::error(&self.path, &e))?;
        self.text = Some(text);
        Ok(())
    }
}

impl<S: Settings> Store for File<S> {
    #[allow(clippy::expect_used, reason = "Settings types have string keys only")]
    fn get(&self) -> Value {
        serde_json::to_value(&self.value).expect("settings serialize to JSON")
    }

    fn set(&mut self, changes: Value) -> Result<Value, RpcError> {
        let invalid = RpcError::invalid_params;
        let Value::Object(mut changes) = changes else {
            return Err(invalid("settings.set takes an object".into()));
        };
        self.unbroken()?;
        for (old, new) in S::renamed() {
            if let Some(kept) = changes.remove(*old) {
                changes.entry((*new).to_owned()).or_insert(kept);
            }
        }
        let mut merged = self.get();
        let schema = schema::<S>();
        merge(&mut merged, Value::Object(changes), &schema, &schema);
        let value = complete(merged, self.default).map_err(invalid)?;
        self.take(value);
        Ok(self.get())
    }

    fn save(&mut self) -> Result<(), RpcError> {
        self.unbroken()?;
        self.unedited()?;
        self.write()
    }

    fn reload(&mut self) -> Result<Value, RpcError> {
        let (value, text) = read(&self.path, self.default).map_err(|e| {
            self.broken = Some(e.clone());
            RpcError::invalid_params(e)
        })?;
        self.broken = None;
        self.take(value);
        self.text = text;
        self.follow_system();
        Ok(self.get())
    }

    fn undo(&mut self) {
        if let Some((value, text)) = self.previous.take() {
            (self.value, self.text) = (value, text);
        }
    }

    fn set_system(&self, key: &str, value: Value) -> Result<Value, RpcError> {
        crate::system::set_beside(&self.path, key, value)
    }

    fn system(&mut self) -> Option<&crate::system::System> {
        self.value.system_mut().map(|system| &*system)
    }

    fn follow_system(&mut self) -> bool {
        let Some(slot) = self.value.system_mut() else {
            return false;
        };
        let system = crate::system::load_beside(&self.path);
        let changed = *slot != system;
        *slot = system;
        changed
    }
}

/// Reads the settings at `path` and the text of the file, or `default`
/// without a file there.
///
/// One path for every file, so that a key it leaves out takes its
/// default also where the type has an `Option`. A wrong value then
/// has no line number; a wrong YAML still has one.
fn read<S: Settings>(path: &Path, default: &str) -> Result<(S, Option<String>), String> {
    let text = match crate::read_text(path, crate::MAX_TEXT) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    settings_of(text.as_deref().unwrap_or(default), default)
        .map(|value| (value, text))
        .map_err(|e| format!("{}: {}", path.display(), without_value(&e)))
}

/// The settings of the text of a file; the keys that it leaves out come
/// from `default`.
fn settings_of<S: Settings>(text: &str, default: &str) -> Result<S, String> {
    complete(written::<S>(text)?.0, default)
}

/// The YAML of the text of a file.
pub(crate) fn value_of(text: &str) -> Result<Value, String> {
    serde_saphyr::from_str_with_options(text, options()).map_err(|e| e.to_string())
}

/// What the text of a file says, without the keys that no look reads any
/// more, and those keys. A text that is empty or has only comments says
/// nothing.
fn written<S: Settings>(text: &str) -> Result<(Value, Vec<&'static retired::Retired>), String> {
    let mut value = value_of(text)?;
    if value.is_null() {
        value = json!({});
    }
    let retired = retired::drop_from::<S>(&mut value);
    Ok((value, retired))
}

/// An error of a settings file without the value that it quotes: the
/// kind of the value stays. A value at a wrong place may be a secret,
/// and the error goes to the log and to the callers of `settings.set`.
fn without_value(error: &str) -> String {
    for fault in ["invalid type:", "invalid value:", "unknown variant"] {
        let Some(start) = error.find(fault).map(|at| at + fault.len()) else {
            continue;
        };
        let end = error[start..]
            .rfind(", expected ")
            .map_or(error.len(), |at| start + at);
        let kind = error[start..end]
            .split(['"', '`'])
            .next()
            .unwrap_or_default();
        return format!("{}{}{}", &error[..start], kind.trim_end(), &error[end..]);
    }
    error.into()
}

/// Parses settings in YAML and checks them.
///
/// # Errors
///
/// The text does not fit `S`, or a check fails.
pub fn parse<S: Settings>(text: &str) -> Result<S, String> {
    let value: S =
        serde_saphyr::from_str_with_options(text, options()).map_err(|e| e.to_string())?;
    value.check()?;
    Ok(value)
}

fn options() -> serde_saphyr::Options {
    let mut options = serde_saphyr::Options::default();
    options.strict_booleans = true;
    options.reject_unsupported_tags = true;
    options.with_snippet = false;
    options
}

fn schema<S: Settings>() -> Value {
    schemars::generate::SchemaSettings::draft2020_12()
        .into_generator()
        .into_root_schema_for::<S>()
        .to_value()
}

/// Settings that may leave keys of structs out, which take their values
/// of the default file; then checked.
fn complete<S: Settings>(value: Value, default: &str) -> Result<S, String> {
    completed(value, default, |warning| eprintln!("{warning}"))
}

/// As [`complete`]; `warn` takes what the settings lose on the way.
fn completed<S: Settings>(
    mut value: Value,
    default: &str,
    warn: impl Fn(&str),
) -> Result<S, String> {
    let default = serde_json::to_value(parse::<S>(default)?).map_err(|e| e.to_string())?;
    let schema = schema::<S>();
    if let Value::Object(map) = &mut value {
        for (old, new) in S::renamed() {
            if let Some(kept) = map.remove(*old) {
                if map.contains_key(*new) {
                    warn(&format!(
                        "`{old}` is the old name of `{new}`: `{new}` wins, `{old}` is dropped"
                    ));
                } else {
                    map.insert((*new).to_owned(), kept);
                }
            }
        }
    }
    fill(&mut value, &default, &schema, &schema);
    let mut value: S = serde_json::from_value(value).map_err(|e| e.to_string())?;
    for warning in value.refuse() {
        warn(&warning);
    }
    value.check()?;
    Ok(value)
}

/// Adds the keys of `default` that a struct of `value` leaves out. The
/// schema tells a struct, which has `properties`, from a map, which keeps
/// its own entries.
fn fill(value: &mut Value, default: &Value, schema: &Value, root: &Value) {
    let schema = resolve(schema, root);
    let (Some(properties), Value::Object(value), Value::Object(default)) =
        (schema.get("properties"), value, default)
    else {
        return;
    };
    for (key, default) in default {
        match value.get_mut(key) {
            Some(value) => fill(value, default, &properties[key], root),
            None => {
                value.insert(key.clone(), default.clone());
            }
        }
    }
}

/// The keys of `value` that differ from `default`, the inverse of
/// [`fill`]: a struct keeps its changed keys only, and `null` for a key
/// that `value` leaves out; any other value, such as a map, stays whole,
/// since a map in the file replaces the default map.
fn diff(value: Value, default: &Value, schema: &Value, root: &Value) -> Value {
    let schema = resolve(schema, root);
    let (Some(properties), Value::Object(value), Value::Object(default)) =
        (schema.get("properties"), &value, default)
    else {
        return value;
    };
    let mut changed: Map<String, Value> = default
        .keys()
        .filter(|k| !value.contains_key(*k))
        .map(|k| (k.clone(), Value::Null))
        .collect();
    for (key, value) in value {
        match default.get(key) {
            Some(default) if default == value => {}
            Some(default) => {
                let value = diff(value.clone(), default, &properties[key], root);
                changed.insert(key.clone(), value);
            }
            None => {
                changed.insert(key.clone(), value.clone());
            }
        }
    }
    Value::Object(changed)
}

/// The schema behind a `$ref`, or the struct of an `Option`.
fn resolve<'a>(schema: &'a Value, root: &'a Value) -> &'a Value {
    if let Some(name) = schema["$ref"]
        .as_str()
        .and_then(|r| r.strip_prefix("#/$defs/"))
    {
        return &root["$defs"][name];
    }
    schema["anyOf"]
        .as_array()
        .and_then(|any| {
            any.iter()
                .map(|s| resolve(s, root))
                .find(|s| s.get("properties").is_some())
        })
        .unwrap_or(schema)
}

/// Applies a JSON merge patch (RFC 7386) where the schema has a struct or
/// a map; any other value, such as an enum, takes the patch as it is, so
/// that two variants never merge into one object.
fn merge(target: &mut Value, patch: Value, schema: &Value, root: &Value) {
    let schema = resolve(schema, root);
    let fields = schema.get("properties");
    let entries = schema.get("additionalProperties").filter(|s| s.is_object());
    let Value::Object(patch) = patch else {
        *target = patch;
        return;
    };
    if fields.is_none() && entries.is_none() {
        *target = Value::Object(patch);
        return;
    }
    if !target.is_object() {
        *target = Value::Object(Map::new());
    }
    let Value::Object(target) = target else {
        unreachable!("an object since the line above")
    };
    for (key, value) in patch {
        if value.is_null() {
            target.remove(&key);
        } else {
            let schema = fields.map_or(entries.unwrap_or(&Value::Null), |f| &f[&key]);
            merge(
                target.entry(key).or_insert(Value::Null),
                value,
                schema,
                root,
            );
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::collections::BTreeMap;

    use serde::Deserialize;

    use super::*;

    #[derive(Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
    #[serde(deny_unknown_fields, rename_all = "snake_case")]
    enum Action {
        Close,
        Run(String),
        Spawn(String),
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
    #[serde(deny_unknown_fields)]
    pub(crate) struct Demo {
        pub(crate) gap: u16,
        opacity: f64,
        bindings: BTreeMap<String, Action>,
        frame: Frame,
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize, schemars::JsonSchema)]
    #[serde(deny_unknown_fields)]
    struct Frame {
        width: u16,
        title: Option<String>,
    }

    impl Settings for Demo {
        fn renamed() -> &'static [(&'static str, &'static str)] {
            &[("spacing", "gap")]
        }

        fn check(&self) -> Result<(), String> {
            if (0.0..=1.0).contains(&self.opacity) {
                return Ok(());
            }
            Err("opacity: from 0 to 1".into())
        }
    }

    pub(crate) const DEFAULT: &str = "gap: 4\nopacity: 1.0\nbindings:\n  MOD+q: close\n  MOD+r: {run: foot}\n\
                           frame: {width: 1, title: demo}\n";

    pub(crate) fn dir(name: &str) -> crate::testing::TempDir {
        crate::testing::TempDir::unmade(&format!("chora-kit-{name}"))
    }

    /// With the old and the new name in a file the new one wins and the
    /// old one is dropped, so the file loads (rk-2); a change with the old
    /// name is read as the new one (rk-3).
    #[test]
    fn the_new_name_wins_over_the_old_one_and_a_change_may_use_the_old() {
        let dir = dir("renamed");
        let path = dir.join("demo.yaml");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&path, "gap: 7\nspacing: 9\n").unwrap();
        let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        assert!(file.broken().is_none(), "{:?}", file.broken());
        assert_eq!(file.value.gap, 7, "the new name wins");
        file.set(json!({"spacing": 3})).unwrap();
        assert_eq!(file.value.gap, 3, "the old name in a change is the new");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn set_checks_and_answers_the_new_settings() {
        let dir = dir("set");
        let path = dir.join("chora/demo.yaml");
        let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        assert_eq!(file.get()["gap"], 4);
        assert!(!path.exists(), "a load without a file writes none");
        let answer = file.set(json!({"gap": 8})).unwrap();
        assert_eq!(answer["gap"], 8);
        assert_eq!(answer["opacity"], 1.0, "the other keys stay");
        assert_eq!(file.value.gap, 8);
        assert!(!path.exists(), "set saves nothing");
        file.save().unwrap();
        let saved = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        assert_eq!(saved.value, file.value, "the file round-trips");
        let names: Vec<_> = std::fs::read_dir(dir.join("chora")).unwrap().collect();
        assert_eq!(names.len(), 1, "no temporary file stays: {names:?}");
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A save writes the keys that differ from the default file only: a
    /// changed nested key, a changed map whole, and `null` for an option
    /// that the user cleared; the file round-trips.
    #[test]
    fn a_save_writes_the_changes_only() {
        let dir = dir("diff");
        let path = dir.join("demo.yaml");
        let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        file.set(json!({"frame": {"width": 3}, "bindings": {"MOD+x": "close"}}))
            .unwrap();
        file.value.frame.title = None;
        file.save().unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let saved: Value = serde_saphyr::from_str(&text).unwrap();
        assert_eq!(
            saved,
            json!({
                "bindings": {"MOD+q": "close", "MOD+r": {"run": "foot"}, "MOD+x": "close"},
                "frame": {"width": 3, "title": null},
            }),
            "{text}"
        );
        let loaded = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        assert!(loaded.broken().is_none());
        assert_eq!(loaded.value, file.value, "the file round-trips");
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    /// Settings without a change save an empty mapping, which loads as
    /// the defaults.
    #[test]
    fn unchanged_settings_save_an_empty_mapping() {
        let dir = dir("empty");
        let path = dir.join("demo.yaml");
        let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        file.save().unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text.trim(), "{}");
        let loaded = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        assert!(loaded.broken().is_none());
        assert_eq!(loaded.value, parse::<Demo>(DEFAULT).unwrap());
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    /// The saved file has mode 0600, and a symlink to the settings, for
    /// example into a dotfiles repository, stays a symlink.
    /// A dangling symlink keeps its target too.
    #[test]
    fn a_save_writes_through_a_symlink_with_mode_0600() {
        use std::os::unix::fs::PermissionsExt as _;
        let dir = dir("symlink");
        std::fs::create_dir_all(dir.join("dotfiles")).unwrap();
        let real = dir.join("dotfiles/demo.yaml");
        std::fs::write(&real, "gap: 5\n").unwrap();
        let link = dir.join("demo.yaml");
        std::os::unix::fs::symlink("dotfiles/demo.yaml", &link).unwrap();
        let mut file = File::<Demo>::load(link.clone(), DEFAULT).unwrap();
        file.set(json!({"gap": 6})).unwrap();
        file.save().unwrap();
        assert!(link.symlink_metadata().unwrap().is_symlink());
        assert!(std::fs::read_to_string(&real).unwrap().contains("gap: 6"));
        let mode = real.metadata().unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        std::fs::remove_file(&real).unwrap();
        file.save().unwrap();
        assert!(link.symlink_metadata().unwrap().is_symlink());
        assert!(real.exists());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_wrong_change_fails_and_changes_nothing() {
        let dir = dir("wrong");
        let path = dir.join("demo.yaml");
        let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        for wrong in [
            json!({"opacity": 2.0}),
            json!({"gap": -1}),
            json!({"border": 2}),
            json!({"frame": {"depth": 2}}),
            json!([1]),
        ] {
            let err = file.set(wrong.clone()).unwrap_err();
            assert_eq!(err.code, RpcError::INVALID_PARAMS, "{wrong}");
        }
        assert_eq!(file.value.opacity, 1.0);
        assert!(!path.exists(), "a wrong change writes no file");
    }

    #[test]
    fn the_schema_of_set_takes_single_keys() {
        let methods = File::<Demo>::methods();
        let names: Vec<&str> = methods.iter().map(ExportMethod::name).collect();
        assert_eq!(names, ["settings.get", "settings.reload", "settings.set"]);
        let ExportMethod::Described(set) = &methods[2] else {
            panic!("settings.set has a schema");
        };
        let schema = set.input_schema.as_ref().unwrap();
        assert!(schema.get("required").is_none());
        assert!(schema["$defs"]["Frame"].get("required").is_none());
        assert_eq!(schema["properties"]["gap"]["type"], "integer");
    }

    /// `settings.set` is a JSON merge patch (RFC 7386): structs and maps merge,
    /// `null` removes a map entry and resets a field to its default.
    #[test]
    fn set_merges_a_patch() {
        let dir = dir("merge");
        let path = dir.join("demo.yaml");
        let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        file.set(json!({"frame": {"width": 3}, "gap": 8})).unwrap();
        assert_eq!(file.value.frame.width, 3);
        assert_eq!(
            file.value.frame.title.as_deref(),
            Some("demo"),
            "a nested key stays"
        );
        file.set(json!({"bindings": {"MOD+x": "close", "MOD+q": null}}))
            .unwrap();
        let keys: Vec<&str> = file.value.bindings.keys().map(String::as_str).collect();
        assert_eq!(
            keys,
            ["MOD+r", "MOD+x"],
            "a map merges, null removes an entry"
        );
        file.set(json!({"gap": null, "frame": {"title": null}}))
            .unwrap();
        assert_eq!(file.value.gap, 4, "null resets a field to its default");
        assert_eq!(file.value.frame.title.as_deref(), Some("demo"));
        assert_eq!(file.value.frame.width, 3);
        file.set(json!({"bindings": {"MOD+r": {"spawn": "kitty"}}}))
            .unwrap();
        assert_eq!(
            file.value.bindings["MOD+r"],
            Action::Spawn("kitty".into()),
            "an entry that is no struct takes the patch as it is"
        );
        let err = file.set(json!({"frame": {"width": "wide"}})).unwrap_err();
        assert_eq!(err.code, RpcError::INVALID_PARAMS);
        let _ = std::fs::remove_dir_all(path.parent().unwrap());
    }

    /// A key that a file leaves out takes its default, also in a nested
    /// struct; a map in the file replaces the default map.
    #[test]
    fn a_file_without_keys_takes_their_defaults() {
        let dir = dir("partial");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("demo.yaml");
        std::fs::write(
            &path,
            "gap: 7\nbindings: {MOD+x: close}\nframe: {width: 2}\n",
        )
        .unwrap();
        let file = File::<Demo>::load(path, DEFAULT).unwrap();
        assert_eq!(file.value.gap, 7);
        assert_eq!(file.value.opacity, 1.0);
        assert_eq!(file.value.bindings.len(), 1);
        assert_eq!(file.value.frame.width, 2);
        assert_eq!(file.value.frame.title.as_deref(), Some("demo"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A file with every key that serde needs still takes the default of
    /// an `Option` that it leaves out.
    #[test]
    fn a_file_without_an_option_takes_its_default() {
        let dir = dir("option");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("demo.yaml");
        std::fs::write(
            &path,
            "gap: 7\nopacity: 1.0\nbindings: {}\nframe: {width: 2}\n",
        )
        .unwrap();
        let file = File::<Demo>::load(path, DEFAULT).unwrap();
        assert_eq!(file.value.frame.title.as_deref(), Some("demo"));
        std::fs::remove_dir_all(dir).unwrap();
    }

    /// A file with a key that an update removed, as the `grid` of
    /// chora-mc: the plugin starts with the defaults, the file stays.
    const STALE: &str = "gap: 9\ngrid: 3\n";

    fn stale(name: &str) -> (crate::testing::TempDir, PathBuf, File<Demo>) {
        let dir = dir(name);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("demo.yaml");
        std::fs::write(&path, STALE).unwrap();
        let file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        (dir, path, file)
    }

    #[test]
    fn a_wrong_file_loads_the_defaults_and_stays() {
        let (_dir, path, mut file) = stale("stale-load");
        assert_eq!(file.value, parse::<Demo>(DEFAULT).unwrap());
        let err = file.broken().unwrap();
        assert!(err.contains("demo.yaml") && err.contains("grid"), "{err}");
        let err = file.save().unwrap_err();
        assert!(err.message.contains("settings.reload"), "{}", err.message);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), STALE);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    #[test]
    fn set_refuses_while_the_file_is_wrong() {
        let (_dir, path, mut file) = stale("stale-set");
        let err = file.set(json!({"opacity": 0.5})).unwrap_err();
        assert_eq!(err.code, RpcError::REJECTED);
        assert!(err.message.contains("demo.yaml"), "{}", err.message);
        assert_eq!(file.value.opacity, 1.0, "the settings stay");
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// A reload of a wrong file keeps the settings and refuses `set`; a
    /// reload after the fix takes the file and allows `set` again.
    #[test]
    fn a_reload_after_the_fix_ends_the_refusal() {
        let (_dir, path, mut file) = stale("stale-reload");
        let err = file.reload().unwrap_err();
        assert_eq!(err.code, RpcError::INVALID_PARAMS);
        assert_eq!(file.value.gap, 4);
        std::fs::write(&path, "gap: 9\n").unwrap();
        assert_eq!(file.reload().unwrap()["gap"], 9);
        assert!(file.broken().is_none());
        file.set(json!({"opacity": 0.5})).unwrap();
        std::fs::write(&path, STALE).unwrap();
        file.reload().unwrap_err();
        assert!(
            file.set(json!({"gap": 1})).is_err(),
            "a wrong reload refuses too"
        );
        assert_eq!(std::fs::read_to_string(&path).unwrap(), STALE);
        std::fs::remove_dir_all(path.parent().unwrap()).unwrap();
    }

    /// An edit by hand that no reload took yet: a save of the look, such as
    /// a click in a dialog, leaves it, and a reload takes it.
    #[test]
    fn a_save_leaves_an_edit_that_no_reload_took() {
        let dir = crate::testing::TempDir::new("edited");
        let path = dir.path().join("demo.yaml");
        let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        file.set(json!({"gap": 5})).unwrap();
        file.save().unwrap();
        file.set(json!({"gap": 6})).unwrap();
        file.save().unwrap();
        std::fs::write(&path, "# the same settings\ngap: 6\n").unwrap();
        file.save().unwrap();
        std::fs::write(&path, "gap: 9\n").unwrap();
        file.set(json!({"opacity": 0.5})).unwrap();
        let err = file.save().unwrap_err();
        assert!(err.message.contains("settings.reload"), "{}", err.message);
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "gap: 9\n");
        assert_eq!(file.reload().unwrap()["gap"], 9);
        file.save().unwrap();
        std::fs::remove_file(&path).unwrap();
        file.save().unwrap();
        assert!(path.exists(), "a file that is gone has no edit");
    }

    /// A person who empties the file, or turns all of it into comments, wants
    /// the defaults back.
    #[test]
    fn an_empty_file_has_the_defaults() {
        let dir = crate::testing::TempDir::new("empty");
        let path = dir.path().join("demo.yaml");
        for text in ["", "\n", "# gap: 9\r\n# alles aus\r\n", "---\n"] {
            std::fs::write(&path, text).unwrap();
            let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
            assert_eq!(file.broken(), None, "{text:?}");
            assert_eq!(file.value, parse::<Demo>(DEFAULT).unwrap());
            file.set(json!({"gap": 9})).unwrap();
            file.save().unwrap();
        }
    }

    /// A file that the person made read-only is theirs alone.
    #[test]
    fn a_save_leaves_a_read_only_file() {
        let dir = crate::testing::TempDir::new("read-only");
        let path = dir.path().join("demo.yaml");
        std::fs::write(&path, "gap: 9\n").unwrap();
        let mut mode = std::fs::metadata(&path).unwrap().permissions();
        mode.set_readonly(true);
        std::fs::set_permissions(&path, mode).unwrap();
        let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        file.set(json!({"gap": 5})).unwrap();
        let err = file.save().unwrap_err();
        assert!(err.message.contains("read-only"), "{}", err.message);
        assert_eq!(err.data, Some(unsaved::cause(libc::EACCES)));
        assert_eq!(std::fs::read_to_string(&path).unwrap(), "gap: 9\n");
    }

    /// A value at a wrong place of the file, which may be a secret,
    /// reaches neither the stored error nor the answer of a refused
    /// `set`; the place or the kind of the fault stays.
    #[test]
    fn the_error_of_a_broken_file_has_no_value_of_the_file() {
        let dir = dir("secret");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("demo.yaml");
        for (text, fault) in [
            (
                "frame: \"Bearer sk-MARKER\"\n",
                "invalid type: string, expected struct Frame",
            ),
            ("gap: sk-MARKER\n", "invalid type: string, expected u16"),
            (
                "bindings:\n  MOD+q: sk-MARKER\n",
                "unknown variant, expected one of `close`",
            ),
            ("frame: {title: [sk-MARKER\n", "line 1"),
        ] {
            std::fs::write(&path, text).unwrap();
            let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
            let err = file.broken().unwrap().to_owned();
            assert!(!err.contains("MARKER"), "{err}");
            assert!(err.contains(fault), "{err}");
            let refused = file.set(json!({"gap": 8})).unwrap_err().message;
            assert!(!refused.contains("MARKER"), "{refused}");
            let reloaded = file.reload().unwrap_err().message;
            assert!(!reloaded.contains("MARKER"), "{reloaded}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }
}
