#!/bin/bash
# The cylinder (D76, beat 7 of the playbook): a second geometry beside the
# cube, reached as the cube is: the same faces, the same turn keys and the
# same door (`geometry.spawn` and `geometry.despawn` of the construct, which
# choractl and every client of the live API call).
#
# One session: the construct opens a cube of four xp faces with two probe
# windows on them, then
#   spawn    `geometry.spawn {"shape": "cylinder", "slots": 8}` answers the
#            shape and its 8 slots; the xp faces keep their windows.
#   turn     Ctrl+Alt+Right turns the cylinder slot by slot through all 8
#            slots and back to slot 0 (the cube has 4).
#   blur     stood back, the space behind the cylinder shows blurred: the
#            variance of the luminance beside it, at the height of the
#            horizon, is below 0.6 of what the cube stood back shows there
#            (the tint of the backdrop alone gives 0.72, a blur of 24 about
#            0.5), and a backdrop node lies behind the cylinder.
#   turns    20 turns of the cylinder in use mode lose no window; each stays
#            a window of xp on a face.
#   despawn  `geometry.despawn` brings the cube back: 4 faces, the turn keys
#            go round 4 faces, no backdrop, the windows stay.
#
# Usage: tests/gate-cylinder.sh
#   BIN: directory with the binaries; SHOTS: a directory that keeps the captures
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-xp chora-probe
temp_config
work=$XDG_CONFIG_HOME
export PATH=$bin:$PATH
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}

call() { ctl call construct "$@"; }
inject() { echo "$1" | ctl inject >/dev/null || fail "inject $1"; }
key() { inject "[{\"shortcut\": {\"keys\": \"$1\"}}]"; }
plain() { inject "[{\"key\": {\"key\": \"$1\", \"state\": \"pressed\"}}, {\"key\": {\"key\": \"$1\", \"state\": \"released\"}}]"; }
listing() { call cube.list 2>/dev/null; }
rests_on() { test "$(listing | python3 -I -c 'import json, sys; l = json.load(sys.stdin); print(l["front"], l["turning"], l["mode"])' 2>/dev/null)" = "$1 False $2"; }
all_up() { listing | python3 -I -c 'import json, sys; l = json.load(sys.stdin); sys.exit(0 if len(l["faces"]) == 4 and all(f["health"] == "up" for f in l["faces"]) else 1)' 2>/dev/null; }
windows() {
    ctl query kind:surface | python3 -I -c '
import json, sys
for n in json.load(sys.stdin):
    if n["surface"].get("app_id") == "chora-probe":
        outs = sorted(n.get("rects") or {})
        print(n["id"], n.get("owner"), outs[0] if outs else "-")' | sort
}
bars() {
    local n=0 o
    for o in $(ctl outputs | python3 -I -c 'import json, sys; print(" ".join(o["name"] for o in json.load(sys.stdin) if o.get("virtual")))'); do
        [ "$(nodes "xp-bar-$o")" = 0 ] || n=$((n + 1))
    done
    echo "$n"
}
owners() { windows | awk '{ print $1, $2 }'; }
nodes() { ctl query "id:$1" | python3 -I -c 'import json, sys; print(len(json.load(sys.stdin)))'; }
end_managers() {
    local p
    for p in $(pgrep -f "chora-xp --output" || true); do
        ! grep -qz "CHORA_SOCKET=$CHORA_SOCKET" "/proc/$p/environ" 2>/dev/null || kill "$p"
    done
}
turn_key() {
    key "$1"
    until_ok "rests_on $2 $3" 40 || fail "$1 did not turn to slot $2 in $3 mode: $(listing)"
}
variance() {
    python3 -I -c '
import sys
from PIL import Image
im = Image.open(sys.argv[1]).convert("L")
w, h = im.size
total = []
for x0 in (0, w - w // 10):
    total += list(im.crop((x0, int(h * 0.30), x0 + w // 10, int(h * 0.55))).getdata())
m = sum(total) / len(total)
print(round(sum((p - m) ** 2 for p in total) / len(total), 2))' "$1"
}
still_shot() {
    settle
    ctl capture "$work/$1.png" >/dev/null || fail "capture $1"
    [ -z "${SHOTS:-}" ] || cp "$work/$1.png" "$SHOTS/cylinder-$1.png"
}

mkdir -p "$work/chora"
printf 'cube_manager: chora-xp\n' >"$work/chora/chora-construct.yaml"
session_start 1280x800 -- "$bin/chora-construct"
trap 'status=$?; end_managers; gate_cleanup $status' EXIT
grant input.inject screen.capture
ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
call cube.open >/dev/null || fail "cube.open"
until_ok all_up 120 || fail "the xp faces are not up: $(listing)"
until_ok 'rests_on 0 use' 40 || fail "the cube does not rest on face 0 in use mode: $(listing)"
until_ok 'test "$(bars)" = 4' 80 || fail "xp shows $(bars) taskbars on the faces"
inject '[{"pointer_move": {"position": [640, 400]}}]'
for n in 1 2; do
    "$bin/chora-probe" window 40 120 200 --report >"$work/probe-$n.log" 2>&1 &
    pids+=($!)
    until_ok "test \"\$(windows | grep -c ' xp VIRTUAL')\" = $n" 80 || fail "probe $n came to no xp face: $(windows)"
done
before=$(owners)

key Alt+Escape
until_ok 'rests_on 0 navigate' 40 || fail "Alt+Escape did not step back from the cube: $(listing)"
still_shot cube
[ "$(nodes construct-cube-blur)" = 0 ] || fail "the cube has a backdrop behind it"

answer=$(call geometry.spawn '{"shape": "cylinder", "slots": 8}') || fail "geometry.spawn cylinder: $answer"
[ "$(echo "$answer" | jq -c '[.shape, .slots]')" = '["cylinder",8]' ] || fail "geometry.spawn answers $answer"
until_ok 'rests_on 0 navigate' 40 || fail "the cylinder does not rest on slot 0 stood back: $(listing)"
[ "$(owners)" = "$before" ] || fail "the spawn lost a window: $before -> $(owners)"
ok "spawn: geometry.spawn makes the cube a cylinder of 8 slots, every window stays"

for slot in 1 2 3 4 5 6 7 0; do
    turn_key Ctrl+Alt+Right "$slot" navigate
done
ok "turn: Ctrl+Alt+Right turns the cylinder through its 8 slots"

still_shot cylinder
[ "$(nodes construct-cube-blur)" = 1 ] || fail "no backdrop node behind the cylinder"
sharp=$(variance "$work/cube.png")
soft=$(variance "$work/cylinder.png")
python3 -I -c 'import sys; sys.exit(not float(sys.argv[2]) < 0.6 * float(sys.argv[1]))' "$sharp" "$soft" ||
    fail "blur: the space beside the cylinder has the variance $soft, the cube stood back $sharp (want below 0.6 of it)"
ok "blur: the space behind the cylinder shows blurred (variance $soft, unblurred $sharp)"

plain Return
until_ok 'rests_on 0 use' 40 || fail "Return did not step into slot 0: $(listing)"
front=0
for i in $(seq 20); do
    if [ $((i % 3)) = 0 ]; then
        k=Ctrl+Alt+Left
        front=$(((front + 7) % 8))
    else
        k=Ctrl+Alt+Right
        front=$(((front + 1) % 8))
    fi
    turn_key "$k" "$front" use
    [ "$(owners)" = "$before" ] || fail "turn $i ($k) lost a window: $before -> $(owners)"
    windows | grep -q ' - *$' && fail "turn $i: a window shows on no output: $(windows)"
done
[ "$(windows | grep -c ' xp VIRTUAL')" = 2 ] || fail "after 20 turns the windows are not on xp faces: $(windows)"
ok "turns: 20 turns of the cylinder lose no window, each stays a window of xp on a face"

call geometry.despawn >/dev/null || fail "geometry.despawn"
until_ok all_up 40 || fail "after the despawn the 4 xp faces are not up: $(listing)"
until_ok '[ "$(nodes construct-cube-blur)" = 0 ]' 20 || fail "the backdrop stays after the despawn"
rest=$(listing | jq -r .front)
[ "$rest" -lt 4 ] || fail "after the despawn the front is $rest of 4 faces"
until_ok "rests_on $rest use" 40 || fail "the cube does not rest after the despawn: $(listing)"
for _ in 1 2 3 4; do
    rest=$(((rest + 1) % 4))
    turn_key Ctrl+Alt+Right "$rest" use
done
[ "$(owners)" = "$before" ] || fail "the despawn lost a window: $before -> $(owners)"
ok "despawn: geometry.despawn brings the cube of 4 faces back, every window stays"
