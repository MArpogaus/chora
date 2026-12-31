//! The key list of the margin column: the keys that the bindings hold,
//! with the words for what they do. Six rows show at the foot of the
//! column; the key Super+F1 shows all of them.

use chora_kit::actions::{Action as Bound, System};
use chora_kit::keysheet;
use chora_kit::volume::Change;
use chora_kit::words::Language;

use crate::config::{Action, Config, Look};

/// The words of an empty list of notifications.
pub fn nothing_new(language: chora_kit::words::Language) -> &'static str {
    match language {
        chora_kit::words::Language::En => "Nothing new.",
        chora_kit::words::Language::De => "Nichts Neues.",
    }
}

/// The keys of a page, which has no program.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PageKeys {
    /// The page takes the keyboard: Right and Left alone turn it, Home
    /// goes to the first page, Up and Down scroll it by a line, Page Up
    /// and Page Down by a screen, and Escape goes back.
    Plain,
    /// Only the bindings: beside other window managers (`--output`) the
    /// node with the keyboard would draw their new windows to mc (D55).
    Bound,
}

/// How much of the key list shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum List {
    /// Six rows.
    #[default]
    Six,
    /// Every binding.
    All,
}

impl List {
    /// The other one.
    pub fn flip(self) -> Self {
        match self {
            Self::Six => Self::All,
            Self::All => Self::Six,
        }
    }
}

/// A row of the key list: the key as people read it, its words, and the
/// binding that a click on the row acts like.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub key: String,
    pub words: String,
    pub binding: Option<String>,
}

/// Who has the keyboard on the page that shows: its keys differ.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Holder {
    /// The page, and it has no window.
    Page,
    /// The page of a window, as after a plain turn: Enter gives the window
    /// the keyboard.
    PageOfWindow,
    /// The window: every plain key is its own, Escape too.
    Window,
    /// Nobody on this page, and it has no window, as beside another look
    /// that has the keyboard: only the bindings with Super reach it.
    Other,
}

impl Holder {
    /// Who has the keyboard: `plain` tells that the page hears the plain
    /// keys, `window` that it has a window.
    pub const fn of(plain: bool, window: bool) -> Self {
        match (plain, window) {
            (true, false) => Self::Page,
            (true, true) => Self::PageOfWindow,
            (false, true) => Self::Window,
            (false, false) => Self::Other,
        }
    }

    /// Whether the plain keys turn the page.
    const fn plain(self) -> bool {
        matches!(self, Self::Page | Self::PageOfWindow)
    }
}

impl Row {
    fn new(key: &str, words: &str, binding: Option<&str>) -> Self {
        Self {
            key: key.replace("+\u{2009}", "+"),
            words: words.to_owned(),
            binding: binding.map(str::to_owned),
        }
    }
}

/// The keys of the page row: on a page the plain arrows turn it, so the
/// row names them without their modifier; a program in a scene takes the
/// plain arrows itself, and the row names the whole binding.
fn page_keys(previous: &str, next: &str, plain: bool) -> String {
    let both = pair(previous, next);
    match both.rsplit_once('+') {
        Some((_, arrows)) if plain => arrows.trim_start_matches(THIN).to_owned(),
        _ => both,
    }
}

/// Escape goes back one step; a click on its row acts like the binding
/// that does the same.
fn back(config: &Config, language: Language) -> Row {
    let binding = (config.common.bindings.iter())
        .find(|(_, action)| **action == Action::Look(Look::Back))
        .map(|(key, _)| key.as_str());
    Row::new(
        "Esc",
        say(language, "Back one step", "Einen Schritt zurück"),
        binding,
    )
}

/// The words of a language.
const fn say(language: Language, en: &'static str, de: &'static str) -> &'static str {
    match language {
        Language::En => en,
        Language::De => de,
    }
}

/// The German name of a region.
const fn german(region: crate::region::Region) -> &'static str {
    use crate::region::Region;
    match region {
        Region::Header => "Kopfzeile",
        Region::Footer => "Fußzeile",
        Region::Left => "Linke Spalte",
        Region::Right => "Rechte Spalte",
        Region::Drawer => "Schublade",
    }
}

/// The rows of the bindings of the file, with the words of kit and the
/// words that mc gives to the actions of its own.
fn sheet(config: &Config, language: Language) -> Vec<keysheet::Row<Look>> {
    let bindings = (config.common.bindings.iter()).map(|(key, action)| (key.clone(), action));
    keysheet::rows(bindings, language, |_, action| {
        let Bound::Look(own) = action else {
            return None;
        };
        Some(match own {
            Look::NextScene => say(language, "Next page", "Nächste Seite").to_owned(),
            Look::PreviousScene => say(language, "Previous page", "Vorige Seite").to_owned(),
            Look::Back => say(language, "Back one step", "Einen Schritt zurück").to_owned(),
            Look::Scene(name) => {
                let title = crate::title_of(name);
                match language {
                    Language::En => format!("Show {}", title.to_lowercase()),
                    Language::De => format!("{title} zeigen"),
                }
            }
            Look::Toggle(crate::region::Region::Right) => {
                say(language, "Hide this column", "Diese Spalte ausblenden").to_owned()
            }
            Look::Toggle(region) => match language {
                Language::En => format!("Show or hide the {}", region.name()),
                Language::De => format!("{} ein oder aus", german(*region)),
            },
            Look::Solo { content, .. } => match language {
                Language::En => format!("Show the {content}"),
                Language::De => format!("Nur {content} zeigen"),
            },
            Look::Swallow => return None,
        })
    })
}

/// The row of the page keys: the keys of both turns as one.
fn page_row(
    config: &Config,
    next: &keysheet::Row<Look>,
    plain: bool,
    language: Language,
) -> Option<Row> {
    let previous = (config.common.bindings.iter())
        .find(|(_, a)| **a == Action::Look(Look::PreviousScene))
        .map(|(k, _)| k.as_str())?;
    let keys = page_keys(previous, &next.binding, plain);
    let words = say(language, "Turn the page", "Blättern");
    Some(Row::new(&keys, words, Some(&next.binding)))
}

/// The two volume keys as one row; the Volume door has the pointer.
fn volume_row(config: &Config, louder: &keysheet::Row<Look>, language: Language) -> Row {
    let words = say(language, "Volume up or down", "Lauter oder leiser");
    let softer = Action::System(System::Volume(Change::Down));
    let softer = (config.common.bindings.iter()).find(|(_, a)| **a == softer);
    match softer {
        Some((key, _)) => Row::new(&pair(&louder.binding, key), words, None),
        None => row_of(louder),
    }
}

/// A row of kit as a row of the column: its first key, as a click on the
/// row acts like it.
fn row_of(row: &keysheet::Row<Look>) -> Row {
    let key = row.chords.first().cloned().unwrap_or_default();
    Row::new(&key, &row.words, Some(&row.binding))
}

/// The last row: a page goes back with Escape, which a window takes itself;
/// it has the key that closes it. A page that nobody types in has neither.
fn last(config: &Config, holder: Holder, language: Language) -> Option<Row> {
    let close = |row: &&keysheet::Row<Look>| row.action == Action::System(System::Close);
    match holder {
        Holder::Page | Holder::PageOfWindow => Some(back(config, language)),
        Holder::Window => sheet(config, language).iter().find(close).map(row_of),
        Holder::Other => None,
    }
}

/// Enter gives the window of the page the keyboard.
fn enter(holder: Holder, language: Language) -> Option<Row> {
    let words = say(language, "Type in the window", "Im Fenster schreiben");
    (holder == Holder::PageOfWindow).then(|| Row::new("Enter", words, None))
}

/// The title of the key list, of all keys or of the short one.
pub fn title(full: bool) -> &'static str {
    let language = Language::of_session();
    if full {
        say(language, "All keys", "Alle Tasten")
    } else {
        say(language, "Keys", "Tasten")
    }
}

/// The rows that always show: on a page the arrows alone turn it.
pub fn short(config: &Config, holder: Holder) -> Vec<Row> {
    short_in(Language::of_session(), config, holder)
}

fn short_in(language: Language, config: &Config, holder: Holder) -> Vec<Row> {
    let plain = holder.plain();
    let sheet = sheet(config, language);
    let find = |want: &dyn Fn(&Bound<Look>) -> bool| sheet.iter().find(|row| want(&row.action));
    let mut rows = Vec::new();
    rows.extend(find(&|a| *a == Action::System(System::Keys)).map(row_of));
    rows.extend(
        find(&|a| *a == Action::Look(Look::NextScene))
            .and_then(|n| page_row(config, n, plain, language)),
    );
    rows.extend(enter(holder, language));
    rows.extend(find(&|a| matches!(a, Action::System(System::Run(_)))).map(row_of));
    rows.extend(find(&|a| *a == Action::System(System::Chat)).map(row_of));
    rows.extend(
        find(&|a| *a == Action::Look(Look::Toggle(crate::region::Region::Right))).map(row_of),
    );
    rows.extend(last(config, holder, language));
    rows
}

/// Every binding as key and words, in the order of the tasks: the keys,
/// the page, the scenes, programs, the chat, the column, the header and
/// the footer, the rest, and Esc last. The two keys of the page are one
/// row, as in the short list, and only the first key of a task has a row:
/// the others are aliases. The key list has none, as it shows: the column
/// holds 21 rows at 720 pixels. The give keys, which no file binds, are
/// one row: `Super+Alt+1-4`, and the drag follows it. The key of the
/// screencast has no row, since the list holds 21 rows at 720 pixels: the
/// task card and the notice of the recording name it.
/// The page of a window has nothing to scroll, but a window to type in.
pub fn all(config: &Config, holder: Holder) -> Vec<Row> {
    all_in(Language::of_session(), config, holder)
}

fn all_in(language: Language, config: &Config, holder: Holder) -> Vec<Row> {
    let plain = holder.plain();
    let scene_at = |name: &str| config.order.iter().position(|n| n == name);
    let mut found: Vec<(u8, usize, Row)> = Vec::new();
    for (place, row) in sheet(config, language).into_iter().enumerate() {
        let (rank, at) = match &row.action {
            Action::Look(Look::NextScene) => (1, 0),
            Action::Look(Look::Scene(name)) => (2, scene_at(name).unwrap_or(usize::MAX)),
            Action::System(System::Run(_)) => (3, 0),
            Action::System(System::Chat) => (4, 0),
            Action::Look(Look::Toggle(crate::region::Region::Right)) => (5, 0),
            Action::Look(Look::Toggle(region)) => {
                (6, usize::from(*region != crate::region::Region::Header))
            }
            Action::Look(Look::Solo { .. }) => (7, 0),
            Action::System(System::Give(_)) => (8, 0),
            Action::System(System::Drag) => (8, usize::MAX),
            Action::System(System::Lock) => (9, 0),
            Action::System(System::Power) => (9, 1),
            Action::System(System::Screenshot) => (9, 2),
            Action::System(System::Settings) => (9, 3),
            Action::System(System::Volume(Change::Up | Change::Mute)) => (9, 4 + place),
            Action::System(System::Microphone | System::Brightness(_)) => (9, usize::MAX),
            Action::Look(Look::PreviousScene | Look::Back | Look::Swallow)
            | Action::System(
                System::Keys
                | System::Terminal
                | System::Launcher
                | System::Screencast
                | System::Volume(Change::Down | Change::Set(_))
                | System::Close
                | System::Desk(_)
                | System::Cube(_),
            ) => continue,
        };
        let shown = match &row.action {
            Action::Look(Look::NextScene) => page_row(config, &row, plain, language),
            Action::System(System::Volume(Change::Up)) => Some(volume_row(config, &row, language)),
            _ => Some(row_of(&row)),
        };
        found.extend(shown.map(|shown| (rank, at, shown)));
        if plain && matches!(row.action, Action::Look(Look::NextScene)) {
            let first = Action::Look(Look::Scene(config.default_scene.clone()));
            let binding = sheet(config, language)
                .into_iter()
                .find(|r| r.action == first);
            let binding = binding.map(|r| r.binding);
            let words = say(language, "First page", "Erste Seite");
            let home = Row::new("Home", words, binding.as_deref());
            found.push((rank, 1, home));
            let words = say(language, "Scroll the page", "Seite scrollen");
            let scroll = || Row::new("\u{2191}\u{2009}\u{2193}", words, None);
            found.push((rank, 2, enter(holder, language).unwrap_or_else(scroll)));
        }
    }
    let (give, words) = keysheet::give_row(language);
    found.push((8, usize::MAX - 1, Row::new(&give, &words, None)));
    found.sort_by_key(|(rank, at, _)| (*rank, *at));
    let mut rows: Vec<Row> = found.into_iter().map(|(_, _, row)| row).collect();
    rows.extend(last(config, holder, language));
    rows
}

/// A thin space.
const THIN: char = '\u{2009}';

/// Two keys that differ in their last part, as `Super+←→` with a thin space
/// between the arrows too, so that the pair reads as one key.
fn pair(first: &str, second: &str) -> String {
    let (a, b) = (keysheet::chord(first), keysheet::chord(second));
    match (a.rsplit_once('+'), b.rsplit_once('+')) {
        (Some((head, x)), Some((other, y))) if head == other => {
            let arrows = [x, y].iter().all(|key| key.contains(['←', '→']));
            let gap = if arrows { THIN } else { ' ' };
            format!("{head}+{x}{gap}{}", y.trim_start_matches(THIN))
        }
        _ => format!("{a} {b}"),
    }
}

#[cfg(test)]
mod tests;
