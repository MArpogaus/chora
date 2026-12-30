# Area rest: what chora does while nobody does anything

Measured by the session `performance` (release build, 1920x1200, software rendering). In this order, a commit each:

1. **xp draws 55 frames a second for ever once three or more windows overlap** (3 of 3 sessions; `foot` three times, hands off, `choractl render-stats` twice, 2 s apart: compare damaged_frames;
   1 or 2 windows: about 1/s). A construct cube with 10 windows seems to have it too. Cause: `Rectangle::subtract_rects_many_in_place` of Smithay (cf43a02, src/utils/geometry.rs:1436) does
   `swap_remove`, pushes the pieces at the end and stops after `items` checks, so an original rect may never be looked at; the damage tracker (renderer/damage/mod.rs:659) then finds
   damage in every frame. No fork: hand the tracker opaque regions that do not overlap (in a copy of the algorithm that leaves 0 for 1 to 12 windows), or another small way on our side. The
   cost for 50 windows stays small; no pixel changes; a covered window that becomes free is drawn at once. Red: three opaque toplevels 200x200 at (532,444), (502,414), (472,384), front first:
   after `render_all` settled the next frame has no damage. `swarm/render` works in render.rs too: a file of your own, a small hunk there.
2. **The bar of tiling starts 22 processes a second at rest** (40 with two screens) and draws 3 frames a second; the limit for a look at rest is 5 % (RULES 4). flavors/tiling/waybar/config.jsonc:
   tag1-9 and layout every 5 s, looks and helper every 2 s, volume every 1 s, each a shell with choractl, jq or awk; waybar.sh asks for the outputs every 2 s. Tags, layout and helper already
   get a signal at each change: their poll becomes a safety net of 30 s or more. The volume needs a source of events (`pactl subscribe` or `pw-mon`, only with what the package already
   brings), else 5 s and at once after a key, wheel or slider of ours. One script for all nine tags. After a missed signal the bar is right within the safety net. The gates
   tiling-bar* stay green. A new gate counts new processes and damaged frames in 10 s at rest. `spent` in tests/live-check.py also counts ended children.
3. **tiling asks busctl and gsettings every 5 s** while dark mode is unset (main.rs:626) and sends `look.theme` each time (overlay.rs:57): ask by an event or rarely, send only a change.
4. **The watchdog on a busy machine.** tests/gate-watchdog-starved.sh failed once in the CI (commit 7a7f066ca, once in about 58 runs): "frames are slow; the watchdog blames a client
   client=mc load=9055" in the starved run. crates/chora/src/safety.rs takes from a frame the longest wait of one thread (`max`), but a frame of llvmpipe waits for several threads one after
   the other; and on a virtual machine the time that the host takes (steal) counts as work. Measure which it is, then repair the watchdog, not the gate: nobody may lose their look because the
   machine is busy, and a look that costs too much is still blamed. Red with made-up waits.
5. Small, only if the repair is small: mesh/passes.rs:225 formats all uniforms as text to hash them.
