# sh87-zebra: a click on a tiling Apps row starts the app (RC 3, F5, sh-87; ~0.5 %)

Model: sonnet, effort high (a launcher click path in tiling with real fuzzel, cause unknown)
Red on head: e2e-2 gate-tiling-apps-click red on cec0ff3d and e6cbd2a87: "a click on the Zebra row did not start zebra" (sh-87, MAJOR); recheck on 9c3c6408b81e73b98738d6190ae1a8ab2cc78c36.
Base: 9c3c6408b81e73b98738d6190ae1a8ab2cc78c36 (dev after stack-land). Branch claude/sh87-zebra.
Cause: findings/shared.md
Command: `PATH=/root/.local/bin:$PATH BIN=target/debug tests/gate-tiling-apps-click.sh` (or the way tests/e2e-sequence.sh calls it); fuzzel >= 1.11.
Scope: find why the click on the row does not start the app (fuzzel output, the launcher plugin, the spawn path); the red check first (the gate is it; a unit test if the cause is in Rust), then the fix. Never weaken the gate.
Read: tests/gate-tiling-apps-click.sh; the sh-87 row in findings/shared.md; reports/tiling-reach.md lines 44-66.
Done when: the command green 3 of 3 on the branch; `tools/land.sh` green and pushed to dev; the sh-87 row closed with the landing sha.
Context: stop at 150 k (push, report, message the PM).
