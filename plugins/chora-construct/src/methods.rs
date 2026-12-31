//! The exported `construct.*` methods and their parameters.

use super::{Deserialize, ExportMethod, give, json, runtime};

/// Parameters with a name.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Named {
    pub(crate) name: String,
}

/// Parameters of `starts_here`: the activation token of the program.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct StartsHere {
    pub(crate) token: String,
}

/// Parameters of `pane.fly`: the pane, and the time of the flight in
/// milliseconds, `FLY_MS` when none.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Fly {
    pub(crate) name: String,
    pub(crate) ms: Option<f64>,
}

/// Parameters of `pane.move`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct MovePane {
    pub(crate) name: String,
    #[serde(default)]
    pub(crate) right: f64,
    #[serde(default)]
    pub(crate) ahead: f64,
}

/// Parameters of `pane.manager`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ManagerPane {
    pub(crate) manager: String,
    #[serde(default)]
    pub(crate) size: Option<[f64; 2]>,
}

/// Parameters of `cube.open`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct OpenCube {
    #[serde(default = "four")]
    pub(crate) faces: usize,
    /// Whether it opens standing back, beside the panes.
    #[serde(default)]
    pub(crate) back: bool,
}

fn four() -> usize {
    4
}

/// Parameters of `camera.glide`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct GlideTo {
    pub(crate) x: f64,
    pub(crate) z: f64,
    pub(crate) yaw: f64,
    #[serde(default)]
    pub(crate) pitch: f64,
    #[serde(default)]
    pub(crate) ms: f64,
}

/// Parameters of `pane.resize`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct ResizePane {
    pub(crate) name: String,
    pub(crate) scale: f64,
}

/// The methods; those that start or close programs or write files are
/// privileged (D62).
#[allow(clippy::too_many_lines, reason = "one entry per method")]
pub(crate) fn exported_methods() -> Vec<ExportMethod> {
    let name = || json!({"name": {"type": "string"}});
    let mut methods = vec![
        runtime::privileged(
            [
                "Shall I open the space {name} and start its programs?",
                "Soll ich den Raum {name} öffnen und seine Programme starten?",
            ],
            runtime::method(
                "construct.load",
                "Loads the construct NAME from ~/.config/chora/constructs/NAME.yaml and starts \
             its programs; beside another flavor, the construct takes the output.",
                name(),
                &["name"],
            ),
        ),
        runtime::privileged(
            [
                "Shall I save the space as {name}?",
                "Soll ich den Raum {name} speichern?",
            ],
            runtime::method(
                "construct.save",
                "Saves the space as the construct NAME: the camera, the radius and the panes.",
                name(),
                &["name"],
            ),
        ),
        runtime::privileged(
            ["Shall I open the cube?", "Soll ich den Würfel öffnen?"],
            runtime::method(
                "cube.open",
                "Opens a cube of FACES virtual outputs, 4 by default, with one xp on them: each \
             output shows on a face, whose windows take the pointer. It goes when xp ends \
             or does not connect within 10 s. With BACK it stands beside the panes, as the \
             key of the cube opens it: say it for a cube next to something; without it the \
             front face fills the view.",
                json!({
                    "faces": {"type": "integer", "minimum": 1, "maximum": 4},
                    "back": {"type": "boolean"}
                }),
                &[],
            ),
        ),
        runtime::method(
            "geometry.spawn",
            "Puts a new SHAPE, a cylinder, into the space two steps ahead of the person, beside \
             the cube and the panes (D76): a ring of SLOTS seats, 8 by default. A pane takes a \
             seat with geometry.seat, a fact with pane.note, and a person drops one there. \
             Answers its name.",
            json!({
                "shape": {"type": "string", "enum": ["cylinder"]},
                "slots": {"type": "integer", "minimum": 3, "maximum": 12},
            }),
            &["shape"],
        ),
        runtime::method(
            "geometry.seat",
            "Puts the pane PANE, a window or any other, onto the free seat nearest the front of \
             the cylinder NAME, by default the one that the person looks at, and turns that seat \
             to the person. Answers the cylinder and the seat.",
            json!({"pane": {"type": "string"}, "name": {"type": "string"}}),
            &["pane"],
        ),
        runtime::method(
            "geometry.turn",
            "Turns the cylinder NAME, by default the one that the person looks at, by BY seats, \
             to the right for more than 0.",
            json!({"by": {"type": "integer"}, "name": {"type": "string"}}),
            &["by"],
        ),
        runtime::method(
            "geometry.despawn",
            "Takes the cylinder NAME, by default the one that the person looks at, out of the \
             space; its panes stay where they are.",
            name(),
            &[],
        ),
        runtime::method(
            "pane.note",
            "Adds a pane with a TITLE and a TEXT, such as a fact, to the space; with ONTO, the \
             name of a cylinder, onto its next free seat. Answers the name of the pane.",
            json!({
                "title": {"type": "string"},
                "text": {"type": "string"},
                "onto": {"type": "string"},
            }),
            &["title"],
        ),
        runtime::method(
            "cube.close",
            "Closes the cube: its xp ends, and its outputs and faces go.",
            json!({}),
            &[],
        ),
        runtime::method(
            "view.step_back",
            "Stands back from the front face of the cube, into navigate mode: the cube \
             shows whole, no face takes input, and the construct has the keyboard.",
            json!({}),
            &[],
        ),
        runtime::method(
            "view.step_in",
            "Steps into the front face of the cube, into use mode: the face shows at 1:1 \
             and takes the input.",
            json!({}),
            &[],
        ),
        runtime::method(
            "construct.list",
            "Answers the constructs, the loaded one, and its panes with their names.",
            json!({}),
            &[],
        ),
        runtime::method(
            "construct.leave",
            "Leaves a construct that was loaded beside another flavor: the output and \
             the keyboard go back.",
            json!({}),
            &[],
        ),
        runtime::method(
            "pane.move",
            "Moves the pane NAME by an offset from where it is: right and ahead, in \
             logical pixels, as the camera looks; negative values move it left or \
             nearer. Moves add up: right 1800 and then right -1800 bring it back. \
             The leash radius stops it. Answers its new place.",
            json!({
                "name": {"type": "string"},
                "right": {"type": "number"},
                "ahead": {"type": "number"},
            }),
            &["name"],
        ),
        runtime::method(
            "pane.resize",
            "Resizes a pane by its name: scale 1.25 makes it a quarter larger.",
            json!({"name": {"type": "string"}, "scale": {"type": "number"}}),
            &["name", "scale"],
        ),
        runtime::privileged(
            [
                "Shall I add a pane with the {manager} desktop?",
                "Soll ich eine Tafel mit dem Desktop {manager} hinzufügen?",
            ],
            runtime::method(
                "pane.manager",
                "Adds a pane with a window manager: a virtual output of SIZE, 1024x768 by \
             default, with the MANAGER of the setting managers on it, such as xp or \
             tiling. Its windows take clicks through the pane. One pane per manager.",
                json!({
                    "manager": {"type": "string"},
                    "size": {"type": "array", "items": {"type": "number"},
                        "minItems": 2, "maxItems": 2},
                }),
                &["manager"],
            ),
        ),
        runtime::privileged(
            ["Shall I close {name}?", "Soll ich {name} schließen?"],
            runtime::method(
                "pane.remove",
                "Removes a pane by its name; its window gets a close request.",
                name(),
                &["name"],
            ),
        ),
        runtime::method(
            chora_kit::launcher::STARTS_HERE,
            "Notes when the program with this activation token starts, so that its window \
             takes nobody who went on typing. The program list calls it before it starts one.",
            json!({"token": {"type": "string"}}),
            &["token"],
        ),
        runtime::method(
            "window.list",
            "Answers all windows: the label, the surface, the owner and the pane, which \
             is shown, behind, far, aside or none. Panes that do not show and windows \
             without a pane are the window list of the key Tab.",
            json!({}),
            &[],
        ),
        runtime::method(
            "window.show",
            "Flies to the window NAME (a label or a surface of window.list); a window of \
             another client becomes a pane first, and goes back to it when the pane or \
             the construct goes.",
            name(),
            &["name"],
        ),
        give::method(),
        runtime::state_method(),
        chora_kit::clock::method(),
        runtime::method(
            "camera.glide",
            "Flies the camera to a pose in MS milliseconds, slow at its start and at \
             its end: x and z on the ground inside the leash, the yaw (0 looks along \
             +z) and the pitch in radians.",
            json!({
                "x": {"type": "number"},
                "z": {"type": "number"},
                "yaw": {"type": "number"},
                "pitch": {"type": "number"},
                "ms": {"type": "number"},
            }),
            &["x", "z", "yaw"],
        ),
        runtime::method(
            "help.toggle",
            "Shows or hides the help panel with the key bindings of the construct; \
             answers whether it shows.",
            json!({}),
            &[],
        ),
        runtime::method(
            "settings.toggle",
            "Shows or hides the settings of every look (light or dark, sound, clock, \
             motion); answers whether they show.",
            json!({}),
            &[],
        ),
        runtime::method(
            "labels.toggle",
            "Hides the names under the panes, or shows them again, and saves the \
             choice; answers whether they show.",
            json!({}),
            &[],
        ),
        runtime::method(
            "pane.fly",
            "Flies into a pane by its name, until it covers the output at 1:1, \
             in `ms` milliseconds (the time of every fly-in when none).",
            json!({"name": {"type": "string"}, "ms": {"type": "number"}}),
            &["name"],
        ),
    ];
    methods.extend(chora_kit::cube::methods());
    methods.extend(chora_kit::screencast::methods());
    methods
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The end of a pane ends its program: a terminal goes at once, with
    /// its shell and what runs in it. The helper puts a question to the
    /// person before a privileged method.
    #[test]
    fn a_helper_asks_before_it_closes_a_pane() {
        let methods = exported_methods();
        let pane = (methods.iter()).find_map(|method| match method {
            ExportMethod::Described(m) if m.name == "pane.remove" => Some(m),
            _ => None,
        });
        let pane = pane.expect("the method");
        assert!(pane.privileged, "it closes a program without a question");
        assert!(pane.ask.as_ref().is_some_and(|ask| ask.contains("{name}")));
    }
}
