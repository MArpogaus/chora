//! `state.get` (design 3.1): what the construct shows and holds, read
//! from its model until it uses `kit::wm`; the port deletes this adapter.
//! Only reads, besides `core_focus`, which follows `focus.changed` for
//! this answer alone. A pane of a window that the construct owns is a
//! window; a pane of a window of another client, of a plugin node or of a
//! virtual output is a view, never an owner. Panes lie in a space, so a
//! window has no rectangle on the output; desks are the cube's faces,
//! which the window manager on them reports.

use super::{Construct, Content, NAME, hud};
use chora_kit::wm::open::{Kind, Open, Surface};

use serde_json::{Value, json};

impl Construct {
    /// The windows that the construct owns, the views of the others, the
    /// focus, what is open and what still moves.
    pub(crate) fn state_value(&self) -> Value {
        let output = self.output.as_ref().map(|o| o.name.as_str());
        let inside = self.flown.as_ref().map(|f| f.surface.as_str());
        let in_sight = |p: &super::Pane| match inside {
            Some(surface) => p.source == surface,
            None => self.in_sight(p),
        };
        let origin = |surface: &str| self.book.origin(surface).map(chora_kit::wm::Origin::word);
        let mut windows = Vec::new();
        let mut views = Vec::new();
        for pane in &self.panes {
            let owner = match &pane.content {
                Content::Window { .. } if pane.attached => {
                    let held = self.rests.screen_with(&pane.source);
                    let shown = self.active && (held.is_some() || in_sight(pane));
                    let on = held.as_deref().or(output);
                    let mut window = json!({"surface": pane.source, "output": on, "shown": shown,
                        "fullscreen": self.full.contains_key(&pane.source)});
                    if let Some(word) = origin(&pane.source) {
                        window["origin"] = json!(word);
                    }
                    windows.push(window);
                    continue;
                }
                Content::Window { .. } => None,
                Content::Note { .. } => Some(NAME),
                Content::Plugin { plugin, .. } => Some(plugin.as_str()),
                Content::Manager { manager } => Some(manager.as_str()),
            };
            views.push(json!({"surface": pane.source, "owner": owner, "pane": pane.name}));
        }
        for surface in &self.hidden {
            let mut window = json!({"surface": surface, "output": output, "shown": false,
                "fullscreen": self.full.contains_key(surface)});
            if let Some(word) = origin(surface) {
                window["origin"] = json!(word);
            }
            windows.push(window);
        }
        json!({"windows": windows, "views": views, "focus": self.focus_value(),
            "open": self.open_value(), "busy": self.busy_value(),
            "helper": self.helper.word()})
    }

    /// The construct holds the focus on a window it owns, or with its own
    /// space while that shows as the flavor and no surface has the focus
    /// or its own node has the keys.
    fn focus_value(&self) -> Value {
        let owned = |s: &str| {
            self.hidden.iter().any(|h| h == s)
                || (self.panes.iter()).any(|p| p.attached && p.window() == Some(s))
        };
        if self.focus.taken_by_other(NAME) {
            return json!({"holder": null});
        }
        let own_node = self.focus.on_node_of(NAME);
        match self.core_focus.as_deref().filter(|_| !own_node) {
            Some(surface) if owned(surface) => json!({"holder": NAME, "surface": surface}),
            None if self.active && !self.overlay => json!({"holder": NAME}),
            _ => json!({"holder": null}),
        }
    }

    /// The window list, the help and the window of the launcher, in the
    /// order Escape shuts them: the one that opened last first. The HUD host
    /// shows the questions of the voice agent.
    fn open_value(&self) -> Value {
        let shown = [
            (
                self.launcher_window.is_some(),
                "construct-launcher",
                Kind::Launcher,
                false,
            ),
            (self.help, self.sheet_id(), Kind::Sheet, true),
            (self.list.is_some(), hud::LIST, Kind::Popup, true),
        ];
        let mut open = Open::default();
        for (_, id, kind, modal) in shown.into_iter().filter(|(on, ..)| *on) {
            let surface = Surface::new(id, kind);
            open.open(if modal { surface.modal() } else { surface });
        }
        serde_json::to_value(open.state()).unwrap_or_default()
    }

    /// What still moves or waits: quiet once this is empty.
    fn busy_value(&self) -> Vec<&'static str> {
        let running = [
            (self.glide.is_some(), "glide"),
            (self.stride.is_some(), "walk"),
            (self.moving.is_some(), "move"),
            (self.effects.animating(), "effects"),
            (self.cube_turns(), "cube"),
            (self.cylinders_move(), "cylinder"),
            (!self.waiting.is_empty(), "waiting"),
            (!self.comes.is_empty(), "pane"),
        ];
        (running.into_iter().filter(|(on, _)| *on))
            .map(|(_, name)| name)
            .collect()
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use chora_kit::testing::look;
    use chora_kit::wm::open::{Kind, Surface};
    use chora_kit::{runtime::Plugin as _, settings, testing::FakeCore};
    use serde_json::json;

    use super::super::{Construct, Content, NAME, Pane, config};

    /// A construct on a fake core, as the flavor or beside another.
    pub(crate) fn construct(tag: &str, overlay: bool) -> (Construct, FakeCore) {
        let core = FakeCore::start();
        let rt = core.runtime(NAME);
        let dir = chora_kit::testing::TempDir::unmade(&format!("chora-construct-{tag}")).keep();
        let file = dir.join("chora-construct.yaml");
        let settings = settings::File::load(file, config::DEFAULT).unwrap();
        let shaders = |name: &str, _: &str| Ok(name.to_owned());
        let construct = Construct::new(rt, settings, overlay, &shaders).unwrap();
        (construct, core)
    }

    /// A pane straight ahead of the camera.
    pub(crate) fn pane(name: &str, source: &str, content: Content, attached: bool) -> Pane {
        Pane {
            name: name.into(),
            source: source.into(),
            content,
            at: [0.0, 1500.0],
            yaw: 0.0,
            size: [640.0, 400.0],
            taken: false,
            attached,
            placed: false,
        }
    }

    /// A fresh construct shows nothing, holds the focus with its space
    /// only as the flavor, and is quiet.
    #[test]
    fn a_fresh_construct_has_an_empty_state() {
        let (mut flavor, _core) = construct("state-empty", false);
        let state = flavor.state().expect("the construct has a state");
        let expected = json!({"windows": [], "views": [], "focus": {"holder": null},
            "open": [], "busy": [], "helper": "no_helper"});
        assert_eq!(state, expected);
        flavor.active = true;
        assert_eq!(
            flavor.state().unwrap()["focus"],
            json!({"holder": "construct"})
        );
        let (mut beside, _core) = construct("state-overlay", true);
        beside.active = true;
        assert_eq!(beside.state().unwrap()["focus"], json!({"holder": null}));
    }

    /// An owned window is a window; the panes of a window of another
    /// client, of a plugin and of a manager are views.
    #[test]
    fn a_pane_of_another_owner_is_a_view() {
        let (mut c, _core) = construct("state-views", false);
        c.active = true;
        let window = || Content::Window { command: None };
        c.panes.push(pane("foot", "s1", window(), true));
        c.panes.push(pane("taken", "s2", window(), false));
        let agenda = Content::Plugin {
            plugin: "mc".into(),
            scene: "agenda".into(),
        };
        c.panes.push(pane("agenda", "mc-agenda", agenda, false));
        c.panes.push(pane(
            "xp",
            "VIRTUAL-1",
            Content::Manager {
                manager: "xp".into(),
            },
            false,
        ));
        c.hidden.push("s3".into());
        let state = c.state().unwrap();
        let surfaces: Vec<_> = state["windows"]
            .as_array()
            .unwrap()
            .iter()
            .map(|w| (w["surface"].clone(), w["shown"].clone()))
            .collect();
        assert_eq!(
            surfaces,
            [(json!("s1"), json!(true)), (json!("s3"), json!(false))]
        );
        let views = json!([
            {"surface": "s2", "owner": null, "pane": "taken"},
            {"surface": "mc-agenda", "owner": "mc", "pane": "agenda"},
            {"surface": "VIRTUAL-1", "owner": "xp", "pane": "xp"},
        ]);
        assert_eq!(state["views"], views);
    }

    /// With the keys on its look node the construct holds the focus, also
    /// while the core still names the window of a face as the surface that
    /// had it: a node takes the keys and leaves the surface as it is.
    #[test]
    fn the_focus_is_held_on_the_own_node() {
        let (mut c, _core) = construct("state-own-node", false);
        c.active = true;
        c.core_focus = Some("s7".into());
        assert_eq!(c.state().unwrap()["focus"], json!({"holder": null}));
        let _ = c.focus.hear(&chora_scene::Event::FocusNode {
            node: Some(crate::LOOK.into()),
            owner: Some(NAME.into()),
        });
        assert_eq!(c.state().unwrap()["focus"], json!({"holder": NAME}));
    }

    /// The construct holds the focus on a window that it owns, not on a
    /// view of another client's window.
    #[test]
    fn the_focus_is_held_only_on_an_owned_window() {
        let (mut c, _core) = construct("state-focus", false);
        let window = || Content::Window { command: None };
        c.panes.push(pane("foot", "s1", window(), true));
        c.panes.push(pane("taken", "s2", window(), false));
        c.core_focus = Some("s1".into());
        let held = json!({"holder": "construct", "surface": "s1"});
        assert_eq!(c.state().unwrap()["focus"], held);
        c.core_focus = Some("s2".into());
        assert_eq!(c.state().unwrap()["focus"], json!({"holder": null}));
    }

    /// A node of another client that took the keyboard (a click in the xp
    /// face) leaves the construct holding nothing, not the whole space
    /// (co-i3 r2, I3 of the persona round 5).
    #[test]
    fn a_focused_node_of_another_client_takes_the_focus_off_the_construct() {
        use chora_kit::runtime::Plugin as _;
        let (mut c, _core) = construct("state-foreign-node", false);
        c.active = true;
        assert_eq!(c.state().unwrap()["focus"], json!({"holder": "construct"}));
        let node = |node: Option<&str>, owner: Option<&str>| chora_scene::Event::FocusNode {
            node: node.map(String::from),
            owner: owner.map(String::from),
        };
        c.event(node(Some("xp-icons"), Some("xp"))).unwrap();
        assert_eq!(c.state().unwrap()["focus"], json!({"holder": null}));
        c.event(node(None, None)).unwrap();
        assert_eq!(c.state().unwrap()["focus"], json!({"holder": "construct"}));
    }

    /// A click in the xp face while an owned window has the keys: the
    /// foreign node holds the focus, not the construct (co-i3 r3, rv-1).
    #[test]
    fn a_foreign_node_takes_the_focus_off_an_owned_window_too() {
        use chora_kit::runtime::Plugin as _;
        let (mut c, _core) = construct("state-foreign-over-window", false);
        c.active = true;
        c.panes
            .push(pane("foot", "s1", Content::Window { command: None }, true));
        c.core_focus = Some("s1".into());
        let held = json!({"holder": "construct", "surface": "s1"});
        assert_eq!(c.state().unwrap()["focus"], held);
        let node = |node: Option<&str>, owner: Option<&str>| chora_scene::Event::FocusNode {
            node: node.map(String::from),
            owner: owner.map(String::from),
        };
        c.event(node(Some("xp-icons"), Some("xp"))).unwrap();
        assert_eq!(c.state().unwrap()["focus"], json!({"holder": null}));
        c.event(node(None, None)).unwrap();
        assert_eq!(c.state().unwrap()["focus"], held);
    }

    /// A look that takes the focused pane out of sight gives the keyboard
    /// back to the walk: the focus is never a window that is no shown
    /// window (co-pane r1, I3 of the persona round 3).
    #[test]
    fn a_look_away_from_the_focused_pane_takes_the_focus_off_it() {
        let (mut c, _core) = construct("state-look-away", false);
        c.active = true;
        c.panes
            .push(pane("foot", "s1", Content::Window { command: None }, true));
        c.core_focus = Some("s1".into());
        let held = json!({"holder": "construct", "surface": "s1"});
        assert_eq!(c.state().unwrap()["focus"], held);
        c.drag = Some(crate::Drag {
            press: [640.0, 400.0],
            last: [640.0, 400.0],
            moved: false,
        });
        c.look([640.0, 800.0]).unwrap();
        let state = c.state().unwrap();
        assert_eq!(state["windows"][0]["shown"], json!(false), "looked away");
        assert_eq!(state["focus"], json!({"holder": "construct"}));
    }

    /// A look that keeps the pane in sight leaves the focus where it is.
    #[test]
    fn a_small_look_keeps_the_focus_on_the_pane_in_sight() {
        let (mut c, _core) = construct("state-look-near", false);
        c.active = true;
        c.panes
            .push(pane("foot", "s1", Content::Window { command: None }, true));
        c.core_focus = Some("s1".into());
        c.drag = Some(crate::Drag {
            press: [640.0, 400.0],
            last: [640.0, 400.0],
            moved: false,
        });
        c.look([640.0, 410.0]).unwrap();
        let held = json!({"holder": "construct", "surface": "s1"});
        assert_eq!(c.state().unwrap()["focus"], held);
        assert_eq!(c.state().unwrap()["windows"][0]["shown"], json!(true));
    }

    /// A glide that ends with the pane of the focused window out of sight
    /// gives the keyboard back to the walk and lets go of the chords that
    /// the construct held for that window (co-pane r2, rv-5): no look or
    /// event wraps `animation_frame`, so the glide regrabs itself.
    #[test]
    fn a_step_that_takes_the_pane_out_of_sight_lets_go_of_the_chords() {
        use chora_kit::runtime::Plugin as _;
        let (mut c, _core) = construct("state-step-away", false);
        c.active = true;
        c.panes
            .push(pane("foot", "s1", Content::Window { command: None }, true));
        c.event(chora_kit::testing::focus_changed(Some("s1")))
            .unwrap();
        assert!(c.keys_with_pane(), "the pressed window has the keys");
        assert!(c.rt.action("Super+q").is_some(), "its chords are held");
        let away = crate::Pose {
            pitch: -1.2,
            ..c.pose
        };
        c.glide = Some(crate::Glide {
            from: c.pose,
            to: away,
            start: chora_kit::clock::now(),
            ms: 1.0,
            into: None,
            smooth: false,
            zoom: None,
            via: None,
        });
        std::thread::sleep(std::time::Duration::from_millis(20));
        c.step_glide().unwrap();
        assert_eq!(c.state().unwrap()["windows"][0]["shown"], json!(false));
        assert!(!c.keys_with_pane(), "the walk has the keyboard");
        assert!(
            c.rt.action("Super+q").is_none(),
            "the glide let go of the chords of the window"
        );
    }

    /// Round 1 of the simulated users (12-24): a click on a pane gave its
    /// window the keyboard, but the bar offered the keys of the walk, which
    /// typed into it, no key led back, and the ring and the close went to
    /// the pane under the pointer.
    #[test]
    fn a_window_typed_into_is_the_focus_and_a_key_leads_back_to_the_walk() {
        use chora_kit::runtime::Plugin as _;
        let (mut c, _core) = construct("state-typed", false);
        c.active = true;
        for (name, surface) in [("one", "s1"), ("two", "s2")] {
            c.panes
                .push(pane(name, surface, Content::Window { command: None }, true));
        }
        let shown = |c: &mut Construct| {
            c.hints.stale = true;
            c.draw_hints().unwrap();
            c.hints.shown.clone().map(|(set, ..)| set)
        };
        c.output = Some(chora_kit::testing::output("test"));
        c.metrics.keep_estimates();
        c.hints.low = true;
        assert_eq!(shown(&mut c), Some(crate::hints::Set::Walk));
        c.event(chora_kit::testing::focus_changed(Some("s1")))
            .unwrap();
        c.hovered = Some("s2".into());
        assert_eq!(c.focus(), Some(0), "not the one under the pointer");
        assert_eq!(shown(&mut c), Some(crate::hints::Set::Window));
        let fly_out = c.settings.value.fly_out.clone();
        assert!(c.rt.action(&fly_out).is_some(), "{fly_out} is held");

        assert!(c.hint_press("construct-hint-step-back").unwrap());
        assert!(!c.keys_with_pane(), "the walk has the keyboard");
        assert_eq!(c.focus(), Some(1));
        assert_eq!(shown(&mut c), Some(crate::hints::Set::Walk));
    }

    /// Two of two simulated users typed on after a window closed: another
    /// one had the frame, their words walked the room, and the strip that
    /// says so had gone after its 6 s. It stays until they walk on purpose,
    /// click or go into a window.
    #[test]
    fn the_strip_of_the_walk_stays_while_a_person_may_type_into_nothing() {
        let walk = Some(crate::hints::Set::Walk);
        for (closes, ends) in [(true, "click"), (true, "arrow"), (false, "click")] {
            let core = FakeCore::start().selecting();
            core.outputs(json!([chora_kit::testing::output("test")]));
            let tag = format!("state-stays-{closes}-{ends}");
            let mut c = crate::lifecycle::tests::flavor(&core, &tag);
            for surface in ["s1", "s2"] {
                chora_kit::testing::surface(&core.model(), surface);
                c.event(chora_kit::testing::created(surface, None)).unwrap();
            }
            let later = |c: &mut Construct| {
                c.draw_hints().unwrap();
                c.hints.until = Some(std::time::Instant::now());
                c.draw_hints().unwrap();
                c.hints.shown.clone().map(|(set, ..)| set)
            };
            assert_eq!(later(&mut c), None, "nobody typed yet");
            if closes {
                c.fly_in(0).unwrap();
                c.land_now().unwrap();
                c.draw_hints().unwrap();
                core.model().lock().unwrap().scene.remove_surface("s1");
                let surface = "s1".to_owned();
                c.event(chora_scene::Event::SurfaceDestroyed { surface })
                    .unwrap();
                c.land_now().unwrap();
            } else {
                c.event(pressed("w", Some("w"))).unwrap();
            }
            assert_eq!(later(&mut c), walk, "closes: {closes}");
            if ends == "arrow" {
                c.event(pressed("Up", None)).unwrap();
            } else {
                c.event(chora_scene::Event::PointerPressed {
                    node: crate::LOOK.into(),
                    button: 272,
                    position: [640.0, 40.0],
                    local: [640.0, 40.0],
                    modifiers: Vec::new(),
                    injected: false,
                })
                .unwrap();
            }
            assert_eq!(later(&mut c), None, "closes: {closes}, {ends}");
        }
    }

    /// The frame of the pane that Return flies into is quieter than the one
    /// of the window that has the keyboard.
    #[test]
    fn the_frame_tells_the_keyboard_from_the_pane_ahead() {
        let (mut c, _core) = construct("state-frames", false);
        c.active = true;
        c.panes
            .push(pane("one", "s1", Content::Window { command: None }, true));
        assert_eq!(c.focus(), Some(0), "the one ahead");
        let edge = |c: &Construct| {
            let look = c.pane_look(Some("one".into()));
            crate::panes::pane_effect("pane", &look, true).uniforms["edge"].clone()
        };
        let ahead = edge(&c);
        c.event(chora_kit::testing::focus_changed(Some("s1")))
            .unwrap();
        assert_eq!(c.typed_into(), Some(0));
        assert_ne!(ahead, edge(&c));
    }

    /// A key of the person on the walk.
    fn pressed(key: &str, text: Option<&str>) -> chora_scene::Event {
        chora_scene::Event::NodeKey {
            node: crate::LOOK.into(),
            key: key.into(),
            state: crate::PressState::Pressed,
            modifiers: Vec::new(),
            text: text.map(Into::into),
            code: 0,
            injected: false,
        }
    }

    /// A sheet over the pane under the pointer moves the glow to no other
    /// pane: the keys go to the sheet.
    #[test]
    fn no_pane_is_in_focus_while_a_sheet_has_the_keys() {
        let (mut c, _core) = construct("state-sheet", false);
        c.active = true;
        c.panes
            .push(pane("one", "s1", Content::Window { command: None }, true));
        assert_eq!(c.focus(), Some(0), "the one ahead");
        c.toggle_card().unwrap();
        assert_eq!(c.focus(), None);
        c.toggle_card().unwrap();
        assert_eq!(c.focus(), Some(0));
    }

    /// Super+Return with the key list or the settings open: the terminal has
    /// the keyboard, so the sheet goes, which Escape would not reach.
    #[test]
    fn a_sheet_goes_when_a_window_takes_the_keyboard() {
        let (mut c, core) = construct("state-sheet-goes", false);
        let core = core.selecting();
        c.active = true;
        c.panes
            .push(pane("one", "s1", Content::Window { command: None }, true));
        chora_kit::testing::surface(&core.model(), "s1");
        for rows in [false, true] {
            core.model().lock().unwrap().scene.set_focused(None);
            c.toggle_sheet(rows, false).unwrap();
            c.event(chora_kit::testing::focus_changed(None)).unwrap();
            assert!(c.help, "the look has the keyboard");
            core.model().lock().unwrap().focuses.clear();
            core.model().lock().unwrap().scene.set_focused(Some("s1"));
            c.event(chora_kit::testing::focus_changed(Some("s1")))
                .unwrap();
            assert_eq!(c.state().unwrap()["open"], json!([]));
            let sent = core.model().lock().unwrap().focuses.clone();
            assert!(sent.is_empty(), "s1 keeps the keyboard: {sent:?}");
        }
    }

    /// Over a window the settings in the place of the key list closed at
    /// once, and the other way round: the first sheet gave the window its
    /// keyboard back, and a window that has it closes the sheets. Its
    /// keyboard comes back when the last one closes.
    #[test]
    fn one_sheet_takes_the_place_of_the_other_over_a_window() {
        for rows in [false, true] {
            let core = FakeCore::start().selecting();
            let mut c = crate::lifecycle::tests::flavor(&core, &format!("state-sheets-{rows}"));
            chora_kit::testing::surface(&core.model(), "s1");
            c.event(chora_kit::testing::created("s1", None)).unwrap();
            c.fly_into_window("s1").unwrap();
            c.land_now().unwrap();
            c.event(chora_kit::testing::focus_changed(Some("s1")))
                .unwrap();
            c.toggle_sheet(rows, true).unwrap();
            core.model().lock().unwrap().focuses.clear();
            c.toggle_sheet(!rows, true).unwrap();
            let sent = core.model().lock().unwrap().focuses.clone();
            assert!(!sent.contains(&Some("s1".into())), "{sent:?}");
            assert!(c.help && c.rows.is_some() != rows, "the other one shows");
            assert!(c.help_now.window, "it names the keys of the window");
            c.close_sheet().unwrap();
            let last = core.model().lock().unwrap().focuses.last().cloned();
            assert_eq!(last, Some(Some("s1".into())));
        }
    }

    /// A click beside the window list hits the desktop in the face, which
    /// takes the keyboard: the list goes.
    #[test]
    fn the_window_list_goes_when_another_look_takes_the_keyboard() {
        let (mut c, _core) = construct("state-list-goes", false);
        c.active = true;
        let took = |owner: &str| chora_scene::Event::FocusNode {
            node: Some("keys".into()),
            owner: Some(owner.into()),
        };
        c.open_list().unwrap();
        c.event(took(crate::NAME)).unwrap();
        assert!(c.list.is_some(), "the construct has the keyboard");
        c.event(took("xp")).unwrap();
        assert!(c.list.is_none());
    }

    /// The help is open while it shows.
    #[test]
    fn the_help_is_open_while_it_shows() {
        let (mut c, _core) = construct("state-help", false);
        c.help = true;
        let help = Surface::new("construct-help", Kind::Sheet).modal();
        let open = json!([help.entry()]);
        assert_eq!(c.state().unwrap()["open"], open);
    }

    /// Owner 12-25: the state of the helper stands in the capsule at the
    /// top and no badge floats over a window; without the HUD host the word
    /// is the plain door.
    #[test]
    fn the_capsule_says_the_helper_word_of_the_host() {
        let (mut x, _core) = construct("helper-word", false);
        let said = |x: &super::Construct| x.doors_shown().words.last().cloned().unwrap();
        assert_eq!(said(&x), "Helper");
        for door in ["atlas \u{b7} listening", "No helper"] {
            let told = chora_scene::Event::Emitted {
                event: crate::doors::HOST_DOOR.into(),
                client: "assistant".into(),
                data: serde_json::json!({"door": door}),
            };
            x.event(told).unwrap();
            assert_eq!(said(&x), door);
        }
        let name = "assistant".to_owned();
        x.event(chora_scene::Event::ClientDisconnected { name })
            .unwrap();
        assert_eq!(said(&x), "Helper");
    }

    #[test]
    fn the_helper_follows_voice() {
        let (mut x, _core) = construct("state-helper", false);
        look::the_helper_follows_voice(&mut x);
    }

    #[test]
    fn the_helper_is_seeded_from_voice_and_hears_every_event() {
        let (mut x, core) = construct("state-seed", false);
        look::the_helper_is_seeded_from_voice(&mut x, &core, &crate::EVENTS);
    }

    #[test]
    fn the_open_settings_follow_the_microphone() {
        let (mut x, core) = construct("state-microphone", false);
        x.active = true;
        look::the_open_settings_follow_the_microphone(&mut x, &core, |x| x.toggle_card().unwrap());
    }
}
