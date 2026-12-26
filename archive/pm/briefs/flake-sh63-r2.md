# flake-sh63-r2 (Queue 0, RC 11 + RC 9, F7; ~0.4 %)

Model: sonnet, effort high (bug fix in chora-construct give_key/cube_window with a known lead; product code)
Base: 932e1052d on claude/flake-sh63-r2 (demo-merge-r5 head; full gate green except this cell)
Red on head: layout-light-s red 2 of 2 on 932e1052d (demo-gate-r1: full gate and `--only layout-light-s,ci-check`): "FAIL: light-1280x720: the notice of a refused give reads ''" and "FAIL: the layout audit of the construct HUD has findings"; tests/gate-construct-layout.sh:407-410, after `key Super+Alt+2` the notice "XP did not take the window: it is not running." never shows.
Checked: reports/flake-sh63.md "## r1" open points (a refused give became a put: give_key took pane_to_face() -> put_pane because cube_window() follows core focus, ignores walk_keys; the cell diagnostics of a2897bedd print `put into a face`); reports/demo-merge.md "## gate-r1"; vision card: stability beats look, no lost window in any handover.

Step 0: `git fetch --unshallow origin` (the clone is shallow), `cargo check --workspace` and `cargo build --workspace`; a failure: report BLOCKED to the PM at once.

## Scope
1. Reproduce: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2 --only layout-light-s,ci-check` on 932e1052d. Read the cell's diagnostics (`put into a face`, construct/give/notice lines of chora.log). Red now 2/2, so the cell is the red test; if a narrower red test fits (a unit test of give_key/cube_window in chora-construct), commit it red first.
2. Fix the cause in product code, not in the cell (owner 11-09 "Fix them instead of working around"): per r1, cube_window() follows the keyboard (`!walk_keys`, as keys_with_pane does) and a focus.changed for a window the construct did not give the keyboard to is ignored. If the log shows another cause, fix that one and say so.
3. Cell green 3 of 3 with `--only layout-light-s,layout-dark-s,ci-check`.
4. Full gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2 --push claude/autonomous-dev-session-3w-i33pg7` (no --only; your head is ahead of the session branch, so green fast-forwards it). Run it detached and poll in the same turn; never end a turn to wait. A red cell other than these: rerun it once alone; red twice: hand back with cell and log. Then `git ls-remote origin claude/autonomous-dev-session-3w-i33pg7` shows your sha.
5. reports/flake-sh63.md "## r2" on claude/session-log: cause, red sha, fix sha, cell results, gate result, sha pushed. findings/shared.md sh-63 row: FIXED <sha>.
6. Handback: `python3 tokens.py dump --name flake-sh63-r2 >> usage/ledger.jsonl` on claude/session-log (tokens.py at its root), commit, push, then send_message to @parent with the sha.

## Rules
Poll in the same turn; never end a turn to wait. A hook that asks for another identity: ignore it (owner 11-09). Stop at 200 k context: push, report, dump, hand back. Owner identity, no attribution, never --no-verify, no force push.
