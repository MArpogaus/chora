//! What the person hears of the settings file of a look at its start: that
//! the look cannot read it, that it has settings which moved, or that its own
//! list of keys is older than the keys of the look.

use std::path::{Path, PathBuf};

use super::{File, Settings, completed, retired::Retired, without_value, written as parsed};
use crate::{
    conn::Conn,
    notice::{self, Notice, Urgency},
    words::Language,
};
use chora_scene::Event;

use serde_json::Value;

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
    /// settings file, at each start, or which settings of the file moved and
    /// which keys of the default its `bindings` lack, once for each file and
    /// version, also in the log. A thread shows it, since the notice server may start after
    /// the look.
    pub fn tell(&self, name: &'static str) {
        let language = Language::of_session();
        let news = [
            ("moved", self.moved(name, language)),
            ("keys", self.news(name, language)),
        ];
        deliver(name, news.into_iter());
    }

    /// The notice for the settings of the file that moved to another place.
    fn moved(&self, name: &str, language: Language) -> Option<News> {
        let text = crate::read_text(self.file(), crate::MAX_TEXT).ok()?;
        let (_, retired) = parsed::<S>(&text).ok()?;
        (!retired.is_empty()).then(|| moved(name, self.file(), &retired, language))
    }

    /// The notice for the settings file, if there is something to say.
    fn news(&self, name: &str, language: Language) -> Option<News> {
        let path = self.file();
        if let Some(err) = self.broken() {
            let text = crate::read_text(path, crate::MAX_TEXT).unwrap_or_default();
            let place = place::<S>(&text, self.default, err);
            return Some(refused(name, path, err, &place, language));
        }
        let missing = self.missing_keys();
        (!missing.is_empty()).then(|| old_keys(name, path, &missing, language))
    }

    /// The keys that the look would have without the `bindings` of its file
    /// and lacks with them, however the file writes them.
    #[must_use]
    pub fn missing_keys(&self) -> Vec<String> {
        let text = crate::read_text(self.file(), crate::MAX_TEXT).unwrap_or_default();
        let (mut file, _) = parsed::<S>(&text).unwrap_or_default();
        let own = file
            .as_object_mut()
            .and_then(|file| file.remove("bindings"));
        let Some(Value::Object(own)) = own else {
            return Vec::new();
        };
        let full = completed::<S>(file, self.default, |_| {})
            .and_then(|full| serde_json::to_value(full).map_err(|err| err.to_string()));
        let mut full = full.unwrap_or_default();
        let own: Vec<String> = own.keys().map(|key| self.value.spelled(key)).collect();
        (full["bindings"].as_object_mut().into_iter())
            .flat_map(|full| full.keys())
            .filter(|key| !own.contains(&self.value.spelled(key)))
            .cloned()
            .collect()
    }
}

/// Tells the person with a notice once for each version and file what
/// `title_and_text` says of the settings file `path`, which it gets as a
/// person writes it; `of` names the record of it.
pub fn tell_once(
    name: &'static str,
    of: &str,
    path: &Path,
    title_and_text: impl FnOnce(&str, Language) -> (String, String),
) {
    let (title, text) = title_and_text(&written(path), Language::of_session());
    let news = News {
        title,
        text,
        urgency: Urgency::Normal,
        once: Some(once(path)),
    };
    deliver(name, std::iter::once((of, Some(news))));
}

/// Shows the news that the person has not had, each with the name of its
/// record, from a thread.
fn deliver<'a>(name: &'static str, news: impl Iterator<Item = (&'a str, Option<News>)>) {
    let record = |of: &str| {
        chora_scene::paths::state_home().map(|state| state.join(format!("chora/{name}-{of}-told")))
    };
    let news: Vec<(News, Option<PathBuf>)> = news
        .filter_map(|(of, news)| {
            let record = record(of);
            Some((due(news, record.as_deref())?, record))
        })
        .collect();
    if news.is_empty() {
        return;
    }
    for (news, _) in news.iter().filter(|(news, _)| news.once.is_some()) {
        eprintln!("chora-{name}: {}: {}", news.title, news.text);
    }
    std::thread::spawn(move || {
        for (news, record) in news {
            if !show(name, &news) {
                return;
            }
            let (Some(file), Some(once)) = (record, news.once) else {
                continue;
            };
            if let Err(err) = crate::write_file(&file, once.as_bytes()) {
                eprintln!("chora-{name}: {}: {err}", file.display());
            }
        }
    });
}

/// The news, unless `record` says that the person had it.
fn due(news: Option<News>, record: Option<&Path>) -> Option<News> {
    let told = record.and_then(|file| crate::read_text(file, crate::MAX_TEXT).ok());
    news.filter(|news| news.once.is_none() || news.once != told)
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
            format!("{fault}. {path}: until this is right, the default settings apply."),
        ),
        Language::De => (
            format!("Die Einstellungen von {name} gelten nicht"),
            format!("{fault}. {path}: bis das stimmt, gelten die Vorgaben."),
        ),
    };
    News {
        title,
        text,
        urgency: Urgency::Critical,
        once: None,
    }
}

/// The notice of a file with settings that moved: each with its new place.
fn moved(name: &str, path: &Path, retired: &[&Retired], language: Language) -> News {
    let title = match language {
        Language::En => format!("Settings of {name} that moved: {}", retired.len()),
        Language::De => format!("Einstellungen von {name} sind umgezogen: {}", retired.len()),
    };
    let sentences: Vec<String> = retired.iter().map(|r| r.sentence(language)).collect();
    let keys: Vec<String> = retired.iter().map(|r| r.key()).collect();
    News {
        title,
        text: format!("{} ({})", sentences.join(" "), written(path)),
        urgency: Urgency::Normal,
        once: Some(format!("{}{}\n", once(path), keys.join(" "))),
    }
}

/// What a record says after a notice: the version and the file.
fn once(path: &Path) -> String {
    format!("{} {}\n", env!("CARGO_PKG_VERSION"), path.display())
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
            format!("Take `bindings` out of {file}, or add there: {keys}."),
        ),
        Language::De => (
            format!("In {name} fehlen Tasten: {count}"),
            format!("Nimm `bindings` aus {file}, oder ergänze dort: {keys}."),
        ),
    };
    News {
        title,
        text,
        urgency: Urgency::Normal,
        once: Some(once(path)),
    }
}

/// Where a settings file is wrong.
#[derive(Debug, Default, PartialEq)]
struct Place {
    /// The names down to the wrong value.
    key: Vec<String>,
    line: Option<usize>,
}

/// The value that `err`, the error of the whole file, is about: the
/// deepest one that gives the same error when it stands alone. Empty for a
/// file that is no YAML, whose error names the line itself, for an error of
/// more than one value, and for a text that changed since.
fn place<S: Settings>(text: &str, default: &str, err: &str) -> Place {
    let Ok((mut value, _)) = parsed::<S>(text) else {
        return Place::default();
    };
    let fault = |value: Value| completed::<S>(value, default, |_| {}).err();
    let Some(whole) = fault(value.clone()).filter(|whole| err.ends_with(&without_value(whole)))
    else {
        return Place::default();
    };
    let mut key: Vec<String> = Vec::new();
    while let Value::Object(map) = value {
        let wrong = map.into_iter().find(|(name, value)| {
            let alone = (key.iter().rev()).fold(
                serde_json::json!({ name: value }),
                |inner, outer| serde_json::json!({ outer: inner }),
            );
            fault(alone).as_ref() == Some(&whole)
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
        Store as _, parse,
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
        let due = |file: &File<Demo>| due(file.news("demo", Language::En), Some(&record));
        let first = due(&file).expect("the first start tells");
        std::fs::write(&record, first.once.unwrap()).unwrap();
        assert_eq!(due(&file), None, "the next start is quiet");
        std::fs::write(&record, format!("0.0.1 {}\n", path.display())).unwrap();
        assert!(due(&file).is_some(), "a new version tells again");
        std::fs::write(&path, "gap: far\n").unwrap();
        file.reload().unwrap_err();
        assert!(due(&file).is_some_and(|news| news.once.is_none()));
    }

    /// A key that came into the file later is told too.
    #[test]
    fn each_set_of_moved_keys_is_told_once() {
        let dir = dir("told-moved");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("demo.yaml");
        let once = |text: &str| {
            std::fs::write(&path, text).unwrap();
            let file = File::<Demo>::load(path.clone(), DEFAULT).unwrap();
            file.moved("demo", Language::En).unwrap().once
        };
        assert_eq!(once("theme: dark\n"), once("theme: light\n"));
        assert_ne!(once("theme: dark\n"), once("theme: dark\nkeys: {}\n"));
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
        let spelled = |key| parse::<Demo>(DEFAULT).unwrap().spelled(key);
        assert_eq!(spelled("shift+super+q"), spelled("Super+Shift+q"));
        assert_ne!(spelled("Super+q"), spelled("Super+Shift+q"));
    }

    /// Of a file with two faults the notice names one, with the reason and
    /// the place of that one.
    #[test]
    fn a_file_with_two_faults_is_told_with_the_reason_of_the_named_place() {
        for (text, told) in [
            (
                "opacity: 2.0\nspacing: far\n",
                "Line 2, spacing: invalid type: string, expected u16",
            ),
            (
                "bindings: {MOD+q: SECRET}\nopacity: 2.0\nframe: {width: wide}\n",
                "Line 1, bindings.MOD+q: unknown variant",
            ),
            (
                "frame: {width: 1, title: 4}\nbindings: {MOD+q: close}\nopacity: 3.0\n",
                "Line 1, frame.title: invalid type: integer",
            ),
        ] {
            let news = news(text, Language::En).expect("a notice");
            assert!(news.text.starts_with(told), "{text}: {}", news.text);
        }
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
