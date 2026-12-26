# sh90-toast: cylinder beats 7/8 find the toast in the xp face (rc 11, sh-90; ~0.3 %)

Model: sonnet, effort high (timing of a notify card in a playbook beat)
Red on head: sh-90 cylinder red in the stack-label-fix landing gate 12-09 17:44 (LAND_JOBS=3), "notify-card-body has no box on the screen to read its colour" in playbook beats 7/8; green alone (findings/shared.md:112).
Base: 9c3c6408b81e73b98738d6190ae1a8ab2cc78c36
Command: `for i in 1 2 3 4 5 6; do LOADGEN=1 tests/merge-gate.sh --only cylinder || echo RED $i; done` (PATH=/root/.local/bin:$PATH); under load: run two cells in parallel if LOADGEN does not exist (`tests/merge-gate.sh --jobs 2 --only cylinder,cube`). Green = 6 of 6.
Scope: find why the toast box is missing under load (card not yet mapped, faded out, or read from the wrong face); the check waits on the card's own state, never a sleep. A red commit first that fails on demand.
Read: the cylinder cell in tests/merge-gate.sh (grep -n "^cylinder"); the beat 7/8 notify check in demo/playbook.py (grep -n "notify-card-body"); reports/demo-fix3.md "## stack-label-fix" last 20 lines.
Done when: the command green 6 of 6 and landed with tools/land.sh; sh-90 row closed with the gate run.
Context: stop at 150 k.
