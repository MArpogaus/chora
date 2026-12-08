# beat3-cause: root cause of the demo loop at beats 3-4, plan of small fix lanes (RC 11, F7; ~0.5 %)

Model: opus, effort high, because five construct fix rounds did not turn beat 3 green; rule: round 5 was the last rebrief, red after it goes to an opus root cause (Queue 0, selfcheck 12-08)
Checked: reports/demo-fix3.md "## demo-fix5-construct" open: beat 3 stage 4 chromium/cube overlap (free drop spot ignores faces and labels), stages 8-9 I5 label overlap, stage 9 pull green in the cell but not in the take, beat 4 BROKE "tiling is not shown in the space", pair cell rv-1; "## demo-int"; vision card construct "glass, calm"; spec P3 "no window lost, no one-frame snap".
Red on head: playbook beats 3, 4 red on 0cb17d0d9 (demo-fix5-construct report)
Base: 0cb17d0d9 (claude/demo-fix5-construct head). No product code. Read code, run beats and cells, find causes.
Questions to answer, each with evidence (file:line, a cell or playbook run log line, a frame):
1. Why does the pull pass in tests/gate-construct-pull.sh but not in the take (pointer path, plane under the point, timing, scene differences)? Name the one difference.
2. Placement: one placement rule for spawned and dropped panes that respects cube faces, labels and manager panes (dj2-21, I5, stage 4, rv-1). Is there one placement function or several? KISS: name the code to delete.
3. Beat 4: why is tiling not shown in the space?
4. PM decision to check (POLS, owner 12-08 "drag the window from it to construct"): stood back, a plain drag on a window plane pulls the window; a drag on empty space or the cube body turns the cube; no Super needed. Say what K12 and the cells need for this, or why it is wrong.
5. Why do construct lanes hit the context cap (what eats the context: takes, frames, logs)? One rule for briefs.
Output: design/beat3-cause.md on claude/session-log: causes, then a fix plan of at most 3 lanes, each at most 3 items with its red check named, model and effort, cost. No code commits.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "beat3-cause BLOCKED: <line>" and stop.
Gate: none (no product code); runs of single cells and `python3 demo/playbook.py --check --beats 3,4` only as evidence.
Handback: design/beat3-cause.md; then `python3 tokens.py dump --name beat3-cause >> usage/ledger.jsonl` on claude/session-log; send_message the PM, at most 6 lines.
Rules: push claude/beat3-cause and claude/session-log only (fetch and merge on reject, no force push); owner identity on every commit (git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com"); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 200 k (push, report, message the PM). Keep tool output short. Before ending: `pgrep -fa 'chora --headless'` empty.
