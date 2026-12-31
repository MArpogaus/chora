//! Who may be the parent of whom over `xdg-foreign`.

use std::{sync::mpsc, time::Duration};

use smithay::reexports::wayland_server::Resource;

use crate::testing::{Core, wayland::Wayland};

/// Runs a test on a thread of its own, since a core that waits for itself
/// never comes back.
fn within_ten_seconds(test: impl FnOnce() + Send + 'static) {
    let (done, over) = mpsc::channel();
    std::thread::spawn(move || {
        test();
        let _ = done.send(());
    });
    over.recv_timeout(Duration::from_secs(10))
        .expect("the core answers");
}

/// The surface node of the parent of a window.
fn parent_of(core: &Core, window: &str) -> Option<String> {
    let toplevel = core.state.windows[window].toplevel()?;
    let parent = toplevel.parent().filter(Resource::is_alive)?;
    core.state.surface_id(&parent)
}

/// One program must not end the session of all: a window that it puts
/// above itself is an error of that program.
#[test]
fn a_window_that_is_its_own_parent_ends_only_its_program() {
    within_ten_seconds(|| {
        let mut core = Core::new();
        let mut bad = Wayland::connect(&mut core);
        let mut good = Wayland::connect(&mut core);
        let window = bad.toplevel(&mut core, "bad");
        let handle = bad.export(&mut core, &window);
        bad.adopt(&handle, &window);
        assert!(bad.closed(&mut core), "an error of the program");
        good.toplevel(&mut core, "good");
    });
}

#[test]
fn a_ring_of_two_windows_ends_only_its_program() {
    within_ten_seconds(|| {
        let mut core = Core::new();
        let mut bad = Wayland::connect(&mut core);
        let mut good = Wayland::connect(&mut core);
        let first = bad.toplevel(&mut core, "first");
        let second = good.toplevel(&mut core, "second");
        let of_first = bad.export(&mut core, &first);
        let of_second = good.export(&mut core, &second);
        good.adopt(&of_first, &second);
        good.roundtrip(&mut core);
        assert_eq!(parent_of(&core, "s2").as_deref(), Some("s1"));
        bad.adopt(&of_second, &first);
        assert!(bad.closed(&mut core), "an error of the program");
        good.roundtrip(&mut core);
        assert_eq!(parent_of(&core, "s2"), None);
    });
}

/// The program or the portal goes, and the dialog has no parent any more.
#[test]
fn the_end_of_an_export_or_of_an_import_takes_the_parent_back() {
    for the_export in [true, false] {
        let mut core = Core::new();
        let mut app = Wayland::connect(&mut core);
        let mut portal = Wayland::connect(&mut core);
        let window = app.toplevel(&mut core, "app");
        let dialog = portal.toplevel(&mut core, "dialog");
        let handle = app.export(&mut core, &window);
        let import = portal.adopt(&handle, &dialog);
        portal.roundtrip(&mut core);
        assert_eq!(parent_of(&core, "s2").as_deref(), Some("s1"));
        if the_export {
            app.unexport(&mut core);
        } else {
            import.destroy();
            portal.roundtrip(&mut core);
        }
        assert_eq!(parent_of(&core, "s2"), None, "the export {the_export}");
    }
}

/// The parents of a window that `surface.changed` told, in order.
fn told(wm: &mut crate::testing::Client, core: &mut Core) -> Vec<Option<String>> {
    (wm.events_now(core).iter())
        .map(|event| &event["params"])
        .filter(|event| event["event"] == "surface.changed" && event["surface"] == "s2")
        .map(|event| event["parent"].as_str().map(String::from))
        .collect()
}

/// The desktop portal names the window that asks after the first commit of
/// its dialog, when the looks know the dialog already. They hear of it, as
/// of a parent that `xdg_toplevel` sets later, and of its end.
#[test]
fn the_looks_hear_of_a_parent_that_comes_or_goes_later() {
    let mut core = Core::new();
    let mut wm = core.named("wm");
    wm.ok(
        &mut core,
        "events.subscribe",
        serde_json::json!({"events": []}),
    );
    let mut app = Wayland::connect(&mut core);
    let mut portal = Wayland::connect(&mut core);
    let window = app.toplevel(&mut core, "app");
    let dialog = portal.toplevel(&mut core, "dialog");
    wm.events_now(&mut core);
    let handle = app.export(&mut core, &window);
    portal.adopt(&handle, &dialog);
    portal.roundtrip(&mut core);
    assert_eq!(told(&mut wm, &mut core), [Some("s1".into())]);
    app.unexport(&mut core);
    assert_eq!(told(&mut wm, &mut core), [None]);
    let other = portal.toplevel(&mut core, "other");
    portal.reparent(&mut core, &dialog, Some(&other));
    assert_eq!(told(&mut wm, &mut core), [Some("s3".into())]);
}
