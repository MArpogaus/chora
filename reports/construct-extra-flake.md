# construct-extra-flake: not red on base d7b662316

Command: `for i in $(seq 6); do tests/merge-gate.sh --only construct-extra --jobs 4 || echo RED $i; done`,
with a 4-way `yes > /dev/null` beside it (4 cores).

Result: 6 of 6 PASS, no RED line (938, 938, 941, 937, 938, 941 s). Per lane rule 2: "not red", stopped.

Notes for the next round:
- The "Connection reset by peer" lines from foot (wayland.c) also show in green runs, between K1 and mcpane
  (teardown noise). They are not a signal. sh-93 quotes one from fuzzel, so its real failing line is unknown.
- The reds (sh-106, sh-112) came after 112 s in a full gate, i.e. in K1 or mcpane. No log of a red was kept.
- Suspect, not shown: fixed `ctl wait --timeout 10` / `sleep 2` steps in gate-construct-mcpane.sh and
  gate-construct-k1.sh, tight when the full gate runs several cells at --jobs 4.
- Direct gate runs queue on /tmp/chora-gate.lock, so a heavier-load pin needs the gate wrapper.
- Rows sh-93, sh-106, sh-112 left open.
