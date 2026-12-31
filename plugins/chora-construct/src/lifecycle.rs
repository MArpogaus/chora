//! The life of a window of the construct (WM1c): the windows that it
//! owns come and go through `kit::wm::book`. The book decides which
//! surfaces are free for the construct (the claim filter) and keeps where
//! each came from; the construct attaches them as panes and answers each
//! proposal with `confirm` or `refused`. What a pane does with its window
//! (placing, the camera, the keyboard) stays in `adopt.rs` and `list.rs`.

use super::{ClientError, Construct};
use chora_kit::wm::{Change, Created, Phase, Why};
use chora_scene::Event;

use serde_json::Value;

impl Construct {
    /// A surface was created: the book says whether it is free for the
    /// construct; the construct takes it as a pane, or only shows it as
    /// a pane when it started the program (overlay), and answers the
    /// proposal by whether the window is its own now.
    pub(crate) fn window_created(&mut self, created: &Created) -> Result<(), ClientError> {
        let changes = self.book.claim(
            &created.surface,
            created.to.as_deref(),
            created.token.clone(),
        );
        let free = !changes.is_empty();
        let done = self.created(created, free);
        self.settle_plain(changes)?;
        done?;
        self.keys_for_new(created)?;
        self.overview_follows()?;
        self.list_follows()
    }

    /// A new window came as a pane and the camera is in no window, while
    /// a window of a pane has the keyboard from a press. A child of that
    /// window (a dialog with an xdg parent at its first commit) gets the
    /// keyboard, as a new window takes it in the other looks; any other
    /// new pane gives it back to the walk (D116). A focus of another
    /// window manager, of the launcher or of a window that the camera
    /// flies into stays.
    fn keys_for_new(&mut self, created: &Created) -> Result<(), ClientError> {
        let surface = created.surface.as_str();
        let pane = (self.panes.iter()).any(|p| p.window() == Some(surface));
        let pressed = (self.core_focus.as_deref()).filter(|f| *f != surface && self.own_window(f));
        let dialog = pressed.is_some() && created.parent.as_deref() == pressed;
        let stays = dialog || self.chat_types || !pane || self.inside().is_some();
        if stays || pressed.is_none() {
            return Ok(());
        }
        self.walk_keys = true;
        self.rt.conn.apply(crate::modes::the_keyboard_to_the_look())
    }

    /// A surface lost its parent and owner: an own window leaves the
    /// book and comes back as a proposal, as the core says that it is
    /// free again or reserved for the construct, which attaches it anew.
    pub(crate) fn window_detached(&mut self, surface: &str) -> Result<(), ClientError> {
        self.take_free(surface, true)?;
        self.walk_gets_keys_after(surface)
    }

    /// The window of a surface that is free again, or comes with a drag
    /// (`fly` off): the book forgets it and claims it with the
    /// reservation that the core has for it; the construct attaches it.
    pub(crate) fn take_free(&mut self, surface: &str, fly: bool) -> Result<(), ClientError> {
        let node = self.rt.conn.query(&format!("id:{surface}"))?.pop();
        let to = node.and_then(|n| n.to);
        let was = self.book.forget(surface);
        let changes = self.book.claim(surface, to.as_deref(), None);
        let lost = was && changes.is_empty();
        self.settle(changes, &mut |construct, id| {
            construct.take_detached(id, fly)
        })?;
        if lost {
            self.forget_window(surface)?;
        }
        Ok(())
    }

    /// A window closed or went: the book tells the phase and lets it
    /// go; the pane of a window that the construct only shows goes too.
    pub(crate) fn window_destroyed(
        &mut self,
        event: &Event,
        surface: &str,
    ) -> Result<(), ClientError> {
        self.vanished.remove(surface);
        let owned = self.book.has(surface);
        let changes = self.book.apply(event);
        self.settle_plain(changes)?;
        if !owned {
            self.forget_window(surface)?;
        }
        self.after_the_splash(surface)?;
        self.walk_gets_keys_after(surface)?;
        self.overview_follows()?;
        if owned && self.window_in_use().is_none() {
            self.strip_stays()?;
        }
        self.list_follows()
    }

    /// Does what the book says, in order. `take` attaches the window of
    /// a proposal that has no pane yet; each proposal is answered by
    /// whether the window is the construct's now.
    pub(crate) fn settle(
        &mut self,
        changes: Vec<Change>,
        take: &mut dyn FnMut(&mut Self, &str) -> Result<(), ClientError>,
    ) -> Result<(), ClientError> {
        for change in changes {
            match change {
                Change::Adopt { id, .. } => {
                    let done = take(self, &id);
                    let next = if self.owns(&id) {
                        self.book.confirm(&id)
                    } else {
                        self.book.refused(&id)
                    };
                    self.settle_plain(next)?;
                    done?;
                }
                Change::Forget {
                    why: Why::Detached | Why::Given(_),
                    ..
                } => {}
                Change::Forget { id, .. } => self.forget_window(&id)?,
                Change::Phase { id, phase } => self.tell_phase(&id, phase),
                Change::Apply(commands) => self.rt.conn.apply(commands)?,
            }
        }
        Ok(())
    }

    /// Settles changes of a window that is attached already.
    pub(crate) fn settle_plain(&mut self, changes: Vec<Change>) -> Result<(), ClientError> {
        self.settle(changes, &mut |_, _| Ok(()))
    }

    /// Whether the window is the construct's: an attached pane, a window
    /// hidden under the space, or the window of the launcher.
    pub(crate) fn owns(&self, surface: &str) -> bool {
        self.panes
            .iter()
            .any(|p| p.attached && p.window() == Some(surface))
            || self.hidden.iter().any(|h| h == surface)
            || self.launcher_window.as_deref() == Some(surface)
    }

    /// The pane, the hidden window or the launcher window of a surface
    /// that closed: its data goes; the keyboard goes back to the space
    /// after the window of the launcher.
    fn forget_window(&mut self, surface: &str) -> Result<(), ClientError> {
        if self.launcher_window.as_deref() == Some(surface) {
            self.launcher_window = None;
            let walk = self.keys_to_the_walk();
            return self.rt.conn.apply(vec![walk]);
        }
        self.hidden.retain(|s| s != surface);
        self.returning.remove(surface);
        self.forget(surface)
    }

    /// Emits `construct.window` for a phase. A refused emit only logs.
    pub(crate) fn tell_phase(&mut self, surface: &str, phase: Phase) {
        let emit = self.book.phase_event(surface, phase, None);
        if let Err(err) = self.rt.conn.call::<_, Value>("events.emit", emit) {
            crate::log::log_warn!("chora-construct: construct.window: {err}");
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use chora_kit::{
        runtime::Plugin,
        settings,
        testing::{
            FakeCore, Script, Subject, created, created_child, focus_changed, output, owner,
            surface,
        },
    };
    use chora_scene::{Event, Node, SurfaceRequest};

    use std::time::{Duration, Instant};

    use crate::{Construct, NAME, config};

    /// The construct as the flavor, built on a fake core of the test.
    pub(crate) fn flavor(core: &FakeCore, tag: &str) -> Construct {
        let mut rt = core.runtime(NAME);
        rt.pin_accepts_injected(false);
        let dir = chora_kit::testing::TempDir::unmade(&format!("chora-construct-{tag}")).keep();
        let file = dir.join("chora-construct.yaml");
        let settings = settings::File::load(file, config::DEFAULT).unwrap();
        let shaders = |name: &str, _: &str| Ok(dir.join(name).to_string_lossy().into_owned());
        let mut construct = Construct::new(rt, settings, false, &shaders).unwrap();
        core.model().lock().unwrap().scene.add_overlay("test");
        construct.output = Some(output("test"));
        construct.active = true;
        construct.metrics.keep_estimates();
        construct.build().unwrap();
        construct
    }

    /// The construct fills the screen. It died while a question waited, came
    /// back above the assistant, and nobody could see or answer the question.
    #[test]
    fn a_question_on_the_screen_stays_above_a_construct_that_comes_later() {
        let core = FakeCore::start();
        let hud = |output: &str| chora_scene::Command::Create {
            id: format!("hud-{output}"),
            kind: chora_scene::NodeKind::Group,
            parent: format!("screen:{output}"),
            props: chora_scene::PropsUpdate::default(),
        };
        let mut assistant = core.connect("assistant");
        assistant.apply(vec![hud("test"), hud("other")]).unwrap();
        let mut construct = flavor(&core, "under-the-hud");
        let on = |screen: &str| {
            let model = core.model();
            let model = model.lock().unwrap();
            model.scene.node(screen).unwrap().children.clone()
        };
        assert_eq!(on("screen:test"), [NAME, "hud-test"], "after its start");
        construct.output = Some(output("other"));
        construct.build().unwrap();
        assert_eq!(on("screen:other"), [NAME, "hud-other"], "on another screen");
    }

    /// A chord that arrives while the space of the construct stands and no
    /// key is held has no holder, and the core drops it (sh-44, sh-47: the
    /// gates take the nodes of the owner for the start). So the construct
    /// holds its keys before its first node exists.
    #[test]
    fn the_construct_holds_its_keys_before_its_first_node_exists() {
        let core = FakeCore::start();
        core.outputs(serde_json::json!([output("test")]));
        let calls = core.record(|method, params| match method {
            "input.grab" => Some("grab".to_owned()),
            "scene.apply" if params.to_string().contains("\"create\"") => Some("create".to_owned()),
            _ => None,
        });
        let mut rt = core.runtime(NAME);
        rt.pin_accepts_injected(false);
        let dir = chora_kit::testing::TempDir::unmade("chora-construct-grabs-first").keep();
        let file = dir.join("chora-construct.yaml");
        let settings = settings::File::load(file, config::DEFAULT).unwrap();
        let shaders = |name: &str, _: &str| Ok(dir.join(name).to_string_lossy().into_owned());
        let mut construct = Construct::new(rt, settings, false, &shaders).unwrap();
        core.model().lock().unwrap().scene.add_overlay("test");
        construct.start().unwrap();
        let calls = calls.lock().unwrap().clone();
        let grab = calls.iter().position(|m| m == "grab");
        let create = calls.iter().position(|m| m == "create");
        assert!(
            grab.is_some() && create.is_some(),
            "the construct grabs and builds: {calls:?}"
        );
        assert!(
            grab < create,
            "the first node exists before the first key is held: {:?}",
            &calls[..calls.len().min(4)]
        );
    }

    /// rfxr1-1: beside a window manager that holds the drag of the panes
    /// (`Super+BTN_LEFT`, shared by claims, D55), the core refuses it to a
    /// client without a claim. The construct grabs it once its space has
    /// claimed, so it keeps its pane drag.
    #[test]
    fn the_construct_holds_its_pane_drag_beside_a_window_manager_that_holds_it() {
        let core = FakeCore::start();
        core.outputs(serde_json::json!([output("test")]));
        core.hold_without_claim("Super+BTN_LEFT");
        let mut rt = core.runtime(NAME);
        rt.pin_accepts_injected(false);
        let dir = chora_kit::testing::TempDir::unmade("chora-construct-drag-claim").keep();
        let file = dir.join("chora-construct.yaml");
        let settings = settings::File::load(file, config::DEFAULT).unwrap();
        let shaders = |name: &str, _: &str| Ok(dir.join(name).to_string_lossy().into_owned());
        let mut construct = Construct::new(rt, settings, false, &shaders).unwrap();
        core.model().lock().unwrap().scene.add_overlay("test");
        construct.start().unwrap();
        let grabs = core.model().lock().unwrap().grabs.clone();
        assert!(
            grabs.iter().any(|g| g == "Super+BTN_LEFT"),
            "the construct holds the drag of its panes: {grabs:?}"
        );
    }

    /// The construct under the script of the life of a window.
    struct Driven<'a>(&'a mut Construct);

    impl Subject for Driven<'_> {
        fn hear(&mut self, event: Event) {
            self.0.event(event).unwrap();
        }

        fn has(&self, surface: &str) -> bool {
            let state = self.0.state().unwrap();
            let windows = state["windows"].as_array().unwrap();
            windows.iter().any(|w| w["surface"] == surface)
        }

        fn give(&mut self, surface: &str, to: &str) -> bool {
            self.0.give(surface, to).is_ok()
        }
    }

    /// The script that every look runs: create, refused attach, reserved
    /// for another window manager, detach (the construct takes the window
    /// again), destroy, output removed (the windows stay), give in,
    /// refused give out, give out.
    #[test]
    fn the_construct_runs_the_script_of_the_life_of_a_window() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "script");
        Script::new(&core, NAME).run(&mut Driven(&mut construct), "test");
    }

    /// A program that ends while the camera flies into its window, as a
    /// terminal that quits at once, or in its pane: the walk has the keys
    /// again. One that types into the chat keeps them.
    #[test]
    fn the_walk_has_the_keys_after_a_window_flown_into_closed() {
        for (typing, landed) in [(false, false), (false, true), (true, false), (true, true)] {
            let core = FakeCore::start();
            let mut construct = flavor(&core, &format!("dies-{typing}-{landed}"));
            surface(&core.model(), "s1");
            construct.event(created("s1", None)).unwrap();
            construct.fly_in(0).unwrap();
            construct.event(focus_changed(Some("s1"))).unwrap();
            if landed {
                let into = construct.glide.take().and_then(|g| g.into).unwrap();
                construct.snap(into).unwrap();
            }
            construct.chat_types = typing;
            let walk = format!(r#""focus_node":{{"node":"{}"}}"#, crate::LOOK);
            let gave = core
                .record(move |_, params| (params.to_string().contains(&walk)).then(String::new));
            construct
                .event(Event::SurfaceDestroyed {
                    surface: "s1".into(),
                })
                .unwrap();
            let gave = !gave.lock().unwrap().is_empty();
            assert_eq!(gave, !typing, "typing {typing}, landed {landed}");
            assert!(!construct.in_pane(), "the camera is back");
        }
    }

    /// A click on a window in the space gives it the keyboard, and the
    /// program in it ends, as a terminal after `exit`: the walk has the
    /// keys again. Another window that ends takes nothing from the one
    /// that has them.
    #[test]
    fn the_walk_has_the_keys_after_a_clicked_window_closed() {
        for (typing, gone, wanted) in [
            (false, "s1", true),
            (true, "s1", false),
            (false, "s2", false),
        ] {
            let core = FakeCore::start();
            let mut construct = flavor(&core, &format!("clicked-{typing}-{gone}"));
            for id in ["s1", "s2"] {
                surface(&core.model(), id);
                construct.event(created(id, None)).unwrap();
            }
            construct.event(focus_changed(Some("s1"))).unwrap();
            construct.chat_types = typing;
            let walk = format!(r#""focus_node":{{"node":"{}"}}"#, crate::LOOK);
            let gave = core
                .record(move |_, params| (params.to_string().contains(&walk)).then(String::new));
            if gone == "s1" {
                construct.event(focus_changed(None)).unwrap();
            }
            let surface = gone.to_owned();
            construct
                .event(Event::SurfaceDestroyed { surface })
                .unwrap();
            let gave = !gave.lock().unwrap().is_empty();
            assert_eq!(gave, wanted, "typing {typing}, gone {gone}");
        }
    }

    /// The open window list shows the windows that are there: a row of one
    /// that closed would fly nowhere.
    #[test]
    fn the_open_window_list_follows_the_windows() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "list-follows");
        let rows = || {
            let model = core.model();
            let scene = &model.lock().unwrap().scene;
            let row = |k: usize| scene.node(&format!("{}{k}", crate::LIST_ROW)).is_some();
            (0..4).filter(|k| row(*k)).count()
        };
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.open_list().unwrap();
        assert_eq!(rows(), 1);
        surface(&core.model(), "s2");
        construct.event(created("s2", None)).unwrap();
        assert_eq!(rows(), 2, "a window came");
        construct
            .event(Event::SurfaceDestroyed {
                surface: "s1".into(),
            })
            .unwrap();
        assert_eq!(rows(), 1, "a window went");
    }

    /// A search of the window list that finds nothing says so, counts
    /// nothing and offers no window to fly to.
    #[test]
    fn a_search_of_the_window_list_without_a_window_says_so() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "list-empty");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.open_list().unwrap();
        let shown = |id: &str| {
            let id = format!("{}-{id}", crate::command::LIST_BODY);
            core.model().lock().unwrap().scene.node(&id).is_some()
        };
        assert!(!shown("empty") && shown("foot-2-word"));
        construct.list.as_mut().unwrap().query = "zzqq".into();
        construct.draw_list(false).unwrap();
        assert!(shown("empty"), "the words in place of the rows");
        assert!(shown("foot-0-word") && !shown("foot-1-word"), "Esc alone");
    }

    /// The window list tells where a window is from the place that the
    /// camera flies to, so that no row is wrong when it gets there.
    #[test]
    fn the_window_list_tells_the_side_from_the_end_of_the_flight() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "list-side");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.glide = None;
        let at = construct.panes[0].at;
        let mut behind = construct.pose;
        (behind.x, behind.z) = (at[0], at[1] + 3000.0);
        let mut before = construct.pose;
        (before.x, before.z) = (at[0], at[1] - 3000.0);
        let note = |construct: &mut Construct| construct.window_rows().unwrap()[0].note.clone();
        construct.pose = behind;
        let from_behind = note(&mut construct);
        construct.pose = before;
        let from_before = note(&mut construct);
        assert_eq!(
            [from_behind.as_str(), &from_before],
            ["behind you", "ahead"]
        );
        construct.glide_to(behind, 500.0, None);
        assert_eq!(note(&mut construct), from_behind);
        construct.glide = None;
        let far = 2.0 * construct.radius();
        construct.pose.z = at[1] + (before.z - at[1]) * far / 3000.0;
        assert_eq!(note(&mut construct), from_before, "far, not behind");
    }

    /// The state tells where a window came from, and no token.
    #[test]
    fn the_state_tells_the_origin_of_a_window() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "origin");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        surface(&core.model(), "s2");
        core.model().lock().unwrap().scene.reserve("s2", Some(NAME));
        construct.event(created("s2", Some(NAME))).unwrap();
        let state = construct.state().unwrap();
        let origin = |surface: &str| {
            let windows = state["windows"].as_array().unwrap();
            let window = windows.iter().find(|w| w["surface"] == surface).unwrap();
            window["origin"].clone()
        };
        assert_eq!(origin("s1"), "new");
        assert_eq!(origin("s2"), "new");
        assert!(!state.to_string().contains("t1"), "no token in the state");
    }

    /// A restart takes the free surfaces and those reserved for the
    /// construct, and leaves those of another manager.
    #[test]
    fn a_restart_adopts_the_free_windows_of_the_construct() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "restart");
        for id in ["s1", "s2", "s3", "s4"] {
            surface(&core.model(), id);
        }
        let node = |id: &str, owner: Option<&str>, to: Option<&str>| -> Node {
            let mut node = core.model().lock().unwrap().scene.node(id).unwrap().clone();
            node.owner = owner.map(Into::into);
            node.to = to.map(Into::into);
            node
        };
        let nodes = vec![
            node("s1", None, None),
            node("s2", None, Some(NAME)),
            node("s3", None, Some("xp")),
            node("s4", Some("xp"), None),
        ];
        construct
            .adopt_free(nodes, &crate::scene::Before::default())
            .unwrap();
        let driven = Driven(&mut construct);
        assert!(driven.has("s1"));
        assert!(driven.has("s2"));
        assert!(!driven.has("s3"));
        assert!(!driven.has("s4"));
        assert_eq!(owner(&core.model(), "s1").as_deref(), Some(NAME));
        assert_eq!(owner(&core.model(), "s3"), None);
        let phases = chora_kit::testing::phases(&core.model(), NAME);
        let opened: Vec<_> = phases.iter().map(|(s, _)| s.as_str()).collect();
        assert_eq!(opened, ["s1", "s2"], "each adopted window opens once");
    }

    /// A construct that started again took the person out of the program
    /// that they typed into. The window says that the camera is in it, and
    /// one that they stepped out of says nothing.
    #[test]
    fn a_restart_leaves_the_person_in_their_program() {
        for left in [false, true] {
            let core = FakeCore::start().selecting();
            core.outputs(serde_json::json!([output("test")]));
            let mut construct = flavor(&core, &format!("back-in-{left}"));
            for id in ["s1", "s2"] {
                surface(&core.model(), id);
                construct.event(created(id, None)).unwrap();
            }
            construct.fly_in(1).unwrap();
            construct.land_now().unwrap();
            if left {
                construct.fly_out().unwrap();
            }
            let mut again = flavor(&core, &format!("back-in-again-{left}"));
            again.start().unwrap();
            assert!(again.glide.is_none(), "without a flight");
            let expected = (!left).then_some("s2");
            assert_eq!(again.inside().as_deref(), expected, "left: {left}");
            assert_eq!(again.panes.len(), 2);
        }
    }

    /// The xp of an open cube took the windows of the room as they were
    /// free for a moment, so they stood in a face after a restart.
    #[test]
    fn a_restart_leaves_no_window_to_another_look() {
        let core = FakeCore::start().selecting();
        core.outputs(serde_json::json!([output("test")]));
        let mut construct = flavor(&core, "no-gap");
        construct.build().unwrap();
        for id in ["s1", "s2"] {
            surface(&core.model(), id);
            construct.event(created(id, None)).unwrap();
        }
        let applied = core.record(|method, params| {
            (method == "scene.apply").then(|| params["commands"].to_string())
        });
        core.model().lock().unwrap().scene.set_focused(Some("s1"));
        let mut again = flavor(&core, "no-gap-again");
        again.start().unwrap();
        assert_eq!(again.panes.len(), 2);
        let lines = applied.lock().unwrap();
        let freed = lines.iter().find(|l| l.contains(r#""attach""#));
        assert_eq!(freed, None, "only a free window is attached");
        let goes = lines
            .iter()
            .find(|l| l.contains(r#"{"remove":{"id":"construct"}}"#));
        let lets_go = r#""focus":{"surface":null}"#;
        assert!(
            goes.unwrap().contains(lets_go),
            "the new one hears of no keyboard that never left its window"
        );
        assert_eq!(again.book.has("s1"), again.owns("s1"));
        assert!(!chora_kit::testing::has(&core.model(), "construct-kept"));
        assert_eq!(again.hidden, Vec::<String>::new());
    }

    /// A core as a construct leaves it that died in the midst of its start:
    /// `s1` and `s2` wait in the group of the restart, and a room is there
    /// when it was `built`.
    fn died_in_its_start(built: bool) -> FakeCore {
        let core = FakeCore::start().selecting();
        core.outputs(serde_json::json!([output("test")]));
        let mut first = flavor(&core, &format!("died-{built}"));
        for id in ["s1", "s2"] {
            surface(&core.model(), id);
            first.event(created(id, None)).unwrap();
        }
        let mut left = crate::scene::keep_windows(&["s1".to_owned(), "s2".to_owned()]);
        left.push(crate::scene::removed(NAME));
        first.rt.conn.apply(left).unwrap();
        if built {
            let mut first = flavor(&core, "died-as-it-built");
            first.build().unwrap();
            let rest = crate::panes::create(
                "construct-rest-of-it",
                chora_scene::NodeKind::Group,
                NAME,
                chora_scene::PropsUpdate::default(),
            );
            first.rt.conn.apply(vec![rest]).unwrap();
        }
        core
    }

    /// The next start takes the windows out of that group and clears the
    /// rest away.
    #[test]
    fn a_start_that_died_loses_no_window_in_the_next_one() {
        for built in [false, true] {
            let core = died_in_its_start(built);
            let has = |id: &str| chora_kit::testing::has(&core.model(), id);
            assert_eq!((has("construct-kept"), has(NAME)), (true, built));
            let mut again = crate::rest::tests::on(&core, &format!("died-again-{built}"));
            again.start().unwrap();
            assert_eq!(again.panes.len(), 2, "built: {built}");
            for id in ["s1", "s2"] {
                let parent = crate::rest::tests::node(&core, id).unwrap().parent;
                assert_eq!(parent, Some(crate::window_pane(id)), "built: {built}");
            }
            assert!(!has("construct-kept") && !has("construct-rest-of-it"));
            assert_eq!(again.hidden, Vec::<String>::new());
        }
    }

    /// G6: six windows stood round the person, who had put one aside and
    /// walked away from where they began. A construct that starts again has every window
    /// where it stood, and the person too.
    #[test]
    fn a_restart_leaves_every_window_and_the_person_where_they_were() {
        let core = FakeCore::start().selecting();
        core.outputs(serde_json::json!([output("test")]));
        let mut construct = flavor(&core, "same-places");
        for id in ["s1", "s2", "s3", "s4", "s5", "s6"] {
            surface(&core.model(), id);
            construct.event(created(id, None)).unwrap();
        }
        construct.pose = crate::Pose {
            x: 300.0,
            z: -200.0,
            yaw: 0.4,
            ..crate::Pose::default()
        };
        (construct.panes[2].at, construct.panes[2].yaw) = ([900.0, 2600.0], 1.2);
        let mut again = flavor(&core, "same-places-again");
        construct.build().unwrap();
        again.start().unwrap();
        assert_eq!(again.panes.len(), 6);
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        for was in &construct.panes {
            let source = &was.source;
            let now = (again.panes.iter()).find(|p| p.source == *source).unwrap();
            assert!(
                near(was.at[0], now.at[0]) && near(was.at[1], now.at[1]) && near(was.yaw, now.yaw),
                "{source}: {:?} {} is {:?} {}",
                was.at,
                was.yaw,
                now.at,
                now.yaw
            );
        }
        let (was, now) = (construct.pose, again.pose);
        assert!(
            near(was.x, now.x) && near(was.z, now.z) && near(was.yaw, now.yaw),
            "{was:?} is {now:?}"
        );
    }

    /// A file that the person opened in the file manager came aside, out of
    /// sight of the window that they were in. The camera goes there, but not
    /// from a list, and not for a program that nobody asked for.
    #[test]
    fn a_window_that_the_person_asked_for_is_flown_into() {
        for (asks, list, goes) in [
            (true, false, true),
            (false, false, false),
            (true, true, false),
        ] {
            let core = FakeCore::start();
            let mut construct = flavor(&core, &format!("asked-{asks}-{list}"));
            surface(&core.model(), "s1");
            construct.event(created("s1", None)).unwrap();
            construct.fly_in(0).unwrap();
            construct.land_now().unwrap();
            construct.help = list;
            surface(&core.model(), "s2");
            let opened = if asks {
                chora_kit::testing::created_asked("s2", None)
            } else {
                created("s2", None)
            };
            construct.event(opened).unwrap();
            let there = if goes { "s2" } else { "s1" };
            assert_eq!(construct.inside().as_deref(), Some(there), "{asks} {list}");
        }
    }

    /// A pane that the person sees from behind is not drawn, and the list
    /// of the windows said that it shows: nothing told where it is.
    #[test]
    fn the_list_tells_a_window_that_is_seen_from_behind() {
        let core = FakeCore::start().selecting();
        let mut construct = flavor(&core, "from-behind");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        let shown = |c: &mut Construct| c.windows().unwrap()[0].pane;
        assert_eq!(shown(&mut construct), "shown");
        construct.panes[0].yaw += std::f64::consts::PI;
        assert_eq!(shown(&mut construct), "aside");
    }

    /// From the fourth window of screen size on, one that a program opened
    /// was hidden: a letter that was closed and opened again stood nowhere
    /// but in the window list. It stands round the person as any other.
    #[test]
    fn every_window_has_a_place_in_a_full_view() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "all-placed");
        for id in ["s1", "s2", "s3", "s4", "s5", "s6"] {
            surface(&core.model(), id);
            construct.event(created(id, None)).unwrap();
        }
        assert_eq!(construct.panes.len(), 6);
        assert!(construct.hidden.is_empty(), "{:?}", construct.hidden);
    }

    /// The gate of the cube (12-31): a step of the walk that still ran took
    /// the goal of a flight along, and the camera came to rest elsewhere. A
    /// turn while walking goes on with the step.
    #[test]
    fn a_step_of_the_walk_moves_the_goal_of_no_flight() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "stride-flight");
        for (to, walks_on) in [([900.0, 0.0], false), ([0.0, 0.0], true)] {
            construct.pose = crate::Pose::default();
            construct.glide = None;
            construct.stride_press("w", crate::config::Own::Forward);
            assert!(construct.stride.is_some());
            let goal = crate::Pose {
                x: to[0],
                z: to[1],
                yaw: 0.5,
                ..crate::Pose::default()
            };
            construct.glide_to(goal, 500.0, None);
            assert_eq!(construct.stride.is_some(), walks_on, "{to:?}");
        }
    }

    /// The voice agent died with a question open: the hints stayed hidden
    /// until the next question, which nobody asked.
    #[test]
    fn the_hints_come_back_when_the_voice_agent_goes() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "asker-gone");
        let ask = serde_json::json!({"prompt": "Close it?", "done": false});
        construct.follow("voice.confirm", &ask).unwrap();
        assert!(construct.asked);
        let gone = |name: &str| Event::ClientDisconnected { name: name.into() };
        construct.event(gone("other")).unwrap();
        assert!(construct.asked, "another client");
        construct.event(gone("voice")).unwrap();
        assert!(!construct.asked);
    }

    /// Beside another flavor the construct takes no free window of its
    /// own: the book proposes it, the construct refuses, and nothing
    /// opens (F30).
    #[test]
    fn an_overlay_takes_no_free_window() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "overlay");
        construct.overlay = true;
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        assert!(!Driven(&mut construct).has("s1"));
        assert_eq!(owner(&core.model(), "s1"), None);
        assert_eq!(chora_kit::testing::phases(&core.model(), NAME).len(), 0);
    }

    /// A window that the core reserved for another window manager is
    /// no pane, even right after the construct launched a program: only
    /// a window that the book claimed is the construct's, so that its
    /// phases, its origin and its give agree with its panes (rw-1).
    #[test]
    fn a_launch_adopts_no_window_reserved_for_another_manager() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "reserved");
        construct.launched = Some(std::time::Instant::now());
        surface(&core.model(), "s1");
        construct.event(created("s1", Some("mc"))).unwrap();
        assert!(!Driven(&mut construct).has("s1"));
        assert_eq!(owner(&core.model(), "s1"), None);
        assert_eq!(chora_kit::testing::phases(&core.model(), NAME).len(), 0);
    }

    /// The program list that was closed without a choice stays armed no
    /// more, and a dialog is never the program that was chosen: neither
    /// takes the camera and the keyboard from the window in use. The window
    /// that comes while the list still waits for it does.
    #[test]
    fn a_window_after_a_dismissed_launcher_takes_nothing_from_the_window_in_use() {
        let other = |id: &str| chora_kit::testing::created_by(id, "mail", Some(NAME), None);
        for (goes, event, lands) in [
            (true, other("s3"), "s1"),
            (false, created_child("s3", "s2"), "s1"),
            (false, other("s3"), "s3"),
        ] {
            let core = FakeCore::start();
            let mut construct = flavor(&core, &format!("dismissed-{lands}-{goes}"));
            for id in ["s1", "s2"] {
                surface(&core.model(), id);
                construct.event(created(id, None)).unwrap();
            }
            construct.fly_in(0).unwrap();
            construct.flown = crate::camera::take_flight(&mut construct.glide);
            construct.event(focus_changed(Some("s1"))).unwrap();
            construct.launched = Some(std::time::Instant::now());
            if goes {
                let told = Event::Emitted {
                    event: chora_kit::launcher::NO_WINDOW.into(),
                    client: chora_kit::launcher::CLIENT.into(),
                    data: serde_json::Value::Null,
                };
                construct.event(told).unwrap();
            }
            surface(&core.model(), "s3");
            construct.event(event).unwrap();
            let last = core.model().lock().unwrap().focuses.last().cloned();
            assert_eq!(construct.inside().as_deref(), Some(lands), "goes: {goes}");
            assert_eq!(last, Some(Some(lands.into())), "goes: {goes}");
        }
    }

    /// GTK programs drew the window in use pale, as one without the focus: it
    /// is told that it is active, the one before that it is not, and so is
    /// the last one when the walk has the keyboard.
    #[test]
    fn the_window_with_the_keyboard_is_told_that_it_is_active() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "active");
        for id in ["s1", "s2"] {
            surface(&core.model(), id);
            construct.event(created(id, None)).unwrap();
        }
        let said = core.record(|_, params| Some(params.to_string()));
        for (keys, active, pale) in [
            (Some("s1"), Some("s1"), None),
            (Some("s2"), Some("s2"), Some("s1")),
            (None, None, Some("s2")),
        ] {
            said.lock().unwrap().clear();
            construct.walk_keys = keys.is_none();
            construct.event(focus_changed(keys)).unwrap();
            let said = said.lock().unwrap().join("\n");
            let told = |id: &str, states: &str| {
                let size = r#""size":[800,600]"#;
                said.contains(&format!(
                    r#""configure":{{{size},"states":[{states}],"surface":"{id}""#
                ))
            };
            let lit = |id: &str| told(id, r#""maximized","activated""#);
            assert!(active.is_none_or(lit), "{keys:?}: {said}");
            assert!(pale.is_none_or(|id| told(id, r#""maximized""#)), "{said}");
        }
    }

    /// The window drew its first buffer at a size of its own before it knew
    /// the one of its pane: told that it is active, it is asked for the
    /// size of the pane again, and not for that of its buffer.
    #[test]
    fn a_window_told_that_it_is_active_keeps_the_size_it_was_asked_for() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "active-size");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.resize("s1", [300.0, 200.0]).unwrap();
        let said = core.record(|_, params| Some(params.to_string()));
        construct.walk_keys = false;
        construct.event(focus_changed(Some("s1"))).unwrap();
        let said = said.lock().unwrap().join("\n");
        let asked = r#""size":[800,600],"states":["maximized","activated"]"#;
        assert!(said.contains(asked), "{said}");
    }

    /// The browser waited for the answer to its full screen and went blank:
    /// also a window without a pane gets one, and `state.get` tells it.
    #[test]
    fn a_window_without_a_pane_is_told_of_its_full_screen() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "full-hidden");
        surface(&core.model(), "s1");
        construct.attach_hidden("s1").unwrap();
        let said = core.record(|_, params| Some(params.to_string()));
        for (request, state) in [
            (SurfaceRequest::Fullscreen, "fullscreen"),
            (SurfaceRequest::Unfullscreen, "maximized"),
        ] {
            said.lock().unwrap().clear();
            let surface = "s1".to_owned();
            construct
                .event(Event::SurfaceRequested {
                    surface,
                    request,
                    output: None,
                    asked: false,
                })
                .unwrap();
            let said = said.lock().unwrap().join("\n");
            assert!(said.contains(&format!(r#""states":["{state}"]"#)), "{said}");
            let told = &construct.state().unwrap()["windows"][0]["fullscreen"];
            assert_eq!(*told, request == SurfaceRequest::Fullscreen);
        }
    }

    /// A dialog that opens while the person types into the chat takes
    /// neither the camera nor the keyboard from it: a Return meant for the
    /// chat would confirm it.
    #[test]
    fn a_dialog_waits_while_the_person_types_into_the_chat() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "dialog-chat");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.fly_in(0).unwrap();
        construct.flown = crate::camera::take_flight(&mut construct.glide);
        construct.chat_types = true;
        let focuses = || core.model().lock().unwrap().focuses.len();
        let before = focuses();
        surface(&core.model(), "s2");
        construct.event(created_child("s2", "s1")).unwrap();
        assert_eq!(construct.inside().as_deref(), Some("s1"));
        assert_eq!(focuses(), before);
    }

    /// On a seat of a cylinder a pane keeps the size of the seat in full
    /// screen, and off the seat it has the size from before both.
    #[test]
    fn full_screen_on_a_seat_keeps_the_size_from_before_it() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "full-seat");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.panes[0].size = [500.0, 400.0];
        construct
            .spawn_method(&serde_json::from_str(r#"{"shape": "cylinder"}"#).unwrap())
            .unwrap();
        construct.take_seat(0, (0, 0)).unwrap();
        let (name, seat) = (construct.panes[0].name.clone(), construct.panes[0].size);
        for (on, off_the_seat) in [(true, [800.0, 600.0]), (false, [500.0, 400.0])] {
            construct.full_screen("s1", on).unwrap();
            assert_eq!(construct.panes[0].size, seat);
            let was = construct.size_off_the_seat(&name).copied();
            assert_eq!(was, Some(off_the_seat), "on: {on}");
        }
    }

    /// A program that asks for full screen, as a video or a presentation
    /// does, is told so and fills the output when the camera is in it, also
    /// from a pane of another size, which it gets back at the end.
    #[test]
    fn a_program_that_asks_for_full_screen_fills_the_output() {
        assert!(crate::EVENTS.contains(&"surface.requested"));
        let core = FakeCore::start();
        let mut construct = flavor(&core, "full-screen");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.panes[0].size = [500.0, 400.0];
        construct.fly_in(0).unwrap();
        let into = construct.glide.take().and_then(|g| g.into).unwrap();
        construct.snap(into).unwrap();
        let said = core.record(|_, params| Some(params.to_string()));
        for (request, size, state, x) in [
            (SurfaceRequest::Fullscreen, [800, 600], "fullscreen", 0.0),
            (SurfaceRequest::Unfullscreen, [500, 400], "maximized", 150.0),
        ] {
            said.lock().unwrap().clear();
            let surface = "s1".to_owned();
            construct
                .event(Event::SurfaceRequested {
                    surface,
                    request,
                    output: None,
                    asked: false,
                })
                .unwrap();
            let asked = serde_json::json!({"configure":
                {"size": size, "states": [state], "surface": "s1"}});
            let said = said.lock().unwrap().join("\n");
            assert!(said.contains(&asked.to_string()), "{state}: {said}");
            assert_eq!(construct.panes[0].size, size.map(f64::from));
            let model = core.model();
            let model = model.lock().unwrap();
            let at = *(model.scene.node("s1").unwrap().props.transform).matrix();
            assert!((at[12] - x).abs() < 1e-9, "{state}: at {}", at[12]);
        }
    }

    /// Another scale or another screen: a window that filled the output is
    /// asked for the new size, and the one that the camera is in lies on the
    /// output, not over its edge. A window of another size keeps it.
    #[test]
    fn the_windows_fit_the_output_that_changed() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "output-fits");
        for id in ["s1", "s2"] {
            surface(&core.model(), id);
            construct.event(created(id, None)).unwrap();
        }
        construct.panes[1].size = [500.0, 400.0];
        construct.fly_in(0).unwrap();
        construct.flown = crate::camera::take_flight(&mut construct.glide);
        let said = core.record(|_, params| Some(params.to_string()));
        let mut smaller = output("test");
        smaller.size = [1024, 640];
        construct
            .event(Event::OutputChanged { output: smaller })
            .unwrap();
        let said = said.lock().unwrap().join("\n");
        let asked = |id: &str| {
            said.contains(&format!(
                r#""configure":{{"size":[1024,640],"states":["maximized"],"surface":"{id}""#
            ))
        };
        assert!(asked("s1"), "{said}");
        assert!(
            !said.contains(r#""surface":"s2""#),
            "s2 has a size of its own"
        );
        assert_eq!(construct.panes[0].size, [1024.0, 640.0]);
        assert_eq!(construct.panes[1].size, [500.0, 400.0]);
        let model = core.model();
        let model = model.lock().unwrap();
        let at = model.scene.node("s1").unwrap().props.transform;
        assert_eq!(at, chora_scene::Transform::translate(0.0, 0.0, 0.0));
        let pane = &construct.panes[0];
        let shows = crate::space::fly_in(&construct.lens, pane.at, pane.yaw);
        assert_eq!(construct.pose, shows, "the camera shows it at 1:1");
    }

    /// co-27 (D66): the window of a program that an overlay construct
    /// started is a pane of it even when the core reserved the surface for
    /// the window manager below (tiling), as the overlay only shows it: the
    /// book does not claim it, the construct owns it not, and no phase opens.
    #[test]
    fn an_overlay_shows_the_window_of_its_own_program_reserved_for_the_manager_below() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "overlay-own");
        construct.overlay = true;
        let pane = crate::PaneFile {
            command: Some("foot".into()),
            ..crate::PaneFile::default()
        };
        construct
            .waiting
            .push(crate::Waiting::new(Some("t1".into()), pane));
        surface(&core.model(), "s1");
        core.model()
            .lock()
            .unwrap()
            .scene
            .reserve("s1", Some("tiling"));
        construct.event(created("s1", Some("tiling"))).unwrap();
        let shown = construct.panes.iter().any(|p| p.window() == Some("s1"));
        assert!(shown, "the own program of the overlay is a pane");
        assert!(
            !Driven(&mut construct).has("s1"),
            "the book claims no window of tiling"
        );
        assert_eq!(owner(&core.model(), "s1"), None);
        assert_eq!(chora_kit::testing::phases(&core.model(), NAME).len(), 0);
    }

    /// The window of a slow terminal comes to its place, but the camera
    /// leaves no window that the person works in by then. A quick one, and
    /// a slow one for a person who waits in the walk, take the keyboard.
    #[test]
    fn a_late_window_takes_nobody_from_the_window_they_use() {
        for (seconds, works, flies) in [(1, true, true), (15, false, true), (15, true, false)] {
            let core = FakeCore::start();
            let mut construct = flavor(&core, "late-start");
            surface(&core.model(), "s1");
            construct.event(created("s1", None)).unwrap();
            if works {
                construct.fly_into_window("s1").unwrap();
            }
            let since = Instant::now().checked_sub(Duration::from_secs(seconds));
            construct.waiting.push(crate::Waiting {
                key: true,
                since: since.unwrap(),
                ..crate::Waiting::new(Some("t1".into()), crate::PaneFile::default())
            });
            surface(&core.model(), "s2");
            let late = chora_kit::testing::created_by("s2", "slow", None, Some("t1"));
            construct.event(late).unwrap();
            assert!(construct.panes.iter().any(|p| p.window() == Some("s2")));
            let there = construct.window_in_use().as_deref() == Some("s2");
            assert_eq!(
                there, flies,
                "after {seconds} s, works in a window: {works}"
            );
        }
    }

    /// A program of the list came after 12 s: the camera flew into its
    /// window in the middle of a sentence, and the next words went there.
    /// It comes to its place, and a notice names it. A quick one, one for
    /// which the person waited, and one for nobody in a window take them.
    #[test]
    fn a_late_program_of_the_list_takes_nobody_who_types() {
        let cases = [
            ("t9", 12, true, false, false),
            ("t9", 2, true, false, true),
            ("t9", 12, true, true, true),
            ("t9", 12, false, false, true),
            ("t1", 12, true, false, false),
            ("t1", 2, true, false, true),
        ];
        for (token, seconds, works, asked, flies) in cases {
            let core = FakeCore::start();
            let mut construct = flavor(&core, "late-program");
            surface(&core.model(), "s1");
            construct.event(created("s1", None)).unwrap();
            if works {
                construct.fly_into_window("s1").unwrap();
                construct.land_now().unwrap();
            }
            construct.launcher = Some(("t1".into(), Some(1)));
            let since = Instant::now().checked_sub(Duration::from_secs(seconds));
            construct.launched = since;
            surface(&core.model(), "s2");
            let window = chora_kit::wm::Created {
                token: Some(token.into()),
                pid: (token == "t1").then_some(u32::MAX),
                asked,
                ..chora_kit::wm::Created::of(&created("s2", None)).unwrap()
            };
            construct.created(&window, true).unwrap();
            let case = format!("{token} after {seconds} s, works: {works}, asked: {asked}");
            assert!(construct.panes.iter().any(|p| p.window() == Some("s2")));
            let there = construct.window_in_use().as_deref() == Some("s2");
            assert_eq!(there, flies, "{case}");
            let told = construct.called.as_ref().is_some_and(|(w, _)| w == "s2");
            assert_eq!(told, !flies, "{case}");
        }
    }

    /// A late window that asks for full screen at once, or names its parent
    /// and its size only with its first picture, takes nobody either.
    #[test]
    fn what_a_late_window_says_afterwards_takes_nobody() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "late-says");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.fly_into_window("s1").unwrap();
        construct.land_now().unwrap();
        construct.launched = Instant::now().checked_sub(Duration::from_secs(12));
        surface(&core.model(), "s2");
        let late = chora_kit::testing::created_by("s2", "slow", None, Some("t9"));
        construct.event(late).unwrap();
        core.model().lock().unwrap().focuses.clear();
        let fills = Event::SurfaceRequested {
            surface: "s2".into(),
            request: SurfaceRequest::Fullscreen,
            output: None,
            asked: false,
        };
        let shows = Event::SurfaceChanged {
            surface: "s2".into(),
            app_id: Some("slow".into()),
            title: None,
            size: Some([300, 200]),
            decoration: None,
            parent: Some("s1".into()),
            fixed: true,
        };
        for event in [fills, shows] {
            construct.event(event).unwrap();
            assert_eq!(construct.window_in_use().as_deref(), Some("s1"));
        }
        let sent = core.model().lock().unwrap().focuses.clone();
        assert!(!sent.contains(&Some("s2".into())), "{sent:?}");
    }

    /// The time of a program counts from its start, which the list tells,
    /// not from the opening of the list, and not from a later start.
    #[test]
    fn a_program_of_the_list_is_as_late_as_its_own_start() {
        use chora_kit::{launcher::STARTS_HERE, runtime::Plugin as _};
        let core = FakeCore::start();
        let mut construct = flavor(&core, "told-start");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        for token in ["slow", "quick"] {
            let told = serde_json::json!({"token": token});
            construct.method(STARTS_HERE, told).unwrap();
        }
        let long_ago = Instant::now().checked_sub(Duration::from_secs(12));
        construct.starts[0].1 = long_ago.unwrap();
        construct.launched = long_ago;
        for (id, token, flies) in [("s2", "slow", false), ("s3", "quick", true)] {
            construct.fly_into_window("s1").unwrap();
            surface(&core.model(), id);
            let window = chora_kit::testing::created_by(id, token, None, Some(token));
            construct.event(window).unwrap();
            let there = construct.window_in_use().as_deref() == Some(id);
            assert_eq!(there, flies, "{token}");
        }
        assert!(construct.starts.is_empty(), "each start has one window");
    }

    /// The guard of co-27 (rv-2): an overlay shows a window that the core
    /// reserved for the manager below only when the window carries the
    /// token of a program it waits for. A stranger without a token, one
    /// with another token, and one right after a launch are no pane, even
    /// beside a waiting pane without a token (a plugin or a manager), and
    /// the waited program keeps waiting.
    #[test]
    fn an_overlay_shows_no_reserved_window_without_a_waited_token() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "overlay-stranger");
        construct.overlay = true;
        construct.launched = Some(std::time::Instant::now());
        let pane = |kind| crate::PaneFile {
            kind,
            command: Some("foot".into()),
            ..crate::PaneFile::default()
        };
        let waiting = [
            crate::Waiting::new(Some("t1".into()), pane(crate::Kind::Program)),
            crate::Waiting::new(None, pane(crate::Kind::Manager)),
        ];
        construct.waiting.extend(waiting);
        for (surface, token) in [("s1", None), ("s2", Some("t2"))] {
            surface_of(&core, surface);
            let event = chora_kit::testing::created_by(surface, "probe", Some("tiling"), token);
            construct.event(event).unwrap();
            let shown = construct.panes.iter().any(|p| p.window() == Some(surface));
            assert!(!shown, "{surface} with the token {token:?} is no pane");
            assert_eq!(owner(&core.model(), surface), None);
        }
        assert_eq!(construct.waiting.len(), 2, "the waited program still waits");
        assert_eq!(chora_kit::testing::phases(&core.model(), NAME).len(), 0);
    }

    /// A surface `id` that the core reserved for tiling.
    fn surface_of(core: &FakeCore, id: &str) {
        surface(&core.model(), id);
        core.model()
            .lock()
            .unwrap()
            .scene
            .reserve(id, Some("tiling"));
    }

    /// co-29: the window list opens under a pointer that stood still, so a
    /// row is hovered at once and the list is drawn again within its fade;
    /// the redraw carries on the fade for the time left. The list opened
    /// 60 ms ago, so the carried fade ends within 110 ms, where neither the
    /// stopped fade nor a fresh `FADE_IN` of 160 ms has reached 1 (rv-1).
    #[test]
    fn a_row_hovered_while_the_list_fades_in_leaves_it_fully_opaque() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "list-hover");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.open_list().unwrap();
        let back = std::time::Duration::from_millis(60);
        let list = construct.list.as_mut().unwrap();
        list.opened = list.opened.checked_sub(back).unwrap();
        core.model().lock().unwrap().scene.advance(60.0);
        construct
            .event(Event::PointerEntered {
                node: format!("{}0", crate::command::LIST_ROW),
                moved: false,
                injected: false,
            })
            .unwrap();
        let model = core.model();
        let mut model = model.lock().unwrap();
        model.scene.advance(110.0);
        let opacity = model.scene.node(crate::hud::LIST).unwrap().props.opacity;
        assert!(
            (opacity - 1.0).abs() < f64::EPSILON,
            "the list fades in for the time left, not anew: {opacity}"
        );
    }

    /// Round 2 of the simulated users (12-25): with one pane typed into, a
    /// click on another gave it the keys, but the ring stayed on the first
    /// until the next click, so the person typed into a window without it.
    #[test]
    fn the_ring_goes_with_the_keys_from_pane_to_pane() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "ring-goes");
        for id in ["s1", "s2"] {
            surface(&core.model(), id);
            construct.event(created(id, None)).unwrap();
        }
        construct.comes.clear();
        construct.unfilled.clear();
        for id in ["s1", "s2", "s1"] {
            let focus = chora_kit::testing::focus_changed(Some(id));
            construct.event(focus).unwrap();
            let named = construct.panes.iter().find(|p| p.window() == Some(id));
            let ring = construct.sent.as_ref().and_then(|look| look.focus.clone());
            assert_eq!(
                ring,
                named.map(|p| p.name.clone()),
                "the keys are with {id}"
            );
        }
    }

    /// The construct holds its own chords in the walk too: they did nothing
    /// while the launcher had the keyboard (round 2 of the simulated users,
    /// 12-25), and a press on its way while they were let go was lost
    /// (FLK-DOORS-CO).
    #[test]
    fn a_chord_of_the_construct_works_whatever_has_the_keyboard() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "chord-held");
        construct.regrab().unwrap();
        for chord in ["Super+space", "Super+F1", "Super+comma", "Super+a"] {
            assert!(construct.rt.holds(chord), "{chord} is not held");
        }
        assert!(construct.launched.is_none());
        construct
            .event(Event::InputKey {
                binding: "Super+space".into(),
                state: chora_scene::ipc::PressState::Pressed,
                injected: false,
            })
            .unwrap();
        assert!(construct.launched.is_some(), "the launcher starts");
    }

    /// co-hud-load r1: under load the scene animation lags the wall time.
    /// A redraw after the 160 ms of the fade asks for no fade, and the
    /// update of the redraw stops the one that runs, short of 1; the list
    /// stays at 0.97 for good (gate-construct-hud, Tab after a pane.move).
    #[test]
    fn a_row_hovered_after_the_fade_time_leaves_the_list_fully_opaque() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "list-hover-late");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.open_list().unwrap();
        let back = std::time::Duration::from_millis(200);
        let list = construct.list.as_mut().unwrap();
        list.opened = list.opened.checked_sub(back).unwrap();
        core.model().lock().unwrap().scene.advance(150.0);
        construct
            .event(Event::PointerEntered {
                node: format!("{}0", crate::command::LIST_ROW),
                moved: false,
                injected: false,
            })
            .unwrap();
        let model = core.model();
        let mut model = model.lock().unwrap();
        model.scene.advance(1000.0);
        let opacity = model.scene.node(crate::hud::LIST).unwrap().props.opacity;
        assert!(
            (opacity - 1.0).abs() < f64::EPSILON,
            "the list is opaque after its fade time: {opacity}"
        );
    }

    /// FLK-HUD-TAB: under load the core starts and steps the fade later
    /// than the plugin counts it, so a redraw can come when the plugin's
    /// clock says the 160 ms are over and the core's fade has 20 ms left.
    /// The redraw must not leave the list at the opacity of that moment
    /// (0.998 in the failing runs, where Tab then "opened no list").
    #[test]
    fn a_redraw_after_the_fade_time_leaves_a_late_list_fully_opaque() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "list-late");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.open_list().unwrap();
        let back = std::time::Duration::from_millis(200);
        let list = construct.list.as_mut().unwrap();
        list.opened = list.opened.checked_sub(back).unwrap();
        core.model().lock().unwrap().scene.advance(140.0);
        construct
            .event(Event::PointerEntered {
                node: format!("{}0", crate::command::LIST_ROW),
                moved: false,
                injected: false,
            })
            .unwrap();
        let model = core.model();
        let mut model = model.lock().unwrap();
        model.scene.advance(1000.0);
        let opacity = model.scene.node(crate::hud::LIST).unwrap().props.opacity;
        assert!(
            (opacity - 1.0).abs() < f64::EPSILON,
            "the redraw stopped the fade of the list: {opacity}"
        );
    }

    /// kit7-a2 (D116): a press on the window of a pane gives it the
    /// keyboard; a new window that comes as a pane without a flight takes
    /// the keyboard back to the walk, as a new window takes it in the
    /// other looks, so that Tab opens the window list and no key goes to
    /// the window pointed at before.
    #[test]
    fn a_new_pane_takes_the_keyboard_back_to_the_walk_after_a_press() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "press-then-new");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct
            .event(Event::PointerPressed {
                node: "s1".into(),
                button: 272,
                position: [0.0; 2],
                local: [0.0; 2],
                modifiers: Vec::new(),
                injected: false,
            })
            .unwrap();
        let last = || core.model().lock().unwrap().focuses.last().cloned();
        assert_eq!(last(), Some(Some("s1".into())), "the press");
        construct.event(focus_changed(Some("s1"))).unwrap();
        surface(&core.model(), "s2");
        construct.event(created("s2", None)).unwrap();
        assert!(Driven(&mut construct).has("s2"));
        assert_eq!(last(), Some(None), "the new pane gives no surface the keys");
        construct.event(focus_changed(None)).unwrap();
        let focus = construct.state().unwrap()["focus"].clone();
        assert_eq!(focus, serde_json::json!({"holder": NAME}), "the walk");
    }

    /// kit7-a2, rc-1 (D116): a window that the pressed window opens as its
    /// child (a dialog with an xdg parent) gets the keyboard, as in the
    /// other looks; a new window that is no child of it does not.
    #[test]
    fn a_dialog_of_the_pressed_window_gets_the_keyboard_and_an_unrelated_window_does_not() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "press-then-dialog");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct
            .event(Event::PointerPressed {
                node: "s1".into(),
                button: 272,
                position: [0.0; 2],
                local: [0.0; 2],
                modifiers: Vec::new(),
                injected: false,
            })
            .unwrap();
        construct.event(focus_changed(Some("s1"))).unwrap();
        let last = || core.model().lock().unwrap().focuses.last().cloned();
        surface(&core.model(), "s2");
        construct.event(created_child("s2", "s1")).unwrap();
        assert!(Driven(&mut construct).has("s2"));
        assert_eq!(last(), Some(Some("s2".into())), "the dialog gets the keys");
        construct.event(focus_changed(Some("s2"))).unwrap();
        surface(&core.model(), "s3");
        construct.event(created("s3", None)).unwrap();
        assert_eq!(
            last(),
            Some(Some("s2".into())),
            "an unrelated window leaves them with the dialog"
        );
    }

    /// A dialog of the window that the camera is in (the first save, or
    /// "Save changes?" at the end) blocks that window, so the camera and the
    /// keyboard go into the dialog, and back into the window when it closes,
    /// also from a dialog of a dialog.
    #[test]
    fn the_camera_goes_into_a_dialog_of_its_window_and_back_after_it() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "flown-then-dialog");
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct.fly_in(0).unwrap();
        construct.flown = crate::camera::take_flight(&mut construct.glide);
        construct.event(focus_changed(Some("s1"))).unwrap();
        let back = construct.stand();
        let last = || core.model().lock().unwrap().focuses.last().cloned();
        for (child, parent) in [("s2", "s1"), ("s3", "s2")] {
            surface(&core.model(), child);
            construct.event(created_child(child, parent)).unwrap();
            construct.event(focus_changed(Some(child))).unwrap();
            assert_eq!(construct.inside().as_deref(), Some(child));
            assert_eq!(last(), Some(Some(child.into())), "{child} has the keys");
        }
        for (child, parent) in [("s3", "s2"), ("s2", "s1")] {
            let surface = child.to_owned();
            construct
                .event(Event::SurfaceDestroyed { surface })
                .unwrap();
            assert_eq!(construct.inside().as_deref(), Some(parent));
            assert_eq!(last(), Some(Some(parent.into())), "{parent} has them again");
        }
        assert_eq!(construct.stand(), back, "the step back stays where it was");
    }

    /// The user Marek (12-30, C1): on the step back out of a window the
    /// first window came under the pointer that stood still, and it had the
    /// mark in place of the window in use. Only a hand that moves the
    /// pointer marks another one.
    #[test]
    fn the_window_stepped_out_of_stays_marked_under_a_resting_pointer() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "marked-after-out");
        for id in ["s1", "s2"] {
            surface(&core.model(), id);
            construct.event(created(id, None)).unwrap();
        }
        construct.pointer = Some([640.0, 400.0]);
        construct.fly_in(1).unwrap();
        construct.flown = crate::camera::take_flight(&mut construct.glide);
        construct.event(focus_changed(Some("s2"))).unwrap();
        construct.fly_out().unwrap();
        construct.pose = construct.target();
        for (moved, marked) in [(false, 1), (true, 0)] {
            let node = "s1".to_owned();
            construct.event(Event::PointerLeft { node }).unwrap();
            construct
                .event(Event::PointerEntered {
                    node: "s1".into(),
                    moved,
                    injected: false,
                })
                .unwrap();
            assert_eq!(construct.focus(), Some(marked), "moved: {moved}");
        }
    }

    /// A pane past the leash, where the close of a cube leaves some.
    fn past_the_leash(construct: &mut Construct, i: usize, x: f64) {
        construct.panes[i].at = [x, construct.radius() * 1.2];
        construct.comes.clear();
        construct.unfilled.clear();
    }

    /// The user Marek (12-30, C2 and C4): a click on a window that a cube
    /// had moved past the leash gave it the keyboard, but no frame, and it
    /// stayed pale in the fog, while the one in the middle looked active.
    /// The next move of the camera even took the keyboard away.
    #[test]
    fn a_far_window_with_the_keyboard_is_marked_and_keeps_it() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "far-marked");
        for id in ["s1", "s2"] {
            surface(&core.model(), id);
            construct.event(created(id, None)).unwrap();
        }
        past_the_leash(&mut construct, 1, 900.0);
        construct.event(focus_changed(Some("s2"))).unwrap();
        construct.walk_keys = false;
        construct.frame().unwrap();
        let marked = |c: &Construct| c.sent.as_ref().and_then(|look| look.focus.clone());
        assert_eq!(marked(&construct), Some(construct.panes[1].name.clone()));
        construct.unseen_focus_to_walk().unwrap();
        assert_eq!(construct.typed_into(), Some(1), "it keeps the keyboard");
    }

    /// The user Marek (12-30, C5): after three closes `Super+x` said that
    /// no window is marked, with the fourth in plain view past the leash.
    /// The nearest window on the screen is marked, a near one first.
    #[test]
    fn the_last_window_in_view_is_marked_however_far_it_stands() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "far-last");
        for id in ["s1", "s2"] {
            surface(&core.model(), id);
            construct.event(created(id, None)).unwrap();
        }
        past_the_leash(&mut construct, 0, 0.0);
        construct.panes[1].at = [700.0, 2000.0];
        assert_eq!(construct.focus(), Some(1), "the near one comes first");
        construct
            .event(Event::SurfaceDestroyed {
                surface: "s2".into(),
            })
            .unwrap();
        assert_eq!(construct.focus(), Some(0), "then the far one");
    }

    /// A new pane that is the child of a window other than the pressed
    /// one is no child of it: the keys go back to the walk.
    #[test]
    fn a_child_of_another_window_gives_the_keyboard_to_the_walk() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "press-then-other-child");
        for id in ["s1", "s2"] {
            surface(&core.model(), id);
            construct.event(created(id, None)).unwrap();
        }
        construct
            .event(Event::PointerPressed {
                node: "s1".into(),
                button: 272,
                position: [0.0; 2],
                local: [0.0; 2],
                modifiers: Vec::new(),
                injected: false,
            })
            .unwrap();
        construct.event(focus_changed(Some("s1"))).unwrap();
        surface(&core.model(), "s3");
        construct.event(created_child("s3", "s2")).unwrap();
        let last = core.model().lock().unwrap().focuses.last().cloned();
        assert_eq!(last, Some(None));
    }

    /// A new pane leaves the keyboard where another window manager put
    /// it: the construct takes it only from its own window.
    #[test]
    fn a_new_pane_leaves_a_foreign_focus() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "foreign-then-new");
        construct.event(focus_changed(Some("x1"))).unwrap();
        let before = core.model().lock().unwrap().focuses.len();
        surface(&core.model(), "s2");
        construct.event(created("s2", None)).unwrap();
        assert_eq!(core.model().lock().unwrap().focuses.len(), before);
    }

    /// The views and the faces of the cube stay as they are while
    /// windows come and go: a window that closes takes only its own pane.
    #[test]
    fn the_views_stay_while_windows_come_and_go() {
        let core = FakeCore::start();
        let mut construct = flavor(&core, "faces");
        let before = construct.state().unwrap()["views"].clone();
        surface(&core.model(), "s1");
        construct.event(created("s1", None)).unwrap();
        construct
            .event(Event::SurfaceDestroyed {
                surface: "s1".into(),
            })
            .unwrap();
        assert_eq!(construct.state().unwrap()["views"], before);
    }
}
