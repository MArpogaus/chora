# demo-panes: construct panes never vanish or re-lay in one frame (rc 11, F7; dj3b-1, dj3b-2 MAJOR; ~0.5 %)

Model: sonnet, effort high
Red on head: dj3b-1 red on d7b662316 (take r1 153.43 s f4603 and 175.10 s f5253: mc, browser and tiling panes go in one frame as the cylinder is built, label pills stay as orphans, the camera jumps); dj3b-2 (34.33 s f1030-f1031 and 40.97 s f1229: spawning or dropping a pane re-lays the whole row in one frame).
Base: d3efbc7781cc8e70f53406d0d6c93bd0e757581f (dev, full-green 12-11 17:20)
Command: the red check you add (step 1), then the full take `BIN=target/debug python3 demo/playbook.py` (never `--beats N` alone for later beats); red = the new check red or any RED line.
Known take flake: beat 0/4 video checks (static, pop, blend) went RED in 5 of 7 takes on the xp66-fix lane (lane take-flake attributes it). A RED only there: rerun the take once and report both; do not change those checks.
Steps:
1. Red first, own commit: extend the playbook pop check (the one beat0-take made green) to pane removal and re-lay: a pane box may not vanish, appear at full size or move more than a small step between two captured frames without a fade or a tween; label pills go with their pane. Red on the base at beats 3 and 7.
2. Fix in plugins/chora-construct (cube/lay.rs placement, panes.rs, scene.rs): tween re-lays (about 250 ms, eased), fade panes out and in, pills follow. dj3b-8 (washed-out unfocused panes) and dj3b-16 (light pills in dark mode) only if the same code; else leave them.
Read: reports/demo-judge.md "## r3b" rows dj3b-1, dj3b-2 and "## r3a" rows dj3a-10, dj3a-11; plugins/chora-construct/src/cube/lay.rs, panes.rs, scene.rs (the functions the red names); media/demo-judge-r3b/ frames of dj3b-1, dj3b-2.
Done when: the new check red on the base and green after, the full take 9 PASS, landed on dev, the rows closed in findings/demo.md with the take frame, reports/<lane>.md on claude/session-log, message to the PM.
Context: stop at 150 k.
