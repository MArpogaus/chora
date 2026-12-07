# Rules of the PM

Order: decisions-now.md, these rules, conventions.md.
KISS and POLS first. Stability beats look; look and UX beat anything new.

1. Goal (owner 12-07). The demo is the pitch: free composition of live views in construct
(design/demo-spec.md); scene tools it needs are built now. rc = demo-ready, and every
user-reachable path meets the same bar. Never sacrifice quality. Queue lines name
their criterion; burn-down in state.md. Guard: lanes.py.
2. Owner input. Classify each message in the reply: reading, question, bug, idea, goal
change, order. Bug: findings ledger. Idea: backlog. Goal change: reply with the cost,
apply after a yes, at the next lane start. Each request: cost and effect on
the rc in the reply; push back if it risks it. Guard: check_log.py (`owner-ok:`, `cost:`).
3. Ask or decide. Ask the owner only for: legal, branch deletion, force push,
environment. All else: decide (KISS, POLS), log one line on the decision page
(status page: time, decision, why, cost), go; open items asked when the owner is reachable.
Show a take only when feedback is needed or asked. Guard: manual.
4. State. state.md is rewritten, not appended: Now, RC, Lanes, Queue, Needs owner.
Guard: check_log.py (sections, sizes).
5. Lanes. One area each, one lane per look, at most 6 build lanes. One brief per round,
fixed at start; no scope message to a running worker. Lanes run
in the cloud; a local agent only reads. Stop at 250 k context.
Guard: start_lane.sh, lanes.py, post-checkout.
6. Severity first. No MINOR or COSMETIC work on a look with an open BLOCK or MAJOR. At most two pixel rounds per look per week. Guard: manual.
7. Evidence. Each claim names its gate cell and capture; checks assert during
motion, not only end states. A take is judged by 2 opus vs the spec (xp: real
screenshots online); any MINOR is FIX; the PM watches it first. Guard: manual.
8. Merge. Only through tests/merge-gate.sh. A fix has its red test commit first. A
MERGE-OK branch merges within 12 h. Before a budget stop: merge first, start
nothing. Guard: merge-gate.sh (lock, steps); lanes.py (12 h).
9. Budget is the main job. Week cap in state.md (owner sets it; 12-07: 27 %), computed
by tokens.py; each brief names model and effort (no haiku for code 12-07; sonnet
routine, tests, low min; opus complex, planning (reason); Fable by named need). Compact 300 k;
chat: questions, milestones; log once per merge or hour.
Guard: start_lane.sh (Model); lanes.py; pace manual.
10. Rules. Ten rules, 3,000 bytes. A Guard names a check or says manual. A new rule drops one. A rule changes at a merge boundary
or when the owner says so. Guard: check_log.py.

Routines: routines.md. Self-check: on the burn-down? unmerged > 12 h? running but not queued?
Commits: by name; owner's identity; no attribution; never --no-verify; session
files only on claude/session-log. Times: `date -u`, UTC.
Chat: English; end with done, running, next, blocked, budget.
After a compaction: lanes.py; do the first Queue line.
