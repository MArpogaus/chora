# gate-harness: stop at a red static step, LAND_JOBS 4, record step seconds (test-strategy proposals 2, 6, 7; ~1 %)

Model: sonnet, effort high
Red on head: gate-harness red on dev a83e9e4f2: no selftest case yet for a red static step stopping a --keep-going gate, for LAND_JOBS default 4, or for reports/gate-steps.tsv rows (reports/test-strategy.md proposals 2, 6, 7).
Base: a83e9e4f2c744e120c6a4ddfd995d8b457dbccce (dev)
Command: `tests/merge-gate-selftest.sh && tests/land-selftest.sh && tests/trunk-watch-selftest.sh`
Steps:
1. Red first: one selftest case each: (a) merge-gate with --keep-going and a red `ratchets` (also red-first, identity) runs no later step; (b) land.sh with LAND_JOBS unset passes `--jobs 4`; (c) a stub landing and a stub trunk-watch run append `utc head jobs step result s` lines to reports/gate-steps.tsv in the same commit as the gate-runs.tsv row; (d) `land.sh --status` names the red steps so far. Commit the red cases.
2. Fix: tests/merge-gate.sh `wait_step` (the build stop becomes a list: build, red-first, identity, ratchets); tools/land.sh `run_gate` `${LAND_JOBS:-4}` and its header comment; land.sh `record` and trunk-watch write gate-steps.tsv; `--status` greps the FAIL lines. Never weaken a check; nothing else.
3. Land: harness paths pick every cell (routines 8): `LAND_JOBS=4 tools/land.sh` in the background, poll `--status`.
Read: reports/test-strategy.md (proposals 2, 6, 7 only); tests/merge-gate.sh `wait_step`; tools/land.sh lines 50-70, 290-340 and `record`; tools/trunk-watch.sh `run_inner`.
Done when: the command green, landed on dev, reports/gate-harness.md on claude/session-log (before/after, landing sha), message to the PM.
Context: stop at 150 k (push, report, message the PM).
