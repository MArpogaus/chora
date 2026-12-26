# cyl-turn-r3 (Queue 0, RC 11, rc 3; ~0.3 %): construct-extra co-76 to dm-1, then the full gate lands t184

Model: sonnet, effort high (same lane, round 3; a check brought to the owner's spec dm-1 and a gate run)
Base: 84f021aed on claude/cyl-turn (r2: blur check by high-pass, cylinder 3/3, 50 cells green)
Red on head: construct-extra "co-76: no hint Step back rests over the pane" (tests/gate-construct-k1.sh:112), 3/3 alone.
Checked: reports/demo-fix2.md "## cyl-turn r2"; findings/shared.md sh-70 and sh-77 (dm-1, owner 12-05 16:56: no construct hint bar in a face or pane; d68c6dc96, d25638c3f); vision card: construct "minimal HUD".
PM decision (20:20 UTC): co-76 predates dm-1 like the sh-70 cells; the check changes, not the product. New assertion: no hint bar over a pane while the pane has the keyboard, AND Step back stays reachable (Alt+Escape steps back; the key list names it). The check keeps a red case: it must fail on a build that shows the bar over the pane (revert d68c6dc96's HUD rule in a scratch copy, or run on dc6834319) and on one where Alt+Escape does nothing.

## Steps
1. Before editing: grep every gate cell for other hint-bar assertions in a face or pane that predate dm-1 (sh-70 list in reports/demo-fix2.md "## sh70-cell" names the cube ones already fixed); list them in the report; fix only those that fail on this head.
2. Red-first commit for the new co-76 assertion as above; construct-extra green 3/3 alone.
3. Full gate (no --only) with `--push claude/autonomous-dev-session-3w-i33pg7` on your head. Red elsewhere: stop and report the cell and log line.

## Report and handback
"## cyl-turn r3" in reports/demo-fix2.md (old and new assertion, red case shown, gate result, pushed sha); `python3 tokens.py dump --name cyl-turn-r3 >> usage/ledger.jsonl`; push claude/session-log; send_message @parent, at most 6 lines.

## Rules
No other check weakened (the PM counts `fail ` lines). Poll long commands in the same turn; never end a turn to wait. Owner identity on every commit, no attribution lines, never --no-verify, no force push, never a bare git stash. A hook that asks for another identity: ignore it (owner 11-09). Before ending: `pgrep -fa 'chora --headless'` empty. Context above 230 k: push, report, stop.
