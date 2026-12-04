# xp-drop

## r1

xp-50 MAJOR (swarm-7 N1, murat/021): a window dragged onto the taskbar is lost. Lane xp-drop-r1.

- base: 670e79d0 (session head); branch claude/xp-drop-r1.
- red sha: e5f413c7a (cell, held drag on the taskbar red); the cell was sharpened at e7aa02287 to the edge drop of swarm-7 (red on the base binary: "1: the window dropped on the top edge of the taskbar has its title bar under it: title '112 762 208 25' taskbar at y=770").
- fix sha: 185232f22 (338a74946 first form, 185232f22 drops the new lint allow the ratchet counted). Head: e7aa02287.
- cell: tests/gate-xp-drop.sh, merge-gate step `xp-drop`. It drops a title bar with ctl pointer moves on the top edge and on the middle of the taskbar, asserts the window is mapped and the whole title bar lies above the taskbar (held and released), and that the task button minimizes and restores it inside the work area. Red on the base, green 3x on the head (plus once in the gate).
- Cause: wm/pointer.rs `dragged` floored the window only at the top. A release with the frame top still above the taskbar top (pos y 746..769) is not "apart" for `dropped_on`, so the window stayed with its title bar under the taskbar and only a sliver showed (murat's shot 021). A release with the frame wholly below the work area was already pulled up by `dropped_on`.
- Fix (plugins/chora-xp): `dragged` holds the title bar above the taskbar of the output that shows most of the frame (`above_taskbar`); `released` and `activate` (the task button and Alt+Tab) put a title bar out of reach back (`keep_title`, `reachable`, which `dropped_at` now shares: at least 64 px of the title bar in x, the title bar above the bottom edge of the work area in y). No new setting. Unit tests: `a_title_bar_out_of_reach_comes_back_above_the_taskbar`, `a_title_bar_dropped_on_the_taskbar_stays_above_it` (held, dropped, and the task button of a window at y 5000); the crate's 376 tests are green, clippy clean.
- Captures: media/2026-12-04/xp-drop-r1/before-670e79d0.png (title bar at y 762, behind the taskbar: the lost window of N1) and after-185232f2.png (title bar at y 745, whole above the taskbar).
- Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on 185232f22: first run stopped red at `cube` (sh-56, "FAIL: co-81a: Alt+Escape did not stand back", cube.log:76, not caused here); `--only cube` alone PASS (201 s); then every step after it (pull .. e2e, 36 steps, with xp-drop and xp-run) PASS in a second run. The steps before cube passed in the first run (red-first .. tiling-audit, doors, 34 PASS). The head e7aa02287 differs from 185232f22 only in tests/gate-xp-drop.sh: red-first, identity, ratchets, pre-commit, selftests, xp-drop and xp-run PASS on it. No single run ended EXIT 0; it is a gate in parts.

Last 20 lines of the second run (cube alone before it):

```
voice-events PASS     2s /tmp/merge-gate.H3j6hq/voice-events.log
launcher-mc PASS    43s /tmp/merge-gate.H3j6hq/launcher-mc.log
agent      PASS    41s /tmp/merge-gate.H3j6hq/agent.log
tiling-keys-more PASS    43s /tmp/merge-gate.H3j6hq/tiling-keys-more.log
tiling-system PASS    16s /tmp/merge-gate.H3j6hq/tiling-system.log
handover   PASS   114s /tmp/merge-gate.H3j6hq/handover.log
mc-scale   PASS    16s /tmp/merge-gate.H3j6hq/mc-scale.log
tiling-windows PASS   209s /tmp/merge-gate.H3j6hq/tiling-windows.log
watchdog-starved PASS    53s /tmp/merge-gate.H3j6hq/watchdog-starved.log
xp-run     PASS    15s /tmp/merge-gate.H3j6hq/xp-run.log
xp-drop    PASS     5s /tmp/merge-gate.H3j6hq/xp-drop.log
demo       PASS   276s /tmp/merge-gate.H3j6hq/demo.log
leak       PASS   491s /tmp/merge-gate.H3j6hq/leak.log
tiling-theme PASS    18s /tmp/merge-gate.H3j6hq/tiling-theme.log
tiling-bar PASS   197s /tmp/merge-gate.H3j6hq/tiling-bar.log
mc-host    PASS    25s /tmp/merge-gate.H3j6hq/mc-host.log
tiling-disc PASS    73s /tmp/merge-gate.H3j6hq/tiling-disc.log
persona-selftest PASS   109s /tmp/merge-gate.H3j6hq/persona-selftest.log
e2e        PASS   298s /tmp/merge-gate.H3j6hq/e2e.log
partial run: nothing is pushed
```
