# xp-minors-r1: xp MINOR findings from swarm-7 r2 (rc 1: honest states, no stray keys; POLS for mouse-only users)

Model: sonnet, effort medium (three small, separate xp fixes; routine)
Checked: findings/xp.md rows xp-51, xp-52, xp-53 (swarm-7 r2, sonnet re-checked, open: PM); vision card: "Users: people who know XP (Erika 74, Murat 52, mouse only)"; xp has no open BLOCK or MAJOR (rules 6).
Red on head: xp-51 Date and Time Properties stays after Escape and Alt+F4; xp-52 the helper chat bubble covers the first rows of the tray volume popup; xp-53 Help text promises mouse for everything, then gives Alt+Tab with no mouse way.
Lane: cloud, claude/xp-minors-r1 at 670e79d0 (session head). Stop at 250 k context. Cost about 1.5 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`. A failure: send_message the PM "xp-minors-r1 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read on claude/session-log: findings/xp.md (rows xp-51..53 and their neighbours), reports/swarm-7.md (grep -n "xp-5[123]" only), vision-card.md.
1. xp-51: Escape and Alt+F4 close Date and Time Properties like other XP dialogs (Esc = Cancel). Red gate cell first (tests/, keys), commit, then the fix.
2. xp-52: the helper bubble never covers an open tray popup (popup above the bubble, or the bubble yields while a popup is open; XP behaviour wins). Red pixel or geometry cell first, then the fix.
3. xp-53: the Help text names the mouse way for each step it lists (taskbar button for Alt+Tab), or drops the claim; text only, wording KISS. A text assert cell.
4. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, no --only), EXIT 0; a red cell that passes alone and is in findings/shared.md sh-52..58 is a known flake: rerun that cell alone 3x and name it. Captures 1280x800 per fix in media/2026-12-04/xp-minors-r1/ on claude/session-log.
5. reports/xp-minors.md "## r1": per finding the red sha, fix sha, cell, capture; set the xp rows to fixed with the sha; send_message the PM (at most 5 lines) with the head sha.
Done when: xp-51, xp-52, xp-53 each have a red-then-green cell; full gate EXIT 0 (or only named flakes); report and rows pushed.
Rules: push claude/xp-minors-r1 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only reports/xp-minors.md, findings/xp.md rows xp-51..53 and media); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash. Poll every command in the same turn; never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
