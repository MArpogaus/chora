# review co-reach r10 (rc 1, rc 2 construct; co-80, co-81 MAJOR): seeded review of claude/co-reach-r10 before its merge

Model: opus, effort high, because it changes the construct drop, pull and key-sheet paths during flights and turns (a look and design review; procedures: opus high)
Red on head: none (a review; each fix has its red commit first: 4860a117, db3fbc4b, c4b64d46, 657ce35f, eda37dbb, d35623c2, bfdf13a0, 979bfd43)
Lane: cloud, read-only on code: claude/co-reach-r10 at 4b053fd6, review 9fe32136..4b053fd6 (14 files, +633 -35: chora-construct adopt.rs, camera.rs, drop_tests.rs, reach_tests.rs, hints.rs, input.rs, main.rs, modes.rs, overlay.rs, plugin.rs, pull.rs, put.rs; tests/gate-construct-cube.sh; docs/cube-modes.md). One round. Stop at 120 k context; cost at most 0.4 %; at most 8 findings.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`. A failure: send_message the PM "review-co-reach-r10 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read briefs/co-reach-r9.md and briefs/co-reach-r10.md (done criteria, PM conditions (a)-(d)), reports/co-reach.md "## Review r8", "## r9", "## r10" on claude/session-log.
Checks, each with its command and files (no merge gate; `cargo test -p chora-construct`, `cargo clippy -p chora-construct`, `tools/lint-ratchet`, and `tests/gate-construct-cube.sh` once on head):
1) Red first: each red commit's tests fail on its parent and pass on 4b053fd6 (run the unit reds); a fix with no red before it is MAJOR. 87a9edd3 (WIP) and 45914c19: test-only, nothing loosened?
2) co-80a/co-81a (a91e512c): a dropped window lands whole on its face or snaps back; any rect left None after a turn (the report's open co-81a 1/5: window xp with no rect right after a turn)? Rate it: lost window (RC 9, MAJOR) or a timing in the cell; name the line.
3) co-81b (bde6c261): no key goes to a window out of sight; does it ever leave no window with the keyboard while one is in sight (POLS)?
4) Flights (93042c23, 621e6c54, c216ea03): Alt+Escape while gliding, a turn after standing back, the key sheet after a flight; any state left half-set (camera target, pane focus, grabbed keys) on each end.
5) co-80c, co-67 (81b024ca, b1e70787, 0f051859): a program started stood back lands ahead and is found 10/10; docs/cube-modes.md one rule that matches the code.
6) Gate: tests/gate-construct-cube.sh steps 6, 7, 9 assert the told key and that it acts; no wait, timeout or retry raised without a stated reason; hints at most six per set.
Known, not findings: sh-37..sh-51, the doors helper-none tiling flake (foreign), rcrr6-1, rpt2-2.
Verdict computed: an open BLOCK or MAJOR is FIX, else MERGE-OK. Findings one line each (rcrr10-N, severity, file:line, text, fix in one sentence). Append to reports/co-reach.md under "## Review r10".
Report to the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN with send_message (at most 5 lines): verdict, BLOCK and MAJOR list. Poll every command in the same turn; never end a turn to wait.
Rules: push only claude/session-log (fetch and merge on reject, no force), only that report; author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email); no attribution lines; never --no-verify.
