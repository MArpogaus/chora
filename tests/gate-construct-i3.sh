#!/bin/bash
# Gate of the single focus holder in a face of the cube (invariant I3 of
# tests/acts, persona round 5): the construct opens the cube, one click
# lands on the desktop of the xp face, and then exactly one of construct and
# xp says it holds the focus in `state.get` (xp, which has the node of its
# icons focused; the construct must say nobody).
# No window that shows false holds the keys with the cube open, and a key
# typed after the click reaches no such window (co-46).
#
# 2. Flown into a pane (use mode), a window that opens at the side and a click
#    on its pane (co-click r1, rco17-1, the same family as co-43 and co-50):
#    the keyboard goes where the camera is. The click flies the camera into
#    that pane, as it does in navigate mode, and a key typed then reaches the
#    window that shows, never the window of the pane the camera left. The
#    core takes an injected press as real (--test-injected-press-is-real),
#    as a hand's click gives the window under it the keyboard; a click that
#    the core did not take is made again. The window with the keyboard is
#    the one the camera shows when it lies over the middle of the output
#    (the window that the camera is in shows there at 1:1).
#
# Usage: tests/gate-construct-i3.sh   BIN: directory with the binaries
# shellcheck disable=SC2016,SC2034 # until_ok evaluates its code later; front0 is read there
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-xp chora-probe
temp_config
work=$XDG_CONFIG_HOME
mkdir -p "$work/chora"
cat >"$work/chora/chora-construct.yaml" <<CONFIG
terminal: exec chora-probe window 200 80 40 --report >$work/term.log 2>&1
CONFIG
export PATH=$bin:$PATH
export CHORA_TEST_FLAGS=--test-injected-press-is-real

until_ok() {
    for _ in $(seq "${2:-40}"); do
        eval "$1" && return 0
        sleep 0.25
    done
    return 1
}
surface_held() { ctl call construct state.get '{}' | python3 -I -c 'import json, sys; sys.exit(0 if json.load(sys.stdin)["focus"].get("surface") else 1)'; }
holder() { ctl call "$1" state.get '{}' | python3 -I -c 'import json, sys; print(json.load(sys.stdin)["focus"].get("holder") or "-")'; }

session_start 1280x800 -- "$bin/chora-construct"
grant input.inject screen.capture
ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
"$bin/chora-probe" window 200 100 50 --report >"$XDG_CONFIG_HOME/pane.log" 2>&1 &
pids+=($!)
until_ok 'ctl call construct window.list | grep -q "\"surface\""' 80 || fail "the window of the probe became no pane: $(cat "$XDG_CONFIG_HOME/pane.log")"
until_ok 'surface_held || { echo "[{\"pointer_move\": {\"position\": [640, 400]}}, {\"click\": {}}]" | ctl inject >/dev/null; false; }' 40 || fail "the click on the pane gave the construct no window focus: $(ctl call construct state.get "{}")"
ctl call construct cube.open >/dev/null || fail "cube.open failed"
until_ok 'ctl query id:xp-bar-VIRTUAL-1 | grep -q xp-bar' 80 || fail "xp shows no taskbar on the front face"
until_ok 'ctl call construct state.get "{}" | python3 -I -c "import json, sys; sys.exit(1 if json.load(sys.stdin)[\"busy\"] else 0)"' 80 || fail "the cube is still busy: $(ctl call construct state.get "{}")"
hidden_holder() { ctl call construct state.get '{}' | python3 -I -c 'import json, sys; d = json.load(sys.stdin); hidden = {w["surface"] for w in d["windows"] if not w["shown"]}; sys.exit(0 if d["focus"].get("surface") in hidden else 1)'; }
! hidden_holder || fail "the cube is open over the window of the pane and that window, shown false, holds the keys: $(ctl call construct state.get "{}")"
click_xp() { echo '[{"pointer_move": {"position": [40, 30]}}, {"click": {}}]' | ctl inject >/dev/null; }
click_xp
until_ok 'false' 1
echo '[{"key": {"key": "x", "state": "pressed"}}, {"key": {"key": "x", "state": "released"}}]' | ctl inject >/dev/null
until_ok 'false' 4
! grep -q '^key' "$XDG_CONFIG_HOME/pane.log" || fail "a key reached the window of the pane, which the cube hides (shown false): $(cat "$XDG_CONFIG_HOME/pane.log") $(ctl call construct state.get "{}")"
both=0
for _ in $(seq 40); do
    construct=$(holder construct)
    xp=$(holder xp)
    if [ "$construct" != - ] && [ "$xp" != - ]; then
        both=$((both + 1))
    else
        both=0
    fi
    if [ "$both" -ge 3 ]; then
        fail "construct and xp each say they hold the focus after a click in the xp face with a window in a pane (construct: $construct, xp: $xp)"
    fi
    [ "$xp" != - ] && [ "$construct" = - ] && break
    until_ok 'false' 1
done
ok "one focus holder after a click in the xp face with a window in a pane (construct: $construct, xp: $xp)"

call() { ctl call construct "$@"; }
inject() { echo "$1" | ctl inject >/dev/null || fail "inject $1"; }
key() { inject "[{\"shortcut\": {\"keys\": \"$1\"}}]"; }
plain() { inject "[{\"key\": {\"key\": \"$1\", \"state\": \"pressed\"}}, {\"key\": {\"key\": \"$1\", \"state\": \"released\"}}]"; }
keys_in() { grep -c '^key' "$1" 2>/dev/null || true; }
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
box() { ctl query "id:$1" | python3 -I -c 'import json, sys; n = json.load(sys.stdin); r = n[0]["rects"].get("HEADLESS-1") if n else None; print(" ".join(str(round(v)) for v in r) if r else "")'; }
center() { ctl query "id:$1" | python3 -I -c 'import json, sys; r = next(iter(json.load(sys.stdin)[0]["rects"].values())); print(round(r[0] + r[2] / 2), round(r[1] + r[3] / 2))'; }
no_hint_bar() { ctl query '*' | python3 -I -c 'import json, sys; sys.exit(1 if any(n["id"].startswith("construct-hint") and n.get("rects") for n in json.load(sys.stdin)) else 0)'; }
prop() { ctl query "id:$1" | python3 -I -c "import json, sys; n = json.load(sys.stdin); print(n[0].get('$2', False) if n else 'gone')"; }
quiet() { call state.get '{}' | python3 -I -c 'import json, sys; sys.exit(1 if json.load(sys.stdin)["busy"] else 0)'; }
mode() { call cube.list 2>/dev/null | python3 -I -c 'import json, sys; print(json.load(sys.stdin)["mode"])'; }
core_focus() { ctl query '*' | python3 -I -c 'import json, sys; print("\n".join(n["id"] for n in json.load(sys.stdin) if n.get("focused")))'; }
shown_holder() {
    ctl query kind:surface | python3 -I -c '
import json, sys
for n in json.load(sys.stdin):
    if n.get("focused"):
        r = n["rects"].get("HEADLESS-1")
        sys.exit(0 if r and r[0] < 640 < r[0] + r[2] and r[1] < 400 < r[1] + r[3] else 1)
sys.exit(1)'
}
ctl call construct cube.close >/dev/null || fail "co-click: cube.close"
python3 -I - "$CHORA_SOCKET" <<'PY'
import os, signal, sys
for pid in filter(str.isdigit, os.listdir("/proc")):
    try:
        cmd = open(f"/proc/{pid}/cmdline", "rb").read().split(b"\0")
        env = open(f"/proc/{pid}/environ", "rb").read().split(b"\0")
    except OSError:
        continue
    if cmd[0].endswith(b"chora-probe") and b"CHORA_SOCKET=" + sys.argv[1].encode() in env:
        os.kill(int(pid), signal.SIGTERM)
PY
until_ok 'test -z "$(probe)"' 40 || fail "co-click: the probe windows did not end: $(probe)"
until_ok 'ctl query id:construct-start-row-0 | python3 -I -c "import json, sys; n = json.load(sys.stdin); sys.exit(0 if n and n[0][\"rects\"] else 1)"' 40 ||
    fail "co-click: no start card with its Terminal row on the empty floor: $(call construct.list | python3 -I -c 'import json, sys; print([p["name"] for p in json.load(sys.stdin)["panes"]])')"
read -r x y <<<"$(center construct-start-row-0)"
inject "[{\"pointer_move\": {\"position\": [$x, $y]}}, {\"click\": {}}]"
until_ok 'probe | grep -q " construct "' 100 || fail "co-click: the Terminal row started no pane: $(probe)"
read -r term _ <<<"$(probe | head -n 1)"
until_ok 'core_focus | grep -qx "$term" && no_hint_bar' 40 || fail "co-click: the pane of the Terminal row has no keyboard, or a hint bar shows over it (dm-1): $(core_focus | tr '\n' ' ')"
key Super+c
until_ok 'test "$(mode)" = navigate' 40 || fail "co-click: Super+C did not stand back: $(call cube.list 2>&1 | head -c 300)"
until_ok quiet 80 || fail "co-click: the cube is still busy after Super+C: $(call state.get '{}')"
steady() { local was=${seen:-}; seen=$(box construct-cube-face-0)$(box "construct-pane-$term"); [ -n "$seen" ] && [ "$seen" = "$was" ]; }
until_ok steady 40 || fail "co-click: the faces and the pane do not rest after Super+C"
front0=$(call cube.list | python3 -I -c 'import json, sys; print(json.load(sys.stdin)["faces"][0]["output"])')
until_ok 'test -n "$(box "construct-pane-$term")" && test -n "$(box construct-cube-face-0)"' 40 || fail "co-click: stood back, no pane of $term or no face 0"
read -r px py pw ph <<<"$(box "construct-pane-$term")"
read -r fx fy fw fh <<<"$(box construct-cube-face-0)"
inject "[{\"pointer_move\": {\"position\": [$((px + pw / 2)), $((py + ph / 2))]}}, {\"button\": {\"state\": \"pressed\", \"hold\": true}}, {\"pointer_move\": {\"position\": [$((px + pw / 2 + 20)), $((py + ph / 2))]}}, {\"pointer_move\": {\"position\": [$((fx + fw / 2)), $((fy + fh / 2))]}}, {\"button\": {\"state\": \"released\"}}]"
until_ok 'probe | grep -q "^$term xp $front0 "' 40 || fail "co-click: the pane dropped on the front face is no window of xp there: $(probe | grep "^$term ")"
until_ok quiet 80 || fail "co-click: the cube is still busy after the drop: $(call state.get '{}')"
until_ok 'test "$(mode)" = use' 40 || fail "co-click: the drop on the front face did not step into it: $(call cube.list | head -c 200)"
key Super+Alt+4
until_ok 'probe | grep -q "^$term construct "' 40 || fail "co-click: Super+Alt+4 did not pull the window out of the face: $(probe | grep "^$term ")"
until_ok 'core_focus | grep -qx "$term" && no_hint_bar' 40 || fail "co-click: after the pull the pane has no keyboard, or a hint bar shows over it (dm-1): $(core_focus | tr '\n' ' ')"
until_ok 'test "$(mode)" = use' 40 || fail "co-click: the camera is not in the pulled pane (mode $(mode), step-back $(prop construct-hint-step-back visible), $(probe | tr '\n' ';'))"
until_ok 'shown_holder' 40 || fail "co-click: before the click the window of the pane that the camera is in has no keyboard: $(core_focus | tr '\n' ' ') $(probe)"
: >"$work/side.log"
"$bin/chora-probe" window 200 100 50 --report >"$work/side.log" 2>&1 &
pids+=($!)
until_ok 'test "$(probe | wc -l)" = 2' 80 || fail "co-click: the window at the side did not start: $(probe)"
side=$(probe | awk -v t="$term" '$1 != t {print $1}' | head -n 1)
until_ok 'test -n "$(box "construct-pane-$side")"' 40 || fail "co-click: the window at the side has no pane in view: $(call construct.list | head -c 400)"
until_ok 'call state.get "{}" | python3 -I -c "import json, sys; sys.exit(1 if json.load(sys.stdin)[\"busy\"] else 0)"' 80 || fail "co-click: still busy"
read -r qx qy qw qh <<<"$(box "construct-pane-$side")"
cx=$((qx + qw / 2)); cy=$((qy + qh / 2))
click_side() {
    inject "[{\"pointer_move\": {\"position\": [$((cx - 3)), $((cy - 3))]}}]"
    inject "[{\"pointer_move\": {\"position\": [$cx, $cy]}}]"
    inject '[{"click": {}}]'
    until_ok 'test "$(core_focus | head -n 1)" != "$term"' 8
}
for _ in 1 2 3 4; do
    click_side && break
done
until_ok quiet 80 || fail "co-click: the camera is still moving after the click: $(call state.get '{}')"
: >"$work/term.log"
: >"$work/side.log"
plain x
until_ok 'test $(($(keys_in "$work/term.log") + $(keys_in "$work/side.log"))) -ge 1' 20 || fail "co-click: a key typed after the click reached no window"
told="focus: $(core_focus | tr '\n' ' '), term $term, side $side, windows $(probe | tr '\n' ';'), bar step-back $(prop construct-hint-step-back visible), click-pane $(prop construct-hint-click-pane visible)"
shown_holder || fail "co-click rco17-1: a click on the pane at the side gave its window the keyboard while the camera shows another window ($told)"
[ "$(keys_in "$work/term.log")$(keys_in "$work/side.log")" = 01 ] || [ "$(keys_in "$work/term.log")$(keys_in "$work/side.log")" = 10 ] || fail "co-click: the key reached no window or two ($told)"
ok "co-click rco17-1: after the click on the pane at the side the keyboard is with the window the camera shows ($told)"
