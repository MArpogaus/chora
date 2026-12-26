# flake-chat r1 (rc 3, F5): the two chat flakes of the trains, sh-49 (xp-chat-idle) and sh-50 (mc-sofa chat cascade)

Model: sonnet, effort high (a routine flake fix: reproduce under load, find the race, red test, fix)
Red on head: sh-50: mc-sofa alone red 1/2 on 85cd4585 and in train t164c (cells clock-chat, remote-back, rooms-pill-status; chora-assistant left behind); sh-49: xp-chat-idle "no Working within 200 ms of the send" (seen at 220 ms) in train t164. Step 1 makes each a counted repro.
Lane: cloud, branch claude/flake-chat-r1 at 275acd1e (t163 green). Area: chora-assistant start and chat open/close in mc and xp, and their gate cells (tests/gate-mc-sofa*.sh, tests/gate-xp-chat*.sh). One area. Stop at 250 k context. Cost at most 0.7 %.
Why: findings/shared.md sh-49, sh-50 on claude/session-log; logs in media/2026-11-28/t164c/. Read them first.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`. A failure: send_message the PM "flake-chat-r1 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
1) Count: mc-sofa and xp-chat-idle 10 times each (`tests/merge-gate.sh --only ci-check,mc-sofa,xp-chat-idle` loops) beside a `cargo build --workspace` load; record red counts and the first FAIL line of each red.
2) sh-50: find why the three cells fail together (one root: the chat opens late or not, the window keeps the keys); a red test or gate cell that fails on the race first (commit it red), then the fix. The fix waits on a state, never on a longer sleep (tools/sleep-ratchet must not rise). A chora-assistant left behind is a bug of the cell's teardown: fix it too.
3) sh-49: if the 200 ms bound is honest (POLS: the header says Working at once), make the header state set on send, before any reply; red test first. If the bound is the cell's fault, fix the cell with a state wait and say why in the commit.
4) After: the same 10+10 runs under load: 0 red; then the full gate once (`tests/merge-gate.sh --jobs 2`, no --only).
Never end a turn to wait; poll any long command in the same turn. Before ending: `pgrep -fa 'chora --headless'` empty.
Done when: red commits before each fix, before/after counts, full gate green.
Report: reports/flake-chat.md "## r1" on claude/session-log (logs under media/2026-11-28/flake-chat-r1/, each under 500 KB); send_message the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN at most 5 lines with the head sha.
Rules: push claude/flake-chat-r1 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only your report and media folder); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash (a WIP commit instead).
