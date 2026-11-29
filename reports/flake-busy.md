# flake-busy

## r1

Branch claude/flake-busy-r1 at f0c322cb5 (no change). Finding sh-51. Logs: media/2026-11-28/flake-busy-r1/.

**Not reproduced.** xp-chat-idle (`BIN=target/debug tests/gate-xp-chat-idle.sh`, the cell script the gate step calls, 4 cores):

| load | runs | red |
|---|---|---|
| `cargo build --workspace` loop (separate target dir) | 20 | 0 |
| the same plus 8 busy loops (the load of the original 1/10 red) | 20 | 0 |

No "the click on the field gave it no keyboard" line in either set; no change, no full gate (nothing changed).

Leads for the next try, from reading the cell (not tested): `assistant.chat.keyboard` is told once per change (`keyboard_change`), and the cell starts `choractl events` in the background right before the click, so on a host where that process connects later than the click the event is gone and the cell waits 20 s for nothing. gate-mc-host.sh starts its keyboard subscription long before the event. A fix that waits on a state (the subscription connected, or the field's keyboard read from a dump) would not add a sleep. Needs a repro first (e.g. load of 12+ busy loops, or a delayed `choractl` start) before a red cell can be committed.

## r2

Branch claude/flake-busy-r2 at 1000c8fc8, commits b850213bf (red) and a715d0ab7 (fix, head a715d0ab7). Finding sh-51. Logs: media/2026-11-29/flake-busy-r2/.

**Lead confirmed.** The xp-busy part of tests/gate-xp-chat-idle.sh starts `choractl events` in the background and clicks at once; `assistant.chat.keyboard` is told once per change, so a late subscriber misses it.

| step | runs | red |
|---|---|---|
| forced: subscriber starts 1 s late (`XP_BUSY_EVENTS_LATE=1`, test-only knob in the cell, via `read -t`, no new sleep line), before the fix | 10 | 10 (first FAIL line: "FAIL: xp-busy: the click on the field gave it no keyboard") |
| forced, after the fix | 10 | 0 |
| unforced under a `cargo build --workspace` loop (separate target dir), after the fix | 20 | 0 |
| full gate `tests/merge-gate.sh --jobs 2`, no --only | 1 | 0 (69 PASS, rc 0, docs skipped: no mkdocs) |

**Fix (cell only, product unchanged):** the cell subscribes to `assistant.chat.keyboard` and `client.connected`, then connects a throwaway client (`choractl --name probe query`) in a poll loop until the subscriber has logged `client.connected`; only then it clicks. A wait on a state, no sleep: tools/sleep-ratchet 778 (list 779).

Dead ends: probing with pointer moves (hover on the chat field or the Send button) before the click made the click give no keyboard (red even unforced), so that probe was dropped. The assistant's `state.get` and the scene dump do not show the field's keyboard, so a state dump after the click was not possible without a product change. The repo's commit hooks refuse the Co-Authored-By and Claude-Session trailers, so the two commits carry none.
