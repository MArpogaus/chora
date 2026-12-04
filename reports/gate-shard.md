# Gate shard

## r1

Lane gate-shard-r1 (brief briefs/gate-shard-r1.md, owner 12-04 13:01 item 4). Base 670e79d09
(session branch), head 320a5500e on claude/gate-shard-r1. Five commits of tests/ only, no product
code, no cell logic change, no test removed or skipped.

### Result in one line

Same cells (selftest green), but the full gate at `--jobs 4` is 3050 s before and 2625 s / 2628 s
after (-13.9 %), **not** the 30 % of the Done-when. Sharding cannot reach 30 % at `--jobs 4`:
see "Why not 30 %". Gate EXIT 0 twice (runs 6 and 7); runs 1 to 5 before them were red, see
"Reds".

### Before / after (full gate, `CARGO_BUILD_JOBS=4 tests/merge-gate.sh --jobs 4`, no --push)

| | before (670e79d09) | after run 6 | after run 7 |
|---|---|---|---|
| wall | 3050 s (51 min) | 2625 s | 2628 s |
| sum of step times | 9815 s | 9321 s | 9332 s |
| steps | 70 | 81 | 81 |
| longest step | acts 1711 s | acts-construct 983 s | acts-construct 981 s |
| CPU idle (vmstat 10 s) | not sampled | 45.1 % | 45.1 % |
| cells (tests/cells-all.sh) | 185 | 186 (+ shard-selftest) | 186 |

Top 10 steps before: acts 1711, layout 1386, tiling-look 694, construct-hud 573, pull 522,
leak 477, doors 380, matrix 333, e2e 268, tiling-audit 248.
Top 10 after (run 7): acts-construct 981, pull 522, leak 475, tiling-look-1 361, layout-light-l
350, layout-dark-l 348, layout-light-s 340, layout-dark-s 338, matrix 328, construct-hud-dark 295.
Steps over 8 min after: acts-construct (one sequential session of 85 cells, cannot be cut without
changing the cell), pull 8.7 min and leak 7.9 min (one script each, no selector).

### What changed

- `tests/cells-all.sh` lists the cells (each `&&` command of a step; a script that runs several
  cells by argument or environment is written out per cell: e2e commands, layout THEME SIZE, hud
  THEME, doors LOOK, acts unit / live-selftest / LOOK). `tests/cells-all.txt` is the list before
  the cut. `tests/shard-selftest.sh` (run by gate-lib) holds: union equals the list, no cell in
  two steps, e2e shards hold each of the 29 commands once, `--only OLD` runs every shard.
- Shards, each over the cells the script already selects: `acts-tiling` (unit selftests + live
  selftest + tiling), `acts-xp`, `acts-mc`, `acts-construct` (new `gate-acts.sh --no-unit`);
  `layout-{light,dark}-{s,l}` (THEMES, SIZES); `tiling-look-1..3` (the `&&` chain);
  `construct-hud-{light,dark}` (THEMES); `doors-a`, `doors-b` (LOOK args); `e2e-1`, `e2e-2`
  (`tests/e2e-sequence.sh --shard K/N`, also `--list` and a "took N s" line per command).
- `alias:OLD|A,B` lines in the step table: `--only acts`, `--only layout`, `--only e2e` etc. run
  all shards. `--list` shows the shards.
- Order: `acts-construct`, `pull`, `leak` start first (the three long single scripts); the other
  shards sit where their old step was. pre-commit and docs run in the pool (they wait for little
  CPU); gate-lib stays one at a time.
- The gate prints `gate wall: N s`.

### Why not 30 %

With `--jobs 4` the steps after 2d-guard run four at a time, so wall >= serial phase + sum / 4.
Before: serial 545 s + (9815 - 545) / 4 = 2862 s was the floor, the run took 3050 s (a 188 s tail).
After: the floor is 2626 s and the runs took 2625 / 2628 s: the gate is at the floor. More shards
do not help; only less work (sum) or more slots help. At -30 % (2135 s) the sum would have to fall
by 2 300 s, or `--jobs` rise: vmstat shows the CPU 45 % idle during a `--jobs 4` run (the steps
wait for frames and polls), so about 6 jobs would fit the CPU. Whether the timing cells stay green
at 6 is the open question: one informational run at `--jobs 6` (run 8) had 68 of 81 steps green after 1766 s (CPU 31 % idle), then `mc-scale` went red: `FAIL: scene.show of 300 panels again fails after 10013 ms` (a load-timed cell). So 6 is about 2000 s if the timing cells hold; they did not in one run. 5 is untested. Work that is run twice today, left in place
because each is a cell of two steps and the brief keeps the set: `xp.sh` and `agent.sh` in e2e
and in the steps `xp` and `agent` (about 140 s), `persona-selftest.sh` in acts-tiling and as
the step persona-selftest (about 90 s), the three ratchets in `ratchets` and in `ci-check`.
Dropping them from one of the two places would save about 25 s wall at `--jobs 4`.

### Reds on the way (none is from the sharding; each passed alone or on the next run)

| run | step | line | rerun |
|---|---|---|---|
| 1 (shards, every long one first) | layout-light-s | `FAIL: light-1280x720: the notice of a refused give reads ''` (layout.log, after Super+Alt+2) | run 2 green |
| 3 | mc-paths | `choractl: the core closed the connection` after `ok: first-page`, then `socket: No such file` (19 s) | `--only mc-paths` twice green (126 s) |
| 4 | e2e-2 (xp.sh inside e2e) | `FAIL: timeout: shown` at `== 3. two foot windows get title bars`, left chora-xp behind | run 5 had xp green |
| 5 | cube | `FAIL: co-81a: Alt+Escape did not stand back` = sh-56 (known) | run 6 green |

Runs 1, 3, 4 had every long step first; run 5 onward has the shards back at the place of their old
step and only three long steps first (runs 5, 6, 7: one known flake, two green). Four runs are too
few to say that the order matters; the cluster of the heavy steps in time is a guess. The mc-paths
core close and the layout "refused give" notice are not in findings/shared.md sh-52..57: flake-hunt-r1
should look at them (logs: reports/gate-shard/ is not kept; the lines above are from the run logs).

### Gate lines

    run 6: gate wall: 2625 s / all steps passed; no --push, nothing is pushed
    run 7: gate wall: 2628 s / all steps passed; no --push, nothing is pushed
    baseline: all steps passed; no --push, nothing is pushed (3050 s by the run directory times)

Commits: af08d2dc5 (selftest + e2e --shard/--list + alias lines), 6e81beb91 (the shards), 7c9c3639d,
292ffc0dc (pre-commit/docs in the pool, gate-lib back to serial: its selftest runs a gate that
refuses while a chora --headless lives, so it failed next to the cells), 320a5500e (order).

### Recommendation to the PM

The owner wants "radically faster": the lever is slots, not shards. Try `--jobs 6` (or 5) on the train
runner with the flake counts of flake-hunt-r1 in hand; the sharding makes every step at most 6 min
except three, so a higher job count no longer waits on one 28-minute step.
