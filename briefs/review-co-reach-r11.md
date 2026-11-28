# review co-reach r11 (rc 1, rc 2 construct; rcrr10-1 MAJOR): seeded review of claude/co-reach-r11 before its merge

Model: opus, effort high, because the rcrr10-1 fix changes how xp keeps a window across a detach (window loss, RC 9) and the construct drop path
Red on head: none (a review; each fix has its red commit first: dcc867f1, 334571a1, b0c2b204, d74e5faa)
Lane: cloud, read-only on code: claude/co-reach-r11 at 56ff70cb, review fc824c06..56ff70cb (fc824c06 merges the session head f0c322cb; 8 files, +143 -11: chora-xp wm/lifecycle.rs; chora-construct camera.rs, main.rs, pull.rs, drop_tests.rs, reach_tests.rs; tests/gate-construct-cube.sh; docs/cube-modes.md). One round. Stop at 120 k context; cost at most 0.4 %; at most 8 findings.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`. A failure: send_message the PM "review-co-reach-r11 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read briefs/co-reach-r11.md (done criteria), reports/co-reach.md "## Review r10" and "## r11" on claude/session-log.
Checks, each with its command and files (no merge gate; `cargo test -p chora-construct -p chora-xp`, `cargo clippy -p chora-construct -p chora-xp`, `tools/lint-ratchet`, and `tests/gate-construct-cube.sh` once on head):
1) Red first: each red commit's tests fail on its parent and pass on 56ff70cb (run the unit reds); a fix with no red before it is MAJOR.
2) rcrr10-1 (9492c5e8): a stale surface.detached no longer frees a window xp took. Can the new rule ever keep a window that xp should let go (a real detach to the construct, a closed window, a look switch)? Any window left owned by no one or by two? Name the line; a lost or doubled window is MAJOR (RC 9).
3) rcrr10-2 (89d60fb7, b0c2b204): "Put back" shown only while its face is ahead; step 7 asserts the told key and that it acts; docs/cube-modes.md matches the code.
4) rcrr10-3 (249f521f): a fly-in ends opened_aside; any other path that leaves it stale (Alt+Escape mid-flight, a close during the flight)?
5) The lane's open note: a drop on a face of a starting xp is told "not placed" (window.move 2 s timeout), the window stays whole and xp's. Rate it (POLS: the user drops and it lands elsewhere): severity with reason.
6) Gate: no wait, timeout or retry raised without a stated reason; co-81a cell 10/10 claim: rerun the cell 5 times on head and report the count.
Known, not findings: sh-37..sh-51, the doors helper-none tiling flake (foreign), rcrr6-1, rpt2-2.
Verdict computed: an open BLOCK or MAJOR is FIX, else MERGE-OK. Findings one line each (rcrr11-N, severity, file:line, text, fix in one sentence). Append to reports/co-reach.md under "## Review r11".
Report to the PM session session_016iS3kLFcYmUQ3S8Zp7sDaN with send_message (at most 5 lines): verdict, BLOCK and MAJOR list. Poll every command in the same turn; never end a turn to wait.
Rules: push only claude/session-log (fetch and merge on reject, no force), only that report; author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email); no attribution lines; never --no-verify.
