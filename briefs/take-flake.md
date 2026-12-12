# take-flake: are the beat 0/4 video REDs a regression of d3efbc77 or a take flake? (rc 11, F7; ~0.6 %)

Model: sonnet, effort medium
Red on head: unproven (xp66-fix lane: beat 0/4 video checks static, pop, blend RED in 5 of 7 takes on its branch; its one base take was clean; reports/xp66-fix.md)
Base: d3efbc7781cc8e70f53406d0d6c93bd0e757581f (dev, full-green 12-11 17:20)
Command: the full take `BIN=target/debug python3 demo/playbook.py`, one take at a time (never two at once, never `--beats N` alone); red = any RED line.
Steps:
1. Build once per sha (cargo build --workspace). Run 3 takes on 076f9684a35b7129ffcbae63812a091d141f5edf and 3 on d3efbc7781cc8e70f53406d0d6c93bd0e757581f, alternating, one at a time, nothing else running. Record per take: PASS count, each RED line, wall time, load average.
2. Both clean (0 RED in 6): close it as a load flake of the xp66-fix box (two takes at once there); a flake row in findings/shared.md; done.
3. Red only on d3efbc7781cc8e70f53406d0d6c93bd0e757581f: name the cause in cascade.rs or the xp66-fix commits (git diff 076f9684..d3efbc7781cc8e70f53406d0d6c93bd0e757581f), red first, fix, land with tools/land.sh.
4. Red on both: a flake row with the RED lines and the frames; name the suspect (timing, encoder, load) in the report; no check changes.
Read: reports/xp66-fix.md; reports/demo-take-r1.md; demo/playbook.py (the static, pop, blend checks); demo/playbook.yaml beats 0 and 4.
Done when: 6 takes recorded in reports/take-flake.md on claude/session-log with the verdict of step 2, 3 or 4; for step 3 landed on dev; message to the PM.
Context: stop at 150 k.
