# land-fast: a landing blocks only on new reds and runs a smoke set for core paths (owner 12-09 19:19, 19:20; ~0.6 %)

Model: sonnet, effort high (harness change; land.sh and cells-for.sh with red selftests first)
Red on head: none (harness change by owner order): on dev 9c3c6408 a core diff picks every cell (tests/cells-for.sh:68 all=1); landings took 3933-7000 s with 81-92 cells (reports/gate-runs.tsv 12-09), one that missed core paths ran 11 cells in 815 s.
Base: 9c3c6408b81e73b98738d6190ae1a8ab2cc78c36
Command: `tests/land-selftest.sh` (add the red cases below first, each its own commit before its fix).
Owner: 19:19 "merge the thing as is and accept a broken dev state and then launch individual fix lanes"; 19:20 "reduce them to certain subsets or plugins and just run what has been changed". 19:15: no new known-red entries.
Changes (each with a selftest case):
1. tools/land.sh: a step red in the landing gate and red alone is rerun alone on the trunk head; red there too = an old red: the landing goes on, verdict `green:old-red:STEPS` (flakes keep `green:flake:`), and land.sh prints `OLD-RED step` for the PM. Only a step red on the lane and green on the trunk head (a new red) stops the landing. Old reds never go into tests/known-red.txt.
2. tests/cells-for.sh: core paths (crates/chora, chora-kit, chora-scene, Cargo.toml, Cargo.lock) pick the fast tier plus one smoke cell per look (xp, tiling, mc, construct: pick the shortest existing cell of each from tests/areas.toml and name the choice in the script) plus the cells of the plugins the diff touches. Harness paths (tests/merge-gate.sh, gate-lib, tools/land.sh, tests/cells-for.sh, tools/trunk-watch.sh) still pick every cell (routines 8). The full gate stays on dev heads (trunk-watch).
3. Retry gap: on try 2 and later land.sh passes cells via --cells; a known-red-* step named there is dropped as on try 1.
4. LAND_JOBS: default 5 when unset (nproc 4 boxes ran 45 % idle at --jobs 4); keep the env override.
Not yours: trunk-watch.sh (its runner lane), product code, flake fixes, known-red entries.
Read: tools/land.sh 1-60 and 290-400; tests/cells-for.sh (all, 155 lines); tests/areas.toml; tests/land-selftest.sh (its case layout); reports/gate-runs.tsv last 6 rows.
Done when: the command green; `tests/cells-for.sh` on a diff that touches only crates/chora prints at most 15 cells (paste it); land.sh lands this lane alone (harness paths: every cell) on dev; wall time of that landing in the report.
Context: stop at 150 k (push, report, message the PM).
