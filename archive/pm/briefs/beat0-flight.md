# beat0-flight: beat 4 click on the tiling pane never reaches construct (take-metrics cause 1; ~1.0 %)

Model: sonnet, effort high
Red on head: beat0-flight red on dev 6eb05ea9d (take-metrics, 3 takes): RED static 74.4-101.7 s (4 lines) and RED flight tiling.in 67.3 s (0.03 s, wants 0.65), tiling.out 98.9 s (0.00 s); a temporary log in Construct::event showed no PointerPressed for the click on construct-manager-tiling.
Base: 182ea5eaf5a07b876125898d81619793a9d57f8f (dev)
Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4` (about 25 min); green = no `RED static` and no `RED flight` line. (The beat-3 pop at 24.70 s is another lane's; ignore it.)
Steps:
1. Find where the click goes: print `pane_rect("tiling")` and the output size in that step; hit-test the node at the click point. Likely: pane centre at or past the right edge, or another node takes the press.
2. Red first: beat 4 asserts only state, none that construct entered the pane. Add that assert (or a unit test of the real cause) and commit it red.
3. Smallest fix of the cause (product or playbook targeting, whichever is wrong; a pane the user can see must take a click on it). Never loosen a limit.
4. Land: `LAND_JOBS=4 tools/land.sh`.
Read: reports/take-metrics.md cause 1 (lines 15-16); demo/playbook.py 965-1000 and 1325-1345; demo/playbook.yaml 220-290.
Done when: the command green, landed on dev, reports/beat0-flight.md on claude/session-log, message to the PM.
Context: stop at 150 k (push, report, message the PM).
