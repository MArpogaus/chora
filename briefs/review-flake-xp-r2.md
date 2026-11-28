# review flake-xp r2 (F5, rc 3; rfxr1-1..4, sh-47): seeded review of claude/flake-xp-r2 before its merge

Model: opus, effort high, because it changes when xp, tiling and the construct swallow and grab keys around the claim of the space (a core and look review; procedures: opus high)
Red on head: none (a review; the lane's reds 29128407, a2cba2a1, a679851d precede their fixes)
Lane: cloud, read-only on code: claude/flake-xp-r2 at ccf5e94c, review 7fc05748..ccf5e94c (10 files, +275 -44: chora-kit runtime.rs, testing.rs; chora-construct camera.rs, lifecycle.rs, scene.rs; chora-tiling main.rs; chora-xp wm.rs, wm/startup.rs, wm/windows.rs; tests/gate-lib.sh). One round. Stop at 120 k context; cost at most 0.4 %; at most 8 findings.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`. A failure: send_message the PM "review-flake-xp-r2 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read briefs/flake-xp-r2.md (done criteria), reports/flake-xp.md "## r2" and "## Review r1", findings/shared.md sh-47 on claude/session-log.
Checks, each with its command and files (no merge gate; `cargo test -p chora-kit -p chora-xp -p chora-tiling -p chora-construct`, `cargo clippy` on those, `tools/lint-ratchet`, and `tests/gate-handover.sh`, `tests/gate-xp-faces.sh` plus the pane-keys cell once on head):
1) Red first: each red commit's tests fail on its parent and pass on ccf5e94c (run them); a fix with no red before it is MAJOR. Do the fake-core tests assert the order the core sees, not only the plugin's call list?
2) rfxr1-1 (Super+BTN_LEFT drag beside xp): the pane drag waits for the claim (e8ecda0c). What if the claim never comes or is lost mid-drag: a hang, a stuck grab, a lost window (RC 9)?
3) needs_claim in kit (220d2d94): one rule for three looks, or special cases left in each (KISS)? Does tiling swallowing early and xp late (ccf5e94c, 504921d0) follow from one stated rule, written in a doc comment?
4) Swallow timing: can a key typed in the window between the first node and the late swallow reach a client (rc bar: no stray keys into clients) or be lost?
5) Nothing loosened: tests/gate-lib.sh diff (no wait, timeout, retry or cell changed without a stated reason).
6) The report's counts (pane-keys 0/10, join-keys 1/10 vs base 5/10, launcher-click 3/10 vs 2/10): honest, and sh-47 stays open; is launcher-click 3/10 a regression or noise (say which, with the numbers)?
Known, not findings: sh-32/sh-46 acts tiling I14 flake, docs SKIP (mkdocs absent), sh-43, sh-45.
Verdict computed: an open BLOCK or MAJOR is FIX, else MERGE-OK. Findings one line each (rfxr2-N, severity, file:line, text, fix in one sentence). Append to reports/flake-xp.md under "## Review r2".
Report to the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN with send_message (at most 5 lines): verdict, BLOCK and MAJOR list. Poll every command in the same turn; never end a turn to wait.
Rules: push only claude/session-log (fetch and merge on reject, no force), only that report; author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email); no attribution lines; never --no-verify.
