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
            parent: Some("s1".into()),
            fixed: false,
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

/// The desktop portal names the window that asks after the first commit of
/// its dialog, so the dialog filled a page of its own. A program that shows
/// already stays one, and a dialog whose parent goes becomes one.
#[test]
fn a_dialog_that_names_its_parent_late_is_one() {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "late", [1280, 800]);
    for (id, app) in [("s1", "writer"), ("s2", "portal"), ("s3", "mail")] {
        surface(&core.model(), id);
        mc.event(created_by(id, app, None, None)).unwrap();
    }
    let said = core.record(|_, params| {
        let commands = params["commands"].as_array()?;
        let mut told = commands.iter().filter_map(|c| c.get("configure"));
        let dialog = told.rfind(|c| c["surface"] != "s3" || c["size"].is_null())?;
        Some(format!(
            "{} {}",
            dialog["surface"],
            dialog["size"].is_null()
        ))
    });
    let mut told = |surface: &str, size, parent: Option<&str>| {
        said.lock().unwrap().clear();
        mc.event(Event::SurfaceChanged {
            surface: surface.into(),
            app_id: None,
            title: None,
            size,
            decoration: None,
            parent: parent.map(Into::into),
            fixed: false,
        })
        .unwrap();
        said.lock().unwrap().last().cloned()
    };
    let own = |chooses: bool| Some(format!("\"s2\" {chooses}"));
    let shown = Some([400, 200]);
    assert_eq!(told("s2", Some([0, 0]), Some("s1")), own(true));
    assert_eq!(told("s3", shown, Some("s1")), None, "it shows already");
    assert_eq!(told("s2", shown, None), own(false), "the parent went");
    let title = |name: &str| mc.scenes[name].chapter.title.clone();
    assert_eq!(title("portal"), title("writer"));
}

/// The question of the letter stood at the far end of the list, page 11
/// with another program beside it, while the letter was page 7. It stands
/// behind the letter with its number, a second one behind the first, and
/// the other pages keep their numbers. As it closes, the letter shows, also
/// to a person who came from another page.
#[test]
fn the_page_of_a_dialog_stands_beside_the_page_of_its_program() {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "beside", [1280, 800]);
    let own = mc.order().len();
    for (id, app) in [("s1", "writer"), ("s2", "browser")] {
        surface(&core.model(), id);
        mc.event(created_by(id, app, None, None)).unwrap();
    }
    let numbers = |mc: &crate::Mc| {
        let order = mc.order();
        let of = |page: &String| (mc.windows[page].clone(), mc.number(page));
        order.iter().skip(own).map(of).collect::<Vec<_>>()
    };
    let [letter, browser] = [own + 1, own + 2].map(|n| n.to_string());
    let told = |id: &str, number: &str| (id.to_owned(), number.to_owned());
    for (id, parent) in [("save", "s1"), ("replace", "save")] {
        surface(&core.model(), id);
        mc.event(created_child(id, parent)).unwrap();
    }
    let all = [
        told("s1", &letter),
        told("save", &letter),
        told("replace", &letter),
        told("s2", &browser),
    ];
    assert_eq!(numbers(&mc), all);
    let shows = |mc: &crate::Mc| mc.windows[mc.current.as_ref().unwrap()].clone();
    let closes = |mc: &mut crate::Mc, id: &str| {
        mc.event(Event::SurfaceDestroyed { surface: id.into() })
            .unwrap();
    };
    closes(&mut mc, "replace");
    assert_eq!(shows(&mc), "save", "in their order");
    mc.show("browser", true).unwrap();
    let page = mc.order()[own + 1].clone();
    mc.show(&page, true).unwrap();
    mc.turn(crate::config::Look::PreviousScene);
    assert_eq!(shows(&mc), "s1", "the page before it is the letter");
    mc.show("browser", true).unwrap();
    mc.show(&page, true).unwrap();
    closes(&mut mc, "save");
    assert_eq!(shows(&mc), "s1", "back to the letter");
    assert_eq!(numbers(&mc), [told("s1", &letter), told("s2", &browser)]);
}
