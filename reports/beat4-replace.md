## beat4-replace

Lane claude/beat4-replace, base 9c3c6408b, head **25d2d5216** (pushed, **not landed**: beat 4 is not green and beat 3 got worse with the fix, see below).

Command: `BIN=target/debug PLAYBOOK_BEATS=1,2,3,4 bash tests/gate-playbook.sh` (beat 4 alone cannot run: it needs the cube of beat 3; `--beats 4` fails with "no window sunset to give to tiling").

Red on base (first runs on 9c3c6408b): beats 1, 2 PASS; beat 3 PASS in one run and RED act 9 `no window chromium-browser in the scene` in another (flake, not mine); beat 4 FAIL, I5 `Index of ... - Googl...` label over `tiling` at [989, 420, 33, 18].

Cause (a log of the panes at every make_room, then removed): `foot` was dropped while the camera stood at z=368 and shows at x=-78 (cut by the left edge) at the pose z=1168 of the fly-out; the glide that ends the fly-out finds the cube view still forwards (`standing_cube()` is None), and the later step back runs only `make_way`, which moves panes that lie over the cube, so `foot` stays cut, `sunset` (new) lands on it and `tiling` on `chromium`.

Commits (red first, each):
- e551ae14a red: a pose change at the fly-out re-places the panes. 79029dfcc fix: `make_rooms` runs `make_room` for every pane when a camera glide ends; a box cut by the screen edge counts as crowding.
- 30d53b371 red: the step back re-places cut panes. 2c27c4c95 fix: `mode_act(StepBack)` runs `make_rooms(false)` after `make_way`. e09ec58be: the panes that gave way count at their slots (without it beat 3 broke: mc label over Foot label).
- ec6926b83 red + 25d2d5216: a pane tries 0.75, 0.5, 0.35 of its width when no slot at full width is free.

Result: `cargo test -p chora-construct` 376 pass, **1 FAIL** (`panes_show_narrower_when_the_full_width_has_no_free_slot`, ec6926b83, red on purpose and still red). Playbook on e09ec58be: beat 1, 2 PASS, **beat 3 FAIL** (new: I5 `Foot` label over `Sunset` label at [74, 416, 28, 18], act 15), beat 4 FAIL with that one line (was a long list of Index/tiling lines). The narrower slots (25d2d5216) were not run in the playbook.

Why it does not close: beat 4 puts five panes round the cube (mc, foot, sunset, chromium with the label `Index of ... - Googl...` 320 px wide, tiling). 372 px lie on each side of the cube box; the Index label alone takes 320 of them, so no slot exists for `tiling` or the fifth pane beside it, and the rule falls back to "the slot that overlaps least". Before the fix `foot` stayed half off the left edge, which hid this in beat 3. A placement rule cannot fit it; one of these has to give (PM decision): a shorter label (the 36 characters of the title cut to about 20), a second row (below or above the cube) for the fifth pane, or fewer windows in beat 3/4 of demo/playbook.yaml.

Not done: all beats once (5-9), since beat 4 is not green; `tools/land.sh` not run; no landing sha; known-red-playbook stays.

Open points: land nothing from this branch as is (one red unit test, beat 3 worse). If the label is shortened, the commits 79029dfcc, 2c27c4c95 and e09ec58be are the part that is right (pose change and step back re-place); the narrower slots (25d2d5216) may be dropped.

### Round 2 (PM 21:10Z: labels never wider than the pane)

Head **c580fa5e2..HEAD** on claude/beat4-replace (pushed, not landed). Done: red `a_pane_label_is_never_wider_than_its_pane` (c580fa5e2), then the clamp: `label_width_in` / `neighbour_label(k, name, cap)` cut the neighbour label to the pane width (56 to 320 px, ellipsis), the cache key of the label in voice.rs holds the cap (8 px steps), `label_of` in aside.rs uses the pane width; the focused label keeps 320 px. The slot cap scales with the pane count (`per_side`, three a side with five panes). cargo test chora-construct: 377 pass, 1 FAIL (the crowded-panes test of round 1, still red).

Playbook 1-4 on that head: beat 1, 2 PASS; **beat 3 FAIL**: `mc and chromium-browser overlap on the screen (156 x 85 px)` and I5 `mc` label over `Sunset` label at [76, 416, 21, 18]; **beat 4 FAIL**: the same I5 line. Beats 5-9 not run, nothing landed (land.sh not run).

Cause of what is left (not the label any more): placement is greedy and one pane at a time. A pane that does not crowd keeps the wide slot that `make_way` gave it when fewer panes stood round the cube (mc 178 px, Index about 216 px with its label), so the third pane of a side finds no room and takes "the slot that overlaps least". It needs a re-pack: when a pane is added (or the step back runs), all panes of a side are laid again together, narrowest-first ordering by x, with one width for the side (strip / count), not each against the stale others. That is a change of the rule from "nearest free slot per pane" to "lay a row", so a cause lane (round 3 per the PM rule).
