# demo-fix4-shell: lane-brought reds of demo-int (allows, cut-check, xp-helper, doors-a) and shell beats 5, 7, 8 (RC 11, F7; ~0.6 %)

Model: sonnet, effort high (shell and xp plugin code, several cells)
Checked: reports/demo-fix3.md "## demo-int" (cells red brought by xp: xp-helper xp-30, doors-a lock-door/screenshot-door, +1 allow in chora-assistant main.rs; by shell: +1 allow in context.rs, ci-check cut-check view_tests.rs names chora-xp) and "## demo-fix3-shell" (beats 5, 7, 8 red); "## demo-fix3-xp" do-5 open; vision card shared bar "lock, power, volume, screenshot and clock reachable".
Red on head: ratchets, selftests, ci-check, xp-helper, doors-a red on 3615c5d51 (demo-int report)
Base: 3615c5d51 (claude/demo-int head) on claude/demo-fix4-shell.
Scope, in this order:
1. Remove both new allows (fix the lint, no allow, no list raise); ratchets and selftests green.
2. cut-check: the construct test must not name chora-xp (use a neutral fixture); ci-check green.
3. doors-a: Lock and Screenshot reachable in xp (one door per action, as on the base); xp-helper: the paperclip never greets over a window (xp-30).
4. Shell beats (owner interview 12-08 07:48, answers.md): chat shows over the cylinder (beats 7, 8); volume tooltip (beat 5); paperclip not over the clock; do-5 greeting in the xp context; burn caption "Closes the apps" and the burn closes the apps; pager visibility setting.
Done when: items 1-3 cells green, item 4 each with a red-first check and beats 5, 7, 8 named PASS or blocked by beat 3 (construct lane), full gate run.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. Check `fuzzel --version` >= 1.11 and name it in the report. A failure: send_message the PM "demo-fix4-shell BLOCKED: <line>" and stop.
Siblings: demo-fix5-construct (construct, beats 3-6 scene); do not touch chora-construct code except the test fixture of item 2.
Order: each fix a red check first as its own commit; never weaken or delete a check.
Gate: at the end the full gate `tests/merge-gate.sh` (no --only, no --push; the PM trains) on your head; list each cell PASS/red. A red cell outside your scope: report it with the log line, do not touch it.
Handback: "## demo-fix4-shell" in reports/demo-fix3.md (items done with sha, open with cause, gate result, head sha); then `python3 tokens.py dump --name demo-fix4-shell >> usage/ledger.jsonl` on claude/session-log; send_message the PM, at most 6 lines.
Rules: push claude/demo-fix4-shell and claude/session-log only (fetch and merge on reject, no force push); owner identity on every commit (git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com"); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 230 k (push, report, message the PM). Keep tool output short. Before ending: `pgrep -fa 'chora --headless'` empty.
