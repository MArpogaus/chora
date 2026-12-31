//! Tests of the order of a page and the regions, on the fake core.

use chora_kit::{
    runtime::Plugin as _,
    testing::{FakeCore, created, surface},
};
use chora_scene::{Command, Event, InputMode};

use crate::{Mc, NAME, region::Region, scene_id, testing, wheel_id};

/// Whether a page stands over the regions, and whether its ground passes
/// the pointer on.
fn over(core: &FakeCore, page: &str) -> (bool, bool) {
    let model = core.model();
    let model = model.lock().unwrap();
    let order = &model.scene.node(NAME).unwrap().children;
    let at = |id: &str| order.iter().position(|child| child == id).unwrap();
    let wheel = model.scene.node(&wheel_id(page)).unwrap();
    let passes = wheel.props.input == InputMode::Pass;
    (at(&scene_id(page)) > at("mc-regions"), passes)
}

fn takes(mc: &mut Mc, size: [i32; 2]) {
    mc.event(Event::SurfaceChanged {
        surface: "s1".into(),
        app_id: None,
        title: None,
        size: Some(size),
        decoration: None,
        parent: None,
        fixed: false,
    })
    .unwrap();
}

/// A click on a line of a menu that reached over the column hid the column,
/// and one over the footer turned the page: both lay over the menu.
#[test]
fn a_program_that_keeps_to_its_box_stands_over_the_regions() {
    let core = FakeCore::start().selecting();
    let mut mc = testing::mc_on(&core, "over", [1280, 800]);
    mc.show("agenda", true).unwrap();
    assert_eq!(over(&core, "agenda"), (false, false));
    surface(&core.model(), "s1");
    mc.event(created("s1", None)).unwrap();
    assert_eq!(over(&core, "probe"), (false, false), "it has no size yet");
    let place = crate::region::place("s1", mc.window_box("probe").unwrap(), Vec::new());
    let [
        _,
        Command::Configure {
            size: Some(size), ..
        },
    ] = place
    else {
        unreachable!("a place has a size")
    };
    takes(&mut mc, size);
    assert_eq!(over(&core, "probe"), (true, true));
    takes(&mut mc, [size[0] + 200, size[1]]);
    assert_eq!(over(&core, "probe"), (false, false), "it hides no door");
    takes(&mut mc, size);
    mc.build().unwrap();
    assert_eq!(over(&core, "probe"), (true, true), "after a build");
    mc.show("agenda", true).unwrap();
    mc.show("probe", true).unwrap();
    assert_eq!(over(&core, "probe"), (true, true));
    mc.toggle(Region::Right, Some(false), true).unwrap();
    takes(&mut mc, [size[0] + 100, size[1]]);
    assert_eq!(over(&core, "probe"), (true, true), "its box is wider now");
    mc.toggle(Region::Right, Some(true), true).unwrap();
    assert_eq!(over(&core, "probe"), (false, false), "until it is narrow");
}
