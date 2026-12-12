# take-flake: beat 0/4 video REDs, regression of d3efbc77 or take flake?

Command: `BIN=target/debug python3 demo/playbook.py`, one take at a time, alternating, nothing else running (4 cores).
Heads: H = d3efbc7781cc (dev head), B = 076f9684a35b (base). Each sha built once (B in a separate worktree).

| take | sha | PASS | RED lines | wall | load avg (start, 1 min) |
|---|---|---|---|---|---|
| d1 | H | 35 | none | 1298 s | 0.16 |
| b1 | B | 35 | `static: 132.7 to 137.0 s: nothing moves for 4.3 s and no caption shows` | 1301 s | 3.48 |
| d2 | H | 35 | none | 1287 s | 3.82 |
| b2 | B | 35 | none | 1274 s | 3.46 |
| d3 | H | 34 | `act 37 Lay the faces on a cylinder: no node construct-cube-blur / construct-cube-ambient; construct-cube-face-0/1 flat, not on a curved surface` | 1226 s | 3.54 |
| b3 | B | 34 | `static: 132.7 to 136.8 s: nothing moves for 4.0 s and no caption shows`; and the same act 37 RED as d3 | 1213 s | 3.89 |

(The first d1 attempt hit my own 580 s timeout; the lane's usage limit stopped the turn; all six takes above ran after the restart.
Rows b3/d3 wall times from the load files: rc=1 for both.)

## Verdict: step 4 (red on both shas), not a regression of d3efbc77
- Beat 0 `static` RED: 2 of 3 base takes (B), 0 of 3 head takes (H). It is on the older sha with the same shape (132.7 s to ~137 s, a ~4 s window, no caption), so d3efbc77 did not introduce it. No cascade.rs change is implicated.
- `pop` and `blend` were never red in these 6 takes (the xp66-fix lane saw them in 5 of 7 on its branch, so they are not reproduced here at 0 of 6).
- act 37 (cube on a cylinder: nodes construct-cube-blur/ambient absent, faces flat) RED once on each sha (d3, b3), a second flake not in the brief.
- Suspect: timing/load. Takes ran at load ~3.5-3.9 on 4 cores (headless compositor + encoder), not idle; the static check window is a 4 s still stretch at 132.7 s, which an encoder/frame-drop stall at that point would produce. Act 37 is a missing-node check, which looks like a scene build racing a wait. No check changed, no code changed.
- Open: the static RED sits at the same segment time (132.7 s) in both reds; a frames dump of that window (demo/ capture) would tell a frozen compositor from a missed caption. Not done (brief: no check changes).

Landing sha: none (no fix). Flake rows: sh-122, sh-123 in findings/shared.md.
