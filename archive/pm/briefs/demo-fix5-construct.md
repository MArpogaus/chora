# demo-fix5-construct: beats 3-6 green on demo-int, owner pull order, cylinder cell (RC 11, F7; ~0.6 %)

Model: sonnet, effort high (construct scene code and playbook; same area as demo-fix4-construct)
Checked: reports/demo-fix3.md "## demo-int" (beat 3 FAIL, beat 4 BROKE, cylinder cell red: story scene starts the space empty) and "## demo-fix4-construct" (dj2-20, dj2-21, do-3 closed on 9655e9135; do-2 owner variant and dj2-3 open); vision card construct "glass, calm"; spec P3 "no window lost, no one-frame snap".
Red on head: playbook beats 3, 4 and cell cylinder red on 3615c5d51 (demo-int report)
Base: 3615c5d51 (claude/demo-int head) on claude/demo-fix5-construct. First merge 9655e9135 (demo-fix4-construct) --no-ff, resolve demo/playbook.* by union.
Scope:
1. Beats 3, 4 PASS with `python3 demo/playbook.py --check --beats 1,2,3,4`.
2. do-2 owner call (12-08 07:35, verbatim): "None. We fly out to qibe, then drag the window from it to construct. All other varionts would bring great suprize and make things like extra monitor an edge case". No drag-out of xp in use; a drag in xp in use stays in xp; the pull happens standing back from the cube face. Playbook beat order and every cell that asserts a pull from xp in use follow this, each red on the old behaviour first.
3. Cell cylinder: beats 7, 8 alone need a cube; give the cell its own scene setup (no weakening).
4. Then beats 5, 6 as far as reachable. dj2-3 (window blank between looks) is NOT in scope: renderer step 3 (design/renderer-plan.md); no timer fix.
Done when: beats 1-4 PASS (5, 6 named PASS or with cause), cylinder green, full gate run.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "demo-fix5-construct BLOCKED: <line>" and stop.
Siblings: demo-fix4-shell (shell, xp cells, beats 5, 7, 8 UI); keep to chora-construct, demo/ story files and your cells.
Order: each fix a red check first as its own commit (during motion, not only end states); never weaken or delete a check.
Gate: at the end the full gate `tests/merge-gate.sh` (no --only, no --push; the PM trains) on your head; list each cell PASS/red. A red cell outside your scope: report it with the log line, do not touch it.
Handback: "## demo-fix5-construct" in reports/demo-fix3.md (rows closed with sha and frame, open with cause, gate result, head sha); 4 fps sheet of beats 3-4 to media/demo-fix5-construct/ (< 500 KB each); then `python3 tokens.py dump --name demo-fix5-construct >> usage/ledger.jsonl` on claude/session-log; send_message the PM, at most 6 lines.
Rules: push claude/demo-fix5-construct and claude/session-log only (fetch and merge on reject, no force push); owner identity on every commit (git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com"); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 230 k (push, report, message the PM). Keep tool output short. Before ending: `pgrep -fa 'chora --headless'` empty.
