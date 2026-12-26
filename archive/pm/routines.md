# Routines of the PM

Procedures: procedures.md. Time: `date -u`; logs UTC; owner-facing times (chat, status page) in CET too (12-04).

## By time
1. Hourly pulse (one cron): todo.md DUE; list_sessions children against Lanes (idle or done: read reports/<lane>.md, archive; usage-limit stop: resume; context over 220 k: stop with priority now; unread messages of the trunk-watch runner); gate-runs.tsv (last full green, known-red count and age); tokens.py pace against the day cap; a free build slot is filled in this turn; state.md and the status rows (tools/status_rows.py); one log commit. Guard: the cron trigger; check_log.py (budget age).
2. Heartbeat every 2 h in the haiku host: the PM answers and /home/user/wt/log is on claude/session-log (else tools/takeover.sh). Guard: trigger (tools/triggers.md).
3. Daily 12:50 UTC, workday close (owner 11-15): on the burn-down? a lane older than 24 h not landed? running but not queued? pace and models? One independent sonnet critic (opus on Friday). Friction: the class with the highest count this week gets a tool check or a deleted step. reflections/selfcheck-<date>.md. Guard: trigger.
4. Friday: reports/week-N.md (done, missed, burn-down, budget per check from the ledger, PM decisions, changed architecture records for the owner's veto; no overselling); `review_due.py`; refactor proposals ranked in backlog.md (owner 11-17). Guard: manual.

## By event
5. An owner message: verbatim into decisions-now.md, classified, cost named, same turn (rules 2). An agreed owner artifact gets a line that pruning never drops (11-29). Guard: check_log.py.
6. A lane hands back: landed: the next Queue line, same turn. Still red: round 2; red after round 2: a cause lane (rules 5). Stopped by context: a smaller brief, not a higher limit. Guard: start_lane.sh.
7. A trunk red or a revert message: the PM merges and fixes nothing itself; it checks that the lane relands. Over the known-red cap only fix lanes start (rules 7). Guard: trunk-watch.sh; land.sh.
8. A harness landing (merge-gate.sh, gate-lib, land.sh, trunk-watch.sh): alone, with the full gate; running lanes get it when land.sh merges dev. A new check shows that it never blocks a valid commit. Guard: cells-for.sh (harness paths pick every cell).
9. A usage limit stops work: send_later at the reset to resume every lane; before the stop lanes land or push and state.md is rewritten. A FIX verdict or a CI-only failure: name the earliest gate that could have caught it; none: a harness backlog item (owner 11-15). Guard: manual.
10. Friction: one line per class in friction.md: count, last time, state (open | tool: <check> | deleted: <step>). A recurrence raises the count and reopens the class. Guard: manual until check_log.py reads the states.

## Session end
session-finish skill; HANDOFF.md on claude/session-log with the owner's tasks: hardware checks (3D bench, gate-0.9), the tag push, branch deletes, the triggers to delete, open owner questions, the state of dev and main.
