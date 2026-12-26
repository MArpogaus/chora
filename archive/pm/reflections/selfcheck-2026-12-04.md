# Self-check 2026-12-04 (workday close, 12:53 UTC)

## Questions
- RC burn-down on track? Partly. F5 (flakes) and F7 (tour) open; flake-hunt-r1 on F5. rc 3 needs 3 greens on the candidate after the demo trains; the train pipeline (about 100 min each) is the bottleneck.
- Reviewed branch unmerged > 12 h? No (reviews moved to the end loop, 09:03); done rounds wait for t173b/t174: screencast r2, settings-dark r1, burn r1, demo-playbook r1, one-cube r1.
- Running but not queued? No; every lane row names a Queue line (lanes.py ok since 12:51).
- Pace: 52 % at 08:38, 58 % at 12:04 = 1.75 %/h against 2.6 %/h needed. Under pace.
- Models: sonnet for builds, haiku for swarm testers; cylinder-r1 on opus high (3D camera geometry, reason in its brief). QC lane: sonnet high, not opus (owner said "eventuell"; opus only as a later per-train judge).
- Drift from the vision card: four of six build lanes are demo beats (owner 11-29 script, 09:09 "fast forward towards demo"); open MAJORs sr-2, sr-1 now in tidy-s1-r1; ar-2/ar-3 still deferred.

## Critic (opus medium) points and actions
1. Under pace, fourth owner correction -> tidy-s1-r1 started now; fill free slots in the same turn.
2. QC lane held for the train -> started on 043384c6 at once.
3. Opus for QC without cost -> sonnet high.
4. No cost on the 12:10-12:13 orders; swarm-7 unbudgeted -> next status/state commit: % per Queue line; swarm waves at about 1 % each fit the 42 % left.
5. Swarm stop at 85 % contradicts "spend the week" -> stop at 03:30 UTC in swarm-7 r2 (no scope message to a running worker, rules.md 5).
6. Features before MAJORs -> sr-2, sr-1 now; ar-2/ar-3 triage gets the next free slot.
7. Merge pipeline too slow -> t174 at once after t173b; no new round 2 on an unmerged r1 base.
8. Role: PM still runs trains by hand -> backlog item: a sonnet train coordinator lane (next merge boundary).
9. Status table typed by hand -> backlog item: generate it from state.md.
10. Stale rules.md 1/5/9, rc.md state column -> amend at the t173b merge boundary.
11. No friction entries, week report -> two entries today; reports/week-3.md before 23:00 UTC.

## Frictions
All earlier entries resolved; two new ones today, both resolved (friction.md).

## Workflow change
tools/lanes.py counts build lanes only (standing run-only coordinators excluded); Queue lines and lane rows carry criteria, so the guard is silent when the plan is sound.
