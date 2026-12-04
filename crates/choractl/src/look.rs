//! The voice tools `switch_look` and `open_desktop`: a look is one of the
//! window managers tiling, xp, mc and construct, and a window goes to
//! another look through the `window.give` of the look that owns it, the
//! same switch as the keys `Super+Alt+1` to `4` and `choractl give`.
//!
//! This module only plans: which windows go where, and why nothing goes.
//! `mcp.rs` queries the scene, calls `window.give` for each move and
//! answers with the words of the plan.

use serde_json::Value;

/// The looks, by the name of their client, in the order of the give keys.
pub const LOOKS: [&str; 4] = ["tiling", "xp", "mc", "construct"];

/// Which windows go to the look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// Every window of another look: the whole desktop changes look.
    All,
    /// The focused window alone opens the desktop of the look.
    Focused,
}

/// One `window.give` to make.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    /// The look that owns the window, so the one to call.
    pub owner: String,
    /// The surface id of the window.
    pub surface: String,
}

/// What a switch does, or why it does nothing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub look: &'static str,
    pub moves: Vec<Move>,
    /// The windows that are with the look already.
    pub kept: usize,
}

/// The words of a phrase that say no look: the verbs of the person and
/// the nouns around the name.
const FILLER: [&str; 17] = [
    "a", "an", "the", "open", "switch", "to", "go", "back", "desktop", "look", "mode", "please",
    "into", "show", "me", "new", "my",
];

/// The look that a name or a spoken phrase means: "tiling", "the tiling
/// desktop", "XP", "mission control", "media center", "construct".
#[must_use]
pub fn parse(text: &str) -> Option<&'static str> {
    let lower = text.to_lowercase();
    let words: Vec<&str> = (lower.split(|c: char| !c.is_alphanumeric()))
        .filter(|w| !w.is_empty() && !FILLER.contains(w))
        .collect();
    match words.as_slice() {
        ["tiling" | "tiled" | "tile"] => Some("tiling"),
        ["xp" | "windows"] | ["windows" | "win", "xp"] => Some("xp"),
        ["mc" | "mediacenter"] | ["mission", "control"] | ["media", "center" | "centre"] => {
            Some("mc")
        }
        ["construct"] => Some("construct"),
        _ => None,
    }
}

/// Whether the node is a window of a look: a surface with an application
/// id or a title, so not a bar, which a look owns too.
fn window_of_a_look(node: &Value) -> bool {
    let owner = node["owner"].as_str().unwrap_or_default();
    let info = &node["surface"];
    LOOKS.contains(&owner) && (info["app_id"].is_string() || info["title"].is_string())
}

/// The look and its windows: what the call will do. `running` is the
/// names of the clients (`clients.list`), `windows` the surface nodes of
/// the scene and `focused` the surface id of the focused window.
///
/// # Errors
///
/// The sentence for the person when nothing can move: the name is no look,
/// the look does not run, or no window is there to go.
pub fn plan(
    look: &str,
    scope: Scope,
    running: &[String],
    windows: &[Value],
    focused: Option<&str>,
) -> Result<Plan, String> {
    let look = parse(look).ok_or_else(|| {
        format!(
            "no look {look:?}; the looks are {}; nothing moved",
            LOOKS.join(", ")
        )
    })?;
    if !running.iter().any(|name| name == look) {
        return Err(format!(
            "{look} does not run, so no window can go there; nothing moved"
        ));
    }
    let mut candidates = windows.iter().filter(|w| window_of_a_look(w)).peekable();
    if candidates.peek().is_none() {
        return Err("no window to move; nothing moved".into());
    }
    let chosen: Vec<&Value> = match scope {
        Scope::All => candidates.collect(),
        Scope::Focused => {
            let id = focused.unwrap_or_default();
            let window = candidates.find(|w| w["id"].as_str() == Some(id));
            vec![window.ok_or("no window has the focus; nothing moved")?]
        }
    };
    let mut plan = Plan {
        look,
        moves: Vec::new(),
        kept: 0,
    };
    for window in chosen {
        let owner = window["owner"].as_str().unwrap_or_default();
        if owner == look {
            plan.kept += 1;
        } else {
            plan.moves.push(Move {
                owner: owner.to_owned(),
                surface: window["id"].as_str().unwrap_or_default().to_owned(),
            });
        }
    }
    Ok(plan)
}

fn windows_of(count: usize) -> String {
    format!("{count} window{}", if count == 1 { "" } else { "s" })
}

/// The sentence that tells what a switch did: the moves of `plan` and the
/// `failed` ones (surface and reason) among them.
#[must_use]
pub fn words(plan: &Plan, failed: &[(String, String)]) -> String {
    let look = plan.look;
    if plan.moves.is_empty() {
        return format!(
            "The {look} desktop has {} already; nothing to move.",
            windows_of(plan.kept)
        );
    }
    let moved = plan.moves.len().saturating_sub(failed.len());
    let mut text = format!("Moved {} to the {look} look", windows_of(moved));
    if plan.kept > 0 {
        text = format!("{text}, {} stayed", windows_of(plan.kept));
    }
    if failed.is_empty() {
        return text + ".";
    }
    let reasons: Vec<String> = (failed.iter())
        .map(|(surface, reason)| format!("{surface}: {reason}"))
        .collect();
    format!(
        "{text}; {} did not move ({})",
        failed.len(),
        reasons.join("; ")
    )
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn window(id: &str, owner: &str) -> Value {
        json!({"id": id, "kind": "surface", "owner": owner,
               "surface": {"app_id": "foot", "title": id}})
    }

    fn bar(id: &str, owner: &str) -> Value {
        json!({"id": id, "kind": "surface", "owner": owner, "surface": {}})
    }

    fn running(names: &[&str]) -> Vec<String> {
        names.iter().map(|n| (*n).to_owned()).collect()
    }

    /// vl-1: the four utterances of the playbook name their look.
    #[test]
    fn the_four_utterances_name_their_look() {
        assert_eq!(parse("open a tiling desktop"), Some("tiling"));
        assert_eq!(parse("switch to xp"), Some("xp"));
        assert_eq!(parse("back to construct"), Some("construct"));
        assert_eq!(parse("go to mission control"), Some("mc"));
    }

    #[test]
    fn a_look_has_its_names_in_any_case() {
        for (text, look) in [
            ("tiling", "tiling"),
            (" Tiling Desktop ", "tiling"),
            ("the XP look", "xp"),
            ("Windows XP", "xp"),
            ("mc", "mc"),
            ("Mission Control", "mc"),
            ("the media center", "mc"),
            ("Construct", "construct"),
        ] {
            assert_eq!(parse(text), Some(look), "{text}");
        }
        for text in ["", "gnome", "desktop", "the look", "tiling xp"] {
            assert_eq!(parse(text), None, "{text:?}");
        }
    }

    /// vl-2: the switch of the whole desktop moves every window of the
    /// other looks, each through its owner, and none is lost: the moves
    /// and the kept windows are all the windows.
    #[test]
    fn a_switch_moves_every_window_of_the_other_looks() {
        let windows = [
            window("w1", "mc"),
            window("w2", "construct"),
            window("w3", "tiling"),
            bar("bar", "tiling"),
        ];
        let plan = plan(
            "tiling",
            Scope::All,
            &running(&["tiling", "mc", "construct", "voice"]),
            &windows,
            Some("w1"),
        )
        .unwrap();
        assert_eq!(plan.look, "tiling");
        assert_eq!(
            plan.moves,
            [
                Move {
                    owner: "mc".into(),
                    surface: "w1".into()
                },
                Move {
                    owner: "construct".into(),
                    surface: "w2".into()
                },
            ]
        );
        assert_eq!(plan.kept, 1, "w3 is there; the bar is no window");
        assert_eq!(plan.moves.len() + plan.kept, 3, "no window lost");
    }

    /// vl-3: the desktop that opens by the focused window moves that
    /// window alone.
    #[test]
    fn an_opened_desktop_takes_the_focused_window_alone() {
        let windows = [window("w1", "mc"), window("w2", "mc")];
        let plan = plan(
            "xp",
            Scope::Focused,
            &running(&["xp", "mc"]),
            &windows,
            Some("w2"),
        )
        .unwrap();
        assert_eq!(
            plan.moves,
            [Move {
                owner: "mc".into(),
                surface: "w2".into()
            }]
        );
    }

    /// vl-4: the look that does not run is said, honestly, and nothing
    /// moves; so is the name that is no look, and the missing window.
    #[test]
    fn nothing_moves_and_the_sentence_says_why() {
        let windows = [window("w1", "mc")];
        let err = plan("xp", Scope::All, &running(&["mc"]), &windows, None).unwrap_err();
        assert!(err.contains("xp does not run"), "{err}");
        assert!(err.contains("nothing moved"), "{err}");
        let err = plan("gnome", Scope::All, &running(&["mc"]), &windows, None).unwrap_err();
        assert!(err.contains("no look") && err.contains("tiling, xp, mc, construct"));
        let err = plan(
            "mc",
            Scope::Focused,
            &running(&["mc", "xp"]),
            &windows,
            None,
        )
        .unwrap_err();
        assert!(err.contains("no window has the focus"), "{err}");
        let err = plan(
            "mc",
            Scope::Focused,
            &running(&["mc", "xp"]),
            &windows,
            Some("gone"),
        )
        .unwrap_err();
        assert!(err.contains("no window has the focus"), "{err}");
        let err = plan("xp", Scope::All, &running(&["mc", "xp"]), &[], None).unwrap_err();
        assert!(err.contains("no window"), "{err}");
    }

    #[test]
    fn a_desktop_that_has_all_windows_already_moves_nothing() {
        let windows = [window("w1", "xp"), window("w2", "xp")];
        let plan = plan(
            "xp",
            Scope::All,
            &running(&["xp", "mc"]),
            &windows,
            Some("w1"),
        )
        .unwrap();
        assert_eq!(plan.moves.len(), 0);
        assert_eq!(plan.kept, 2);
        assert!(words(&plan, &[]).contains("already"));
    }

    #[test]
    fn the_words_tell_the_moves_and_the_failures() {
        let moved = Plan {
            look: "construct",
            moves: vec![
                Move {
                    owner: "mc".into(),
                    surface: "w1".into(),
                },
                Move {
                    owner: "xp".into(),
                    surface: "w2".into(),
                },
            ],
            kept: 1,
        };
        let text = words(&moved, &[]);
        assert!(
            text.contains("construct") && text.contains("2 windows"),
            "{text}"
        );
        let text = words(&moved, &[("w2".into(), "refused".into())]);
        assert!(
            text.contains("1 window") && text.contains("w2: refused"),
            "{text}"
        );
    }
}
