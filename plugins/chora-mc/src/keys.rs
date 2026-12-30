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
fn back(config: &Config) -> Row {
    let binding = (config.common.bindings.iter())
        .find(|(_, action)| **action == Action::Look(Look::Back))
        .map(|(key, _)| key.as_str());
    Row::new("Esc", "Back one step", binding)
}

/// The rows of the bindings of the file, with the words of kit and the
/// words that mc gives to the actions of its own.
fn sheet(config: &Config) -> Vec<keysheet::Row<Look>> {
    let bindings = (config.common.bindings.iter()).map(|(key, action)| (key.clone(), action));
    keysheet::rows(bindings, Language::En, |_, action| {
        let Bound::Look(own) = action else {
            return None;
        };
        Some(match own {
            Look::NextScene => "Next page".to_owned(),
            Look::PreviousScene => "Previous page".to_owned(),
            Look::Back => "Back one step".to_owned(),
            Look::Scene(name) => format!("Show {}", crate::title_of(name).to_lowercase()),
            Look::Toggle(crate::region::Region::Right) => "Hide this column".to_owned(),
            Look::Toggle(region) => format!("Show or hide the {}", region.name()),
            Look::Solo { content, .. } => format!("Show the {content}"),
            Look::Swallow => return None,
        })
    })
}

/// The row of the page keys: the keys of both turns as one.
fn page_row(config: &Config, next: &keysheet::Row<Look>, plain: bool) -> Option<Row> {
    let previous = (config.common.bindings.iter())
        .find(|(_, a)| **a == Action::Look(Look::PreviousScene))
        .map(|(k, _)| k.as_str())?;
    let keys = page_keys(previous, &next.binding, plain);
    Some(Row::new(&keys, "Turn the page", Some(&next.binding)))
}

/// The two volume keys as one row; the Volume door has the pointer.
fn volume_row(config: &Config, louder: &keysheet::Row<Look>) -> Row {
    let softer = Action::System(System::Volume(Change::Down));
    let softer = (config.common.bindings.iter()).find(|(_, a)| **a == softer);
    match softer {
        Some((key, _)) => Row::new(&pair(&louder.binding, key), "Volume up or down", None),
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
fn last(config: &Config, holder: Holder) -> Option<Row> {
    let close = |row: &&keysheet::Row<Look>| row.action == Action::System(System::Close);
    match holder {
        Holder::Page | Holder::PageOfWindow => Some(back(config)),
        Holder::Window => sheet(config).iter().find(close).map(row_of),
        Holder::Other => None,
    }
}

/// Enter gives the window of the page the keyboard.
fn enter(holder: Holder) -> Option<Row> {
    (holder == Holder::PageOfWindow).then(|| Row::new("Enter", "Type in the window", None))
}

/// The rows that always show: on a page the arrows alone turn it.
pub fn short(config: &Config, holder: Holder) -> Vec<Row> {
    let plain = holder.plain();
    let sheet = sheet(config);
    let find = |want: &dyn Fn(&Bound<Look>) -> bool| sheet.iter().find(|row| want(&row.action));
    let mut rows = Vec::new();
    rows.extend(find(&|a| *a == Action::System(System::Keys)).map(row_of));
    rows.extend(
        find(&|a| *a == Action::Look(Look::NextScene)).and_then(|n| page_row(config, n, plain)),
    );
    rows.extend(enter(holder));
    rows.extend(find(&|a| matches!(a, Action::System(System::Run(_)))).map(row_of));
    rows.extend(find(&|a| *a == Action::System(System::Chat)).map(row_of));
    rows.extend(
        find(&|a| *a == Action::Look(Look::Toggle(crate::region::Region::Right))).map(row_of),
    );
    rows.extend(last(config, holder));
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
    let plain = holder.plain();
    let scene_at = |name: &str| config.order.iter().position(|n| n == name);
    let mut found: Vec<(u8, usize, Row)> = Vec::new();
    for (place, row) in sheet(config).into_iter().enumerate() {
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
            Action::Look(Look::NextScene) => page_row(config, &row, plain),
            Action::System(System::Volume(Change::Up)) => Some(volume_row(config, &row)),
            _ => Some(row_of(&row)),
        };
        found.extend(shown.map(|shown| (rank, at, shown)));
        if plain && matches!(row.action, Action::Look(Look::NextScene)) {
            let first = Action::Look(Look::Scene(config.default_scene.clone()));
            let binding = sheet(config).into_iter().find(|r| r.action == first);
            let binding = binding.map(|r| r.binding);
            let home = Row::new("Home", "First page", binding.as_deref());
            found.push((rank, 1, home));
            let scroll = || Row::new("\u{2191}\u{2009}\u{2193}", "Scroll the page", None);
            found.push((rank, 2, enter(holder).unwrap_or_else(scroll)));
        }
    }
    let (give, words) = keysheet::give_row(Language::En);
    found.push((8, usize::MAX - 1, Row::new(&give, &words, None)));
    found.sort_by_key(|(rank, at, _)| (*rank, *at));
    let mut rows: Vec<Row> = found.into_iter().map(|(_, _, row)| row).collect();
    rows.extend(last(config, holder));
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
mod tests {
    use super::*;
    use crate::config::{Config, DEFAULT};

    fn config() -> Config {
        chora_kit::settings::parse(DEFAULT).expect("the default settings parse")
    }

    #[test]
    fn six_rows_name_the_keys_of_the_bindings() {
        let rows = short(&config(), Holder::Page);
        assert_eq!(rows.len(), 6, "{rows:?}");
        assert_eq!(rows[0].key, "Super+F1");
        assert_eq!(rows[0].words, "All keys");
        assert_eq!(rows[1].key, "←\u{2009}→");
        assert_eq!(rows[1].binding.as_deref(), Some("Super+Right"));
        assert_eq!(rows[2].key, "Super+Space");
        assert_eq!(rows[5].key, "Esc");
        assert_eq!(rows[5].binding.as_deref(), Some("XF86Back"));
    }

    #[test]
    fn the_full_list_has_a_row_for_each_task_but_the_keys_the_aliases_and_one_for_the_page_and_the_give_keys()
     {
        let config = config();
        let rows = all(&config, Holder::Window);
        let told = (config.common.bindings.iter())
            .filter(|(binding, action)| !chora_kit::keysheet::is_pictured(binding, action));
        assert_eq!(rows.len(), told.count() - 7, "{rows:?}");
    }

    #[test]
    fn the_full_list_has_no_more_rows_than_the_column_holds_at_720() {
        let rows = all(&config(), Holder::Page);
        assert!(rows.len() <= 21, "{} rows: {rows:?}", rows.len());
    }

    #[test]
    fn the_full_list_names_the_drag_beside_the_give_keys() {
        let rows = all(&config(), Holder::Window);
        let drag = rows.iter().find(|r| r.words == "Drag window");
        assert_eq!(drag.map(|r| r.key.as_str()), Some("Super+drag"), "{rows:?}");
    }

    #[test]
    fn the_full_list_goes_by_task_in_the_words_of_the_short_list() {
        let words: Vec<String> = all(&config(), Holder::Page)
            .into_iter()
            .map(|r| r.words)
            .collect();
        let want = [
            "Turn the page",
            "First page",
            "Scroll the page",
            "Show agenda",
            "Show terminal",
            "Show overview",
            "Start a program or run a command",
            "Chat with a helper",
            "Hide this column",
            "Show or hide the header",
            "Show or hide the footer",
            "Give window to a look",
            "Drag window",
            "Lock the screen",
            "Power menu",
            "Take a screenshot",
            "Settings",
            "Volume up or down",
            "Mute sound",
            "Microphone on or off",
            "Back one step",
        ];
        assert_eq!(words, want);
    }

    /// Round 1 of the simulated users (12-24): no word and no key closed
    /// the window of a page.
    #[test]
    fn a_page_with_a_window_names_the_key_that_closes_it() {
        let close = |holder| {
            let rows = all(&config(), holder).into_iter();
            rows.filter(|r| r.words == "Close window").count()
        };
        assert_eq!([close(Holder::Window), close(Holder::Page)], [1, 0]);
    }

    /// Beside another look that has the keyboard, the page has no window to
    /// close and hears no plain key.
    #[test]
    fn a_page_without_a_window_names_no_key_that_closes_one() {
        for rows in [short, all] {
            let rows = rows(&config(), Holder::of(false, false));
            let has = |key: &str| rows.iter().any(|r| r.key == key);
            assert!(rows.iter().all(|r| r.words != "Close window"), "{rows:?}");
            assert_eq!([has("Enter"), has("Esc"), has("Home")], [false; 3]);
            assert!(has("Super+←\u{2009}→"), "{rows:?}");
        }
    }

    /// Escape goes to the window that has the keyboard, so no row says that
    /// it goes back; and a page that has it over its window names the key
    /// that lets the person type. A simulated user typed into nothing.
    #[test]
    fn the_rows_tell_who_has_the_keyboard() {
        let config = config();
        for rows in [short, all] {
            let has = |holder, key: &str| rows(&config, holder).iter().any(|r| r.key == key);
            let of = |holder| [has(holder, "Enter"), has(holder, "Esc")];
            assert_eq!(of(Holder::Page), [false, true]);
            assert_eq!(of(Holder::PageOfWindow), [true, true]);
            assert_eq!(of(Holder::Window), [false, false]);
            assert!(rows(&config, Holder::PageOfWindow).len() <= 21);
        }
    }

    #[test]
    fn a_page_names_the_plain_arrows_and_keeps_the_binding_of_the_click() {
        let page = |rows: &[Row]| rows.iter().position(|r| r.words == "Turn the page");
        for rows in [short(&config(), Holder::Page), all(&config(), Holder::Page)] {
            let at = page(&rows).unwrap();
            assert_eq!(rows[at].key, "←\u{2009}→", "{rows:?}");
            assert_eq!(rows[at].binding.as_deref(), Some("Super+Right"));
        }
        let rows = all(&config(), Holder::Page);
        let at = page(&rows).unwrap();
        assert_eq!(rows[at + 1].key, "Home");
        assert_eq!(rows[at + 1].words, "First page");
        assert_eq!(rows[at + 1].binding.as_deref(), Some("Super+Home"));
    }

    #[test]
    fn a_page_names_the_scroll_keys_beside_home() {
        let rows = all(&config(), Holder::Page);
        assert_eq!(rows[2].key, "↑\u{2009}↓", "{rows:?}");
        assert_eq!(rows[2].words, "Scroll the page");
        assert_eq!(rows[2].binding, None);
        let rows = all(&config(), Holder::Window);
        assert!(rows.iter().all(|r| r.words != "Scroll the page"));
    }
}
