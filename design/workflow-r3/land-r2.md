# land-r2: changes the tools of land-r1 need (input for the brief)

Source: design/workflow-r3.md. Checked against the land-r1 brief and trunk dc6834319; claude/land-r1 had no commit at 12-08 14:45, so a point may already be met: check each on its head first. One red check per change, as its own commit.

## tools/land.sh
1. One merge commit per landing. In a detached worktree at origin/<trunk>: `git merge --no-ff <lane head> -m "Merge branch 'claude/X' into <trunk>"` with the owner identity; the gate runs on that commit; `git push origin HEAD:<trunk>`. Not "merge trunk into the lane and push the lane head": that puts the lane's history on the first-parent line of trunk. Selftest: after a landing the trunk head is a merge whose first parent is the old trunk head. Why: `git revert -m 1`, `git bisect --first-parent`, and the week report counts first-parent merges.
2. Area cells come from tests/cells-for.sh (on trunk, with tests/cells-for-selftest.sh; it always holds pre-commit, ci-check, build, test, clippy and sends crates/chora, chora-kit, chora-scene and root Cargo files to every cell). No second map. If tests/areas.toml exists: show that both pick the same cells for the last 39 landings, then delete one.
3. Trunk name in one file, tests/trunk (one line). Read by land.sh, trunk-watch.sh, merge-gate.sh:147, cells-for.sh:22, red-first.sh:88, merge-gate-selftest.sh:590, 759, 761; tests/cells-all.txt regenerated. land.sh refuses any other push target.
4. Trunk moved during the run: redo the merge on the new head; rerun the fast tier plus the cells that both `cells-for.sh` of the lane diff and of the trunk delta pick (11-21 t95: two lanes green alone, red together). At most 3 tries.
5. Run record: append one line to reports/gate-runs.tsv on claude/session-log: UTC time, head sha, tree sha, lane, tier (fast+cells or full), cells, result, wall seconds, box (nproc, fuzzel version). A full green on a tree counts for every head with that tree.
6. Refusals: a SKIP in any cell it runs (no --allow-skip); a diff that raises a number in tools/*-ratchet.list or lowers the count of `fail "` lines in tests/gate-*.sh without a findings id in the commit (selfcheck 12-07; check whether style-r1 built it); a known-red entry for a check that is green on trunk; more than 3 known-red entries or one older than 48 h, unless the landing removes an entry.
7. Output for small contexts: one line per step; on red the last 30 lines of the first red log; `tools/land.sh --status` prints one line (step n of m, last result, wall). The run is a tracked background task that the lane polls in the same turn.
8. `tools/land.sh --revert <merge sha>`: `git revert -m 1`, the fast tier plus the cells of the reverted diff, push, a gate-runs line. It prints the reland steps: on the lane branch revert the revert, add the red check, fix, land.

## tests/merge-gate.sh, tests/gate-lib.sh
9. `--keep-going`: run every selected step, list every red at the end, exit 1. Today the gate stops at the first red (t184 met four stale checks in four runs; demo-int needed 92 single runs to list 15 reds).
10. Known-red per check: tests/known-red.txt, lines `step|FAIL text|finding id|date`. `fail` in gate-lib.sh (line 91) prints `KNOWN-RED: <text>` and returns for a listed text; the step fails at its end if a listed text did not fire ("remove the entry"). A known-red step stays in full runs. The `known-red-STEP` prefix (merge-gate.sh:410, whole step out of full runs) stays only for a step whose later checks depend on the failed one; it counts against the same cap.
11. Tools and binaries: under land.sh and trunk-watch.sh a pinned tool below its minimum fails the run (today: SKIP, merge-gate.sh:484-505); the build step runs before any cell (settings-dark-paths is red 3 of 3 on stale binaries, todo.md).

## tools/trunk-watch.sh
12. Never detached alone: setsid and nohup runs died on 11-23, 12-04 and 12-08 when the idle container was reclaimed. The runner session is woken by an hourly cron bound to it and polls a tracked background task in the same turn. A full run must end inside the 2 h tool limit: --jobs 3 or 4 (floor 2626 s at --jobs 4, todo.md); split the step list in two halves if a run nears 110 minutes.
13. Picks the newest trunk head without a full line in gate-runs.tsv (by tree sha); older heads are skipped.
14. Flake rule: each red step is rerun alone once with `--only`. Green alone: a row in findings/shared.md (cell, head, box, load, rerun wall). The second row for one cell within 7 days: a message to the PM "fix lane".
15. A real red: `git bisect --first-parent` between the last full-green head and the head, each step `--only <red steps>` after a build (minutes, not full runs); first rerun the red steps on the newest head (a fix may have landed); then `land.sh --revert`, a findings row, send_message to the lane and the PM.
16. A trunk head without a land.sh line in gate-runs.tsv (pushed around the tool): a message to the PM.
17. CI as a second box: `gh api repos/MArpogaus/chora/commits/<sha>/check-runs`; ci.yaml, pre-commit.yaml and docs.yaml run on every push to dev. A CI-only red is a red with box = ci.

## Session-log tools (PM side, small)
18. tools/start_lane.sh: keep the checks committed, Lanes row, Model, Red on head. Add: `Base:` sha is an ancestor of origin/<trunk>; from the third brief whose `Red on head:` names the same check id, a `Cause:` line naming a file that exists. Remove the greps for same turn, identity hook, Step 0, tokens dump, `--only` ci-check, Gate `--only`, `Checked:`. Print the brief followed by design/workflow-r3/lane-rules.md (moved to lane-rules.md at the root) as the create_session prompt.
19. tools/lanes.py: delete rule 8 (MERGE-OK 12 h) and rule 9 (3 log commits an hour); the base branch name becomes the trunk.
20. tools/check_log.py: delete check_merge_has_status; add procedures.md to MAX_BYTES (3000).
21. tools/triggers.md: the 2 h watchdog becomes the hourly pulse (update_trigger on trig_011UMxwYQRqwjHmDdYnz6mQa, cron `15 * * * *`, text of routines 1); a second hourly cron bound to the trunk-watch runner.
