//! The XDG data directories, for icons, fonts and wallpapers; the homes
//! are in `chora_scene::paths`.

use std::{ffi::OsString, path::PathBuf};

/// The folder of imported XP assets, laid out like a data directory
/// (`icons/WindowsXP`, `fonts/WindowsXP`, `wallpapers/WindowsXP`, and
/// `start-mark.png`): `$CHORA_XP_ASSETS`, when it is an absolute path.
#[must_use]
pub fn xp_assets() -> Option<PathBuf> {
    assets_of(std::env::var_os("CHORA_XP_ASSETS"))
}

/// The XDG data directories: the XP assets folder first, when set, then
/// the data home, then `$XDG_DATA_DIRS`.
#[must_use]
pub fn data_dirs() -> Vec<PathBuf> {
    xp_assets()
        .into_iter()
        .chain(chora_scene::paths::data_home())
        .chain(dirs_of(std::env::var_os("XDG_DATA_DIRS")))
        .collect()
}

fn assets_of(value: Option<OsString>) -> Option<PathBuf> {
    value.map(PathBuf::from).filter(|p| p.is_absolute())
}

/// The first of the XDG data directories that has a file, for example
/// `icons/hicolor/index.theme`.
#[must_use]
pub fn data_file(file: &str) -> Option<PathBuf> {
    data_dirs()
        .into_iter()
        .map(|d| d.join(file))
        .find(|p| p.is_file())
}

/// A user directory of `user-dirs.dirs`, such as `DESKTOP`: from the
/// environment variable `XDG_DESKTOP_DIR` first, then from the file.
#[must_use]
pub fn user_dir(name: &str) -> Option<PathBuf> {
    let var = format!("XDG_{name}_DIR");
    if let Some(dir) = std::env::var_os(&var) {
        return Some(dir.into());
    }
    let home = chora_scene::paths::home()?;
    let file = chora_scene::paths::config_home()?.join("user-dirs.dirs");
    let text = crate::read_text(&file, crate::MAX_TEXT).ok()?;
    parse_user_dir(&text, &var, &home.to_string_lossy())
}

/// The value of a line `XDG_DESKTOP_DIR="$HOME/Desktop"`.
fn parse_user_dir(text: &str, var: &str, home: &str) -> Option<PathBuf> {
    text.lines()
        .filter_map(|l| l.trim().strip_prefix(var)?.strip_prefix('='))
        .map(|v| v.trim().trim_matches('"').replace("$HOME", home))
        .next_back()
        .map(PathBuf::from)
}

fn dirs_of(value: Option<OsString>) -> Vec<PathBuf> {
    let dirs: Vec<PathBuf> = value
        .map(|v| {
            std::env::split_paths(&v)
                .filter(|p| p.is_absolute())
                .collect()
        })
        .unwrap_or_default();
    if dirs.is_empty() {
        return vec!["/usr/local/share".into(), "/usr/share".into()];
    }
    dirs
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_and_relative_directories_do_not_count() {
        let some = |s: &str| Some(OsString::from(s));
        assert_eq!(
            dirs_of(some("/a::b:/c")),
            [PathBuf::from("/a"), "/c".into()]
        );
        assert_eq!(dirs_of(some("")), dirs_of(None));
        assert_eq!(dirs_of(None)[1], PathBuf::from("/usr/share"));
    }

    #[test]
    fn the_assets_folder_is_absolute_or_ignored() {
        let some = |s: &str| Some(OsString::from(s));
        assert_eq!(assets_of(some("/a")), Some("/a".into()));
        assert_eq!(assets_of(some("a")), None);
        assert_eq!(assets_of(some("")), None);
        assert_eq!(assets_of(None), None);
    }

    #[test]
    fn user_dirs_come_from_their_file() {
        let text =
            "# comment\nXDG_DESKTOP_DIR=\"$HOME/Schreibtisch\"\nXDG_DOCUMENTS_DIR=\"/data/docs\"\n";
        let dir = |var| parse_user_dir(text, var, "/home/u");
        assert_eq!(dir("XDG_DESKTOP_DIR"), Some("/home/u/Schreibtisch".into()));
        assert_eq!(dir("XDG_DOCUMENTS_DIR"), Some("/data/docs".into()));
        assert_eq!(dir("XDG_MUSIC_DIR"), None);
    }
}
