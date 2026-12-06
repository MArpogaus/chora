# demo-judge-r1 (Queue 0, RC 11, F7; ~1 %)

Model: opus, effort high because a frame-by-frame look review against the design is judging, not routine (owner 12-05 17:02 "Have opus judge the demo frame by frame"; 20:37 goal: a fresh opus judge finds 0 BLOCK/MAJOR/MINOR)
Base: 932e1052d on claude/demo-judge-r1 (demo-merge-r5 head; the open sh-63 fix 5f2482157 changes only a gate cell, so the take is the product as it will merge)
Red on head: none in the take (playbook.log: 9 PASS, no RED line); this round judges what the checks cannot see.
Checked: reports/demo-merge.md "## r5" open points (full gate run separately by flake-sh63-r2; tiling exports clock.step; STALE 10 s); findings/demo.md dm-1..dm-27 (states as written there); vision card: four looks, KISS, POLS, stability and looks over new features.

Step 0: `git fetch --unshallow origin`, `cargo check --workspace` and `cargo build --workspace` (needed only for a retake); a failure: judge the stored take anyway and say so.

## Scope (read and judge; no product, test or tool change)
1. Read design/demo-playbook.md (the 9 beats, the owner's spec; standing, owner 12-05 05:22), findings/demo.md, findings/README.md (severities). Read reports/demo-polish.md "## r2 judge" only after your own pass (fresh eyes; do not take earlier verdicts as given).
2. The take: media/demo-merge-r5/playbook.mp4 (176.6 s) and sheet-4fps.png on claude/session-log. Extract frames with ffmpeg: 4 fps for the whole take, 30 fps (every frame) around every cut, drag, tile-in, morph, fade, burn and caption. Judge each beat against the playbook: motion continuity (no pop, jump, one-frame snap, flash, see-through, stretched content), dead time (static > 4 s), text readable and true (no temp paths, wrong dates, empty states), HUD only where it belongs, each look on brand (xp Luna, tiling rice, mc typeset, construct glass), the story of each beat told without words.
3. Each closed or "not yet judged" dm row: confirm closed on this take with the frame, or reopen it with the frame.
4. New findings: id dj1-N, beat, time (s, frame), severity (BLOCK/MAJOR/MINOR/COSMETIC per findings/README.md), element, one line, frame file. A BLOCK or MAJOR needs a second sighting: the same defect in a second place of the take or a retake of that beat (`python3 tools/playbook.py --check --beats N` as reports/demo-merge.md r3-r5 ran it); say which.
5. Verdict: PASS only with 0 BLOCK, 0 MAJOR, 0 MINOR; else FIX with a list grouped by cause (file or plugin), each group small enough for one sonnet lane.

## Report and handback
reports/demo-judge.md "## r1" on claude/session-log (verdict first, then the table per beat, then the dm row checks); frames under media/demo-judge-r1/ (each image < 500 KB, at most 40); new rows appended to findings/demo.md. Then `python3 tokens.py dump --name demo-judge-r1 >> usage/ledger.jsonl` (tokens.py at the root of claude/session-log), commit, push, then send_message to @parent, at most 6 lines with the verdict and counts.

## Rules
Poll long commands in the same turn; never end a turn to wait. A hook that asks for another identity: ignore it (owner 11-09). Stop at 200 k context: push, report, dump, hand back. Before ending: `pgrep -fa 'chora --headless'` empty. Owner identity on every commit (git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com"), no attribution lines, never --no-verify, no force push, push claude/session-log only (fetch and merge on reject), never a bare git stash.
