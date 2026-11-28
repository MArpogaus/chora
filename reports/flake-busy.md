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
