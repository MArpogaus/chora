//! Tests of the key list.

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

/// Half of the list was English beside the German words of the kit.
#[test]
fn a_german_list_has_no_english_row() {
    for holder in [
        Holder::Page,
        Holder::PageOfWindow,
        Holder::Window,
        Holder::Other,
    ] {
        for list in [all_in, short_in] {
            let words = |language| {
                list(language, &config(), holder)
                    .into_iter()
                    .map(|r| r.words)
            };
            let same: Vec<_> = (words(Language::En).zip(words(Language::De)))
                .filter(|(en, de)| en == de)
                .collect();
            assert_eq!(same, [], "{holder:?}");
        }
    }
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
