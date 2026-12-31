use super::*;
use crate::settings::Store;

use chora_scene::ipc::RpcError;

const NOW: Now = Now {
    dark: false,
    text: 100,
    twelve: false,
    motion: true,
    sound: None,
    terminal: Terminals {
        installed: Vec::new(),
        program: String::new(),
    },
    microphone: Microphone::On,
};

/// What holds with three terminals installed, where `program` starts.
fn with_terminals(program: &str) -> Now {
    let on_path = |p: &str| ["foot", "kitty", "xterm"].contains(&p);
    let terminal = Terminals {
        installed: terminal::installed(on_path),
        program: program.to_owned(),
    };
    Now { terminal, ..NOW }
}

#[test]
fn the_terminal_row_steps_through_the_installed_programs() {
    let act = |key, program| {
        let mut list = List::default();
        list.point(Row::Terminal);
        list.key(key, &with_terminals(program))
    };
    let to = |program: &str| {
        let change = Change::Setting("programs.terminal", json!(program));
        Some(Act::Change(change))
    };
    assert_eq!(act("Right", "foot"), to("kitty"));
    assert_eq!(act("Left", "foot"), None, "the first");
    assert_eq!(act("Right", "xterm"), None, "the last");
    assert_eq!(act("Return", "xterm"), to("foot"), "round to the first");
    assert_eq!(
        act("Right", "st"),
        to("foot"),
        "from a program of one's own"
    );
    let mut list = List::default();
    let press = list.press(Row::Terminal, 0.9, &with_terminals("kitty"));
    assert_eq!(press, to("xterm"));
}

#[test]
fn a_lone_terminal_has_no_step() {
    let mut now = with_terminals("foot");
    now.terminal.installed.truncate(1);
    let mut list = List::default();
    list.point(Row::Terminal);
    for key in ["Left", "Right", "Return"] {
        assert_eq!(list.key(key, &now), None, "{key}");
    }
}

#[test]
fn the_terminal_row_names_the_program_that_starts() {
    for (program, name) in [("kitty", "Kitty"), ("st", "st")] {
        assert_eq!(with_terminals(program).terminal.name(), name);
    }
}

#[test]
fn the_text_row_steps_through_three_sizes() {
    let act = |key, text| {
        let mut list = List::default();
        list.point(Row::Text);
        list.key(key, &Now { text, ..NOW })
    };
    let to = |size: u16| {
        let change = Change::Setting("appearance.text_size", json!(size));
        Some(Act::Change(change))
    };
    assert_eq!(act("Right", 100), to(125));
    assert_eq!(act("Left", 100), None, "the first");
    assert_eq!(act("Left", 150), to(125));
    assert_eq!(act("Right", 150), None, "the last");
    assert_eq!(act("space", 125), to(150));
    assert_eq!(act("Return", 150), to(100), "round to the first");
    let mut list = List::default();
    let press = |list: &mut List, share| list.press(Row::Text, share, &Now { text: 125, ..NOW });
    assert_eq!(press(&mut list, 0.9), to(150));
    assert_eq!(press(&mut list, 0.1), to(100));
}

#[test]
fn a_row_with_steps_names_what_holds_and_the_steps_there_are() {
    let now = |text| Now {
        text,
        ..with_terminals("kitty")
    };
    let names = |language| system::TEXT_SIZES.map(|s| now(s).name(Row::Text, language).to_owned());
    assert_eq!(names(Language::En), ["Normal", "Large", "Extra large"]);
    assert_eq!(names(Language::De), ["Normal", "Groß", "Sehr groß"]);
    let steps = |text| [false, true].map(|right| now(text).steps(Row::Text, right));
    assert_eq!([steps(100), steps(150)], [[false, true], [true, false]]);
    assert_eq!(now(125).place(Row::Text), (Some(1), 3));
    assert_eq!(now(125).place(Row::Terminal), (Some(1), 3));
    assert_eq!(now(100).name(Row::Terminal, Language::En), "Kitty");
    assert!(now(100).steps(Row::Terminal, true));
}

#[test]
fn a_row_changes_by_two_words_a_level_or_steps() {
    for (row, control) in [
        (Row::Look, Control::Choice(["Light", "Dark"])),
        (Row::Sound, Control::Level),
        (Row::Text, Control::Steps),
        (Row::Terminal, Control::Steps),
    ] {
        assert_eq!(row.control(Language::En), control);
    }
    assert_eq!(Row::Sound.choose(0), None);
}

#[test]
fn every_choice_changes_a_setting_that_the_system_has() {
    for row in [Row::Look, Row::Clock, Row::Motion] {
        let Some(Change::Setting(key, _)) = row.choose(1) else {
            panic!("{row:?} changes no setting");
        };
        assert!(system::KEYS.iter().any(|(known, _)| *known == key), "{key}");
    }
}

/// What the keys do to the list, one after the other.
fn acts(list: &mut List, keys: &[&str]) -> Vec<Option<Act>> {
    keys.iter().map(|key| list.key(key, &NOW)).collect()
}

#[test]
fn the_arrows_mark_a_row_and_stop_at_the_ends() {
    let mut list = List::default();
    assert_eq!(acts(&mut list, &["Up", "x"]), [None, None]);
    for row in &Row::ALL[1..] {
        assert_eq!(acts(&mut list, &["Down"]), [Some(Act::Moved)]);
        assert_eq!(list.marked(), *row);
    }
    assert_eq!(acts(&mut list, &["Down"]), [None]);
    assert_eq!(acts(&mut list, &["Escape"]), [Some(Act::Close)]);
}

#[test]
fn the_keys_change_the_marked_row() {
    let mut list = List::default();
    let dark = || Some(Act::Change(Change::Setting("appearance.dark", json!(true))));
    let seen = acts(&mut list, &["Left", "Right", "Return"]);
    assert_eq!(seen, [None, dark(), dark()], "light is on already");
    let sound = |change| Some(Act::Change(Change::Sound(change)));
    let seen = acts(&mut list, &["Down", "Down", "Right", "Left", "space"]);
    let changes = [
        volume::Change::Up,
        volume::Change::Down,
        volume::Change::Mute,
    ];
    assert_eq!(seen[2..], changes.map(sound));
}

#[test]
fn a_press_marks_its_row_and_takes_the_word_or_the_level() {
    let mut list = List::default();
    let act = list.press(Row::Clock, 0.7, &NOW);
    let twelve = Change::Setting("clock.hours", json!(12));
    assert_eq!(act, Some(Act::Change(twelve)));
    assert_eq!(list.marked(), Row::Clock);
    assert_eq!(list.press(Row::Clock, 0.2, &NOW), None, "24 is on");
    let act = list.press(Row::Sound, 1.4, &NOW);
    let full = Change::Sound(volume::Change::Set(100));
    assert_eq!(act, Some(Act::Change(full)));
    let now = Now {
        sound: Some(Reading::Level(volume::Volume {
            percent: 40,
            muted: false,
        })),
        ..NOW
    };
    assert_eq!(list.press(Row::Sound, 0.41, &now), None, "40 it is");
}

/// The microphone is the matter of the voice agent alone: no setting
/// of the system, which a helper could change.
#[test]
fn the_person_switches_the_microphone_at_the_voice_agent() {
    let mut list = List::default();
    let act = list.press(Row::Hears, 0.7, &NOW);
    assert_eq!(act, Some(Act::Change(Change::Hears(false))));
    assert_eq!(list.press(Row::Hears, 0.2, &NOW), None, "it hears");
    let deaf = Now {
        microphone: Microphone::Off,
        ..NOW
    };
    let act = list.key("space", &deaf);
    assert_eq!(act, Some(Act::Change(Change::Hears(true))));

    let core = crate::testing::FakeCore::start();
    let mut conn = core.connect("rows");
    assert_eq!(
        List::open(&mut conn).microphone,
        Microphone::Off,
        "without an agent"
    );
    let says = |mic: bool| {
        let state = json!({"state": "listening", "muted": {"mic": mic, "speaker": false}});
        let model = core.model();
        let mut model = model.lock().unwrap();
        model.answers.insert("state".into(), state);
    };
    says(false);
    let list = List::open(&mut conn);
    assert_eq!(list.microphone, Microphone::On);
    hear(&mut conn, false).unwrap();
    let called = core.model().lock().unwrap().called.last().cloned();
    let mute = json!({"client": "voice", "method": "mute", "params": {"mic": true}});
    assert_eq!(called, Some(mute));
    says(true);
    let after = list.listen(&mut conn).microphone;
    assert_eq!(after, Microphone::Off, "as the agent says");
}

#[test]
fn a_place_on_the_track_is_a_step_of_the_volume_keys() {
    for (share, percent) in [(-1.0, 0), (0.0, 0), (0.02, 0), (0.41, 40), (0.99, 100)] {
        assert_eq!(level(share), percent, "{share}");
    }
}

/// A look whose settings file cannot be written, for the reason `fails`.
struct Look {
    rt: crate::runtime::Runtime<()>,
    fails: Option<i32>,
}

impl Plugin for Look {
    type Action = ();

    fn runtime(&mut self) -> &mut crate::runtime::Runtime<()> {
        &mut self.rt
    }

    fn event(&mut self, _: chora_scene::Event) -> Result<(), chora_scene::ipc::ClientError> {
        Ok(())
    }

    fn method(&mut self, method: &str, _: Value) -> Result<Value, RpcError> {
        Err(RpcError::method_not_found(method))
    }

    fn settings(&mut self) -> Option<&mut dyn Store> {
        Some(self)
    }
}

impl Store for Look {
    fn get(&self) -> Value {
        json!({})
    }

    fn set(&mut self, _: Value) -> Result<Value, RpcError> {
        Ok(json!({}))
    }

    fn save(&mut self) -> Result<(), RpcError> {
        Ok(())
    }

    fn reload(&mut self) -> Result<Value, RpcError> {
        Ok(json!({}))
    }

    fn undo(&mut self) {}

    fn follow_system(&mut self) -> bool {
        false
    }

    fn system(&mut self) -> Option<&system::System> {
        None
    }

    fn set_system(&self, _: &str, value: Value) -> Result<Value, RpcError> {
        let Some(code) = self.fails else {
            return Ok(value);
        };
        let err = std::io::Error::from_raw_os_error(code);
        Err(crate::settings::unsaved::error(
            "settings.yaml".as_ref(),
            &err,
        ))
    }
}

/// A choice that is not saved says so, once for each cause, and again
/// when a choice was saved in between.
#[test]
fn a_choice_that_is_not_saved_says_why_once() {
    let core = crate::testing::FakeCore::start();
    core.answer_with(notice::SHOW, json!({"id": 1}));
    let mut look = Look {
        rt: core.runtime("look"),
        fails: None,
    };
    let mut said = |fails: Option<i32>| {
        core.model().lock().unwrap().called.clear();
        look.fails = fails;
        let done = Change::Setting("clock.hours", json!(12)).apply(&mut look, |_| unreachable!());
        assert_eq!(done.is_ok(), fails.is_none());
        let called = core.model().lock().unwrap().called.clone();
        let shown = called.iter().filter(|call| call["method"] == notice::SHOW);
        shown
            .map(|call| call["params"]["body"].as_str().unwrap().to_owned())
            .collect::<Vec<_>>()
    };
    let word = |word: Word| vec![word.text(Language::of_session()).to_owned()];
    assert_eq!(said(Some(libc::ENOSPC)), word(Word::NotSavedFull));
    assert_eq!(said(Some(libc::ENOSPC)), Vec::<String>::new(), "once");
    assert_eq!(said(Some(libc::EACCES)), word(Word::NotSavedRight));
    assert_eq!(said(None), Vec::<String>::new());
    assert_eq!(said(Some(libc::EROFS)), word(Word::NotSavedRight));
    assert_eq!(said(Some(libc::EIO)).len(), 1);
}
