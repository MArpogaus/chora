# Verdict of the judge (JUDGE.md; only the last one, older ones are in git)

Given: 2026-12-27T00:52Z
Since: 2026-12-26T17:55Z
Verdict: CORRECT

1. **Target.** Every commit serves step 5, step 6 or the last verdict, but step 6 (bf41683d0) began before step 5 was judged.
2. **Repeated.** No words of the owner since the last verdict.
3. **Truth.** PLAN hid what the long runs say: only 1 of 9 finished runs was green; xp ended red, "memory of chora grows", +4,667 kB for
   each 1000 acts; the "wholly green" run of mc shows +32,594 kB and passed because it had 19 rounds and `JUDGED_ROUNDS` is 20; the
   quoted run of tiling ended red ("the session broke"); the logs sum to 12,300 acts, not 9,500. "No red": tours 1 and 2 were red in
   CI on 1b7d53fbf, and the film of tiling comes from a take with 2 red acts.
4. **Code.** `growth` in `soak.py` is a second leak verdict beside `leak-verdict.awk`, which scales its bound for short runs.
   `playbook.py:2213` demands libx264, which Fedora lacks; `record.sh:50` and `encode.py` each choose the encoder. Tests tell their
   history: `record.rs:308`, `screens.rs:102`, `state.rs:440`, `wm_focus.rs:376`. `demo/tour/README.md` lacks `gaps.py`, `unshown.toml`.
5. **Workspace.** `soak.py:31` makes its HOME before the `try`: over 40 `soak-home.*` in /tmp beside 104 `tmp.*`; `/tmp/xr` has 5.8 GB.
   PLAN step 4 says "see State", which no longer has it; line 60 would drop finished work. `tour-v9.md` was due in the archive with
   step 5; nothing current names `xp-reference.md` or `xp-split-step2.md`.
6. **Pace.** Five of eight gate runs on the session branch were red. The new check of screenshots (cbc0be2c8) was pushed without a run
   of the tours and turned two jobs red. Stop recording films again before step 8.

- [x] 2026-12-27 Correct PLAN State: each long run with its result, the memory of xp and mc as open, the red tours; tell the owner. → done.
- [x] 2026-12-27 Settle the memory of the core in xp, mc and construct with a judged run each; a run too short to judge says so and does not pass. → xp 11, mc 11, construct 6 under the bound of 4 MB (table in PLAN), 79afb1a60.
- [x] 2026-12-27 Get a wholly green run of the session branch, then dev, before more of step 6. → b294036e3, then 38a1dd175. The long runs went on beside it.
- [x] 2026-12-27 One choice of encoder for the Python film tools, used by `playbook.py`; take the history out of the four tests. → dc5a6c1d6
- [x] 2026-12-27 `soak.py` removes its HOME on every exit; clear its folders and `tmp.*`; correct PLAN step 4 and line 60; archive the unused designs. → done.
