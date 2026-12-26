# land-r1: lanes land themselves on trunk (tools/land.sh, fast tier, area cells, post-landing full gate) (owner 12-08 14:17; ~0.6 %)

Model: sonnet, effort high (harness scripts, no product code, several moving parts)
Checked: design/merge-strategy.md on claude/session-log (owner order 14:17); friction 12-04 13:30, 12-08 13:18, 13:36 (PM-box trains died); panel-env report (fuzzel 1.9.2 shadows the pinned 1.11.1, launcher-click SKIP); vision card "stability beats look".
Red on head: none (harness change; no gate cell red because of it); trunk dc6834319, t184 (528542c82) gate running in train-runner-r3.
Base: dc6834319 (trunk). Before the end merge origin trunk again (t184 may have landed).
Scope (design/merge-strategy.md "New way"; read it first):
1. tests/merge-gate.sh `--tier fast` (the fast-tier steps named there) and `--areas <base>` (the steps that tests/areas.toml maps to the paths changed since <base>; core and harness paths map to the full gate). A selftest in tests/ for both (red first).
2. tools/land.sh: fetch, merge origin trunk into the lane (owner identity), run `--tier fast` plus `--areas origin/trunk`, push fast-forward to trunk on green; trunk moved: merge again, rerun the fast tier only, push; never force; a lock-free retry at most 3 times. A dry-run mode for the selftest.
3. Tool-version check at gate start: fuzzel from the pinned path >= 1.11 (setup.sh puts it in /root/.local/bin; make the gate use it or fail with a clear line, no silent SKIP).
4. tools/trunk-watch.sh: run the full gate on the newest trunk head not yet run (detached, log per head), print the new red cells against the last green head and the landings in between. No push, no revert (the runner session does that).
Done when: selftests green; `tools/land.sh --dry-run` on this lane passes; then land this lane for real with tools/land.sh (the first landing by the new path); the full gate once on your head as proof (no --only).
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "land-r1 BLOCKED: <line>" and stop.
Siblings: train-runner-r3 (t184 on trunk; it may push trunk while you work), demo-fix4-shell, beat3-cause. Touch only tests/merge-gate.sh, tests/areas.toml, tests/ selftests, tools/land.sh, tools/trunk-watch.sh, docs on the gate.
Order: each change a red check first as its own commit; never weaken or delete a check; do not move any cell to known-red.
Handback: "## land-r1" in reports/merge-strategy.md on claude/session-log (fast tier wall time, area map, the landing sha, full gate result); then `python3 tokens.py dump --name land-r1 >> usage/ledger.jsonl` on claude/session-log; send_message the PM, at most 6 lines.
Rules: push claude/land-r1, claude/session-log, and trunk only through tools/land.sh (fast-forward) (fetch and merge on reject, no force push); owner identity on every commit (git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com"); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 230 k (push, report, message the PM). Keep tool output short. Before ending: `pgrep -fa 'chora --headless'` empty.
