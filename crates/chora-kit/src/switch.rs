//! Alt+Tab: the walk through the windows in the order of their last use
//! ([`Walk`]), and the method `switch`, with which the client that holds
//! the key asks the window manager of a face of its cube, for each press
//! and once at the release of the modifier.

use crate::runtime;
use chora_scene::ipc::ExportMethod;

use serde::{Deserialize, Serialize};
use serde_json::json;

/// The name of the method.
pub const METHOD: &str = "switch";

/// The parameters of `switch`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Switch {
    /// What the person did.
    pub step: Step,
}

/// A press of the key, or its end.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    /// Tab: the next window.
    Next,
    /// Shift+Tab: the one before.
    Previous,
    /// The modifier went up: the choice holds.
    Choose,
}

/// The export of `switch`, with its description and schema.
#[must_use]
pub fn method() -> ExportMethod {
    runtime::method(
        METHOD,
        "Switches between the windows as Alt+Tab does: NEXT and PREVIOUS for a press, CHOOSE \
         for the release of Alt.",
        json!({"step": {"type": "string", "enum": ["next", "previous", "choose"]}}),
        &["step"],
    )
}

/// The walk of Alt+Tab. With the modifier held each press goes one window
/// further in the order of the first press, whatever gets the keyboard on
/// the way; the release makes the chosen window the latest.
#[derive(Clone, Debug, Default)]
pub struct Walk {
    /// The windows, the latest first; empty while nobody walks.
    order: Vec<String>,
    at: usize,
}

impl Walk {
    /// A press: the window that it goes to. `latest` gives the windows of
    /// the first press, the latest first. A person `inside` the latest one
    /// goes to the next; from outside of every window the first press goes
    /// to the latest.
    pub fn step(
        &mut self,
        latest: impl FnOnce() -> Vec<String>,
        inside: bool,
        by: isize,
    ) -> Option<&str> {
        let count = if self.order.is_empty() {
            self.order = latest();
            let count = self.order.len();
            self.at = if inside || by < 0 {
                0
            } else {
                count.checked_sub(1)?
            };
            count
        } else {
            self.order.len()
        };
        self.at = self
            .at
            .checked_add_signed(by)
            .unwrap_or(count.checked_sub(1)?)
            % count;
        self.chosen()
    }

    /// The window that the walk is at.
    #[must_use]
    pub fn chosen(&self) -> Option<&str> {
        self.order.get(self.at).map(String::as_str)
    }

    /// A window closed.
    pub fn gone(&mut self, window: &str) {
        if let Some(place) = self.order.iter().position(|w| w == window) {
            self.order.remove(place);
            if place < self.at || self.at == self.order.len() {
                self.at = self.at.saturating_sub(1);
            }
        }
    }

    /// The modifier went up: the windows of the walk, the chosen one first.
    pub fn settle(&mut self) -> Vec<String> {
        let mut order = std::mem::take(&mut self.order);
        if self.at < order.len() {
            order[..=self.at].rotate_right(1);
        }
        order
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn latest() -> Vec<String> {
        ["three", "two", "one"].map(String::from).to_vec()
    }

    /// With the modifier held each press goes one window further, round at
    /// the end, and back; the release puts the chosen one first.
    #[test]
    fn each_press_goes_one_window_further() {
        let mut walk = Walk::default();
        for wanted in ["two", "one", "three", "two", "one"] {
            assert_eq!(walk.step(latest, true, 1), Some(wanted));
        }
        assert_eq!(walk.step(latest, true, -1), Some("two"));
        assert_eq!(walk.settle(), ["two", "three", "one"]);
        assert_eq!(walk.chosen(), None);
        assert_eq!(walk.settle(), Vec::<String>::new());
    }

    /// From outside of every window the first press goes to the latest, or
    /// backwards to the oldest.
    #[test]
    fn from_outside_the_first_press_goes_to_the_latest() {
        for (by, wanted) in [(1, "three"), (-1, "one")] {
            assert_eq!(Walk::default().step(latest, false, by), Some(wanted));
        }
        assert_eq!(Walk::default().step(Vec::new, false, 1), None);
        assert_eq!(Walk::default().step(Vec::new, true, -1), None);
    }

    /// A window that closes during the walk is no choice any more.
    #[test]
    fn a_window_that_closes_leaves_the_walk() {
        let mut walk = Walk::default();
        walk.step(latest, true, 1);
        walk.gone("three");
        assert_eq!(walk.chosen(), Some("two"));
        assert_eq!(walk.step(latest, true, 1), Some("one"));
        walk.gone("one");
        assert_eq!(walk.chosen(), Some("two"));
        walk.gone("two");
        assert_eq!(walk.chosen(), None);
    }

    /// The words of the enum are those of the schema.
    #[test]
    fn a_step_goes_over_the_wire_as_its_word() {
        for (step, word) in [
            (Step::Next, "next"),
            (Step::Previous, "previous"),
            (Step::Choose, "choose"),
        ] {
            let wire = serde_json::to_value(Switch { step }).unwrap();
            assert_eq!(wire, json!({"step": word}));
            let schema = serde_json::to_string(&method()).unwrap();
            assert!(schema.contains(&format!("\"{word}\"")), "{schema}");
        }
    }
}
