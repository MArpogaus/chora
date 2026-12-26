# beat0-blend: playbook blend allowances never apply (take-metrics cause 4; ~0.4 %)

Model: sonnet, effort medium
Red on head: beat0-blend red on dev 6eb05ea9d (take-metrics, 3 takes): RED blend 154.33-154.37, 154.60-155.10 (beat 7), 158.80-158.83 (beat 8), 175.07-175.20 s (beat 9); BLEND_ALLOWED (demo/playbook.py:1821) has geometry.in/out but no step of demo/playbook.yaml sets those marks.
Base: 182ea5eaf5a07b876125898d81619793a9d57f8f (dev)
Command: `BIN=target/debug python3 demo/playbook.py --beats 7,8,9` (if those beats need the state of earlier beats, the full run); green = no `RED blend` line.
Steps:
1. Red first: a check (in demo/playbook.py's own selftest, or a small test next to it) that every BLEND_ALLOWED key is set by a `mark:` of some step in playbook.yaml. Commit it red.
2. Fix: `mark: geometry.in` on stage "Lay the faces on a cylinder" (yaml:428), `mark: geometry.out` on the stage with geometry.despawn (yaml:491). The facts spawn (beat 8, yaml:446, ~5 s after geometry.in) is the same kind of designed fade: give it its own mark with the same 4.0 s allowance as geometry.in (PM decision 12-10 18:4x). Never raise an existing allowance or limit.
3. Land: `LAND_JOBS=4 tools/land.sh`.
Read: reports/take-metrics.md cause 4 (lines 18-19); demo/playbook.py 1815-1840 and 1980-1995; demo/playbook.yaml 220-235, 425-495.
Done when: the command green, landed on dev, reports/beat0-blend.md on claude/session-log, message to the PM.
Context: stop at 100 k (push, report, message the PM).
