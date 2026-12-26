# xp-minors-r3: xp MINOR findings xp-59, xp-60, xp-58, xp-56 from swarm-7 r4 (rc 1: POLS for mouse-only users)

Model: sonnet, effort medium (small, separate xp fixes; routine)
Checked: reports/xp-minors.md "## r2" (xp-54 fixed, xp-55 harness; head d9475eef7 in train t176); findings/xp.md rows xp-56..60 (swarm-7 r4 w1, w3, sonnet re-checked, open: PM); no open BLOCK or MAJOR on xp (rule 6 holds); vision card: "Erika 74, Murat 52, mouse only"; KISS, POLS.
Red on head: xp-59 Date and Time dragged by its title bar snaps back on the next click, Cancel needs two clicks; xp-60 Display Properties dragged to the bottom edge lands over the taskbar, body cut off; xp-58 "Cannot open thunar" toast with no next step; xp-56 Calc start balloon stays 20 s with no window or failure.
Lane: cloud, claude/xp-minors-r3 at d9475eef7 (xp-minors-r2 head). Stop at 250 k context. Cost about 1.5 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, `tests/merge-gate.sh --only ci-check`. A failure: send_message the PM "xp-minors-r3 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read on claude/session-log: findings/xp.md (rows xp-56..60 and xp-10, xp-50), reports/swarm-7.md (grep -n "xp-5[6-9]\|xp-60" only), reports/xp-minors.md "## r2", vision-card.md.
1. xp-59: a dragged dialog keeps its place on the next click; Cancel closes on one click. Red cell first, commit, fix.
2. xp-60: a dialog dragged down is clamped like windows (xp-50): its title bar stays above the taskbar. Red cell, fix by reusing the xp-50 clamp (one helper, no copy).
3. xp-58: the toast says what to do in XP words ("No file manager is installed. Install one, or set file_manager in chora-xp.yaml."), one text for both paths; text assert.
4. xp-56 (only under 150 k context): prove slow start or failed start with a cell (a program that exits at once). A failed start shows a failure balloon within 5 s; a slow start keeps "Please wait". Else leave open with the proof.
5. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, no --only), detached with setsid nohup, poll in the same turn; EXIT 0; a red cell that passes alone and is in findings/shared.md sh-52..66 is a known flake: rerun that cell alone 3x and name it. Captures 1280x800 per fix in media/2026-12-05/xp-minors-r3/ on claude/session-log.
6. reports/xp-minors.md "## r3": per finding the red sha, fix sha, cell, capture; set the xp rows to fixed with the sha; send_message the PM (at most 5 lines) with the head sha.
Done when: xp-59, xp-60 each have a red-then-green cell; xp-58 text assert green; xp-56 fixed or open with proof; full gate EXIT 0 (or only named flakes); report and rows pushed.
Rules: push claude/xp-minors-r3 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only reports/xp-minors.md, findings/xp.md rows xp-56..60 and media); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name=... -c user.email=...); no attribution lines; never --no-verify; no git stash.
