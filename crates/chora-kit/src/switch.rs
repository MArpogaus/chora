//! The switch between the windows of an output, Alt+Tab, for the client
//! that holds the key: over a face of its cube it asks the window manager
//! of the face with the method `switch`, for each press and once at the
//! release of the modifier.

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

#[cfg(test)]
mod tests {
    use super::*;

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
