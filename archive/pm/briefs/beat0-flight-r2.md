# beat0-flight-r2: beat 4 fly-out focus (I3) and tiling flight timing (round 2 of beat0-flight; ~0.8 %)

Model: sonnet, effort high
Red on head: beat0-flight red on dev 5fc41d7f6 (beat 4 RED static / flight, reports/take-metrics.md); round 1 (origin/claude/beat0-flight 06ab6c398, not landed) fixed the click and the fly-out, which shows RED act 23 I3 (core focuses construct-look, no look holds the focus) and blocks its landing.
Base: 5fc41d7f6c1a3113ffe43292fa52f0af38b42831 (dev)
Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4`; green = no `RED static`, no `RED flight`, no `RED act` line (beat-3 pop and pace are other lanes'; ignore).
Steps:
0. `git merge --no-ff origin/claude/beat0-flight` (round 1's 4 commits; keep them).
1. I3 (blocks landing): after the fly-out from a manager pane the focus holder is lost. Red unit test first (construct: fly in to a manager pane, fly out, a look holds the focus), then the fix (reports/beat0-flight.md names unsnap(None, true) and focus_value for a manager Flown).
2. tiling.in 0.40 s vs 0.65 s: PM decision 12-10 21:3x: `pane.fly` takes an optional duration (ms); default FLY_MS unchanged; beat 4 asks for the 0.65 s the check wants. Never lower the check.
3. tiling.out jumps 38-40 in one frame at the fly-out start: red check is the take line; smallest fix of the first frame (like dj1-3, the unsnap at the start). If not found in 30 min: report it open, land 1-2.
4. Land: `LAND_JOBS=4 tools/land.sh`.
Read: reports/beat0-flight.md (all); plugins/chora-construct reach_tests.rs (the round-1 test, as a template); demo/playbook.yaml beat 4 (220-290).
Done when: the command green (or step 3 reported open), landed on dev, reports/beat0-flight-r2.md on claude/session-log, message to the PM.
Context: stop at 150 k (push, report, message the PM).
