# take-metrics: beat 0 (take metrics) green on dev (rc 11, F7; ~1.5 %)

Model: sonnet, effort high
Red on head: playbook beat 0 red on dev 6eb05ea9d: 11 FAIL, kinds static, pop, flight, blend (reports/beats6-9.md "## Green"); beats 1-9 PASS. Beat 0 was green on 932e1052d (12-06, reports/demo-merge.md line 139: 9 PASS, no RED line), so these are regressions since.
Base: 6eb05ea9d (dev; full sha from `git rev-parse origin/dev`)
Command: `BIN=target/debug python3 demo/playbook.py`; green = 9 PASS, 0 FAIL, no `playbook: RED` line.
Steps:
1. Run the command; list each `playbook: RED <kind>: <line>` with its time and beat (captions.json spans). Group by cause (look at the frames around each time with the contact sheet).
2. Per cause, cheapest first: a red check first (a unit test, or a cell that fails on the same moment), then the smallest fix in the product (as dm-27 and the beat 4 pop in reports/demo-merge.md lines 134-136). A debug-build stall is no excuse: run once with BIN=target/release before blaming the build; if release is green and debug red, report it and stop.
3. Never loosen a limit in playbook.py (STATIC_SECONDS, pop, blend, flight). More than 4 causes: fix the first 4, report the rest.
4. Land: `LAND_JOBS=4 tools/land.sh` in the background, poll `--status`.
Read: demo/playbook.py lines 1690-1800 and 1960-2000; reports/demo-merge.md lines 128-140; reports/beats6-9.md; design/demo-spec.md (pace, captions only).
Done when: the command 0 FAIL on the lane, landed on dev, reports/take-metrics.md on claude/session-log, message to the PM with the landing sha and the capture path.
Context: stop at 150 k (push, report, message the PM).
