# Scheduled tasks of the PM (recreate on takeover; bound to the PM session unless noted)

## PM hourly pulse trig_011UMxwYQRqwjHmDdYnz6mQa, cron `23 * * * *` (was the 2 h watchdog; workflow r3, 12-09 00:23), bound to the PM session
PM hourly pulse (routines.md 1): takeover check, todo DUE, children vs Lanes, gate-runs.tsv, tokens.py vs day cap, fill a free slot, state.md, one log commit; "pulse: no change" otherwise. Live text: the trigger.

## PM self-check, cron `50 12 * * *`, bound to the PM session
PM workday close; the live text is in the trigger (updated 11-15 09:33: main-duty questions, frictions resolved, one workflow change). Old text: 1) Answer the three questions in rules.md (RC burn-down on track? reviewed branch unmerged > 12 h? anything running not in the Queue?). 2) Spawn one independent opus critic (read-only, own context) on the last 24 h of state.md, answers.md, friction.md and the session-log and session-branch commits; it lists what the PM did wrong, missed or overstated. 3) Answer each critic point and the three questions in one block of reflections/selfcheck-<UTC date>.md, time from date -u. Each "no" or accepted point gets its action now or tops the Queue. One log commit. Reply in two lines plus done, running, next, blocked, budget.

## PM heartbeat, cron `40 */2 * * *`, bound to the host session session_016iS3kMDji77DaAkJwsruvW (haiku, with the repo); verified 18:03 UTC ("heartbeat: ok")
Sessions without a repo never start in this environment (friction 45), so the heartbeat runs in a small
persistent haiku session that has the repo. On a takeover only the PM id in the prompt changes (or the
prompt reads it from state.md). Prompt: see trigger trig_01Km6VqUaYY2zYz476YHk5AK (trig_01Pwz3VkyKtmTZhv46srXYvG on the first host is disabled); on an alarm it pushes
to the owner with PushNotification. The first heartbeat trigger trig_01UQ3xs5ZbNC3LAKuMB7px8R (fresh
session, no repo) is disabled.

## trunk-watch hourly wake trig_01RAUySHkJFmKmAx5onfryx4, cron `51 * * * *` (12-12 07:24; r1 trigger deleted), bound to trunk-watch-r2 session_016iS3kMhsPoXyK1GqhiYUS7
Procedures 4 named an hourly cron that did not exist; a container restart lost the 6e26ad64 run (08:01-09:25). The wake resumes a lost run or starts the newest dev head without a full row. Rebind it when the runner session changes.
