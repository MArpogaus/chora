use smithay::output::Scale;

use smithay::{
    backend::input::{InputTime, KeyState},
    input::keyboard::Keycode,
    wayland::session_lock::SessionLockHandler,
};

use chora_scene::ipc::RpcError;
use serde_json::{Value, json};

use crate::testing::{
    Client, Core,
    wayland::{Popup, Toplevel, Wayland},
};

/// What `client` learned of the lock since the last call.
fn told(client: &mut Client, core: &mut Core) -> Vec<Value> {
    let events = client.events_now(core).into_iter();
    events.map(|e| e["params"]["locked"].clone()).collect()
}

fn subscribe(core: &mut Core, client: &mut Client) {
    client.ok(
        core,
        "events.subscribe",
        json!({"events": ["session.lock"]}),
    );
}

/// The voice agent took a spoken yes at a locked screen: no client could
/// learn of the lock. The event comes when the lock takes hold, before
/// the frames that confirm it, and a lock program that dies unlocks
/// nothing.
#[test]
fn a_client_learns_of_the_lock_and_of_its_end() {
    let mut core = Core::new();
    core.add_output("HDMI-1", (800, 600));
    let mut voice = core.named("voice");
    subscribe(&mut core, &mut voice);
    let read = |voice: &mut Client, core: &mut Core| {
        voice.ok(core, "session.state", Value::Null)["locked"].clone()
    };
    assert_eq!(read(&mut voice, &mut core), false);
    let mut locker = Wayland::connect(&mut core);
    let _lock = locker.lock(&mut core);
    assert!(!locker.locked(), "no frame confirmed the lock yet");
    assert_eq!(told(&mut voice, &mut core), [true]);
    drop(locker);
    let mut second = Wayland::connect(&mut core);
    let _lock = second.lock(&mut core);
    assert_eq!(told(&mut voice, &mut core), [] as [bool; 0], "still locked");
    assert_eq!(read(&mut voice, &mut core), true);
    SessionLockHandler::unlock(&mut core.state);
    assert_eq!(told(&mut voice, &mut core), [false]);
    assert_eq!(read(&mut voice, &mut core), false);
}

/// The lock tells when the person is away.
#[test]
fn a_confined_client_does_not_learn_of_the_lock() {
    let mut core = Core::new();
    let mut agent = core.connect();
    let hello = json!({"name": "agent", "confined": true});
    agent.ok(&mut core, "hello", hello);
    subscribe(&mut core, &mut agent);
    let _lock = Wayland::connect(&mut core).lock(&mut core);
    assert_eq!(told(&mut agent, &mut core), [] as [bool; 0]);
    let (refused, _) = agent.fails(&mut core, "session.state", Value::Null);
    assert_eq!(refused, RpcError::CLIENT_SOCKET_RULE);
}

/// Gives the keyboard to a window and presses a key in it: the serial
/// of the release, as a menu key sends it.
fn key_in(core: &mut Core, wm: &mut Client, wayland: &mut Wayland, window: &str) -> u32 {
    let focus = json!({"commands": [
        {"attach": {"surface": window, "parent": "root"}},
        {"focus": {"surface": window}},
    ]});
    wm.ok(core, "scene.apply", focus);
    for state in [KeyState::Pressed, KeyState::Released] {
        let f10 = Keycode::new(76);
        crate::input::key(&mut core.state, f10, state, InputTime::now(), false);
    }
    wayland.roundtrip(core);
    *wayland.key_serials().last().expect("a key in the window")
}

/// Opens a menu by key in the first window, with a client that keeps
/// it open when it loses the keyboard.
fn open_menu() -> (Core, Client, Wayland, Toplevel, Popup) {
    let mut core = Core::new();
    core.add_output("HDMI-1", (800, 600));
    let mut wm = core.named("wm");
    let mut files = Wayland::connect(&mut core);
    let window = files.toplevel(&mut core, "files");
    let serial = key_in(&mut core, &mut wm, &mut files, "s1");
    let menu = files.popup(&mut core, &window, serial);
    assert!(!files.popup_done(&menu), "the menu is open");
    (core, wm, files, window, menu)
}

/// Opens a menu by key in a new window of another program, which must
/// live on: a menu that another program left open is none of its
/// faults.
fn assert_editor_opens_a_menu(core: &mut Core, wm: &mut Client) {
    let mut editor = Wayland::connect(core);
    let window = editor.toplevel(core, "editor");
    let serial = key_in(core, wm, &mut editor, "s2");
    let menu = editor.popup(core, &window, serial);
    assert!(!editor.closed(core), "the core killed the editor");
    assert!(!editor.popup_done(&menu), "the menu of the editor is open");
}

/// A menu that is open when the session locks is closed, not only
/// parted from the keyboard: else the next menu of another program
/// is no child of the topmost popup, a protocol error that ends that
/// program with its unsaved work.
#[test]
fn a_lock_closes_an_open_menu_and_the_next_program_with_a_menu_lives() {
    let (mut core, mut wm, mut files, _window, menu) = open_menu();
    let mut locker = Wayland::connect(&mut core);
    let _lock = locker.lock(&mut core);
    files.roundtrip(&mut core);
    assert!(files.popup_done(&menu), "the lock closes the menu");
    SessionLockHandler::unlock(&mut core.state);
    assert_editor_opens_a_menu(&mut core, &mut wm);
}

/// A launcher ends the menu in the same way.
#[test]
fn a_launcher_closes_an_open_menu_and_the_next_program_with_a_menu_lives() {
    let (mut core, mut wm, mut files, _window, menu) = open_menu();
    let mut fuzzel = Wayland::connect(&mut core);
    let launcher = fuzzel.launcher(&mut core);
    files.roundtrip(&mut core);
    assert!(files.popup_done(&menu), "the launcher closes the menu");
    fuzzel.destroy_layer(&mut core, &launcher);
    assert_editor_opens_a_menu(&mut core, &mut wm);
}

/// Nobody at the lock screen ends or resets the session of the
/// person: the chords of the safety layer wait for the unlock.
#[test]
fn the_safety_chords_do_nothing_while_the_session_is_locked() {
    let mut core = Core::new();
    core.add_output("HDMI-1", (800, 600));
    let mut plugin = core.named("wm");
    let mut wayland = Wayland::connect(&mut core);
    let lock = wayland.lock(&mut core);
    wayland.lock_surface(&mut core, &lock);
    let offset = 8;
    for (key, state) in [
        (29, KeyState::Pressed),
        (56, KeyState::Pressed),
        (1, KeyState::Pressed),
        (1, KeyState::Released),
    ] {
        let key = Keycode::new(key + offset);
        crate::input::key(&mut core.state, key, state, InputTime::now(), false);
    }
    assert!(
        !plugin.closed(&mut core),
        "the reset ran at the lock screen"
    );
}

#[test]
fn a_lock_surface_follows_its_output_and_gets_the_pointer_at_once() {
    let mut core = Core::new();
    let output = core.add_output("HDMI-1", (800, 600));
    let mut wayland = Wayland::connect(&mut core);
    let lock = wayland.lock(&mut core);
    let surface = wayland.lock_surface(&mut core, &lock);
    assert_eq!(wayland.lock_configures(&surface).size, (800, 600));
    let pointer = core.state.seat.get_pointer().expect("a pointer");
    assert_eq!(
        pointer.current_focus().as_ref(),
        core.state.lock_focus().as_ref()
    );
    assert!(pointer.current_focus().is_some());
    output.change_current_state(None, None, Some(Scale::Fractional(2.0)), None);
    core.state.output_changed();
    wayland.roundtrip(&mut core);
    assert_eq!(wayland.lock_configures(&surface).size, (400, 300));
}
