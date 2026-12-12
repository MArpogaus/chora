# mc-remote-r3: tries instead of seconds, built; 4 of 4 under load NOT met, not landed

Branch claude/mc-remote-r3 (pushed): 10a590ac7 red check, a122b3e23 fix, base d3efbc778.

## Red (base)
`tests/gate-lib-selftest.sh`: "FAIL: gate-mc-remote.sh has no label_wait ..." and the two `until_ok 'label_box` lines (:428, :454) listed. The stand-in label_box (sleeps 11 s, answers at the third try) gets 2 tries from until_ok's 20 s deadline.
## Green
Same selftest after the fix: `ok: gate-lib-selftest` (label_wait: 3 tries).
Fix: `label_wait` (gate-mc-remote.sh) 20 tries at both waits; label_box sets `label_capture_rc`/`label_rc`; FAIL lines say `(capture rc N, label rc N)`. Candidate B (wpctl kill after 2 s, volume.rs:31): not touched.

## Loaded run: NOT green
`4x yes` plus `merge-gate.sh --only mc-remote --jobs 4`, loop killed by the 30 min background limit after 3 runs seen; two reds, both
`chat-enter at 1920x1080: no field with a send label in the capture (capture rc 0, label rc 1)` after 20 tries (so not the try count).
Kept capture reports/mc-remote-r3-light-panel-1920.png (typed.png of the red): the chat panel is drawn LIGHT (cream body, light "Listening" pill) at 1920x1080 instead of the dark look, with "first line" typed; chat-ink `hairline` finds no field on it, so label rc 1 on every try. Looks like a product/theme state (chat host panel unthemed or a stuck light variant at 1920 under load), not a slow capture. 1280x800 passed both times.

## Open
- Not landed (brief needs 4 of 4). The fix is right but only turns the 2-try red into the next one; sh-99/sh-101 stay open.
- Next: find why the chat panel is light at 1920x1080 under load (chat-host.py / panel theme on first paint), or make chat_ink accept it only if that is a legitimate look (it is not: the mc look is dark).
- Run 1 output lost the third and fourth result (tail -n 2 hid RED).
