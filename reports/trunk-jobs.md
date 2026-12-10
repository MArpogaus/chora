# trunk-jobs (lane claude/trunk-jobs)

Command: `tests/trunk-watch-selftest.sh`. Base 182ea5eaf (dev). Landed on dev as 5fc41d7f6 (`LAND_JOBS=4 tools/land.sh`, try 1: 92 steps green in 4698 s with xp-readable a flake, trunk moved; try 2: 14 steps green in 5842 s).

Red (e3a81433f, the check before the fix), 4 checks:
- the full run of the last head passes --jobs 4 when TRUNK_WATCH_JOBS is unset: got '0', want '1'
- an empty state directory: a head with a full green row in gate-runs.tsv already ran: got '0', want '1'
- an empty state directory: the base is the last green head of gate-runs.tsv: got '0', want '1'
- TRUNK_WATCH_JOBS=2 passes --jobs 2: got '0', want '1'

Fix (aa98b4d0c), tools/trunk-watch.sh only: `--jobs "${TRUNK_WATCH_JOBS:-4}"` in run_inner (also in the recorded line); with no state `last-green` the base is the newest full green row of reports/gate-runs.tsv on the log branch (fetched, commit must exist); a head or tree with such a row is "already run". Reds still rerun alone without --jobs. Header comment names TRUNK_WATCH_JOBS and the lookup.
Green: tests/trunk-watch-selftest.sh ends `ok: trunk-watch-selftest`.

Changed check: gate-steps.tsv `jobs` field asserted 1, now 4 (names trunk-jobs in the commit).

Open: xp-64 (xp-readable flake in the landing gate, filed). The brief's first "red on base" run was the old selftest, green; the red is the four new cases.
