# one-cube-r1 (DB12 one cube; playbook beats 3 and 5)

## r1

- Base 56ee05d5, head 7f314781 on claude/one-cube-r1 (pushed). Diffstat base..head: 28 files, +421 / -698 (plugins/chora-xp/src/cube.rs deleted, 327 lines).
- Commits: 9eed4290 test (red cells), 7b56a958 test (exact face ids), a5db1c93 feat(xp) one cube, 1a3043e7 test (no sleep), 3567c769 chore (lint ratchet 361 -> 357), 7f314781 test (handover step 6).

### What changed
- Finding before code: the hosted path already was "construct owns the cube". On its faces the construct grabs Ctrl+Alt+Left/Right (modes.rs TURN_KEYS) and holds the Super drag of the front face in use mode (cube/hand.rs, WM7b); xp on virtual outputs lets both go. So xp and tiling faces turn the construct's cube without a step out on head, and no new IPC method was needed (KISS: no `cube.drag`). The second cube was xp's own on a screen.
- plugins/chora-xp: cube.rs, the turn effect (Effects.turn, cube_frame, faces, fly, settle) and the desktop-icon face painter are gone. On a screen xp keeps four desktops and shows them flat: pager, turn_to, Ctrl+Alt+Left/Right, Carry, and a Super drag over a quarter of the width (left: next, right: previous). The Effects row "Desktop Cube" is gone; `effects.cube` of an older settings file is read and ignored (serde default, skip_serializing). DESKTOPS moved to taskbar.rs.
- Docs: configuration.md, cube-modes.md, architecture.md, xp.yaml comments.
- tests/xp.sh steps 11/12 and tests/gate-handover.sh step 6 now check the flat switch (they asserted xp's own cube).

### Cells (tests/gate-one-cube.sh, gate step `one-cube`)
| cell | on head 56ee05d5 | on 7f314781 |
|---|---|---|
| xp: Ctrl+Alt+Right/Left in an xp face turn the construct's cube, mode stays use, windows kept | green | green 3x + 2 gates |
| xp: Super+drag on the front face turns it, no Start menu after Super | green | green |
| xp: 20 turns, no lost window, each on an xp face | green | green |
| beat 5: Alt+Escape, Ctrl+Alt+Right, Return, click Start on the new face opens the menu | green | green |
| tiling: turn keys from a tiling face, no step out | green | green |
| screen: xp on a screen switches flat, no xp-face nodes, no cube module | RED (cube.rs) | green |

### Gate
- Run 1 (3567c769): PASS to tiling-system, then `handover` FAIL "Super and the button on the xp output turn no cube" (step 6 asserted xp's own cube: caused by this lane, fixed in 7f314781, handover alone green).
- Run 2 (7f314781): PASS red-first .. layout; `doors` FAIL: cell helper-none, tiling "missing" (known flake named in the brief; passed in run 1). Rerun of doors alone: PASS 378 s; then the steps after it with MERGE_GATE_STEPS: 40 of 40 PASS (doors .. e2e), "all steps passed; no --push, nothing is pushed", exit 0. Counts: run 2 31 PASS + 1 FAIL (doors helper-none flake), rerun 40 PASS; 71 steps green on 7f314781. `pgrep -fa 'chora --headless'` empty after.

### Still missing for the beats
- mc: chora-mc takes one `--output`, so a cube of mc faces fails to start (all faces `failed`); the mc cell is in the script but not a default cell. Needs a cube with a manager per face (mixed faces), which beats 4 and 5 also want ("turn the cube to the xp face" next to a tiling and an mc face). Next slice in plugins/chora-construct: `cube_managers` per face (Host keeps one child per manager).
- xp as the whole session (no construct): no cube, by design here; flat desktops. The playbook session must start the construct as root for beats 3-5.
- cube.list says mode `use` as soon as a step in starts; a click during the 380 ms glide is lost (the cell waits for 1:1). LOW, construct.
- Beat 3 (fly out mc -> construct) is unchanged by this lane.

```
last 20 lines of the rerun (doors .. e2e):
voice-acp  PASS    12s /tmp/merge-gate.fuYNAe/voice-acp.log
voice-events PASS     1s /tmp/merge-gate.fuYNAe/voice-events.log
launcher-mc PASS    30s /tmp/merge-gate.fuYNAe/launcher-mc.log
agent      PASS    37s /tmp/merge-gate.fuYNAe/agent.log
tiling-keys-more PASS    40s /tmp/merge-gate.fuYNAe/tiling-keys-more.log
tiling-system PASS    14s /tmp/merge-gate.fuYNAe/tiling-system.log
handover   PASS    82s /tmp/merge-gate.fuYNAe/handover.log
mc-scale   PASS    11s /tmp/merge-gate.fuYNAe/mc-scale.log
watchdog-starved PASS    50s /tmp/merge-gate.fuYNAe/watchdog-starved.log
tiling-windows PASS   171s /tmp/merge-gate.fuYNAe/tiling-windows.log
xp-run     PASS    12s /tmp/merge-gate.fuYNAe/xp-run.log
demo       PASS   190s /tmp/merge-gate.fuYNAe/demo.log
tiling-bar PASS   158s /tmp/merge-gate.fuYNAe/tiling-bar.log
tiling-theme PASS    18s /tmp/merge-gate.fuYNAe/tiling-theme.log
tiling-disc PASS    71s /tmp/merge-gate.fuYNAe/tiling-disc.log
leak       PASS   461s /tmp/merge-gate.fuYNAe/leak.log
mc-host    PASS    20s /tmp/merge-gate.fuYNAe/mc-host.log
persona-selftest PASS    89s /tmp/merge-gate.fuYNAe/persona-selftest.log
e2e        PASS   255s /tmp/merge-gate.fuYNAe/e2e.log
all steps passed; no --push, nothing is pushed
```
