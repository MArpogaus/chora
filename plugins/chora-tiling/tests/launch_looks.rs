//! rtm1-2: `--launch looks` against a core whose `clients.list` fails shows
//! one notice and exits with a failure; and with no other look a notice
//! says so where a menu had one row that did nothing (12-24).

use chora_kit::testing::FakeCore;

#[test]
fn a_failed_clients_list_shows_one_notice() {
    let core = FakeCore::start();
    core.refuse_next("clients.list");
    let log = core.record(|method, params| {
        (method == "methods.call" || method == "clients.list").then(|| format!("{method} {params}"))
    });
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_chora-tiling"))
        .args(["--launch", "looks"])
        .env(chora_scene::ipc::SOCKET_ENV, core.socket())
        .status()
        .unwrap();
    assert!(!status.success());
    let lines = log.lock().unwrap().clone();
    let shown = lines
        .iter()
        .filter(|l| l.starts_with("methods.call") && l.contains("notify.show"))
        .count();
    assert_eq!(shown, 1, "notices shown: {lines:?}");
}

#[test]
fn without_another_look_a_notice_says_so_and_no_menu_opens() {
    let core = FakeCore::start();
    core.answer_with(
        "clients.list",
        serde_json::json!([{"name": "tiling"}, {"name": "assistant"}]),
    );
    let log = core.record(|method, params| (method == "methods.call").then(|| params.to_string()));
    let status = std::process::Command::new(env!("CARGO_BIN_EXE_chora-tiling"))
        .args(["--launch", "looks"])
        .env(chora_scene::ipc::SOCKET_ENV, core.socket())
        .env("PATH", "/nonexistent")
        .env("LANG", "C")
        .status()
        .unwrap();
    assert!(status.success(), "no menu was started");
    let said = log.lock().unwrap().join("\n");
    assert!(said.contains("No other look is running"), "{said}");
}
