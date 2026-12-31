//! Unit tests of the card of the settings, on the fake core of the tests
//! of the construct.

use super::*;
use crate::tests::on_fake_core;
use chora_kit::{
    system::{System, load_beside},
    volume::{Reading, Volume},
};
use chora_scene::ipc::PressState;

/// A construct with the open card.
fn open_card(name: &str) -> Construct {
    let (mut construct, _) = on_fake_core(name);
    construct.toggle_card().unwrap();
    assert!(construct.help && construct.rows.is_some());
    construct
}

fn saved(construct: &Construct) -> System {
    load_beside(construct.settings.file())
}

fn key(construct: &mut Construct, key: &str) {
    let event = Event::NodeKey {
        node: crate::LOOK.into(),
        key: key.into(),
        code: 0,
        state: PressState::Pressed,
        modifiers: Vec::new(),
        text: None,
        injected: false,
    };
    assert!(
        construct.card_input(&event).unwrap(),
        "the card takes {key}"
    );
}

fn press(construct: &mut Construct, node: &str, x: f64) {
    let event = Event::PointerPressed {
        node: node.into(),
        button: BTN_LEFT,
        position: [0.0; 2],
        local: [x, 4.0],
        modifiers: Vec::new(),
        injected: false,
    };
    construct.card_input(&event).unwrap();
}

/// Two quick keys both count: the second one finds what the first one
/// changed, before the core has told of it.
#[test]
fn a_second_key_finds_the_change_of_the_first() {
    let mut construct = open_card("card-quick");
    for name in [
        "Right", "Left", "Down", "Right", "Down", "Down", "Right", "Left",
    ] {
        key(&mut construct, name);
    }
    let saved = saved(&construct);
    assert_eq!(saved.appearance.dark, Some(false));
    assert_eq!(saved.appearance.text_size, Some(125));
    assert_eq!(saved.clock.hours, Some(24));
}

/// The keys change what the row says and the file has it; a letter of the
/// walk does nothing; Escape closes.
#[test]
fn the_keys_of_the_card_change_the_settings_of_the_system() {
    let mut construct = open_card("card-keys");
    for name in [
        "Right", "w", "Down", "Down", "Down", "Right", "Down", "Right",
    ] {
        key(&mut construct, name);
    }
    let saved = saved(&construct);
    assert_eq!(saved.appearance.dark, Some(true));
    assert_eq!(saved.clock.hours, Some(12));
    assert_eq!(saved.effects.motion, Some(false));
    key(&mut construct, "Escape");
    assert!(!construct.help && construct.rows.is_none());
}

/// The keys of the volume work while a sheet has the keyboard.
#[test]
fn the_volume_keys_work_in_a_sheet() {
    let mut construct = open_card("card-volume");
    let louder = Event::NodeKey {
        node: crate::LOOK.into(),
        key: "XF86AudioRaiseVolume".into(),
        code: 0,
        state: PressState::Pressed,
        modifiers: Vec::new(),
        text: None,
        injected: false,
    };
    assert!(construct.sheet_volume(&louder).unwrap());
    construct.toggle_help().unwrap();
    assert!(construct.sheet_volume(&louder).unwrap(), "the key list");
    construct.toggle_help().unwrap();
    assert!(!construct.sheet_volume(&louder).unwrap(), "the walk has it");
}

/// A press on a word takes it; one on the glass does nothing, and one on
/// the space closes the card.
#[test]
fn the_pointer_takes_the_word_that_it_presses() {
    let mut construct = open_card("card-pointer");
    press(&mut construct, &part(Row::Clock, "track"), 200.0);
    assert_eq!(saved(&construct).clock.hours, Some(12));
    press(&mut construct, &node("glass"), 3.0);
    assert!(construct.help);
    press(&mut construct, crate::LOOK, 3.0);
    assert!(!construct.help);
}

/// A click on the words `Esc Close` closes the settings, in both
/// languages; one on the other words of the line does nothing.
#[test]
fn a_click_on_close_closes_the_settings() {
    for (foot, open) in [
        ("Choose", true),
        ("Change-word", true),
        ("Close-hit", false),
    ] {
        let mut construct = open_card("card-close-click");
        let look = construct.styled();
        let takes = (footer(&look, Language::En).iter()).any(|command| {
            matches!(command, Command::Create { id, props, .. }
                if *id == node("foot-Close-hit") && props.input == Some(InputMode::Accept))
        });
        assert!(takes, "the words have a node that takes the click");
        press(&mut construct, &node(&format!("foot-{foot}")), 4.0);
        assert_eq!(construct.help, open, "{foot}");
    }
}

/// The key list and the settings take turns: one sheet shows.
#[test]
fn the_card_and_the_key_list_take_turns() {
    let mut construct = open_card("card-turns");
    construct.toggle_help().unwrap();
    assert!(construct.help && construct.rows.is_none(), "the key list");
    construct.toggle_card().unwrap();
    assert!(construct.help && construct.rows.is_some(), "the settings");
    construct.toggle_card().unwrap();
    assert!(!construct.help);
}

/// The words of the card read over the darkest and the brightest window
/// behind it, also in the well of a choice.
#[test]
fn the_card_reads_over_any_window() {
    let over = |[r, g, b, a]: [f64; 4], under: [f64; 3]| {
        std::array::from_fn(|i| [r, g, b][i] * a + under[i] * (1.0 - a))
    };
    let construct = open_card("card-reads");
    for dark in [false, true] {
        let mut look = construct.styled();
        look.glass = chora_kit::glass::Material::of(dark);
        let m = glass(&look);
        for behind in [[0.0; 3], [1.0; 3]] {
            let well = over(m.well, over(m.fill(true), behind));
            let muted = [m.muted[0], m.muted[1], m.muted[2]];
            let ratio = chora_kit::wcag::contrast(muted, well);
            assert!(ratio >= 4.5, "dark {dark} over {behind:?}: {ratio:.2}");
        }
    }
}

/// The text size of the person grows the glass over the space at once, the
/// open card as far as the output has room and the doors as far as an open
/// chat leaves it, and not the space itself.
#[test]
fn the_glass_shows_in_the_text_size_of_the_person() {
    let core = chora_kit::testing::FakeCore::start();
    let mut construct = crate::lifecycle::tests::flavor(&core, "card-size");
    let model = core.model();
    construct.draw_hints().unwrap();
    let scale = |id: &str| {
        let model = model.lock().unwrap();
        let node = model.scene.node(id).unwrap_or_else(|| panic!("no {id}"));
        node.props.transform.scale_2d().unwrap().0
    };
    let doors = crate::doors::DOORS;
    assert_eq!(scale(doors), 1.0);
    let file = construct.settings.file().to_owned();
    chora_kit::testing::set_system(&mut construct, &file, "appearance.text_size", 125);
    construct.draw_hints().unwrap();
    let grown = scale(doors);
    assert!(
        grown > 1.0 && grown <= 1.25,
        "as far as the output has room"
    );
    construct.chat = Some(300.0);
    construct.draw_hints().unwrap();
    assert_eq!(scale(doors), 1.0, "an open chat stands over no door");
    construct.toggle_card().unwrap();
    let fits = construct.lens.h / (height() + 2.0 * UNIT);
    assert_eq!(scale(CARD), fits.min(1.25));
    chora_kit::testing::set_system(&mut construct, &file, "appearance.text_size", 100);
    assert_eq!([CARD, crate::NAME, crate::SPACE].map(scale), [1.0; 3]);
}

/// The user Marek (12-30, C6), and the rule of 12-08: a click on the volume
/// opens a slider, here the settings with the row of the sound marked. It
/// muted the sound.
#[test]
fn a_click_on_the_volume_opens_the_settings_at_the_sound() {
    let (mut construct, _) = on_fake_core("card-volume-door");
    let click = Event::PointerPressed {
        node: crate::doors::Door::Volume.id(),
        button: BTN_LEFT,
        position: [0.0; 2],
        local: [0.0; 2],
        modifiers: Vec::new(),
        injected: false,
    };
    assert!(construct.door_input(&click).unwrap());
    let marked = construct.rows.map(List::marked);
    assert_eq!(marked, Some(Row::Sound));
}

/// The output takes another scale: the open card, and the key list, stand
/// in its middle again. Each stayed where the old size had it.
#[test]
fn an_open_sheet_follows_the_size_of_its_output() {
    let (mut construct, _) = on_fake_core("card-scale");
    let resize = |construct: &mut Construct, w: i32, h: i32| {
        let output = serde_json::json!({"name": "X", "size": [w, h], "position": [0, 0],
            "scale": 1.5, "camera": chora_scene::Transform::default(),
            "work_area": [0, 0, w, h], "default_work_area": [0, 0, w, h]});
        let output = serde_json::from_value(output).unwrap();
        chora_kit::runtime::Plugin::event(construct, Event::OutputChanged { output }).unwrap();
    };
    let left = |construct: &mut Construct, id: &str| {
        let nodes = construct.rt.conn.query(&format!("id:{id}")).unwrap();
        nodes[0].props.transform.translation_2d().0
    };
    let width = |construct: &mut Construct| {
        let scrim = format!("id:{}-scrim", crate::hud::HELP);
        construct.rt.conn.query(&scrim).unwrap()[0]
            .props
            .size
            .unwrap()[0]
    };
    resize(&mut construct, 1280, 720);
    construct.toggle_card().unwrap();
    let before = left(&mut construct, CARD);
    resize(&mut construct, 1600, 900);
    assert!((left(&mut construct, CARD) - before - 160.0).abs() < 1.0);
    construct.toggle_help().unwrap();
    resize(&mut construct, 800, 600);
    assert_eq!(width(&mut construct), 800.0);
}

/// The mute key had no place for the pointer: a button beside the slider
/// mutes and unmutes, and shows only while there is a level.
#[test]
fn the_button_beside_the_slider_mutes() {
    let construct = open_card("card-mute");
    let word = |construct: &Construct, sound| {
        let mut shown = construct.shown_rows(construct.rows.unwrap());
        (shown.now.sound, shown.language) = (sound, Language::En);
        let updates = slider(&construct.styled(), &shown);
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
    assert_eq!(word(&construct, level(false)), ("Mute".to_owned(), true));
    assert_eq!(word(&construct, level(true)), ("Unmute".to_owned(), true));
    assert!(!word(&construct, Some(Reading::NoOutput)).1);
    let mut list = construct.rows.unwrap();
    let mut now = construct.shown_rows(list).now;
    now.sound = level(false);
    let act = pressed(&mut list, &part(Row::Sound, "mute"), 3.0, &now);
    let change = chora_kit::rows::Change::Sound(chora_kit::volume::Change::Mute);
    assert_eq!(act, Some(Act::Change(change)));
    assert_eq!(list.marked(), Row::Sound);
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

/// The card grew under the pointer of a person who clicked the size larger,
/// and the next click changed the clock.
#[test]
fn the_row_of_the_text_size_stays_under_the_pointer() {
    let core = chora_kit::testing::FakeCore::start();
    let mut construct = crate::lifecycle::tests::flavor(&core, "card-stays");
    let file = construct.settings.file().to_owned();
    let model = core.model();
    let drawn = || {
        let model = model.lock().unwrap();
        let place = model.scene.node(CARD).unwrap().props.transform;
        let (x, y) = place.translation_2d();
        ([x, y], place.scale_2d().unwrap().0)
    };
    let [left, top, width, height] = PLACES.track(Row::Text);
    for out in [[1366.0, 768.0], [1920.0, 1200.0]] {
        [construct.lens.w, construct.lens.h] = out;
        for x in [0.55, 0.75, 0.98].map(|share| share * width) {
            for y in [2.0, height / 2.0, height - 2.0] {
                chora_kit::testing::set_system(&mut construct, &file, "appearance.text_size", 100);
                construct.toggle_card().unwrap();
                let (at, zoom) = drawn();
                let pointer = [at[0] + (left + x) * zoom, at[1] + (top + y) * zoom];
                for size in [125, 150] {
                    let (at, zoom) = drawn();
                    let local = [0, 1].map(|i| (pointer[i] - at[i]) / zoom - [left, top][i]);
                    let on = [width / 2.0..=width, 0.0..=height];
                    let on = [0, 1].map(|i| on[i].contains(&local[i]));
                    assert_eq!(on, [true; 2], "{out:?} from {x} {y} to {size}: {local:?}");
                    let press = Event::PointerPressed {
                        node: part(Row::Text, "track"),
                        button: BTN_LEFT,
                        position: pointer,
                        local,
                        modifiers: Vec::new(),
                        injected: false,
                    };
                    assert!(construct.card_input(&press).unwrap());
                    let system = chora_kit::system::load_beside(&file);
                    assert_eq!(system.appearance.text_size, Some(size));
                    assert_eq!(construct.rows.map(List::marked), Some(Row::Text));
                }
                let mut last = under(pointer, drawn());
                last.retain(|row| *row != Row::Text);
                assert_eq!(last, [], "{x} {y}: a third click hits nothing else");
                construct.toggle_card().unwrap();
            }
        }
    }
}
