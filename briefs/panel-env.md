# panel-env: the tiling panel survives in the persona session (sh-83; RC 3, train step 0; ~0.4 %)

Model: sonnet, effort high (harness env fix with a red-first check; small, needs care)
Checked: reports cyl-turn r5-r7 (sh-82 fixed on eccf0b2d2, 64 cells PASS; launcher-click red 3/3 on dc6834319, 5f2482157, eccf0b2d2); findings/shared.md sh-83; vision card: "A visible way to start a program".
Red on head: launcher-click red on eccf0b2d2 ("tiling: no launcher in 27 captures up to 1526 ms after the click on the door")
Cause (cyl-turn r7): in the cell's session waybar (0.9.24) exits 1 at start: "Error calling StartServiceByName for org.freedesktop.portal.Desktop: Process org.freedesktop.portal.Desktop received signal 5" (xdg-desktop-portal 1.18.4 crashes under dbus-run-session with the env the core hands its companions). No bar, no door, no fuzzel. From the gate shell's env waybar survives; the variable is not found yet.
Scope:
1. Red first (own commit): the persona session (tests/persona/session.sh) checks after start that the panel pids (waybar.pid, panel.pid) are alive and fails with "panel died: <stderr tail>"; companion stderr goes to $dir/companions.log. Red on eccf0b2d2 in launcher-click.
2. Fix: find the env difference (diff /proc/<core>/environ vs the gate shell) and fix at the right place: KISS, prefer the harness env (e.g. GTK_USE_PORTAL=0 for companions, or a session bus without the portal service). If the cause is in the product (the env the core gives companions breaks the portal on a real host too), fix it in the core and say so. No sleep, no retry loop, no allow-skip.
3. Full gate `tests/merge-gate.sh --push claude/autonomous-dev-session-3w-i33pg7` (no --only). It lands sh-82 (eccf0b2d2) as t184. A red cell outside this scope: report with its log line, do not touch it.
Done when: launcher-click green 3/3 alone, the precheck red without the fix, the full gate green and pushed (t184), report written.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "panel-env BLOCKED: <line>" and stop.
Base: eccf0b2d2 (claude/cyl-turn head) on claude/panel-env. Sibling: demo-int (merges, do not touch tests/persona).
Order: precheck red, fix, launcher-click 3x alone, full gate --push.
Gate: full gate with --push (above); no --only.
Handback: "## panel-env" in reports/cyl-turn.md (cause, fix sha, gate result, t184 sha); sh-83 row in findings/shared.md updated; then `python3 tokens.py dump --name panel-env >> usage/ledger.jsonl` on claude/session-log; send_message the PM, at most 6 lines.
Rules: push claude/panel-env, claude/autonomous-dev-session-3w-i33pg7 (only via merge-gate --push) and claude/session-log only (fetch and merge on reject, no force push); owner identity on every commit (git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com"); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 230 k (push, report, message the PM). Keep tool output short. Before ending: `pgrep -fa 'chora --headless'` empty.
