//! What a token of `xdg-activation` allows, and who stands behind it.

use std::time::Duration;

use serde_json::json;
use smithay::{
    backend::input::{ButtonState, InputTime, KeyState},
    input::keyboard::Keycode,
};

use super::*;
use crate::testing::{
    Client, Core,
    wayland::{Toplevel, Wayland},
};

/// A person who types in the editor `s1`, while a chat has the window
/// `s2`, and the window manager that hears what the chat asks for.
struct Typing {
    core: Core,
    wm: Client,
    editor: Wayland,
    chat: Wayland,
    window: Toplevel,
}

impl Typing {
    fn new() -> Self {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut editor = Wayland::connect(&mut core);
        let _ = editor.toplevel(&mut core, "editor");
        let mut chat = Wayland::connect(&mut core);
        let window = chat.toplevel(&mut core, "chat");
        let mut wm = core.named("wm");
        let commands = json!({"commands": [
            {"attach": {"surface": "s1", "parent": "root"}},
            {"attach": {"surface": "s2", "parent": "root"}},
            {"focus": {"surface": "s1"}},
        ]});
        wm.ok(&mut core, "scene.apply", commands);
        wm.ok(&mut core, "events.subscribe", json!({"events": []}));
        Self {
            core,
            wm,
            editor,
            chat,
            window,
        }
    }

    fn key(&mut self, code: u32, state: KeyState) {
        let key = Keycode::new(code);
        crate::input::key(&mut self.core.state, key, state, InputTime::now(), false);
    }

    /// The token of a start of the window manager.
    fn start(&mut self) -> String {
        let start = (self.wm).ok(&mut self.core, "activation.token", json!({}));
        start["token"].as_str().expect("a token").to_owned()
    }

    /// The token of a start that the person made with a key of the look.
    fn start_by_key(&mut self) -> String {
        let binding = json!({"binding": "Alt+y"});
        self.wm.ok(&mut self.core, "input.grab", binding);
        for (code, state) in [
            (64, KeyState::Pressed),
            (29, KeyState::Pressed),
            (29, KeyState::Released),
            (64, KeyState::Released),
        ] {
            self.key(code, state);
        }
        self.start()
    }

    /// Types a letter in the editor: the serials of its press and its
    /// release.
    fn letter(&mut self) -> [u32; 2] {
        for state in [KeyState::Pressed, KeyState::Released] {
            self.key(38, state);
        }
        self.editor.roundtrip(&mut self.core);
        *self.editor.key_serials().last_chunk().expect("a letter")
    }

    /// Whether the window manager hears that the person asked for the
    /// window of the chat, which activates it with a token.
    fn asked(&mut self, token: &str) -> bool {
        self.chat.activate(&mut self.core, &self.window, token);
        let events = self.wm.events_now(&mut self.core);
        let request = (events.iter())
            .map(|event| &event["params"])
            .find(|params| params["event"] == "surface.requested")
            .expect("the request of the chat");
        assert_eq!(request["request"], "activate");
        request["asked"] == true
    }
}

/// A chat gets a message and activates its window while the person
/// types in the editor. No serial, or a guessed one, makes it a wish
/// of the person.
#[test]
fn a_window_that_activates_itself_is_not_asked_for() {
    let mut typing = Typing::new();
    let [press, _] = typing.letter();
    for serial in [None, Some(press)] {
        let token = typing.chat.mint(&mut typing.core, serial);
        assert!(!typing.asked(&token), "{serial:?}");
    }
}

/// A link in the editor opens in the program that runs already: the
/// editor hands over a token with the serial of the press or of the
/// release. It counts until the person types on.
#[test]
fn the_token_of_a_press_asks_until_the_person_types_on() {
    for which in [0, 1] {
        let mut typing = Typing::new();
        let serial = typing.letter()[which];
        let token = typing.editor.mint(&mut typing.core, Some(serial));
        assert!(typing.asked(&token), "serial {which}");
        let token = typing.editor.mint(&mut typing.core, Some(serial));
        typing.letter();
        assert!(!typing.asked(&token), "serial {which}, typed on");
    }
}

/// The person starts a program that runs already with a key of the look.
/// It activates its window with the token of the start, or loses that
/// token and takes one of its own. It counts until the person types on.
#[test]
fn the_start_of_a_running_program_asks_until_the_person_types_on() {
    for keeps in [true, false] {
        for types_on in [false, true] {
            let mut typing = Typing::new();
            let mut token = typing.start_by_key();
            if !keeps {
                token = typing.chat.mint(&mut typing.core, None);
            }
            if types_on {
                typing.letter();
            }
            assert_eq!(typing.asked(&token), !types_on, "keeps {keeps}");
        }
    }
}

/// A program that takes longer than a moment, as a cold first start does,
/// still shows its look which start it is: the place of the start and its
/// message hang on the token. It answers no press any more, so it takes no
/// keyboard. The token of a program that never opens a window goes.
#[test]
fn the_window_of_a_slow_program_has_the_token_of_its_start() {
    let mut typing = Typing::new();
    typing.core.state.time.stop();
    typing.letter();
    let token = typing.start();
    let never = typing.start();
    typing.core.state.time.advance(Duration::from_secs(60));
    typing.core.state.expire();
    let _window = (typing.chat).activated_toplevel(&mut typing.core, "slow", &token, false);
    let events = typing.wm.events_now(&mut typing.core);
    let created = (events.iter().map(|event| &event["params"]))
        .find(|params| params["event"] == "surface.created")
        .expect("the window of the program");
    assert_eq!(created["token"], token);
    assert!(created["asked"] != true, "it answers no press");
    assert!(!typing.asked(&never), "nor does a window that shows");
    let unused = typing.start();
    typing
        .core
        .state
        .time
        .advance(MAX_START_AGE + Duration::from_secs(1));
    typing.core.state.expire();
    let mut kept = typing.core.state.activation_state.tokens();
    assert!(kept.all(|(token, _)| token.as_str() != unused));
}

/// The person starts a program that needs a while and waits for it: its
/// window is asked for as long as they press nothing, up to
/// [`MAX_START_AGE`], and never behind the lock.
#[test]
fn the_window_of_a_slow_start_is_asked_for_until_the_person_types_on() {
    for (seconds, types_on, asked) in [
        (12, false, true),
        (12, true, false),
        (299, false, true),
        (360, false, false),
    ] {
        let mut typing = Typing::new();
        typing.core.state.time.stop();
        let token = typing.start_by_key();
        if types_on {
            typing.letter();
        }
        let wait = Duration::from_secs(seconds);
        typing.core.state.time.advance(wait);
        let _window = (typing.chat).activated_toplevel(&mut typing.core, "slow", &token, false);
        let events = typing.wm.events_now(&mut typing.core);
        let created = (events.iter().map(|event| &event["params"]))
            .find(|params| params["event"] == "surface.created")
            .expect("the window of the program");
        let is_asked = created["asked"] == true;
        assert_eq!(is_asked, asked, "{seconds} s, types on: {types_on}");
    }
    let mut typing = Typing::new();
    let token = typing.start_by_key();
    let mut locker = Wayland::connect(&mut typing.core);
    let _lock = locker.lock(&mut typing.core);
    let _window = (typing.chat).activated_toplevel(&mut typing.core, "slow", &token, false);
    let events = typing.wm.events_now(&mut typing.core);
    let created = (events.iter().map(|event| &event["params"]))
        .find(|params| params["event"] == "surface.created")
        .expect("the window behind the lock");
    assert!(created["asked"] != true, "behind the lock");
}

/// Each new window tells how long ago the person last pressed a key or a
/// button, whether it names a start or not; nothing before the first press,
/// after an injected one and behind the lock.
#[test]
fn a_new_window_tells_how_long_ago_the_last_press_was() {
    let mut typing = Typing::new();
    typing.core.state.time.stop();
    let mut locker = Wayland::connect(&mut typing.core);
    let mut lock = None;
    for (step, told) in [
        ("nothing", json!(null)),
        ("press", json!(580)),
        ("injected", json!(null)),
        ("press", json!(580)),
        ("lock", json!(null)),
    ] {
        match step {
            "press" => _ = typing.letter(),
            "injected" => {
                let key = Keycode::new(38);
                let state = &mut typing.core.state;
                crate::input::key(state, key, KeyState::Pressed, InputTime::now(), true);
            }
            "lock" => lock = Some(locker.lock(&mut typing.core)),
            _ => {}
        }
        typing.core.state.time.advance(Duration::from_millis(580));
        let _window = typing.chat.toplevel(&mut typing.core, step);
        let events = typing.wm.events_now(&mut typing.core);
        let created = (events.iter().map(|event| &event["params"]))
            .find(|params| params["event"] == "surface.created")
            .expect("the new window");
        assert_eq!(created["pressed_ms"], told, "{step}");
    }
    drop(lock);
}

/// A program that takes tokens in a loop fills no memory: the oldest go.
#[test]
fn only_the_last_unused_tokens_wait() {
    let mut typing = Typing::new();
    let first = typing.start();
    let last = (0..MAX_STARTS).map(|_| typing.start()).last();
    let mut kept = typing.core.state.activation_state.tokens();
    assert_eq!(kept.by_ref().count(), MAX_STARTS);
    let mut kept = typing.core.state.activation_state.tokens();
    assert!(kept.all(|(token, _)| token.as_str() != first));
    let mut kept = typing.core.state.activation_state.tokens();
    assert!(kept.any(|(token, _)| Some(token.as_str()) == last.as_deref()));
}

/// A script starts a program while the person pauses in a word: its token
/// lets no other program take the keyboard.
#[test]
fn a_start_that_no_person_made_asks_for_its_own_program_only() {
    let mut typing = Typing::new();
    typing.letter();
    let start = typing.start();
    let token = typing.chat.mint(&mut typing.core, None);
    assert!(!typing.asked(&token), "a chat meanwhile");
    assert!(typing.asked(&start), "the program itself");
}

/// A click on a notice of the chat, or on an icon of a tray: the chat
/// comes with a token of its own, until the person types on. A click into
/// a window is no command.
#[test]
fn a_click_on_a_notice_asks_until_the_person_types_on() {
    for (on_the_notice, types_on) in [(true, false), (true, true), (false, false)] {
        let mut typing = Typing::new();
        let create = json!({"commands": [{"create": {"id": "notice", "kind": "rect",
            "parent": "root", "props": {"size": [100, 100], "color": [1, 1, 1, 1]}}}]});
        typing.wm.ok(&mut typing.core, "scene.apply", create);
        let x = if on_the_notice { 50.0 } else { 500.0 };
        let state = &mut typing.core.state;
        crate::input::move_pointer(state, (x, 50.0).into(), InputTime::now());
        for button in [ButtonState::Pressed, ButtonState::Released] {
            crate::input::press_button(state, 0x110, button, InputTime::now(), false);
        }
        if types_on {
            typing.letter();
        }
        let token = typing.chat.mint(&mut typing.core, None);
        let asked = on_the_notice && !types_on;
        assert_eq!(typing.asked(&token), asked, "{on_the_notice} {types_on}");
    }
}

#[test]
fn a_taskbar_asks_for_the_person() {
    for (request, by_the_person) in [
        (SurfaceRequest::Activate, true),
        (SurfaceRequest::Close, false),
    ] {
        let event = requested("s1".into(), request, None);
        assert!(matches!(event, Event::SurfaceRequested { asked, .. } if asked == by_the_person));
    }
}

#[test]
fn a_client_socket_keeps_a_token_only_with_its_last_press_and_the_focus() {
    let named = ClientState {
        name: Some("agent".into()),
        ..ClientState::default()
    };
    named.last_press.store(7, Ordering::Relaxed);
    assert!(!token_allowed(&named, None, true, Some(7)));
    assert!(!token_allowed(&named, Some(6), true, Some(7)));
    assert!(
        !token_allowed(&named, Some(7), false, Some(7)),
        "without the focus"
    );
    assert!(
        !token_allowed(&named, Some(7), true, Some(6)),
        "an injected press"
    );
    assert!(!token_allowed(&named, Some(7), true, None), "no real press");
    assert!(token_allowed(&named, Some(7), true, Some(7)));
    named.last_press.store(0, Ordering::Relaxed);
    assert!(
        !token_allowed(&named, Some(0), true, Some(0)),
        "no press at all"
    );
    assert!(
        token_allowed(&ClientState::default(), None, false, None),
        "other clients"
    );
}

#[test]
fn a_token_used_late_or_without_the_focus_does_not_activate() {
    let fresh = std::time::Duration::from_secs(9);
    assert!(token_focused_and_fresh(true, fresh));
    assert!(!token_focused_and_fresh(false, fresh), "without the focus");
    assert!(
        !token_focused_and_fresh(true, std::time::Duration::from_secs(11)),
        "too old"
    );
}

/// A program can end, or destroy its surface, without a word about its
/// inhibitor. The screen must still lock when the person walks away.
#[test]
fn a_dead_surface_inhibits_no_idleness() {
    let mut core = Core::new();
    let mut player = Wayland::connect(&mut core);
    let video = player.toplevel(&mut core, "video");
    let advert = player.toplevel(&mut core, "advert");
    let _on_video = player.inhibit_idle(&mut core, &video.surface);
    let _on_advert = player.inhibit_idle(&mut core, &advert.surface);
    player.destroy(&mut core, &advert);
    assert!(core.state.idle_notifier_state.is_inhibited(), "the video");
    player.destroy(&mut core, &video);
    assert!(!core.state.idle_notifier_state.is_inhibited(), "no surface");

    let video = player.toplevel(&mut core, "video");
    let _on_video = player.inhibit_idle(&mut core, &video.surface);
    assert!(core.state.idle_notifier_state.is_inhibited(), "the video");
    drop(player);
    core.dispatch();
    core.dispatch();
    assert!(!core.state.idle_notifier_state.is_inhibited(), "no client");
}

/// A player names the screen for its full screen, before its window shows
/// or later. The look hears the name, and nothing when there is none.
#[test]
fn a_request_for_the_full_screen_names_the_output_of_the_client() {
    let mut core = Core::new();
    core.add_output("HDMI-1", (800, 600));
    let mut wm = core.named("wm");
    wm.ok(
        &mut core,
        "events.subscribe",
        json!({"events": ["surface.requested"]}),
    );
    let mut player = Wayland::connect(&mut core);
    player.roundtrip(&mut core);
    let window = player.full_screen_toplevel(&mut core, "player");
    let early = wm.events_now(&mut core);
    let early = early.last().expect("the request before the window");
    assert_eq!(early["params"]["output"], "HDMI-1", "{early}");
    for (named, output) in [(true, json!("HDMI-1")), (false, json!(null))] {
        player.asks_full_screen(&mut core, &window, named);
        let events = wm.events_now(&mut core);
        let last = events.last().expect("a request");
        assert_eq!(last["params"]["request"], "fullscreen");
        assert_eq!(last["params"]["output"], output, "{last}");
    }
    let mut taskbar = Wayland::connect(&mut core);
    taskbar.roundtrip(&mut core);
    taskbar.asks_full_screen_for_the_newest(&mut core);
    let events = wm.events_now(&mut core);
    let last = events.last().expect("the request of the taskbar");
    assert_eq!(last["params"]["output"], "HDMI-1", "{last}");
}

/// A program that activates its window behind the lock screen, with the
/// token of the last press: the person is not there.
#[test]
fn nobody_asks_for_a_window_behind_the_lock() {
    let mut typing = Typing::new();
    let [press, _] = typing.letter();
    let token = typing.editor.mint(&mut typing.core, Some(press));
    let mut locker = Wayland::connect(&mut typing.core);
    let _lock = locker.lock(&mut typing.core);
    assert!(!typing.asked(&token));
    locker.activates_the_newest(&mut typing.core);
    let events = typing.wm.events_now(&mut typing.core);
    let last = events.last().expect("the request of a taskbar");
    assert_eq!(last["params"]["request"], "activate");
    assert_ne!(last["params"]["asked"], true, "{last}");
}

/// The candidates of an input method stand under the text cursor and move
/// with it, above it where the output ends, and never past its edge.
#[test]
fn the_candidates_of_an_input_method_keep_clear_of_the_text_cursor() {
    use smithay::desktop::PopupManager;
    for inset in [0, 10] {
        let mut core = Core::new();
        core.add_output("HDMI-1", (800, 600));
        let mut app = crate::testing::wayland::Wayland::connect(&mut core);
        let window = app.toplevel(&mut core, "app");
        window.set_geometry((inset, inset, 400, 300));
        app.attach(&mut core, &window, (400 + inset, 300 + inset));
        let mut wm = core.named("wm");
        let show = serde_json::json!({"commands": [
            {"attach": {"surface": "s1", "parent": "root"}},
            {"update": {"id": "s1", "props": {"transform": {"translate": [300, 250]}}}},
            {"focus": {"surface": "s1"}},
        ]});
        wm.ok(&mut core, "scene.apply", show);
        app.enable_text_input(&mut core);
        let mut method = crate::testing::wayland::Wayland::connect(&mut core);
        let popup = method.input_popup(&mut core, (200, 100));
        let at = |core: &Core| {
            let window = core.state.windows["s1"].wl_surface().expect("a surface");
            let (popup, place) = PopupManager::popups_for_surface(&window)
                .next()
                .expect("the candidates");
            let place = place - popup.geometry().loc;
            [place.x, place.y]
        };
        let mut cursor = |core: &mut Core, x: i32, y: i32| {
            app.text_cursor_at(core, [x + inset, y + inset, 2, 16]);
        };
        cursor(&mut core, 10, 20);
        assert_eq!(at(&core), [10, 36], "under the cursor");
        cursor(&mut core, 30, 280);
        assert_eq!(at(&core), [30, 180], "above it at the lower edge");
        cursor(&mut core, 390, 20);
        assert_eq!(at(&core), [300, 36], "at the right edge");
        cursor(&mut core, 10, 220);
        assert_eq!(at(&core), [10, 236]);
        method.resize_input_popup(&mut core, &popup, (200, 180));
        assert_eq!(at(&core), [10, 40], "a longer list goes above");
    }
}

/// A file that the person opens in a file manager: the program that shows
/// it starts with the token of the double click, and its new window is one
/// that they asked for, until they type on. A start by a script while they
/// pause is not.
#[test]
fn a_new_window_is_asked_for_by_the_press_of_the_program_that_opens_it() {
    for (opened, types_on) in [(true, false), (true, true), (false, false)] {
        let mut typing = Typing::new();
        let [press, _] = typing.letter();
        let token = if opened {
            typing.editor.mint(&mut typing.core, Some(press))
        } else {
            typing.start()
        };
        if types_on {
            typing.letter();
        }
        typing.wm.events_now(&mut typing.core);
        let _window = (typing.chat).activated_toplevel(&mut typing.core, "viewer", &token, false);
        let events = typing.wm.events_now(&mut typing.core);
        let new = (events.iter())
            .map(|event| &event["params"])
            .find(|params| params["event"] == "surface.created")
            .expect("the window of the viewer");
        assert_eq!(new["token"], token);
        assert_eq!(
            new["asked"] == true,
            opened && !types_on,
            "{opened} {types_on}"
        );
    }
}
