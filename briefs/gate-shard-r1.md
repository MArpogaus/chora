# gate-shard-r1 (owner 12-04 13:01 item 4: shard the long gate cells; 12:59 "radically faster without quality loss")

Model: sonnet, effort high (harness change, same cells, measurable)
Checked: predecessor none; train-runner reports t174 full gate ~45 min at --jobs 4, reds sh-56/sh-57 flakes (flake-hunt-r1 owns those); vision card: stability over new features, gate must stay the same set of cells.
Red on head: a full gate at --jobs 4 takes ~45 min wall on 670e79d0; the longest steps run their cells one after another and bound the wall time.
Lane: cloud, claude/gate-shard-r1 at 670e79d0. Stop at 250 k context (grep logs, never cat whole logs). One area: tests/merge-gate.sh step table and the step scripts it calls (tests/*.sh, tests/e2e-sequence.sh). No product code, no cell logic change, no test removed or skipped. flake-hunt-r1 owns sh-52..57: do not fix flakes here.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `git fetch origin claude/autonomous-dev-session-3w-i33pg7 && git merge --no-edit FETCH_HEAD`, `cargo check --workspace`, `cargo build --workspace`. A failure: send_message the PM "gate-shard-r1 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read conventions.md on claude/session-log first; dev-conventions of MArpogaus/agent_skills dev. KISS: split a long step into N named steps (e.g. e2e-1..e2e-3, cube-a/cube-b) over its existing cell list; no new runner, no new dependency.
Subagents: haiku for timing runs and greps only.
1. Measure: full gate `CARGO_BUILD_JOBS=4 tests/merge-gate.sh --jobs 4` (no --push) detached with setsid nohup, poll in the same turn; table of step wall times (top 10) into the report.
2. Red first: a selftest (tests/merge-gate-selftest.sh or a new tests/shard-selftest.sh run by gate-lib) that the union of cells over all steps after sharding equals the list before (a checked-in tests/cells-all.txt from step 1); commit it, red if needed.
3. Shard the steps longer than 1.5x the median so no step exceeds ~8 min; keep --only of the old name working (alias runs all its shards).
4. Measure again 2x; the cell union selftest green.
Never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
Report: reports/gate-shard.md "## r1" on claude/session-log (base, head, before/after step table, wall time before/after, cell count before/after, gate lines); then send_message the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN (at most 5 lines).
Rules: push claude/gate-shard-r1 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only your report); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash. Commit and push every finished step (the session may stop at the weekly reset 12-05 04:00 UTC).
Done when: same cell union (selftest green); full gate wall at --jobs 4 at least 30 % below step 1 in two runs; gate EXIT 0 twice (a known flake sh-52..57 named with its log line and rerun counts as pass).
