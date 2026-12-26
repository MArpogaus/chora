# cyl-turn-r2 (Queue 0, RC 11, rc 3; ~0.4 %): a blur check that measures blur, then the full gate lands t184

Model: sonnet, effort high (same lane, round 2; routine check change and gate run)
Base: 2c9c0a665 on claude/cyl-turn (round 1: sh-78, sh-79 fixed)
Red on head: tests/gate-cylinder.sh `blur:` 3/3 (variance 49.75 vs 10.37); variance reads the wallpaper's sky-to-hill gradient since dm-14 (846c0a4b7), so it cannot tell blur from gradient.
Checked: reports/demo-fix2.md "## cyl-turn" (round 1, all steps but blur green; high-pass 0.141/0.152 cylinder vs 0.184/0.188 cube); vision card: stability and looks over new features.
PM decision (18:22 UTC, owner 12-06 "Never guess what can be calculated"): the blur check measures high-pass energy (mean absolute neighbour difference) of the strip beside the cylinder against a render of the SAME wallpaper strip unblurred, not against the cube floor.

## Steps
1. Red first: a commit that makes the new check go red on a sharp wallpaper (render with the blur off, e.g. the ambient blur radius 0 through a test-only switch or a second capture of the plain wallpaper), and green on the blurred one. Limit from the measured pair, with margin: blurred < 0.6 x sharp (if the measured ratio is above 0.5, report the numbers and take the limit midway; never a limit that the sharp render passes).
2. Cell `cylinder` green 3/3 alone; `cube` green once.
3. Full gate (no --only) with `--push claude/autonomous-dev-session-3w-i33pg7` from the t184 batch on 2c9c0a665 (it carries a, b, c, e, style-guide, dm1-hint). Red elsewhere: stop, report the cell, do not touch it.

## Report and handback
"## cyl-turn r2" in reports/demo-fix2.md (both measures, the pair, the limit, gate result and head sha); `python3 tokens.py dump --name cyl-turn-r2 >> usage/ledger.jsonl`; push claude/session-log; send_message @parent, at most 6 lines.

## Rules
Do not weaken any other check (the PM counts `fail ` lines in the gate cells). Poll long commands in the same turn. Owner identity on every commit, no attribution lines, never --no-verify, no force push, never a bare git stash. Before ending: `pgrep -fa 'chora --headless'` empty.
