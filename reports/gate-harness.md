# gate-harness (brief briefs/gate-harness.md, base dev a83e9e4f2)

Command: `tests/merge-gate-selftest.sh && tests/land-selftest.sh && tests/trunk-watch-selftest.sh`
Red on head: the command is green on the base only because the cases did not exist. Red commit c00f01ba2 adds them: 10 checks of land-selftest, 5 of trunk-watch-selftest and 3 of merge-gate-selftest failed on it.

## Before / after

| proposal | before | after |
|---|---|---|
| 2 stop at a red static step | `--keep-going` stopped only at a red build; a red `ratchets` ran 4516 s (12-09) for a verdict known after 60 s | build, red-first, identity and ratchets stop the run; a red cell still lets the later steps run (selftest: three static steps and one cell) |
| 2 `--status` | step n of m only | `..., step n of m (last X), red A,B, Ns` from the FAIL lines of gate.log |
| 6 LAND_JOBS | unset gave `--jobs 5` | unset gives `--jobs 4`; header comment says 5 gave 6 flakes and a slower gate; the old case asserting 5 changed |
| 7 step seconds | nowhere on the log branch | `land.sh --record` writes `utc head jobs step result s` to reports/gate-steps.tsv in the commit of the run line; `--steps LOG --jobs N` for a record by hand; trunk-watch calls it after each full run (lane trunk-watch, tier full, jobs 1: it passes no --jobs) |

Files: tests/merge-gate.sh (`wait_step`, header), tools/land.sh, tools/trunk-watch.sh, the three selftests.
Fix commit: 4752a1722 (merge-gate.sh, land.sh, trunk-watch.sh in one commit; the hook refused the merge-gate part alone as a fix with no test in it).
trunk-watch calls tools/land.sh and runs no `git push` itself, so its "never pushes" check is as it was.

## Landing

dev 182ea5eaf (tree 831ff8cdf), `LAND_JOBS=4 tools/land.sh`, harness paths picked every cell: 92 steps, gate green 5598 s, wall 5638 s, flakes cube and mc-remote (green alone, sh-99, sh-100).
Earlier attempts, all with the same code: (1) try 1 green 4670 s with xp-readable a flake, try 2 red mc-remote (red alone twice, green on the trunk head, then green 3 times by hand on the lane: a flake); (2) try 1 green 4337 s, try 2 killed at step 50 of 54 by a worker restart; (3) and (4) killed or restarted, the last one landed.
gate-steps.tsv on the log branch already has 151 lines; the first landing rows are those of 182ea5eaf (92 steps, jobs 4).

## Open points
- A harness lane costs one gate of 70 to 95 min (rule 4b); with a worker restart every 40 to 50 min in this session the landing had to be started three times.
- Proposal 1 (trunk-watch `--jobs 4`) will change the jobs column of its rows from 1 to 4.
