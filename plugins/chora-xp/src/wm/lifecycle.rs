//! The life of a window of xp (WM1d): the windows that it owns come and
//! go through `kit::wm::book`. The book decides which surfaces are free
//! for xp (the claim filter) and keeps where each came from; xp attaches
//! them with their frames and answers each proposal with `confirm` or
//! `refused`. What a window does once it is xp's (the frame, the focus,
//! the taskbar) stays in `windows.rs`.

use super::{NAME, Wm};
use chora_kit::{
    give::Give,
    wm::{Change, Created, Origin, Phase, Why},
};
use chora_scene::{
    Command, Event,
    ipc::{ClientError, RpcError},
};

use serde_json::Value;

/// How a new window meets the person.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Comes {
    /// Without the keyboard.
    Aside,
    /// As the window in use, under the menu that is open: the menu has the
    /// keyboard until it shuts.
    UnderAMenu,
    /// With the keyboard; the menus shut, as they would cover it (sd-h2).
    OnTop,
}

impl Wm {
    /// A surface was created: the book says whether it is free for xp.
    pub(super) fn window_created(&mut self, created: &Created) -> Result<(), ClientError> {
        let changes = self.book.claim(
            &created.surface,
            created.to.as_deref(),
            created.token.clone(),
        );
        self.settle(changes, Some(created))
    }

    /// A surface lost its parent and owner, or closed: an own window
    /// leaves xp, and a detached one comes back as a proposal, as the
    /// core says that it is free again.
    pub(super) fn window_left(&mut self, event: &Event) -> Result<(), ClientError> {
        if self.stale_detach(event) {
            return Ok(());
        }
        let changes = self.book.apply(event);
        self.settle(changes, None)
    }

    /// Whether a `surface.detached` of an own window is stale (rcrr10-1):
    /// the core still shows the window as xp's, as xp took it after the
    /// event was sent, for example a window reserved for xp that its start
    /// adopted before the event of the reservation came. Forgetting it
    /// would remove its frame and free it in the core.
    fn stale_detach(&mut self, event: &Event) -> bool {
        let Event::SurfaceDetached { surface } = event else {
            return false;
        };
        if !self.book.has(surface) {
            return false;
        }
        let node = self.rt.conn.query(&format!("id:{surface}")).ok();
        let owner = node.and_then(|n| n.into_iter().next()?.owner);
        owner.as_deref() == Some(NAME)
    }

    /// Does what the book says, in order. `facts` are what the core said
    /// of a created surface; a proposal without them asks the core.
    pub(super) fn settle(
        &mut self,
        changes: Vec<Change>,
        facts: Option<&Created>,
    ) -> Result<(), ClientError> {
        for change in changes {
            match change {
                Change::Adopt { id, origin } => {
                    let (app_id, title) = facts
                        .filter(|created| created.surface == id)
                        .map_or((None, None), |c| (c.app_id.clone(), c.title.as_deref()));
                    let parent = facts
                        .filter(|created| created.surface == id)
                        .and_then(|created| created.parent.clone());
                    let mut comes = facts
                        .filter(|created| created.surface == id)
                        .map_or(Comes::OnTop, |created| self.comes(created));
                    let late = comes == Comes::Aside;
                    let keys = !late && self.takes_keys(&origin);
                    if !keys {
                        comes = Comes::Aside;
                    }
                    let next = match self.adopt(&id, (app_id, title), parent, comes) {
                        Ok(true) => self.book.confirm_keys(&id, keys),
                        Ok(false) => self.book.refused(&id),
                        Err(err) => {
                            self.book.refused(&id);
                            return Err(err);
                        }
                    };
                    if late {
                        let commands = self.behind_the_focused(&id);
                        self.apply(commands)?;
                    }
                    self.settle(next, facts)?;
                }
                Change::Forget {
                    why: Why::Given(_), ..
                } => {}
                Change::Forget { id, .. } => {
                    let commands = self.forget(&id);
                    self.apply(commands)?;
                }
                Change::Phase { id, phase } => self.tell_phase(&id, phase),
                Change::Apply(commands) => self.apply(commands)?,
            }
        }
        Ok(())
    }

    /// How a new window meets the person: aside when it is late and they
    /// work in another window ([`Created::late`]), and else under a menu that they opened
    /// after its start. A start from a menu shuts that menu, so an open one
    /// came after a start that is not the last thing that they asked for.
    fn comes(&mut self, created: &Created) -> Comes {
        let in_use = self.focus.core().is_some() || self.launches.in_use();
        match self.launches.late(created) {
            Some(true) if in_use => Comes::Aside,
            Some(_) if !created.asked => Comes::UnderAMenu,
            _ => Comes::OnTop,
        }
    }

    /// Whether a window that comes from `origin` takes the keyboard: a
    /// window given in does not while a window or the desktop of another
    /// look holds it, as the giver keeps it on the output where the person
    /// is when it sends a window to xp on another output (D119,
    /// [`chora_kit::wm::focus::Focus::takes_given`]). Another node, as the
    /// walk of the construct, holds it only for a moment. No window that xp
    /// takes again at its start does while the person is in another look.
    fn takes_keys(&self, origin: &Origin) -> bool {
        if self.arrival == super::Arrival::Returns {
            return false;
        }
        *origin != Origin::Given || self.focus.takes_given(NAME, |s| self.index(s).is_some())
    }

    /// `window.give`: with `stay` and without a drag, a give of the person
    /// ([`Self::give_kept`]); else as [`Self::give_dragged`].
    pub(super) fn give_call(
        &mut self,
        Give {
            surface,
            to,
            grab,
            stay,
        }: Give,
    ) -> Result<(Value, Vec<Command>), RpcError> {
        if stay && grab.is_none() {
            return self.give_kept(&surface, &to);
        }
        self.give_dragged(&surface, &to, grab)
    }

    /// A give of the person (a give key, the rows "window to" of the
    /// Control Panel, D119): as [`Self::give`], and the keyboard stays
    /// with xp when `to` is on another output ([`Self::keep_keys`]); when
    /// the give fails, the window takes the keyboard back.
    pub(super) fn give_kept(
        &mut self,
        surface: &str,
        to: &str,
    ) -> Result<(Value, Vec<Command>), RpcError> {
        let kept = self.keep_keys(surface, to)?;
        let given = self.give(surface, to);
        if given.is_err() && kept {
            let back = self.focus(Some(surface));
            self.apply(back).map_err(|e| RpcError::rejected(&e))?;
        }
        given
    }

    /// Before the focused window goes to a look whose claim lies on no part
    /// of its output, the window below it takes the keyboard, or without
    /// one the desktop of xp, its root node, in a transaction of its own,
    /// so that the receiver hears of the holder before the window comes
    /// (D119). A query that fails keeps nothing. True when xp kept it.
    fn keep_keys(&mut self, surface: &str, to: &str) -> Result<bool, RpcError> {
        let held = self.is_active(surface) && !self.focus_away() && !self.node_away();
        let output = self.output_of(surface).filter(|_| held);
        let screen = output.and_then(|o| self.screens.named(&o));
        let Some(area) = screen.map(super::Screen::area) else {
            return Ok(false);
        };
        if self
            .rt
            .conn
            .claims_over(to, area.map(f64::from))
            .unwrap_or(true)
        {
            return Ok(false);
        }
        let mut commands = self.focus_after(surface);
        if self.focused.is_none() && !self.panel_active() {
            commands.push(Command::FocusNode {
                node: Some(NAME.into()),
            });
        }
        self.apply(commands).map_err(|e| RpcError::rejected(&e))?;
        Ok(true)
    }

    /// Emits `xp.window` for a phase, with the frame of the window while
    /// it shows. A refused emit only logs.
    pub(super) fn tell_phase(&mut self, surface: &str, phase: Phase) {
        let rect = (self.index(surface))
            .filter(|&i| self.windows[i].shown)
            .map(|i| self.windows[i].rect().map(f64::from));
        let emit = self.book.phase_event(surface, phase, rect);
        if let Err(err) = self.rt.conn.call::<_, Value>("events.emit", emit) {
            crate::log::log_warn!("xp.window: {err}");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use chora_kit::{
        give::Windows as _,
        runtime::Plugin as _,
        testing::{
            FakeCore, Model, Script, Subject, created, focus_changed, owner, phases, surface,
        },
        wm::lodging::Lodging,
    };
    use chora_scene::{
        Command, Event, NodeKind, OutputInfo, PropsUpdate, ROOT, SurfaceInfo, SurfaceRequest,
    };
    use serde_json::Value;

    use crate::wm::{NAME, Wm, tests::wm_on_kit_core, tests_moved::fake_output};

    /// xp under the script of the life of a window.
    struct Driven<'a>(&'a mut Wm);

    impl Subject for Driven<'_> {
        fn hear(&mut self, event: Event) {
            self.0.event(event).unwrap();
        }

        fn has(&self, surface: &str) -> bool {
            self.0.has(surface)
        }

        fn give(&mut self, surface: &str, to: &str) -> bool {
            self.0.hand(surface, to).is_ok()
        }
    }

    /// The script that every look runs: create, refused attach, reserved
    /// for another window manager, detach (xp attaches the window anew),
    /// destroy, output removed (the windows stay), give in, refused give
    /// out, give out.
    #[test]
    fn xp_runs_the_script_of_the_life_of_a_window() {
        let core = FakeCore::start();
        let mut xp = wm_on_kit_core(&core, "script");
        Script::new(&core, NAME)
            .beside("mc")
            .run(&mut Driven(&mut xp), "test");
    }

    /// The origin that the state tells of a window.
    fn origin(xp: &Wm, id: &str) -> Value {
        let state = xp.state().unwrap();
        let windows = state["windows"].as_array().unwrap();
        windows.iter().find(|w| w["surface"] == id).unwrap()["origin"].clone()
    }

    /// The state tells where a window came from, and no token.
    #[test]
    fn the_state_tells_the_origin_of_a_window() {
        let core = FakeCore::start();
        let mut xp = wm_on_kit_core(&core, "origin");
        surface(&core.model(), "s1");
        xp.event(created("s1", None)).unwrap();
        surface(&core.model(), "s2");
        core.model().lock().unwrap().scene.reserve("s2", Some(NAME));
        xp.event(created("s2", Some(NAME))).unwrap();
        assert_eq!(origin(&xp, "s1"), "new");
        assert_eq!(origin(&xp, "s2"), "new");
        let state = xp.state().unwrap();
        assert!(!state.to_string().contains("t1"), "no token: {state}");
    }

    /// D119, ti-57: a window given to xp while a window of another look
    /// holds the keyboard (tiling kept it on the output where the person
    /// is) comes without the keyboard: xp does not focus it and holds
    /// none. Without another holder the next window given in takes the
    /// keyboard, as before.
    #[test]
    fn a_window_given_in_leaves_the_keyboard_with_another_holder() {
        let core = FakeCore::start();
        let mut xp = wm_on_kit_core(&core, "given-keys");
        let model = core.model();
        surface(&model, "s9");
        xp.event(focus_changed(Some("s9"))).unwrap();
        surface(&model, "s1");
        model.lock().unwrap().scene.reserve("s1", Some(NAME));
        xp.event(Event::SurfaceDetached {
            surface: "s1".into(),
        })
        .unwrap();
        assert!(xp.has("s1"), "xp took the window");
        assert_eq!(origin(&xp, "s1"), "given");
        let focused = model
            .lock()
            .unwrap()
            .scene
            .focused_surface()
            .map(String::from);
        assert_ne!(
            focused.as_deref(),
            Some("s1"),
            "xp focused the window given in"
        );
        let state = xp.state().unwrap();
        assert_eq!(state["focus"]["holder"], Value::Null, "{}", state["focus"]);

        xp.event(focus_changed(None)).unwrap();
        surface(&model, "s2");
        model.lock().unwrap().scene.reserve("s2", Some(NAME));
        xp.event(Event::SurfaceDetached {
            surface: "s2".into(),
        })
        .unwrap();
        let focused = model
            .lock()
            .unwrap()
            .scene
            .focused_surface()
            .map(String::from);
        assert_eq!(focused.as_deref(), Some("s2"));
    }

    /// rcrr10-1: a window that the construct gave to xp while xp was
    /// starting. The core reserved it for xp and sends the reservation as
    /// `surface.detached`; xp's start (`adopt_all`) took the window before
    /// that event came. The event is stale then: the core still shows the
    /// window as xp's. xp keeps the window and its frame. Forgetting it
    /// would remove the frame, the core would free the window and tell
    /// every look so, xp would take it anew and forget it at the next
    /// event, until another look took it (a cube turn found it a pane).
    #[test]
    fn a_stale_detach_of_a_window_that_xp_took_at_its_start_keeps_it() {
        let core = FakeCore::start().selecting();
        let model = core.model();
        mapped(&model, "s1");
        model.lock().unwrap().scene.reserve("s1", Some(NAME));
        let mut xp = wm_on_kit_core(&core, "stale-detach");
        let output = chora_kit::testing::output("X");
        xp.event(Event::OutputChanged { output }).unwrap();
        xp.adopt_all().unwrap();
        assert_eq!(owner(&model, "s1").as_deref(), Some(NAME), "xp took s1");
        let frame = crate::decoration::group_id("s1");
        let removed = core.record(move |method, params| {
            let gone = method == "scene.apply"
                && (params["commands"].as_array().into_iter().flatten())
                    .any(|c| c["remove"]["id"] == frame.as_str());
            gone.then(|| "frame removed".to_owned())
        });
        xp.event(Event::SurfaceDetached {
            surface: "s1".into(),
        })
        .unwrap();
        assert!(xp.has("s1"), "xp let s1 go");
        assert_eq!(owner(&model, "s1").as_deref(), Some(NAME));
        assert!(
            removed.lock().unwrap().is_empty(),
            "a stale detach removed the frame of s1, which frees the window"
        );
    }

    /// xp on output X (0..1280) beside tiling, whose claim lies on the
    /// output to the right; xp has the windows s1 and s2, s2 focused. The
    /// connection of tiling must stay open for the gives.
    fn beside_tiling(core: &FakeCore, tag: &str) -> (Wm, chora_kit::conn::Conn) {
        let output = chora_scene::OutputInfo {
            name: "X".into(),
            position: [0, 0],
            size: [1280, 800],
            scale: 1.0,
            camera: chora_scene::Transform::default(),
            work_area: [0, 0, 1280, 800],
            default_work_area: [0, 0, 1280, 800],
            is_virtual: None,
            owner: None,
        };
        core.outputs(serde_json::json!([output]));
        let mut tiling = core.connect("tiling");
        let claim = PropsUpdate {
            claim: Some(Some([1280.0, 0.0, 1280.0, 800.0])),
            ..PropsUpdate::default()
        };
        let group = Command::Create {
            id: "tiling".into(),
            kind: NodeKind::Group,
            parent: ROOT.into(),
            props: claim,
        };
        tiling.apply(vec![group]).unwrap();
        let mut xp = wm_on_kit_core(core, tag);
        for id in ["s1", "s2"] {
            mapped(&core.model(), id);
            xp.event(created(id, None)).unwrap();
            let i = xp.index(id).unwrap();
            xp.windows[i].shown = true;
        }
        (xp, tiling)
    }

    /// rtf1-2: `Super+Alt+1` is a give of the person, who looks at xp: the window goes to tiling on
    /// another output and the keyboard stays with xp, on the window below
    /// it, and after the last window on the desktop of xp (its root node),
    /// each before the window goes.
    #[test]
    fn the_key_that_gives_a_window_leaves_the_keyboard_with_xp() {
        let core = FakeCore::start().selecting();
        let model = core.model();
        let (mut xp, _tiling) = beside_tiling(&core, "row-keep");
        let focused = || {
            model
                .lock()
                .unwrap()
                .scene
                .focused_surface()
                .map(String::from)
        };
        assert_eq!(
            focused().as_deref(),
            Some("s2"),
            "s2 has the keyboard first"
        );
        for (window, kept) in [("s2", "focus"), ("s1", "focus_node")] {
            let sent = core.record(|method, params| {
                (method == "scene.apply").then(|| params["commands"].to_string())
            });
            chora_kit::give::focused(&mut xp, "tiling").unwrap();
            let to = |id: &str| {
                model
                    .lock()
                    .unwrap()
                    .scene
                    .node(id)
                    .and_then(|n| n.to.clone())
            };
            assert_eq!(to(window).as_deref(), Some("tiling"), "{window} went");
            let sent = sent.lock().unwrap().join("\n");
            let give = sent.find(&format!(r#"{{"remove":{{"id":"{window}","to":"tiling"}}"#));
            let keep = sent.find(&format!(r#"{{"{kept}":"#));
            assert!(
                give.is_some() && keep.is_some_and(|k| Some(k) < give),
                "xp keeps the keyboard with {kept} before {window} goes: {sent}"
            );
            let state = xp.state().unwrap();
            assert_eq!(state["focus"]["holder"], NAME, "{}", state["focus"]);
        }
        assert_eq!(
            focused(),
            None,
            "the last window went, the desktop of xp holds"
        );
    }

    /// A surface of the core with a size, as a client that mapped it.
    fn mapped(model: &Model, id: &str) {
        let info = SurfaceInfo {
            app_id: Some("probe".into()),
            size: Some([200, 100]),
            ..SurfaceInfo::default()
        };
        model.lock().unwrap().scene.add_surface(id, info);
    }

    /// What the binary of 29e2cd77 left in the meta of a group before its
    /// restart: the same keys and the same JSON.
    fn left_by_the_old_binary(core: &FakeCore) {
        let model = core.model();
        let meta = |json: &str| PropsUpdate {
            meta: Some(BTreeMap::from([("xp".to_owned(), json.to_owned())])),
            ..PropsUpdate::default()
        };
        let group = |id: &str, parent: &str, json: &str| Command::Create {
            id: id.into(),
            kind: NodeKind::Group,
            parent: parent.into(),
            props: meta(json),
        };
        let mut commands = vec![group("xp", ROOT, "1")];
        let windows = [
            (
                "s1",
                r#"{"frame":[300,120,216,130],"desktop":1,"restore":null,"z":2,"opened":1,"minimized":false}"#,
            ),
            (
                "s2",
                r#"{"frame":[40,60,216,130],"desktop":1,"restore":null,"z":0,"opened":2,"minimized":true}"#,
            ),
            (
                "s3",
                r#"{"frame":[500,200,216,130],"desktop":0,"restore":null,"z":1,"opened":0,"minimized":false}"#,
            ),
        ];
        for (id, json) in windows {
            mapped(&model, id);
            let node = format!("xp-win-{id}");
            commands.push(group(&node, "xp", json));
            commands.push(Command::Attach {
                surface: id.into(),
                parent: node,
            });
        }
        core.connect("xp").apply(commands).unwrap();
    }

    /// xp after a restart: the kept windows of the old binary, one that
    /// appeared meanwhile, and one that the core reserved for mc.
    fn restarted(tag: &str) -> (FakeCore, Wm) {
        let core = FakeCore::start().selecting();
        left_by_the_old_binary(&core);
        mapped(&core.model(), "s4");
        mapped(&core.model(), "s5");
        core.model().lock().unwrap().scene.reserve("s5", Some("mc"));
        let xp = wm_on_kit_core(&core, tag);
        (core, xp)
    }

    /// The window was on the screen of an xp beside the construct as its
    /// cable was pulled: xp kept it with the keyboard, and it showed nowhere.
    /// It is free now for the look that has a screen, and comes back with the
    /// screen of xp when nobody took it. An xp of all screens
    /// has none for a moment only, and keeps its windows.
    #[test]
    fn an_xp_of_one_screen_lets_its_windows_go_with_it() {
        for certain in [true, false] {
            let core = FakeCore::start().selecting();
            let output = chora_kit::testing::output("X");
            core.outputs(serde_json::json!([output]));
            let mut xp = wm_on_kit_core(&core, &format!("screen-gone-{certain}"));
            let name = output.name.clone();
            if certain {
                xp.book =
                    chora_kit::wm::Book::new(NAME, true).with_groups(crate::decoration::GROUP);
                xp.book.set_output(&name);
            }
            let all = ["s1", "s2", "s3"];
            for id in all {
                surface(&core.model(), id);
                xp.event(created(id, None)).unwrap();
            }
            xp.event(Event::OutputRemoved { name }).unwrap();
            {
                let model = core.model();
                let mut model = model.lock().unwrap();
                let node = |id: &str| model.scene.node(id).cloned().unwrap();
                assert_eq!(all.map(|id| node(id).owner.is_none()), [certain; 3]);
                assert_eq!(node(NAME).props.claim.is_none(), certain);
                assert!(!certain || model.scene.focused_node().is_none());
                if certain {
                    model.scene.reserve("s2", Some("construct"));
                }
            }
            assert_eq!(xp.windows.is_empty(), certain);
            xp.event(Event::OutputChanged { output }).unwrap();
            let has = all.map(|id| xp.windows.iter().any(|w| w.surface == id));
            assert_eq!(has, [true, !certain, true], "its screen is back");
        }
    }

    /// The screen of an xp beside another look went, and nobody has the
    /// keyboard: xp, which shows nowhere, leaves it alone.
    #[test]
    fn an_xp_without_a_screen_asks_for_no_keyboard() {
        let core = FakeCore::start().selecting();
        let mut xp = wm_on_kit_core(&core, "no-screen-no-keys");
        let mut asks = |certain| {
            xp.book = chora_kit::wm::Book::new(NAME, certain);
            xp.focused = None;
            let asks = matches!(xp.desktop_keys(), Command::FocusNode { node: Some(_) });
            let says = xp.state().unwrap()["focus"]["holder"] == NAME;
            assert_eq!(asks, says);
            asks
        };
        assert!(asks(false), "the desktop has it on a screen");
        assert!(!asks(true));
    }

    /// The person wrote in the construct on their first screen when xp on the
    /// second one crashed: xp came back and gave the keyboard to a window of
    /// its own, and the rest of their words went into it.
    #[test]
    fn a_restart_leaves_the_keyboard_with_another_look() {
        for theirs in [false, true] {
            let core = FakeCore::start().selecting();
            left_by_the_old_binary(&core);
            if theirs {
                mapped(&core.model(), "letter");
                let claim = Command::Create {
                    id: "construct".into(),
                    kind: NodeKind::Group,
                    parent: ROOT.into(),
                    props: PropsUpdate {
                        claim: Some(Some([800.0, 0.0, 800.0, 600.0])),
                        ..PropsUpdate::default()
                    },
                };
                let attach = Command::Attach {
                    surface: "letter".into(),
                    parent: "construct".into(),
                };
                let focus = chora_kit::wm::focus::give("letter");
                let commands = vec![claim, attach, focus];
                core.connect("construct").apply(commands).unwrap();
            }
            let xp = wm_on_kit_core(&core, "restart-keys");
            assert!(xp.windows.len() > 1);
            assert_eq!(xp.joined(), theirs);
            let model = core.model();
            let model = model.lock().unwrap();
            let has = model.scene.focused_surface();
            assert_eq!(has == Some("letter"), theirs, "{has:?}");
            let moved = model.focuses.len() > 1;
            assert_eq!(moved, !theirs, "{:?}", model.focuses);
        }
    }

    /// A restart reads the meta that the binary of 29e2cd77 wrote: the
    /// windows come back by their stacking order, frame, desktop and
    /// minimized state, and the taskbar keeps its order, with a window
    /// that appeared meanwhile after the kept ones.
    #[test]
    fn a_restart_reads_the_meta_of_the_old_binary() {
        let (_core, xp) = restarted("restart-meta");
        let order: Vec<&str> = xp.windows.iter().map(|w| w.surface.as_str()).collect();
        assert_eq!(order[..3], ["s2", "s3", "s1"], "the stacking order");
        assert_eq!(xp.opened, ["s3", "s1", "s2", "s4"], "the taskbar order");
        let at = |id: &str| xp.windows[xp.index(id).unwrap()].pos;
        assert_eq!(at("s1"), [300, 120]);
        assert_eq!(at("s3"), [500, 200]);
        assert!(xp.windows[xp.index("s2").unwrap()].minimized);
        assert_eq!(xp.desktop, 1, "the desktop of the root group");
    }

    /// xp ends without a word, as on `kill -KILL`, and starts again: each
    /// window is on its screen and its desktop, at its place, maximized, on the
    /// full screen or minimized as before, in the same order, and one whose
    /// screen is away still goes home when that is back.
    #[test]
    fn a_crash_leaves_every_window_where_it_was() {
        let core = FakeCore::start().selecting();
        let far = OutputInfo {
            name: "Y".into(),
            position: [1280, 0],
            work_area: [1280, 0, 1280, 800],
            default_work_area: [1280, 0, 1280, 800],
            ..fake_output()
        };
        core.outputs(serde_json::json!([fake_output(), far]));
        let mut xp = wm_on_kit_core(&core, "crash");
        let marks = |core: &FakeCore| {
            let marked = "meta:xp=window".parse().unwrap();
            core.model().lock().unwrap().scene.query(&marked).len()
        };
        for id in ["s1", "s2", "s3", "s4", "s5"] {
            mapped(&core.model(), id);
            xp.event(created(id, None)).unwrap();
        }
        let at = |xp: &Wm, id: &str| xp.index(id).unwrap();
        for (id, pos) in [("s1", [1500, 90]), ("s2", [1600, 50]), ("s3", [1700, 70])] {
            let i = at(&xp, id);
            xp.windows[i].pos = pos;
        }
        xp.toggle_maximize("s2");
        xp.request("s3", SurfaceRequest::Fullscreen);
        xp.minimize("s4");
        let s5 = at(&xp, "s5");
        xp.windows[s5].desktop = 2;
        let lodger = at(&xp, "s1");
        let seat = xp.windows[lodger].seat("Z", [2560, 0, 1280, 800]);
        let spot = xp.windows[lodger].spot();
        Lodging::lodge(&mut xp.windows[lodger].away, seat, &spot, spot);
        mapped(&core.model(), "s6");
        xp.event(created("s6", None)).unwrap();
        let s6 = at(&xp, "s6");
        xp.windows[s6].size = None;
        xp.windows[s6].pos = [1280, 0];
        xp.windows[s6].fill([1280, 0, 1280, 800]);
        xp.activate("s1");
        let marked = marks(&core);
        xp.tell_parts();
        assert_eq!((marks(&core), marked), (6, 6), "the mark of a window stays");
        let told = |xp: &Wm| -> Vec<_> {
            let windows = xp.windows.iter();
            windows
                .map(|w| {
                    let place = (w.rect(), w.restore, w.fullscreen, w.away.clone());
                    (w.surface.clone(), place, w.minimized, w.desktop)
                })
                .collect()
        };
        let before = (told(&xp), xp.opened.clone());
        drop(xp);
        let again = wm_on_kit_core(&core, "crash-again");
        assert_eq!((told(&again), again.opened.clone()), before);
    }

    /// The person shows the desktop, xp dies and starts again: the windows
    /// stay away, and the same key brings them back in their order, but not one
    /// that was minimized before.
    #[test]
    fn show_desktop_brings_its_windows_back_after_a_crash() {
        let core = FakeCore::start().selecting();
        core.outputs(serde_json::json!([fake_output()]));
        let mut xp = wm_on_kit_core(&core, "crash-desktop");
        for id in ["s1", "s2", "s3"] {
            mapped(&core.model(), id);
            xp.event(created(id, None)).unwrap();
        }
        xp.minimize("s1");
        xp.activate("s2");
        let toggle = |xp: &mut Wm| {
            let commands = xp.toggle_desktop();
            xp.apply(commands).unwrap();
            let shown = xp.windows.iter().filter(|w| !w.minimized);
            shown.map(|w| w.surface.clone()).collect::<Vec<_>>()
        };
        assert_eq!(toggle(&mut xp), Vec::<String>::new());
        xp.tell_parts();
        drop(xp);
        let mut again = wm_on_kit_core(&core, "crash-desktop-again");
        assert!(again.windows.iter().all(|w| w.minimized), "still away");
        assert_eq!(toggle(&mut again), ["s3", "s2"]);
        assert_eq!(again.focused.as_deref(), Some("s2"));
    }

    /// A crash while the windows float, hidden in their groups, or while a
    /// window lodges whose screen then comes back: the windows show, and at
    /// home.
    #[test]
    fn a_crash_leaves_no_window_hidden_or_away() {
        let core = FakeCore::start().selecting();
        let face = OutputInfo {
            is_virtual: Some(true),
            ..fake_output()
        };
        core.outputs(serde_json::json!([face]));
        let mut xp = wm_on_kit_core(&core, "crash-floats");
        mapped(&core.model(), "s1");
        xp.event(created("s1", None)).unwrap();
        let home = [600, 300];
        xp.windows[0].pos = home;
        let seat = xp.windows[0].seat("X", xp.work_area());
        xp.windows[0].pos = [40, 40];
        let spot = xp.windows[0].spot();
        Lodging::lodge(&mut xp.windows[0].away, seat, &spot, spot);
        xp.method(
            "windows.float",
            serde_json::json!({"output": "X", "on": true}),
        )
        .unwrap();
        let opacity = || {
            let model = core.model();
            let model = model.lock().unwrap();
            model.scene.node("xp-win-s1").unwrap().props.opacity
        };
        assert!(opacity() < 0.1, "it floats");
        drop(xp);
        let again = wm_on_kit_core(&core, "crash-floats-again");
        assert!(opacity() > 0.9, "it shows");
        assert_eq!(again.windows[0].pos, home);
    }

    /// A window that comes back exactly as it left is written again, for its
    /// new nodes.
    #[test]
    fn a_window_that_comes_back_is_written_again() {
        let core = FakeCore::start().selecting();
        core.outputs(serde_json::json!([fake_output()]));
        let mut xp = wm_on_kit_core(&core, "crash-back");
        let writes = |xp: &mut Wm, windows: usize| {
            xp.windows.truncate(windows);
            xp.tell_parts();
            xp.written.windows.len()
        };
        mapped(&core.model(), "s1");
        xp.event(created("s1", None)).unwrap();
        assert_eq!([writes(&mut xp, 1), writes(&mut xp, 0)], [1, 0]);
    }

    /// A screen that goes between the crash and the start takes no window
    /// along.
    #[test]
    fn a_window_whose_screen_went_with_the_crash_shows() {
        let core = FakeCore::start().selecting();
        let face = OutputInfo {
            is_virtual: Some(true),
            ..fake_output()
        };
        core.outputs(serde_json::json!([face]));
        let mut xp = wm_on_kit_core(&core, "crash-screen");
        mapped(&core.model(), "s1");
        xp.event(created("s1", None)).unwrap();
        xp.windows[0].pos = [1500, 90];
        xp.tell_parts();
        drop(xp);
        let again = wm_on_kit_core(&core, "crash-screen-again");
        let area = again.work_area();
        let frame = again.windows[0].rect();
        assert_eq!(crate::window::inside(frame, area), frame);
    }

    /// The model is written once for each change, and not on each step of a
    /// drag.
    #[test]
    fn a_window_that_stays_is_not_written_again() {
        let core = FakeCore::start().selecting();
        core.outputs(serde_json::json!([fake_output()]));
        let log = core.record(|method, params| {
            (method == "scene.apply" && params.to_string().contains("frame")).then(String::new)
        });
        let mut xp = wm_on_kit_core(&core, "crash-writes");
        mapped(&core.model(), "s1");
        xp.event(created("s1", None)).unwrap();
        let writes = |xp: &mut Wm| {
            log.lock().unwrap().clear();
            xp.tell_parts();
            log.lock().unwrap().len()
        };
        assert_eq!([writes(&mut xp), writes(&mut xp)], [1, 0]);
        xp.start_drag("s1", [150.0, 40.0]);
        xp.dragged([300.0, 200.0]);
        assert_eq!(writes(&mut xp), 0, "during the drag");
        xp.released("", [300.0, 200.0]);
        assert_eq!([writes(&mut xp), writes(&mut xp)], [1, 0]);
    }

    /// A restart leaves a window that the core reserved for another
    /// window manager, and each window that it adopts opens once, as
    /// kept or as new.
    #[test]
    fn a_restart_opens_each_adopted_window_once() {
        let (core, xp) = restarted("restart-phases");
        assert_eq!(owner(&core.model(), "s5"), None, "reserved for mc: left");
        assert!(!xp.has("s5"));
        let opened: Vec<String> = phases(&core.model(), NAME)
            .into_iter()
            .map(|(surface, phase)| format!("{surface} {phase}"))
            .collect();
        let want = ["s2", "s3", "s1", "s4"].map(|s| format!("{s} opened"));
        assert_eq!(opened, want, "each adopted window opens once");
        let origins = ["s1", "s2", "s3", "s4"].map(|id| origin(&xp, id));
        assert_eq!(origins, ["kept", "kept", "kept", "new"]);
    }
}
