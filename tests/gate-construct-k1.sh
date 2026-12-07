#!/bin/bash
# Gate of step K1 of the construct track: a terminal pane takes typed
# text after a fly-in, pixel-sharp at 1:1. chora starts into
# chora-construct; foot becomes a pane; keys walk; Return flies into the
# pane; the injected text reaches foot; the output then shows the window,
# with no hint bar over it (dm-1, co-76),
# pixel for pixel as a capture of the window alone; Alt+Escape flies out;
# a walk during a drag keeps its place.
#
# Usage: tests/gate-construct-k1.sh   BIN: directory with the binaries
#   THEME  light (default) or dark
#   SHOTS  a directory that keeps the captures as construct-THEME-*.png
#   K1_RACE  1 (test only) skips the wait for the pane to move and the walk
#            to rest after each key, the wheel and the drag: the read
#            after it is then the race the waits close
# hint_boxes prints the boxes of the resting hint (Step back, All keys and
# its shadow), which stays over the pane after its 3 s (co-76), as the
# --outside flags of png-same.py.
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct
need foot
theme=${THEME:-light}
temp_config
work=$XDG_CONFIG_HOME
shots=${SHOTS:-$work}
mkdir -p "$work/chora" "$shots"
write_dark "$work/chora" "$theme"
: >"$work/chora/chora-construct.yaml"

# A debug core on the software renderer takes longer than a frame for the
# fog and a pane; the watchdog would take their shaders away (as
# tests/xp.sh). The frame rate of the space is the gate of K3, not this.
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}
session_start 1280x800 -- "$bin/chora-construct"
grant screen.capture input.inject
shot() { ctl capture "$@" >/dev/null || fail "capture $*"; }
key() { echo "[{\"shortcut\": {\"keys\": \"$1\"}}]" | ctl inject || fail "inject $1"; }
# The JSON of the first node of a selector, as python sees it.
node() { ctl query "$1" | python3 -I -c "import json, sys; n = json.load(sys.stdin); print($2 if n else '')"; }

ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
shot "$shots/construct-$theme-space.png"

foot -f "DejaVu Sans Mono:size=10" sh -c \
    "echo 'chora-construct K1: type a line'; read line; printf %s \"\$line\" >$work/typed; echo \"got: \$line\"; sleep 600" &
pids+=($!)
ctl wait --timeout 10 'kind:surface owner:construct' >/dev/null || fail "foot became no pane"
surface=$(node 'kind:surface owner:construct' 'n[0]["id"]')
pane=construct-pane-$surface
sleep 1
before=$(node "id:$pane" 'n[0]["rects"]')
[ -n "$before" ] || fail "the pane $pane does not show"
shot "$shots/construct-$theme-pane.png"
ok "foot is the pane $pane at $before"

quiet() { ctl call construct state.get "{}" | python3 -I -c "import json, sys; sys.exit(1 if json.load(sys.stdin)['busy'] else 0)"; }
rects() { node "id:$pane" 'n[0]["rects"]'; }
rest_after_move() {
    [ -n "${K1_RACE:-}" ] && return
    # shellcheck disable=SC2016
    until_ok '[ "$(rects)" != "$2" ]' 80 || fail "$1 did not move the pane from $2"
    until_ok quiet 80 || fail "$1 did not come to rest: $(ctl call construct state.get '{}')"
}
step() {
    local from
    from=$(rects)
    key "$1"
    rest_after_move "the walk after $1" "$from"
}
for k in e e e a a s s; do step "$k"; done
after=$(node "id:$pane" 'n[0]["rects"]')
[ "$after" != "$before" ] || fail "the walk did not move the pane: $after"
shot "$shots/construct-$theme-walk.png"
ok "the walk moved the pane to $after"

key Return
sleep 1
[ "$(node "id:$surface" 'n[0]["opacity"]')" = 1.0 ] || fail "the fly-in did not show the window"
# shellcheck disable=SC2028 # \n is the JSON escape, for the core
echo '[{"text": {"text": "hello construct\n"}}]' | ctl inject || fail "inject text"
for _ in $(seq 30); do
    [ -s "$work/typed" ] && break
    sleep 0.1
done
[ "$(cat "$work/typed" 2>/dev/null)" = "hello construct" ] || fail "foot got: $(cat "$work/typed" 2>/dev/null)"
ok "after the fly-in, foot took the typed text"

hint_boxes() {
    ctl query '*' | python3 -I -c '
import json, sys
for n in json.load(sys.stdin):
    if n["id"].startswith("construct-hint"):
        for r in (n.get("rects") or {}).values():
            print("--outside", ",".join(str(v) for v in r))'
}
compare_with_window() {
    local boxes
    shot "$shots/construct-$theme-flown.png"
    shot --node "$surface" "$work/window.png"
    boxes=$(hint_boxes)
    # shellcheck disable=SC2086 # the flags of hint_boxes split on purpose
    diff=$(python3 -I "$repo/tests/png-same.py" "$shots/construct-$theme-flown.png" "$work/window.png" $boxes) ||
        fail "compare: $diff"
    [ "$diff" = "0 0" ]
}
for _ in $(seq 20); do
    compare_with_window && break
    sleep 0.5
done
[ "$diff" = "0 0" ] || fail "the output differs from the window alone outside the resting hint: $diff (pixels, worst channel)"
[ -z "$(hint_boxes)" ] || fail "dm-1: a hint bar shows over the pane that has the keyboard: $(hint_boxes)"
ok "the output shows the window at 1:1, pixel for pixel, with no hint bar over it (dm-1)"

help_words() { ctl query '*' | python3 -I -c 'import json, sys; print("|".join(n["text"] for n in json.load(sys.stdin) if n["id"].startswith("construct-help") and n.get("text")))'; }
help_shown() { [ "$(node id:construct-help 'n[0].get("opacity")')" = 1.0 ]; }
key Super+F1
for _ in $(seq 24); do
    help_shown && break
    sleep 0.25
done
help_shown || fail "co-76: Super+F1 in the pane shows no key list"
help_words | grep -q "Step back out of a pane" || fail "co-76: the key list in the pane does not name the way out: $(help_words)"
key Super+F1
for _ in $(seq 24); do
    help_shown || break
    sleep 0.25
done
! help_shown || fail "co-76: Super+F1 does not close the key list in the pane"
ok "the key list in the pane names the way out (co-76)"

key Alt+Escape
for _ in $(seq 24); do
    [ "$(node id:construct-look 'n[0]["focused"]')" = True ] && break
    sleep 0.25
done
[ "$(node id:construct-look 'n[0]["focused"]')" = True ] || fail "Alt+Escape did not fly out: the walk has no keyboard"
for _ in $(seq 24); do
    back=$(node "id:$pane" 'n[0]["rects"]')
    [ "$back" = "$after" ] && break
    sleep 0.25
done
[ "$back" = "$after" ] || fail "the fly-out did not return to the pose before: $back, not $after"
shot "$shots/construct-$theme-out.png"
ok "Alt+Escape flew out, and the walk has the keyboard again"

# The mouse: the wheel walks, a drag looks, a click on the pane flies in.
before=$(rects)
echo '[{"pointer_move": {"position": [100, 700]}}, {"scroll": {"dy": -60}}]' | ctl inject || fail "inject scroll"
rest_after_move "the wheel" "$before"
after=$(rects)
[ "$after" != "$before" ] || fail "the wheel did not walk"
echo '[{"pointer_move": {"position": [100, 700]}}, {"button": {"state": "pressed"}},
  {"pointer_move": {"position": [160, 700]}}, {"button": {"state": "released"}}]' | ctl inject ||
    fail "inject drag"
rest_after_move "the drag" "$after"
width() { node "id:$pane" 'round(list(n[0]["rects"].values())[0][2])'; }
wide=$(width)
from=$(rects)
echo '[{"pointer_move": {"position": [100, 700]}}, {"button": {"state": "pressed"}},
  {"pointer_move": {"position": [70, 700]}}]' | ctl inject || fail "inject drag"
rest_after_move "the drag left" "$from"
step w
step w
from=$(rects)
echo '[{"pointer_move": {"position": [100, 700]}}, {"button": {"state": "released"}}]' | ctl inject ||
    fail "inject drag back"
rest_after_move "the drag back" "$from"
[ "$(width)" -gt "$wide" ] || fail "the walk during the drag was lost: width $wide, then $(width)"
ok "a walk during a drag stays: the pane grew from $wide to $(width)"
centre=$(node "id:$pane" '"%d, %d" % (lambda r: (r[0] + r[2] / 2, r[1] + r[3] / 2))(list(n[0]["rects"].values())[0])')
[ -n "$centre" ] || fail "the pane left the view after the drag"
echo "[{\"pointer_move\": {\"position\": [$centre]}}, {\"click\": {}}]" | ctl inject || fail "inject click"
sleep 1
[ "$(node "id:$surface" 'n[0]["opacity"]')" = 1.0 ] || fail "a click on the pane at $centre did not fly in"
ok "the wheel walked, a drag looked, and a click at $centre flew into the pane"
