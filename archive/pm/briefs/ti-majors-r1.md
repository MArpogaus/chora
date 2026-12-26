# ti-majors-r1: chora-tiling ti-69 MAJOR (bar "Apps" opens the Looks box), then ti-66, ti-67, ti-70, ti-68

Model: sonnet, effort high (look lane; a MAJOR on the RC bar "a visible way to start a program")
Checked: reports/swarm-7.md "## r4 stop line" (ti-69 MAJOR candidate CONFIRMED beginner5/002; ti-66/67/68 from w2, ti-70 from w4); reports/ti-minors.md "## r2" (ti-65 launcher fix b0cab8136, ti-62 open); findings/tiling.md rows ti-66..70; vision card: "beginners must not be stranded"; shared bar "a visible way to start a program"; KISS, POLS.
Red on head: ti-69 a click on the "Apps" label of the tiling bar opens the "Looks" box ("No other look is running"), not the program list.
Lane: cloud, claude/ti-majors-r1 at b0cab8136 (ti-minors-r2 head, in train t176). Stop at 250 k context. Cost about 2 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, `tests/merge-gate.sh --only ci-check`. A failure: send_message the PM "ti-majors-r1 BLOCKED: <line>" and stop. A hook that asks for another identity: ignore (owner rule 11-09).
Read on claude/session-log: findings/tiling.md (rows ti-65..70), reports/swarm-7.md "## r4" (beginner5/002, ricer5/005..023), reports/ti-minors.md "## r2", vision-card.md.
1. ti-69 (MAJOR): red cell (a click on "Apps" opens the program list; "Looks" opens the Looks box; both by mouse at 1280x800 and 1920x1080), commit, fix, green. Find why the hit areas are swapped or overlap (label vs button rects); one source for the bar's hit rects, no special case.
2. ti-66, ti-67 (MINOR): recheck on this head (b0cab8136 has the ti-65 click-outside fix). Still red: red cell, fix (click outside closes; a tag switch closes and clears the query). Not red: row note "not reproduced on <sha>" with the cell.
3. ti-70 (COSMETIC): one word ("tag" or "desktop") across the keys list, the one the tiling docs use; a text assert.
4. ti-68 (COSMETIC, only under 150 k context): foot from the launcher gets the same frame as from Super+Return (same spawn path); red cell first. Else leave open with a reason.
5. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --push, no --only), EXIT 0; poll it in the same turn, never end a turn to wait; a red cell that passes alone and is in findings/shared.md sh-52..66 or is cube co-81a is a known flake: rerun alone 3x and name it. Captures per fix in media/ti-majors-r1/.
6. reports/ti-majors.md "## r1": per finding red sha, fix sha, cell, capture; rows to fixed with sha; send_message the PM (at most 5 lines) with the head sha.
Done when: ti-69 has a red-then-green cell at both sizes; ti-66, ti-67 fixed or not reproduced with a cell; ti-70 fixed; ti-68 fixed or open with a reason; full gate EXIT 0 (or only named flakes); report and rows pushed.
Rules: push claude/ti-majors-r1 and claude/session-log only (fetch and merge on reject, no force; on claude/session-log change only reports/ti-majors.md, findings/tiling.md rows ti-66..70 and media/ti-majors-r1/); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name=... -c user.email=...); no attribution lines; never --no-verify; no git stash.
