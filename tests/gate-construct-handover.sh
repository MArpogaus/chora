#!/bin/bash
# Gate of the handover into the cube (co-majors r1): no lost window, no
# stray keys.
#
# 1. co-83: two terminals that Super+T started in the empty space are
#    panes, each as large as the screen. Super+C stands the cube back with
#    both beside it; a step in with Return brings the camera to the front
#    face, where the panes would stand behind the face and show nowhere.
#    After the step in each of the two windows is a window of xp on a face
#    (the count per face is two in all) and has its entry in the taskbar of
#    xp (`open` of its state); no pane of the construct stays covered by
#    the face. The cell counts the windows before and after: two panes
#    before, two windows on faces after.
# 2. co-84: a terminal that fills the screen has the keyboard (the camera
#    flew into its pane). Super+C opens the cube stood back with the pane
#    beside it and Super+T starts a second terminal, whichever of the two
#    is the one in focus: the construct binds both, so a full-screen
#    client sees neither key (the terminal reports its keys to a file and
#    holds no Super+C and no Super+T).
#
# 3. co-82: terminals started with Super+T while the cube stands back (the
#    overview) are on faces and in the taskbar after the step in (cell co82).
#
# Both at 1280x800 and at 2560x1440@2, the size of the swarm (SIZES).
#
# Usage: tests/gate-construct-handover.sh   BIN: directory with the binaries
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-xp chora-probe
need foot
need jq
if [ -z "${HANDOVER_SIZE:-}" ]; then
    for size in ${SIZES:-1280x800 2560x1440@2}; do
        for cell in co83 co84 co82; do
            HANDOVER_SIZE=$size HANDOVER_CELL=$cell "$0" || fail "cell $cell at $size"
        done
    done
    ok "no window is lost into the cube and no key reaches a full-screen client"
    exit 0
fi
temp_config
work=$XDG_CONFIG_HOME
export PATH=$bin:$PATH
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}

call() { ctl call construct "$@"; }
key() { echo "[{\"shortcut\": {\"keys\": \"$1\"}}]" | ctl inject >/dev/null || fail "inject $1"; }
virtuals() { ctl outputs | jq -r '[.[] | select(.virtual) | .name] | sort | join(" ")'; }
windows() { ctl query kind:surface | jq -r '[.[] | select(.surface.app_id == "term") | .owner] | group_by(.) | map("\(.[0]):\(length)") | join(" ")'; }
count_of() { windows | tr ' ' '\n' | sed -n "s/^$1://p" | head -n 1 | grep . || echo 0; }
on_faces() { ctl query kind:surface | jq -r '.[] | select(.surface.app_id == "term" and .owner == "xp") | (.rects | keys | join(","))'; }
taskbar() { ctl query owner:xp | jq -r '[.[].id | capture("^xp-task-(?<s>s[0-9]+)") | .s] | unique | length'; }

mkdir -p "$work/chora"
cat >"$work/chora/chora-construct.yaml" <<CONFIG
terminal: foot -a term -o pad=12x12 sh -c 'stty -icanon -echo; cat >>$work/typed'
CONFIG
start() {
    session_start "$HANDOVER_SIZE" -- "$bin/chora-construct"
    trap 'status=$?; end_cube_xp; gate_cleanup $status' EXIT
    grant input.inject screen.capture
    ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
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
end_cube_xp() {
    local xp
    xp=$(pid_of chora-xp)
    [ -z "$xp" ] || kill "$xp" 2>/dev/null
}
start
want_two() {
    until_ok 'test "$(count_of construct)" = 2' 80 || fail "$1: two Super+T started no two panes: $(windows)"
}

mode() { call cube.list 2>/dev/null | jq -r .mode; }
look_shown() { ctl query id:construct-look | jq -e '.[0].visible' >/dev/null; }
typed() { od -An -c "$work/typed" 2>/dev/null | tr -d ' \n'; }

if [ "$HANDOVER_CELL" = co84 ]; then
    key Super+t
    until_ok 'test "$(count_of construct)" = 1' 80 || fail "co-84: Super+T started no pane: $(windows)"
    settle
    key Super+c
    until_ok 'test "$(mode)" = navigate' 80 || fail "co-84: Super+C opened no cube stood back: $(mode)"
    until_ok 'ctl query "id:xp-desk-0" | jq -e "length > 0" >/dev/null' 100 || fail "co-84: xp claims no face"
    call pane.fly '{"name": "term"}' >/dev/null || fail "co-84: pane.fly"
    until_ok '! look_shown' 40 || fail "co-84: the camera did not fly into the full-screen pane"
    echo '[{"text": {"text": "k"}}]' | ctl inject >/dev/null
    until_ok 'test -n "$(typed)"' 40 || fail "co-84: the terminal of the pane takes no typed text"
    base=$(typed)
    key Super+c
    until_ok 'look_shown' 40 ||
        fail "co-84: Super+C with a full-screen terminal focused and the cube open did nothing (the camera stays in the pane, cube $(mode))"
    [ "$(typed)" = "$base" ] || fail "co-84: Super+C reached the terminal: '$base' became '$(typed)'"
    call pane.fly '{"name": "term"}' >/dev/null || fail "co-84: pane.fly again"
    until_ok '! look_shown' 40 || fail "co-84: the camera did not fly into the pane again"
    key Super+t
    until_ok 'test "$(count_of construct)" = 2' 80 || fail "co-84: Super+T with a full-screen terminal focused started no terminal: $(windows)"
    [ "$(typed)" = "$base" ] || fail "co-84: Super+T reached the terminal: '$base' became '$(typed)'"
    key Super+c
    until_ok 'look_shown' 40 || fail "co-84: Super+C in the second full-screen pane did nothing"
    settle
    key Return
    until_ok 'test "$(mode)" = use' 40 || fail "co-84: Return did not step in: $(mode)"
    settle
    key Super+c
    until_ok 'test "$(mode)" = navigate' 40 || fail "co-84: Super+C in a face with the cube open did nothing (mode $(mode))"
    [ "$(typed)" = "$base" ] || fail "co-84: a key reached the terminal: '$base' became '$(typed)'"
    ok "co-84: Super+C stands back and Super+T starts a terminal with a full-screen client focused, and no key reaches it"
    exit 0
fi

if [ "$HANDOVER_CELL" = co82 ]; then
    key Super+c
    until_ok 'test "$(mode)" = navigate' 80 || fail "co-82: Super+C opened no cube stood back: $(mode)"
    until_ok 'ctl query "id:xp-desk-0" | jq -e "length > 0" >/dev/null' 100 || fail "co-82: xp claims no face"
    key Super+t
    until_ok 'test "$(count_of construct)" = 1' 80 || fail "co-82: the first Super+T in the overview started no pane: $(windows)"
    key Super+t
    want_two co-82
    key Super+c
    until_ok 'look_shown' 40 || fail "co-82: Super+C did not bring the camera back to the overview (mode $(mode))"
    settle
    before=$(windows)
    key Return
    until_ok 'test "$(mode)" = use' 40 || fail "co-82: Return did not step in: $(mode)"
    until_ok 'test "$(on_faces | wc -l)" = 2 && test "$(taskbar)" = 2' 120 ||
        fail "co-82: two terminals in the overview ($before), after the step in $(windows) on faces [$(on_faces | tr '\n' ' ')] and $(taskbar) in the taskbar of xp"
    [ "$(count_of construct)" = 0 ] || fail "co-82: a pane stays behind the face: $(windows)"
    ok "co-82: two terminals of the overview are on faces and in the taskbar after the step in (before: $before)"
    exit 0
fi

key Super+t
until_ok 'test "$(count_of construct)" = 1' 80 || fail "co-83: the first Super+T started no pane: $(windows)"
key Super+t
want_two co-83
key Super+c
until_ok 'test "$(virtuals | wc -w)" = 4' 80 || fail "co-83: Super+C opened no cube: $(virtuals)"
until_ok 'test "$(call cube.list 2>/dev/null | jq -r .mode)" = navigate' 40 || fail "co-83: Super+C did not stand back"
until_ok 'ctl query "id:xp-desk-0" | jq -e "length > 0" >/dev/null' 100 || fail "co-83: xp claims no face: $(virtuals)"
settle
before=$(windows)
key Return
until_ok 'test "$(call cube.list 2>/dev/null | jq -r .mode)" = use' 40 || fail "co-83: Return did not step in"
until_ok 'test "$(on_faces | wc -l)" = 2 && test "$(taskbar)" = 2' 120 ||
    fail "co-83: two windows before the step in ($before), after it $(windows) on faces [$(on_faces | tr '\n' ' ')] and $(taskbar) in the taskbar of xp (a window is lost behind the face)"
[ "$(count_of construct)" = 0 ] || fail "co-83: a pane of the construct stays behind the face: $(windows)"
ok "co-83: two windows before the step in, two on faces and two in the taskbar after (before: $before)"
