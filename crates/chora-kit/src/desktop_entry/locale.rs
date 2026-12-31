//! The translations in a desktop file: which one is in the language of the
//! session, by the rules of the Desktop Entry Specification.

/// The names of a locale such as `de_DE.UTF-8@euro` in the keys of a desktop
/// file, the best first: with the country and the modifier, with one of
/// them, with none. The default locale has no name there.
fn names_of(locale: &str) -> Vec<String> {
    let (rest, modifier) = locale.split_once('@').unwrap_or((locale, ""));
    let rest = rest.split('.').next().unwrap_or(rest);
    let (language, country) = rest.split_once('_').unwrap_or((rest, ""));
    if matches!(language, "" | "C" | "POSIX") {
        return Vec::new();
    }
    let mut names = Vec::new();
    for country in [country, ""] {
        for modifier in [modifier, ""] {
            let mut name = language.to_owned();
            for (sign, part) in [('_', country), ('@', modifier)] {
                if !part.is_empty() {
                    name.push(sign);
                    name.push_str(part);
                }
            }
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    names
}

/// The [`names_of`] the locale of the session, for its messages.
pub(super) fn session_locale() -> Vec<String> {
    let set = |name: &&str| std::env::var(name).ok().filter(|v| !v.is_empty());
    let locale = (["LC_ALL", "LC_MESSAGES", "LANG"].iter()).find_map(set);
    names_of(&locale.unwrap_or_default())
}

/// A value of a desktop file that has translations.
#[derive(Default)]
pub(super) struct Translated {
    /// The value without a language.
    pub(super) plain: String,
    /// The best translation so far, and its place among the names of the
    /// locale.
    best: Option<(usize, String)>,
}

impl Translated {
    /// Takes the value of a key with this locale, if it is one of `locale`.
    pub(super) fn take(&mut self, tag: Option<&str>, value: String, locale: &[String]) {
        let Some(tag) = tag else {
            self.plain = value;
            return;
        };
        let place = locale.iter().position(|name| name == tag);
        if let Some(place) = place.filter(|p| self.best.as_ref().is_none_or(|(b, _)| p < b)) {
            self.best = Some((place, value));
        }
    }

    /// The value in the language of the session, and the one without a
    /// language when it is another.
    pub(super) fn both(self) -> (String, Option<String>) {
        match self.best {
            Some((_, best)) => (best, Some(self.plain)),
            None => (self.plain, None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{super::parse, names_of};

    #[test]
    fn a_name_is_in_the_language_of_the_session() {
        let text = "[Desktop Entry]\nName[de]=Dateien\nName=Files\nName[de_AT]=Dokumente\n\
                    GenericName[de@old]=Alt\nGenericName=Manager\nKeywords=folder;\n\
                    Keywords[de]=umbenennen;\nIcon[de]=wrong\n";
        let read = |locale| parse(text, &[], &names_of(locale)).unwrap();
        for (locale, name, generic) in [
            ("de_DE.UTF-8", "Dateien", "Manager"),
            ("de_AT@old", "Dokumente", "Alt"),
            ("en_US.UTF-8", "Files", "Manager"),
            ("C.UTF-8", "Files", "Manager"),
        ] {
            let entry = read(locale);
            assert_eq!([entry.name, entry.generic], [name, generic], "{locale}");
            assert_eq!(entry.icon, "");
        }
        assert_eq!(read("de").keywords, ["umbenennen", "folder", "Files"]);
        assert_eq!(read("C").keywords, ["folder"]);
        assert_eq!(names_of("a_B.c@d"), ["a_B@d", "a_B", "a@d", "a"]);
    }
}
