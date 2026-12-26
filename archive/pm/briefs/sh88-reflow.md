# sh88-reflow: e2e-1 agent capture waits for the end of the reflow (rc 3, sh-88; ~0.3 %)

Model: sonnet, effort high (a race in a test client; no sleep allowed)
Red on head: sh-88 e2e-1 red 1 of 3 alone on e1c34964f (PASS, PASS, FAIL) and red again in the 9c3c6408 landing gate (flake rerun green; findings/shared.md:110).
Base: 9c3c6408b81e73b98738d6190ae1a8ab2cc78c36
Command: `for i in 1 2 3 4 5 6; do tests/merge-gate.sh --only e2e-1 || echo RED $i; done` (PATH=/root/.local/bin:$PATH); green = 6 of 6.
Cause (by reading, not tried): tests/agent.sh:415 "after, top: 24 20 36": tests/mcp-client.py 460-464 captures right after tiling.set_layout; mid-reflow the capture reads the dark gap instead of the blue master. Fix: wait on a state the compositor reports (layout settled, a frame after the last configure, or poll the capture until it is stable within a deadline) - no sleep (the sleep ratchet). First make it fail on demand (e.g. a slower reflow) as the red commit.
Read: tests/mcp-client.py 430-480; tests/agent.sh 400-420; tools/sleep-ratchet (how waits are counted).
Done when: the command green 6 of 6 and landed with tools/land.sh; sh-88 row closed with the gate run.
Context: stop at 150 k.
