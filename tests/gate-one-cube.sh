#!/bin/bash
# One cube (DB12): the cube lives in the construct, and every look turns
# it from inside a face without a full step out. xp has no cube of its own.
#
# Cells, one session each:
#   xp      the construct opens a cube of four xp faces. In use mode
#           Ctrl+Alt+Right and Ctrl+Alt+Left turn the cube of the construct
#           and the mode stays use; a Super+drag on the front face turns it
#           too. Every xp window stays a window of xp on a face after 20
#           turns (no lost window). Beat 5 of the playbook: Alt+Escape steps
#           out, Ctrl+Alt+Right turns to the next xp face, Return steps in,
#           and the xp shell of that face answers: a click on its Start
#           button opens the Start menu.
#   tiling  the same cube with chora-tiling on its faces: the turn keys turn
#           the cube in use mode, without a step out.
#   mc      the same with chora-mc on its faces. Not a default cell: chora-mc
#           fills one output (`--output` once), so a cube of mc faces fails
#           to start; it waits for a cube with a manager per face.
#   screen  xp on a screen has no cube: Ctrl+Alt+Right shows the next
#           desktop flat (no face node of a cube of xp ever shows), its
#           windows stay, and the source of chora-xp holds no cube module.
#
# Usage: tests/gate-one-cube.sh [CELL...]   (default: xp tiling screen)
#   BIN: directory with the binaries
# A cell runs in a child of this script, so each has a session of its own.
# An injected click counts as the person's (--test-injected-press-is-real,
# as in gate-construct-i3), so a click on Start reaches xp. `owners` lists
# each probe window with its owner (its output changes with its face);
# the face manager outlives its core, so the EXIT trap ends it.
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
if [ $# -ne 1 ] || [ "${ONE_CUBE_CHILD:-}" != 1 ]; then
    cells=("$@")
    [ ${#cells[@]} -gt 0 ] || cells=(xp tiling screen)
    for cell in "${cells[@]}"; do
        echo "== cell $cell"
        ONE_CUBE_CHILD=1 "$0" "$cell" || {
            echo "FAIL: cell $cell" >&2
            exit 1
        }
    done
    echo "ok: one cube: ${cells[*]}"
    exit 0
fi
cell=$1
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-xp chora-tiling chora-mc chora-probe
temp_config
work=$XDG_CONFIG_HOME
export PATH=$bin:$PATH
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}
export CHORA_TEST_FLAGS=--test-injected-press-is-real

call() { ctl call construct "$@"; }
inject() { echo "$1" | ctl inject >/dev/null || fail "inject $1"; }
key() { inject "[{\"shortcut\": {\"keys\": \"$1\"}}]"; }
plain() { inject "[{\"key\": {\"key\": \"$1\", \"state\": \"pressed\"}}, {\"key\": {\"key\": \"$1\", \"state\": \"released\"}}]"; }
listing() { call cube.list 2>/dev/null; }
cube_field() { listing | python3 -I -c "import json, sys; print(json.load(sys.stdin).get('$1'))" 2>/dev/null; }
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
face_width() { ctl query "id:construct-cube-face-$1" | python3 -I -c 'import json, sys; n = json.load(sys.stdin); print(round(n[0]["rects"]["HEADLESS-1"][2]) if n and n[0].get("rects", {}).get("HEADLESS-1") else 0)'; }
menu_open() { ctl query id:xp-menu | jq -e '.[0].visible == true' >/dev/null; }
owners() { windows | awk '{ print $1, $2 }'; }
end_managers() {
    local p
    for p in $(pgrep -f "chora-(xp|tiling|mc) --output" || true); do
        ! grep -qz "CHORA_SOCKET=$CHORA_SOCKET" "/proc/$p/environ" 2>/dev/null || kill "$p"
    done
}
cube_session() {
    local manager=$1
    mkdir -p "$work/chora"
    printf 'cube_manager: %s\n' "$manager" >"$work/chora/chora-construct.yaml"
    session_start 1280x800 -- "$bin/chora-construct"
    trap 'status=$?; end_managers; gate_cleanup $status' EXIT
    grant input.inject screen.capture
    ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
    call cube.open >/dev/null || fail "cube.open with $manager"
    until_ok all_up 120 || fail "the faces of $manager are not up: $(listing)"
    until_ok 'rests_on 0 use' 40 || fail "the cube does not rest on face 0 in use mode: $(listing)"
    if [ "$manager" = chora-xp ]; then
        until_ok 'test "$(bars)" = 4' 80 || fail "xp shows $(bars) taskbars on the faces"
    fi
    inject '[{"pointer_move": {"position": [640, 400]}}]'
}
bars() {
    local n=0 o
    for o in $(ctl outputs | python3 -I -c 'import json, sys; print(" ".join(o["name"] for o in json.load(sys.stdin) if o.get("virtual")))'); do
        [ "$(ctl query "id:xp-bar-$o" | python3 -I -c 'import json, sys; print(len(json.load(sys.stdin)))')" = 0 ] || n=$((n + 1))
    done
    echo "$n"
}
turn_key() {
    key "$1"
    until_ok "rests_on $2 use" 40 || fail "$cell: $1 did not turn the cube of the construct to face $2 in use mode: $(listing)"
}

case $cell in
xp)
    cube_session chora-xp
    for n in 1 2; do
        "$bin/chora-probe" window 40 120 200 --report >"$work/probe-$n.log" 2>&1 &
        pids+=($!)
        until_ok "test \"\$(windows | grep -c ' xp VIRTUAL')\" = $n" 80 || fail "probe $n came to no xp face: $(windows)"
    done
    before=$(owners)
    turn_key Ctrl+Alt+Right 1
    turn_key Ctrl+Alt+Left 0
    [ "$(owners)" = "$before" ] || fail "a turn key lost a window: $before -> $(owners)"
    ok "xp: Ctrl+Alt+Right and Ctrl+Alt+Left turn the cube of the construct in use mode, every window stays"
    inject '[{"pointer_move": {"position": [900, 300]}},
  {"key": {"key": "Super_L", "state": "pressed"}},
  {"button": {"state": "pressed", "hold": true}},
  {"pointer_move": {"position": [700, 300]}},
  {"pointer_move": {"position": [450, 300]}},
  {"pointer_move": {"position": [200, 300]}},
  {"button": {"state": "released"}},
  {"key": {"key": "Super_L", "state": "released"}}]'
    until_ok 'rests_on 1 use' 40 || fail "xp: a Super+drag to the left on the front face did not turn the cube of the construct to face 1: $(listing)"
    [ "$(owners)" = "$before" ] || fail "the Super+drag lost a window: $before -> $(owners)"
    tapped=0
    for _ in $(seq 10); do
        menu_open && tapped=1
        sleep 0.1
    done
    [ "$tapped" = 0 ] || fail "xp: the release of Super after the Super+drag that turned the cube opened the Start menu (ca-4)"
    ok "xp: a Super+drag on the front face turns the cube of the construct, in use mode"
    front=1
    for i in $(seq 20); do
        if [ $((i % 3)) = 0 ]; then
            k=Ctrl+Alt+Left
            front=$(((front + 3) % 4))
        else
            k=Ctrl+Alt+Right
            front=$(((front + 1) % 4))
        fi
        turn_key "$k" "$front"
        [ "$(owners)" = "$before" ] || fail "turn $i ($k) lost a window: $before -> $(owners)"
        windows | grep -q ' - *$' && fail "turn $i: a window shows on no output: $(windows)"
    done
    [ "$(windows | grep -c ' xp VIRTUAL')" = 2 ] || fail "after 20 turns the windows are not on xp faces: $(windows)"
    ok "xp: 20 turns of the cube lose no window, each stays a window of xp on a face"
    key Alt+Escape
    until_ok "rests_on $front navigate" 40 || fail "beat 5: Alt+Escape did not step out of the face: $(listing)"
    next=$(((front + 1) % 4))
    key Ctrl+Alt+Right
    until_ok "rests_on $next navigate" 40 || fail "beat 5: Ctrl+Alt+Right stood back did not turn to face $next: $(listing)"
    plain Return
    until_ok "rests_on $next use" 40 || fail "beat 5: Return did not step into face $next: $(listing)"
    until_ok "test \"\$(face_width $next)\" = 1280" 40 || fail "beat 5: face $next is not at 1:1 after the step in: $(face_width $next) px wide"
    out=$(listing | python3 -I -c "import json, sys; print(json.load(sys.stdin)['faces'][$next]['output'])")
    start=$(ctl query "id:xp-start-$out" | python3 -I -c 'import json, sys; n = json.load(sys.stdin); r = next(iter(n[0]["rects"].values()), None) if n else None; print(f"{round(r[0] + r[2] / 2)} {round(r[1] + r[3] / 2)}" if r else "")')
    [ -n "$start" ] || fail "beat 5: no Start button of xp on face $next ($out) shows on the screen"
    read -r sx sy <<<"$start"
    inject "[{\"pointer_move\": {\"position\": [$sx, $sy]}}, {\"click\": {}}]"
    until_ok menu_open 20 ||
        fail "beat 5: a click at $sx,$sy on the Start button of face $next did not open the Start menu of xp: start $(ctl query "id:xp-start-$out" | jq -c '.[0].rects'), menu $(ctl query id:xp-menu | jq -c '.[0].visible')"
    plain Escape
    until_ok '! menu_open' 20 || fail "beat 5: Escape did not close the Start menu of xp"
    [ "$(owners)" = "$before" ] || fail "beat 5 lost a window: $before -> $(owners)"
    ok "beat 5: step out, turn to the next xp face, step in, and the xp shell answers a click on Start"
    ;;
tiling | mc)
    cube_session "chora-$cell"
    turn_key Ctrl+Alt+Right 1
    turn_key Ctrl+Alt+Right 2
    turn_key Ctrl+Alt+Left 1
    ok "$cell: the turn keys turn the cube of the construct from inside a face, without a step out"
    ;;
screen)
    session_start 1280x800 -- "$bin/chora-xp"
    grant input.inject
    until_ok 'ctl query id:xp-start-HEADLESS-1 | grep -q xp-start' 80 || fail "xp on a screen shows no Start button"
    "$bin/chora-probe" window 40 120 200 --report >"$work/probe.log" 2>&1 &
    pids+=($!)
    until_ok 'windows | grep -q " xp HEADLESS-1"' 80 || fail "the probe window came to no xp screen: $(windows)"
    desk() { ctl call xp state.get | python3 -I -c 'import json, sys; print(json.load(sys.stdin)["desks"][0]["shown"])'; }
    [ "$(desk)" = "[1]" ] || fail "xp starts on the desktops $(desk)"
    key Ctrl+Alt+Right
    faces=0
    for _ in $(seq 40); do
        for f in 0 1; do
            [ "$(ctl query "id:xp-face-$f" | python3 -I -c 'import json, sys; print(len(json.load(sys.stdin)))')" = 0 ] || faces=1
        done
        [ "$(desk)" = "[2]" ] && break
        sleep 0.05
    done
    [ "$(desk)" = "[2]" ] || fail "screen: Ctrl+Alt+Right did not show desktop 2: $(desk)"
    [ "$faces" = 0 ] || fail "screen: xp drew a cube of its own (xp-face nodes) on Ctrl+Alt+Right"
    key Ctrl+Alt+Left
    until_ok 'test "$(desk)" = "[1]"' 20 || fail "screen: Ctrl+Alt+Left did not show desktop 1: $(desk)"
    windows | grep -q " xp HEADLESS-1" || fail "screen: the window is gone after the desktop switch: $(windows)"
    ok "screen: xp switches its desktops flat, with no cube of its own, and keeps its window"
    if [ -e "$repo/plugins/chora-xp/src/cube.rs" ] || grep -rqE '^(pub )?mod cube;' "$repo/plugins/chora-xp/src"; then
        fail "screen: chora-xp still holds a cube of its own (plugins/chora-xp/src/cube.rs)"
    fi
    ok "screen: the source of chora-xp holds no cube module; the one cube is the construct's"
    ;;
*) fail "no cell $cell" ;;
esac
