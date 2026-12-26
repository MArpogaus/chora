# flake-busy r1 (rc 3, F5): sh-51, xp-busy "the click on the field gave it no keyboard" (1/10 under load)

Model: sonnet, effort medium (a routine flake fix: count under load, find the race, red test, fix)
Red on head: sh-51 xp-chat-idle cell xp-busy 1/10 under build load on 59f3e8c0 (FLAKE-CHAT r1 count); step 1 makes it a counted repro on f0c322cb.
Lane: cloud, branch claude/flake-busy-r1 at f0c322cb57992960fd160174ee6f89898fcbd62a (t166 green). Area: xp chat field focus on click (plugins/chora-xp chat, tests/gate-xp-chat*.sh). One area. Stop at 250 k context. Cost at most 0.5 %.
Why: findings/shared.md sh-51; reports/flake-chat.md "## r1"; media/2026-11-28/flake-chat-r1/. Read them first.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`. A failure: send_message the PM "flake-busy-r1 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
1) Count: xp-chat-idle 20 times (`tests/merge-gate.sh --only ci-check,xp-chat-idle` loops) beside a `cargo build --workspace` load; record red count and the first FAIL line of each red. 0/20: report "not reproduced" with the counts and stop (no change).
2) Find why the click gives no keyboard focus (the click lands before the field is mapped or hit-tested, or focus is set and lost). POLS: a click on a visible field always gives it the keys. A red test or cell that fails on the race first (commit it red), then the fix. Product bug: fix the product. Cell bug: the cell waits on a state (the field drawn, a focus event), never on a longer sleep (tools/sleep-ratchet must not rise); say which in the commit.
3) After: the same 20 runs under load: 0 red; then the full gate once (`tests/merge-gate.sh --jobs 2`, no --only).
Never end a turn to wait; poll any long command in the same turn. Before ending: `pgrep -fa 'chora --headless'` empty.
Done when: red commit before the fix, before/after counts, full gate green.
Report: reports/flake-busy.md "## r1" on claude/session-log (logs under media/2026-11-28/flake-busy-r1/, each under 500 KB); send_message the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN at most 5 lines with the head sha.
Rules: push claude/flake-busy-r1 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only your report and media folder); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash (a WIP commit instead).
