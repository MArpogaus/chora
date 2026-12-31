//! Desktop entries: the applications of the XDG desktop files, as a
//! menu or a launcher shows them.

use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use crate::xdg;

mod locale;
use locale::{Translated, session_locale};

/// The fields of a desktop file that a menu uses.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Entry {
    /// The name.
    pub name: String,
    /// The name without a language, by which a program and its settings page
    /// know each other.
    pub plain_name: String,
    /// The command line without field codes.
    pub exec: String,
    /// The icon name, or the path of an icon file.
    pub icon: String,
    /// The categories, main and additional.
    pub categories: Vec<String>,
    /// The generic name, such as Text Editor.
    pub generic: String,
    /// The words that find the program in a search.
    pub keywords: Vec<String>,
    /// The program that must be installed, when the file names one.
    pub try_exec: String,
    /// The directory that the program starts in, when the file names one.
    pub path: String,
    /// The program runs in a terminal.
    pub terminal: bool,
    /// Hidden, not shown, or not an application.
    pub hidden: bool,
}

/// The entries of the desktop files in the XDG data directories, hidden
/// ones too. A desktop file ID in an earlier directory hides those in
/// later ones.
#[must_use]
pub fn applications() -> Vec<Entry> {
    applications_in(&xdg::data_dirs())
}

/// The name of the program with this application id in the menus: that of
/// the desktop file of the same name in the first of these data
/// directories that has one. The id comes from the program, so one with a
/// `/` names nothing.
#[must_use]
pub fn app_name(dirs: &[PathBuf], app_id: &str) -> Option<String> {
    Some(app(dirs, app_id)?.name).filter(|name| !name.is_empty())
}

/// The icon of the program with this application id, from the same file as
/// its [`app_name`]: a name or a path.
#[must_use]
pub fn app_icon(dirs: &[PathBuf], app_id: &str) -> Option<String> {
    Some(app(dirs, app_id)?.icon).filter(|icon| !icon.is_empty())
}

fn app(dirs: &[PathBuf], app_id: &str) -> Option<Entry> {
    if app_id.contains('/') {
        return None;
    }
    let file = format!("applications/{app_id}.desktop");
    let path = (dirs.iter().map(|dir| dir.join(&file))).find(|path| path.is_file())?;
    parse(
        &crate::read_text(&path, crate::MAX_TEXT).ok()?,
        &[],
        &session_locale(),
    )
}

/// When something was last installed or removed: the times of the folders
/// that [`applications`] reads.
#[must_use]
pub fn installed_at() -> Vec<Option<std::time::SystemTime>> {
    let changed = |dir: PathBuf| std::fs::metadata(dir.join("applications"))?.modified();
    (xdg::data_dirs().into_iter())
        .map(|dir| changed(dir).ok())
        .collect()
}

/// As [`applications`], for the desktop files below `applications` of
/// these data directories, in their order and by ID within one: an entry
/// of a directory in front comes before those behind it.
#[must_use]
pub fn applications_in(dirs: &[PathBuf]) -> Vec<Entry> {
    let desktops = current_desktops();
    let desktops: Vec<&str> = desktops.iter().map(String::as_str).collect();
    let locale = session_locale();
    let mut seen = HashSet::new();
    let mut entries = Vec::new();
    for dir in dirs {
        let dir = dir.join("applications");
        let mut files = desktop_files(&dir, &dir);
        files.sort();
        files.retain(|(id, _)| seen.insert(id.clone()));
        entries.extend(files.into_iter().filter_map(|(_, path)| {
            let text = crate::read_text(&path, crate::MAX_TEXT).ok()?;
            parse(&text, &desktops, &locale)
        }));
    }
    entries
}

/// The names of the current desktop, from `$XDG_CURRENT_DESKTOP`, for
/// `OnlyShowIn` and `NotShowIn`.
fn current_desktops() -> Vec<String> {
    std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .split(':')
        .filter(|d| !d.is_empty())
        .map(String::from)
        .collect()
}

/// The desktop files below a directory and their IDs: the path from
/// `base` with `-` for `/`.
fn desktop_files(dir: &Path, base: &Path) -> Vec<(String, PathBuf)> {
    let mut out = Vec::new();
    for path in fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
    {
        if path.is_dir() {
            out.extend(desktop_files(&path, base));
        } else if path.extension().is_some_and(|e| e == "desktop") {
            let id = path.strip_prefix(base).unwrap_or(&path);
            out.push((id.to_string_lossy().replace('/', "-"), path));
        }
    }
    out
}

/// The `[Desktop Entry]` group of a desktop file, if it has one with a
/// name. `desktops` are the names of the current desktop for `OnlyShowIn`
/// and `NotShowIn`, `locale` the names of the locale of the session. The words without a
/// language stay keywords beside their translations: a person knows a
/// program by either.
fn parse(text: &str, desktops: &[&str], locale: &[String]) -> Option<Entry> {
    let mut entry = Entry::default();
    let [mut name, mut generic, mut keywords] = [(); 3].map(|()| Translated::default());
    let mut found = false;
    let mut group = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            group = line == "[Desktop Entry]";
            found |= group;
            continue;
        }
        let Some((key, value)) = line.split_once('=').filter(|_| group) else {
            continue;
        };
        let value = unescape(value.trim());
        let listed = value.split(';').any(|d| desktops.contains(&d));
        let key = key.trim();
        let (key, tag) = match key.strip_suffix(']').and_then(|k| k.split_once('[')) {
            Some((key, tag)) => (key, Some(tag)),
            None => (key, None),
        };
        match key {
            "Name" => name.take(tag, value, locale),
            "GenericName" => generic.take(tag, value, locale),
            "Keywords" => keywords.take(tag, value, locale),
            _ if tag.is_some() => {}
            "Exec" => entry.exec = strip_field_codes(&value),
            "Icon" => entry.icon = value,
            "Categories" => entry.categories = list(&value),
            "TryExec" => entry.try_exec = value,
            "Path" => entry.path = value,
            "Terminal" => entry.terminal = value == "true",
            "Type" => entry.hidden |= value != "Application",
            "NoDisplay" | "Hidden" => entry.hidden |= value == "true",
            "OnlyShowIn" => entry.hidden |= !listed,
            "NotShowIn" => entry.hidden |= listed,
            _ => {}
        }
    }
    let (keywords, plain) = keywords.both();
    entry.plain_name.clone_from(&name.plain);
    entry.keywords = list(&keywords);
    entry.keywords.extend(list(&plain.unwrap_or_default()));
    for (field, words) in [(&mut entry.name, name), (&mut entry.generic, generic)] {
        let (value, plain) = words.both();
        *field = value;
        entry.keywords.extend(plain.filter(|p| !p.is_empty()));
    }
    (found && !entry.name.is_empty()).then_some(entry)
}

/// The escapes of a string value: `\s`, `\n`, `\t`, `\r` and `\\`.
fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('s') => out.push(' '),
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some(other) => out.push(other),
            None => out.push('\\'),
        }
    }
    out
}

fn list(value: &str) -> Vec<String> {
    value
        .split(';')
        .filter(|s| !s.is_empty())
        .map(String::from)
        .collect()
}

/// The command line without the field codes: a menu opens no files.
/// `%%` is a percent sign.
fn strip_field_codes(exec: &str) -> String {
    let mut out = String::with_capacity(exec.len());
    let mut chars = exec.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
        } else if chars.next() == Some('%') {
            out.push('%');
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Entry {
    /// Whether the program of the entry is installed: `TryExec`, when the
    /// file has one, and the program of `Exec`, as [`installed`] finds
    /// them.
    #[must_use]
    pub fn installed(&self, on_path: impl Fn(&str) -> bool) -> bool {
        (self.try_exec.is_empty() || installed(&self.try_exec, &on_path))
            && installed_in(&self.path, &self.exec, &on_path)
    }

    /// The command that starts the program as [`command`] gives it, in the
    /// directory of the entry.
    #[must_use]
    pub fn command(&self, terminal: &str) -> String {
        let command = command(self.exec.clone(), self.terminal, terminal);
        if self.path.is_empty() {
            command
        } else {
            format!("cd {} && {command}", crate::shared::quote(&self.path))
        }
    }
}

/// Whether a program is on `$PATH`.
#[must_use]
pub fn on_path(program: &str) -> bool {
    std::env::var_os("PATH")
        .is_some_and(|path| std::env::split_paths(&path).any(|dir| dir.join(program).is_file()))
}

/// Whether the program of a command line is installed: its first word is
/// a file, when it is a path, or a program that `on_path` knows. A first
/// word in quotes or with an assignment counts as installed, since only
/// the shell can tell.
#[must_use]
pub fn installed(command: &str, on_path: impl Fn(&str) -> bool) -> bool {
    installed_in("", command, on_path)
}

/// As [`installed`], for a command that starts in the directory `dir`.
fn installed_in(dir: &str, command: &str, on_path: impl Fn(&str) -> bool) -> bool {
    let Some(word) = command.split_whitespace().next() else {
        return false;
    };
    if word.contains(['\'', '"', '=', '$']) {
        return true;
    }
    if word.contains('/') {
        return Path::new(dir).join(word).is_file();
    }
    on_path(word)
}

/// A command of [`Entry::command`] without the change into the folder of
/// its entry.
#[must_use]
pub fn without_folder(command: &str) -> &str {
    command
        .strip_prefix("cd '")
        .and_then(|rest| rest.split_once("' && "))
        .map_or(command, |(_, program)| program)
}

/// The command of a program, in the terminal if it needs one. The entry of
/// the terminal itself starts `terminal`, with the letters and the margins
/// that the look gives it, as its key does.
#[must_use]
pub fn command(exec: String, in_terminal: bool, terminal: &str) -> String {
    let alone = exec.split_whitespace().nth(1).is_none();
    if in_terminal {
        crate::terminal::running(terminal, &exec)
    } else if alone && crate::terminal::program(&exec) == crate::terminal::program(terminal) {
        terminal.to_owned()
    } else {
        exec
    }
}

/// A desktop file as a launcher shows it.
#[derive(Debug, PartialEq, Eq)]
pub struct Launcher {
    /// The name.
    pub name: String,
    /// The icon name, or the path of an icon file.
    pub icon: String,
    /// The command line, in the terminal if the program needs one.
    pub command: String,
}

/// The launcher of a desktop file, as on the desktop, if it is an
/// application to show.
#[must_use]
pub fn launcher(path: &Path, terminal: &str) -> Option<Launcher> {
    let desktops = current_desktops();
    let desktops: Vec<&str> = desktops.iter().map(String::as_str).collect();
    let entry = parse(
        &crate::read_text(path, crate::MAX_TEXT).ok()?,
        &desktops,
        &session_locale(),
    )?;
    (!entry.hidden && !entry.exec.is_empty()).then(|| {
        let command = entry.command(terminal);
        Launcher {
            name: entry.name,
            icon: entry.icon,
            command,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FILE: &str = "\
[Desktop Entry]
Type=Application
Name=Text\\sEditor
Name[de]=Texteditor
Exec=gedit --new-window %U
Icon=accessories-text-editor
Categories=GNOME;GTK;Utility;TextEditor;

[Desktop Action new-window]
Name=New Window
Exec=gedit --other
";

    #[test]
    fn a_desktop_file_gives_its_main_group() {
        let entry = parse(FILE, &[], &[]).expect("an entry");
        assert_eq!(entry.name, "Text Editor");
        assert_eq!(entry.exec, "gedit --new-window");
        assert_eq!(entry.icon, "accessories-text-editor");
        assert_eq!(entry.categories, ["GNOME", "GTK", "Utility", "TextEditor"]);
        assert!(!entry.hidden && !entry.terminal);
        assert_eq!(parse("Name=x\n", &[], &[]), None);
    }

    #[test]
    fn a_program_has_the_name_of_its_desktop_file() {
        let dir = crate::testing::TempDir::new("app-name");
        let data = dir.path().join("data");
        std::fs::create_dir_all(data.join("applications")).unwrap();
        let file = FILE.replace("Name[de]", "X-Name");
        std::fs::write(data.join("applications/org.gedit.desktop"), file).unwrap();
        std::fs::write(dir.path().join("outside.desktop"), FILE).unwrap();
        let dirs = [dir.path().join("none"), data];
        let name = app_name(&dirs, "org.gedit");
        assert_eq!(name.as_deref(), Some("Text Editor"));
        assert_eq!(app_name(&dirs, "gedit"), None);
        assert_eq!(app_name(&dirs, "../../outside"), None);
    }

    #[test]
    fn hidden_and_foreign_entries_hide() {
        let hidden = |extra: &str, desktops: &[&str]| {
            parse(
                &format!("[Desktop Entry]\nName=a\n{extra}\n"),
                desktops,
                &[],
            )
            .is_some_and(|e| e.hidden)
        };
        assert!(hidden("NoDisplay=true", &[]));
        assert!(hidden("Hidden=true", &[]));
        assert!(hidden("Type=Link", &[]));
        assert!(hidden("OnlyShowIn=KDE;", &["GNOME"]));
        assert!(!hidden("OnlyShowIn=KDE;", &["KDE"]));
        assert!(hidden("NotShowIn=KDE;", &["KDE"]));
        assert!(!hidden("Terminal=true", &[]));
    }

    #[test]
    fn the_words_of_a_search_and_the_program_to_try_are_read() {
        let text = "[Desktop Entry]\nName=Pad\nExec=pad\nGenericName=Text Editor\n\
                    Keywords=notes;write;\nTryExec=/opt/pad/bin/pad\n";
        let entry = parse(text, &[], &[]).expect("an entry");
        assert_eq!(entry.generic, "Text Editor");
        assert_eq!(entry.keywords, ["notes", "write"]);
        assert_eq!(entry.try_exec, "/opt/pad/bin/pad");
    }

    #[test]
    fn only_a_program_that_is_there_counts_as_installed() {
        let on_path = |word: &str| word == "foot";
        assert!(installed("foot -e htop", on_path));
        assert!(!installed("libreoffice --writer", on_path));
        assert!(!installed("/chora-no-such-dir/app", on_path));
        assert!(installed("/bin/sh -c x", on_path));
        assert!(installed("VAR=1 app", on_path));
        assert!(installed("'my app'", on_path));
        assert!(!installed("", on_path));
    }

    #[test]
    fn an_entry_is_installed_with_its_program_and_the_one_to_try() {
        let on_path = |word: &str| word == "foot";
        let entry = |exec: &str, try_exec: &str| Entry {
            exec: exec.into(),
            try_exec: try_exec.into(),
            ..Entry::default()
        };
        assert!(entry("foot", "").installed(on_path));
        assert!(!entry("foot", "chora-no-such").installed(on_path));
        assert!(!entry("chora-no-such", "foot").installed(on_path));
    }

    #[test]
    fn field_codes_go() {
        assert_eq!(strip_field_codes("app %f %F %u %U %i %c %k"), "app");
        assert_eq!(strip_field_codes("app --x=%u 100%%"), "app --x= 100%");
        assert_eq!(strip_field_codes("sh -c \"a %F\""), "sh -c \"a \"");
    }

    /// Foot from the list of programs has the letters and the margins of
    /// the look, as the one of the terminal key.
    #[test]
    fn the_entry_of_the_terminal_starts_the_one_of_the_look() {
        let look = "foot -o pad=12x12";
        let line = |exec: &str, inside| command(exec.into(), inside, look);
        assert_eq!(line("foot", false), look);
        assert_eq!(line("/usr/bin/foot", false), look);
        assert_eq!(line("foot --server", false), "foot --server");
        assert_eq!(line("kitty", false), "kitty");
        assert_eq!(line("htop", true), "foot -o pad=12x12 -e htop");
    }

    /// A look puts its own Foot in front of the one of the system, whose
    /// file has another name on some systems.
    #[test]
    fn the_entries_keep_the_order_of_their_folders() {
        let dir = chora_scene::testing::TempDir::new("chora-entries");
        let entry = |at: &str, name: &str, exec: &str| {
            let file = dir.join(at);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            let text = format!("[Desktop Entry]\nType=Application\nName={name}\nExec={exec}\n");
            fs::write(file, text).unwrap();
        };
        for id in ["foot", "htop", "zed", "atom"] {
            entry(&format!("look/applications/{id}.desktop"), id, "look");
            entry(
                &format!("system/applications/org.{id}.desktop"),
                id,
                "system",
            );
        }
        entry(
            "system/applications/zed.desktop",
            "hidden by its ID",
            "system",
        );
        let entries = applications_in(&[dir.join("look"), dir.join("system")]);
        let names: Vec<_> = (entries.iter())
            .map(|e| (e.exec.as_str(), e.name.as_str()))
            .collect();
        let of = |exec| ["atom", "foot", "htop", "zed"].map(|name| (exec, name));
        assert_eq!(names, [of("look"), of("system")].concat());
    }
}
