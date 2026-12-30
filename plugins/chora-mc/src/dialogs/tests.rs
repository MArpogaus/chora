//! Tests of the dialogs on the fake core.

use chora_kit::{
    runtime::Plugin as _,
    testing::{FakeCore, created_by, created_child, surface},
};
use chora_scene::Event;

use crate::testing;

/// A small question of a program was as large as the page, or stood in its
/// top left corner, and its page had the name of a library.
#[test]
fn a_dialog_keeps_its_size_in_the_middle_of_its_page() {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "dialog", [1280, 800]);
    let said = core.record(|_, params| {
        let commands = params["commands"].as_array()?;
        let last = commands.iter().rev().find_map(|c| c.get("configure"))?;
        (last["surface"] == "s2").then(|| last["size"].to_string())
    });
    mc.show("agenda", true).unwrap();
    surface(&core.model(), "s1");
    mc.event(created_by("s1", "writer", None, None)).unwrap();
    surface(&core.model(), "s2");
    mc.event(created_child("s2", "s1")).unwrap();
    let page = mc.current.clone().unwrap();
    let size = |said: &chora_kit::testing::Log| said.lock().unwrap().last().cloned().unwrap();
    assert_eq!(size(&said), "null", "the client chooses");
    assert_eq!(
        mc.scenes[&page].chapter.title,
        mc.scenes["writer"].chapter.title
    );
    let mut takes = |size: [i32; 2]| {
        mc.event(Event::SurfaceChanged {
            surface: "s2".into(),
            app_id: None,
            title: None,
            size: Some(size),
            decoration: None,
            parent: None,
        })
        .unwrap();
        mc.window_box(&page).unwrap()
    };
    let [x, y, w, h] = takes([400, 200]);
    let middle = [x + (w - 400.0) / 2.0, y + (h - 200.0) / 2.0].map(f64::round);
    let model = core.model();
    let at = (model.lock().unwrap().scene.node("s2")).map(|n| n.props.transform);
    assert_eq!(at, Some(crate::translate(middle[0], middle[1])));
    takes([2000, 200]);
    assert_ne!(size(&said), "null", "a larger one fills the page");
}
