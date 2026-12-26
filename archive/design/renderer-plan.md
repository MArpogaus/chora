# Renderer plan (opus judge 12-08, accepted by the owner in advance 12-08)

Owner: "We want a stable foundation. Not a hacky mess". This amends scope Q14.
Verdict: the core renderer is clean (one draw path, `render.rs:330` `screen_elements`, for tty, winit, offscreen and capture; no look code in the core; D75 space built).
Four hacks sit around it; Q14 as written did not fix them. PM spot-checked three on dc683431.

## Hacks (with anchors)
1. Two transactions that can tear (dj2-3): the wm hides, the construct creates planes in two `scene.apply` calls; covered by timers `LAND` 120 ms, `ANSWER` 400 ms, `AGAIN` 500 ms (plugins/chora-construct/src/float.rs:29-33, checked).
2. D22 broken: one global transaction queue (transaction.rs:273-285, test :899); one slow client stalls all looks up to 150 ms.
3. Polling: idle re-render each refresh (backend/tty.rs:769 `schedule(frame_duration)`, checked; winit.rs:182); plugin 16 ms timers (construct main.rs:180, xp main.rs:54, tiling main.rs:676).
4. GPU stall per virtual output per frame only for the watchdog (offscreen.rs:616 `result.sync.wait()`, checked).

## Build order (replaces Q14's list)
| # | Build | Size | Proof |
|---|---|---|---|
| 0 | Perf gate harness: per look 60 s idle CPU (chora + all plugins, /proc ticks); 60 s scripted motion, presentation intervals p99 | S/M | baseline on the ZBook decides the rest |
| 1 | Event-driven redraw (apply, commit, cursor, animation mark outputs dirty) | M | 0 renders and 0 draw-list builds in 10 s idle; idle CPU < 5 % per look |
| 2 | One frame clock: per-output frame event with predicted presentation time, core and plugins (D28) | M | even content step per frame at 60 and 120 Hz |
| 3 | Multi-client atomic transactions; delete LAND/ANSWER/AGAIN | M | dj2-3 cell: per-frame capture through lift and land, every window in every frame |
| 4 | D22: queues per surface set | S/M | 150 ms delay stalls no other client; replace test transaction.rs:899 |
| 5 | Remove the virtual-output GPU stall | S | four xp faces at p99 on the ZBook |
| 6 | Mirror/extend as camera settings on real outputs (D20), not virtual outputs | S/M | two headless outputs: mirror identical pixels, extend different regions |
| 7 | Render bugs #34-#79, each with a red check first | S each | one cell per issue |
| - | Render thread, direct scanout, private protocol, integer handles | - | only if step 0 fails after 1-5 |

Gate definition (PM decision, KISS): 5 % = one core's share summed over chora and all plugin processes; D75 gate-9 checks join the perf gate.
Output textures of real outputs: only for portals (D70), not for monitors.

## Effect on the demo (PM)
- dj2-3 is not fixed in the construct with another timer: it waits for step 3 (core), which fix5-construct does not touch.
- Steps 0-5 are core lanes after the demo train (rules.md 5: one area each); step 3 first if dj2-3 shows in the 720p take.
- Not verified by the judge: render bugs, ZBook refresh rate, scanout on hardware, any measured numbers.
