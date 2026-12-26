# trunk-jobs: trunk-watch at --jobs 4, last green from gate-runs.tsv (test-strategy proposal 1; ~0.7 %)

Model: sonnet, effort medium
Red on head: trunk-jobs red on dev 182ea5eaf: tools/trunk-watch.sh passes no --jobs (gate-steps.tsv rows of trunk-watch say jobs 1; 12274 s and 12842 s per head on 12-10) and a new container has no last green (reports/test-strategy.md proposal 1; reports/gate-harness.md Open).
Base: 182ea5eaf5a07b876125898d81619793a9d57f8f (dev)
Command: `tests/trunk-watch-selftest.sh`
Steps:
1. Red first, two selftest cases: (a) a stub gate prints its arguments; trunk-watch passes `--jobs 4` with TRUNK_WATCH_JOBS unset and `--jobs N` when set; (b) with an empty state directory (~/.cache/chora-trunk-watch) and a `full` + `green` row in reports/gate-runs.tsv, last-green and "already run" come from that row. Commit the red cases.
2. Fix: tools/trunk-watch.sh `run_inner` (`--jobs "${TRUNK_WATCH_JOBS:-4}"`) and the last-green lookup; its header comment. Reds under load still rerun alone (keep that). Nothing else.
3. Land: harness path picks every cell (routines 8): `LAND_JOBS=4 tools/land.sh` in the background, poll `--status`.
Read: reports/test-strategy.md proposal 1 only (lines 76-81); tools/trunk-watch.sh; tests/trunk-watch-selftest.sh.
Done when: the command green, landed on dev, reports/trunk-jobs.md on claude/session-log (landing sha), message to the PM.
Context: stop at 120 k (push, report, message the PM).
