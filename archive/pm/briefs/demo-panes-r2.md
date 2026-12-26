# demo-panes-r2: the mc pane never jumps at the fly-out, then land demo-panes (rc 11, F7; dj3b-1, dj3b-2 MAJOR; ~0.4 %)

Model: sonnet, effort high
Red on head: dj3b-1 red on 556812a8 (claude/demo-panes: pane_red beat 3, 24.70 s: construct-manager-mc moves by 129 px in one frame on the Alt+Escape fly-out of the flown mc; also on the base d3efbc77; reports/demo-panes.md "Still red" 1)
Base: d3efbc7781cc8e70f53406d0d6c93bd0e757581f (dev); your branch claude/demo-panes already holds ea536424 (red check) and 556812a8 (fade-in, tweened re-lay): keep both, add on top.
Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3` to find and prove the fix (the 24.70 s line), then the full take `BIN=target/debug python3 demo/playbook.py`; red = any pane_red line or any RED line.
Known take flake: beat 0/4 video checks (static, pop, blend) RED alone (lane take-flake attributes it): rerun the full take once and report both; do not change those checks.
Steps:
1. A unit test in plugins/chora-construct that the first frame of fly_out keeps the flown pane's box (red first, own commit).
2. Fix the first frame of fly_out (suspects: camera.rs ~824 glide from `self.pose`, `unsnap`, `regrab`, `frame`; or a lift of the manager pane): the pane moves only by the eased glide.
3. Full take green (8 checks + pane_red), then `LAND_JOBS=4 tools/land.sh`; close dj3b-1, dj3b-2 in findings/demo.md with the take frame.
Out of scope: fade-out of a removed pane, the probe speed, dj3b-8, dj3b-16 (backlog lines in your report).
Read: reports/demo-panes.md; plugins/chora-construct/src/camera.rs (fly_out, about lines 780-880); plugins/chora-construct/src/cube/aside.rs (relay, settled).
Done when: the unit test red before and green after, the full take with no RED beyond the known flake, landed on dev, rows closed, reports/demo-panes-r2.md on claude/session-log, message to the PM.
Context: stop at 150 k.
