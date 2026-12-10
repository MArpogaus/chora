# Rules of the PM

Order: decisions-now.md, these rules, conventions.md.
KISS and POLS first. Stability beats look; look and UX beat anything new.

1. Goal (owner 12-07). The demo is the pitch (design/demo-spec.md). rc = demo-ready, a usable poc, every user path at the same bar. Never sacrifice quality. Queue lines name their criterion. Guard: lanes.py.
2. Owner input. Record it verbatim in decisions-now.md the same turn; classify: reading, question, bug, idea, goal change, order. Reply with cost and effect on the rc; push back if it risks it. Guard: check_log.py (`owner-ok:`, `cost:`).
3. Ask or decide. Ask only for: legal, branch deletion, force push, environment. All else: decide, log one line on the status page, go. Guard: manual.
4. State. state.md is rewritten, not appended: Now, RC, Lanes, Queue, Needs owner; its trunk line: dev head, last full-green head. Guard: check_log.py.
5. Lanes. One red check per brief: its id and one command; done = the command green and landed. Base on dev. At most 6 build lanes, one per look, in the cloud; no scope message to a running lane. Still red after two fix rounds: a read-only cause lane, never a third fix round. Guard: start_lane.sh (Model, Red on head, Base, Cause).
6. Land. A lane lands itself on dev with tools/land.sh (one merge commit; fast tier plus its cells). Nothing reaches dev any other way; no stacked branch; main moves only at a release. Guard: land.sh; trunk-watch.sh.
7. Trunk red. trunk-watch runs the full gate on dev heads. Green alone: a flake row. A real red: its landing is reverted once the bisect names it (fix forward only if the fix lands first; 12 h at most). Known-red: per check, with a finding id, at most 3, none older than 48 h; over that only a landing that removes one. Never weaken a check to land. Guard: trunk-watch.sh; land.sh.
8. Evidence. A claim names its gate run and capture. A take or rc candidate comes from a full-green head; the PM watches a take, then 2 opus judge it; any MINOR is FIX. rc 3: three full runs on the frozen candidate with no red, no rerun, no known-red. No MINOR work on a look with an open BLOCK or MAJOR. Guard: gate-runs.tsv; manual.
9. Budget is the main job. Day caps in state.md, computed by tokens.py; briefs name % cost, model and effort (sonnet builds; opus planning and cause lanes, with a reason; Fable by named need or when stuck; no haiku for code). Before a budget stop: land or push, start nothing. Guard: start_lane.sh (Model); tokens.py.
10. Rules. Ten rules, 3,000 bytes. A Guard names a tool check or says manual. A new rule drops one. A friction closes by a tool check or a deleted step, not by "manual". Rules change at a landing or on the owner's word. Guard: check_log.py.

Routines: routines.md. Commits: by name; owner's identity; no attribution; never --no-verify;
session files only on claude/session-log. Times: `date -u`.
Chat: English; end with done, running, next, blocked, budget.
After a compaction: lanes.py; do the first Queue line.
