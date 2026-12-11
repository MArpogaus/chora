# demo-tilein: tiling tiles grow in, no pop, ghost or stretched snapshot (rc 11, F7; dj3a-6 MAJOR, dj3b-9, dm-23, dj2-15, dj1-6; ~0.5 %)

Model: sonnet, effort high
Red on head: dj3a-6 red on d7b662316 (take r1 beat 4, 70.03 s f2101, 72.37 s f2180, 75.37-75.6 s f2261-f2268: tiles pop in at part size in one frame; the chora tile shows a stretched snapshot with a double image when the editor opens).
Base: 076f9684a35b7129ffcbae63812a091d141f5edf (dev)
Command: the red check you add (step 1), then the full take `BIN=target/debug python3 demo/playbook.py` (never `--beats N` alone for later beats); red = the new check red or any RED line.
Steps:
1. Red first, own commit: a check at the beat 4 tile-ins (playbook capture or a chora-tiling unit test of the open animation) that a new tile grows from its start rect over frames and never shows a stretched or doubled snapshot. Red on the base.
2. Fix in plugins/chora-tiling (snapshots.rs, layout.rs, the open animation): Hyprland-class open (grow and fade, eased), the snapshot never stretched, released when the live buffer arrives.
Read: reports/demo-judge.md "## r3a" row dj3a-6 and "## r3b" row dj3b-9; findings/demo.md rows dm-23, dj2-15, dj1-6; plugins/chora-tiling/src/snapshots.rs, layout.rs; media/demo-judge-r3a/ frame of dj3a-6.
Done when: the new check red on the base and green after, the full take 9 PASS, landed on dev, the rows closed in findings/demo.md with the take frame, reports/<lane>.md on claude/session-log, message to the PM.
Context: stop at 150 k.
