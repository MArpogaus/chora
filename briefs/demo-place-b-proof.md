# demo-place-b-proof: the placement head proven or fixed (RC 11, F7; ~0.3 %)

Model: sonnet, effort medium (reruns and at most two small fix rounds on code that is already written)
Checked: reports/demo-fix3.md "## demo-place-b" (stopped at the context cap: items 1-3 in, head 065f6bac0, 373 unit tests green; beats 1-4, cells and the PULL_DEBUG check not rerun); vision card construct "glass, calm"; spec P3 "no window lost, no one-frame snap".
Red on head: unproven; playbook beat 3 stages 4, 8 (I5), 9 and beat 4 stage 1 were red on b544600fb (demo-pull-a report).
Base: 065f6bac0 (claude/demo-place-b head). Branch claude/demo-place-b-proof.
Scope:
1. Step 0, then `python3 demo/playbook.py --check --beats 1,2,3,4`; filter the output to verdict lines.
2. Cells pull, cube, out, rv alone (`tests/merge-gate.sh --only ci-check,<cell>`); a red cell: the same cell on b544600fb; red the same there = base red, name it, do not fix.
3. The stage 9 drop gap: a `PULL_DEBUG` run that prints `visible` and the pane node per read; name the cause in the report (placement or not).
4. A red on the head that is green on b544600fb: red test first, then the fix; at most two fix rounds per red, then stop on it and report the cause.
Not yours: the stack reds (stack-fix-r1 owns ci-check, tiling-windows, pixels, effects, settings-dark, e2e-2), the pull path, new features.
Context rule (design/beat3-cause.md cause 5): read code by grep and sed ranges, never whole construct files; gate and playbook output filtered to verdict lines (grep -E 'PASS|FAIL|BROKE|red|ok '); no frames into context except the one you judge.
Done when: beats 1-4 verdict named per stage; cells pull, cube, out, rv green alone or red the same on b544600fb; the stage 9 cause named; each fix red first then green. If stack-fix-r1 has landed the stack on dev by then (origin/dev has tests/trunk = dev and the stack): `git merge origin/dev`, then land with `tools/land.sh` when green; otherwise report the head sha and the landing stays the PM's.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "demo-place-b-proof BLOCKED: <line>" and stop.
Handback: "## demo-place-b-proof" in reports/demo-fix3.md (beats per stage, cells vs base, stage 9 cause, fixes with red and green sha, head sha); then `python3 tokens.py dump --name demo-place-b-proof >> usage/ledger.jsonl` on claude/session-log; send_message the PM, at most 6 lines.
Rules: push claude/demo-place-b-proof and claude/session-log only (fetch and merge on reject, no force push); owner identity on every commit (git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com"); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 200 k (push, report, message the PM). Keep tool output short. Before ending: `pgrep -fa 'chora --headless'` empty.
