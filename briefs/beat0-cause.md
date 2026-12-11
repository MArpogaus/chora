# beat0-cause: why the first frames of a motion are missing from the take (read-only; rc 11, F7; co-95, take-metrics causes 2, 3; ~0.6 %)

Model: Fable, effort medium, because beat 4 flight stayed red after two sonnet fix rounds (rules 5) and the owner asks for Fable on blockers we cannot solve (12-10 12:03)
Red on head: playbook take metrics red on dev 93652763c: RED flight tiling.in 67.47/67.50 s jumps 37/39, tiling.out 97.47/97.50 s jumps 38/40 (co-95); RED pop beat 3 24.70 s 65 in one frame; RED pop beat 5 130.27 s 60 in one frame.
Base: 93652763cb3e43e843bd84b30cdcd16933a8b80e (dev). Read-only: no commit to chora.
Cause: reports/beat0-flight-r2.md "Open" (the builder's hypothesis: the first ~0.4 s of each glide is not in the recorded frames: the call or key cue vs the held clock of the take). Check it, do not take it as given. PM question: are the two pops (cube.open cut at beat 3, Notepad at full size at beat 5) the same cause (motion starts on the wall clock while the take clock is held, so the start is never recorded), or a missing transition in the product?
Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4,5` (PATH=/root/.local/bin:$PATH; about 30 min; stop leftover chromium on target/demo-browser first).
Scope: one cause per red line with file:line and the frame numbers; for each: harness (recorder or clock) or product (no transition); the smallest fix as a design of at most 30 lines and the red check for it; which red lines one fix clears. Never lower a check.
Read: reports/beat0-flight-r2.md; reports/take-metrics.md (causes 2, 3); demo/playbook.py (grep -n "flight_red\|pop\|hold\|fps\|frame"); the recorder it calls; plugins/chora-construct fly (grep -rn "FLY_MS" plugins/chora-construct/src).
Done when: reports/beat0-cause.md on claude/session-log with the causes and the design; message the PM.
Context: stop at 150 k.
