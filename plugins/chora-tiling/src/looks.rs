//! The Looks door of the bar: `chora-tiling --launch looks` lists the other
//! looks that run as the rows that move the focused window there, in the
//! words of the key list and the Apps rows.

use std::fmt::Write as _;

use chora_kit::{
    give,
    words::{Language, Word},
};

use serde_json::Value;

/// The other looks that a window can go to, by the name of their client.
pub const OTHERS: [&str; 3] = ["xp", "mc", "construct"];

/// The other looks among the clients of `clients.list`, in the order of
/// [`OTHERS`].
pub fn running(clients: &Value) -> Vec<&'static str> {
    let names: Vec<&str> = (clients.as_array().into_iter().flatten())
        .filter_map(|c| c["name"].as_str())
        .collect();
    OTHERS
        .into_iter()
        .filter(|look| names.contains(look))
        .collect()
}

/// The words that say why there is no menu: no other look runs, or no
/// window has the focus (`window` false), where a row that moves one would
/// fail. A menu of one row that does nothing looked like a choice.
pub fn nothing_to_move(
    running: &[&str],
    window: bool,
    language: Language,
) -> Option<(&'static str, &'static str)> {
    let word = match (running.is_empty(), window) {
        (true, _) => Word::NoOtherLook,
        (false, false) => Word::NoWindowToMove,
        (false, true) => return None,
    };
    let help = match language {
        Language::De => {
            "Looks verschiebt ein Fenster zu einem anderen Look, der läuft. \
             Einen anderen Look startet man bei der Anmeldung."
        }
        Language::En => {
            "Looks moves a window to another look that runs. \
             To start another look, log out and choose it at login."
        }
    };
    Some((word.text(language), help))
}

/// The rows of the menu: one that moves the window to each running look.
pub fn rows(running: &[&str], language: Language) -> Vec<String> {
    (running.iter())
        .map(|look| give::move_words(look, language))
        .collect()
}

/// The look that the row `line` moves the window to; none for text that is
/// no row.
pub fn chosen<'a>(running: &[&'a str], language: Language, line: &str) -> Option<&'a str> {
    let line = line.trim();
    (running.iter())
        .copied()
        .find(|look| give::move_words(look, language) == line)
}

/// The word of the bar: "Looks" when no other look runs, else "Looks: " and
/// the names of the running ones, so that the word says where it leads.
pub fn word(running: &[&str]) -> String {
    if running.is_empty() {
        return "Looks".to_owned();
    }
    format!("Looks: {}", running.join(", "))
}

/// What the tags show, as the answer of `get_tags` says it: the numbers of
/// the tags that each output shows, and whether the key list or the
/// settings show. The picker closes when this changes: a switch to another
/// workspace (ti-63), or a sheet that opens under it and takes the
/// keyboard's Escape (ti-72).
pub fn view(tags: &Value) -> String {
    let mut seen = String::new();
    for sheet in ["keys", "settings"] {
        if tags[sheet] == true {
            seen.push_str(sheet);
        }
    }
    for output in tags["outputs"].as_array().into_iter().flatten() {
        seen.push_str(output["name"].as_str().unwrap_or_default());
        for tag in output["tags"].as_array().into_iter().flatten() {
            if tag["shown"] == true {
                let _ = write!(seen, " {}", tag["tag"]);
            }
        }
        seen.push(';');
    }
    seen
}

/// The title and the text of the notice for a click on the Looks door
/// when the list of the running clients cannot be read.
pub fn unreachable_notice(language: Language) -> (&'static str, &'static str) {
    match language {
        Language::De => (
            "Andere Desktops nicht verfügbar",
            "Die Liste der anderen Desktops ließ sich nicht lesen.",
        ),
        Language::En => (
            "Other desktops not available",
            "The list of the other desktops could not be read.",
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_door_that_cannot_list_the_looks_says_so_in_both_languages() {
        let english = unreachable_notice(Language::En);
        let german = unreachable_notice(Language::De);
        assert_eq!(english.0, "Other desktops not available");
        assert_eq!(german.0, "Andere Desktops nicht verfügbar");
        assert!(english.1.contains("could not be read"), "{english:?}");
        assert!(german.1.contains("nicht lesen"), "{german:?}");
    }

    #[test]
    fn the_running_looks_are_the_other_clients_in_a_fixed_order() {
        let clients = json!([{"name": "construct"}, {"name": "tiling"}, {"name": "xp"}]);
        assert_eq!(running(&clients), ["xp", "construct"]);
        assert_eq!(running(&json!([{"name": "tiling"}])), Vec::<&str>::new());
        assert_eq!(running(&Value::Null), Vec::<&str>::new());
    }

    #[test]
    fn the_view_changes_with_the_tag_that_shows_ti_63() {
        let on = |tag: u32| {
            json!({"outputs": [{"name": "A", "focused": true, "tags": [
                {"tag": 1, "shown": tag == 1}, {"tag": 2, "shown": tag == 2}]}]})
        };
        assert_eq!(view(&on(1)), "A 1;");
        assert_ne!(view(&on(1)), view(&on(2)));
        assert_eq!(view(&Value::Null), "");
    }

    #[test]
    fn the_view_changes_when_the_key_list_opens_ti_72() {
        let tags = |keys: bool| json!({"outputs": [], "keys": keys});
        assert_ne!(view(&tags(false)), view(&tags(true)));
        assert_eq!(view(&tags(false)), view(&json!({"outputs": []})));
    }

    #[test]
    fn the_bar_word_names_the_looks_it_leads_to_ti_55() {
        assert_eq!(word(&[]), "Looks");
        assert_eq!(word(&["xp"]), "Looks: xp");
        assert_eq!(word(&["xp", "mc"]), "Looks: xp, mc");
    }

    #[test]
    fn a_row_moves_the_window_in_the_words_of_the_key_list() {
        let rows_en = rows(&["xp", "mc", "construct"], Language::En);
        assert_eq!(
            rows_en,
            [
                "Move window to the xp desktop",
                "Move window to the media center desktop",
                "Move window to the construct desktop"
            ]
        );
        assert_eq!(
            chosen(
                &["xp", "mc"],
                Language::En,
                "Move window to the xp desktop\n"
            ),
            Some("xp")
        );
        assert_eq!(
            chosen(
                &["xp"],
                Language::En,
                "Move window to the media center desktop"
            ),
            None
        );
        assert_eq!(
            rows(&["xp"], Language::De),
            ["Fenster auf den xp-Desktop verschieben"]
        );
    }

    #[test]
    fn without_a_look_or_a_window_the_words_say_so() {
        let says = |running: &[&str], window, language| {
            nothing_to_move(running, window, language).map(|(title, _)| title)
        };
        assert_eq!(
            says(&[], true, Language::En),
            Some("No other look is running")
        );
        let (_, help) = nothing_to_move(&[], true, Language::En).unwrap();
        assert!(help.ends_with("choose it at login."), "{help}");
        assert_eq!(
            says(&[], false, Language::De),
            Some("Kein anderer Look läuft")
        );
        assert_eq!(
            says(&["xp"], false, Language::En),
            Some("No window to move")
        );
        assert_eq!(says(&["xp"], true, Language::En), None);
    }
}
