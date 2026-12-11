# xp66-cause: start-menu submenu rows over Control Panel (beat 5 stage 6), read-only

Base: dev d7b662316. Verdict: **not red**. No fix was designed, because nothing on the base fails.

## Commands and output
- Brief command `BIN=target/debug python3 demo/playbook.py --beats 5`: does not reach stage 6. It breaks in stage 1 (run twice, same result each time):
  `RuntimeError: no pane of foot (None) or no face (None) to drag it back to` (playbook.py:1381, step `drag_pull_back` of playbook.yaml:304).
  Beat 5 needs the state that earlier beats leave. `--beats 4,5` also breaks: `no window sunset to give to tiling`.
  `--beats N` on its own is not a valid way to reproduce a red in a later beat.
- Full take `BIN=target/debug python3 demo/playbook.py`: `playbook: 9 PASS, 0 FAIL, 0 PENDING, 22 stage known`.
  `beat 5 Cube to xp: PASS`, `stage 6 Open the Control Panel: PASS`. No I5 line in the whole run. "known act 29 is green: drop known" (mc-76 I6 on stages 5 and 6).

## What xp-66 is (from reading the code, not seen on this base)
- The rows named in xp-66 (Accessories / Graphics / System at xp-menu-row-0-*) are the **Control Panel's own cascade**, level 0, not All Programs.
  Control Panel is an entry with `cascade: true` (startmenu.rs:1079). A click or a 400 ms rest opens its cascade (startmenu.rs:708 `open_root`). The playbook clicks Control Panel and then asserts `open: [xp-menu]`.
- Placement: cascade.rs:276 `place`. Right of the menu; mirrored to the left when it does not fit (`x = px + OVERLAP - (w - shadow)`); then clamped by `x.max(ax)` (cascade.rs:300).
  With the menu at the left edge of the output, the mirrored x is negative and the clamp pulls it to `ax`. A cascade wider than the left column (about 190 px, e.g. wrapped into 2 columns on a short output) then lies over the right column, Control Panel included.
  That matches the xp-66 pairs (Control Panel, Help and Support, Run... are all in the right column).
- Why I5 calls it a breach: the cascade frame is a picture, and `boxes::opaque` is false for every Image/Shader/Group (crates/chora-scene/src/boxes.rs:101). So `covered()` finds no opaque cover between the two texts. Any cascade over menu text reads as overprint, even when it is drawn on top.
- Only on 93652763c (beat0-cause run). The output or work area on VIRTUAL-5 there was likely narrower, or the Control Panel list longer. Not checked: that run's output size is not in its report.

## Open points
1. xp-66 → not red on d7b662316; set to "watch". If it comes back, take the output size and `scene.boxes` of xp-menu-cascade-0 at stage 6. Then decide between:
   (a) product: `place` must not put a parent-menu cascade over the row it opens from. In XP the submenu goes to whichever side fits and is shifted vertically, never over its own item. Red check: a cascade.rs unit test where the menu sits at ax with no room on the right, asserting that the rect does not intersect `row`.
   (b) check: the frame of a cascade reports `opaque` (an opaque Rect under the picture, or an opacity hint on the frame). I5 is not lowered either way.
2. The brief's command: beats are not independent. Briefs that point at a stage of beat N should use the full take.
