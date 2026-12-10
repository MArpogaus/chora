# test-strategy (brief briefs/test-strategy.md, base dev a83e9e4f2, read-only review)

## Summary for the owner (5 lines)

1. In 41.6 h (12-08 16:31 to 12-10 10:05) the gates ran 21.4 h; 10.7 h of that went to runs that ended red, and 15.9 h (75 %) to 11 runs with 81+ steps.
2. The largest waste is not flakes: a flake already costs one rerun alone (land.sh `flake_rerun`). It is runs that go on for an hour after a static step is red, and the full gate of trunk-watch at `--jobs 1` (9500 s).
3. Three small changes give most of it: trunk-watch at `--jobs 4` (about 6500 s per run), stop at a red static step (4456 s measured on 12-09), a new gate step no longer picks all 92 cells (beat4-lay).
4. Per-step seconds are recorded nowhere on the log branch; the newest full table is of 12-04. One line in land.sh fixes that and decides proposals 4 and 8. Build it first.
5. Nothing here weakens a check: every proposal removes a repeat with the same input, changes an order, or adds a record.

## Measured

Source: reports/gate-runs.tsv (17 rows), findings/shared.md sh-84..sh-97, reports/land-fast.md,
reports/gate-shard.md (12-04, the last per-step table), step lines quoted in reports since 12-05.

### Runs by plan (gate-runs.tsv, all on nproc=4)

| plan | runs | wall s (each) | sum | ended red |
|---|---|---|---|---|
| fast tier only, 11 steps | 1 | 815 | 815 | 0 |
| fast + cells, 13 to 15 steps | 3 | 1586, 1441, 1415 | 4442 | 0 |
| fast + every cell, 81 to 92 steps | 10 | 4402 3933 2272 5416 4516 6148 6269 7000 4857 4030 | 48843 | 8 |
| land-fast (91 steps, then 2 retries of 15 and 14) | 1 | 8518 = 6152 + 1156 + 1210 | 8518 | 0 |
| full gate, trunk head | 2 | 4829, 9500 (trunk-watch, `--jobs 1`) | 14329 | 0 |
| all | 17 | | 76947 (21.4 h) | 8 runs, 38570 s (10.7 h) |

The 8 red runs: ratchets (static, 4516 s), acts-construct, pull, cylinder (real reds, sh-90 old red),
launcher-click (box, sh-83), mc-remote and xp-readable (flakes before the flake rule, sh-84, sh-71),
construct-extra (beat4-lay, 4030 s: gate-lib and pull were red, the lane stopped it by hand at step 17 of 87).

### Critical path at LAND_JOBS=4

The gate runs red-first, identity, ratchets, gate-lib, build, test, clippy, 2d-guard one at a time,
then the rest four at a time in table order (acts-construct, pull, leak first). So
wall = serial phase + (sum of the other steps) / 4; gate-shard measured this floor exactly
(2626 s floor, 2625 s run). The longest step does not bind; only the sum and the serial phase do.

| step | s | source |
|---|---|---|
| acts-construct | 970 to 983 | 12-04, 12-09 |
| pull | 522 to 759 | 12-04, 12-08 |
| playbook | 648 | one line since 12-05 |
| leak | 475 | 12-04 |
| cylinder | 374 | 12-10 |
| matrix | 328 to 386 | 12-04, 12-09 |
| layout-* (4 shards) | 338 to 350 each | 12-04 |
| tiling-look-1 | 361 | 12-04 |
| settings-dark-paths | 333 | one line |
| doors-a | 288 | one line |
| serial phase, warm | 545 | 12-04 |
| serial steps, medians of the lines in reports | test 192, 2d-guard 143, gate-lib 75 (max 178), ci-check 72, build 22, clippy 15 | all dates |

Not measured: the split of the fast tier today. A warm retry of 14 to 15 steps took 1156 and 1210 s
(land-fast tries 2 and 3) against 545 s serial on 12-04, so about 600 s of every landing are not
explained by any number on the log branch (see proposal 7).

### Flakes, 12-08 to 12-10 (tsv verdicts and rows sh-84 to sh-97)

| step | times | rows |
|---|---|---|
| mc-remote | 3 | sh-84 (two tries), sh-96 |
| matrix | 2 | sh-85, sh-91 |
| playbook | 2 | sh-86, trunk-dev run |
| xp-readable | 2 | sh-71 again (chat.show race) |
| agent / e2e (agent.sh, gate-0.8-1) | 3 | sh-88 (fixed), sh-92, sh-95 |
| construct-extra, doors-b, screencast, tiling-bar | 1 each | sh-93, sh-94, sh-97 |

6 of the 16 came from the one run at `--jobs 5` (land-fast try 1). At `--jobs 3` a 91-step run had 0 to 3.
A flake costs the step alone once more (matrix 367 s, playbook 648 s), not a try: the brief's
"one flaky cell costs a whole try" was true until land-r2 (12-08), not on a83e9e4f.

## Proposals, ranked by hours saved per week

Week = the 41.6 h sample times 4. "Stops catching" is the risk column of the brief.

### 1. trunk-watch runs the full gate at `--jobs 4` and finds its last green in gate-runs.tsv
- Change: tools/trunk-watch.sh `run_inner`: `"$gate" --keep-going --jobs "${TRUNK_WATCH_JOBS:-4}" --base "$base"` (today no `--jobs`, so 1). `last-green` and "already run" read the newest `full` + `green` row of reports/gate-runs.tsv when `~/.cache/chora-trunk-watch` is empty (a new container), and the run appends its row with `land.sh --record` (today by hand).
- Saving: 9500 s to about 3000 s per head (545 + 8900 / 4; 2625 s measured at 81 steps on 12-04). At 1 to 2 heads a day: 13 to 25 h of box time a week, and a red trunk is known after 50 min, not 2 h 40. The run then fits the 2 h background limit (friction 12-08 13:18) and a lost container costs at most 50 min (friction 12-08 13:36, 12-09 10:05).
- Stops catching: nothing; reds under load run once more alone (already in `run_inner`).
- Cost: small lane (2 files, tests/trunk-watch-selftest.sh gets two cases).
- Proof: selftest red first (stub gate prints its arguments; a state directory that is empty with a tsv row); then one real run, `gate wall` under 3600 s.

### 2. A red static step stops the landing gate at once
- Change: tests/merge-gate.sh `wait_step`: with `--keep-going`, red-first, identity and ratchets stop the run like build does (`[ "$name" != build ]` becomes a list). They read commits and counts, run in the first minute and cannot flake.
- Saving: 12-09 02:41 red:ratchets ran 4516 s for a verdict known after about 60 s: 4456 s. One such run in the sample: about 5 h a week. Also `land.sh --status` should name the red steps so far (one grep), so a lane sees a red gate-lib or test at minute 5 and not at minute 70 (beat4-lay 4030 s).
- Stops catching: the cell reds of the same try are seen one try later, when a static step is red too. That try costs 1 minute.
- Cost: tiny (one condition, one status line, one case each in merge-gate-selftest and land-selftest).
- Proof: selftest: a steps file with a red `ratchets` and a later step; the later step has no line.

### 3. A new or changed gate step picks its own cell, not all 92
- Change: move the `name|command` table of `default_steps` to tests/gate-steps.txt (read with the same expansion of `$repo` and `$base`); tests/cells-for.sh rule 4b keeps "every cell" for tests/merge-gate.sh, and for gate-steps.txt picks the steps whose line changed (`git diff` of the file, first field).
- Saving: beat4-lay added one line (playbook-beat4) and got 87 steps; its plugin diff alone picks the construct cells. About 0.7 to 1 h per such landing, one in the sample: 3 to 4 h a week.
- Stops catching: nothing in the harness logic (merge-gate.sh still picks all). A table line that breaks another step by order only; the full gate on the dev head catches it.
- Cost: medium lane (merge-gate.sh, cells-for.sh, cells-all.sh read the new file; three selftests).
- Proof: cells-for-selftest: a diff that adds one line to gate-steps.txt prints the fixed five plus that step.

### 4. Try 2 and 3 do not repeat fast-tier steps whose input is the same
- Change: tools/land.sh `land_lane`, try >= 2: red-first and identity are dropped (they read the lane commits, the same as in try 1); gate-lib, 2d-guard, package-deps, package-lists run only when the cells of the trunk delta name them (the intersect rule that cells already follow). build, test, clippy, ratchets and ci-check always run: two lanes can be green alone and red together.
- Saving: land-fast paid 1156 + 1210 s for two retries, 28 % of its landing. Estimate 300 to 500 s per retry (gate-lib 75 to 178, 2d-guard 143, the rest not measured): decide after proposal 7. About 1 to 2 h a week with three lanes landing a day.
- Stops catching: nothing by construction (same input, same result), if "same input" holds: the selftest must show that a trunk delta under tests/ keeps gate-lib.
- Cost: small lane (land.sh, land-selftest).
- Proof: land-selftest: try 2 plan without red-first, with gate-lib when the delta touches tests/gate-lib.sh.

### 5. Delete the cells that run twice
- Change: tests/merge-gate.sh step table: xp.sh and agent.sh run in the steps `xp` and `agent` and inside e2e-1/e2e-2; persona-selftest.sh in acts-tiling and as its own step; the ratchets in `ratchets` and in `ci-check` (reports/gate-shard.md, "Why not 30 %"). Keep one place each.
- Saving: about 230 s of step time (60 s wall) per full run, and three flake rows of the sample (sh-88, sh-92, sh-95) are the agent cell: half the exposure. Under 1 h a week.
- Stops catching: nothing if the two commands are the same; a lane must diff the arguments and the environment of both places first, and keep both where they differ.
- Cost: tiny; tests/shard-selftest.sh loses its exception list.
- Proof: shard-selftest "no cell in two steps" with no exceptions.

### 6. `LAND_JOBS` unset means 4
- Change: tools/land.sh `run_gate`: `${LAND_JOBS:-4}`, and the header line. Lane rule 4 already says 5 is wrong (6 flakes, 6152 s against 4857 s for the same 91 steps at 3); the default still is 5.
- Saving: about 1300 s for each full run a lane starts without the variable. Zero while every lane obeys rule 4; it removes the trap and a line of every brief.
- Stops catching: nothing.
- Cost: one line, one land-selftest case (the case of land-fast change 4 turns).
- Proof: land-selftest.

### 7. Record the seconds of every step (build first: it is the meter for 4 and 8)
- Change: tools/land.sh `record` and trunk-watch: append the lines `step result seconds` of gate.log to reports/gate-steps.tsv (utc, head, jobs, step, result, s) in the same commit as the run line. `--jobs` goes into the box column.
- Saving: none by itself. This review could not split the fast tier (1156 s warm) or name today's slowest cells: the newest table is 6 days and 11 steps old.
- Stops catching: nothing. Cost: tiny. Proof: land-selftest reads the file after a stub landing.

### 8. One lane on the three longest waits, after 7 has a week of rows
- Change: acts-construct (970 s), pull (522 to 759 s), playbook (648 s) are a quarter of all step time, and the CPU is 45 % idle during a `--jobs 4` run: the steps wait. tools/sleep-ratchet.list counts 777 sleep lines. Replace fixed sleeps in these three scripts by the waits on state the gate-lib already has; the ratchet number falls in the same commit.
- Same lane, if 7 shows 2d-guard over 300 s in a fresh container: it builds base 8742dee cold into /home/user/target-base once per container, so once per lane. Commit its 11 captures (640x400) under tests/ and build the base only when they are missing or with a flag.
- Saving: not measured; 20 % off the three steps is 120 s wall per full run. Stops catching: a wait on state is stricter than a sleep; committed captures turn red on every box if the renderer of the image changes, which is loud. Cost: medium lane. Proof: each script 6 of 6 green under load, before and after seconds from gate-steps.tsv.

## Looked at and not proposed
- A single-cell retry before failing a try: exists (land.sh `flake_rerun`, trunk-watch `run_inner`).
- A cheaper smoke set: exists since land-fast (four smoke cells, 4 to 16 s).
- More shards or longest-first order: the gate is at its floor (serial + sum / 4); order changes nothing.
- `--jobs` above 4: measured twice (6 on 12-04, 5 on 12-10): load-timed cells turn red.
- Unit tests in place of a headless cell: no data on the log branch says which cell asserts what a unit test could; needs the rows of 7 and a read of the cells, outside this brief.
- A flake round for mc-remote, matrix, playbook, xp-readable: worth a lane for the noise (rows sh-84, 85, 86, 71, 91, 96), but each costs minutes, not a try.

## Open points
- Proposals 1 and 3 touch harness paths: each landing runs every cell once (rule 4b). Land 2, 6 and 7 as one harness lane, then 1, then 3.
- The numbers for 4 and 8 are estimates and say so; all others are from rows named above.
