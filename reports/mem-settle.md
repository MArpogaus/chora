# mem-settle

## Review r1 (12-04)

Reviewed `claude/mem-settle-r4` `caa5c813` (brief briefs/mem-settle-r4.md) against base `56ee05d5`. The r4 lane's own work is `b06cfa57` (merge of the session head) and `caa5c813` (one test, +42); r1..r3 were reviewed before (reports/sim-long.md). Review lane review-rc-r1, read-only on code, one round. Step 0: `git fetch --unshallow` and `cargo check --workspace` green. No merge gate (PM 12-04).

**Checks:**
1. Red first: `caa5c813` holds only the rmsr3-1 guard test (`a_restored_app_that_ends_after_a_restart_starts_again_on_a_show`, lifecycle/tests_moved.rs:324). It is green as committed, and there is no fix commit. That is right: **rmsr3-1 of review r3 was a false positive**. `start` calls `restore_apps` (lifecycle.rs:210), then `build` (lifecycle.rs:222). `build` arms `mc-wait` when `launched` is not empty (build.rs:133, `commands.extend((!self.launched.is_empty()).then(wait))`, there since f7d9077a 11-17). So `look_at_launched` sees a restored app end. In the test, `mc-wait` is among the ended animations after the restart. Mutation: with build.rs:133 removed, only this test fails (240 pass, 1 fails). The guard is meaningful and pins the line. With no output at the restart, `build` returns early and arms nothing until an output comes and the build runs again: it recovers, and this is not a finding.
2. On head, `cargo test -p chora-mc`: 241 passed (the rmsr2-1 and restart tests included).
3. Ratchets at head: sleep ok (778 / 928; sleep-all fell from 929 at 56ee05d5 in cf03993c, never raised), size ok, lint ok (allow 361, no-reason 0, eprintln 46).
4. W9 N=25 (rmsr3-2, sl-1, sl-2): no r4 table or report is in git. RESULTS.md on caa5c813 ends with "## mem-settle r3", and reports/sim-long.md has no "## mem-settle r4". The only number is HANDOFF.md:22 "W9 N=25 bound +0.026, no growth". Without the slope, the held line and whether the r3 +18.4 MB mmap block recurs, those numbers cannot close sl-1 or sl-2.

**Findings:**
- rrc-4, MINOR, tests/battle/RESULTS.md (no "## mem-settle r4") and reports/sim-long.md: the W9 N=25 run of r4 left no table, so the slope, the bound (only "+0.026" in HANDOFF), held from round 2 and the mmap block are not on record. sl-1 and sl-2 stay open, and rmsr3-2 is unverified. The code is not affected. Fix: commit the `sl3_slope.py` table of a `WFS=w9 N=25` run on caa5c813 (rerun if the logs are gone) with the r4 report, and say there that rmsr3-1 closes as no bug, with the guard test.
- rrc-5, NIT, plugins/chora-mc/src/lifecycle/tests_moved.rs:326: the test spawns `sleep 30`, and an assert that fails before `child.kill()` leaves it running for 30 s. Fix: kill it in a drop guard.

Verdict (computed): **MERGE-OK** (0 BLOCK, 0 MAJOR, 1 MINOR, 1 NIT). rmsr3-1 closes (no bug, guard test meaningful). sl-1 and sl-2 do not close on this branch's evidence (rrc-4).
