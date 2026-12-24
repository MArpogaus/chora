//! The give of a window to another window manager (`kit::wm::give`): the
//! proposal of the book, the answer of the core, and the pass-on of a
//! surface that the core reserved for a look without outputs.
#![allow(clippy::unwrap_used, reason = "a failure is a failed test")]

use chora_kit::{
    conn::Conn,
    testing::{FakeCore, created, has, owner, surface},
    wm::{
        Book, Change, Origin, Phase, Why,
        give::{claims_over, pass_on},
    },
};
use chora_scene::{Command, Event, Node, NodeKind, Props, ROOT, ipc::RpcError};

const NAME: &str = "look";

/// A book that owns `id`, as the look settles a new window of its own.
fn owning(id: &str) -> Book {
    let mut book = Book::new(NAME, false);
    let changes = book.claim(id, None, Some("t1".into()));
    assert!(
        matches!(&changes[..], [Change::Adopt { .. }]),
        "{changes:?}"
    );
    book.confirm(id);
    assert!(book.has(id));
    book
}

/// The connection of a look with its group on the core, which holds the
/// claim.
fn on_the_core(core: &FakeCore, name: &str, claim: Option<[f64; 4]>) -> Conn {
    let mut conn = core.connect(name);
    conn.apply(vec![Command::Create {
        id: name.into(),
        kind: chora_scene::NodeKind::Group,
        parent: ROOT.into(),
        props: chora_scene::PropsUpdate {
            claim: Some(claim),
            ..chora_scene::PropsUpdate::default()
        },
    }])
    .unwrap();
    conn
}

/// The look gives an own window: the give waits for the core, and the
/// confirm forgets the window and says that it went to `to`.
#[test]
fn a_given_window_is_forgotten_once_the_core_took_it() {
    let mut book = owning("s1");
    assert!(book.give("s1", "other"), "an own window can go");
    assert!(book.has("s1"), "the book keeps it until the core confirms");
    let changes = book.confirm("s1");
    assert_eq!(
        changes,
        [
            Change::Phase {
                id: "s1".into(),
                phase: Phase::Given,
            },
            Change::Forget {
                id: "s1".into(),
                why: Why::Given("other".into()),
            },
        ]
    );
    assert!(!book.has("s1"));
    assert_eq!(book.origin("s1"), None);
}

/// The hand of a window to another look: the core takes it and the look
/// settles the changes, or the core refuses and the window stays; one to
/// the look itself and one of a foreign window never reach the core.
#[test]
fn a_hand_asks_the_core_and_keeps_the_window_it_refuses() {
    let core = FakeCore::start();
    let mut conn = on_the_core(&core, NAME, None);
    surface(&core.model(), "s1");
    conn.apply(vec![Command::Attach {
        surface: "s1".into(),
        parent: NAME.into(),
    }])
    .unwrap();
    let mut book = owning("s1");
    let mut hand = |book: &mut Book, id: &str, to: &str| book.hand(&mut conn, id, to, None);
    let itself = hand(&mut book, "s1", NAME).unwrap_err();
    assert_eq!(itself.code, RpcError::INVALID_PARAMS, "{}", itself.message);
    let foreign = hand(&mut book, "s9", "other").unwrap_err();
    assert_eq!(foreign.message, "look has no window s9");
    let refused = hand(&mut book, "s1", "other").unwrap_err();
    assert!(refused.message.contains("holds no claim"), "{refused:?}");
    assert!(book.has("s1"), "the window stays");
    let _other = on_the_core(&core, "other", Some([0.0, 0.0, 800.0, 600.0]));
    let (answer, changes) = hand(&mut book, "s1", "other").unwrap();
    assert_eq!((answer, changes.len()), ("s1".into(), 2));
    assert!(!book.has("s1"));
}

/// A give that the core refuses keeps the window, and no change follows.
#[test]
fn a_refused_give_keeps_the_window() {
    let mut book = owning("s1");
    assert!(book.give("s1", "other"));
    assert!(book.refused("s1").is_empty(), "nothing changes");
    assert_eq!(
        book.origin("s1"),
        Some(&Origin::New {
            token: Some("t1".into())
        })
    );
    assert!(book.confirm("s1").is_empty(), "the proposal is gone");
    assert!(book.has("s1"));
}

/// A window that is not the look's cannot be given, and the look cannot
/// give a window to itself.
#[test]
fn a_give_of_a_foreign_window_or_to_oneself_is_refused() {
    let mut book = owning("s1");
    assert!(!book.give("s9", "other"), "not the look's");
    assert!(!book.give("s1", NAME), "to itself");
    assert!(book.confirm("s1").is_empty(), "no give was proposed");
    assert!(book.has("s1"));
}

/// A window given in is the look's no longer, and a second give of it
/// is refused like any foreign window.
#[test]
fn a_window_that_was_given_cannot_be_given_again() {
    let mut book = owning("s1");
    assert!(book.give("s1", "other"));
    book.confirm("s1");
    assert!(!book.give("s1", "other"));
}

/// The pass-on attaches the reserved surface to the look and removes it
/// at once: a removed surface is detached, so it stays on the core, and no
/// look owns it any more, which leaves it free for any window manager.
#[test]
fn a_pass_on_leaves_the_surface_free_for_any_manager() {
    let core = FakeCore::start();
    let mut conn = on_the_core(&core, NAME, None);
    surface(&core.model(), "s1");
    assert_eq!(owner(&core.model(), "s1"), None, "free before the pass-on");

    let commands = pass_on("s1", NAME);
    assert!(
        matches!(
            &commands[..],
            [
                Command::Attach { surface, parent },
                Command::Remove { id, to: None },
            ] if surface == "s1" && parent == NAME && id == "s1"
        ),
        "{commands:?}"
    );
    conn.apply(commands).unwrap();
    assert!(has(&core.model(), "s1"), "the surface stays on the core");
    assert_eq!(owner(&core.model(), "s1"), None, "no look owns it any more");
}

/// A window that the look gives away is one the core announced to it:
/// the give leaves no phase for a window the look never opened.
#[test]
fn a_created_window_given_away_opens_then_closes_in_order() {
    let core = FakeCore::start();
    let mut book = Book::new(NAME, false);
    surface(&core.model(), "s1");
    let adopt = book.apply(&created("s1", None));
    assert!(matches!(&adopt[..], [Change::Adopt { .. }]), "{adopt:?}");
    assert_eq!(book.confirm("s1").len(), 1, "the window opened");
    assert!(book.give("s1", "other"));
    let gone = book.confirm("s1");
    assert!(
        matches!(
            gone.first(),
            Some(Change::Phase {
                phase: Phase::Given,
                ..
            })
        ),
        "{gone:?}"
    );
}

/// A window given in lands on top of the receiving look and holds the
/// focus: the look's group goes to the top of its band and the window
/// takes the keyboard, so that what a person just moved is in front.
#[test]
fn a_given_window_is_raised_and_focused_in_the_receiver() {
    let mut book = Book::new(NAME, false);
    let adopt = book.apply(&chora_scene::Event::SurfaceDetached {
        surface: "s2".into(),
    });
    assert!(
        matches!(
            &adopt[..],
            [Change::Adopt {
                origin: Origin::Given,
                ..
            }]
        ),
        "{adopt:?}"
    );
    let opened = book.confirm("s2");
    let raised = opened.iter().find_map(|c| match c {
        Change::Apply(commands) => Some(commands.clone()),
        _ => None,
    });
    assert_eq!(
        raised,
        Some(vec![
            Command::Move {
                id: NAME.into(),
                parent: None,
                index: None,
            },
            Command::Focus {
                surface: Some("s2".into()),
            },
        ]),
        "{opened:?}"
    );
}

/// A new window is not raised by the book: the look places it.
#[test]
fn a_new_window_gets_no_raise_from_the_book() {
    let mut book = Book::new(NAME, false);
    book.claim("s1", None, None);
    let opened = book.confirm("s1");
    assert!(
        opened.iter().all(|c| !matches!(c, Change::Apply(_))),
        "{opened:?}"
    );
}

/// A group of `owner` with the claim `claim`.
fn claim(owner: &str, claim: [f64; 4]) -> Node {
    Node {
        id: owner.into(),
        kind: NodeKind::Group,
        owner: Some(owner.into()),
        parent: Some(ROOT.into()),
        children: Vec::new(),
        props: Props {
            claim: Some(claim),
            ..Props::default()
        },
        surface: None,
        to: None,
    }
}

/// D119: the receiver shows where the window was when one of its claims
/// overlaps the output of the window; an output beside it, which only
/// touches the edge, does not.
#[test]
fn a_claim_on_another_output_does_not_cover_the_window() {
    let left = [0.0, 0.0, 1280.0, 800.0];
    let nodes = [
        claim("tiling", [0.0, 0.0, 2560.0, 800.0]),
        claim("xp", [1280.0, 0.0, 1280.0, 800.0]),
    ];
    assert!(
        !claims_over(&nodes, "xp", left),
        "xp is on the right output"
    );
    assert!(claims_over(&nodes, "xp", [1000.0, 0.0, 400.0, 800.0]));
    assert!(claims_over(&nodes, "tiling", left));
    assert!(!claims_over(&nodes, "mc", left), "no claim of mc");
    let pane = [claim("xp", [200.0, 100.0, 600.0, 400.0])];
    assert!(
        claims_over(&pane, "xp", left),
        "a smaller claim on the output"
    );
}

/// D119: a window given in that the look confirms without the keyboard
/// comes to the top of the look and takes no focus; with it, as before.
#[test]
fn a_window_given_in_without_the_keyboard_takes_no_focus() {
    for keys in [false, true] {
        let mut book = Book::new(NAME, false);
        let changes = book.apply(&Event::SurfaceDetached {
            surface: "s1".into(),
        });
        assert!(
            matches!(
                &changes[..],
                [Change::Adopt {
                    origin: Origin::Given,
                    ..
                }]
            ),
            "{changes:?}"
        );
        let applied: Vec<Command> = (book.confirm_keys("s1", keys).into_iter())
            .filter_map(|c| match c {
                Change::Apply(commands) => Some(commands),
                _ => None,
            })
            .flatten()
            .collect();
        let focused = applied.iter().any(|c| matches!(c, Command::Focus { .. }));
        assert_eq!(focused, keys, "{applied:?}");
        assert!(applied.iter().any(|c| matches!(c, Command::Move { .. })));
    }
}
