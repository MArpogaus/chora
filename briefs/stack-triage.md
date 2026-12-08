# stack-triage: name each base red of the demo stack (box, flake, stale check, regression) before it lands (RC 11, rank 1 of design/workflow-r3.md; ~0.3 %)

Model: sonnet, effort medium (runs single gate steps and a first-parent bisect; no product code)
Checked: design/workflow-r3.md "First landing: the demo stack" (Fable 12-08); reports/demo-fix3.md "## demo-int" (77 of 92; eight reds on its base 1ff1f5fe4); t182 green on trunk dc6834319; vision card "stability beats look".
Red on head: pixels, mc-sofa, xp-run, effects, settings-dark, settings-dark-paths, e2e-2, tiling-windows (demo-int full gate on 1ff1f5fe4 base; reports/demo-fix3.md).
Base: 0cb17d0d9 (claude/demo-fix5-construct, the stack head). No product code.
Scope:
1. `cargo build --workspace` first (stale binaries made settings-dark-paths red 3 of 3, todo.md). Then each of the eight steps alone with `tests/merge-gate.sh --only ci-check,<step>` on trunk dc6834319 (a worktree) and on the stack head 0cb17d0d9. Rerun a red once alone.
2. Name each: box (tool version or env; name it), flake (green on rerun), stale check (the check expects old behaviour the stack changed on purpose; name the commit and the spec line), or regression (red on the stack, green on trunk: `git bisect --first-parent` between trunk merge base and the stack head, each step `--only <step>` after a build; name the first bad lane merge).
3. For each regression: the smallest fix as a one-line plan (file, cause) and the lane it belongs to. Do not fix.
Context rule: gate output filtered to verdict lines (grep -E 'PASS|FAIL|SKIP|red|ok '); on red the last 20 lines of the step log only.
Output: "## stack-triage" in reports/demo-fix3.md on claude/session-log: a table step | trunk | stack | class | evidence (log line, sha) | fix plan.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "stack-triage BLOCKED: <line>" and stop.
Gate: none (no product code); single steps only as evidence.
Handback: the report section; then `python3 tokens.py dump --name stack-triage >> usage/ledger.jsonl` on claude/session-log; send_message the PM, at most 6 lines.
Rules: push claude/stack-triage and claude/session-log only (fetch and merge on reject, no force push); owner identity on every commit (git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com"); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 230 k (push, report, message the PM). Keep tool output short. Before ending: `pgrep -fa 'chora --headless'` empty.
