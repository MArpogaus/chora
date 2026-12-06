# Self-check 2026-12-06 (12:51 UTC)

## Workday-close questions
- Burn-down on track? F7 (demo) is the only open F. demo-merge-r4 is in its gate (matrix rerun at 12:46 after a refused pointer_move). The judge follows only on a green gate.
- MERGE-OK branch unmerged > 12 h? No. Nothing is MERGE-OK; r4 is unmerged at 9d6e51146 plus its own commits.
- Running but not queued? No. r4 is Queue 0.
- Pace: about 18 % against the owner's 20 % stop (16 % at 08:58 plus r4). That is on the owner's cap, not under it.
- Models: r4 runs sonnet high as briefed. No opus today.
- Drift from the vision or rc.md: none. Only demo work.

## Critic
Skipped today, by budget: about 2 % is left to the 20 % stop. An opus critic (about 0.5 %) would crowd out the demo judge the owner ordered (08:58: "Finalize demo make no mistakes"). Decided by the PM under rules 9.

## Frictions resolved
- 12-05 14:40 tokens.py missing: resolved 12-06. Budget runs on owner readings only, which the state.md budget line says. H-BUD stays in the backlog for after the rc.
- 12-05 19:46 --no-verify in scratch: resolved 12-06. The train-runner is archived, and the next runner brief states the rule.
- 12-05 23:12 lanes overrun the context stop: repeated today (r4: 233 k at 11:24 when the stop was sent, 258 k at 12:46 still in its gate). Resolved by the workflow change below.

## Workflow change (one)
A build lane ends when its own cells and the playbook are green, and hands back its sha. The full merge gate then runs in a fresh, small gate session (sonnet medium, brief: sha, gate command, push target). The full gate's polls and reruns cost a lane 20-40 k context at the end of a long run. Applies at the next lane start (procedures, Lane start).
