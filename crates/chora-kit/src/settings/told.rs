//! What the person hears of the settings file of a look at its start: that
//! the look cannot read it, or that its own list of keys is older than the
//! keys of the look.

use std::path::Path;

use super::{File, Settings, completed, options};
use crate::{
    conn::Conn,
    notice::{self, Notice, Urgency},
    words::Language,
};
use chora_scene::{Binding, Event};

use serde_json::{Map, Value};

/// The event of the notice server once it serves.
const SERVES: &str = "notify.ready";

/// How many keys a notice names before it only counts them.
const NAMED: usize = 4;

/// A notice of the settings file.
#[derive(Debug, PartialEq)]
struct News {
    title: String,
    text: String,
    urgency: Urgency,
    /// What the state directory keeps, so that the notice shows once.
    once: Option<String>,
}

impl<S: Settings> File<S> {
    /// Tells the person with a notice that the look `name` cannot read its
    /// settings file, at each start, or that the `bindings` of the file
    /// lack keys of the default, once for each file and version. A thread
    /// shows it, since the notice server may start after the look.
    pub fn tell(&self, name: &'static str) {
        let record = chora_scene::paths::state_home()
            .map(|state| state.join(format!("chora/{name}-keys-told")));
        let Some(news) = self.due(name, record.as_deref(), Language::of_session()) else {
            return;
        };
        std::thread::spawn(move || {
            if !show(name, &news) {
                return;
            }
            let (Some(file), Some(once)) = (record, news.once) else {
                return;
            };
            if let Err(err) = crate::write_file(&file, once.as_bytes()) {
                eprintln!("chora-{name}: {}: {err}", file.display());
            }
        });
    }

    /// The notice for the settings file, unless `record` says that the
    /// person had it.
    fn due(&self, name: &str, record: Option<&Path>, language: Language) -> Option<News> {
        let told = record.and_then(|file| crate::read_text(file, crate::MAX_TEXT).ok());
        self.news(name, language)
            .filter(|news| news.once.is_none() || news.once != told)
    }

    /// The notice for the settings file, if there is something to say.
    fn news(&self, name: &str, language: Language) -> Option<News> {
        let text = crate::read_text(self.file(), crate::MAX_TEXT).unwrap_or_default();
        let path = self.file();
        if let Some(err) = self.broken() {
            let place = place::<S>(&text, self.default);
            return Some(refused(name, path, err, &place, language));
        }
        let missing = missing(bindings(&text).as_ref(), bindings(self.default).as_ref());
        (!missing.is_empty()).then(|| old_keys(name, path, &missing, language))
    }
}

/// Shows the notice as soon as the notice server serves; answers whether
/// it did before the core went.
fn show(name: &str, news: &News) -> bool {
    let notice = Notice {
        app: name,
        icon: "",
        summary: &news.title,
        body: &news.text,
        expire_ms: 0,
        urgency: news.urgency,
    };
    let shown = Conn::visit(&format!("chora-{name}.settings")).and_then(|mut conn| {
        conn.listen(&[SERVES])?;
        while notice::show(&mut conn, None, &notice).is_err() {
            while !matches!(conn.next_event()?, Event::Emitted { event, .. } if event == SERVES) {}
        }
        Ok(())
    });
    shown.is_ok()
}

/// A path as a person writes it, with `~` for the home directory.
fn written(path: &Path) -> String {
    (chora_scene::paths::home())
        .and_then(|home| Some(format!("~/{}", path.strip_prefix(home).ok()?.display())))
        .unwrap_or_else(|| path.display().to_string())
}

/// The notice of a file that the look cannot read: the place and the
/// reason, without the list of all values that would do.
fn refused(name: &str, path: &Path, err: &str, place: &Place, language: Language) -> News {
    let reason = err.strip_prefix(&*path.to_string_lossy()).unwrap_or(err);
    let reason = reason.trim_start_matches(": ");
    let reason = reason.split(", expected one of").next().unwrap_or(reason);
    let line = place.line.map(|line| match language {
        Language::En => format!("Line {line}, "),
        Language::De => format!("Zeile {line}, "),
    });
    let key = (!place.key.is_empty()).then(|| format!("{}: ", place.key.join(".")));
    let fault = [line, key, Some(reason.to_owned())].map(Option::unwrap_or_default);
    let (fault, path) = (fault.concat(), written(path));
    let (title, text) = match language {
        Language::En => (
            format!("The settings of {name} are not read"),
            format!("{fault}. The default settings apply until {path} is right."),
        ),
        Language::De => (
            format!("Die Einstellungen von {name} gelten nicht"),
            format!("{fault}. Bis {path} stimmt, gelten die Vorgaben."),
        ),
    };
    News {
        title,
        text,
        urgency: Urgency::Critical,
        once: None,
    }
}

/// The notice of a file whose list of keys lacks keys of the default.
fn old_keys(name: &str, path: &Path, missing: &[String], language: Language) -> News {
    let count = missing.len();
    let named = missing[..count.min(NAMED)].join(", ");
    let keys = match (count.saturating_sub(NAMED), language) {
        (0, _) => named,
        (more, Language::En) => format!("{named} and {more} more"),
        (more, Language::De) => format!("{named} und {more} weitere"),
    };
    let file = written(path);
    let (title, text) = match language {
        Language::En => (
            format!("Keys of {name} are missing: {count}"),
            format!(
                "Your list of keys lacks {keys}. Add those that you want to {file}, or take \
                 `bindings` out of it to have them all."
            ),
        ),
        Language::De => (
            format!("In {name} fehlen Tasten: {count}"),
            format!(
                "Deiner Liste der Tasten fehlen {keys}. Ergänze die gewünschten in {file}, oder \
                 nimm dort `bindings` heraus, dann gelten alle."
            ),
        ),
    };
    let version = env!("CARGO_PKG_VERSION");
    News {
        title,
        text,
        urgency: Urgency::Normal,
        once: Some(format!("{version} {}\n", path.display())),
    }
}

/// The `bindings` of a settings file; none when it sets none.
fn bindings(text: &str) -> Option<Map<String, Value>> {
    let file: Value = serde_saphyr::from_str_with_options(text, options()).ok()?;
    file.get("bindings")?.as_object().cloned()
}

/// The keys of the default that the list of the file lacks, however the
/// file writes them.
fn missing(own: Option<&Map<String, Value>>, default: Option<&Map<String, Value>>) -> Vec<String> {
    let (Some(own), Some(default)) = (own, default) else {
        return Vec::new();
    };
    let plain = |key: &str| (key.parse::<Binding>()).map_or_else(|_| key.into(), |b| b.to_string());
    let own: Vec<String> = own.keys().map(|key| plain(key)).collect();
    (default.keys())
        .filter(|key| !own.contains(&plain(key)))
        .cloned()
        .collect()
}

/// Where a settings file is wrong.
#[derive(Debug, Default, PartialEq)]
struct Place {
    /// The names down to the wrong value.
    key: Vec<String>,
    line: Option<usize>,
}

/// The value that makes a settings file wrong: the one that is wrong also
/// when it stands alone. Empty for a file that is no YAML, whose error
/// names the line itself.
fn place<S: Settings>(text: &str, default: &str) -> Place {
    let Ok(mut value) = serde_saphyr::from_str_with_options::<Value>(text, options()) else {
        return Place::default();
    };
    let mut key: Vec<String> = Vec::new();
    while let Value::Object(map) = value {
        let wrong = map.into_iter().find(|(name, value)| {
            let alone = (key.iter().rev()).fold(
                serde_json::json!({ name: value }),
                |inner, outer| serde_json::json!({ outer: inner }),
            );
            completed::<S>(alone, default, |_| {}).is_err()
        });
        let Some((name, inner)) = wrong else {
            break;
        };
        key.push(name);
        value = inner;
    }
    let line = line_of(text, &key);
    Place { key, line }
}

/// The line of a key of a YAML text, counted from 1.
fn line_of(text: &str, key: &[String]) -> Option<usize> {
    let quotes = ['"', '\''];
    let names = |line: &str, key: &str| {
        line.split(['{', ',']).any(|part| {
            let part = part.trim_start().trim_start_matches(quotes);
            part.strip_prefix(key).is_some_and(|rest| {
                rest.trim_start_matches(quotes)
                    .trim_start()
                    .starts_with(':')
            })
        })
    };
    let mut at = None;
    for (depth, key) in key.iter().enumerate() {
        let mut lines = (text.lines().enumerate()).skip(at.unwrap_or(0));
        at = lines
            .find(|(_, line)| (depth > 0 || !line.starts_with([' ', '#'])) && names(line, key))
            .map(|(n, _)| n);
        at?;
    }
    at.map(|n| n + 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{
        Store as _,
        tests::{DEFAULT, Demo, dir},
    };

    fn news(text: &str, language: Language) -> Option<News> {
        let dir = dir("told");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("demo.yaml");
        std::fs::write(&path, text).unwrap();
        let file = File::<Demo>::load(path, DEFAULT).unwrap();
        file.news("demo", language)
    }

    /// The list of keys of a file replaces the one of the look, so a file
    /// from an older version hides the new keys.
    #[test]
    fn a_file_with_an_older_list_of_keys_is_told() {
        let old = news("bindings:\n  MOD+q: close\n", Language::En).expect("a notice");
        assert_eq!(old.title, "Keys of demo are missing: 1");
        assert!(old.text.contains("demo.yaml"), "{}", old.text);
        assert!(old.text.contains("MOD+r"), "{}", old.text);
        assert!(!old.text.contains("MOD+q"), "{}", old.text);
        let once = old.once.expect("shows once");
        assert!(once.contains(env!("CARGO_PKG_VERSION")) && once.contains("demo.yaml"));
        let german = news("bindings: {MOD+q: close}\n", Language::De).expect("a notice");
        assert_eq!(german.title, "In demo fehlen Tasten: 1");
    }

    /// The missing keys are told once for a file and a version, a refused
    /// file at each start.
    #[test]
    fn the_missing_keys_are_told_once_for_a_file_and_a_version() {
        let dir = dir("told-once");
        std::fs::create_dir_all(&dir).unwrap();
        let (path, record) = (dir.join("demo.yaml"), dir.join("told"));
        std::fs::write(&path, "bindings:\n  MOD+q: close\n").unwrap();
        let mut file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
        let due = |file: &File<Demo>| file.due("demo", Some(&record), Language::En);
        let first = due(&file).expect("the first start tells");
        std::fs::write(&record, first.once.unwrap()).unwrap();
        assert_eq!(due(&file), None, "the next start is quiet");
        std::fs::write(&record, format!("0.0.1 {}\n", path.display())).unwrap();
        assert!(due(&file).is_some(), "a new version tells again");
        std::fs::write(&path, "gap: far\n").unwrap();
        file.reload().unwrap_err();
        assert!(due(&file).is_some_and(|news| news.once.is_none()));
    }

    #[test]
    fn a_file_with_all_keys_or_without_a_list_is_quiet() {
        assert_eq!(news("gap: 7\n", Language::En), None);
        let all = "bindings:\n  MOD+q: close\n  MOD+r: close\n  MOD+x: close\n";
        assert_eq!(news(all, Language::En), None);
    }

    /// The spelling of a key is free: the core reads both the same.
    #[test]
    fn a_key_in_another_spelling_is_there() {
        let missing = |own: &str, default: &str| {
            let [own, default] =
                [own, default].map(|key| Map::from_iter([(key.to_owned(), Value::Null)]));
            missing(Some(&own), Some(&default))
        };
        assert_eq!(missing("shift+super+q", "Super+Shift+q"), [""; 0]);
        assert_eq!(missing("Super+q", "Super+Shift+q"), ["Super+Shift+q"]);
    }

    /// The notice of a refused file names the key and the line, for each
    /// depth and both styles of YAML, and no value of the file.
    #[test]
    fn a_refused_file_is_told_with_the_key_and_the_line() {
        for (text, place) in [
            ("# a\ngap: 7\ngrid: 3\n", "Line 3, grid: "),
            ("gap: SECRET\n", "Line 1, gap: "),
            ("gap: 7\nopacity: 2.0\n", "Line 2, opacity: "),
            (
                "bindings:\n  MOD+r: close\n  MOD+q: SECRET\n",
                "Line 3, bindings.MOD+q: ",
            ),
            (
                "gap: 1\nframe: {title: a, width: SECRET}\n",
                "Line 2, frame.width: ",
            ),
            ("frame:\n  gap: 2\ngap: 3\n", "Line 2, frame.gap: "),
        ] {
            let told = news(text, Language::En).expect("a notice");
            assert!(told.text.contains(place), "{text}: {}", told.text);
            assert!(!told.text.contains("SECRET"), "{}", told.text);
            assert_eq!((told.urgency, told.once), (Urgency::Critical, None));
        }
        let told = news("frame: {title: [a\n", Language::De).expect("a notice");
        assert!(told.text.contains("line 1"), "{}", told.text);
        assert!(told.title.contains("Einstellungen"), "{}", told.title);
    }
}
