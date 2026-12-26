# mc-remote-cause: why mc-remote fails only inside the full gate (rc 3; sh-99, sh-101, sh-107, sh-115; read-only; ~0.8 %)

Model: Fable, effort medium, because one fix lane (mc-remote-flake 12-11) found no cause: 8 of 8 green under load, and the red needs the whole gate in view (what the neighbour cells share), not one script
Red on head: mc-remote red in the full gate on dev a2c8d673 (sh-107, red after 61 s, green alone 155 s) and d7b66231 (sh-115, red after 56 s, green alone 166 s); "chat-enter: no field with a send label in the capture" in landing gates (sh-99, sh-101); green alone every time.
Base: d3efbc7781cc8e70f53406d0d6c93bd0e757581f (dev)
Command: read-only. Optional proof, at most twice: `tests/merge-gate.sh --only mc-remote,<the suspect neighbour cells> --jobs 4`.
Steps:
1. The red comes at about 60 s instead of 155 s: find which step that is (the step order of tests/merge-gate.sh "mc-remote" and its script) and what it needs from the outside (sockets, ports, XDG_RUNTIME_DIR, WAYLAND_DISPLAY, the voice or assistant services, /tmp paths, fixed names, the capture tool).
2. List every other cell of the full gate that uses the same resource at the same time under --jobs 4 (tests/merge-gate.sh, tests/gate-lib*, tests/cells-for.sh).
3. Name the cause in one sentence with file:line on both sides, and a red check that proves it (a two-cell run, or a unit test of the shared name). If you prove it with the optional command, say how often it went red.
Read: findings/shared.md rows sh-99, sh-101, sh-103, sh-107, sh-115; reports/mc-remote-flake.md; tests/merge-gate.sh (grep -n "mc-remote"); tests/gate-lib* (grep -n "XDG_RUNTIME_DIR\|WAYLAND_DISPLAY\|mktemp\|port").
Done when: reports/mc-remote-cause.md on claude/session-log with the cause, file:line, the red check to write and the fix in at most 10 lines; no product or harness commit; message to the PM.
Context: stop at 150 k.
