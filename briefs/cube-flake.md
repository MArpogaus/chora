# cube-flake: the cube cell is red under load, green alone (rc 3; sh-98, sh-100 second landing; ~0.6 %)

Model: sonnet, effort medium
Red on head: cube flake on dev 93652763c: sh-98 (full gate 12-10, "co-79 r8: the told Super+Alt+2 in a pane with a face manager that cannot start told nothing (notices: ''), cube {"mode":"use","faces":[]}") and the gate-harness landing 12-10 18:13 (sh-100), both green alone. Two flake rows in 7 days: a fix lane before any MINOR (procedures 4).
Base: 93652763cb3e43e843bd84b30cdcd16933a8b80e (dev)
Command: `for i in $(seq 8); do tests/merge-gate.sh --only cube --jobs 4 || echo RED $i; done` with load beside it (`stress-ng` is not installed: run `cargo build --workspace --release` in a second worktree as load, or a 4-way `yes > /dev/null`); red = any RED line.
Steps:
1. Count under load on the base and log the notices and the cube state on red (not only the fail line). Cause in one sentence: harness (a wait on a sleep or a stale query) or product (the notice is lost or late).
2. Red first, own commit: a pin red every time on the base (a unit test or the cell with the race forced). Then the fix: the harness waits on state (until_ok on a query, no sleep); a product cause gets a product fix and a unit test.
3. After: 8 of 8 green under load; land with `LAND_JOBS=4 tools/land.sh`.
Read: findings/shared.md rows sh-98, sh-100; tests/gate-construct-cube.sh (grep -n "co-79" ; the r8 block); briefs/flake-cube-r1.md (an earlier cube flake, for the method).
Done when: counts before and after, landed on dev, sh-98 closed in findings/shared.md, reports/cube-flake.md on claude/session-log, message to the PM.
Context: stop at 150 k.
