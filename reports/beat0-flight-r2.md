# beat0-flight-r2 (I3 of the fly-out, pane.fly time; round 2 of beat0-flight)

Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4`. Base 5fc41d7f6 (dev), round 1 (06ab6c398) merged first.

## Red
Base: not run to the end (the first run hit my 580 s timeout; it left a headless chora and chrome, which I stopped by pid). Red lines of round 1 on the same code: `RED act 23 ... I3: the core focuses construct-look of construct, no look says it holds the focus`, `RED flight: tiling.in: ... 0.40 s, the fade wants 0.65 s`, `RED flight: tiling.out: 97.47 s / 97.50 s: ... jumps by 38 / 40`.
Unit reds: `the_fly_out_of_a_manager_pane_leaves_the_focus_with_the_look` (holder null), `pane_fly_takes_the_time_of_the_flight_and_keeps_the_default_without`, `test_the_move_into_tiling_and_back_is_a_flight_through_the_space` (the step asks `ms: 700`).

## Commits (claude/beat0-flight-r2, landed as 93652763c)
1. merge of origin/claude/beat0-flight (4 commits of round 1, kept)
2. e1e51d69b test (red, I3) / c26757cc4 fix: `unsnap(_, true)` hands the keys to the look node, and `core_focus` of a window of another client (the manager's window that had it in the pane) is dropped, so `focus_value` says `holder: construct`. An own window keeps its `core_focus` (the hint bar reads it).
3. 9ad723a06 test (red) / 2c528d9f2 feat: `pane.fly` takes `ms` (optional, default `FLY_MS`); beat 4 asks `ms: 700`; docs/configuration.md row.

## Green (run 3 of the full command, after the commits)
```
RED pop: beat 3, 24.67 s: the picture changes by 57 in one frame, a pop      (beat 3, other lane)
RED flight: tiling.in: 67.47 s: the picture jumps by 37 ... / 67.50 s: ... 39
RED flight: tiling.out: 97.47 s: ... 38 / 97.50 s: ... 40
RED pace: the take is 100 s                                                   (other lane)
```
No `RED act` line (I3 gone), no `RED static`, no "wants 0.65 s" line any more. Landed: `LAND_JOBS=4 tools/land.sh`, 55 steps, 3537 s, 93652763c on dev; mc-remote flaked once (sh-101, green alone).

## Open: step 3 (not found in 30 min), finding co-95
The jump is not the unsnap at the start: a manager pane is never hidden, `unsnap` only sets LOOK visible (already visible). Marks are 67.3 s and 97.23 s; the frames show 5 still frames, then the glide runs in ~8 (fly-in, 700 ms) and ~18 (fly-out, 900 ms smooth) frames: the first ~0.4 s of each glide is not in the recorded frames, so the picture steps by 37-40 in the frames that are. With the 380 ms fly-in all of it fell before the first frame (that is why round 1 saw no jump on `tiling.in`, only 0.40 s); the 700 ms of step 2 now shows the jump on `tiling.in` too: same cause. Next: read `Quick.call` / `key` cue and the `--hold` clock (`chora_kit::clock::set`, `hold_clock` in playbook.py:879): the glide's `start: clock::now()` is taken when the construct handles the cue, and the recorder steps the clock before it. A `wait` before the first frame, or the construct taking the time of the first step, are the candidates. The check was not lowered.
Also: `chromium-browser` window of act 9 needs no stale chrome from an earlier run on `target/demo-browser` (my first full run failed beat 3 until I stopped the leftover processes).
