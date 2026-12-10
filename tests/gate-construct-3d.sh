#!/bin/bash
# Gate of step K5 of the construct track: direct input on the 3D base
# (design/3d.md, section 5). Five probe windows stand as program panes of
# a construct file, four of them turned:
#
# 1. A click on a tilted pane reaches its window at the point that shows
#    under the pointer, and the view does not move.
# 2. Typed keys go to the pane that was clicked last.
# 3. Where two panes overlap on the output, the nearer one gets the click.
# 4. Navigate mode keeps its grab: a drag with the modifier over a pane
#    reaches no window and moves the pane; a pane dropped on the second
#    output, which no manager claims, shows where it was; after a click on
#    the empty space the walk keys move the camera and reach no window.
# 5. The label follows the pointer over a window: the pill of the focus
#    shows the title that the neighbour label of the pane showed, and the pane under the pointer, not the pane ahead,
#    has no neighbour label; a pane that shows its back to the camera is
#    hidden; without the setting
#    test_accept_injected_keys an injected click gives no window the
#    keyboard.
# 6. With `effects: [wobbly]`, a pane dragged with the modifier wobbles
#    with a depth, its mirror image bends with it, and it settles
#    after the release. The wobble shows with a frame and the springs rest
#    when the pane stops, so each poll of the wait moves the held pane a
#    little and the wait is on both meshes, not on time (K5 race, F5).
#    A call to the plugin (pane_at) comes after the input events before it
#    on the same connection, so it stands between a drag and the wait on
#    its result.
# 7. `choractl record` writes one picture per frame, and the walk of the
#    camera moves with the steps of its clock, not with the time: from
#    the start point, a tap of w (one pane step of 800 in 320 ms, D8)
#    puts the camera at a place nearer than the end point in the first
#    frame and further on in the second. The script saves the construct at
#    those frames (construct.save), and the check reads the pose z of the
#    camera from the saves, not the picture, which any HUD node changes.
#    A tap of s then walks back, so that pane b shows for the last check.
#
# Each check reports on its own; the gate fails when one of them fails.
# panes_spec gives the name, centre, yaw, size and colour of each pane;
# pane c stands in front of d. `screen NAME U V` projects a point of a
# pane for the camera at the origin, `behind NAME X Y` tells whether a
# pane lies under a point of the output, and `pressed_at NAME U V`
# whether the last press of a pane lies within 1.5 pixels of (U, V).
# Usage: tests/gate-construct-3d.sh   BIN: directory with the binaries
#   SHOT  a PNG path that keeps a capture of the panes
#   SHOT_WOBBLE  a PNG path that keeps a capture during the wobble
# shellcheck disable=SC2016,SC2034 # check and until_ok evaluate their code later
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-probe
temp_config
work=$XDG_CONFIG_HOME
mkdir -p "$work/chora/constructs"
export CHORA_TEST_ACCEPT_INJECTED_KEYS=0
echo "test_accept_injected_keys: true" >"$work/chora/chora-construct.yaml"
export PATH=$bin:$PATH
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}

panes_spec='a:-700,2000:0.7:480,360:200,60,60
b:700,2000:-0.7:480,360:60,160,60
c:0,1400:0.25:400,300:60,60,200
d:60,2600:-0.2:640,400:200,200,60
e:-3000,0:1.5708:320,240:120,120,120'
{
    echo "camera: {x: 0, z: 0, yaw: 0, pitch: 0}"
    echo "radius: 6000"
    echo "panes:"
    while IFS=: read -r name at yaw size rgb; do
        echo "  - kind: program"
        echo "    command: exec chora-probe window ${rgb//,/ } --report >$work/$name.log"
        echo "    at: [$at]"
        echo "    yaw: $yaw"
        echo "    size: [$size]"
    done <<<"$panes_spec"
} >"$work/chora/constructs/k5.yaml"

session_start 1280x800,640x480+1280+0 -- "$bin/chora-construct"
grant input.inject screen.capture

failed=0
check() {
    if eval "$2"; then
        ok "$1"
    else
        echo "FAIL: $1" >&2
        failed=1
    fi
}
until_ok() {
    for _ in $(seq "${2:-40}"); do
        eval "$1" && return 0
        sleep 0.25
    done
    return 1
}
call() { ctl call construct "$@"; }
inject() { echo "$1" | ctl inject >/dev/null || fail "inject $1"; }
pane_count() { call construct.list | python3 -I -c 'import json, sys; print(len(json.load(sys.stdin)["panes"]))'; }
screen() {
    python3 -I - "$panes_spec" "$@" <<'EOF'
import math, sys
spec, name, u, v = sys.argv[1], sys.argv[2], float(sys.argv[3]), float(sys.argv[4])
focal, cx, cy = 1280 * 0.65, 640, 400
for line in spec.splitlines():
    n, at, yaw, size, _ = line.split(":")
    if n != name:
        continue
    ax, az = map(float, at.split(","))
    w, h = map(float, size.split(","))
    yaw = float(yaw)
    rx, rz = math.cos(yaw), -math.sin(yaw)
    x, y, z = ax + rx * (u - w / 2), h / 2 - v, az + rz * (u - w / 2)
    print(f"{cx + focal * x / z:.2f}, {cy - focal * y / z:.2f}")
EOF
}
behind() {
    python3 -I - "$panes_spec" "$@" <<'EOF'
import math, sys
spec, name, sx, sy = sys.argv[1], sys.argv[2], float(sys.argv[3]), float(sys.argv[4])
focal, cx, cy = 1280 * 0.65, 640, 400
for line in spec.splitlines():
    n, at, yaw, size, _ = line.split(":")
    if n != name:
        continue
    ax, az = map(float, at.split(","))
    w, h = map(float, size.split(","))
    yaw = float(yaw)
    d = ((sx - cx) / focal, -(sy - cy) / focal, 1.0)
    nx, nz = math.sin(yaw), math.cos(yaw)
    t = (ax * nx + az * nz) / (d[0] * nx + d[2] * nz)
    px, py, pz = d[0] * t - ax, d[1] * t, d[2] * t - az
    u = px * math.cos(yaw) - pz * math.sin(yaw) + w / 2
    v = h / 2 - py
    sys.exit(0 if 0 <= u <= w and 0 <= v <= h else 1)
EOF
}
click_at() { inject "[{\"pointer_move\": {\"position\": [$1]}}, {\"click\": {}}]"; }
presses() { grep -c '^press' "$work/$1.log"; }
keys() { grep -c '^key' "$work/$1.log"; }
pressed_at() {
    grep '^press' "$work/$1.log" | tail -n 1 |
        awk -v u="$2" -v v="$3" '{ dx = $2 - u; dy = $3 - v; near = dx * dx + dy * dy <= 2.25 } END { exit !near }'
}
camera() {
    call construct.save '{"name": "k5-now"}' >/dev/null || fail "construct.save"
    sed -n '/^camera:/,/^radius:/p' "$work/chora/constructs/k5-now.yaml" | tr -d ' \n'
}
pane_at() { call construct.list | python3 -I -c "import json, sys; print(next(p['at'] for p in json.load(sys.stdin)['panes'] if p['name'] == '$1'))"; }
index_of() { call construct.list | python3 -I -c "import json, sys; print(next(i for i, p in enumerate(json.load(sys.stdin)['panes']) if [round(x) for x in p['at']] == [$1]))"; }
labelled() { ctl query "id:construct-label-n-$1" | python3 -I -c 'import json, sys; sys.exit(not json.load(sys.stdin))'; }
title_of() { ctl query "id:construct-label-n-$1-text" | python3 -I -c 'import json, sys; n = json.load(sys.stdin); print(n[0]["text"] if n else "")'; }
name_of() { call construct.list | python3 -I -c "import json, sys; print(next(p['name'] for p in json.load(sys.stdin)['panes'] if [round(x) for x in p['at']] == [$1]))"; }

focused() { ctl query "$1" | python3 -I -c 'import json, sys; n = json.load(sys.stdin); print(n[0].get("focused") if n else "")'; }
label_is() {
    local shown want=${1,,}
    shown=$(label)
    shown=${shown,,}
    if [[ $want == *… ]]; then [[ $shown == "${want%…}"* ]]; else [[ $shown == "$want" ]]; fi
}
label() { ctl query id:construct-label-body-text | python3 -I -c 'import json, sys; n = json.load(sys.stdin); print(n[0]["text"] if n and n[0]["visible"] else "")'; }
visible() { ctl query "id:$1" | python3 -I -c 'import json, sys; print(json.load(sys.stdin)[0]["visible"])'; }
surface_of() { call construct.list | python3 -I -c "import json, sys; print(next(p['surface'] for p in json.load(sys.stdin)['panes'] if [round(x) for x in p['at']] == [round(float(x)) for x in '$1'.split(',')]))"; }
box() { ctl query "id:$1" | python3 -I -c 'import json, sys; print(json.load(sys.stdin)[0].get("rects"))'; }
pane_centre() { box "construct-pane-$(surface_of "$(pane_at "$1" | tr -d '[]')")" | python3 -I -c 'import ast, sys; r = list(ast.literal_eval(sys.stdin.read()).values())[0]; print(round(r[0] + r[2] / 2), round(r[1] + r[3] / 2), sep=", ")'; }
second=$(ctl outputs | python3 -I -c 'import json, sys; print(sorted(json.load(sys.stdin), key=lambda o: o["position"][0])[1]["name"])')

ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
call construct.load '{"name": "k5"}' >/dev/null || fail "construct.load k5"
until_ok 'test "$(pane_count)" = 5' 80 || fail "the five probe panes do not come: $(call construct.list)"
for name in a b c d e; do
    until_ok "test -e $work/$name.log" || fail "no log of pane $name"
done
view() { ctl query owner:construct | python3 -I -c 'import json, sys; print(sorted(str(n.get("rects")) for n in json.load(sys.stdin) if n["id"].startswith("construct-pane-") and not n["id"].endswith("-mirror")))'; }
until_ok 'test "$(view)" = "$(sleep 0.5; view)"' 40 || fail "the view of the panes does not rest"
[ -n "${SHOT:-}" ] && ctl capture "$SHOT" >/dev/null
view=$(view)

click_at "$(screen a 100 80)"
check "a click on the tilted pane a reaches its window at (100, 80)" \
    'until_ok "pressed_at a 100 80" 8'
sleep 0.6
check "the click does not move the view" 'test "$(view)" = "$view"'

until_ok 'test "$(focused "id:$(surface_of "-700, 2000")")" = True' 8
inject '[{"text": {"text": "a"}}]'
check "typing goes to the clicked pane a" 'until_ok "test \$(keys a) -ge 1" 8 && test "$(keys b)" = 0'
click_at "$(screen b 380 300)"
check "a click on the tilted pane b reaches its window at (380, 300)" \
    'until_ok "pressed_at b 380 300" 8'
a_keys=$(keys a)
until_ok 'test "$(focused "id:$(surface_of "700, 2000")")" = True' 8
inject '[{"text": {"text": "b"}}]'
check "typing goes to the clicked pane b, not to a" \
    'until_ok "test \$(keys b) -ge 1" 8 && test "$(keys a)" = "$a_keys"'

point=$(screen c 300 150)
# shellcheck disable=SC2086 # X and Y as two arguments
behind d ${point/, / } || fail "the test layout: pane d is not behind the point $point of c"
click_at "$point"
check "where c and d overlap, the nearer pane c gets the click" \
    'until_ok "pressed_at c 300 150" 8 && test "$(presses d)" = 0'

b_name=$(name_of "700, 2000")
b_k=$(index_of "700, 2000")
c_k=$(index_of "0, 1400")
until_ok 'labelled $b_k' 8
b_title=$(title_of "$b_k")
inject "[{\"pointer_move\": {\"position\": [$(screen b 240 180)]}}]"
check "the label follows the pointer over the window of pane b ($b_title)" \
    'until_ok "test -n \"$b_title\" && label_is \"$b_title\" && ! labelled $b_k && labelled $c_k" 8'

e_surface=$(surface_of "-3000, 0")
check "a pane that shows its back to the camera is hidden" \
    'until_ok "test \"\$(visible construct-pane-$e_surface)\" = False" 8'

a_presses=$(presses a)
a_name=$(name_of "-700, 2000")
before=$(pane_at "$a_name")
from=$(screen a 240 180)
inject "[{\"pointer_move\": {\"position\": [$from]}},
  {\"key\": {\"key\": \"Super_L\", \"state\": \"pressed\"}},
  {\"button\": {\"state\": \"pressed\", \"hold\": true}},
  {\"pointer_move\": {\"position\": [${from%%,*}, 300]}},
  {\"pointer_move\": {\"position\": [${from%%,*}, 250]}},
  {\"button\": {\"state\": \"released\"}},
  {\"key\": {\"key\": \"Super_L\", \"state\": \"released\"}}]"
until_ok 'test "$(pane_at "$a_name")" != "$before"' 20
check "a drag with the modifier over pane a reaches no window" 'test "$(presses a)" = "$a_presses"'
check "the drag with the modifier moves pane a" 'test "$(pane_at "$a_name")" != "$before"'
a_box=$(box "construct-pane-$(surface_of "$(pane_at "$a_name" | tr -d '[]')")")
from=$(pane_centre "$a_name")
inject "[{\"pointer_move\": {\"position\": [$from]}},
  {\"key\": {\"key\": \"Super_L\", \"state\": \"pressed\"}},
  {\"button\": {\"state\": \"pressed\", \"hold\": true}},
  {\"pointer_move\": {\"position\": [${from%%,*}, 200]}},
  {\"pointer_move\": {\"position\": [300, 240], \"output\": \"$second\"}},
  {\"button\": {\"state\": \"released\"}},
  {\"key\": {\"key\": \"Super_L\", \"state\": \"released\"}}]"
pane_at "$a_name" >/dev/null
a_home() { test "$(box "construct-pane-$(surface_of "$(pane_at "$a_name" | tr -d '[]')")")" = "$a_box"; }
check "a pane dropped off the output shows where it was again" 'until_ok a_home 20'
click_at "640, 60"
sleep 0.5
view=$(camera)
all_keys=$(cat "$work"/?.log | grep -c '^key')
inject '[{"shortcut": {"keys": "w"}}]'
walked() { test "$(camera)" != "$view"; }
check "after a click on the empty space, w walks" 'until_ok walked 20'
check "the walk key reaches no window" 'test "$(cat "$work"/?.log | grep -c "^key")" = "$all_keys"'

mesh_of() { ctl query "id:$1" | python3 -I -c 'import json, sys; m = json.load(sys.stdin)[0].get("mesh") or {}; print(len(m.get("depth") or []), any(abs(d) > 0.5 for d in m.get("depth") or []))'; }
b_node=construct-pane-$(surface_of "$(pane_at "$b_name" | tr -d '[]')")
if call settings.set '{"effects": ["wobbly"]}' >/dev/null; then
    from=$(pane_centre "$b_name")
    inject "[{\"pointer_move\": {\"position\": [$from]}},
  {\"key\": {\"key\": \"Super_L\", \"state\": \"pressed\"}},
  {\"button\": {\"state\": \"pressed\", \"hold\": true}},
  {\"pointer_move\": {\"position\": [$((${from%%,*} + 60)), 380]}},
  {\"pointer_move\": {\"position\": [$((${from%%,*} + 120)), 330]}}]"
    wiggle=0
    wobbles() {
        wiggle=$((wiggle + 1))
        inject "[{\"pointer_move\": {\"position\": [$((${from%%,*} + 120 - 30 * (wiggle % 2))), 330]}}]"
        bent=$(mesh_of "$b_node")
        mirror_bent=$(mesh_of "$b_node-mirror")
        test "${bent#* }" = True && test "${mirror_bent#* }" = True
    }
    until_ok wobbles 20
    [ -n "${SHOT_WOBBLE:-}" ] && ctl capture "$SHOT_WOBBLE" >/dev/null
    inject '[{"button": {"state": "released"}}, {"key": {"key": "Super_L", "state": "released"}}]'
else
    bent="refused"
    mirror_bent="refused"
fi
check "a dragged pane wobbles with depth: $bent" 'test "${bent#* }" = True'
check "the mirror image bends with its pane: $mirror_bent" 'test "${mirror_bent#* }" = True'
check "the wobble settles after the release" 'until_ok "test \"\$(mesh_of $b_node)\" = \"0 False\"" 20'

frames=$(mktemp -d /tmp/gate-frames.XXXXXX)
tmp_dirs+=("$frames")
click_at "640, 60"
sleep 0.5
inject '[{"shortcut": {"keys": "s"}}]'
until_ok 'test "$(camera)" = "$view"' 20 || fail "s walks back to the start point: $(camera)"
cue() { printf '{"frame": %s, "method": "%s", "params": %s}\n' "$1" "$2" "$3"; }
{
    cue 1 input.inject '{"events": [{"shortcut": {"keys": "w"}}]}'
    cue 2 methods.call '{"client": "construct", "method": "construct.save", "params": {"name": "k5-frame-1"}}'
    cue 3 methods.call '{"client": "construct", "method": "construct.save", "params": {"name": "k5-frame-2"}}'
} >"$frames/script"
"$bin/choractl" grant choractl input.inject methods.call methods.privileged >/dev/null || fail "the grant"
z_of() { sed -n '/^camera:/,/^radius:/s/^  z: //p' "$work/chora/constructs/$1.yaml"; }
camera >/dev/null
z_start=$(z_of k5-now)
check "choractl record writes one picture per frame" \
    'timeout 60 "$bin/choractl" record --frames 3 --out "$frames" --script "$frames/script" >/dev/null &&
     test "$(ls "$frames" | grep -c "^frame-0000[123].png$")" = 3'
rising() { python3 -I -c 'import sys; z = [float(a) for a in sys.argv[1:]]; sys.exit(not all(a < b for a, b in zip(z, z[1:])))' "$@"; }
at_rest() { test "$(camera)" = "$(sleep 0.5; camera)"; }
until_ok at_rest 40 || fail "the camera does not rest after the recording"
camera >/dev/null
z_end=$(z_of k5-now)
check "the camera walked part of its way in frames 1 and 2: $z_start, $(z_of k5-frame-1), $(z_of k5-frame-2), $z_end" \
    'rising "$z_start" "$(z_of k5-frame-1)" "$(z_of k5-frame-2)" "$z_end"'
inject '[{"shortcut": {"keys": "s"}}]'
until_ok 'test "$(camera)" = "$view"' 20 || fail "s walks back after the recording: $(camera)"
call settings.set '{"test_accept_injected_keys": false}' >/dev/null || fail "settings.set"
b_surface=$(surface_of "$(pane_at "$b_name" | tr -d '[]')")
click_at "$(pane_centre "$b_name")"
sleep 1
check "an injected click gives no window the keyboard without the test setting" \
    'test "$(focused "id:$b_surface")" != True && test "$(focused id:construct-look)" = True'

[ "$failed" = 0 ] || fail "direct input on the 3D base"
ok "direct input on the 3D base"
