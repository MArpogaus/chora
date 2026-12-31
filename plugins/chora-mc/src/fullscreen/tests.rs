//! Tests of the full screen on the fake core.

use std::sync::{Arc, Mutex};

use chora_kit::{
    actions::perform::Host as _,
    runtime::Plugin as _,
    testing::{FakeCore, created, surface},
};
use chora_scene::{Event, SurfaceRequest};
use serde_json::{Value, json};

use crate::{Mc, config::Look, region::Region, testing};

/// The configures of `s1` that the core got, each as JSON.
type Said = Arc<Mutex<Vec<String>>>;

/// mc with the window `s1` on the page `probe`, which shows and has the
/// keyboard.
fn window(dir: &str) -> (Mc, FakeCore, Said) {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, dir, [1280, 800]);
    mc.show("agenda", true).unwrap();
    surface(&core.model(), "s1");
    mc.event(created("s1", None)).unwrap();
    assert_eq!(mc.current.as_deref(), Some("probe"));
    let said = core.record(|_, params| {
        let commands = params["commands"].as_array()?;
        let last = commands.iter().rev().find_map(|c| c.get("configure"))?;
        (last["surface"] == "s1").then(|| last.to_string())
    });
    (mc, core, said)
}

fn asks(mc: &mut Mc, request: SurfaceRequest) {
    let surface = "s1".into();
    mc.event(Event::SurfaceRequested {
        surface,
        request,
        output: None,
        asked: false,
    })
    .unwrap();
}

/// The size and the states of the last configure.
fn last(said: &Said) -> (Value, Value) {
    let said = said.lock().unwrap();
    let last: Value = serde_json::from_str(said.last().expect("a configure")).unwrap();
    (last["size"].clone(), last["states"].clone())
}

fn told(mc: &Mc) -> Value {
    mc.state().unwrap()["windows"][0]["fullscreen"].clone()
}

fn regions(mc: &Mc) -> Vec<Region> {
    mc.sigs.keys().copied().collect()
}

/// F11 in Firefox, or the button of a video: the browser waited for ever
/// for a configure with the state, and its window with the tabs was lost.
#[test]
fn a_window_that_asks_for_the_full_screen_gets_it_and_gives_it_back() {
    let (mut mc, _core, said) = window("full");
    let before = (mc.window_box("probe"), regions(&mc));
    asks(&mut mc, SurfaceRequest::Fullscreen);
    assert_eq!(last(&said), (json!([1280, 800]), json!(["fullscreen"])));
    assert_eq!(mc.window_box("probe"), Some([0.0, 0.0, 1280.0, 800.0]));
    assert_eq!(regions(&mc), [], "no header, footer or column");
    assert_eq!(told(&mc), true);
    asks(&mut mc, SurfaceRequest::Unfullscreen);
    assert_eq!(last(&said).1, json!(["tiled"]));
    assert_eq!((mc.window_box("probe"), regions(&mc)), before);
    assert_eq!(told(&mc), false);
}

/// A turn of the page ends the full screen, and so does the key `back` of a
/// remote, which leaves the page where it is.
#[test]
fn a_way_out_of_the_page_ends_the_full_screen() {
    let (mut mc, _core, said) = window("full-turn");
    asks(&mut mc, SurfaceRequest::Fullscreen);
    mc.turn(Look::PreviousScene);
    assert_eq!(last(&said).1, json!(["tiled"]), "the client hears of it");
    mc.show("probe", true).unwrap();
    assert_eq!(last(&said).1, json!(["tiled"]));
    assert!(regions(&mc).contains(&Region::Right));
    asks(&mut mc, SurfaceRequest::Fullscreen);
    mc.step_back();
    assert_eq!(mc.current.as_deref(), Some("probe"));
    assert_eq!(last(&said).1, json!(["tiled"]));
}

/// A program on a page that does not show gets its answer too, and has the
/// full screen as its page shows.
#[test]
fn a_hidden_page_that_asks_gets_its_answer() {
    let (mut mc, _core, said) = window("full-hidden");
    mc.show("agenda", true).unwrap();
    asks(&mut mc, SurfaceRequest::Fullscreen);
    assert_eq!(last(&said), (json!([1280, 800]), json!(["fullscreen"])));
    assert!(
        regions(&mc).contains(&Region::Header),
        "the agenda stays as it is"
    );
    mc.show("probe", true).unwrap();
    assert_eq!(regions(&mc), []);
    assert_eq!(last(&said).1, json!(["fullscreen"]));
}

/// A question, the chat, the settings and the key list stand in the column:
/// it comes beside the window while one is there, and leaves with it.
#[test]
fn the_column_comes_over_a_full_screen_for_what_stands_in_it() {
    let (mut mc, _core, said) = window("full-column");
    asks(&mut mc, SurfaceRequest::Fullscreen);
    let question = json!({"id": "3", "prompt": "Delete the file?"});
    let answered = json!({"id": "3", "done": true});
    let steps: [&dyn Fn(&mut Mc); 3] = [
        &|mc| mc.rows_toggle().unwrap(),
        &|mc| {
            let Ok(()) = mc.keys();
        },
        &|mc| {
            let data = if mc.asked.is_some() {
                &answered
            } else {
                &question
            };
            mc.follow("voice.confirm", "voice", data.clone()).unwrap();
        },
    ];
    for step in steps {
        step(&mut mc);
        assert_eq!(regions(&mc), [Region::Right]);
        let column = mc.column_box().unwrap();
        let (size, states) = last(&said);
        assert!(size[0].as_f64().unwrap() < column[0], "beside it: {size}");
        assert_eq!(states, json!(["fullscreen"]));
        step(&mut mc);
        assert_eq!(regions(&mc), []);
        assert_eq!(last(&said).0, json!([1280, 800]));
    }
    asks(&mut mc, SurfaceRequest::Unfullscreen);
    assert!(mc.column_box().is_some(), "the column stays as it was");
}

/// The full screen follows the size of the screen, and ends with its window.
#[test]
fn the_full_screen_follows_its_output_and_goes_with_its_window() {
    let (mut mc, _core, said) = window("full-output");
    asks(&mut mc, SurfaceRequest::Fullscreen);
    let mut output = mc.output.clone().unwrap();
    output.size = [1000, 700];
    mc.event(Event::OutputChanged { output }).unwrap();
    assert_eq!(last(&said), (json!([1000, 700]), json!(["fullscreen"])));
    mc.event(Event::SurfaceDestroyed {
        surface: "s1".into(),
    })
    .unwrap();
    assert!(mc.full.is_empty());
    assert!(regions(&mc).contains(&Region::Header));
}

/// Every GTK program drew itself pale, as a window that is not in use: the
/// state for the one with the keyboard was never sent.
#[test]
fn the_window_with_the_keyboard_is_told_so() {
    let (mut mc, _core, said) = window("used");
    let focus = |mc: &mut Mc, surface| {
        mc.event(chora_kit::testing::focus_changed(surface))
            .unwrap();
    };
    focus(&mut mc, Some("s1"));
    assert_eq!(last(&said).1, json!(["tiled", "activated"]));
    asks(&mut mc, SurfaceRequest::Fullscreen);
    assert_eq!(last(&said).1, json!(["fullscreen", "activated"]));
    asks(&mut mc, SurfaceRequest::Unfullscreen);
    focus(&mut mc, Some("other"));
    assert_eq!(last(&said).1, json!(["tiled"]));
    focus(&mut mc, None);
    let told = said.lock().unwrap().len();
    focus(&mut mc, None);
    assert_eq!(said.lock().unwrap().len(), told, "nothing new to say");
}

/// The key list follows the keyboard: the box of a window that is told of
/// its new state was measured first, and the list counted as drawn.
#[test]
fn the_key_list_is_drawn_again_as_a_window_takes_the_keyboard() {
    let (mut mc, core, _said) = window("used-keys");
    let model = core.model();
    let named = |mc: &Mc| {
        let model = model.lock().unwrap();
        let column = mc.region_id(Region::Right);
        let keys = model.scene.nodes().filter(|n| n.id.starts_with(&column));
        let texts = keys.filter_map(|n| n.props.text.clone());
        let arrows: Vec<String> = texts.filter(|text| text.contains('←')).collect();
        arrows
    };
    let node = mc.page_node("probe");
    let to_page = mc.focus.to_node(Some(node));
    mc.apply(vec![to_page]).unwrap();
    mc.sync_keys().unwrap();
    assert!(!named(&mc)[0].starts_with("Super"), "{:?}", named(&mc));
    mc.focus.to(Some("s1".into()));
    mc.event(chora_kit::testing::focus_changed(Some("s1")))
        .unwrap();
    assert!(named(&mc)[0].starts_with("Super"), "{:?}", named(&mc));
}

/// A program that is docked in a region waited for an answer that never
/// came. It gets the state, and fills its region.
#[test]
fn a_docked_program_gets_its_answer_in_its_region() {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "full-dock", [1280, 800]);
    mc.show("agenda", true).unwrap();
    mc.solo("shell", Region::Drawer, None, true).unwrap();
    surface(&core.model(), "s1");
    mc.adopt_dock("s1", "shell").unwrap();
    mc.fit("s1").unwrap();
    let region = mc.dock_size("shell").unwrap();
    let said = core.record(|_, params| {
        let commands = params["commands"].as_array()?;
        let last = commands.iter().rev().find_map(|c| c.get("configure"))?;
        (last["surface"] == "s1").then(|| last.to_string())
    });
    asks(&mut mc, SurfaceRequest::Fullscreen);
    assert_eq!(last(&said), (json!(region), json!(["fullscreen"])));
    assert!(regions(&mc).contains(&Region::Header), "the page stays");
    asks(&mut mc, SurfaceRequest::Unfullscreen);
    assert_eq!(last(&said), (json!(region), json!(["tiled"])));
}
