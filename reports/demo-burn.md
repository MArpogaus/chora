# demo-burn (lane, 12-12): not landed, one film check open

Base d3efbc778. Branch claude/demo-burn: red b8feb1491, fix e08c3c99f (pushed, not on dev).

## Cause (dj3a-1, dj3b-4, dm-3)
The panes of mc and tiling are `construct-manager-mc` / `construct-manager-tiling` (plugins: `construct-plugin-*`).
Neither prefix was in `burn::PANES` (burn.rs) nor in construct's `burnable` (panes.rs), so `burn all` set only the
cube faces and floats on fire. `{panes: {burning: all}}` passed because it lists the same prefixes: it checked state,
not pixels.

## Red (step 1)
New playbook asserts: `panes: {boxes: remember}` (stage 2), `panes: {changed: {from: before-burn, to: ashes}}` (stage 5),
`capture settled` + `panes: {ash: settled}` (stage 6). Each pane box, inside its own box, must differ from before-burn in
0.25 of its pixels and still show ash at the end. Red on the base (take --check, base binaries):
- RED the pane construct-manager-mc differs from before the burn in 0.05 of its box in ashes, expected 0.25
- RED the pane construct-manager-tiling differs ... in 0.01 of its box in ashes, expected 0.25
- RED (settled) construct-manager-mc / tiling 0.00 of the box; cube faces "shows no ash in settled"

## Fix
- burn.rs: PANES gains construct-plugin-, construct-manager-; panes.rs `burnable` the same (construct hides them).
- dj2-16: new call param `ash_ms`: after the fire (progress 1) each fire node keeps its ash for ash_ms on the core clock
  (a second animation of the uniform `hold`), then goes; `fired.ended` is still set when the fire ends. fire.frag gets a
  settled ash layer that stays; tongues of flame live 0.10 not 0.16 of the burn after the front. Demo call: ash_ms 12000.
- Unit tests in burn.rs (mc/tiling panes burn; the ash lies on the core clock). cargo test -p chora-effects 17 passed.

## Green: the new check
Recorded takes (BIN=target/debug) green2..green6: stage 5 (panes changed) and the `ash` check of stage 6 green in all of
them; film frames show mc, cube and tiling burning to ash and the ash lying to the fade (media not kept).

## Open
Full take is not 9 PASS. Beat 9 stage 6 is red on the old film check `burn_film_red`: "the ashes show 0.8-0.9 s after the
cube is gone, the take wants 1.0 s" (5 takes: 0.9, 0.9, 0.9, 0.8). It was 0.8 on the BASE as well (base --check take, same
line), so it is borderline and not caused by the new panes; my shader changes (earlier settled ash, shorter flames, a late
alpha ramp) moved it by 0.1 s at most. A fix needs either a slower tail of the burn after the cube is gone (the diff to the
last frame goes 2.0 -> 0.05 in about 0.9 s) or the check re-read; I did not touch the check.
Other REDs seen, not mine: beat 5 stage 6 xp I5 "Control Panel overlaps Accessories" (xp-66, closed 12-11, red in 3 of 5 of
my recorded takes, green in the base --check take); beat 0 blend 34.33 s (2 of 6 takes; known flake).
dj1-19 (top bar and pointer over the closing line): another cause (HUD, not the burn), left open.
