# mc-remote-cause: no shared resource found; cause not proven (read-only, base d3efbc778)

Result: the brief's premise (a neighbour cell shares a name with mc-remote) does not hold. Every resource of the cell is private, the one proof run with its neighbours was green, and the red line of sh-107 / sh-115 was never recorded, so no cause can be named with proof. Two load candidates below, each with the check that would settle it.

## Commands and output

- Step 0 green (cargo check, cargo build, fuzzel 1.11.1). nproc=4.
- Alone with timestamps (`BIN=target/debug tests/gate-mc-remote.sh`): 12 ok lines, about 140 s. Seconds at each ok: programs-click 9, 16; foot-keys 26; foot-typing 33; chat-esc 42; doors-keys 49; volume-mouse 67, 85; window-back 94, 104; chat-enter 118, 139.
- Proof, 1 of 2 used, 0 red: `tests/merge-gate.sh --only mc-handover,launcher-click,launcher-mc,mc-remote,voice-acp,voice-events,voice-look,agent --jobs 4` -> `mc-remote  PASS   141s`, all 8 PASS, gate wall 141 s. The neighbours end after 3 to 39 s.
- `tests/chat-ink.py label` on a 1920x1080 capture: 1.46 s idle, 9.60 s beside 12 busy loops on 4 CPUs (0.77 s at 1280x800 idle).

## Step 1: what runs at 56-61 s

Alone, 49-67 s is volume-mouse at 1280x800 (tests/gate-mc-remote.sh:303), the cell of sh-103. Beside 7 neighbours the script was not slower (141 s), so the 56-61 s reds are most likely in that cell again, or in doors-keys / chat-esc under a heavier load. The FAIL line of sh-107 and sh-115 is not on claude/session-log (findings/shared.md has only "red after N s"; reports/gate-runs.tsv has no log), so the exact check is unknown. The recorded line is chat-enter only (sh-99, sh-101, train t180 #1 in reports/trains.md:9), which runs at 104-139 s: the reds are at least two different cells.

## Step 2: shared resources, all ruled out by reading

- Session directory: `mktemp -d /tmp/mc-remote.XXXXXX` (gate-mc-remote.sh:92); config, data, cache, voice, stand-ins (wpctl state, fuzzel, calls.log) all below it (tests/persona/session.sh:137-262).
- Runtime, state, sockets, WAYLAND_DISPLAY: `mktemp -d /tmp/chora-hl.XXXXXX`, XDG_STATE_HOME=$runtime/state (tests/headless-session.sh:49, :82); the fuzzel config of mc is in that runtime dir (plugins/chora-mc/src/menus.rs:66).
- Bus: `dbus-run-session` per companion (session.sh:425). Ports: voice cells use 127.0.0.1:9 only, nothing listens.
- Kills: gate_probes by CHORA_GATE_PID, session_pids by XDG_RUNTIME_DIR (tests/gate-lib.sh:156, :310); merge-gate ends strays by CHORA_GATE_STEP (tests/merge-gate.sh:701); gate-cylinder.sh:62 and gate-one-cube.sh:75 match `--output`, which the mc session does not have.
- Gate lock: steps inherit CHORA_GATE_LOCK_HELD (tests/gate-lock.sh:15).
What the cells do share is the 4 CPUs: each session runs llvmpipe with LP_NUM_THREADS=4 (headless-session.sh:76).

## Step 3: candidates (not proven)

A. chat-enter: `until_ok 'label_box "$shot" >/dev/null' 40` (gate-mc-remote.sh:428) is a 20 s deadline (gate-lib.sh:236), not 40 tries. One try is a capture plus a pure-python decode: 9.6 s at load 12, so the wait is 2 tries, 1 at a higher load. The "Enter" label is in every capture of an open chat (also the empty field), so a miss means the capture failed or showed no field; the FAIL line does not say which (label_box returns 1 for both, :411-414).
B. volume-mouse: every level change spawns `wpctl` and kills it after 2 s (crates/chora-kit/src/volume.rs:31, :163-171); the stand-in is sh plus awk (session.sh:175-194). A kill gives "Change failed", the change is not retried, and the 20 s waits at gate-mc-remote.sh:315-345 then fail.

## Red check and fix (at most 10 lines, for a build lane)

1. First get the line: on a red step, trunk-watch and land.sh copy `<run dir>/mc-remote.log` and the kept `/tmp/mc-remote.*/{typed.png,chora.log,fake/calls.log}` to session-log. A failed gate already keeps the directory (gate-lib.sh gate_cleanup); it was lost with the container.
2. A: make the FAIL line say why: `fail "$what: no field with a send label: capture rc $(admin capture "$shot" >/dev/null; echo $?), label rc ..."`; red check: a `label_box` that sleeps 11 s must still get 3 tries (count rounds, not seconds, at :428 and :449).
3. B: red check: the session with a `wpctl` stand-in that sleeps 2.1 s; today the cell is red with "Change failed". Fix only if the kept calls.log of a real red shows a missing `set-volume` answer.

## Open points

- Proof run 2 was not used: with no suspect cell left it would only repeat run 1.
- No product or harness commit. `pgrep -fa 'chora --headless'` is empty.
