# sh87-zebra: not red on 9c3c6408b

Command: `PATH=/root/.local/bin:$PATH BIN=target/debug tests/gate-tiling-apps-click.sh` (fuzzel 1.11.1, 4 cores).

## Red first (rule 2)
Green on the base 9c3c6408b81e73b98738d6190ae1a8ab2cc78c36. Every run ended `ok: a click on a row of the Apps list starts the program of that row`.
- 3 runs, idle box: 3 ok.
- 10 runs, idle box: 10 ok (about 6 s each).
- 15 runs with 8 busy loops on the 4 cores (the red was on a loaded PM box): 15 ok.
- Total 28 of 28 ok; 0 reds. No `FAIL: a click on the Zebra row did not start zebra` seen.

Nothing changed, no commit on claude/sh87-zebra, nothing landed.

## Open points
- sh-87 row left open: it was red in two full gates (cec0ff3d, e6cbd2a87) on the PM box, not reproduced here in 28 runs, so the flake rate here is below about 4 % at 95 %. The code between those two heads and 9c3c6408b (stack-land) may have fixed it, or it needs the full-gate load (other cells running at once, one X/wayland session per cell) the PM box has.
- The first 3 runs printed `waits for /tmp/chora-gate.lock` once between runs: the previous run's lock was still held a moment; no effect on the result.
- Next step for the PM: a recheck of e2e-2 on the full gate on 9c3c6408b; if green there, close sh-87 as "not reproduced after stack-land"; if red there, send the red output (`tail -n 30` of the cell and the fuzzel stderr) and I run the cell inside the full gate.
