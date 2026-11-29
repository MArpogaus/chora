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
# where the window fits whole; xp may still move the window, so it stands when
# two looks 0.6 s apart agree.
#
# Both at scale 1 and at scale 2 (SIZES, default "1280x800 2560x1600@2"),
# ROUNDS times each (default 1).
#
# Usage: tests/gate-construct-drop.sh   BIN: directory with the binaries
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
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

until_ok() {
    for _ in $(seq "${2:-40}"); do
        eval "$1" && return 0
        sleep 0.25
    done
    return 1
}
call() { ctl call construct "$@"; }
inject() { echo "$1" | ctl inject >/dev/null || fail "inject $1"; }
key() { inject "[{\"shortcut\": {\"keys\": \"$1\"}}]"; }
virtuals() { ctl outputs | python3 -I -c 'import json, sys; print(" ".join(sorted(o["name"] for o in json.load(sys.stdin) if o.get("virtual"))))'; }
probe() {
    ctl query kind:surface | python3 -I -c '
import json, sys
for n in json.load(sys.stdin):
    if n["surface"].get("app_id") == "chora-probe":
        for out, r in n["rects"].items():
            print(n["id"], n.get("owner"), out, round(r[0]), round(r[1]), round(r[2]), round(r[3]))
            break
        else:
            print(n["id"], n.get("owner"), "-", 0, 0, 0, 0)'
}
pid_of() {
    python3 -I - "$CHORA_SOCKET" "$1" <<'EOF' | head -n 1
import os, sys
for pid in sorted(filter(str.isdigit, os.listdir("/proc")), key=int):
    try:
        cmd = open(f"/proc/{pid}/cmdline", "rb").read().split(b"\0")
        env = open(f"/proc/{pid}/environ", "rb").read().split(b"\0")
    except OSError:
        continue
    if cmd[0].endswith(sys.argv[2].encode()) and b"CHORA_SOCKET=" + sys.argv[1].encode() in env:
        print(pid)
EOF
}
box() { ctl query "id:$1" | python3 -I -c 'import json, sys; n = json.load(sys.stdin); r = n[0]["rects"].get("HEADLESS-1") if n else None; print(" ".join(str(round(v)) for v in r) if r else "")'; }
center() { ctl query "id:$1" | python3 -I -c 'import json, sys; r = next(iter(json.load(sys.stdin)[0]["rects"].values())); print(round(r[0] + r[2] / 2), round(r[1] + r[3] / 2))'; }

cat >"$work/chora-construct.yaml.tmp" <<CONFIG
terminal: exec chora-probe window 200 80 40 --report >$work/term.log 2>&1
CONFIG
mkdir -p "$work/chora"
mv "$work/chora-construct.yaml.tmp" "$work/chora/chora-construct.yaml"
session_start "$DROP_SIZE" -- "$bin/chora-construct"
end_cube_xp() {
    local xp
    xp=$(pid_of chora-xp)
    [ -z "$xp" ] || kill "$xp" 2>/dev/null
}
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
    until_ok 'a=$(box construct-cube-face-0); sleep 0.15; test "$a" = "$(box construct-cube-face-0)"' 40 ||
        fail "the front face does not stand still"
    read -r px py pw ph <<<"$(box "construct-pane-$term")"
    read -r fx fy fw fh <<<"$(box construct-cube-face-0)"
    to=${to:-[$((fx + fw / 2)),$((fy + fh / 4))]}
    from=[$((px + pw / 2)),$((py + ph / 2))]
    inject "[{\"pointer_move\": {\"position\": $from}}, {\"button\": {\"state\": \"pressed\", \"hold\": true}}, {\"pointer_move\": {\"position\": [$((px + pw / 2 + 20)), $((py + ph / 2))]}}, {\"pointer_move\": {\"position\": $to}}, {\"button\": {\"state\": \"released\"}}]"
    until_ok 'probe | grep -q "^$term xp $front0 "' 120 ||
        fail "the pane dropped on the front face did not come to xp there: $(probe) (drag $from to $to) notices: $(notices)"
}
stands() { local a; a=$(probe | grep "^$term "); sleep 0.6; [ "$a" = "$(probe | grep "^$term ")" ]; }
where() {
    until_ok stands 40 || fail "$1: the window does not stand still: $(probe)"
    read -r _ _ _ wx wy ww wh <<<"$(probe | grep "^$term ")"
}
near() {
    local dx=$(($1 - $3)) dy=$(($2 - $4))
    [ "${dx#-}" -le "$5" ] && [ "${dy#-}" -le "$5" ]
}
pull_out() {
    key Super+Alt+4
    until_ok 'probe | grep -q "^$term construct "' 40 || fail "$1: Super+Alt+4 did not pull the window out: $(probe)"
}

until_ok 'ctl query "id:xp-desk-0" | jq -e "length > 0" >/dev/null' 100 || fail "xp claims no face: $(virtuals)"
drop_pane
where "rcrr11-1"
dropped_x=$wx dropped_y=$wy
read -r want_x want_y <<<"$(python3 -I - "$fx" "$fy" "$fw" "$fh" "${to//[\[\]]/}" "$ww" <<'PY'
import sys
fx, fy, fw, fh = map(float, sys.argv[1:5])
tx, ty = map(float, sys.argv[5].split(","))
print(round((tx - fx) / fw * 1280 - float(sys.argv[6]) / 2), round((ty - fy) / fh * 800 - 12))
PY
)"
near "$wx" "$wy" "$want_x" "$want_y" 8 ||
    fail "rcrr11-1: the window dropped while xp starts is at $wx,$wy ${ww}x$wh, not at the drop point ($want_x,$want_y): $(probe)"
! notices | grep -q 'not onto that face' || fail "rcrr11-1: a window that lands at the drop is told '$(notices)'"
ok "rcrr11-1: a window dropped while xp starts lands at the drop point: $wx,$wy (drop point $want_x,$want_y), nothing told"

until_ok 'test "$(call cube.list | jq -r .mode)" = use' 40 || fail "after the drop the cube did not step in: $(call cube.list | jq -c .mode)"
pull_out "put back"
key Super+Alt+2
until_ok 'probe | grep -q "^$term xp $front0 "' 80 || fail "Super+Alt+2 did not put the window back: $(probe), notices: $(notices)"
where "put back"
near "$wx" "$wy" "$dropped_x" "$dropped_y" 2 || fail "put back: the window returned to $wx,$wy, not to where it was, $dropped_x,$dropped_y"
ok "put back: the window returns to where it was: $wx,$wy (was $dropped_x,$dropped_y)"

pull_out "settled drop"
key Alt+Escape
until_ok 'test "$(call cube.list | jq -r .mode)" = navigate' 40 || fail "Alt+Escape did not stand back"
drop_pane
where "settled drop"
near "$wx" "$wy" "$dropped_x" "$dropped_y" 2 ||
    fail "the same drop with xp settled is at $wx,$wy, but while xp starts at $dropped_x,$dropped_y"
ok "a drop while xp starts lands where the same drop with xp settled does: $wx,$wy (was $dropped_x,$dropped_y)"
