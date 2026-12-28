# Verdict of the judge (JUDGE.md; only the last one, older ones are in git)

Given: 2026-12-28T04:45Z
Since: 2026-12-27T13:12Z
Verdict: CORRECT

1. **Target.** 2433ebab3 (notices survive an odd message) serves goal 1. df0ac883c, 9d09a98f8 and the notes answer the last verdict.
2. **Repeated.** No words of the owner since the last verdict. Two older ones bear on today: autonomous work until 3 January, and the live
   checks, which are this week.
3. **Truth.** The notes say every long run has its cause; `reports/long-runs.md` gives none for xp 12, tiling 21, mc 21. Tiling 21, round
   13, was a product bug (cd08e82c8), so "four bugs" is too few. Rows marked "before 12-27" ran on 12-27, 00:48 to 03:53.
4. **Code.** Nothing found.
5. **Workspace.** `/tmp` holds 25 GB and 1,530 entries, mostly left by test runs; `ct3` alone 14 GB. `target/pkgsrc` (319 MB) remains.
   18 GB are free, PLAN says 20.
6. **Pace.** At 13:42 the session opened the dialog with the three questions and stood still until 04:38, almost 15 hours. `gates xp` on
   2433ebab3 was red from 13:59, unread. None of the questions blocked that fix or step 7.

- [x] 2026-12-28 Write into RULES 1: a dialog opens only when the owner has just written or no other work is left. Until then the
      three questions wait in PLAN and work goes on.
      Done, RULES 1.
- [x] 2026-12-28 Find the cause of the red `gates xp` ("2x: no time zone box in Date and Time"), get every job green, bring 2433ebab3
      to dev before the owner's live check, and read dev's own run.
      Done: the check waited for a button that both pages have (5c7aa990d), then for a wallpaper too short (4327d9c46). 25 of 25 jobs
      green, dev = 4327d9c46 since 05:22, all four runs of dev green.
- [x] 2026-12-28 Correct PLAN's State: the CI result of 2433ebab3, and that step 7 does not wait for the owner's answers.
      Done.
- [x] 2026-12-28 Correct `long-runs.md` and PLAN: causes of xp 12, tiling 21 and mc 21, the start times, the number of bugs.
      Done: five bugs; causes from the commits 457f75ced, cd08e82c8, 2c0b7e9ab.
- [x] 2026-12-28 Delete this session's test leftovers in `/tmp` and `target/pkgsrc`; put the measured free space into PLAN.
      Done: 1,107 entries, `ct`, `ct2`, `pkgsrc`, the frozen copy; 23 GB free. The Python tests clean up after themselves now (516e677ee).
