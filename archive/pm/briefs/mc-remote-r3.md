# mc-remote-r3: the chat-enter wait counts tries, not seconds, and a red says why (rc 3; sh-99, sh-101, sh-107, sh-115; ~0.5 %)

Model: sonnet, effort medium
Red on head: mc-remote chat-enter "no field with a send label" red in landing gates (sh-99, sh-101) and full gates on a2c8d673, d7b66231 (sh-107, sh-115); green alone every time.
Cause: reports/mc-remote-cause.md
Base: d3efbc7781cc8e70f53406d0d6c93bd0e757581f (dev)
Command: the red check of step 1 (a label_box stand-in that sleeps 11 s must still get 3 tries at tests/gate-mc-remote.sh:428 and :449); then `for i in $(seq 4); do tests/merge-gate.sh --only mc-remote --jobs 4 || echo RED $i; done` beside a 4-way `yes > /dev/null`.
Steps:
1. Red first, own commit: the slow-label check; red on the base (the 20 s deadline of until_ok, tests/gate-lib.sh:236, gives 1-2 tries at load).
2. Fix: count rounds, not seconds, at :428 and :449 (a helper in gate-lib.sh only if until_ok has a round form already; else local); the FAIL line names the capture rc and the label rc (report Step 3 A, fix line 2). No other cell changes.
3. Candidate B (wpctl kill, crates/chora-kit/src/volume.rs:31) is out of scope: note it only.
4. 4 of 4 green under load; land with `LAND_JOBS=4 tools/land.sh`.
Read: reports/mc-remote-cause.md; tests/gate-mc-remote.sh:400-455; tests/gate-lib.sh:225-245.
Done when: the red check green and landed on dev, sh-99 and sh-101 noted (closed only after 3 full gates without them), reports/mc-remote-r3.md on claude/session-log, message to the PM.
Context: stop at 150 k.
