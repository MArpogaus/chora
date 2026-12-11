//! The Apps list of the bar (`chora-tiling --launch fuzzel`) with a
//! stand-in of fuzzel: the rows that move a window are there only when a
//! window has the focus, as the Looks picker has them (rtmr1-3); without
//! one a single row says so, as the Looks picker does (rtmr2-5).
#![allow(clippy::unwrap_used, reason = "a failure is a failed test")]

use std::{os::unix::fs::PermissionsExt as _, path::Path, process::Command};

use chora_kit::testing::{FakeCore, TempDir};
use chora_scene::{Node, NodeKind, Props};

use serde_json::json;

/// A core that lists xp as a client and, when `focus`, has a focused
/// window of tiling; with `refuse` its first `scene.query` fails.
fn core(focus: bool, refuse: bool) -> FakeCore {
    let core = FakeCore::start();
    if refuse {
        core.refuse_next("scene.query");
    }
    let window = Node {
        id: "s1".into(),
        kind: NodeKind::Surface,
        owner: Some("tiling".into()),
        parent: None,
        children: Vec::new(),
        props: Props::default(),
        surface: None,
        to: None,
    };
    core.respond(move |method, params| match method {
        "clients.list" => Some(json!([{"name": "tiling"}, {"name": "xp"}])),
        "scene.query" if params["filter"]["focused"] == true => Some(if focus {
            json!([serde_json::to_value(&window).unwrap()])
        } else {
            json!([])
        }),
        _ => None,
    });
    core
}

/// The rows that the Apps list showed fuzzel, one a line.
fn rows(tag: &str, focus: bool) -> Vec<String> {
    rows_in(tag, &core(focus, false), "C")
}

/// The rows that the Apps list showed fuzzel when `core` answered, in
/// the language `lang`.
fn rows_in(tag: &str, core: &FakeCore, lang: &str) -> Vec<String> {
    let bin = TempDir::new(&format!("chora-apps-{tag}"));
    std::fs::create_dir_all(&bin).unwrap();
    for (name, code) in [
        ("fuzzel", r#"cat >"$(dirname "$0")/rows""#),
        ("chora-tiling", "exit 0"),
    ] {
        let path = bin.join(name);
        std::fs::write(&path, format!("#!/bin/sh\n{code}\n")).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }
    let flavor = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../flavors/tiling");
    let status = Command::new(env!("CARGO_BIN_EXE_chora-tiling"))
        .args(["--launch", "fuzzel"])
        .env_clear()
        .env(chora_scene::ipc::SOCKET_ENV, core.socket())
        .env("PATH", format!("{}:/usr/bin:/bin", bin.display()))
        .env("CHORA_FLAVOR_DIR", flavor)
        .env("LANG", lang)
        .status()
        .unwrap();
    assert!(status.success());
    let rows = std::fs::read_to_string(bin.join("rows")).unwrap();
    rows.lines()
        .map(|l| l.split('\0').next().unwrap_or(l).to_owned())
        .collect()
}

#[test]
fn the_apps_list_offers_the_moves_with_a_window() {
    let rows = rows("window", true);
    let moves = rows
        .iter()
        .filter(|r| r.starts_with("Move window to"))
        .count();
    assert_eq!(moves, 3, "{rows:?}");
}

/// rtmr1-3: without a focused window no row moves anything, and the
/// other rows of the flavor stay.
#[test]
fn the_apps_list_offers_no_move_without_a_window_rtmr1_3() {
    let rows = rows("no-window", false);
    let moves: Vec<&String> = rows
        .iter()
        .filter(|r| r.starts_with("Move window to"))
        .collect();
    assert!(moves.is_empty(), "{moves:?}");
    assert!(rows.iter().any(|r| r == "Dark theme"), "{rows:?}");
}

/// rtmr2-3: a focus that cannot be read counts as a window, so the three
/// rows that move one stay.
#[test]
fn a_failed_read_of_the_focus_counts_as_a_window_rtmr2_3() {
    let rows = rows_in("refused", &core(false, true), "C");
    let moves = rows
        .iter()
        .filter(|r| r.starts_with("Move window to"))
        .count();
    assert_eq!(moves, 3, "{rows:?}");
    assert!(!rows.iter().any(|r| r == "No window to move"), "{rows:?}");
}

/// rtmr2-5: without a window one row says "No window to move", the word
/// of the Looks picker, and no other row moves anything; with a window
/// it is not there.
#[test]
fn the_apps_list_says_when_there_is_no_window_to_move_rtmr2_5() {
    let without = rows("says-no-window", false);
    let said = without.iter().filter(|r| *r == "No window to move").count();
    assert_eq!(said, 1, "{without:?}");
    let german = rows_in("says-no-window-de", &core(false, false), "de_DE.UTF-8");
    let said = german
        .iter()
        .filter(|r| *r == "Kein Fenster zum Verschieben")
        .count();
    assert_eq!(said, 1, "{german:?}");
    let with = rows("says-window", true);
    assert!(!with.iter().any(|r| r == "No window to move"), "{with:?}");
}
