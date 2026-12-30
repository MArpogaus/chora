# Verdict of the judge (JUDGE.md; only the last one, older ones are in git)

Given: 2026-12-30T04:45Z
Since: 2026-12-29T05:01Z
Verdict: CORRECT

Judged up to e06a483ee (code) and 241cd15d4 (notes).

1. **Target.** All code commits serve goal 1, 497b34ae1 also goal 2. None left the plan.
2. **Repeated.** No owner's words since. Repeated from the last verdict: today has no dated work. PLAN's 12-30 row ("what these two
   find") was finished on 12-29.
3. **Truth.** PLAN's State says what Greta, Ivo and Karl found "is repaired". `reports/users-12-28.md` leaves several findings open, and
   all three said "not yet". "Alt+Tab by last use everywhere": `mc.yaml` binds no Alt+Tab. The 07:58 message says "One question is still
   open"; PLAN lists five.
4. **Code.** `README.md:128` still says Alt+Tab goes to the next window; 497b34ae1 changed that. `switch::Walk` repeats the stepping and
   removal that `Switcher` has in `chora-xp/stack/src/switcher.rs`. PLAN does not mention it. `starts_one` (construct `input.rs:179`) is
   a helper used once.
5. **Workspace.** The point on leftovers is ticked, but its promised rest is not done: `ct3/target` still holds 18 GB, with 14 GB free.
6. **Pace.** Work stopped on 12-29 at 07:58 with "Running: nothing, Blocked: nothing" and resumed at 04:38 today: over 20 hours idle in
   autonomous mode. Meanwhile the memory of construct is unjudged (`long-runs.md`: "too short"). Its long run waits for 01-01, one day
   before "only repairs".

- [x] 2026-12-30 Start the long construct run at 1920x1200 on e06a483ee or later today, and record its memory result in `long-runs.md`. (Construct +0.2 MB for 1000 acts; the core undecided, examined with heaptrack.)
- [x] 2026-12-30 Replace PLAN's 12-30 row with undone work, pulling the tours of 12-31 forward. End no turn with nothing running while a
  row before 01-03 is undone. (PLAN; RULES 1.)
- [x] 2026-12-30 Give construct and xp a fresh user each on the current code: the ninth round found visible faults, so by RULES ("A round
  is done") it is not the last. (Runa and Milo: tenth round in `reports/users-12-28.md`.)
- [x] 2026-12-30 Correct `README.md:128` and PLAN's State (open findings, "everywhere"); tell the owner that five questions wait, not one. (0cb039eb6; told on 12-30.)
- [x] 2026-12-30 Clear old builds in `ct3/target` when no test uses them, and note the free space. Put the doubled walk (`Walk`,
  `Switcher`) into PLAN, "After 3 January". (Cleared: 31 GB free. In PLAN.)
