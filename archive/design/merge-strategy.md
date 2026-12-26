# Merge strategy r2 (owner 12-08 14:17: "This whole mere train thing keeps firing back at us stopping real progress. Rerthink the merge strategy")

## What went wrong (12-05 19:46 to 12-08: no landing for ~66 h)
1. Batches: the PM merged several lane heads into one train and ran the full gate (92 cells, 2-3 h). One red anywhere sank every sha in it; bisects cost more full runs.
2. Double gate: each lane ran the full gate, then the train ran it again on the merged result.
3. Train step 0: any red cell named on the base stopped all landing until a fix lane landed, which itself needed a train.
4. Runner: PM-box trains died (2 h tool limit, container restart).
5. Integration branches: demo fix rounds stacked on each other (fix3 -> demo-int -> fix4/5) for days, far from trunk; integration found conflicts and reds late.
6. Box drift: fuzzel 1.9.2 from apt shadows the pinned 1.11.1 on some lane boxes; launcher-click SKIPs silently.

## New way (trunk-based, small, tiered)
1. Trunk = claude/autonomous-dev-session-3w-i33pg7. Every lane lands itself; no PM trains, no batches, no long-lived integration branches. Demo fixes land on trunk like any fix; takes are cut from trunk.
2. Land = `tools/land.sh`: merge origin trunk into the lane; run the fast tier plus the cells of the areas the lane touched; on green, push fast-forward to trunk. Trunk moved meanwhile: merge again, rerun the fast tier only (the area cells passed on a near base), push.
   - Fast tier (target <= 20 min): red-first, identity, ratchets, ci-check, gate-lib, build, test, clippy, 2d-guard, package checks.
   - Area cells: a table tests/areas.toml maps paths (plugins/chora-xp/, crates/chora/src/space*, demo/...) to gate steps; a lane runs the steps of the paths it changed. Harness or core paths (crates/chora/src/, tests/lib) map to the full gate.
3. Full gate after landing: a standing cloud runner runs the full gate on each new trunk head (newest first, skip stale heads). A new red is bisected among the landings since the last green head; the landing lane fixes forward or the runner reverts it (a revert commit, never a force push) within 12 h.
4. A red cell on trunk does not stop other lanes. At once it gets a findings row and becomes `known-red-NAME` (the gate's existing mechanism: listed, runnable with --only, left out of full runs); the fix lane removes the prefix in its red-first commit. The known-red list may only shrink between rc candidates; rc 3 needs a full gate green with zero known-red cells, 3 times.
5. Flake: a cell red in the full run is rerun alone once; green alone = flakes ledger row, not a block.
6. Box: the gate checks tool versions at start (fuzzel >= 1.11 from the pinned path) and fails loudly instead of skipping.

## Cost and effect
Harness lane land-r1 (sonnet high, ~0.6 %). Landing time from days to under 1 h per lane; full-gate runs drop from 2 per lane to about 1 per trunk head. The rc bar is unchanged (rc 3: 3 full greens, no known-red).
