# mc-remote-flake: the mc-remote cell is red under load, green alone (rc 3; sh-101, sh-103, 12-08 inbox: 3 in 4 days; ~0.6 %)

Model: sonnet, effort medium
Red on head: mc-remote flake on dev 93652763c: "volume-mouse at 1280x800: the door says 'Volume 50%' at the start" (full gate 12-11, sh-103; also 12-08 land-r2) and "chat-enter at 1280x800: no field with a send label in the capture" (beat0-flight-r2 landing 12-10, sh-101); green alone each time.
Base: 93652763cb3e43e843bd84b30cdcd16933a8b80e (dev)
Command: `for i in $(seq 6); do tests/merge-gate.sh --only mc-remote --jobs 4 || echo RED $i; done` with load beside it (a second `cargo build --workspace --release` or a 4-way `yes > /dev/null`); red = any RED line.
Steps:
1. Count under load on the base; on red keep the capture and the scene query at that moment. Cause in one sentence per red line: harness (capture or read before the door or field is drawn, a sleep) or product (state late or lost).
2. Red first, own commit: a pin red every time on the base. Then the fix: the harness waits on state (until_ok on a query, no sleep); a product cause gets a product fix and a unit test. One wait helper for both lines if the cause is shared.
3. After: 6 of 6 green under load; land with `LAND_JOBS=4 tools/land.sh`.
Read: findings/shared.md rows sh-101, sh-103; tests/merge-gate.sh (grep -n "^mc-remote|"); the scripts it names (grep -n "Volume 50%\|send label"); tests/gate-lib* (grep -n "until_ok").
Done when: counts before and after, landed on dev, sh-101 and sh-103 closed, reports/mc-remote-flake.md on claude/session-log, message to the PM.
Context: stop at 150 k.
