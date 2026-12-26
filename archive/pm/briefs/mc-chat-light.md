# mc-chat-light: the mc chat panel is never drawn light under load (rc 3; sh-126, likely sh-99, sh-101; ~0.6 %)

Model: sonnet, effort high
Red on head: sh-126 red on a122b3e23 (claude/mc-remote-r3 on dev d3efbc778): mc-remote chat-enter at 1920x1080 under 4x load, 2 of 3 runs, "no field with a send label (capture rc 0, label rc 1)" after 20 tries; the capture shows the chat panel drawn LIGHT (cream body, light "Listening" pill) instead of the dark mc look (reports/mc-remote-r3-light-panel-1920.png). 1280x800 passed.
Base: d3efbc7781cc8e70f53406d0d6c93bd0e757581f (dev); the branch starts at a122b3e23 (the mc-remote-r3 label_wait fix and its selftest, not yet on dev): land them with this fix.
Command: `for i in $(seq 4); do tests/merge-gate.sh --only mc-remote --jobs 4; echo "EXIT $i $?"; done` beside a 4-way `yes > /dev/null`; red = any EXIT line not 0 (never tail the loop; mc-remote-r3 lost REDs that way). Run it as a background task under 30 min per batch (two runs per batch).
Steps:
1. Find which part picks the light variant: the chat window (services/voice/chat: draw.rs, window.rs, host.rs) or the assistant's chat host (plugins/chora-assistant/src/chat/host.rs, glass.rs, face.rs), and when it reads the look's theme (first paint before the theme arrives, a default of light, a missed theme event under load).
2. Red first, own commit: a unit test of that part that shows the light paint when the theme arrives late (or a stand-in delay in the cell); red on the branch start.
3. Fix: the panel never paints before it knows its theme, or repaints when the theme arrives; no sleep, no gate change beyond what the red check needs. Candidate B (wpctl, crates/chora-kit/src/volume.rs:31) stays out.
4. 4 of 4 green under load; land with `LAND_JOBS=4 tools/land.sh`.
Read: reports/mc-remote-r3.md; reports/mc-remote-cause.md "Step 3"; findings/shared.md sh-99, sh-101, sh-126; the files of step 1 (grep -n "theme\|dark\|light" first).
Done when: the red check red at a122b3e23 and green after, 4 of 4 under load, landed on dev, sh-126 closed (sh-99, sh-101 after 3 full gates without them), reports/mc-chat-light.md on claude/session-log, message to the PM.
Context: stop at 150 k.
