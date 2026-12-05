# ti-majors-r3: keys lost or leaked under the open clock calendar in tiling (ti-76 MAJOR; shared RC bar "no stray keys into clients"; rc 1)

Model: sonnet, effort high (keyboard focus between a layer popup and a client; reproduce, fix with a red cell first)
Checked: reports/ti-majors.md "## r2" (ti-72 fixed b0018256f: fuzzel held the keyboard; ti-73 not reproduced, green cell ce9bbc3b6); findings/tiling.md ti-76 (swarm-8 r1 w5, CONFIRMED, media/swarm-8/w5/tiling-w5-018-keys-under-calendar.png) and ti-74 MINOR (Escape does not close the calendar); vision card shared bar: "no stray keys into clients".
Red on head: ti-76 seen by swarm-8 on acfe672e; step 1 confirms it on 3d2bd0d0a with a gate cell.
Lane: cloud, claude/ti-majors-r3 at 3d2bd0d0a (ti-majors-r2 head, in train t183). Stop at 250 k context. Cost about 1.5 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "ti-majors-r3 BLOCKED: <line>" and stop.
Read on claude/session-log: findings/tiling.md ti-74 and ti-76, reports/ti-majors.md "## r2", reports/swarm-8.md wave 5 (steps).
1. Reproduce: tiling, a terminal focused, open the clock calendar, type "ls". Red gate cell first: while the calendar is open no key reaches the client and none is dropped silently; Escape closes it (ti-74, same surface: fix it here only if it shares the cause, else leave the row open).
2. Fix the cause in product code (who holds the keyboard while the popup is open). No demo-only code.
3. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --only), EXIT 0 or only named flakes; the new cell green 3x alone.
4. reports/ti-majors.md "## r3": cause, red and fix commits, gate line, head sha; rows closed with sha; send_message the PM (at most 5 lines).
Done when: the cell is red before and green after the fix; full gate green; report pushed.
Rules: push claude/ti-majors-r3 and claude/session-log only (fetch and merge on reject, no force push on any branch; on claude/session-log change only reports/ti-majors.md and the ti-74, ti-76 rows); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
