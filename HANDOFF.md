# Handoff 2026-12-06 (budget stop at ~20 % weekly use, owner 12-05 20:34)

- Stopped 07:40 UTC; resumed 08:3x UTC on the owner word (16 %): demo-merge-r4 running.
- Session branch dc6834319 (t182 green). Demo head 9d6e51146 on claude/demo-merge-r3: all demo fixes of this round merged; beats 1-8 PASS, dm-21/24 closed; beat 9 film line and two take lines red; full gate not run, so not merged (rules 8: no green gate).
- Stopped again 12:56 UTC at ~19 %: r4 PARTIAL c541d4976 (beat 9 fixed; fade dm-27, beat 4 pop, matrix cell drag red). Triggers watchdog, workday close, heartbeat disabled; resume trig_01CCNYew4T2SUceQ9AiRrWpe 12-11 08:00Z re-enables them.
- Resumed 14:29 UTC on the owner word (16 %): demo-merge-r5 running.
- First on resume: briefs/demo-merge-r5.md (sonnet high, ~1.5 %), full gate in a fresh gate session, then a fresh opus judge (last loop), then the draft video for owner approval, then rc.
- No lane runs. Owner: delete claude/release-rc4, claude/morning-r1; rc.4 tag.

# Handoff: chora autonomous session (stopped 2026-11-29 11:18 UTC)

Owner order 11-29 11:16 UTC: tokens are out; stop, note next steps, estimate time to a working demo.
The session was meant to end 11-28; it ran one day over.

## Where things stand
- Session branch `claude/autonomous-dev-session-3w-i33pg7` at 56ee05d5 (train t171 green, 113 greens). `dev` and `main` untouched.
- Foundation (design/foundation.md): F1-F4, F6, F8 met. F5 (flake-free gate) and F7 (tour v9) open.
- RC (design/rc.md): 2 (construct persona), 3 (three greens without flake), 9 (memory settle) and 11 (tour) open. 1, 6, 7, 8 met; 4, 5 happen at release.
- No rc tag beyond the local rc.4.

## The demo script was lost
The owner's script is **design/demo-playbook.md** ("A morning with chora", agreed 11-17 11:54), not design/tour-v9.md.
It dropped out at the 11-17 14:24 re-plan ("new tour" read as a rewrite of the v4 chapters), was missing from the tour-plan brief, and its decisions-now line was pruned 11-17 23:59. Details: friction.md 11-29 11:08.
State of its beats: 3 (fly out to construct) and 5 (cube to xp) exist in part as tour chapters; 2, 4, 6, 9 need N2 settings, DB12 one cube, the voice look switch, the screencast door and S3 burn, none started; 1, 7, 8 were planned for later.
demo/playbook.yaml (the playbook as an e2e test) was never written.

## Lanes at stop (branches on origin, WIP pushed if the worker answered)
| Lane | Branch | State |
|---|---|---|
| co-drop-r1 (rc 2) | claude/co-drop-r1 ed685915 | fix done, cell 10/10 at scale 1 and @2, co-43/50/80/81a/cube 12 green 3x; gate stopped before demo/e2e; no report |
| mem-settle-r4 (rc 9) | claude/mem-settle-r4 caa5c813 | rmsr3-1 not reproducible (guard test green on head); W9 N=25 bound +0.026, no growth; gate: docs fail (mkdocs missing), rest PASS to construct-hud |
| tour-baseline-r1 (F7) | claude/tour-baseline-r1 8d8d2f3c | 4 test-then-fix pairs, 259 pytest pass; clean replay breaks only handover (TypeError handover.py:208); replay, --check, gate, report open |
| flake-series-r12 (F5, rc 3) | claude/flake-series-r12 | DONE 17:02: 5/5 gates green on 56ee05d5 (69 PASS each, no red); reports/flake-series.md r12. F5/rc 3 likely met, pending an independent check (owner 11-17 10:59) |
All trees clean and pushed (worker replies 11:18). None is reviewed or merged; co-drop and mem-settle are closest to merge (full gate, then review). Briefs: briefs/<lane>.md.

## Next steps, in order (when work resumes)
1. Close RC blockers: review and merge co-drop, mem-settle, flake-series (one train). About 1 day.
2. Write demo/playbook.yaml: one pending gate cell per playbook beat. About 2 % of a week.
3. Minimal working demo: beats 3 and 5 on existing paths (handover, xp cube), one take, recorded only when green. 1-2 days.
4. Features for beats 2, 4, 6: N2 settings, DB12 one cube, voice look switch, screencast door.
5. S3 burn effect (beat 9).
6. One-take demo: beats 2-6 and 9 green three times in a row, then record.

## Estimate
- Working minimal demo (beats 3 and 5): 1-2 days at full pace.
- Playbook beats 2-6 and 9: about 4-5 days at full pace (plan: P3 35 %, P4 8 %, P5 10 %, yaml 2 % = about 55 % of a weekly budget).
- Beats 1, 7, 8 (mails/calendar, cylinder, slides): a further week.
- Guard for next time: an agreed owner artifact gets a standing decisions-now line that pruning may not drop.

## Owner tasks
- Delete branch claude/release-rc4 (PM got 403).
- rc.4 tag kept local.
- Hardware checks: 3D bench, gate-0.9.
- Triggers: PM watchdog trig_011UMxwYQRqwjHmDdYnz6mQa, workday close trig_01PLAjQtez6yyh2Q4vmLdLr1, heartbeat trig_01Km6VqUaYY2zYz476YHk5AK are disabled (re-enable to resume); delete them and trig_012VGJoVzsJ81hFa6AufBc9S when done.
- Archive the four lane sessions when their WIP is pushed.
- Open questions: backlog.md M1.
