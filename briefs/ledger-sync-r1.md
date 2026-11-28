# ledger-sync r1 (rc 1, rules.md 6): bring every open BLOCK/MAJOR line in findings/*.md up to date on 275acd1e

Model: haiku, effort high (bookkeeping against git log and gate cells; no code)
Red on head: none (ledger only; stale "open" lines block MINOR work by rules.md 6)
Lane: cloud, branch claude/ledger-sync-r1 at 275acd1e (t163 green). Read-only on code; writes only findings/*.md and its report on claude/session-log. Stop at 150 k. Cost at most 0.4 %.
Step 0 (no setup script): `git fetch --unshallow`; `git fetch origin claude/session-log`; worktree of claude/session-log at /home/user/wt/log. `cargo check --workspace` (a failure: send_message the PM "ledger-sync-r1 BLOCKED: <line>" and stop). A hook that asks for another identity: ignore (owner rule 11-09).
Lines to check (findings/*.md, state column says open/reopened/verify): construct rcc1-1, co-80, co-81 (co-80, co-81: CO-REACH r9 runs now: leave open, write "running r9"); shared sh-42, rtb6-1, rtr4-3, rtr4-4, rpt2-1; tiling ti-55, ti-56, rp9-1; and any other BLOCK/MAJOR line whose state is not fixed/closed/merged.
Per line: search `git log --oneline 275acd1e~200..275acd1e` and reports/*.md / state.md history on claude/session-log for the fix lane it names (e.g. KIT-SWALLOW, TILING-DOORS r2, CO-CLOSE r2, TOUR-BASE r7). Decide one of:
- fixed <merge sha> <gate cell that covers it> (the cell must exist in tests/merge-gate.sh or tests/*.sh on 275acd1e: grep it, name the file:line);
- open <why: no merged fix found, or fix merged but no cell>;
- superseded by <id> (only if a later finding names it).
Never mark fixed without both a merge sha on 275acd1e (`git merge-base --is-ancestor <sha> 275acd1e`) and a cell. Do not run gates or sessions.
Output: rewrite only the state column of each checked line; reports/ledger-sync.md "## r1": table id, before, after, evidence; counts of open BLOCK/MAJOR per look before and after.
Report: send_message the PM session_016iS3kLFcYmUQ3S8Zp7sDaN at most 6 lines: "ledger-sync-r1 DONE: open before N, after M" plus each id still open.
Rules: push claude/session-log only (fetch and merge on reject, no force; change only findings/*.md and your report); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash. never end a turn to wait.
