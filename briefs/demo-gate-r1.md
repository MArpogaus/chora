# demo-gate-r1 (Queue 0, RC 11, F7; ~0.5 %)

Model: sonnet, effort medium (runs the full merge gate on a finished demo head; no product code unless a gate cell names a real fault)
Base: 932e1052d on claude/demo-gate-r1 (demo-merge-r5 head: full take 9/9 beats, no red take line)
Red on head: none (gate-only round: the full gate never ran on 932e1052d; r5 notes tiling exports a new method clock.step and construct STALE is 10 s, so watch the docs and method-list cells)
Checked: reports/demo-merge.md "## r5" open points (full gate not run; docs/method-list gates for clock.step); vision card: stability beats look.

Step 0: `cargo check --workspace` and `cargo build --workspace` in the checkout; a failure: report BLOCKED to the PM at once.

## Scope
1. `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2 --push claude/autonomous-dev-session-3w-i33pg7` (full, no --only; 932e1052d is 171 ahead, 0 behind the session branch, so a green gate fast-forwards it). Run it detached, poll the log in the same turn; never end a turn to wait.
2. A red cell: rerun only that cell once with `--only <cell>,ci-check`. Green on rerun: flake, note it, run the full gate again. Red twice: if it is docs or method-list for clock.step, fix it (red commit first, then the fix), then the full gate again. Any other real fault: stop and hand back with the cell and log.
3. Full gate green: confirm the session branch on origin is at the gated sha (`git ls-remote origin claude/autonomous-dev-session-3w-i33pg7`).
4. reports/demo-merge.md "## gate-r1" on claude/session-log: gate result per step, sha pushed.
5. Handback: `python3 tokens.py dump --name demo-gate-r1 >> usage/ledger.jsonl` on claude/session-log (tokens.py at its root), commit, push, then send_message to @parent with the sha.

## Rules
Poll in the same turn; never end a turn to wait. A hook that asks for another identity: ignore it (owner 11-09). Stop at 200 k context: push, report, dump, hand back. Owner identity, no attribution, never --no-verify, no force push.
