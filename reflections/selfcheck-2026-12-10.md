# Selfcheck 2026-12-10 (workday close, 12:50-13:05 UTC)

## Answers
- RC burn-down on track? Partly. Demo beats 1-5 pass on dev 15574328 (beat4-lay-r2 11:19, beat5-xp 12:45); beats 6-9 in lane beats6-9. No full verdict for the current dev head: the last full-green is 9c3c6408 (08:00); trunk-watch on 6e26ad64 has 71 PASS with cube red, rerun alone.
- Reviewed branch unmerged > 12 h? No. Four landings today (sh88, sh90, land-fast, qc-r8, beat4-lay, beat5-xp: six).
- Running but not queued? No: beats6-9 = Queue 0, gate-harness = owner 11:03 order (test-strategy 2, 6, 7).
- Pace: 46.4 % at 12:51 against the 48.9 % cap for 12-10. The lanes report a seven_day limit warning and tokens.py counts only listed sources, so the real week use is higher than 46.4 %. Action: nothing new today beyond beats6-9 and gate-harness; qc8-1 moves to 12-11 00:00; the demo lanes go first if the limit nears.
- Models: every build lane sonnet high per its Model line; qc-r8 opus (review); test-strategy Fable (owner order). No haiku for code.
- Vision drift: none; the work is demo stability and looks, plus gate speed.

## Critic (sonnet, read-only, 12:52) points and actions
1. No full verdict on the current head; burn-down cites 9c3c6408. True. Action: state.md burn-down line now says so; trunk-watch hourly wake (below) keeps the full run going.
2. The owner asked about speed five times (12-09 15:34, 19:09, 19:15, 12-10 11:01, 12:28) while the biggest measured saving (test-strategy 1, trunk-watch --jobs 4) sat at Queue 6. True. Action: it is Queue 1 and starts when gate-harness lands (both change trunk-watch.sh; a harness landing goes alone, routines 8).
3. Cleanup asked twice (12-09 11:42, 12-10 12:16): the PM kept two old pages the first time. True. Action: one chora artifact (the status page) plus the current take only; a superseded page is deleted when its successor is published.
4. "Ask Fable when stuck" had no trigger. True. Action: rules.md 5: red after two fix rounds starts a read-only Fable cause lane (was opus); rules.md 9 "or when stuck".
5. No friction rows for 12-10. True. Action: four rows added and resolved (friction.md).
6. Fixes announced, not scheduled (11:01). Partly: the land.sh single-cell retry existed (flake_rerun); the trunk-watch resume is now the hourly wake trigger. Action: done.
7. "9/9 stages green" before the landing needed xp-62/dm-28 fixes. Wording point: the lane had fixed them before the gate; no action.
8. Seven-day warning not checked. True. Action: see Pace.
9. Queue order 0,2,6,5,1,3,4 and stale RC rows. True. Action: Queue renumbered by rank; RC 11 updated.

## Frictions resolved
- 12-09 10:05 gate lost with its box: count 2 with trunk-watch 12-10 08:01; guarded for trunk-watch by the hourly wake.
- 12-10 PM claim without a check (land.sh retry); 12-10 beat5-xp 286 k overrun; 12-10 state.md size: all resolved in friction.md.

## Workflow change
- Trigger trig_019W3FFbvqNVf1A7TPrKdeyb "trunk-watch hourly wake" (cron 51 * * * *, bound to the runner; tools/triggers.md): procedures 4 named it, it never existed; a lost run now costs at most an hour.
- rules.md 5: the cause lane after two red fix rounds is a Fable lane (owner 12-10 12:03).
