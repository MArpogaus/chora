//! The names that the construct shows: the label of a pane, the display
//! name of a window manager and the notice of a refused give. The words
//! live here, as those of the start card do in `start.rs`; the word table
//! of the kit has none of them.

use chora_kit::words::Language;

/// The first word of a command line, without its path.
fn program(command: &str) -> &str {
    let first = command.split_whitespace().next().unwrap_or_default();
    first.rsplit('/').next().unwrap_or_default()
}

/// The program of a command line, without its path.
#[must_use]
pub fn program_of(command: &str) -> &str {
    program(command)
}

/// A name with its first letter in capitals.
fn capitalised(name: &str) -> String {
    let mut chars = name.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_uppercase().chain(chars).collect())
}

/// A program as a name: the last part of its app id, with spaces for `-`
/// and `_`, in capitals at the start.
fn app_name(app_id: &str) -> String {
    let last = app_id.rsplit('.').next().unwrap_or(app_id);
    capitalised(&last.replace(['-', '_'], " "))
}

/// The label of the pane of a window: its title, but not while the title
/// says nothing, which is when it is empty or only names the program, as
/// the app id or the first word of its command does. Then the terminal of
/// the settings is `Terminal`, whoever started it, and any other program
/// is its app id as a name, never the id itself.
#[must_use]
pub fn pane_label(
    (title, app_id): (Option<&str>, Option<&str>),
    (command, terminal): (Option<&str>, &str),
    language: Language,
) -> String {
    let title = title.map_or("", str::trim);
    let app = app_id.unwrap_or_default();
    let called = command.map_or("", program);
    let says_nothing = title.is_empty()
        || title.eq_ignore_ascii_case(app)
        || (!called.is_empty() && title.eq_ignore_ascii_case(called));
    if !says_nothing {
        return title.to_owned();
    }
    let runs = if called.is_empty() { app } else { called };
    if !runs.is_empty() && runs == program(terminal) {
        return crate::hints::terminal_word(language).to_owned();
    }
    if app.is_empty() {
        return match language {
            Language::En => "Window",
            Language::De => "Fenster",
        }
        .to_owned();
    }
    app_name(app)
}

/// The label of a window that has no title of its own, with the number of
/// its `name` in the space, as `foot-2`: two terminals are told apart.
#[must_use]
pub fn numbered(label: String, name: &str) -> String {
    let number = (name.rsplit_once('-')).and_then(|(_, n)| n.parse::<u32>().ok());
    match number {
        Some(n) if !label.is_empty() && !label.ends_with(&format!(" {n}")) => {
            format!("{label} {n}")
        }
        _ => label,
    }
}

/// The display name of a window manager.
#[must_use]
pub fn manager_name(manager: &str) -> String {
    match manager {
        "xp" => "XP".to_owned(),
        "mc" => "Media center".to_owned(),
        other => capitalised(other),
    }
}

/// The name on the label of face `face` (counted from 0) of a cube of
/// `faces` faces that all run the manager `manager`: a number after the
/// name tells the faces apart.
#[must_use]
pub fn face_title(manager: &str, face: usize, faces: usize) -> String {
    if faces > 1 {
        format!("{manager} {}", face + 1)
    } else {
        manager.to_owned()
    }
}

/// The client name of the window manager of a program: the program
/// without the prefix `chora-`, as `chora-foo` connects as `foo`.
#[must_use]
pub fn client_of(program: &str) -> &str {
    program.strip_prefix("chora-").unwrap_or(program)
}

/// The display name of the window manager that a command line starts:
/// its program without the path and without the prefix `chora-`.
#[must_use]
pub fn cube_manager_name(command: &str) -> String {
    let program = program(command);
    manager_name(program.strip_prefix("chora-").unwrap_or(program))
}

/// The error of the core without the index of its command before it and
/// the code after it.
fn plain_error(error: &str) -> &str {
    let error = error.trim();
    let error = error.strip_prefix("command ").map_or(error, |rest| {
        let digits = rest.trim_start_matches(|c: char| c.is_ascii_digit());
        digits.strip_prefix(": ").unwrap_or(error)
    });
    let error = error.rsplit_once(" (code ").map_or(error, |(text, _)| text);
    error.trim_end_matches('.')
}

/// What a refused give says as a reason, from the error of the core.
#[must_use]
pub fn reason(error: &str, language: Language) -> String {
    let error = plain_error(error);
    let words = |en: &str, de: &str| match language {
        Language::En => en.to_owned(),
        Language::De => de.to_owned(),
    };
    if error.is_empty() {
        return words("it said no", "es hat abgelehnt");
    }
    if error.contains("has no connection") || error.contains("holds no claim") {
        return words("it is not running", "es läuft nicht");
    }
    let mut chars = error.chars();
    chars
        .next()
        .map_or_else(String::new, |c| c.to_lowercase().chain(chars).collect())
}

/// The notice that a window manager did not take a window, with the
/// reason.
#[must_use]
pub fn refused(language: Language, manager: &str, reason: &str) -> String {
    let name = manager_name(manager);
    let reason = reason.trim_end_matches('.');
    match language {
        Language::En => format!("{name} did not take the window: {reason}."),
        Language::De => format!("{name} hat das Fenster nicht genommen: {reason}."),
    }
}

/// The notice that a window the person gave went to a window manager
/// whose screen is not the one of the construct: it is there, not in
/// front of the person (co-89).
#[must_use]
pub fn went_to(language: Language, manager: &str) -> String {
    let name = manager_name(manager);
    match language {
        Language::En => format!("The window went to {name}, on the other screen."),
        Language::De => format!("Das Fenster ging zu {name}, auf den anderen Bildschirm."),
    }
}

/// The notice that a window manager took a window but could not put it
/// on the face it was meant for, with the reason: it is where that
/// manager put it.
#[must_use]
pub fn not_placed(language: Language, manager: &str, reason: &str) -> String {
    let name = manager_name(manager);
    let reason = reason.trim_end_matches('.');
    match language {
        Language::En => format!("{name} took the window but not onto that face: {reason}."),
        Language::De => {
            format!("{name} hat das Fenster genommen, aber nicht auf diese Seite: {reason}.")
        }
    }
}

/// Why a put of the give key that waits ended without the put, besides
/// the time and a failed face (co-79 r8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unput {
    /// The person stepped into a face.
    SteppedIn,
    /// The person flew into a pane.
    InPane,
    /// Another window is noted at the cube, chosen there.
    OtherWindow,
    /// The window of the pane closed.
    Gone,
    /// The cube closed.
    Closed,
}

impl Unput {
    /// The reason in the words of the session.
    #[must_use]
    pub const fn words(self, language: Language) -> &'static str {
        match (self, language) {
            (Self::SteppedIn, Language::En) => "you stepped into a face",
            (Self::SteppedIn, Language::De) => "du bist in eine Seite gegangen",
            (Self::InPane, Language::En) => "you flew into a pane",
            (Self::InPane, Language::De) => "du bist in ein Fenster geflogen",
            (Self::OtherWindow, Language::En) => "another window has the keyboard",
            (Self::OtherWindow, Language::De) => "ein anderes Fenster hat die Tastatur",
            (Self::Gone, Language::En) => "the window closed",
            (Self::Gone, Language::De) => "das Fenster wurde geschlossen",
            (Self::Closed, Language::En) => "the cube closed",
            (Self::Closed, Language::De) => "der Würfel wurde geschlossen",
        }
    }
}

/// The notice that the window manager of the faces did not place the
/// window of a pane that the give key put into a face (co-79 r8): in
/// time, or for the reason.
#[must_use]
pub fn not_put(language: Language, manager: &str, reason: Option<&str>) -> String {
    let name = manager_name(manager);
    let reason = reason.map(|r| r.trim_end_matches('.'));
    match (language, reason) {
        (Language::En, None) => format!("{name} did not place the window in time."),
        (Language::En, Some(reason)) => format!("{name} did not place the window: {reason}."),
        (Language::De, None) => format!("{name} hat das Fenster nicht rechtzeitig platziert."),
        (Language::De, Some(reason)) => {
            format!("{name} hat das Fenster nicht platziert: {reason}.")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EN: Language = Language::En;

    /// co-89: the notice of a give to another screen names the manager and
    /// the screen, in both languages, and reads as no refusal.
    #[test]
    fn a_give_to_another_screen_says_where_the_window_went() {
        assert_eq!(
            went_to(EN, "xp"),
            "The window went to XP, on the other screen."
        );
        assert_eq!(
            went_to(Language::De, "xp"),
            "Das Fenster ging zu XP, auf den anderen Bildschirm."
        );
        assert!(!went_to(EN, "mc").contains("not"));
    }

    #[test]
    fn the_client_of_a_manager_is_its_program_without_chora() {
        assert_eq!(
            client_of(program_of("/usr/bin/chora-bar --manage-windows")),
            "bar"
        );
        assert_eq!(client_of(program_of("chora-foo")), "foo");
        assert_eq!(client_of("my-wm"), "my-wm");
    }

    #[test]
    fn a_pane_is_labelled_with_its_title() {
        let label = |title| pane_label((Some(title), Some("foot")), (Some("foot"), "foot"), EN);
        assert_eq!(label("root@host: ~"), "root@host: ~");
        assert_eq!(label("  Notes  "), "Notes");
    }

    #[test]
    fn a_title_that_names_the_program_is_no_title() {
        let terminal = |title: &str, app: &str| {
            pane_label((Some(title), Some(app)), (Some("foot"), "foot"), EN)
        };
        assert_eq!(terminal("foot", "foot"), "Terminal");
        assert_eq!(terminal("", "foot"), "Terminal");
        assert_eq!(terminal("Foot", "startcell"), "Terminal");
        let from_xp = pane_label((Some("foot"), Some("foot")), (None, "foot -T x"), EN);
        assert_eq!(from_xp, "Terminal", "started in a face of the cube");
        let german = pane_label((None, Some("foot")), (Some("foot"), "foot"), Language::De);
        assert_eq!(german, "Terminal");
    }

    #[test]
    fn a_program_that_is_no_terminal_is_its_app_id_as_a_name() {
        let label = |title, app| pane_label((title, Some(app)), (None, "foot"), EN);
        assert_eq!(label(None, "firefox"), "Firefox");
        assert_eq!(label(Some("firefox"), "firefox"), "Firefox");
        assert_eq!(label(None, "org.gnome.gedit"), "Gedit");
        assert_eq!(label(None, "my-editor"), "My editor");
        assert_eq!(pane_label((None, None), (None, "foot"), EN), "Window");
        assert_eq!(
            pane_label((None, None), (None, "foot"), Language::De),
            "Fenster"
        );
    }

    #[test]
    fn a_window_manager_has_a_display_name() {
        assert_eq!(manager_name("xp"), "XP");
        assert_eq!(manager_name("tiling"), "Tiling");
        assert_eq!(manager_name("mc"), "Media center");
        assert_eq!(manager_name("construct"), "Construct");
        assert_eq!(manager_name("other"), "Other");
    }

    #[test]
    fn faces_of_one_manager_are_numbered() {
        assert_eq!(face_title("XP", 0, 4), "XP 1");
        assert_eq!(face_title("XP", 3, 4), "XP 4");
        assert_eq!(face_title("Tiling", 1, 4), "Tiling 2");
        assert_eq!(face_title("XP", 0, 1), "XP");
    }

    #[test]
    fn the_manager_of_the_cube_is_named_by_its_program() {
        assert_eq!(cube_manager_name("chora-mc"), "Media center");
        assert_eq!(cube_manager_name("chora-xp --fast"), "XP");
        assert_eq!(cube_manager_name("/usr/bin/chora-tiling"), "Tiling");
        assert_eq!(cube_manager_name("sleep 60"), "Sleep");
        assert_eq!(program_of(" /opt/chora-mc  --x"), "chora-mc");
    }

    #[test]
    fn a_refused_give_names_the_manager_and_the_reason() {
        assert_eq!(
            refused(EN, "tiling", "it is not running"),
            "Tiling did not take the window: it is not running."
        );
        assert_eq!(
            refused(Language::De, "xp", "es läuft nicht"),
            "XP hat das Fenster nicht genommen: es läuft nicht."
        );
        assert_eq!(reason("\"xp\" has no connection", EN), "it is not running");
        assert_eq!(
            reason("\"xp\" has no connection", Language::De),
            "es läuft nicht"
        );
        assert_eq!(
            reason("No window has the focus.", EN),
            "no window has the focus"
        );
        assert_eq!(reason("", EN), "it said no");
        let core = "command 0: \"xp\" holds no claim; only a window manager receives a window";
        assert_eq!(reason(core, EN), "it is not running");
        assert_eq!(reason(core, Language::De), "es läuft nicht");
        assert_eq!(
            reason("command 2: no window has the focus (code 1)", EN),
            "no window has the focus"
        );
    }
}
