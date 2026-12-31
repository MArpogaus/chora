//! Unit tests of the dialogs, on a fake core.

use super::*;
use crate::lifecycle::tests::flavor;
use chora_kit::{
    runtime::Plugin,
    testing::{FakeCore, created, created_child, focus_changed, surface},
};
use chora_scene::Event;

/// Two windows, and the first one, `s1`, fills the view.
fn full_view(tag: &str) -> (Construct, FakeCore) {
    let core = FakeCore::start();
    let mut construct = flavor(&core, tag);
    for id in ["s1", "s2"] {
        surface(&core.model(), id);
        construct.event(created(id, None)).unwrap();
    }
    construct.panes[0].at = [0.0, 560.0];
    let whole = [construct.lens.w, construct.lens.h];
    assert_eq!(construct.in_view(whole, false), None, "the view is full");
    (construct, core)
}

fn opens(construct: &mut Construct, core: &FakeCore, id: &str, parent: &str) -> String {
    surface(&core.model(), id);
    let said = core.record(|_, params| Some(params.to_string()));
    construct.event(created_child(id, parent)).unwrap();
    let said = said.lock().unwrap();
    said.join("\n")
}

/// "Save changes?" after Super+x in a full view got no pane, and the program
/// waited for ever. It stands before its window, chooses its size and has
/// the camera, also when the close came from the walk; after it the person
/// is in the program.
#[test]
fn a_dialog_stands_before_its_window_in_a_full_view() {
    let (mut construct, core) = full_view("dialog-full");
    let said = opens(&mut construct, &core, "s4", "s1");
    let asked = r#""configure":{"size":null,"states":[],"surface":"s4"}"#;
    assert!(said.contains(asked), "{said}");
    assert_eq!(construct.inside().as_deref(), Some("s4"));
    let (window, dialog) = (&construct.panes[0], &construct.panes[2]);
    assert_eq!(dialog.yaw, window.yaw);
    let near = |p: &crate::Pane| crate::space::depth(&crate::Pose::default(), p.at);
    assert!(near(dialog) < near(window));
    let surface = "s4".to_owned();
    construct
        .event(Event::SurfaceDestroyed { surface })
        .unwrap();
    assert_eq!(construct.inside().as_deref(), Some("s1"));
}

/// A dialog of a program that the person is not in takes them out of
/// nothing, and shows all the same.
#[test]
fn a_dialog_of_another_program_leaves_the_person_where_they_are() {
    let (mut construct, core) = full_view("dialog-other");
    construct.fly_in(1).unwrap();
    opens(&mut construct, &core, "s4", "s1");
    assert_eq!(construct.inside().as_deref(), Some("s2"));
    assert!(construct.panes.iter().any(|p| p.window() == Some("s4")));
}

/// The dialog of GTK for a file name chose 983 pixels on a screen of 800,
/// with the field for the name above the edge: it gets the screen at most.
#[test]
fn a_dialog_is_no_larger_than_the_screen() {
    let (mut construct, core) = full_view("dialog-tall");
    opens(&mut construct, &core, "s4", "s1");
    let whole = [construct.lens.w, construct.lens.h];
    let [w, h] = [whole[0] - 80.0, whole[1]];
    construct.resize("s4", [w, h - 40.0]).unwrap();
    assert_eq!(construct.panes[2].size, [w, h - 40.0], "its own size");
    let said = core.record(|_, params| Some(params.to_string()));
    construct.resize("s4", [w, h + 183.0]).unwrap();
    let asked = format!(r#""size":[{w},{h}],"states":["maximized""#);
    let said = said.lock().unwrap().join("\n");
    assert!(said.contains(&asked), "{said}");
    assert_eq!(construct.panes[2].size, [w, h]);
}

/// The person types into a window of another window manager, into a pressed
/// window of another program or into the chat: the dialog takes no keys.
#[test]
fn a_dialog_takes_no_keys_from_a_foreign_window_or_the_chat() {
    for (typed, chat) in [("x1", false), ("s2", false), ("s1", true)] {
        let (mut construct, core) = full_view(&format!("dialog-keys-{typed}"));
        construct.event(focus_changed(Some(typed))).unwrap();
        construct.walk_keys = false;
        construct.chat_types = chat;
        opens(&mut construct, &core, "s4", "s1");
        assert_eq!(construct.inside(), None, "{typed}");
        let given = core.model().lock().unwrap().focuses.clone();
        assert!(!given.contains(&Some("s4".into())), "{typed}: {given:?}");
    }
}

/// A dialog that takes a seat fills it, as every window there does.
#[test]
fn a_dialog_that_gets_a_size_is_asked_for_it() {
    let (mut construct, core) = full_view("dialog-seat");
    opens(&mut construct, &core, "s4", "s1");
    let said = core.record(|_, params| Some(params.to_string()));
    let to = (construct.panes[2].at, 0.0);
    construct.glide_sized(2, to, [500.0, 400.0]).unwrap();
    let said = said.lock().unwrap().join("\n");
    assert!(
        said.contains(r#""size":[500,400],"states":["maximized""#),
        "{said}"
    );
}

/// A link that the person clicks in a terminal opens a tab in the browser
/// of another pane, and nothing showed it. The camera flies there, but not
/// for a program that comes by itself, from a list or with a pane in the
/// hand.
#[test]
fn a_clicked_link_flies_to_the_browser() {
    for (asked, list, holds, goes) in [
        (true, false, false, true),
        (false, false, false, false),
        (true, true, false, false),
        (true, false, true, false),
    ] {
        let tag = format!("link-{asked}-{list}-{holds}");
        let (mut construct, _core) = full_view(&tag);
        construct.fly_in(1).unwrap();
        construct.help = list;
        if holds {
            let pane = &construct.panes[0];
            construct.moving = Some(crate::Moving::starting(
                &pane.name, [0.0; 2], pane.at, pane.yaw,
            ));
        }
        construct
            .event(Event::SurfaceRequested {
                surface: "s1".into(),
                request: chora_scene::SurfaceRequest::Activate,
                output: None,
                asked,
            })
            .unwrap();
        let there = if goes { "s1" } else { "s2" };
        assert_eq!(construct.inside().as_deref(), Some(there), "{tag}");
    }
}

/// A program activates its window with the click that the person types in it
/// with, where its pane stands in the walk: they stay in the walk.
#[test]
fn a_window_that_the_person_types_into_takes_no_camera() {
    let (mut construct, _core) = full_view("link-typed");
    construct.event(focus_changed(Some("s1"))).unwrap();
    construct.walk_keys = false;
    assert_eq!(construct.typed_into(), Some(0));
    construct.asked_for("s1").unwrap();
    assert_eq!(construct.inside(), None);
}
