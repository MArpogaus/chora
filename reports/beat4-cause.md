## beat4-cause (read-only; RC 11, F7, sh-89)

Lane claude/beat4-cause, base dev 9c3c6408b and claude/beat4-replace **c580fa5e2** (its head). No commit to chora.

Command: `BIN=target/debug python3 demo/playbook.py --beats 1,2,3,4` (the brief's `--beats 3,4` BROKE on c580fa5e2: `no button hud-card-yes on the screen`; beat 3 needs beats 1-2 before it, as round 1 found).

Red on c580fa5e2: beat 1, 2 PASS; **beat 3 FAIL**, **beat 4 FAIL**, both `I5: 'Foot' (construct-label-n-1-text) overlaps 'Sunset' (construct-label-n-3-text) at [74.0, 416.0, 28.0, 18.0]` (acts 15-17). This is the round 1 line, not the brief's `mc over chromium 156x85`: that one came from round 2's head, which was never pushed (below).

### The label clamp is not on the branch

`git ls-remote`: claude/beat4-replace = c580fa5e2, the **red** test `a_pane_label_is_never_wider_than_its_pane`. The clamp (`label_width_in`, `neighbour_label(k, name, cap)`, `per_side`) is in no ref: `git log --all -S label_width_in` finds only the report commit 78fc9bbd6. The round 2 playbook result (mc over chromium) was run on a local head that is lost; it cannot be checked.

### Cause (file:line, capture)

Capture `reports/beat4-cause/act15-sunset-over-foot.png` (take frame at 64 s, act 15): the cube's clear box is 371..909 px, so each strip is 371 px. Left: Foot 0..172 and mc 186..363 fill it. Right: Index 940..1213 with its label 917..1237. Sunset, pulled out of its face, lands on Foot.
1. `plugins/chora-construct/src/cube/aside.rs:294,305` (`make_room`): one pane is placed against all the others as fixed boxes (`labelled_boxes(Some(i))`). `free_slot_among` (aside.rs:210) only looks for slots next to the cube or past another box. `slots_at` caps each slot at `beside/2 - ROW_GAP` (aside.rs:170, 177 px), which allows two panes per side and no more.
2. The right side is taken by one pane. Index is 273 px wide, wider than the cap: it keeps the place that the pull gave it, because a pane that crowds nothing returns early (aside.rs:298). Its label (aside.rs:132, `label_width`, not clamped) is 320 px.
3. So a third pane on the left finds no free slot on either side, and aside.rs:252 `narrower.or(full)` takes the slot that overlaps least: Sunset goes over Foot (beat 3). In beat 4, tiling goes over Index on the right (`Index… overlaps 'tiling' at [989, 420, 33, 18]`).
4. The SHARES (aside.rs:249, 25d2d5216) shrink only the pane being placed. They never free room that other panes hold, so they cannot find a slot here.
5. No placement runs when the shape changes. In beat 7, the cylinder widens the shape box from 416..864 to 279..995. Capture `reports/beat4-cause/act40-facts-over-index.png` (166 s): the Index label at 917 lies under the cylinder, and tiling sits stacked on Index.

The builder's hypothesis (greedy placement, so the third pane of a side gets no room) is right but incomplete. Index was not placed by make_way; it kept a pull place wider than the cap. Its unclamped label is the second thing that fills the strip. The panes are also not balanced between the two sides (3 left, 1 right). On dev, beat 3 passes only because Foot stands cut at x=-78 (round 1).

### Commits on claude/beat4-replace: keep or drop

| sha | what | verdict |
|---|---|---|
| e551ae14a | red: pose change re-places | keep |
| 79029dfcc | make_rooms at the end of a glide; a cut box crowds | keep |
| 30d53b371 | red: step back re-places cut panes | keep |
| 2c27c4c95 | StepBack runs make_rooms(false) | keep |
| e09ec58be | asides count at their slots | keep (the row below takes the held panes in, not as fixed boxes) |
| ec6926b83 | red: five panes, none crowds | keep, **with its original 47-character title** |
| 25d2d5216 | SHARES narrower slots | **drop**: it cannot work (cause 4), and it shortens the title of ec6926b83's check to "Index of docs", which weakens a check (lane rule 3) |
| c580fa5e2 | red: label never wider than its pane | keep; the clamp still has to be written |

### Design: lay a side (one rule for every pane beside the shape)

```
Strips: L = [8, box[0]-8], R = [box[2]+8, w-8]; box = stood_clear (all
  slots of the current shape, so the cylinder counts).
Members of a side: shown panes and asides (at `beside`) whose centre lies
  on that side of the box centre.
Entry: every caller of make_room/new_slot (scene.rs:261, panes.rs:413,
  aside.rs:445, input.rs:666, plugin.rs:113), make_rooms (camera.rs:479),
  StepBack (modes.rs:348-349), and NEW: the end of a bend or shape change.
1. A pane that needs a place joins the side with fewer members (on a tie,
   the side of near_x).
2. If that side has a free gap at the pane's natural width (capped at the
   strip), place only that pane. Nothing else moves, so the pop and static
   checks stay quiet.
3. Else lay the side again: keep the members in order of their centre x;
   n = members; w = min(natural, (strip - (n-1)*8) / n); label =
   min(label_width, w) (the clamp, hud.rs:561-568 with a cap; voice.rs
   cache key); boxes run outward from the shape edge via slot_beside
   (edge = previous edge + 8, wide = w). A moved pane glides over LIFT_MS;
   an aside gets the new `beside`.
4. If w < NARROWEST (64): move the outermost member of the fuller side to
   the other side and lay both. 1280 px gives 4 a side at 87 px. Only past
   that does the least-overlap fallback stay.
Delete SHARES; aside.rs:170's cap becomes w.
```

Red unit tests (place_tests.rs, each its own commit before the fix):
1. ec6926b83 with the 47-character title restored (five panes clear, on the screen).
2. c580fa5e2 (label never wider than its pane).
3. `a_third_pane_on_a_full_side_lays_the_row_again`: foot and mc are laid on the left, then a third pane is dropped there. All three end clear, on the screen, at one width, in their x order (act 15).
4. `a_pane_goes_to_the_side_with_fewer_panes`: two panes on the left and a wide Index on the right; a new pane lands on the right.
5. `a_side_with_room_keeps_its_panes_still`: a pane that joins the other side does not move a clear pane (no extra glide).
6. `the_row_is_laid_again_when_the_shape_bends`: stand back, then bend to the cylinder. Every side pane ends clear of the cylinder box.

### Beats 5-9 once on c580fa5e2 (`--beats 1,…,9`: 2 PASS, 19 FAIL)

- Placement (fixed by the rule, the clamp and test 6): acts 33, 36, 37, 39 and 42, `Index… overlaps 'tiling' [989,420,33,18]`; acts 38, 40 and 41, fact text (construct-cube-pane-4/6/7-text) overlaps the Index label at x 933 (cylinder).
- Not placement, outside this design: act 24 `no node hud-line` (beat 5 stage 1); act 32 `the tooltip says None, expected 'Volume 40%'` (beat 5 stage 9); act 34 I2 `construct-mode-step-in … 9 apart` (beat 6 stage 2; the guide-checks r2 line, known in other acts); beat 0 static, pop, flight and blend.

Open points: write the clamp again (lost); drop 25d2d5216 when the lane rebuilds (a revert commit, no force push); acts 24 and 32 need their own lane or flake rows (I did not check them on dev).
