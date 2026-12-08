# land-r2: fix land-r1's tools by design/workflow-r3/land-r2.md points 1-11, then land this lane as the first landing (owner 12-08 14:17, 14:36; ~0.7 %)

Model: sonnet, effort high (harness scripts; one merge per landing, known-red per check; several moving parts)
Checked: reports/merge-strategy.md "## land-r1" (head 14b6219a9: --tier fast, --areas with tests/areas.toml + areas.py, --keep-going, fuzzel check, land.sh ff design, trunk-watch.sh detached; dry-run not finished, not landed); design/workflow-r3.md changes 3-7 and design/workflow-r3/land-r2.md (Fable 12-08); vision card "stability beats look".
Red on head: none known (harness; no gate cell red because of it).
Base: 14b6219a9 (claude/land-r1 head). Trunk: claude/autonomous-dev-session-3w-i33pg7 (moves to dev after your landing; the PM does that merge).
Read first, only these (line ranges by grep, not whole files): design/workflow-r3/land-r2.md points 1-11; design/workflow-r3.md rows 3-7; reports/merge-strategy.md "## land-r1"; tools/land.sh, tests/areas.py, tests/cells-for.sh on your head.
Scope (points of design/workflow-r3/land-r2.md; check each on the head first, land-r1 may have met it):
1. land.sh: one --no-ff merge commit per landing, in a detached worktree at origin trunk, gate on that commit, push HEAD:trunk. Selftest: trunk head after a landing is a merge whose first parent is the old head.
2. One area map: tests/cells-for.sh. Compare areas.py with cells-for.sh on the last 39 first-parent landings of trunk; keep one (cells-for.sh unless areas.py is strictly better and replaces it), delete the other and its selftest.
3. Trunk name in tests/trunk (one line), read by land.sh, trunk-watch.sh and the gate files named in point 3.
4. Trunk moved: redo the merge on the new head; fast tier plus the cells both diffs pick; at most 3 tries.
5. reports/gate-runs.tsv line per run on claude/session-log (fields in point 5; a full green on a tree counts for every head with that tree).
6. Refusals of point 6 (SKIP, ratchet raise or fewer `fail "` lines without a findings id, known-red rules).
7. Small output (point 7) and `--status`.
8. `land.sh --revert <merge sha>` (point 8).
9-10. merge-gate --keep-going (exists: check) and known-red per check in tests/known-red.txt via gate-lib `fail` (point 10); cap 3 entries, 48 h; tests/known-red.txt starts empty.
11. Under land.sh and trunk-watch.sh a pinned tool below its minimum fails; the build step runs before any cell.
Not yours: trunk-watch rework (points 12-17, a later lane), session-log tools (18-21, the PM).
Order: each change a red check first as its own commit; never weaken or delete a check (except deleting the duplicate map of point 2 with its selftest); do not add any known-red entry.
Done when: selftests green; `tools/land.sh --dry-run` green; then land this lane for real with tools/land.sh (the first landing by the new path: one merge commit on trunk); then `tests/merge-gate.sh --keep-going` once on the landed trunk head (a tracked background task you poll in the same turn), its line in reports/gate-runs.tsv.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "land-r2 BLOCKED: <line>" and stop.
Context rule: gate output one line per step (grep -E 'PASS|FAIL|SKIP|red|ok '); on red the last 20 lines of the first red log only; no whole-file reads of merge-gate.sh.
Handback: "## land-r2" in reports/merge-strategy.md on claude/session-log (points 1-11 met or not with sha, fast tier wall time, landing merge sha, full gate result); then `python3 tokens.py dump --name land-r2 >> usage/ledger.jsonl` on claude/session-log; send_message the PM, at most 6 lines.
Rules: push claude/land-r2, claude/session-log, and trunk only through tools/land.sh (fetch and merge on reject, no force push); owner identity on every commit (git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com"); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 230 k (push, report, message the PM). Keep tool output short. Before ending: `pgrep -fa 'chora --headless'` empty.
