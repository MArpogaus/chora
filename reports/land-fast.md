# land-fast (brief briefs/land-fast.md, base 9c3c6408b)

Command: `tests/land-selftest.sh` (plus `tests/cells-for-selftest.sh` for change 2).
Red on head: none by the brief. Each change has its red case as its own commit before its fix.

| change | red commit | fix commit |
|---|---|---|
| 1 old red (trunk-head rerun) | eb15497f0 (12 FAIL lines) | 32944c515 |
| 3 retry drops known-red from --cells | d05255ad1 (3 FAIL) | 4225be1e6 |
| 4 LAND_JOBS default 5 | 5b2c457ff (1 FAIL) | 1c0c859f1 |
| 2 core smoke cells, harness every cell | 6f36c6fc9 (10 FAIL) | cc7a03996 |

Green: `ok: land-selftest`, `cells-for-selftest: ok`, and merge-gate-tier, shard and red-first selftests.

## What it does
1. land.sh: a step red in the gate and red alone is rerun alone on the trunk head
   (`--only build,STEP` there: the lane's binary must not judge the trunk). Red there with its own
   FAIL line = old red: verdict `green:old-red:STEPS` (with flakes `green:flake:A:old-red:B`),
   `land: OLD-RED step` on stdout, landing goes on. Green there, or the build red there so the step
   did not run = new red, stops with `red:STEP`. Nothing goes into tests/known-red.txt.
   The work tree is put back on the merge commit before the push.
2. cells-for.sh: crates/chora, chora-kit, chora-scene, Cargo.toml, Cargo.lock pick the fixed five
   + xp-paperclip, tiling-empty, mc-scale, walk + the cells of the plugins touched.
   Harness paths (tests/merge-gate.sh, tests/gate-lib*, tools/land.sh, tests/cells-for.sh,
   tools/trunk-watch.sh) pick every cell. The cases that asserted "core picks all" and
   "merge-gate picks gate-lib" assert the new rule (commit names land-fast).
3. land.sh drops known-red-* from the cells of try 2 and later (and of --revert).
4. `LAND_JOBS` unset = `--jobs 5`.

## cells-for on a diff that touches only crates/chora (9 cells, limit 15)
```
$ tests/cells-for.sh --base HEAD --head <commit that changes crates/chora/src/backdrop.rs only>
pre-commit,ci-check,build,test,clippy,xp-paperclip,tiling-empty,mc-scale,walk
```

## Landing
`tools/land.sh` landed **6e26ad643** on dev (merge of claude/land-fast), exit 0.
Wall time of the landing: **8521 s** (2 h 22 min): try 1 gate 91 steps (every cell, harness paths)
green in 6152 s, trunk moved twice, try 2 (15 steps) green at 7308 s, try 3 (14 steps) green at 8518 s.
Try 1 had 7 red steps in the gate: agent, construct-extra, doors-b, e2e-2, mc-remote, screencast were
green alone (flakes, rows sh-92..sh-97); cylinder was red alone and red on the trunk head 9c3c6408b
too: `OLD-RED cylinder`, the new rule on a real landing. It is the sh-90 text (notify-card-body has
no box), fixed on dev 2e887ae47: try 3 ran cylinder green.

## Open points
- tests/areas.toml, named in the brief, no longer exists (cells-for.sh holds the map). The smoke
  cells come from step times in reports/gate-runs of 12-09 and the cell scripts: xp-paperclip 6 s,
  tiling-empty 16 s, mc-scale 10 s, walk 4 s. xp-chat-idle (4 s) and mc-morning (2 s) are shorter
  but are a chat-header check and a plain-file collector, no session of the look; named in cells-for.sh.
- The trunk-head check costs one `--only build,STEP` run on the trunk head (cargo rebuild of the
  changed crates in the same work tree, a few minutes) per landing with an alone-red step.
- The commit hooks cap subjects at 68 and body lines at 72 characters and refuse inline comments in
  added lines: the explanations are in the script headers.
- A try-2/3 landing still runs cells such as `cylinder` that are old reds; the old-red rule covers them.
- trunk-watch.sh, product code, flake fixes, known-red entries: untouched.
