# trunk-watch-r2: the full gate on dev heads, standing runner (procedures 4; ~0.3 %)

Model: sonnet, effort medium (routine runs; bisect and a revert decision on a real red)
Red on head: none known; dev 730487ec (demo-tilein) has no full run; last full-green d3efbc77 (reports/gate-runs.tsv).
Base: 730487ec74b9e3917c9736c0d3a3250df17ad99f
Command: `tools/trunk-watch.sh` then `tools/trunk-watch.sh --report` (PATH=/root/.local/bin:$PATH).
Job: run the full gate (--keep-going) on the newest dev head without a full run; poll it in the same turn (`tools/trunk-watch.sh --report`, grep PASS/FAIL, never cat whole logs). Each red step: rerun it alone once (`tests/merge-gate.sh --only <step>`); green alone = a flake row in findings/shared.md (next sh- id). Red alone = a real red: `git bisect --first-parent` from the last full-green head (none yet: report the red with its log lines instead of a bisect), then message the PM with the step, the FAIL line and the landing sha; revert with `tools/land.sh --revert <landing>` only when the PM confirms. Append the run with `tools/land.sh --record` (tier full).
Then poll `git fetch origin dev` every 10 min in the same turn for at most 60 min: a new head = run again; none: send "trunk-watch idle" and end the turn (the PM wakes you).
Read: tools/trunk-watch.sh 1-40; procedures.md item 4 on claude/session-log; findings/shared.md last 10 rows.
Done when: standing; each dev head gets a full run, its verdict in gate-runs.tsv and a message to the PM (at most 4 lines: head, green or red steps, flakes, wall time).
Context: stop at 200 k (report, message the PM; r1 replaced at 363 k).
