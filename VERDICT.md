# Verdict of the judge (JUDGE.md; only the last one, older ones are in git)

Given: 2026-12-28T08:30Z
Since: 2026-12-28T04:45Z
Verdict: CORRECT

1. **Target.** All commits serve goal 1 (step 7, or the last verdict's points). None left the plan.
2. **Repeated.** No words of the owner since. Nothing repeated.
3. **Truth.** "First round: all bugs fixed" is not borne out: Jonas 7 and 10, Nora 4, Mara 4, Theo 5 and 6 have no outcome, Nora 8 is open.
   67504f03a is "on its way to CI" but not pushed. The owner was told to start from cf56a3289 while dev's own run was still going.
4. **Code.** `seam.rs` adds `relayout_still`; `resize.rs:37-39` keeps the same lines inline. After 0177fc578 `gate-tiling-print-notice.sh`
   mostly repeats other gates; only "stays 3 s" is its own, and it needs fuzzel for nothing.
5. **Workspace.** `/tmp` holds 28 GB, `ct3` alone 17. Free space fell from 23 to 17 GB. Gates still leave `gate-env.*`, `chora-hl.*`,
   `gate-config.*`. `/home/user/notes` is a leftover. PLAN has 8,981 of 9,000 bytes, much of it finished steps.
6. **Pace.** CI takes about 15 minutes, as planned. Nothing to stop.

- [x] 2026-12-28 Run `soak.py` for mc and tiling on the final code: 2563f3663 changed mc's keyboard code, dbda3ffb0 tiling's pointer.
      Done: on 3e3029cc0, 55 minutes each, tiling 84 none red of 199 rounds, mc 83 none of 160 (`reports/long-runs.md`).
- [x] 2026-12-28 Give every finding in `users-12-28.md` an outcome: fixed, no bug, or in PLAN's open list. Correct "all bugs fixed".
      Shorten PLAN's finished steps for room.
      Done: a table for each round; Jonas 7 was a real bug (02d8f6400, 74802c0f1); PLAN 6.4 KB.
- [x] 2026-12-28 Read dev's own run of cf56a3289 to its end and tell the owner the result; push 67504f03a and read its CI.
      Done: dev 51 of 51, told at 08:55; 67504f03a went in with 74802c0f1, CI 25 of 25.
- [x] 2026-12-28 Move the "stays 3 s" check into `gate-tiling-notice.sh`, remove `gate-tiling-print-notice.sh`; use `relayout_still` in
      `resize.rs`.
      Done: c9f84df31 and e9d0915c8, their gates green in CI.
- [x] 2026-12-28 Empty `ct3`, make the gates remove their temporary folders, remove `/home/user/notes` if this session made it, note the
      measured free space.
      Done: 31 GB free (was 17); gates and tour tests leave no folder (c9f84df31); `/home/user/notes` was ours and is gone.
