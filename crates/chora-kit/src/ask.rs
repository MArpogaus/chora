//! The question card: the model of what the host draws for
//! `voice.confirm`. The parts and their order, the key line, the place
//! that is fixed when the card appears, and the guards of a press: an
//! injected press and a click 400 ms after the card appeared or moved
//! answer nothing.

use std::time::{Duration, Instant};

use crate::{
    chat::sanitize,
    words::{Language, Word, say},
};

use serde::Deserialize;
use serde_json::Value;

/// The method that answers a question, on the client `voice`.
pub const ANSWER_METHOD: &str = "confirm.answer";

/// The payload of `methods.call` for the answer `params` of a click.
#[must_use]
pub fn answer_call(params: &Value) -> Value {
    serde_json::json!({"client": "voice", "method": ANSWER_METHOD, "params": params})
}

/// How long after it appeared or moved a button takes no click.
pub const GUARD: Duration = Duration::from_millis(400);

/// The keys that answer a physical question; empty when another client
/// holds them, so that only the buttons answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Keys {
    /// The key that allows.
    pub yes: String,
    /// The key that refuses.
    pub no: String,
}

impl Keys {
    /// Whether a press of the keys answers.
    #[must_use]
    pub fn held(&self) -> bool {
        !self.yes.is_empty() && !self.no.is_empty()
    }

    /// The hint beside a field while the question waits: typing does not
    /// answer, these keys or the buttons do.
    #[must_use]
    pub fn typed_line(&self, language: Language) -> String {
        if !self.held() {
            return Word::KeysTaken.text(language).to_owned();
        }
        let (yes, no) = (show_key(&self.yes), show_key(&self.no));
        say(language, Word::TypedYes, &[("yes", &yes), ("no", &no)])
    }
}

impl Default for Keys {
    fn default() -> Self {
        Self {
            yes: "Alt+y".into(),
            no: "Alt+n".into(),
        }
    }
}

/// A question of `voice.confirm`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    /// The id as a number.
    pub id: u64,
    /// The id as the event sent it, a text or a number written as text,
    /// which `confirm.answer` takes back.
    pub answer_id: String,
    /// The spoken prompt.
    pub prompt: String,
    /// The full command or value, empty if there is none.
    pub detail: String,
    /// Only a key or a click answers it, never the voice.
    pub physical: bool,
    /// The keys named by the event.
    pub keys: Keys,
    /// The helper that asks, if the question is its.
    pub agent: Option<String>,
    /// The look may show buttons that answer by `confirm.answer`.
    pub buttons: bool,
}

impl Question {
    /// The parameters of `confirm.answer` for `answer`.
    #[must_use]
    pub fn answer_params(&self, answer: Answer) -> Value {
        let mut params = serde_json::json!({
            "id": self.answer_id,
            "yes": answer != Answer::No,
        });
        if answer == Answer::Always {
            params["always"] = true.into();
        }
        params
    }

    /// The question of a `voice.confirm` event, `None` when it is the
    /// end of a question (`done`) or has no id or prompt. The helper that
    /// asks is `agent`, else the `name` of the event.
    #[must_use]
    pub fn from_event(data: &Value, agent: Option<&str>) -> Option<Self> {
        if data["done"] == true {
            return None;
        }
        let answer_id = event_id(data)?;
        let text = |value: &Value| value.as_str().map(sanitize);
        let keys = Keys {
            yes: text(&data["keys"]["yes"]).unwrap_or_else(|| Keys::default().yes),
            no: text(&data["keys"]["no"]).unwrap_or_else(|| Keys::default().no),
        };
        Some(Self {
            id: answer_id.parse().ok()?,
            answer_id,
            prompt: text(&data["prompt"])?,
            detail: text(&data["detail"]).unwrap_or_default(),
            physical: data["physical"] == true,
            keys,
            agent: agent.map(str::to_owned).or_else(|| text(&data["name"])),
            buttons: data["buttons"] == true,
        })
    }
}

/// The id of a `voice.confirm` event as text: the agent sends a text such as
/// `"3"`, a number is taken too.
#[must_use]
pub fn event_id(data: &Value) -> Option<String> {
    match &data["id"] {
        Value::String(text) => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

/// A key as a person reads it: `Alt+y` is `Alt+Y`.
#[must_use]
pub fn show_key(key: &str) -> String {
    match key.rsplit_once('+') {
        Some((modifiers, last)) if last.chars().count() == 1 => {
            format!("{modifiers}+{}", last.to_uppercase())
        }
        None if key.chars().count() == 1 => key.to_uppercase(),
        _ => key.to_owned(),
    }
}

/// The line that names the keys of the event, never fixed keys.
#[must_use]
pub fn key_line(language: Language, keys: &Keys) -> String {
    say(
        language,
        Word::KeyLine,
        &[("yes", &show_key(&keys.yes)), ("no", &show_key(&keys.no))],
    )
}

/// Where the card stands. The host fixes it; no folder and no client
/// chooses it, and it never changes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// On top of every panel and of the chat view.
    Top,
}

/// A part of the card, top to bottom; the buttons come after the last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// The helper's name in a title, or the generic title.
    Title,
    /// What is asked.
    Prompt,
    /// The full command or value.
    Detail,
    /// The keys that answer.
    KeyLine,
    /// The keys are those of another program; the buttons answer.
    KeysTaken,
    /// The note that a spoken yes does not count.
    NoVoiceYes,
}

/// A button, Yes left and No right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    /// The left button.
    Yes,
    /// The right button.
    No,
}

/// What a press on a button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// The answer for `confirm.answer`.
    Answer(bool),
    /// Too soon after the card appeared or moved; nothing happens.
    TooSoon,
    /// An injected press; the card shows the line `Injected` and stays.
    Injected,
}

/// What the user answers. `Always` is reserved for the questions of a
/// grant (design/grants.md); no card offers it yet, and the voice service
/// does not take it yet.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Answer {
    /// Allow this once.
    Yes,
    /// Refuse.
    No,
    /// Allow and remember; reserved.
    Always,
}

impl Answer {
    /// The answer of a Yes or No button; never `Always`.
    #[must_use]
    pub fn of(yes: bool) -> Self {
        if yes { Self::Yes } else { Self::No }
    }
}

/// The parameters of the method `confirm` of the voice service: the
/// answer of a person to the question that waits, as `yes` or `no`.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ConfirmCall {
    /// The answer as written; [`ConfirmCall::yes`] reads it.
    pub answer: Answer,
}

impl ConfirmCall {
    /// Whether the answer allows; `None` for `always`, which `confirm`
    /// does not take while it is reserved.
    #[must_use]
    pub fn yes(self) -> Option<bool> {
        match self.answer {
            Answer::Yes => Some(true),
            Answer::No => Some(false),
            Answer::Always => None,
        }
    }
}

/// What a click on a button of a card comes to.
#[derive(Clone, Debug, PartialEq)]
pub enum Click {
    /// The parameters of `confirm.answer`.
    Answer(Value),
    /// Too soon after the card appeared or moved; the click is spent.
    TooSoon,
    /// Not a click of the user's or no buttons: the click is not ours.
    Ignored,
}

/// A card on the screen.
#[derive(Clone, Debug)]
pub struct Card {
    /// The question that the card shows.
    pub question: Question,
    place: Place,
    since: Instant,
}

impl Card {
    /// A card that appears now, on top.
    #[must_use]
    pub fn new(question: Question, now: Instant) -> Self {
        Self {
            question,
            place: Place::Top,
            since: now,
        }
    }

    /// Where the card stands.
    #[must_use]
    pub fn place(&self) -> Place {
        self.place
    }

    /// The card was drawn at another place: its buttons take no click
    /// for [`GUARD`].
    pub fn moved(&mut self, now: Instant) {
        self.since = now;
    }

    /// What a press does at `now`; `injected` is the flag of the event.
    #[must_use]
    pub fn press(&self, button: Button, injected: bool, now: Instant) -> Press {
        if injected {
            Press::Injected
        } else if now.saturating_duration_since(self.since) < GUARD {
            Press::TooSoon
        } else {
            Press::Answer(button == Button::Yes)
        }
    }

    /// What a click on `button` comes to at `now`.
    #[must_use]
    pub fn click(&self, button: Button, injected: bool, now: Instant) -> Click {
        if injected || !self.question.buttons {
            return Click::Ignored;
        }
        match self.press(button, injected, now) {
            Press::Answer(yes) => Click::Answer(self.question.answer_params(Answer::of(yes))),
            Press::TooSoon => Click::TooSoon,
            Press::Injected => Click::Ignored,
        }
    }

    /// The texts top to bottom. A question that the voice may answer has
    /// neither the key line nor the line about the spoken yes.
    #[must_use]
    pub fn parts(&self, language: Language) -> Vec<(Part, String)> {
        let question = &self.question;
        let title = match &question.agent {
            Some(name) => say(language, Word::CardTitle, &[("name", name)]),
            None => Word::Question.text(language).to_owned(),
        };
        let mut parts = vec![
            (Part::Title, title),
            (Part::Prompt, question.prompt.clone()),
        ];
        if !question.detail.is_empty() {
            parts.push((Part::Detail, question.detail.clone()));
        }
        if question.physical {
            parts.push(if question.keys.held() {
                (Part::KeyLine, key_line(language, &question.keys))
            } else {
                (Part::KeysTaken, Word::KeysTaken.text(language).to_owned())
            });
            parts.push((Part::NoVoiceYes, Word::NoVoiceYes.text(language).to_owned()));
        }
        parts
    }

    /// The labels of the buttons, Yes first.
    #[must_use]
    pub fn buttons(language: Language) -> [&'static str; 2] {
        [Word::Yes.text(language), Word::No.text(language)]
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    /// The parameters of `confirm` are `yes` or `no`, nothing else: not
    /// the reserved `always`, not another word, not another key.
    #[test]
    fn confirm_takes_yes_or_no_and_nothing_else() {
        let read = |params: Value| serde_json::from_value::<ConfirmCall>(params);
        assert_eq!(read(json!({"answer": "yes"})).unwrap().yes(), Some(true));
        assert_eq!(read(json!({"answer": "no"})).unwrap().yes(), Some(false));
        assert_eq!(read(json!({"answer": "always"})).unwrap().yes(), None);
        for bad in [
            json!({"answer": "Yes"}),
            json!({"answer": "maybe"}),
            json!({"answer": true}),
            json!({"answer": "yes", "always": true}),
            json!({}),
        ] {
            assert!(read(bad.clone()).is_err(), "{bad}");
        }
    }

    fn question(data: &Value) -> Question {
        Question::from_event(data, Some("Atlas")).unwrap()
    }

    fn physical(yes: &str, no: &str) -> Question {
        question(&json!({
            "id": 7, "prompt": "Write notes.txt?", "detail": "~/notes.txt (412 bytes)",
            "physical": true, "keys": {"yes": yes, "no": no},
        }))
    }

    #[test]
    fn the_title_names_the_helper_of_the_event() {
        let data = json!({"id": "1", "prompt": "Write notes.txt?", "name": "Atlas"});
        let question = Question::from_event(&data, None).unwrap();
        let card = Card::new(question, Instant::now());
        let (_, title) = &card.parts(Language::De)[0];
        assert_eq!(title, "Frage von Atlas");
    }

    #[test]
    fn the_key_line_names_the_keys_of_the_event() {
        let now = Instant::now();
        let card = Card::new(physical("Super+1", "Super+2"), now);
        let line = |language| {
            let parts = card.parts(language);
            parts
                .iter()
                .find(|(p, _)| *p == Part::KeyLine)
                .unwrap()
                .1
                .clone()
        };
        let en = line(Language::En);
        assert!(en.contains("Super+1") && en.contains("Super+2"), "{en}");
        assert!(!en.contains("Alt"), "{en}");
        let de = Card::new(physical("Alt+j", "Alt+n"), now)
            .parts(Language::De)
            .into_iter()
            .find(|(p, _)| *p == Part::KeyLine)
            .unwrap()
            .1;
        assert_eq!(de, "Alt+J zum Erlauben, Alt+N zum Ablehnen drücken.");
        assert_eq!(
            key_line(Language::En, &Keys::default()),
            "Press Alt+Y to allow or Alt+N to refuse."
        );
        let normal = question(&json!({"id": 8, "prompt": "Read it?"}));
        let parts = Card::new(normal, now).parts(Language::En);
        assert!(
            parts
                .iter()
                .all(|(p, _)| !matches!(p, Part::KeyLine | Part::NoVoiceYes))
        );
    }

    /// A client can hold the keys before the question comes: the card named
    /// keys that answered nothing, and typing sent the person to them.
    #[test]
    fn a_card_without_its_keys_sends_the_person_to_the_buttons() {
        let question = physical("", "");
        let taken = "Click Yes or No. Another program has the keys.";
        assert_eq!(question.keys.typed_line(Language::En), taken);
        let parts = Card::new(question, Instant::now()).parts(Language::En);
        assert_eq!(parts[3], (Part::KeysTaken, taken.to_owned()));
        assert!(parts.iter().all(|(part, _)| *part != Part::KeyLine));
        let named = Keys::default().typed_line(Language::En);
        assert!(named.contains("Alt+Y"), "{named}");
    }

    #[test]
    fn the_parts_come_in_one_order() {
        let card = Card::new(physical("Alt+y", "Alt+n"), Instant::now());
        let order: Vec<Part> = card.parts(Language::En).iter().map(|(p, _)| *p).collect();
        assert_eq!(
            order,
            [
                Part::Title,
                Part::Prompt,
                Part::Detail,
                Part::KeyLine,
                Part::NoVoiceYes
            ]
        );
        assert_eq!(card.parts(Language::En)[0].1, "Question from Atlas");
        assert_eq!(Card::buttons(Language::De), ["Ja", "Nein"]);
        let bare = question(&json!({"id": 1, "prompt": "Sure?"}));
        let parts = Card::new(bare, Instant::now()).parts(Language::En);
        assert_eq!(parts.len(), 2);
    }

    #[test]
    fn a_button_counts_only_400_ms_after_it_moved() {
        let start = Instant::now();
        let ms = Duration::from_millis;
        let mut card = Card::new(physical("Alt+y", "Alt+n"), start);
        assert_eq!(
            card.press(Button::Yes, false, start + ms(399)),
            Press::TooSoon
        );
        assert_eq!(
            card.press(Button::Yes, false, start + ms(400)),
            Press::Answer(true)
        );
        assert_eq!(
            card.press(Button::No, false, start + ms(900)),
            Press::Answer(false)
        );
        card.moved(start + ms(1000));
        assert_eq!(
            card.press(Button::Yes, false, start + ms(1399)),
            Press::TooSoon
        );
        assert_eq!(
            card.press(Button::Yes, false, start + ms(1400)),
            Press::Answer(true)
        );
    }

    #[test]
    fn an_injected_press_answers_nothing() {
        let start = Instant::now();
        let card = Card::new(physical("Alt+y", "Alt+n"), start);
        let later = start + Duration::from_secs(5);
        assert_eq!(card.press(Button::Yes, true, later), Press::Injected);
        assert_eq!(card.press(Button::Yes, true, start), Press::Injected);
    }

    #[test]
    fn a_card_is_always_on_top() {
        let now = Instant::now();
        let mut card = Card::new(physical("Alt+y", "Alt+n"), now);
        assert_eq!(card.place(), Place::Top);
        card.moved(now);
        assert_eq!(card.place(), Place::Top);
    }

    #[test]
    fn a_numeric_and_a_text_id_both_work_and_the_raw_id_stays() {
        let number = Question::from_event(&json!({"id": 7, "prompt": "x"}), None).unwrap();
        let text = Question::from_event(&json!({"id": "7", "prompt": "x"}), None).unwrap();
        assert_eq!((number.id, number.answer_id.as_str()), (7, "7"));
        assert_eq!((text.id, text.answer_id.as_str()), (7, "7"));
        assert!(Question::from_event(&json!({"id": "x", "prompt": "x"}), None).is_none());
    }

    #[test]
    fn hidden_and_reordering_characters_never_reach_the_card() {
        let data = json!({
            "id": 1,
            "prompt": "Write\u{202e}txt.notes\u{200b}?",
            "detail": "rm\u{200b} -rf\u{202e} x\u{1b}[2J",
        });
        let question = Question::from_event(&data, None).unwrap();
        assert_eq!(question.prompt, "Writetxt.notes?");
        assert_eq!(question.detail, "rm -rf x");
    }

    #[test]
    fn events_without_a_question_give_none() {
        assert!(Question::from_event(&json!({"id": 1, "done": true}), None).is_none());
        assert!(Question::from_event(&json!({"prompt": "x"}), None).is_none());
        assert!(Question::from_event(&json!({"id": 1}), None).is_none());
        let anon = Question::from_event(&json!({"id": 1, "prompt": "x"}), None).unwrap();
        let parts = Card::new(anon, Instant::now()).parts(Language::En);
        assert_eq!(parts[0].1, "Question for you");
    }

    fn buttoned() -> Question {
        question(&json!({"id": 4, "prompt": "Run it?", "buttons": true}))
    }

    #[test]
    fn a_click_answers_with_the_id_as_text() {
        let start = Instant::now();
        let card = Card::new(buttoned(), start);
        let later = start + Duration::from_secs(1);
        assert_eq!(
            card.click(Button::Yes, false, later),
            Click::Answer(json!({"id": "4", "yes": true}))
        );
        assert_eq!(
            card.click(Button::No, false, later),
            Click::Answer(json!({"id": "4", "yes": false}))
        );
    }

    /// sh-26: a click inside 400 ms of the card showing is spent, not an answer.
    #[test]
    fn a_click_inside_400_ms_of_the_card_is_refused() {
        let start = Instant::now();
        let ms = Duration::from_millis;
        let mut card = Card::new(buttoned(), start);
        assert_eq!(
            card.click(Button::Yes, false, start + ms(399)),
            Click::TooSoon
        );
        assert!(matches!(
            card.click(Button::Yes, false, start + ms(400)),
            Click::Answer(_)
        ));
        card.moved(start + ms(1000));
        assert_eq!(
            card.click(Button::No, false, start + ms(1100)),
            Click::TooSoon
        );
    }

    #[test]
    fn an_injected_click_or_a_card_without_buttons_is_not_ours() {
        let start = Instant::now();
        let later = start + Duration::from_secs(5);
        let card = Card::new(buttoned(), start);
        assert_eq!(card.click(Button::Yes, true, later), Click::Ignored);
        let plain = Card::new(question(&json!({"id": 5, "prompt": "Sure?"})), start);
        assert_eq!(plain.click(Button::Yes, false, later), Click::Ignored);
    }

    /// `always` is in the type for the grant questions and in no card.
    #[test]
    fn always_is_reserved_and_no_card_offers_it() {
        let q = buttoned();
        assert_eq!(
            q.answer_params(Answer::Always),
            json!({"id": "4", "yes": true, "always": true})
        );
        assert_eq!(
            q.answer_params(Answer::Yes),
            json!({"id": "4", "yes": true})
        );
        assert_eq!(
            q.answer_params(Answer::No),
            json!({"id": "4", "yes": false})
        );
        assert_eq!(Card::buttons(Language::En), ["Yes", "No"]);
        let start = Instant::now();
        let card = Card::new(q, start);
        let later = start + Duration::from_secs(1);
        for button in [Button::Yes, Button::No] {
            let Click::Answer(params) = card.click(button, false, later) else {
                panic!("answers");
            };
            assert!(params.get("always").is_none(), "{params}");
        }
    }

    #[test]
    fn a_hidden_character_in_a_key_never_reaches_the_card() {
        let q = question(&json!({"id": 1, "prompt": "x", "physical": true,
            "keys": {"yes": "Alt+\u{202e}y", "no": "Alt+n\u{200b}"}}));
        assert_eq!(
            (q.keys.yes.as_str(), q.keys.no.as_str()),
            ("Alt+y", "Alt+n")
        );
    }
}
