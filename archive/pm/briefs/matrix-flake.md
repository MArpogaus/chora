# matrix-flake: "tiling-first: no rect of the tile" under load (rc 3; sh-91, sh-102: 2 in 7 days; ~0.5 %)

Model: sonnet, effort medium
Red on head: matrix flake on dev 93652763c: "tiling-first: no rect of the tile" (jq: null (null) and number (2) cannot be divided) in the sh88-reflow landing 12-10 (sh-91) and the full gate 12-11 (sh-102), green alone each time. Two flake rows in 7 days: a fix lane before any MINOR (procedures 4).
Base: 93652763cb3e43e843bd84b30cdcd16933a8b80e (dev)
Command: `for i in $(seq 8); do tests/merge-gate.sh --only matrix --jobs 4 || echo RED $i; done` with load beside it (a second `cargo build --workspace --release` or a 4-way `yes > /dev/null`); red = any RED line.
Steps:
1. Count under load on the base; on red log the scene query the step read (the tile node and its rect) at that moment. Cause in one sentence: harness (reads before the tile has a rect) or product (the rect is missing or late).
2. Red first, own commit: a pin red every time on the base. Then the fix: the harness waits on state (until_ok on a query, no sleep); a product cause gets a product fix and a unit test.
3. After: 8 of 8 green under load; land with `LAND_JOBS=4 tools/land.sh`.
Read: findings/shared.md rows sh-91, sh-102; tests/merge-gate.sh (grep -n "^matrix|"); the script it names (grep -n "no rect of the tile"); tests/gate-lib* (grep -n "until_ok").
Done when: counts before and after, landed on dev, sh-91 and sh-102 closed, reports/matrix-flake.md on claude/session-log, message to the PM.
Context: stop at 150 k.
