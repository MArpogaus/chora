#!/bin/bash
# Gate of a window dropped on the taskbar of xp (xp-50, swarm-7 murat/021):
# XP keeps the title bar of a window reachable, so a drag of the title onto
# the taskbar neither loses the window nor leaves it where no press reaches
# it.
#
# 1. A window shows. Its title bar is dragged with the pointer onto the
#    top edge of the taskbar and released there, where the title bar
#    ends half under the taskbar. The window is still mapped and the
#    whole title bar lies in the work area above the taskbar.
# 2. The same drag onto the middle of the taskbar keeps the title bar
#    above the taskbar also while the button is down, and after the
#    release.
# 3. The button of the window on the taskbar minimizes it and a second press
#    on the button brings it back to a title bar inside the work area.
#
# Usage: tests/gate-xp-drop.sh   BIN: directory with the binaries
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-xp chora-probe
temp_config
export PATH=$bin:$PATH
session_start 1280x800 -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
grant screen.capture input.inject
inject() { echo "$1" | ctl inject >/dev/null || fail "inject $1"; }
box() {
    ctl query "id:$1" | python3 -I -c 'import json, sys; n = json.load(sys.stdin); r = n[0]["rects"].get("HEADLESS-1") if n else None; print(" ".join(str(round(v)) for v in r) if r else "")'
}
prop() { ctl query "id:$1" | python3 -I -c "import json, sys; n = json.load(sys.stdin); print(n[0].get('$2', False) if n else 'gone')"; }
surface() {
    ctl query kind:surface | python3 -I -c '
import json, sys
for n in json.load(sys.stdin):
    if n["surface"].get("app_id") == "chora-probe":
        print(n["id"])
        break'
}

frame_title() {
    local fx fy fw
    read -r fx fy fw _ <<<"$(box "xp-frame-$surf")"
    [ -n "$fx" ] || return 0
    echo "$((fx + 10)) $((fy + 10)) $((fw - 20)) 25"
}

"$bin/chora-probe" window 40 120 200 --server-deco >"$XDG_CONFIG_HOME/probe.log" 2>&1 &
pids+=($!)
until_ok 'test -n "$(surface)"' 100 || fail "no window of the probe shows"
surf=$(surface)
until_ok 'test -n "$(frame_title)" && test -n "$(box xp-panel-HEADLESS-1)"' 100 ||
    fail "the title bar of $surf or the taskbar do not show: title '$(frame_title)' bar '$(box xp-panel-HEADLESS-1)'"
settled frame_title 40
read -r _ by _ bh <<<"$(box xp-panel-HEADLESS-1)"

title_ok() {
    local tx ty tw th
    read -r tx ty tw th <<<"$(frame_title)"
    [ -n "$tx" ] || return 1
    [ "$ty" -ge 0 ] && [ $((ty + th)) -le "$by" ] && [ "$tx" -lt 1280 ] && [ $((tx + tw)) -gt 0 ]
}
state() { echo "title '$(frame_title)' taskbar at y=$by visible=$(prop "xp-win-$surf" visible)"; }

drop() {
    local tx ty tw th
    read -r tx ty tw th <<<"$(frame_title)"
    inject "[{\"pointer_move\": {\"position\": [$((tx + 40)), $((ty + th / 2))]}}, {\"button\": {\"state\": \"pressed\", \"hold\": true}}, {\"pointer_move\": {\"position\": [$((tx + 50)), $((ty + th / 2 + 20))]}}, {\"pointer_move\": {\"position\": [$((tx + 40)), $1]}}]"
    settled frame_title 40
}
let_go() {
    inject '[{"button": {"state": "released"}}]'
    settled frame_title 40
}
mapped() { [ "$(prop "xp-win-$surf" visible)" = True ]; }

drop $((by + 4))
let_go
mapped || fail "1: the window dropped on the top edge of the taskbar is not mapped: $(state)"
title_ok || fail "1: the window dropped on the top edge of the taskbar has its title bar under it: $(state)"
ok "a window dropped on the top edge of the taskbar has its title bar above it"

drop $((by + bh / 2))
title_ok || fail "2: with the button held on the taskbar the title bar of the window left the work area: $(state)"
let_go
mapped || fail "2: the window dropped on the taskbar is not mapped: $(state)"
title_ok || fail "2: the window dropped on the taskbar has its title bar outside the work area: $(state)"
ok "a window dropped on the taskbar keeps its title bar above it"

task=xp-task-$surf-HEADLESS-1
until_ok 'test -n "$(box "$task")"' 40 || fail "3: the window has no task button"
click() {
    read -r cx cy cw ch <<<"$(box "$task")"
    inject "[{\"pointer_move\": {\"position\": [$((cx + cw / 2)), $((cy + ch / 2))]}}, {\"click\": {}}]"
}
click
until_ok 'test "$(prop "xp-win-$surf" visible)" = False' 40 || fail "3: the task button does not put the window away: $(state)"
click
until_ok 'test "$(prop "xp-win-$surf" visible)" = True' 40 || fail "3: the task button does not bring the window back: $(state)"
settled frame_title 40
title_ok || fail "3: the window that the task button brought back has its title bar outside the work area: $(state)"
ok "the task button puts the window away and brings it back inside the work area"
