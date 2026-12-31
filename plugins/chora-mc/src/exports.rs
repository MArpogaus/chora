use super::{ExportMethod, json, runtime};

/// The methods; those that start programs or write files are privileged
/// (D62), because a caller with `methods.call` alone must not run commands;
/// so are those that write the words of the agent or a notification.
/// One entry per method.
#[expect(
    clippy::too_many_lines,
    reason = "one schema per exported method; the table stays in one place"
)]
pub(crate) fn exported_methods() -> Vec<ExportMethod> {
    let lines = json!({"type": "array", "items": {"type": "string"}});
    let panels = json!({"type": "array", "items": {"type": "object"}, "description":
        "each with id, cell [column, row, width, height], title and lines"});
    vec![
        runtime::method(
            "scene.show",
            "Shows a scene with a short cross-fade, on the screen `output` or on the one that the \
             person uses; a scene that another screen shows stays there.",
            json!({"name": {"type": "string"}, "output": {"type": "string"}}),
            &["name"],
        ),
        runtime::method(
            "scene.list",
            "Answers the scenes, the one that shows on the screen that the person uses, and the \
             one of each screen by its output.",
            json!({}),
            &[],
        ),
        runtime::privileged(["Shall I save the page {name}? A page can start a program.", "Soll ich die Seite {name} speichern? Eine Seite kann ein Programm starten."], runtime::method(
            "scene.save",
            "Saves a scene in its file and shows the change: a grid of panels, or an app.",
            json!({
                "name": {"type": "string"},
                "grid": {"type": "array", "items": {"type": "integer"}, "description": "columns and rows, by default [4, 3]"},
                "panels": panels,
                "app": {"type": "string", "description": "a shell command whose window fills the text block, or the name of a content of kind app, such as shell"},
            }),
            &["name"],
        )),
        runtime::privileged(["Shall I rename the page {name} to {to}?", "Soll ich die Seite {name} in {to} umbenennen?"], runtime::method(
            "scene.rename",
            "Renames a scene: its file, its entry in the order and the scene.",
            json!({"name": {"type": "string"}, "to": {"type": "string"}}),
            &["name", "to"],
        )),
        runtime::privileged(["Shall I move the page {name} to place {to}?", "Soll ich die Seite {name} an Stelle {to} setzen?"], runtime::method(
            "scene.move",
            "Moves a scene to the number to, from 1, and saves the order; the scenes \
             between move by one.",
            json!({"name": {"type": "string"}, "to": {"type": "integer", "minimum": 1}}),
            &["name", "to"],
        )),
        runtime::method(
            "panel.set",
            "Sets the title and the lines of a panel of a scene, until the next start.",
            json!({
                "scene": {"type": "string"},
                "panel": {"type": "string"},
                "title": {"type": "string"},
                "lines": lines,
            }),
            &["scene", "panel", "lines"],
        ),
        runtime::privileged(["Shall I change the state line?", "Soll ich die Statuszeile ändern?"], runtime::method(
            "hud.set",
            "Sets the HUD line: the state of the agent, such as listening, thinking or \
             working, and a short message; both empty hide it.",
            json!({"state": {"type": "string"}, "text": {"type": "string"}}),
            &[],
        )),
        runtime::privileged(["Shall I show the sentence “{text}”?", "Soll ich den Satz „{text}“ zeigen?"], runtime::method(
            "hud.say",
            "Shows the text in the HUD word by word over duration_ms, the time that the \
             voice takes to speak it; a state as in hud.set shows before it.",
            json!({
                "state": {"type": "string"},
                "text": {"type": "string"},
                "duration_ms": {"type": "number"},
            }),
            &["text", "duration_ms"],
        )),
        runtime::method(
            "pane.focus",
            "Gives the keyboard to the app of the scene NAME, else to its page; a plugin that \
             shows the page as a pane calls it while the user flies into the pane.",
            json!({"name": {"type": "string"}}),
            &["name"],
        ),
        runtime::method(
            chora_kit::launcher::STARTS_HERE,
            "The window that comes with this activation token starts now. The program list \
             calls it before it starts a program.",
            json!({"token": {"type": "string"}}),
            &["token"],
        ),
        runtime::privileged(["Shall I run the command {command}?", "Soll ich den Befehl {command} ausführen?"], runtime::method(
            "app.open",
            "Starts a shell command as an app in a full-screen scene of its own.",
            json!({"command": {"type": "string"}}),
            &["command"],
        )),
        runtime::method(
            "region.list",
            "Answers the regions around the page with what each shows, and the contents.",
            json!({}),
            &[],
        ),
        runtime::privileged(["Shall I show or hide the {region} part of the page?", "Soll ich den Teil {region} der Seite zeigen oder verbergen?"], runtime::method(
            "region.toggle",
            "Shows or hides a region: header, footer, left, right or drawer; without shown \
             it flips. A docked app in it starts and takes the keyboard.",
            json!({"region": {"type": "string"}, "shown": {"type": "boolean"}}),
            &["region"],
        )),
        runtime::privileged(["Shall I put {content} on the page?", "Soll ich {content} auf die Seite setzen?"], runtime::method(
            "region.put",
            "Puts a content into a region and slot over the rules, until the next start; \
             without a region the content follows the rules again.",
            json!({
                "content": {"type": "string"},
                "region": {"type": "string"},
                "slot": {"type": "integer"},
            }),
            &["content"],
        )),
        runtime::method(
            "content.set",
            "Sets the lines and the title of a text content, such as the notes.",
            json!({"content": {"type": "string"}, "title": {"type": "string"}, "lines": lines}),
            &["content", "lines"],
        ),
        runtime::method(
            "content.add",
            "Adds a line to a text content, such as a note; the oldest go after 12 lines.",
            json!({"content": {"type": "string"}, "line": {"type": "string"}}),
            &["content", "line"],
        ),
        runtime::privileged(["Shall I show {content} alone?", "Soll ich {content} allein zeigen?"], runtime::method(
            "region.solo",
            "Shows a content alone in a region over any scene, such as the test overlay in \
             the drawer; without shown it flips. Answers shown.",
            json!({
                "content": {"type": "string"},
                "region": {"type": "string"},
                "shown": {"type": "boolean"},
            }),
            &["content", "region"],
        )),
        runtime::privileged(["Shall I change what the page says about {name}?", "Soll ich ändern, was die Seite über {name} sagt?"], runtime::method(
            "agent.set",
            "Adds or changes an agent: its state (idle, listening, thinking, working, \
             speaking, question, blocked, done or asleep), its task, its last words, its \
             voice, its plan, its open question and the last lines of its transcript; a \
             missing field stays.",
            json!({
                "name": {"type": "string"},
                "state": {"type": "string"},
                "task": {"type": "string"},
                "said": {"type": "string"},
                "voice": {"type": "string"},
                "plan": lines.clone(),
                "question": {"type": "string"},
                "log": lines.clone(),
            }),
            &["name"],
        )),
        runtime::method(
            "agent.focus",
            "Shows the agents scene with one agent alone and its transcript; an empty \
             name shows all agents again.",
            json!({"name": {"type": "string"}}),
            &["name"],
        ),
        runtime::method(
            "agent.remove",
            "Removes an agent.",
            json!({"name": {"type": "string"}}),
            &["name"],
        ),
        runtime::method("agent.list", "Answers the agents.", json!({}), &[]),
        runtime::privileged(["Shall I show the notice “{title}”?", "Soll ich die Mitteilung „{title}“ zeigen?"], runtime::method(
            "notify.push",
            "Shows a notice through the notification server; a critical one stays until the person \
             closes it.",
            json!({
                "title": {"type": "string"},
                "body": {"type": "string"},
                "urgency": {"type": "string", "enum": ["low", "normal", "critical"]},
            }),
            &["title"],
        )),
        runtime::privileged(["Shall I clear the notices?", "Soll ich die Mitteilungen entfernen?"], runtime::method(
            "notify.clear",
            "Closes the notices that mc showed.",
            json!({}),
            &[],
        )),
        chora_kit::give::method(),
    ]
    .into_iter()
    .chain(chora_kit::screencast::methods())
    .chain([runtime::state_method()])
    .collect()
}
