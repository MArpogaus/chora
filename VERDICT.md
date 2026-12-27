# Verdict of the judge (JUDGE.md; only the last one, older ones are in git)

Given: 2026-12-27T05:20Z
Since: 2026-12-27T00:52Z
Verdict: CORRECT

1. **Target.** All commits serve goal 1, through step 6, step 7 or the last verdict. Step 7 began at 04:51 with long runs still open
   and no verdict after step 6; the last verdict named the same fault for steps 5 and 6.
2. **Repeated.** No words of the owner since the last verdict.
3. **Truth.** PLAN calls every red but the window list a fault of the check; mc 11, round 148 (`at rest stays open: mc-keys`) was a
   product bug, 9c6690692 names that round. PLAN omits construct 32 (red in round 36) and the red runs mc 21, tiling 21 and xp 12: no
   look has a green long run yet. "With a gate": `gate-package-starts.sh` runs only in `packages.yaml`, on pull requests and releases,
   and never ran in CI. "Hotplug in all four looks" rests on throwaway scripts in `/tmp/xr`; the only new test is a unit test for xp.
4. **Code.** be141a52c makes the gate wait: a window that opens during the flight into the cube still lands in the construct, and no
   note says so. d408730e7 writes Super+Ctrl+N into `layout.sh`, ten minutes after fed624299 removed a fixed key.
   `configuration.md:97` and `:277` still say `Return`. `gate-cylinder.sh:36` redefines `centre_of` of `gate-lib.sh`.
5. **Workspace.** The disk is 95 % full, 4.0 GB free; `/tmp/xr` grew from 5.8 to 9.7 GB, `/tmp/claude-0` has 18 GB. PLAN:91 on program
   names is older than "Foot (Terminal)".
6. **Pace.** Three of seven finished gate runs on the session branch were red, one of three on dev. Eight commits only adjust the soak
   and its invariants. Stop starting long runs on checks still being changed.

- [x] 2026-12-27 Correct PLAN State: mc round 148 as a product bug, the omitted red runs, where the package gate runs; tell the owner.
      Done 06:30 UTC.
- [x] 2026-12-27 Finish step 6 before more of step 7: one green long run per look on one unchanged commit.
      On the programs of 3f1bd9c00, 55 minutes each: construct 71, xp 72, tiling 74, mc 73. mc's first run had 3 reds, a fault of
      the check (2c0b7e9ab); the second, same programs and seed, had none.
- [x] 2026-12-27 Window opened during the flight into the cube: fix with a red test, or put it on the open list with the reason.
      Fixed with a red test, 0edf153a9.
- [x] 2026-12-27 Put the unplug check of the four looks into `tests/`, or limit the claim in PLAN to what a test covers.
      `tests/hotplug.py`, 76de07a55 and c2f568059; with the xp fix of 12-27 taken out it is red.
- [x] 2026-12-27 Free the disk: clear this session's finished files in `/tmp/xr` and unused build folders; note the free space.
      From 4 to 20 GB free.
