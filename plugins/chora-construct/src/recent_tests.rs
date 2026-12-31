use chora_kit::{
    runtime::Plugin,
    testing::{FakeCore, created, focus_changed, surface},
};
use chora_scene::Event;

use super::Recent;
use crate::{Construct, lifecycle::tests::flavor, screens::tests::settle};

fn open() -> Vec<String> {
    ["one", "two", "three"].map(String::from).to_vec()
}

fn used(order: &[&str]) -> Recent {
    let mut recent = Recent::default();
    for surface in order {
        recent.noted(surface);
    }
    recent
}

/// With Alt held each Tab goes one window further, whatever got the
/// keyboard on the way, and round at the end.
#[test]
fn with_alt_held_each_tab_goes_one_further() {
    let mut recent = used(&["one", "two", "three"]);
    for wanted in ["two", "one", "three"] {
        assert_eq!(recent.step(&open(), Some("three"), 1).unwrap(), wanted);
        recent.noted(wanted);
    }
    assert_eq!(recent.step(&open(), None, -1).unwrap(), "one");
    recent.settle();
    assert_eq!(recent.order, ["one", "three", "two"]);
}

/// Stood back, the first Tab goes to the window just left, and a window
/// that never had the keyboard comes last.
#[test]
fn from_the_room_the_first_tab_goes_to_the_latest() {
    let mut recent = used(&["two", "one"]);
    assert_eq!(recent.step(&open(), None, 1).unwrap(), "one");
    recent.settle();
    assert_eq!(recent.step(&open(), None, -1).unwrap(), "three");
}

/// A window that closed is no choice, and no window is none.
#[test]
fn a_closed_window_is_no_choice() {
    let mut recent = used(&["one", "gone", "two"]);
    assert_eq!(recent.step(&open(), Some("two"), 1).unwrap(), "one");
    assert_eq!(used(&["gone"]).step(&[], None, 1), None);
}

/// Three windows, each used once: `s3` is the one that the person is in,
/// `s1` the one used before.
fn three(core: &FakeCore, tag: &str) -> Construct {
    let mut construct = flavor(core, tag);
    for id in ["s1", "s2", "s3"] {
        surface(&core.model(), id);
        construct.event(created(id, None)).unwrap();
    }
    for i in [1, 0, 2] {
        enters(&mut construct, i);
    }
    construct
}

fn enters(construct: &mut Construct, i: usize) {
    construct.fly_in(i).unwrap();
    let id = construct.panes[i].source.clone();
    construct.event(focus_changed(Some(&id))).unwrap();
    settle(construct);
}

fn closes(construct: &mut Construct, id: &str) {
    construct.event(focus_changed(None)).unwrap();
    let surface = id.to_owned();
    construct
        .event(Event::SurfaceDestroyed { surface })
        .unwrap();
}

/// The person goes on in the window used before the one that closed, and
/// what they type lands there: the walk gets no key between the two.
#[test]
fn a_close_goes_on_in_the_window_used_before() {
    let core = FakeCore::start();
    let mut construct = three(&core, "back");
    let stood = construct.stand();
    for next in ["s1", "s2"] {
        let gone = construct.inside().unwrap();
        let walk = format!(r#""focus_node":{{"node":"{}"}}"#, crate::LOOK);
        let walks =
            core.record(move |_, params| (params.to_string().contains(&walk)).then(String::new));
        closes(&mut construct, &gone);
        assert_eq!(construct.inside().as_deref(), Some(next));
        assert!(walks.lock().unwrap().is_empty(), "a key walked");
        construct.event(focus_changed(Some(next))).unwrap();
        settle(&mut construct);
    }
    assert_eq!(construct.stand(), stood, "Escape goes back as before");
    closes(&mut construct, "s2");
    assert!(!construct.in_pane(), "no window is left");
}

/// The person walked out of the window, types into the chat, looks at a
/// list, or a helper closed the window: nobody goes anywhere.
#[test]
fn a_close_moves_nobody_who_is_not_in_the_window() {
    for how in ["walked", "chat", "list", "helper"] {
        let core = FakeCore::start();
        let mut construct = three(&core, &format!("back-{how}"));
        match how {
            "walked" => {
                construct.fly_out().unwrap();
                settle(&mut construct);
            }
            "chat" => construct.chat_types = true,
            "list" => construct.open_list().unwrap(),
            _ => {
                let args = serde_json::json!({});
                construct.requested("s3", "close", &args).unwrap();
            }
        }
        closes(&mut construct, "s3");
        assert!(!construct.in_pane(), "{how}");
    }
}
