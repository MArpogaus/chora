# ti-majors-r2: tiling MAJORs ti-72 (Esc does not close the key list) and ti-73 (window past the right edge after "Tile left" on tag 2) (rc 1)

Model: sonnet, effort high (two keyboard and layout faults in one look; red cells first)
Checked: findings/tiling.md ti-72, ti-73 (swarm-8 r1 wave 2, check-backed; reports/swarm-8.md "## r1 wave 2"); reports/ti-majors.md "## r1" (ti-66 residual stays backlog, not this round); vision card: "beginners must not be stranded"; "no stray keys into clients".
Red on head: ti-72 and ti-73 seen on acfe672e (demo head) by swarm-8 wave 2; step 1 confirms each on the session head 127be1e14 with a gate cell.
Lane: cloud, claude/ti-majors-r2 at 127be1e14 (session head). Stop at 250 k context. Cost about 1.5 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "ti-majors-r2 BLOCKED: <line>" and stop.
Read on claude/session-log: findings/tiling.md ti-72, ti-73; reports/swarm-8.md "## r1 wave 2" (steps, captures).
1. ti-72: red cell: open the key list, press Escape once: it closes (the list says "Esc closes it"); no Escape reaches a client. Fix.
2. ti-73: red cell: one window on tag 2, "Tile left": its rect lies inside the output. Fix.
3. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --only), EXIT 0 or only named flakes; each new cell green 3x alone.
4. reports/ti-majors.md "## r2": cause, red and fix commits per id, gate line, head sha; rows closed with sha; send_message the PM (at most 5 lines).
Done when: both cells red before and green after; full gate green; report pushed.
Rules: push claude/ti-majors-r2 and claude/session-log only (fetch and merge on reject, no force push on any branch; on claude/session-log change only reports/ti-majors.md and the ti-72, ti-73 rows); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
