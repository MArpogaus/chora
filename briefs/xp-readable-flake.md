# xp-readable-flake: "assistant.chat.show is no exported method" under load (rc 3; sh-86, sh-100, xp-64: 3 in 3 days; ~0.6 %)

Model: sonnet, effort medium
Red on head: xp-readable flake on dev 93652763c: `choractl: assistant.chat.show is no exported method (code 1)`, `FAIL: chat.show failed` in landing gates 12-08 (sh-86), 12-10 (sh-100, xp-64), green alone each time. The method is called before the assistant plugin has exported it.
Base: 93652763cb3e43e843bd84b30cdcd16933a8b80e (dev)
Command: `for i in $(seq 8); do tests/merge-gate.sh --only xp-readable --jobs 4 || echo RED $i; done` with load beside it (a second `cargo build --workspace --release` or a 4-way `yes > /dev/null`); red = any RED line.
Steps:
1. Count under load on the base; on red log the exported methods at that moment (`choractl` list or query). Cause in one sentence: the cell calls before the export (harness) or the plugin drops or delays its exports (product).
2. Red first, own commit: a pin red every time on the base (call chat.show right after the session starts, or a unit test of the export order). Then the fix: the harness waits until the method is exported (until_ok on a query, no sleep); a product cause gets a product fix and a test. If other cells call assistant.* the same way, they get the same wait (grep -rln "assistant.chat" tests).
3. After: 8 of 8 green under load; land with `LAND_JOBS=4 tools/land.sh`.
Read: findings/shared.md rows sh-86, sh-100; findings/xp.md row xp-64; tests/gate-xp-readable.sh (grep -n "chat.show"); tests/gate-lib* (grep -n "until_ok").
Done when: counts before and after, landed on dev, sh-86 and xp-64 closed, reports/xp-readable-flake.md on claude/session-log, message to the PM.
Context: stop at 150 k.
