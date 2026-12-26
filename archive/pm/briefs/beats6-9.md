# beats6-9: demo beats 6-9 green on dev (rc 11, F7; ~1.5 %)

Model: sonnet, effort high
Red on head: playbook-beats6-9 red on dev 15574328a: act 34 (beat 6 stage 2) `I2: construct-label-n-1-glass and n-2-glass 35 apart, no whole number of 8` (reports/beat4-lay.md "## r2" Open); beats 5-9 gave 2 PASS 19 FAIL on c580fa5e2 before the placement fix 414420a6 (reports/beat4-cause.md lines 71-75), not run since.
Base: 15574328af60f170183e64004a392381d14628df (dev)
Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4,5,6,7,8,9`; green = 9 PASS (beat 0 take metrics as before are not this lane's).
Steps:
1. Run the command; list each red act with its beat, stage and line. Beats 1-5 red: a flake row, rerun once; red twice: report it, do not fix it here.
2. Act 34: the labels of a laid row take the width of their pane so neighbour glasses keep whole units of 8 (with_label, neighbour_label); the check stays as it is. Red unit test first.
3. Each other red act of beats 6-9: red test first, smallest fix; the known I2 line `construct-mode-step-in ... 9 apart` stays known (tests/acts/known-red.toml). More than 4 distinct causes: fix the first 4, report the rest.
4. Land: `LAND_JOBS=4 tools/land.sh` in the background, poll `--status`.
Read: reports/beat4-lay.md "## r2"; reports/beat4-cause.md lines 60-78; demo/playbook.yaml lines 377-end; design/demo-spec.md beats 6-9 only.
Done when: the command 9 PASS on the lane, landed on dev, reports/beats6-9.md on claude/session-log, message to the PM.
Context: stop at 150 k (push, report, message the PM).
