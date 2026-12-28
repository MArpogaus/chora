# Verdict of the judge (JUDGE.md; only the last one, older ones are in git)

Given: 2026-12-28T12:30Z
Since: 2026-12-28T08:30Z
Verdict: CORRECT

Judged up to 6448768b5 (code) and cd8b65cd4 (notes).

1. **Target.** All 13 code commits serve goal 1. None left the plan. But PLAN names no work between today and step 8, although
   the owner gave the holidays for development. What two users each reported has no date: no mouse way to float or tag (Nora 11,
   Mara 2), "Listening" (Jonas 11, Theo 5).
2. **Repeated.** No words of the owner since. Nothing repeated.
3. **Truth.** "Steps 1 to 7 are done": all four users said "Not yet", and none saw the later fixes. `long-runs.md` asks for new runs
   when the core changed; 6448768b5 changed it. "Gates and tests leave no folders": the green `gate-mc-remote.sh` left 26 files
   (line 90). "31 GB free": 23. The owner heard that `gate-tiling-audit` fails on the terminal colour; its log also shows red bar,
   key list and fullscreen checks. CI is green.
4. **Code.** 61b03b2e7 left "Super+F12" in the sheet's title (`collectors/tests.py:118`). `gate-tiling-notice.sh:13` says the card
   shows 10 s; `notice.sh:17` says 6.
5. **Workspace.** `/tmp/xr` has 690 entries. PLAN tells step 7 twice. `reach.py` names only the changed crate, not the looks that
   use it, yet RULES.md relies on it.
6. **Pace.** 17 commits to the notes beside 13 to the code in four hours, many only moving a hash or a CI state. Stop that: note the
   state when dev moves.

- [x] 2026-12-28 Run `soak.py` in all four looks on 6448768b5 or later; enter the results in `long-runs.md`. (On a2e990989: no red
  round by chora.)
- [x] 2026-12-28 Write into PLAN what is done on each day until 2 January, films early enough to fix what they show, and give the
  two findings of point 1 a date or a reason. (Table of days in PLAN; "Listening" 12-29, float and tag 12-30, first films 12-29.)
- [x] 2026-12-28 Let one fresh user each try tiling and mc on the current dev; until then step 7 is not "done".
  (Lena and Omar on 43506a7d2, both "not yet"; findings with outcomes in `reports/users-12-28.md`.)
- [x] 2026-12-28 Correct `tests.py:118` and `gate-tiling-notice.sh:13`; make `gate-mc-remote.sh` remove its `.out` and `.err`. (a2e990989, for
  all six gates that leave them.)
- [x] 2026-12-28 Correct PLAN (free space, "leave no folders", step 7 once) and make `reach.py` name the crates that depend on a
  changed one. (Done; it also names the gates that source a changed helper.)
