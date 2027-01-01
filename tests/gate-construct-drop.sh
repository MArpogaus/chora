#!/bin/bash
# Gate of the place of a window that the person drops onto a face (co-drop
# r1, rcrr11-1): a window lands where it was dropped, also when the face
# manager is still starting, and a put back returns it to where it was.
#
# 1. The Terminal row of the start card makes a pane; Super+C opens the cube
#    stood back, and at once, with xp still starting, the pane is dragged onto the
#    middle of the front face. The window comes to xp on that face with
#    the middle of its title bar at the drop point (2 px), the construct
#    tells no `did not place`, and the cube steps in (rcr5-2).
# 2. The told Super+Alt+4 pulls the window out and the told Super+Alt+2
#    puts it back: its top left is where the drop left it (2 px).
#
# The drop goes to the manager whose claim holds the point, so the pane is
# dragged as soon as xp claims a face, while it still starts and answers no
# call. The drop point is the middle of the face width and a quarter down it,
# where the window fits whole. xp first shows a window that it gets at a place
# of its own, and moves it when the construct asks for that a moment later, so
# the gate waits until the window stands at the wanted place, not only until
# two looks agree.
#
# Both at scale 1 and at scale 2 (SIZES, default "1280x800 2560x1600@2"),
# ROUNDS times each (default 1).
#
# Usage: tests/gate-construct-drop.sh   BIN: directory with the binaries
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
. "$(dirname "$0")/construct-lib.sh"
need_bins chora choractl chora-construct chora-xp chora-probe
if [ -z "${DROP_SIZE:-}" ]; then
    for size in ${SIZES:-1280x800 2560x1600@2}; do
        for round in $(seq "${ROUNDS:-1}"); do
            DROP_SIZE=$size "$0" || fail "round $round at $size"
        done
    done
    ok "a drop lands where it was dropped, and a put back returns it there"
    exit 0
fi
temp_config
work=$XDG_CONFIG_HOME
export PATH=$bin:$PATH
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}

probe() { probe_windows; }

cat >"$work/chora-construct.yaml.tmp" <<CONFIG
terminal: exec chora-probe window 200 80 40 --report >$work/term.log 2>&1
CONFIG
mkdir -p "$work/chora"
mv "$work/chora-construct.yaml.tmp" "$work/chora/chora-construct.yaml"
session_start "$DROP_SIZE" -- "$bin/chora-construct"
trap 'status=$?; end_cube_xp; gate_cleanup $status' EXIT
grant input.inject screen.capture
ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
start_notify

until_ok 'ctl query id:construct-start-row-0 | jq -e ".[0].rects | length > 0" >/dev/null' 40 ||
    fail "no start card with its Terminal row on the empty floor"
read -r x y <<<"$(center construct-start-row-0)"
inject "[{\"pointer_move\": {\"position\": [$x, $y]}}, {\"click\": {}}]"
until_ok 'probe | grep -q " construct "' 100 || fail "the Terminal row started no pane: $(probe)"
read -r term _ <<<"$(probe | head -n 1)"
key Super+c
until_ok 'test "$(virtuals | wc -w)" = 4' || fail "Super+C opened no cube: $(virtuals)"
until_ok 'test "$(call cube.list 2>/dev/null | jq -r .mode)" = navigate' 40 || fail "Super+C did not stand back"
# shellcheck disable=SC2034 # read by the until_ok codes
front0=$(call cube.list | jq -r '.faces[0].output')

to=
drop_pane() {
    until_ok 'test -n "$(box "construct-pane-$term")" && test -n "$(box construct-cube-face-0)"' 40 ||
        fail "stood back, the pane of $term or the front face do not show"
    settled 'box construct-cube-face-0; box "construct-pane-$term"' 40
    read -r px py pw ph <<<"$(box "construct-pane-$term")"
    read -r fx fy fw fh <<<"$(box construct-cube-face-0)"
    to=${to:-[$((fx + fw / 2)),$((fy + fh / 4))]}
    from=[$((px + pw / 2)),$((py + ph / 2))]
    inject "[{\"pointer_move\": {\"position\": $from}}, {\"button\": {\"state\": \"pressed\", \"hold\": true}}, {\"pointer_move\": {\"position\": [$((px + pw / 2 + 20)), $((py + ph / 2))]}}, {\"pointer_move\": {\"position\": $to}}, {\"button\": {\"state\": \"released\"}}]"
    until_ok 'probe | grep -q "^$term xp $front0 "' 120 ||
        fail "the pane dropped on the front face did not come to xp there: $(probe) (drag $from to $to) notices: $(notices)"
}
near() {
    local dx=$(($1 - $3)) dy=$(($2 - $4))
    [ "${dx#-}" -le "$5" ] && [ "${dy#-}" -le "$5" ]
}
look() { read -r _ _ _ wx wy ww wh <<<"$(probe | grep "^$term ")"; }
stands_at() {
    until_ok "look; near \"\$wx\" \"\$wy\" $1 $2 $3" 40 || return 1
    settled 'probe | grep "^$term "' 40
    look
    near "$wx" "$wy" "$1" "$2" "$3"
}
pull_out() {
    key Super+Alt+4
    until_ok 'probe | grep -q "^$term construct "' 40 || fail "$1: Super+Alt+4 did not pull the window out: $(probe)"
}

until_ok 'ctl query "id:xp-desk-0" | jq -e "length > 0" >/dev/null' 100 || fail "xp claims no face: $(virtuals)"
drop_pane
settled 'probe | grep "^$term "' 40
look
read -r want_x want_y <<<"$(python3 -I - "$fx" "$fy" "$fw" "$fh" "${to//[\[\]]/}" "$ww" <<'PY'
import sys
fx, fy, fw, fh = map(float, sys.argv[1:5])
tx, ty = map(float, sys.argv[5].split(","))
print(round((tx - fx) / fw * 1280 - float(sys.argv[6]) / 2), round((ty - fy) / fh * 800 - 12))
PY
)"
stands_at "$want_x" "$want_y" 8 ||
    fail "rcrr11-1: the window dropped while xp starts is at $wx,$wy ${ww}x$wh, not at the drop point ($want_x,$want_y): $(probe)"
dropped_x=$wx dropped_y=$wy
! notices | grep -q 'not onto that face' || fail "rcrr11-1: a window that lands at the drop is told '$(notices)'"
ok "rcrr11-1: a window dropped while xp starts lands at the drop point: $wx,$wy (drop point $want_x,$want_y), nothing told"

until_ok 'test "$(call cube.list | jq -r .mode)" = use' 40 || fail "after the drop the cube did not step in: $(call cube.list | jq -c .mode)"
pull_out "put back"
key Super+Alt+2
until_ok 'probe | grep -q "^$term xp $front0 "' 80 || fail "Super+Alt+2 did not put the window back: $(probe), notices: $(notices)"
stands_at "$dropped_x" "$dropped_y" 2 || fail "put back: the window returned to $wx,$wy, not to where it was, $dropped_x,$dropped_y"
ok "put back: the window returns to where it was: $wx,$wy (was $dropped_x,$dropped_y)"

pull_out "settled drop"
key Alt+Escape
until_ok 'test "$(call cube.list | jq -r .mode)" = navigate' 40 || fail "Alt+Escape did not stand back"
drop_pane
stands_at "$dropped_x" "$dropped_y" 2 ||
    fail "the same drop with xp settled is at $wx,$wy, but while xp starts at $dropped_x,$dropped_y"
ok "a drop while xp starts lands where the same drop with xp settled does: $wx,$wy (was $dropped_x,$dropped_y)"
