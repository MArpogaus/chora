//! Unit tests of the card of the shared settings, on the fake core of the
//! tests of tiling.

use super::*;
use crate::tests::on_fake_core;
use chora_kit::volume::Volume;

/// A tiling with an output of 1280x720 and the open card.
fn open_card(name: &str) -> (Tiling, chora_kit::testing::Log) {
    let (mut tiling, log) = on_fake_core(name);
    let area = [0, 0, 1280, 720];
    tiling.wm.set_output("X", area, area);
    tiling.toggle_card().unwrap();
    assert!(tiling.card_open());
    (tiling, log)
}

/// The value of a key in the file of the system settings of the tiling.
fn saved(tiling: &Tiling) -> chora_kit::system::System {
    chora_kit::system::load_beside(tiling.settings.file())
}

/// The terminals of a system with foot and kitty, where `program` starts.
fn terminals(program: &str) -> chora_kit::rows::Terminals {
    chora_kit::rows::Terminals {
        installed: chora_kit::terminal::installed(|p| ["foot", "kitty"].contains(&p)),
        program: program.into(),
    }
}

/// Two quick keys both count: the second one finds what the first one
/// changed, before the core has told of it.
#[test]
fn a_second_key_finds_the_change_of_the_first() {
    let (mut tiling, _) = open_card("card-quick");
    tiling.scheme = Scheme::Ink;
    for key in [
        "Left", "Right", "Down", "Right", "Down", "Down", "Right", "Left",
    ] {
        tiling.card_key(key).unwrap();
    }
    assert_eq!(saved(&tiling).appearance.dark, Some(true));
    assert_eq!(saved(&tiling).appearance.text_size, Some(125));
    assert_eq!(saved(&tiling).clock.hours, Some(24));
}

/// The keys change what the row says and the file has it; Escape closes.
#[test]
fn the_keys_of_the_card_change_the_settings_of_the_system() {
    let (mut tiling, _) = open_card("card-keys");
    tiling.scheme = Scheme::Ink;
    tiling.card_key("Left").unwrap();
    assert_eq!(saved(&tiling).appearance.dark, Some(false));
    for key in ["Down", "Down", "Down", "Right", "Down", "Right"] {
        tiling.card_key(key).unwrap();
    }
    assert_eq!(saved(&tiling).clock.hours, Some(12));
    assert_eq!(saved(&tiling).effects.motion, Some(false));
    tiling.card_key("Escape").unwrap();
    assert!(!tiling.card_open() && tiling.card.is_none());
}

/// The person made the file of the system read-only: a choice changes
/// nothing in it, and a notice says so.
#[test]
fn a_choice_that_a_read_only_file_refuses_is_told() {
    let (mut tiling, log) = open_card("card-read-only");
    tiling.scheme = Scheme::Ink;
    let file = tiling.settings.file().with_file_name("settings.yaml");
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(&file, "# mine\n").unwrap();
    let mut mode = std::fs::metadata(&file).unwrap().permissions();
    mode.set_readonly(true);
    std::fs::set_permissions(&file, mode).unwrap();
    tiling.card_key("Left").unwrap();
    assert_eq!(std::fs::read_to_string(&file).unwrap(), "# mine\n");
    let told = format!("{:?}", log.lock().unwrap());
    assert!(told.contains("Setting not saved"), "{told}");
}

/// A press on a half of a track takes its word, a drag changes no choice,
/// and the panel around them takes nothing.
#[test]
fn the_pointer_takes_the_word_that_it_presses() {
    let (mut tiling, _) = open_card("card-pointer");
    let clock = part(Row::Clock, "track");
    tiling.card_pressed(&clock, [210.0, 16.0], true).unwrap();
    assert_eq!(saved(&tiling).clock.hours, None, "a drag");
    tiling.card_pressed(&clock, [210.0, 16.0], false).unwrap();
    assert_eq!(saved(&tiling).clock.hours, Some(12));
    tiling
        .card_pressed(&node("panel"), [3.0; 2], false)
        .unwrap();
    assert!(tiling.card_open(), "the panel itself does nothing");
}

/// The volume word of the bar opens the card at its row, also a card that
/// shows another one, and a second click leaves it open.
#[test]
fn the_card_opens_at_the_row_that_a_door_names() {
    let (mut tiling, _) = open_card("card-row");
    let marked = |tiling: &Tiling| tiling.card.as_ref().map(|card| card.list.marked());
    assert_eq!(marked(&tiling), Some(Row::Look));
    let row = || serde_json::json!({"row": "sound"});
    tiling.tune("show_settings", row()).unwrap();
    assert_eq!(marked(&tiling), Some(Row::Sound), "an open card");
    tiling.hide_sheets().unwrap();
    for _ in 0..2 {
        tiling.tune("show_settings", row()).unwrap();
        assert_eq!(marked(&tiling), Some(Row::Sound));
        assert!(tiling.card_open());
    }
    let unknown = serde_json::json!({"row": "colour"});
    assert!(tiling.tune("show_settings", unknown).is_err());
    let none = serde_json::json!({});
    tiling.tune("show_settings", none).unwrap();
    assert!(!tiling.card_open(), "without a row it hides them");
}

/// The mute key had no place for the pointer: a word beside the slider
/// mutes and unmutes, and shows only while there is a level.
#[test]
fn the_word_beside_the_slider_mutes() {
    let colors = Colors::of(Scheme::Ink);
    let word = |sound| {
        let shown = Shown {
            now: Now {
                dark: true,
                text: 100,
                twelve: false,
                motion: true,
                sound,
                terminal: terminals("foot"),
                microphone: chora_kit::rows::Microphone::On,
            },
            marked: Row::Sound,
            colors: &colors,
            language: Language::En,
        };
        let updates = slider(&shown);
        let found = updates.into_iter().find_map(|command| match command {
            Command::Update { id, props } if id == part(Row::Sound, "mute-word") => Some(props),
            _ => None,
        });
        let props = found.expect("an update of the word");
        (props.text.unwrap(), props.visible.unwrap())
    };
    let level = |muted| {
        let percent = 40;
        Some(Reading::Level(Volume { percent, muted }))
    };
    assert_eq!(word(level(false)), ("Mute".to_owned(), true));
    assert_eq!(word(level(true)), ("Unmute".to_owned(), true));
    assert!(!word(Some(Reading::NoOutput)).1);
    let (mut tiling, _) = open_card("card-mute");
    let mut centred = |sound| {
        tiling.card.as_mut().unwrap().sound = sound;
        tiling.centred().1
    };
    let seen = [None, level(false), level(true)].map(&mut centred);
    assert_eq!(seen, [None, Some(false), Some(true)], "each has its width");
    let mute = part(Row::Sound, "mute");
    assert_eq!(tiling.card_act(&mute, 3.0, true), None, "a drag");
    let act = tiling.card_act(&mute, 3.0, false);
    let change = chora_kit::rows::Change::Sound(chora_kit::volume::Change::Mute);
    assert_eq!(act, Some(Act::Change(change)));
}

/// One sheet shows at a time: the key list takes the place of the card,
/// the card that of the key list, and `hide_keys` hides both.
#[test]
fn the_card_and_the_key_list_take_turns() {
    let (mut tiling, _) = open_card("card-turns");
    tiling.toggle_keys().unwrap();
    assert!(tiling.keys_open() && !tiling.card_open());
    tiling.toggle_card().unwrap();
    assert!(tiling.card_open() && !tiling.keys_open());
    tiling.tune("hide_keys", serde_json::json!({})).unwrap();
    assert!(!tiling.sheet_open());
}

/// The output takes another scale: the open sheet stands in its middle
/// again and keeps the row of the person. Each stayed where the old size
/// had it.
#[test]
fn an_open_sheet_follows_the_size_of_its_output() {
    let (mut tiling, log) = open_card("card-scale");
    tiling.card_key("Down").unwrap();
    let marked = tiling.card.as_ref().unwrap().list.marked();
    let mut sizes = [[853, 480], [1280, 720]].into_iter();
    for sheet in [CARD, crate::keys::KEYS] {
        let [w, h] = sizes.next().unwrap();
        log.lock().unwrap().clear();
        let output = serde_json::json!({"name": "X", "size": [w, h], "position": [0, 0],
            "scale": 1.5, "camera": chora_scene::Transform::default(),
            "work_area": [0, 0, w, h], "default_work_area": [0, 0, w, h]});
        let output = serde_json::from_value(output).unwrap();
        tiling
            .handle(chora_scene::Event::OutputChanged { output })
            .unwrap();
        let made = format!("{{\"create\":{{\"id\":\"{sheet}\"");
        let drawn = log.lock().unwrap().iter().any(|line| line.contains(&made));
        assert!(drawn, "{sheet}: {:?}", log.lock().unwrap());
        assert!(tiling.open.contains(sheet));
        if sheet == CARD {
            assert_eq!(tiling.card.as_ref().unwrap().list.marked(), marked);
            tiling.toggle_keys().unwrap();
        }
    }
}

/// A change of the theme reaches every node that shows a colour: the
/// panel, the words and the controls (the panel stayed dark in the light
/// theme).
#[test]
fn a_change_of_the_theme_recolours_every_node() {
    let shown = Shown {
        now: Now {
            dark: false,
            text: 100,
            twelve: false,
            motion: true,
            sound: Some(Reading::Level(Volume {
                percent: 40,
                muted: false,
            })),
            terminal: terminals("foot"),
            microphone: chora_kit::rows::Microphone::On,
        },
        marked: Row::Look,
        colors: &Colors::of(Scheme::Paper),
        language: Language::En,
    };
    let painted: Vec<String> = paint(&shown, None)
        .into_iter()
        .filter_map(|command| match command {
            Command::Update { id, props }
                if props
                    .color
                    .or(props.border.flatten().map(|b| b.color))
                    .is_some() =>
            {
                Some(id)
            }
            _ => None,
        })
        .collect();
    let clear = [node("scrim"), node("file")];
    let takes = |id: &String| id.ends_with("sound-track") || clear.contains(id);
    for command in draw("screen:X", [[1280.0, 720.0], [400.0, 100.0]], &shown) {
        if let Command::Create { id, kind, .. } = command
            && kind != NodeKind::Group
            && !takes(&id)
        {
            assert!(painted.contains(&id), "{id} keeps its colour");
        }
    }
}

/// The thumb stands behind the word that holds, and the knob at the level.
#[test]
fn the_thumbs_and_the_knob_stand_where_the_state_is() {
    let sound = |percent, muted| Some(Reading::Level(Volume { percent, muted }));
    let colors = Colors::of(Scheme::Paper);
    let x = |now: &Now, id: String| {
        let shown = Shown {
            now: now.clone(),
            marked: Row::Look,
            colors: &colors,
            language: Language::En,
        };
        let updates = paint(&shown, None);
        updates.iter().find_map(|command| match command {
            Command::Update { id: i, props } if *i == id && props.visible != Some(false) => {
                props.transform.map(|t| t.translation_2d().0)
            }
            _ => None,
        })
    };
    let now = Now {
        dark: false,
        text: 100,
        twelve: true,
        motion: true,
        sound: sound(100, false),
        terminal: terminals("foot"),
        microphone: chora_kit::rows::Microphone::On,
    };
    assert_eq!(
        x(&now, part(Row::Look, "thumb")),
        Some(PLACES.thumb(Row::Look, 0)[0])
    );
    assert_eq!(
        x(&now, part(Row::Clock, "thumb")),
        Some(PLACES.thumb(Row::Clock, 1)[0])
    );
    assert_eq!(
        x(&now, part(Row::Sound, "knob")),
        Some(PLACES.left + PLACES.line[0] - PLACES.knob)
    );
    let silent = Now {
        sound: Some(Reading::NoOutput),
        ..now
    };
    assert_eq!(x(&silent, part(Row::Sound, "knob")), None, "no slider");
    assert_eq!(x(&silent, part(Row::Sound, "level")), Some(PLACES.left));
}

/// The row of the terminal names the one that starts, and an arrow shows
/// only where there is a step.
#[test]
fn the_terminal_row_shows_its_name_and_the_steps_that_there_are() {
    let colors = Colors::of(Scheme::Ink);
    let of = |program: &str| {
        let shown = Shown {
            now: Now {
                dark: true,
                text: 100,
                twelve: false,
                motion: true,
                sound: None,
                terminal: terminals(program),
                microphone: chora_kit::rows::Microphone::On,
            },
            marked: Row::Terminal,
            colors: &colors,
            language: Language::En,
        };
        let updates = steps(Row::Terminal, &shown);
        let props = |name: &str| {
            let id = part(Row::Terminal, name);
            let found = updates.iter().find_map(|command| match command {
                Command::Update { id: i, props } if *i == id => Some(props.clone()),
                _ => None,
            });
            found.expect("an update of the node")
        };
        let arrows = ["0", "1"].map(|arrow| props(arrow).visible);
        (props(PROGRAM).text, arrows)
    };
    let named = |name: &str| Some(name.to_owned());
    assert_eq!(of("foot"), (named("Foot"), [false, true].map(Some)));
    assert_eq!(of("kitty"), (named("Kitty"), [true, false].map(Some)));
}

/// The scale of the last card that tiling created on the fake core.
fn scale_of(log: &chora_kit::testing::Log) -> Option<f64> {
    let log = log.lock().unwrap();
    let applied = (log.iter().rev()).filter_map(|line| line.strip_prefix("scene.apply "));
    let mut commands = applied.filter_map(|params| {
        let params: serde_json::Value = serde_json::from_str(params).ok()?;
        serde_json::from_value::<Vec<Command>>(params["commands"].clone()).ok()
    });
    commands.find_map(|commands| {
        commands.into_iter().find_map(|command| match command {
            Command::Create { id, props, .. } if id == CARD => {
                let place = props.transform.unwrap_or_default();
                place.scale_2d().map(|(scale, _)| scale)
            }
            _ => None,
        })
    })
}

/// The text size of the person grows the card and all that is in it; the
/// open card takes a new one at once, and on a small output it takes what
/// fits.
#[test]
fn the_card_shows_in_the_text_size_of_the_person() {
    let (mut tiling, log) = open_card("card-size");
    assert_eq!(scale_of(&log), Some(1.0));
    let file = tiling.settings.file().to_owned();
    chora_kit::testing::set_system(&mut tiling, &file, "appearance.text_size", 125);
    assert!(tiling.card_open());
    assert_eq!(scale_of(&log), Some(1.25));
    chora_kit::testing::set_system(&mut tiling, &file, "appearance.text_size", 150);
    let fits = 720.0 / keys::needs(size())[1];
    assert_eq!(scale_of(&log), Some(fits));
    assert!(fits > 1.25 && fits < 1.5, "{fits}");
}

/// The open card stands in the middle of an output that has another size,
/// in the same text size and with its mark.
#[test]
fn the_card_drawn_again_stands_in_an_output_of_another_size() {
    let (mut tiling, log) = open_card("card-room");
    tiling.card_key("Down").unwrap();
    let marked = tiling.card.as_ref().unwrap().list.marked();
    log.lock().unwrap().clear();
    tiling.redraw_sheets().unwrap();
    assert_eq!(scale_of(&log), None, "the same room: only paint");
    let area = [0, 0, 1920, 1080];
    tiling.wm.set_output("X", area, area);
    tiling.redraw_sheets().unwrap();
    assert_eq!(scale_of(&log), Some(1.0));
    assert_eq!(tiling.card.as_ref().unwrap().list.marked(), marked);
}

/// Where the card was drawn last: the place of its top left corner on the
/// output, and how many times its own size it shows.
fn drawn_at(log: &chora_kit::testing::Log) -> ([f64; 2], f64) {
    let place = |node: &str| {
        let made = format!("{{\"id\":\"{node}\"");
        let log = log.lock().unwrap();
        let line = log.iter().rfind(|line| line.contains(&made)).unwrap();
        let sent = line.split_once(' ').unwrap().1;
        let sent: serde_json::Value = serde_json::from_str(sent).unwrap();
        let commands: Vec<Command> = serde_json::from_value(sent["commands"].clone()).unwrap();
        let found = commands.into_iter().find_map(|command| match command {
            Command::Create { id, props, .. } if id == node => props.transform,
            _ => None,
        });
        found.unwrap_or_default()
    };
    let (scale, _) = place(CARD).scale_2d().unwrap();
    let (x, y) = place(&node("body")).translation_2d();
    ([x * scale, y * scale], scale)
}

/// The rows whose controls, with the button that mutes, are under a pointer
/// on the output, for a card that
/// stands at `at` and shows `zoom` times its own size.
fn under(pointer: [f64; 2], (at, zoom): ([f64; 2], f64)) -> Vec<Row> {
    let [x, y] = [0, 1].map(|i| (pointer[i] - at[i]) / zoom);
    let on = |row: &Row| {
        let [left, top, _, height] = PLACES.track(*row);
        let width = PLACES.track(Row::Text)[2];
        (left..=left + width).contains(&x) && (top..=top + height).contains(&y)
    };
    Row::ALL.into_iter().filter(on).collect()
}

/// A person clicked the size larger until it was large enough: the card
/// grew under the pointer, and the next click changed the clock.
#[test]
fn the_row_of_the_text_size_stays_under_the_pointer() {
    let [left, top, width, height] = PLACES.track(Row::Text);
    for (w, h) in [(1366, 768), (1920, 1200)] {
        for x in [0.55, 0.75, 0.98].map(|share| share * width) {
            for y in [2.0, height / 2.0, height - 2.0] {
                let (mut tiling, log) = open_card(&format!("card-stays-{w}-{x:.0}-{y:.0}"));
                tiling.wm.set_output("X", [0, 0, w, h], [0, 0, w, h]);
                tiling.redraw_sheets().unwrap();
                let (at, zoom) = drawn_at(&log);
                let pointer = [at[0] + (left + x) * zoom, at[1] + (top + y) * zoom];
                for size in [125, 150] {
                    let (at, zoom) = drawn_at(&log);
                    let local = [0, 1].map(|i| (pointer[i] - at[i]) / zoom - [left, top][i]);
                    let on = [width / 2.0..=width, 0.0..=height];
                    let on = [0, 1].map(|i| on[i].contains(&local[i]));
                    assert_eq!(on, [true; 2], "{w}x{h} from {x} {y} to {size}: {local:?}");
                    let track = part(Row::Text, "track");
                    tiling.card_pressed(&track, local, false).unwrap();
                    assert_eq!(saved(&tiling).appearance.text_size, Some(size));
                    assert_eq!(tiling.card.as_ref().unwrap().list.marked(), Row::Text);
                }
                let mut last = under(pointer, drawn_at(&log));
                last.retain(|row| *row != Row::Text);
                assert_eq!(last, [], "{x} {y}: a third click hits nothing else");
            }
        }
    }
}

/// With the helper open the card lay half under the chat, and the arrow of
/// the text size with it: it stands in the middle of the room beside the
/// chat, and moves with it as the chat grows.
#[test]
fn the_card_stands_beside_the_open_chat() {
    let (mut tiling, log) = open_card("card-chat");
    tiling
        .wm
        .set_output("X", [0, 48, 1366, 720], [0, 0, 1366, 768]);
    let chat = |tiling: &mut Tiling, x: i32| {
        let told = chora_scene::Event::Emitted {
            event: "assistant.chat".into(),
            client: "assistant".into(),
            data: serde_json::json!({"output": "X", "open": true, "rect": [x, 56, 1354 - x, 704]}),
        };
        tiling.handle(told).unwrap();
    };
    chat(&mut tiling, 954);
    assert!(!tiling.card_open(), "the chat that opens closes the card");
    tiling.toggle_card().unwrap();
    let sides = |log: &_| {
        let (at, zoom) = drawn_at(log);
        [at[0], at[0] + size()[0] * zoom]
    };
    let [left, right] = sides(&log);
    assert!(
        (left + right - 954.0).abs() < 4.0,
        "in the middle: {left} {right}"
    );
    let track = part(Row::Text, "track");
    for (x, percent) in [(851, 125), (748, 150)] {
        tiling.card_pressed(&track, [200.0, 16.0], false).unwrap();
        chat(&mut tiling, x);
        assert_eq!(saved(&tiling).appearance.text_size, Some(percent));
        let [left, right] = sides(&log);
        assert!(
            left >= 12.0 && right <= f64::from(x) - 12.0,
            "{left} {right} beside {x}"
        );
        let (at, zoom) = drawn_at(&log);
        assert!(
            at[1] >= keys::BAR_CLEARANCE * zoom - 0.5,
            "under the bar: {at:?}"
        );
        assert!(tiling.card_open());
    }
}
