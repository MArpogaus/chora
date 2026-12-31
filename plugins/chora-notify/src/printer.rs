//! The view that prints the notices itself. chora-notify is the only
//! server; a view such as mc, whose page has a margin column, asks for
//! its notices with `notify.print` and gets them as `notify.changed`. No
//! card shows then. Without the view, or while another look is on the
//! screen, the card shows as in every other view.

use serde_json::{Value, json};

use crate::bus::Note;

/// The method with which a view says whether it prints the notices.
pub const PRINT: &str = "notify.print";
/// The event that lists the notices for the view.
pub const CHANGED: &str = "notify.changed";
/// The most notices of one event, and the most letters of a text in it:
/// an event has at most a few KiB.
const NOTICES: usize = 16;
const LETTERS: usize = 240;

/// Who prints, and what it heard last.
#[derive(Debug, Default)]
pub struct Printer {
    view: Option<String>,
    /// The view folds them into a line that only counts them.
    folded: bool,
    told: Vec<Value>,
}

impl Printer {
    /// The view `view` prints from now on, or leaves it to the card; with
    /// `folded` it shows only that some wait.
    pub fn set(&mut self, view: &str, on: bool, folded: bool) {
        if on {
            self.folded = folded;
            self.told.clear();
            self.view = Some(view.to_owned());
        } else {
            self.gone(view);
        }
    }

    /// A client left: the notices show as cards again if it printed them.
    pub fn gone(&mut self, client: &str) {
        if self.view.as_deref() == Some(client) {
            *self = Self::default();
        }
    }

    /// Whether the view shows no notice, only that some wait.
    pub fn folds(&self) -> bool {
        self.folded
    }

    /// Whether the notices are printed: the look on the screen is the one
    /// of the view, or no HUD host names one. `look` may be the dark
    /// folder of it.
    pub fn prints(&self, look: &str) -> bool {
        let name = look.strip_suffix("-dark").unwrap_or(look);
        self.view
            .as_deref()
            .is_some_and(|view| view == name || name.is_empty())
    }

    /// The data of `notify.changed` when `notes` are not what the view
    /// heard last; none while it prints nothing.
    pub fn news<'a>(&mut self, notes: impl Iterator<Item = &'a Note>) -> Option<Value> {
        let view = self.view.as_ref()?;
        let now: Vec<Value> = notes.take(NOTICES).map(entry).collect();
        if now == self.told {
            return None;
        }
        let data = json!({"view": view, "notices": now});
        self.told = now;
        Some(data)
    }
}

fn entry(note: &Note) -> Value {
    json!({"id": note.id, "summary": short(&note.summary), "body": short(&note.body),
        "urgent": note.urgent})
}

fn short(text: &str) -> String {
    if text.chars().count() <= LETTERS {
        return text.to_owned();
    }
    let cut: String = text.chars().take(LETTERS).collect();
    format!("{}…", cut.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bus::Life;

    fn note(id: u32) -> Note {
        Note {
            id,
            icon: String::new(),
            summary: "Backup".into(),
            body: "x".repeat(1000),
            actions: Vec::new(),
            life: Life::Standard,
            urgent: false,
        }
    }

    #[test]
    fn a_view_prints_only_while_its_look_is_on_the_screen() {
        let mut printer = Printer::default();
        assert!(!printer.prints("mc"));
        printer.set("mc", true, false);
        assert!(printer.prints("mc") && printer.prints("mc-dark"));
        assert!(!printer.prints("xp") && printer.prints(""));
        printer.set("tiling", false, false);
        assert!(printer.prints("mc"), "another view says nothing for it");
        printer.gone("mc");
        assert!(!printer.prints("mc"), "a card shows when the view is gone");
    }

    /// `Starting ...` stays until the window of the program shows, and is
    /// no alarm.
    #[test]
    fn a_notice_that_stays_is_urgent_only_when_it_says_so() {
        let mut printer = Printer::default();
        printer.set("mc", true, false);
        let starting = Note {
            life: Life::UntilClosed,
            ..note(1)
        };
        let alarm = Note {
            urgent: true,
            ..note(2)
        };
        let data = printer.news([&starting, &alarm].into_iter()).unwrap();
        let urgent = |i: usize| data["notices"][i]["urgent"].clone();
        assert_eq!([urgent(0), urgent(1)], [json!(false), json!(true)]);
    }

    #[test]
    fn the_view_hears_each_change_once_and_no_long_text() {
        let mut printer = Printer::default();
        let notes = [note(1)];
        assert_eq!(printer.news(notes.iter()), None, "nobody prints");
        printer.set("mc", true, false);
        let data = printer.news(notes.iter()).expect("a change");
        assert_eq!(data["notices"][0]["id"], 1);
        let body = data["notices"][0]["body"].as_str().unwrap();
        assert_eq!(body.chars().count(), LETTERS + 1);
        assert_eq!(printer.news(notes.iter()), None, "the same again");
        assert_eq!(
            printer.news([].iter()).unwrap()["notices"],
            json!([]),
            "the last one went"
        );
    }
}
