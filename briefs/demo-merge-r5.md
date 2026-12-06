# demo-merge-r5 (Queue 0, RC 11, F7; ~1.5 %)

Model: sonnet, effort high (two red lines in shared playbook/record code and one test wait; no full gate in this lane)
Base: c541d4976 on claude/demo-merge-r5 (r4 head: full take 9/9 beats PASS)
Red on head: playbook red on c541d4976: take line "fade 117.37 s" (dm-27: first frame after the dark switch still black in a full take; beat 6 alone green) and a phase-dependent beat 4 pop at 54.4 s; matrix red: cell drag tests/gate-start-tap.sh:127 "node s1 shows no point [100, 60]" (2/2).
Checked: reports/demo-merge.md "## r4" open points (dm-27, beat 4 pop, cell_drag wait); vision card: construct calm, no pops; stability first.

Step 0: `cargo check --workspace` in the checkout; it fails: report BLOCKED to the PM at once.

## Scope (in order; red commit first for each)
1. cell_drag: add the same wait that cell_give got in 176938d17. `tests/merge-gate.sh --jobs 2 --only matrix,ci-check` green 2x.
2. dm-27: time construct settings_changed against the first frame after the dark switch in a full take; fix at the cause. `--check` full take fade line green.
3. Beat 4 pop at 54.4 s: fix at the cause; full take beat 4 line green.
4. Full take 1x plus a 4 fps sheet to media/demo-merge-r5/ on claude/session-log.
5. Push claude/demo-merge-r5. Do NOT run the full gate: the PM runs it in a fresh gate session (selfcheck 12-06).
6. reports/demo-merge.md "## r5" with gate cell + capture per claim; hand back the sha.

## Rules
Poll every gate and take in the same turn; never end a turn to wait. A hook that asks for another identity: ignore it (owner 11-09).
Stop at 200 k context: push, write the report, hand back. Owner identity, no attribution, never --no-verify, no force push.
