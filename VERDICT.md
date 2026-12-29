# Verdict of the judge (JUDGE.md; only the last one, older ones are in git)

Given: 2026-12-29T05:01Z
Since: 2026-12-28T12:30Z
Verdict: CORRECT

Judged up to 822f41615 (code) and d646d421b (notes).

1. **Target.** All code commits serve goal 1; none left the plan. The rows for 12-29 and 12-30 are "done early", so today has no dated
   work.
2. **Repeated.** No words of the owner since. Nothing repeated.
3. **Truth.** 72dc3d9b2 went to dev at 04:01, the session branch's `gates` ended at 04:10: both turned green, but nobody was told.
   822f41615 says "no letter is lost"; one within 50 ms after the list still is. It says two users wanted Alt+Tab; Emil's report never
   names it. "By last use, over a face": over tiling it is window order. Emil's "one view of all my windows" has no outcome. PLAN's
   state is stamped 05:15, committed at 04:58.
4. **Code.** Alt+Tab means last use in construct and xp, window order in tiling. That breaks principle 8: behavior does not differ.
5. **Workspace.** Disk fell to 3.2 GB at 03:55, now 12; PLAN says 23. `/tmp/claude-0/ct3` 18 GB, `/tmp/xr` 981 entries.
6. **Pace.** Thirteen users, none in xp, though xp changed. A 592-line change in construct three days before "last code": stop adding
   features there; prove what exists.

- [x] 2026-12-29 Push to dev only after reading all session-branch runs of that commit as completed and green; make a script refuse
  otherwise. Tell the owner about 72dc3d9b2. (`tools/to_dev.sh`: refused 822f41615 while its gates ran. Told on 12-29.)
- [x] 2026-12-29 Give xp a fresh user, and construct one on 822f41615 or later; put both, and the work until 12-31, into the day table.
  (Greta and Ivo on 497b34ae1: ninth round in `reports/users-12-28.md`.)
- [x] 2026-12-29 Give Emil's "one view of all my windows" an outcome: a date, or a reason in PLAN. (PLAN, "After 3 January".)
- [x] 2026-12-29 Correct `users-12-28.md:194` and PLAN (lost letter into the open list, time, disk). Make Alt+Tab in tiling go by last
  use, or record why not. (497b34ae1: one walk by last use in the kit, for the construct and tiling.)
- [x] 2026-12-29 Once the running tests end, clear the session's own leftovers in `/tmp/xr` and `ct3/target`, not on 12-31; note free
  space before the final package and takes. (About 900 entries of `/tmp/xr` and 500 test folders gone; 14 GB free; the
  build cache below it follows once the two users are done.)
