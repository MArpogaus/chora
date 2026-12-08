# demo-fix4-construct: spawned panes stay put on step-in, place beside mc, pull leads into fly-out, drag-in in front, no blank frame (RC 11, F7; ~0.6 %)

Model: sonnet, effort high (construct scene code, one plugin; same area as demo-fix3-construct)
Checked: reports/demo-fix3.md "## demo-fix3-construct" open: do-2 (pull cell needs PM call), do-3 (cause read: input.rs drag_pane keeps the aside depth), dj2-3 (beat 6 xp windows blank 2 frames 46.17 s); "## demo-fix3-story": beat 3 needs dj2-20, dj2-21; vision card construct "glass, calm"; spec P3 "no window lost, no one-frame snap".
Red on head: playbook beat 3 red on de6835ec3 (story lane: dj2-20, dj2-21); do-3 frame f2232 and dj2-3 46.17 s on 8b1130048 (demo-fix3-construct report)
PM call on do-2: the spec wins. The pulled pane does not float over xp in use; the pull leads straight into the fly-out (spec r2 beat 3). Update tests/gate-construct-pull* (the cell that asserts the old in-front-in-use behaviour) to the spec in the same commit series, red case kept (the old float must turn it red).
Scope (beats 3, 5, 6; all MAJOR):
1. dj2-20: on step-in to xp, panes spawned by voice in construct stay construct panes; xp adopts none of them.
2. dj2-21: placing a spawned pane accounts for the manager panes (mc); the browser lands beside mc, not on it.
3. do-2: as above.
4. do-3: the held pane stays in front of the face under the pointer during drag-in (bring it to the face depth plus a margin).
5. dj2-3: a window that moves between looks is drawn in every frame; xp windows never blank during the fly-out (beat 6, 46.17-46.23 s).
Done when: the five rows closed, each with a red-first check during motion and a frame; beats 3, 5, 6 PASS with `python3 tools/playbook.py --check --beats 3,5,6`. Cost about 0.6 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "demo-fix4-construct BLOCKED: <line>" and stop.
Base: 8b1130048 (claude/demo-fix3-construct head) on claude/demo-fix4-construct. Siblings: demo-int (merges all fix3 heads, may touch demo/playbook.*), cyl-turn r5 (sh-82 cells); keep to chora-construct and its cells; a playbook change only for your beats, one line each.
Evidence: reports/demo-judge.md "## r2" and media/demo-judge-r2/ on claude/session-log (frames named per row); design/demo-spec.md r2 (P1-P7, beats) and design/demo-playbook.md; design/style-guide.md (no inline test modules, no duplicates).
Order: MAJOR rows first, then MINOR, then COSMETIC. Each fix: a red check first as its own commit (unit test, cell step, or playbook/video assertion during motion, not only end states), never weaken or delete a check.
Gate: while fixing, your cells and `python3 tools/playbook.py --check --beats <yours>`; at the end the full gate `tests/merge-gate.sh` (no --only, no --push; the PM trains) on your head. A red cell outside your scope: report it with the log line, do not touch it.
Handback: "## demo-fix4-construct" in reports/demo-fix3.md (rows closed with sha and frame, rows open with cause, gate result, head sha); your rows in findings/demo.md updated; 4 fps sheet of your beats to media/demo-fix4-construct/ (< 500 KB each); then `python3 tokens.py dump --name demo-fix4-construct >> usage/ledger.jsonl` on claude/session-log; send_message the PM, at most 6 lines.
Rules: push claude/demo-fix4-construct and claude/session-log only (fetch and merge on reject, no force push); owner identity on every commit (git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com"); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 230 k (push, report, message the PM). Keep tool output short. Before ending: `pgrep -fa 'chora --headless'` empty.
