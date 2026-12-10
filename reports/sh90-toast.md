# sh90-toast: the toast of the costumes beat had closed before the capture (sh-90)

Base 9c3c6408b; landed 2e887ae47 on dev (gate run 12-10 06:35, `tools/land.sh`, 14 steps green).

## Cause
Not the cylinder cell itself: its `gate-playbook.sh` also runs `tests/configs/costumes.yaml` beat 5, and the toast
stage reads `notify-card-body` for the Luna colour. The toast lives 60 s (`settings.set shortest/longest 60`). Under load
the stage takes minutes between the notice and the capture: measured with 8 busy loops on 4 cores, `Screencast saved`
seen at t0, capture started at t0+155 s; `chora-notify state.get` then had `closed: [1, 2]`, `shown: []`, and the query
`id:notify-card-body` returned no node. So the card had faded out (expired), it was not unmapped or on another face.
Alone the run is 2 min and the toast is still up. Red on demand: 3 of 3 with the busy loops (before the fix).

## Fix (two red checks, each its own commit before its fix)
- 2206bc1fc test red: a capture of a card that maps late reads no box; 84ceace3f fix: `Take.card_box` waits for the node's
  own box (up to `CARD_WAIT` 20 s, polling the node state, no fixed sleep) before the capture and reads it again after.
- 9abfe9988 test red: the toast of the costumes must outlive a loaded stage; e41dff62e fix: `shortest/longest 600`.

## Output
Red (busy loops, before): `RED notify-card-body has no box on the screen to read its colour` (stage 3, 3 of 3 runs).
Green (busy loops, after): `beat 5 Costumes in xp: PASS`.
The command, with two cells as the load (LOADGEN does not exist here):
`for i in 1..6: tests/merge-gate.sh --jobs 2 --only cylinder,cube` -> 6 of 6 rounds, cube PASS ~215 s and cylinder
PASS 397-428 s each, no RED.
Base alone: cylinder PASS 374 s (green alone, as filed).

## Open points
- The stage between notice and capture takes 155 s under 2x oversubscription; a gate at LAND_JOBS=3 sees the same order
  of slowness. Where those minutes go (settling snapshots of the stage) is not looked at.
- Other beats that read a toast or card by its node after a long stage would have the same shape; only the costume toast sets a 60 s life.
