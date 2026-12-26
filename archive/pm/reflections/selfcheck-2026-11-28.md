# Self-check 2026-11-28 (workday close, 12:51 UTC)

## Main-duty questions
- Burn-down: partly. F1-4, F6, F8 hold; F5 open (FLAKE-XP r2 runs, r11 after); F7 open (TOUR-ROWS r6 MERGE-OK waits for t164, then TAKE r4). RC 2 co not met (co-79 MAJOR open until co persona r16).
- Reviewed branch unmerged > 12 h: none. tour-rows r6, co-reach r8, mc-minor r6 (MERGE-OK 11:26-11:54) wait for t164; deadline about 23:26. t163 (tiling-minor r2) green so far.
- Running but not queued: none.
- Pace: not known. Week use is unmeasured (tokens.py counts only the PM; lanes not summed). Lanes held 3-5, never 6.
- Models: every lane matches its brief, but the owner policy was missed: no haiku in 24 h; take r3 (recording) and review tour-rows r6 (look judgment) on sonnet; flake-xp r2 (MAJOR, three looks) labelled routine.
- Vision drift: rule 6 broken on co (co-minor r3 while co-79 open); mc and tiling used both minor rounds of the week on day 1.

## Independent opus critic (12:52), points and actions
1. Budget unmeasured; the 11-27 stop came 28 h early. Action: state.md labels week use UNMEASURED; ask the owner for a week % reading at the next message; sum lane costs at handback (backlog H-BUD).
2. Promise "label unmeasured" broken. Action: done now (state.md budget line).
3. Rule 6 on co (co-minor r3). Action: friction 11-28; co-minor r3 merges only after persona r16; H-R6 guard queued.
4. Two pixel/minor rounds spent on mc and tiling by day 1. Action: no further mc or tiling minor round this week; the remaining slots go to F5, F7 and co.
5. Lanes short. Action: after t164, start TAKE r4 and FLAKE-SERIES r11 on haiku, co persona r16 on sonnet; 6 lanes.
6. Red named on lane heads, not the session head. Action: from now briefs branch from the session head after t164 and name a red there.
7. 18 PM commits in hour 11. Action: one PM commit per lane start; lanes.py now counts PM commits so the cap is visible.
8. Models off the owner policy. Action: tests and recordings on haiku; look reviews opus high; MAJOR fixes across looks opus with "because".
9. Two lanes touch co (flake-xp r2 construct grab order, co-minor r3). Action: accepted for this round (flake-xp is the flake area); no new co lane while both run.
10. Muddled lanes line. Action: rewritten.

## Frictions resolved
- 11-28 rule 6 co-minor r3: changed (merge after persona r16), guard H-R6 queued.
- 11-28 lanes.py noise: fixed (red df8f88e6, fix 8a3fdafa).

## Workflow change
tools/lanes.py rule 9 counts only PM "docs:" commits and accepts sub-queue ids (Q 4c), so its flags are real again; procedures Lane start: one PM commit per lane start.
