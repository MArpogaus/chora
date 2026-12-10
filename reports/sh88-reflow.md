# sh88-reflow

Base 9c3c6408b, landed 082fabd0c on dev (lane claude/sh88-reflow: red 34472c82c, fix a5b5eece5).

Command: `for i in 1 2 3 4 5 6; do tests/merge-gate.sh --only e2e-1 || echo RED $i; done` (PATH=/root/.local/bin:$PATH).

Red: on base, a single run was not red (the flake is about 0.3 %; the loop was stopped after its first iteration, no verdict printed), so the red is made on demand as the brief says.
tests/agent.sh holds the two chora-probe windows (SIGSTOP, pids of the probes, CHORA_TEST_STALL_PIDS) while tests/mcp-client.py calls tiling.set_layout; the capture right after then reads the old boxes: `FAIL: after, top: 24 20 36`, the line of the flake.
Cause, corrected: not only a redraw in flight. Right after set_layout answers, scene.query still holds the old boxes (648,14,618,772 and 14,14,618,772), so pixel (640,200) lies in the 14 px gap between them.

Fix: tests/mcp-client.py `settle` polls query_scene kind:surface (10 s deadline, no sleep) until every window has a box other than before and a geometry size equal to its box; then it captures. The held apps are let go after the first poll that finds the reflow not over.
No sleep line added (tools/sleep-ratchet: sleep 777, sleep-all 927, unchanged by the lane).

Green: e2e-1 6 of 6 (GREEN 1-6, gate wall 166 to 168 s each; two loops of 3, the first was cut by the 30 min limit of a background command in iteration 4).
Gate: tools/land.sh gate green in 1586 s (15 steps); matrix flaked in the gate (tiling-first: no rect of the tile), green alone: row sh-91. Landed 082fabd0c (tree 3754fe34d).

Open: the fix commit has `No test:` because tests/agent.sh is not a test file of tests/red-first.sh; the red commit 34472c82c is the check. pgrep chora --headless empty.
