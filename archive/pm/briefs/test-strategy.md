# test-strategy: review the testing strategy, propose speedups (owner 12-10 11:03; ~1 %)

Model: Fable, effort medium, because the owner named Fable for this review (12-10 11:03: "Have fable review our testing strategy and suggest improvemts/speedups. Med effort. Limited context")
Red on head: test-strategy: a landing on a core or construct path takes 67-142 min and one flaky cell costs a whole try (reports/gate-runs.tsv 12-10: beat4-lay 4030 s red:construct-extra, land-fast 8518 s); the full gate takes 9500 s on dev a83e9e4f's parent.
Base: a83e9e4f2c744e120c6a4ddfd995d8b457dbccce (dev)
Command: none (read-only review). Lane rules 1-4 do not apply: step 0 is only `git fetch --unshallow`; no build, no red run, no commit to chora, no landing.
Steps:
1. Measure, do not guess: per cell and tier, wall time and red/flake counts from reports/gate-runs.tsv and the flake rows of findings/shared.md (sh-*). Which cells dominate the critical path at LAND_JOBS=4? Which flake most?
2. Read how cells are chosen and run: tests/cells-for.sh, tools/land.sh, tests/merge-gate.sh (the tier, shard and retry parts; skim the rest), tools/trunk-watch.sh.
3. Propose at most 8 changes, ranked by hours saved per week, each with: what changes (file, a few lines), measured saving, the reds it could stop catching (risk), cost to build (lane size), and how to prove it (a selftest or a gate run). Think of: a single-cell retry before failing a try, cell sharding and ordering (longest first), headless start cost per cell, shared builds and caches, tests that are slow by sleep (tools/sleep-ratchet), duplicate coverage between cells, unit tests that could replace a headless cell, a cheaper smoke set, trunk-watch resume after a lost container.
4. Keep KISS: prefer deleting a step or a cell over adding machinery. Never propose weakening a check to land (rules 7).
Read (only these, plus files the measured data points to): reports/gate-runs.tsv; findings/shared.md (flake rows); reports/land-fast.md; friction.md; tests/cells-for.sh, tools/land.sh, tests/merge-gate.sh, tools/trunk-watch.sh on dev.
Done when: reports/test-strategy.md on claude/session-log (the measured table, the ranked proposals, a 5-line summary for the owner), send_message the PM at most 6 lines.
Context: limited (owner): stop at 120 k; at 100 k write the report with what you have.
