//! The notices of the construct: it draws none, the notification server does.

use std::time::{Duration, Instant};

use chora_kit::{
    notice::{self, Notice, Urgency},
    words::{Language, Word, say},
};

use crate::{Construct, NAME, NOTICE_MS, config::Own};

/// How long after a window asked for the person it is not named again.
const CALLS_AGAIN: Duration = Duration::from_secs(10);

impl Construct {
    /// Tells the person `text` in a notice of the notification server, in the place
    /// of the notice of the construct that still shows. Without the
    /// server the person gets none, and the construct goes on.
    pub(crate) fn tell(&mut self, text: &str) {
        let notice = Notice {
            app: NAME,
            icon: "",
            summary: text,
            body: "",
            expire_ms: NOTICE_MS,
            urgency: Urgency::Normal,
        };
        let shown = notice::show_or_log(&mut self.rt.conn, self.notice_id, &notice);
        self.notice_id = shown.or(self.notice_id);
    }

    /// A window asks for the person on its own, as a letter that is open and
    /// is opened once more: a notice names it, unless they are in it or
    /// another screen shows it, and not twice in a row.
    pub(crate) fn calls_the_person(&mut self, surface: &str) {
        let Some(i) = self.panes.iter().position(|p| p.window() == Some(surface)) else {
            return;
        };
        let again = (self.called.as_ref())
            .is_some_and(|(window, at)| window == surface && at.elapsed() < CALLS_AGAIN);
        let seen = self.rests.screen_with(surface).is_some();
        if again || seen || self.window_in_use().as_deref() == Some(surface) {
            return;
        }
        self.called = Some((surface.to_owned(), Instant::now()));
        let title = self.pane_title(i);
        let key = self.key_of(Own::Overview);
        let language = Language::of_session();
        let mut values = vec![("window", title.as_str())];
        values.extend(key.as_ref().map(|key| ("key", key.as_str())));
        let word = if key.is_some() {
            Word::WindowCalls
        } else {
            Word::WindowCallsBare
        };
        self.tell(&say(language, word, &values));
    }
}

#[cfg(test)]
mod tests {
    use chora_kit::{actions::System, notice};
    use serde_json::{Value, json};

    use crate::state::tests::construct;

    /// The calls of `notify.show` that the construct made, as the fake core
    /// recorded them.
    fn shown(core: &chora_kit::testing::FakeCore) -> Vec<Value> {
        let called = core.model().lock().unwrap().called.clone();
        (called.into_iter())
            .filter(|call| call["method"] == notice::SHOW)
            .collect()
    }

    /// A key that did not start its program is a call of `notify.show` of
    /// the app `construct`, not a line that the construct draws.
    #[test]
    fn a_key_that_did_not_start_its_program_gives_a_notice() {
        let (mut c, core) = construct("notice-key", false);
        core.answer_with(notice::SHOW, json!({"id": 3}));
        c.grabbed_key(&System::Chat).unwrap();
        let calls = shown(&core);
        assert_eq!(calls.len(), 1, "{calls:?}");
        assert_eq!(calls[0]["params"]["app"], "construct");
        assert_eq!(calls[0]["params"]["urgency"], "normal");
        assert_eq!(calls[0]["params"]["expire_ms"], 4000);
    }

    /// The key of the names hides them also when the file is read-only, and
    /// the person learns that they come back.
    #[test]
    fn names_that_a_read_only_file_forgets_are_told() {
        let (mut c, core) = construct("notice-names", false);
        core.answer_with(notice::SHOW, json!({"id": 3}));
        let file = c.settings.file().to_owned();
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "{}\n").unwrap();
        let mut mode = std::fs::metadata(&file).unwrap().permissions();
        mode.set_readonly(true);
        std::fs::set_permissions(&file, mode).unwrap();
        c.labels_key();
        assert!(!c.settings.value.labels);
        let calls = shown(&core);
        assert_eq!(calls.len(), 1, "{calls:?}");
        assert_eq!(calls[0]["params"]["body"], "chora-construct.yaml");
    }

    /// A window that waits in the window list tells the key of the list
    /// that the settings name; without one it names no key.
    #[test]
    fn a_window_without_room_tells_the_key_of_the_list() {
        use crate::config::{Action, Own};
        let (mut c, core) = construct("notice-room", false);
        core.answer_with(notice::SHOW, json!({"id": 3}));
        c.tell_no_room();
        let bindings = &mut c.settings.value.common.bindings;
        bindings.retain(|_, act| *act != Action::Look(Own::Windows));
        c.tell_no_room();
        let bindings = &mut c.settings.value.common.bindings;
        bindings.insert("Super+w".into(), Action::Look(Own::Windows));
        c.tell_no_room();
        let calls = shown(&core);
        let said: Vec<_> = calls.iter().map(|c| &c["params"]["summary"]).collect();
        let bare = "No room in view. The window list has the window.";
        assert_eq!(said[0], "No room in view. Tab lists the window.");
        assert_eq!(said[1], bare);
        assert_eq!(said[2], "No room in view. Super+W lists the window.");
    }

    /// The user Hanna (12-31): the word processor said that her letter was
    /// open, and nothing showed where. A window that asks on its own is
    /// named once, and one that the person is in is not.
    #[test]
    fn a_window_that_asks_on_its_own_is_named() {
        use chora_kit::{runtime::Plugin, testing::created};
        let core = chora_kit::testing::FakeCore::start();
        let mut c = crate::lifecycle::tests::flavor(&core, "notice-calls");
        core.answer_with(notice::SHOW, json!({"id": 3}));
        for id in ["s1", "s2"] {
            chora_kit::testing::surface(&core.model(), id);
            c.event(created(id, None)).unwrap();
        }
        c.fly_in(1).unwrap();
        let before = shown(&core).len();
        for surface in ["s2", "s1", "s1"] {
            c.event(chora_scene::Event::SurfaceRequested {
                surface: surface.into(),
                request: chora_scene::SurfaceRequest::Activate,
                output: None,
                asked: false,
            })
            .unwrap();
        }
        let calls = shown(&core);
        assert_eq!(calls.len(), before + 1, "{calls:?}");
        let said = calls.last().unwrap()["params"]["summary"].clone();
        assert_eq!(said, "Probe asks for you. Super+W shows all windows.");
        assert_eq!(c.inside().as_deref(), Some("s2"), "nobody is moved");
    }

    /// The close key with a face of the cube ahead has no window: only the
    /// marked one closes, and here none is.
    #[test]
    fn a_close_without_a_marked_window_gives_a_notice() {
        let (mut c, core) = construct("notice-close", false);
        core.answer_with(notice::SHOW, json!({"id": 3}));
        assert_eq!(c.focus(), None);
        c.close_focused().unwrap();
        let calls = shown(&core);
        assert_eq!(calls.len(), 1, "{calls:?}");
        let said = &calls[0]["params"]["summary"];
        assert_eq!(said, "No window is marked to close.");
    }

    /// A give with no window to give is a call of `notify.show`; the next
    /// replaces it, so that notices do not pile up.
    #[test]
    fn a_refused_give_gives_a_notice_that_replaces_the_last() {
        let (mut c, core) = construct("notice-give", false);
        core.answer_with(notice::SHOW, json!({"id": 3}));
        c.give_key("xp").unwrap();
        c.give_key("xp").unwrap();
        let calls = shown(&core);
        assert_eq!(calls.len(), 2, "{calls:?}");
        assert_eq!(calls[0]["params"]["replaces"], Value::Null);
        assert_eq!(calls[1]["params"]["replaces"], 3);
    }

    /// Typed text that does nothing is one notice, then none for ten
    /// seconds.
    #[test]
    fn typed_text_that_does_nothing_gives_one_notice() {
        let (mut c, core) = construct("notice-walk", false);
        core.answer_with(notice::SHOW, json!({"id": 3}));
        c.keys_walk();
        c.keys_walk();
        assert_eq!(shown(&core).len(), 1);
    }

    /// What the person types while the terminal that they started has no
    /// window yet is meant for it: no notice says that the keys walk.
    #[test]
    fn typed_text_gives_no_notice_while_a_terminal_starts() {
        let (mut c, core) = construct("notice-start", false);
        core.answer_with(notice::SHOW, json!({"id": 3}));
        c.settings.value.common.system.programs.terminal = Some("true".into());
        c.start_terminal();
        c.keys_walk();
        assert_eq!(shown(&core).len(), 0, "the terminal is on its way");
        c.waiting.clear();
        c.keys_walk();
        assert_eq!(shown(&core).len(), 1);
    }

    /// A notice that finds no server is logged, and the construct goes on.
    #[test]
    fn a_notice_without_a_server_does_not_stop_the_construct() {
        let (mut c, core) = construct("notice-gone", false);
        core.refuse_next("methods.call");
        c.keys_walk();
        c.grabbed_key(&System::Chat).unwrap();
    }
}
