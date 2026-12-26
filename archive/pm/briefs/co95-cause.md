# co95-cause: what steps at a fixed time of a flight (read-only; rc 11, F7; co-95; ~0.6 %)

Model: Fable, effort medium, because co-95 stayed red after three sonnet rounds and the first Fable cause (camera path) was disproved by beat0-take (rules 5; owner 12-10 12:03)
Red on head: playbook take metrics red on dev fecb3276f: RED flight tiling.in 67.57 s 39 / 67.60 s 41, tiling.out 98.10 s 32 (co-95).
Base: fecb3276f9d06bcfcb8e961966d2b34c4d30855d (dev). Read-only: no commit to chora.
Cause: reports/beat0-take.md "Open": the jumps are identical to the digit with the camera design off, on and with a wider detour, at frames 3-4 after the flight start and one frame 0.1 s before its end. So something steps at a fixed time of the flight: pane content (a resize or reflow, a new buffer, a scale change), cube or face visibility, a focus or z-order switch, or the metric itself. Check each; do not take any as given.
Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4,5` (PATH=/root/.local/bin:$PATH; about 30 min; pgrep and stop leftover headless and chromium processes of earlier takes first).
Scope: look at the recorded frames around 67.5-67.7 s and 98.0-98.2 s (frame diff per region), name what changes and where in the code it is set (file:line), say if it is product or metric, and give the smallest fix as a design of at most 30 lines with its red check. Never lower a check.
Read: reports/beat0-take.md; reports/beat0-cause.md (cause 1); demo/playbook.py (grep -n "flight_red\|fade_red"); plugins/chora-construct/src/camera.rs (grep -n "share\|detour\|glide_to"); grep -rn "tiling.in\|tiling.out" plugins/chora-construct/src.
Done when: reports/co95-cause.md on claude/session-log with the cause and the design; message the PM.
Context: stop at 150 k.
