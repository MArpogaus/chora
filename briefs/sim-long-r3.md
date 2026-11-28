# sim-long r3 (rc 9): close or confirm sl-1 (W9) and sl-2 (W11) growth on the t166 head

Model: haiku, effort high (a test-only run and a table; no product code)
Red on head: sl-1, sl-2 open since sim-long r2 (in-session growth +57 %, +52 %; reports/sim-long.md "## r2"); step 1 measures them on f0c322cb.
Lane: cloud, claude/sim-long-r3 at f0c322cb57992960fd160174ee6f89898fcbd62a (t166 green). Cost at most 0.6 %; stop at 200 k context. One area: tests/battle (RESULTS.md, a sampling helper if needed); no product code. A fault you find is a finding, not a fix.
Why: r2 measured growth while the scenario's windows were still open; soak r3/r4 showed that round-end RSS after all closes is the honest number (reports/sim-long.md "## soak r4", PM review). The bar (design/rc.md row 9): RSS after all windows close and 30 s settle at most start + 10 %, and no rise from run to run in one core.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace` (debug, as in r2). A failure: send_message the PM "sim-long-r3 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read on claude/session-log: reports/sim-long.md "## r2", "## soak r4", "## PM review soak r4".
1) W9 5 times and W11 5 times, each in a fresh core: RSS (kB) of the core and of chora-mc (W11) at start, at peak, after all closes plus 30 s settle; fds at start and end. Table per run.
2) W9 then W11, 5 rounds each, in one core kept alive (detached `setsid nohup bash -c '...' >/dev/null 2>&1 </dev/null &`; poll in the same turn): settled RSS after each round; linear fit per round.
3) Verdict per id against the bar: sl-1, sl-2 closed (numbers) or still open (a new finding sl-11.. with look, cell, log line and the growth per round).
Clean up with tests/battle/kill-session.sh only (never by process name). Never end a turn to wait.
Gate: `tests/merge-gate.sh --only pre-commit,ci-check` on claude/sim-long-r3 (only tests/battle changes).
Done when: steps 1-3 measured with numbers and log paths; RESULTS.md section "## sim-long r3 2026-11-28" committed and pushed (raw csv out of git).
Report: reports/sim-long.md "## r3" on claude/session-log; send_message the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN at most 4 lines with the head sha and each id's verdict.
Rules: push claude/sim-long-r3 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only your report); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash.
