# construct-extra-flake: the construct-extra cell fails fast under load, green alone (rc 3; sh-93, sh-106, sh-112; ~0.5 %)

Model: sonnet, effort medium
Red on head: construct-extra flake on dev: sh-112 (e5b8b4745 full gate 12-11, red after 112 s, green alone 861 s), sh-106 (a2c8d6737, same 112 s red), sh-93 (land-fast gate 12-10: "failed to roundtrip Wayland display: Connection reset by peer" from fuzzel). Three flake rows in 7 days: a fix lane (procedures 4).
Base: d7b662316b9bf3df203ce9fe1c9a41e5ab24c16e (dev)
Command: `for i in $(seq 6); do tests/merge-gate.sh --only construct-extra --jobs 4 || echo RED $i; done` with load beside it (a 4-way `yes > /dev/null`, or `cargo build --workspace --release` in a second worktree); red = any RED line.
Steps:
1. Count under load on the base. On a red, keep the first failing line and the log around it (the red is at about 112 s: an early step, not a slow one). Cause in one sentence: harness (a start not waited for, a sleep, a stale query) or product (a client connection reset by the compositor).
2. Red first, own commit: a pin red every time on the base (the race forced, not a selftest of a helper). Then the fix: harness waits on state (until_ok on a query, no sleep); a product cause gets a product fix and a unit test.
3. After: 6 of 6 green under load; land with `LAND_JOBS=4 tools/land.sh`.
Read: findings/shared.md rows sh-93, sh-106, sh-112; tests/gate-construct-extra.sh (or the file `grep -rln construct-extra tests/` names), the first 120 lines; reports/cube-flake.md (the method of the last flake lane).
Done when: counts before and after, landed on dev, sh-93, sh-106, sh-112 closed in findings/shared.md, reports/construct-extra-flake.md on claude/session-log, message to the PM.
Context: stop at 150 k.
