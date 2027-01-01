//! The `FakeCore` script of `kit::wm::book` (slice WM1): a small look that
//! settles the proposals of its book against the fake core, as tiling
//! does. Each cell is one step of the life of a window.
#![allow(clippy::unwrap_used, reason = "a failure is a failed test")]

use chora_kit::{
    conn::Conn,
    testing::{FakeCore, Script, Subject, created, detach, output, owner, phases, surface},
    wm::{Book, Change, Created, Origin, Phase, Why, book::pass_on},
};
use chora_scene::{Command, Event, NodeKind, PropsUpdate, ROOT};

use serde_json::{Value, json};

const NAME: &str = "look";

/// A look that keeps nothing but its book: a window shows as soon as the
/// core took its attach.
struct Look {
    book: Book,
    conn: Conn,
    /// What the look heard from its book, in order.
    heard: Vec<Change>,
}

impl Look {
    fn new(core: &FakeCore, filters: bool) -> Self {
        let mut conn = core.connect(NAME);
        conn.apply(vec![Command::Create {
            id: NAME.into(),
            kind: NodeKind::Group,
            parent: ROOT.into(),
            props: PropsUpdate::default(),
        }])
        .unwrap();
        let book = Book::new(NAME, filters).with_groups("g-");
        Self {
            book,
            conn,
            heard: Vec::new(),
        }
    }

    fn hear(&mut self, event: &Event) {
        let changes = self.book.apply(event);
        self.settle(changes);
    }

    fn settle(&mut self, changes: Vec<Change>) {
        for change in changes {
            self.heard.push(change.clone());
            match change {
                Change::Adopt { id, .. } => {
                    let attach = Command::Attach {
                        surface: id.clone(),
                        parent: NAME.into(),
                    };
                    let next = match self.conn.try_apply(vec![attach]) {
                        Ok(None) => self.book.confirm(&id),
                        _ => self.book.refused(&id),
                    };
                    self.settle(next);
                }
                Change::Phase { id, phase } => {
                    let emit = self.book.phase_event(&id, phase, None);
                    self.conn.call::<_, Value>("events.emit", emit).unwrap();
                }
                Change::Apply(commands) => {
                    let _ = self.conn.try_apply(commands).unwrap();
                }
                Change::Forget { .. } => {}
            }
        }
    }

    fn give(&mut self, id: &str, to: &str) -> bool {
        assert!(self.book.give(id, to), "{id} is not the look's");
        let next = match self.conn.give(id, to) {
            Ok(_) => self.book.confirm(id),
            Err(_) => self.book.refused(id),
        };
        let gone = next.iter().any(|c| matches!(c, Change::Forget { .. }));
        self.settle(next);
        gone
    }
}

impl Subject for Look {
    fn hear(&mut self, event: Event) {
        Look::hear(self, &event);
    }

    fn has(&self, surface: &str) -> bool {
        self.book.has(surface)
    }

    fn give(&mut self, surface: &str, to: &str) -> bool {
        Look::give(self, surface, to)
    }
}

/// The script that every look runs, here over a book that lets its
/// windows go with its last output.
#[test]
fn the_script_runs_for_a_book() {
    let core = FakeCore::start();
    let mut look = Look::new(&core, true);
    Script::new(&core, NAME).releasing().run(&mut look, "DP-1");
}

#[test]
fn a_created_window_is_adopted_and_opens() {
    let core = FakeCore::start();
    let mut look = Look::new(&core, false);
    surface(&core.model(), "s1");
    look.hear(&created("s1", None));
    assert!(look.book.has("s1"));
    assert_eq!(
        look.book.origin("s1"),
        Some(&Origin::New {
            token: Some("t1".into())
        })
    );
    assert_eq!(owner(&core.model(), "s1").as_deref(), Some(NAME));
    assert_eq!(
        phases(&core.model(), NAME),
        [("s1".into(), "opened".into())]
    );
    look.hear(&created("s1", None));
    assert_eq!(phases(&core.model(), NAME).len(), 1);
}

#[test]
fn a_refused_attach_leaves_the_window_to_another_manager() {
    let core = FakeCore::start();
    let mut look = Look::new(&core, false);
    surface(&core.model(), "s1");
    core.refuse_next("scene.apply");
    look.hear(&created("s1", None));
    assert!(!look.book.has("s1"), "another manager was first");
    assert!(phases(&core.model(), NAME).is_empty(), "nothing opened");
    assert!(
        matches!(&look.heard[..], [Change::Adopt { .. }]),
        "{:?}",
        look.heard
    );
}

#[test]
fn a_window_reserved_for_another_manager_is_not_claimed() {
    let core = FakeCore::start();
    let mut look = Look::new(&core, false);
    surface(&core.model(), "s1");
    look.hear(&created("s1", Some("xp")));
    assert!(look.heard.is_empty(), "{:?}", look.heard);
    assert!(!look.book.has("s1"));
}

#[test]
fn a_detached_window_is_forgotten_and_adopted_anew() {
    let core = FakeCore::start();
    let mut look = Look::new(&core, false);
    surface(&core.model(), "s1");
    look.hear(&created("s1", None));
    look.heard.clear();
    detach(&core.model(), "s1");
    look.hear(&Event::SurfaceDetached {
        surface: "s1".into(),
    });
    assert!(
        matches!(
            &look.heard[..2],
            [
                Change::Forget {
                    why: Why::Detached,
                    ..
                },
                Change::Adopt {
                    origin: Origin::Given,
                    ..
                },
            ]
        ),
        "{:?}",
        look.heard
    );
    assert!(look.book.has("s1"));
}

#[test]
fn a_destroyed_window_is_forgotten_and_closes() {
    let core = FakeCore::start();
    let mut look = Look::new(&core, false);
    surface(&core.model(), "s1");
    look.hear(&created("s1", None));
    look.hear(&Event::SurfaceDestroyed {
        surface: "s1".into(),
    });
    assert!(!look.book.has("s1"));
    assert_eq!(
        phases(&core.model(), NAME),
        [
            ("s1".into(), "opened".into()),
            ("s1".into(), "closed".into())
        ]
    );
    look.hear(&Event::SurfaceDestroyed {
        surface: "s9".into(),
    });
    assert_eq!(phases(&core.model(), NAME).len(), 2);
}

#[test]
fn the_last_named_output_removed_releases_every_window() {
    let core = FakeCore::start();
    let mut look = Look::new(&core, true);
    look.book.set_output("DP-1");
    surface(&core.model(), "s1");
    look.hear(&created("s1", None));
    look.hear(&Event::OutputRemoved {
        name: "DP-1".into(),
    });
    assert!(!look.book.has("s1"));
    assert_eq!(owner(&core.model(), "s1"), None, "free for any manager");
    assert!(
        look.heard.contains(&Change::Forget {
            id: "s1".into(),
            why: Why::Released
        }),
        "{:?}",
        look.heard
    );
    surface(&core.model(), "s2");
    look.heard.clear();
    look.hear(&created("s2", None));
    assert!(look.heard.is_empty(), "{:?}", look.heard);
    look.hear(&created("s2", Some(NAME)));
    assert_eq!(look.heard, [Change::Apply(pass_on("s2", NAME))]);
    look.book.set_output("DP-2");
    look.hear(&Event::OutputChanged {
        output: output("DP-2"),
    });
    surface(&core.model(), "s3");
    look.hear(&created("s3", None));
    assert!(look.book.has("s3"));
}

#[test]
fn a_window_given_in_has_the_origin_given() {
    let core = FakeCore::start();
    let mut look = Look::new(&core, false);
    surface(&core.model(), "s1");
    look.hear(&created("s1", None));
    detach(&core.model(), "s1");
    core.model().lock().unwrap().scene.reserve("s1", Some(NAME));
    look.hear(&Event::SurfaceDetached {
        surface: "s1".into(),
    });
    assert_eq!(look.book.origin("s1"), Some(&Origin::Given));
}

#[test]
fn a_window_reserved_by_the_core_is_new_and_keeps_its_token() {
    let core = FakeCore::start();
    let mut look = Look::new(&core, false);
    surface(&core.model(), "s1");
    core.model().lock().unwrap().scene.reserve("s1", Some(NAME));
    look.hear(&created("s1", Some(NAME)));
    assert_eq!(
        look.book.origin("s1"),
        Some(&Origin::New {
            token: Some("t1".into())
        })
    );
}

#[test]
fn a_refused_give_out_keeps_the_window() {
    let core = FakeCore::start();
    let mut look = Look::new(&core, false);
    surface(&core.model(), "s1");
    look.hear(&created("s1", None));
    assert!(!look.give("s1", "xp"), "xp holds no claim yet");
    assert!(look.book.has("s1"), "a refused give keeps the window");
    let mut xp = core.connect("xp");
    xp.apply(vec![Command::Create {
        id: "xp".into(),
        kind: NodeKind::Group,
        parent: ROOT.into(),
        props: PropsUpdate {
            claim: Some(Some([0.0, 0.0, 800.0, 600.0])),
            ..PropsUpdate::default()
        },
    }])
    .unwrap();
    assert!(look.give("s1", "xp"));
    assert!(!look.book.has("s1"));
    assert!(
        look.heard.contains(&Change::Forget {
            id: "s1".into(),
            why: Why::Given("xp".into())
        }),
        "{:?}",
        look.heard
    );
    assert_eq!(
        phases(&core.model(), NAME).last(),
        Some(&("s1".into(), "given".into()))
    );
    assert!(!look.book.give("s1", "xp"), "not the look's any more");
}

#[test]
fn a_foreign_look_update_passes_through_on_groups_and_root() {
    let core = FakeCore::start();
    let mut look = Book::new(NAME, false)
        .with_groups("g-")
        .with_legacy(|k| k == "window");
    let _ = core;
    look.keep("s1");
    let asked = |node: &str| Event::NodeRequested {
        node: node.into(),
        client: "effects".into(),
        action: "update".into(),
        args: json!({"opacity": 0.5, "effects": [], "meta": {"kept.1.window": "x", "window": "y", "kept.10": "b", "role": "a"}}),
    };
    for node in [NAME, "g-s1", "s1"] {
        let changes = look.apply(&asked(node));
        let [Change::Apply(commands)] = &changes[..] else {
            panic!("{node}: {changes:?}");
        };
        let [Command::Update { id, props }] = &commands[..] else {
            panic!("{node}: {commands:?}");
        };
        assert_eq!(id, node);
        assert_eq!(props.opacity, Some(0.5));
        let meta = props.meta.clone().unwrap();
        assert_eq!(
            meta.keys().collect::<Vec<_>>(),
            ["kept.10", "role"],
            "kept keys stay the look's, and a longer version is none"
        );
    }
    assert_eq!(look.apply(&asked("g-s9")), []);
    let focus = Event::NodeRequested {
        node: NAME.into(),
        client: "effects".into(),
        action: "focus".into(),
        args: Value::Null,
    };
    assert_eq!(look.apply(&focus), []);
}

#[test]
fn the_phase_event_names_the_look_window_node_and_rect() {
    let book = Book::new(NAME, false).with_groups("g-");
    let emit = book.phase_event("s1", Phase::Opened, Some([1.0, 2.0, 3.0, 4.0]));
    assert_eq!(emit.event, "look.window");
    assert_eq!(
        emit.data,
        json!({"surface": "s1", "node": "g-s1", "phase": "opened", "rect": [1.0, 2.0, 3.0, 4.0]})
    );
}

#[test]
fn the_book_hears_the_life_of_a_window_only() {
    let asked = |action: &str| Event::NodeRequested {
        node: NAME.into(),
        client: "effects".into(),
        action: action.into(),
        args: Value::Null,
    };
    assert!(Book::hears(&created("s1", None)));
    assert!(Book::hears(&Event::OutputRemoved { name: "A".into() }));
    assert!(Book::hears(&asked("update")));
    assert!(!Book::hears(&asked("focus")));
    assert!(!Book::hears(&Event::FocusChanged { surface: None }));
}

#[test]
fn a_window_moved_away_is_forgotten_once() {
    let mut book = Book::new(NAME, true);
    assert!(book.released(), "no output of --output yet");
    book.set_output("A");
    assert!(!book.released());
    book.keep("s1");
    assert_eq!(book.windows().collect::<Vec<_>>(), ["s1"]);
    assert_eq!(book.origin("s1"), Some(&Origin::Kept));
    assert!(book.forget("s1"));
    assert!(!book.forget("s1"));
    assert_eq!(book.confirm("s1"), []);
    assert!(!book.give("s1", "xp"), "not the look's");
    book.keep("s2");
    assert!(!book.give("s2", NAME), "a give to itself");
}

#[test]
fn the_book_names_the_app_of_a_created_surface_only() {
    assert_eq!(
        Book::announced_app(&created("s1", None)),
        Some(Some("probe"))
    );
    let detached = Event::SurfaceDetached {
        surface: "s1".into(),
    };
    assert_eq!(Book::announced_app(&detached), None);
}

/// A look reads the facts of a created surface without a match on the
/// event: its reservation, process and token, and a label from the app id,
/// else the title.
#[test]
fn a_created_surface_tells_its_facts_and_its_label() {
    let event = Event::SurfaceCreated {
        surface: "s1".into(),
        app_id: None,
        title: Some("A title".into()),
        decoration: None,
        to: Some(NAME.into()),
        pid: Some(7),
        token: Some("t1".into()),
        asked: false,
        pressed_ms: Some(250),
        parent: Some("s0".into()),
        fixed: true,
    };
    let created = Created::of(&event).unwrap();
    assert_eq!(created.parent.as_deref(), Some("s0"));
    assert!(created.fixed);
    assert_eq!(created.surface, "s1");
    assert_eq!(created.to.as_deref(), Some(NAME));
    assert_eq!(
        (created.pid, created.token.as_deref(), created.pressed),
        (
            Some(7),
            Some("t1"),
            Some(std::time::Duration::from_millis(250))
        )
    );
    assert_eq!(created.label(), "A title");
    let named = Created {
        app_id: Some("foot".into()),
        ..created
    };
    assert_eq!(named.label(), "foot");
    let bare = Created {
        app_id: None,
        title: None,
        ..named
    };
    assert_eq!(bare.label(), "");
    let gone = Event::SurfaceDestroyed {
        surface: "s1".into(),
    };
    assert_eq!(Created::of(&gone), None);
}

/// A look that has a screen again after it had none takes what belongs to
/// nobody, and leaves what the core keeps for another client. A second screen
/// brings nothing.
#[test]
fn the_first_output_back_brings_the_windows_of_nobody() {
    let core = FakeCore::start().selecting();
    let mut look = Look::new(&core, true);
    look.book.set_output("DP-1");
    for id in ["s1", "s2", "s3"] {
        surface(&core.model(), id);
        look.hear(&created(id, None));
    }
    let free = look.book.output_back("DP-2", &mut look.conn).unwrap();
    assert_eq!(free, [], "the look had a screen");
    for name in ["DP-1", "DP-2"] {
        look.hear(&Event::OutputRemoved { name: name.into() });
    }
    let model = core.model();
    model.lock().unwrap().scene.reserve("s2", Some("other"));
    model.lock().unwrap().scene.reserve("s3", Some(NAME));
    let free = look.book.output_back("DP-1", &mut look.conn).unwrap();
    for event in &free {
        look.hear(event);
    }
    let has = ["s1", "s2", "s3"].map(|id| look.book.has(id));
    assert_eq!(has, [true, false, true]);
}

/// A look that forgot its windows only after it had let all of them go
/// touched the next one, which was no longer its own: the core refused that,
/// and the frame stayed.
#[test]
fn a_released_window_is_forgotten_before_the_next_one_goes() {
    let core = FakeCore::start();
    let mut look = Look::new(&core, true);
    look.book.set_output("DP-1");
    for id in ["s1", "s2"] {
        surface(&core.model(), id);
        look.hear(&created(id, None));
    }
    look.heard.clear();
    look.hear(&Event::OutputRemoved {
        name: "DP-1".into(),
    });
    let steps = ["s1", "s2"].map(|id| {
        let free = Command::Remove {
            id: id.into(),
            to: None,
        };
        let forget = Change::Forget {
            id: id.into(),
            why: Why::Released,
        };
        [Change::Apply(vec![free]), forget]
    });
    assert_eq!(look.heard, steps.concat());
}
