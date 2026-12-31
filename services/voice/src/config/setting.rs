//! The question before a change of a setting of the system, in the words
//! of a person: "Shall I switch to dark?".

use super::said;
use serde_json::Value;

/// The default prompt of `set_setting`, and its German: for a setting that
/// has no question of its own.
pub(super) const PROMPT: &str = "Shall I change the setting {key} to {value}?";
pub(super) const GERMAN: &str = "Soll ich die Einstellung {key} auf {value} setzen?";

/// The question for the change `args` of `set_setting`; none for a prompt
/// that the person wrote.
pub(super) fn question(prompt: &str, args: &Value) -> Option<String> {
    let german = match prompt {
        PROMPT => false,
        GERMAN => true,
        _ => return None,
    };
    let (key, value) = (args["key"].as_str()?, args.get("value")?);
    let [en, de] = own(key, value)
        .or_else(|| (key == "display.scales").then(|| scales(value))?)
        .unwrap_or_else(|| general(key, value));
    Some(if german { de } else { en })
}

/// The question of a setting that has words of its own for the value.
fn own(key: &str, value: &Value) -> Option<[String; 2]> {
    let fixed = |en: &str, de: &str| Some([en.to_owned(), de.to_owned()]);
    match (key, value) {
        ("appearance.dark", Value::Bool(true)) => {
            fixed("Shall I switch to dark?", "Soll ich auf dunkel umschalten?")
        }
        ("appearance.dark", Value::Bool(false)) => {
            fixed("Shall I switch to light?", "Soll ich auf hell umschalten?")
        }
        ("effects.motion", Value::Bool(true)) => fixed(
            "Shall I turn the motion of the windows on?",
            "Soll ich die Bewegung der Fenster einschalten?",
        ),
        ("effects.motion", Value::Bool(false)) => fixed(
            "Shall I turn the motion of the windows off?",
            "Soll ich die Bewegung der Fenster ausschalten?",
        ),
        ("appearance.text_size", Value::Number(n)) => Some([
            format!("Shall I set the size of the text to {n} percent?"),
            format!("Soll ich die Größe der Schrift auf {n} Prozent setzen?"),
        ]),
        ("clock.hours", Value::Number(n)) => Some([
            format!("Shall I set the clocks to {n} hours?"),
            format!("Soll ich die Uhren auf {n} Stunden stellen?"),
        ]),
        ("programs.terminal", Value::String(command)) => Some([
            format!("Shall I use {command} as the terminal?"),
            format!("Soll ich das Terminal auf {command} setzen?"),
        ]),
        _ => None,
    }
}

/// The question of the scales of the screens, each by its name; none for
/// another value than a number for each.
fn scales(value: &Value) -> Option<[String; 2]> {
    let screens = value.as_object().filter(|map| !map.is_empty())?;
    let list = |to: &str, percent: &str, and: &str| {
        let each = screens.iter().map(|(name, scale)| {
            let scale = scale.as_f64().map(|_| scale)?;
            Some(format!("{name} {to} {scale} {percent}"))
        });
        Some(each.collect::<Option<Vec<_>>>()?.join(and))
    };
    Some([
        format!(
            "Shall I set the screen {}?",
            list("to", "percent", " and ")?
        ),
        format!(
            "Soll ich den Bildschirm {} setzen?",
            list("auf", "Prozent", " und ")?
        ),
    ])
}

/// The question of any other change; `null` takes a setting back.
fn general(key: &str, value: &Value) -> [String; 2] {
    let [en, de] = if value.is_null() {
        ["its default", "den Standard"].map(str::to_owned)
    } else {
        [said(value), said(value)]
    };
    let fill = |prompt: &str, value: &str| prompt.replace("{key}", key).replace("{value}", value);
    [fill(PROMPT, &en), fill(GERMAN, &de)]
}

#[cfg(test)]
mod tests {
    use super::super::Config;
    use serde_json::{Value, json};

    /// The question that a person hears before a change of a setting.
    fn asks(language: &str, key: &str, value: &Value) -> String {
        let config = Config {
            reply_language: language.into(),
            ..Config::default()
        };
        let config = config.localized();
        let rule = config.confirm.iter().find(|r| r.tool == "set_setting");
        let args = json!({"key": key, "value": value});
        rule.unwrap().question("set_setting", &args)
    }

    /// "Shall I change the setting appearance.dark to true?" is the word of
    /// a builder. A person hears their own; what has none keeps the general
    /// question, and no value stays unsaid.
    #[test]
    fn a_change_of_a_setting_asks_in_the_words_of_a_person() {
        for (key, value, en, de) in [
            (
                "appearance.dark",
                json!(true),
                "Shall I switch to dark?",
                "Soll ich auf dunkel umschalten?",
            ),
            (
                "appearance.dark",
                json!(false),
                "Shall I switch to light?",
                "Soll ich auf hell umschalten?",
            ),
            (
                "clock.hours",
                json!(24),
                "Shall I set the clocks to 24 hours?",
                "Soll ich die Uhren auf 24 Stunden stellen?",
            ),
            (
                "effects.motion",
                json!(false),
                "Shall I turn the motion of the windows off?",
                "Soll ich die Bewegung der Fenster ausschalten?",
            ),
            (
                "appearance.text_size",
                json!(125),
                "Shall I set the size of the text to 125 percent?",
                "Soll ich die Größe der Schrift auf 125 Prozent setzen?",
            ),
            (
                "programs.terminal",
                json!("kitty -1"),
                "Shall I use kitty -1 as the terminal?",
                "Soll ich das Terminal auf kitty -1 setzen?",
            ),
            (
                "display.scales",
                json!({"DP-1": 100, "eDP-1": 150}),
                "Shall I set the screen DP-1 to 100 percent and eDP-1 to 150 percent?",
                "Soll ich den Bildschirm DP-1 auf 100 Prozent und eDP-1 auf 150 Prozent setzen?",
            ),
            (
                "clock.hours",
                json!(null),
                "Shall I change the setting clock.hours to its default?",
                "Soll ich die Einstellung clock.hours auf den Standard setzen?",
            ),
            (
                "new.key",
                json!("x"),
                "Shall I change the setting new.key to x?",
                "Soll ich die Einstellung new.key auf x setzen?",
            ),
        ] {
            assert_eq!(asks("en", key, &value), en);
            assert_eq!(asks("de", key, &value), de);
        }
    }
}
