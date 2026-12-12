# demo-cards (lane report)

Status: green on `claude/demo-cards` (head fecabe3be), NOT landed on dev.

## Command
`BIN=target/debug python3 demo/playbook.py` (full take), plus
`cargo test -p chora-voice -p chora-kit`, `python3 -I tests/test_playbook.py`.

## Red on base (d3efbc778)
- `cargo test -p chora-voice the_detail_of_a_method` FAILED:
  left `construct.cube.open {"faces":4}`.
- `cargo test -p chora-kit the_task_of_a_helper` FAILED (raw method call).
- Take, act 26: `a card says 'screencast.start', a dotted method name`
  (helper chat), beat 5 FAIL, 8 PASS 1 FAIL.
- The question cards (cube, browser) were not flagged in that take: the
  first check read no card. Fixed in b41bd1f28 (an answer that read no
  card is red). So red on base is shown by act 26 and the two unit tests,
  not by a question card in a take.

## Green
- Take: `playbook: 9 PASS, 0 FAIL, 0 PENDING`, all `{cards: plain}` PASS.
  No beat 0/4 video flake in either take.
- 753 Rust tests pass; playbook selftest 108/109 earlier, the failures
  fixed in fecabe3be; `tests/gate-screencast.sh` ok.
- Frames: media/demo-cards/card-24.0.jpg, card-33.2.jpg (helper row
  reads "...screencast tool of mc..."; cards not on screen at those times).

## Commits (claude/demo-cards)
c96c4bc83 red, b41bd1f28 red (check reads the scene), 86e1824be fix,
fecabe3be stand-in helper and test fixes found by the first gate run.

## Landing
`LAND_JOBS=4 tools/land.sh`, two runs, both cut by the background limit:
- Run 1 (3606 s): killed at step 78 of 88; real reds fixed in fecabe3be.
- Run 2 (7200 s cap): try 1 gate GREEN in 4323 s (88 steps), trunk moved
  to 730487ec7, try 2 merged again; tiling-audit red in the gate, green
  alone (FLAKE, row still to add); at step 54 of 56 `tiling-windows`
  FAIL: "the window typed ':end' and not start::end, after Super+Alt+9
  ..." (key typing, nothing to do with cards; likely flake, not rerun
  alone). Killed at 7204 s. dev not touched.
- The gate takes more than the 2 h cap of a background command when the
  trunk moves. Needs a land from a longer-lived runner, or the PM.

## Deviations
- The details are kept, in plain words ("mc app open: app foot"), not
  moved to the log: rc3 round 4 / D42 requires every screen to show the
  whole command. The demo starts a bare `browser` stub so the card holds
  no path or flag. Params with nested values stay whole JSON.
- No chora-assistant source changed; the text is built in
  services/voice (gate.rs) and chora-kit (screencast.rs), so the unit
  tests live there.

## Open points
- dj3a-2, dj3b-20, dj3a-16: fixed, rows say "NOT landed".
- dj3a-9: prompt "Shall I run cube open of the plugin construct: faces 4?"
  unchanged (only the detail got plain). Left open.
- dj1-14: fade is 160 ms in card.rs already; not re-judged. Left open.
- dj2-8: helper row plain now; stale task card "Recording the screen ·
  Stop" at 113 s still there. Left open.
- tiling-audit flake and tiling-windows red: flake rows to add if the PM
  confirms a rerun alone is green.
