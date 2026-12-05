#!/bin/bash
# A dragged dialog of xp keeps its place and stays reachable (xp-59, xp-60):
#
# 1. Date and Time is dragged by its title bar and released. A later click
#    on its face leaves it where it was, and Cancel closes it with one click.
# 2. Display Properties is dragged down to the taskbar and released. Its
#    title bar stays above the taskbar, as the title bar of a window does
#    (xp-50), the whole time the button is down and after the release.
#
# The drag of a dialog holds the button down for a pause, so that the tick of
# the clock redraws it under the pointer, as a slow hand does.
#
# Usage: tests/gate-xp-dialog-drag.sh   BIN: directory with the binaries
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need_bins chora choractl chora-xp
shots=${SHOTS:-$(mktemp -d /tmp/gate-xp-dialog-drag.XXXXXX)}
temp_config
export HOME=$XDG_CONFIG_HOME/home
mkdir -p "$HOME"
session_start "${SIZE:-1280x800@1}" -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
grant screen.capture input.inject
rect() { ctl query "id:$1" | jq -r '(.[0].rects // {}) | to_entries[0].value // [] | map(floor) | join(" ")'; }
inj() { echo "$1" | ctl inject >/dev/null || fail "inject $1"; }
centre() { ctl query "id:$1" | jq -r '.[0].rects | to_entries[0].value | [.[0] + .[2] / 2, .[1] + .[3] / 2] | map(floor) | join(",")'; }
click_node() { inj "[{\"pointer_move\": {\"position\": [$(centre "$1")]}}, {\"click\": {}}]"; }
out=${SHOTS_OUT:-$shots}
read -r w h <<<"$(ctl outputs | jq -r '.[0].size | map(floor) | join(" ")')"
taskbar_ready() { [ -n "$(rect xp-panel-HEADLESS-1)" ]; }
until_ok taskbar_ready 60 || fail "no taskbar"
read -r _ by _ _ <<<"$(rect xp-panel-HEADLESS-1)"
drag() {
    local x y
    IFS=, read -r x y <<<"$(centre "$1")"
    inj "[{\"pointer_move\": {\"position\": [$x, $y]}}, {\"button\": {\"state\": \"pressed\", \"hold\": true}}, {\"pointer_move\": {\"position\": [$((x + $2 / 2)), $((y + $3 / 2))]}}]"
    sleep 1.5
    inj "[{\"pointer_move\": {\"position\": [$((x + $2)), $((y + $3))]}}]"
}
let_go() { inj '[{"button": {"state": "released"}}]'; }
frame() { settled "rect $1" 40; rect "$1"; }

inj "[{\"pointer_move\": {\"position\": [$((w - 30)), $((h - 12))]}}, {\"click\": {}}, {\"click\": {}}]"
ctl wait id:xp-dlg-datetime-content-c-cancel --timeout 10 >/dev/null || fail "Date and Time does not open"
sleep 1
drag xp-dlg-datetime-title -300 -600
let_go
settled "rect xp-dlg-datetime-title" 40
read -r tx ty _ _ <<<"$(rect xp-dlg-datetime-title)"
click_node xp-dlg-datetime-content-c-tab-0
sleep 1
settled "rect xp-dlg-datetime-title" 40
read -r ux uy _ _ <<<"$(rect xp-dlg-datetime-title)"
[ "$tx $ty" = "$ux $uy" ] || fail "RED: Date and Time dragged to $tx,$ty snapped to $ux,$uy on the next click (xp-59)"
ctl capture "$out/xp-59-dragged.png" >/dev/null
click_node xp-dlg-datetime-content-c-cancel
ctl wait id:xp-dlg-datetime --gone --timeout 3 >/dev/null || fail "RED: Cancel of the dragged Date and Time needs a second click (xp-59)"
ok "a dragged Date and Time keeps its place and Cancel closes it with one click"

inj "[{\"pointer_move\": {\"position\": [$((w / 2 + 60)), 150]}}, {\"click\": {\"button\": 273}}]"
ctl wait id:xp-ctx-0-6 --timeout 10 >/dev/null || fail "the menu of the desktop does not open"
click_node xp-ctx-0-6
ctl wait id:xp-dlg-display-content-c-tab-2 --timeout 10 >/dev/null || fail "Display Properties does not open"
sleep 1
title_above() {
    local x y th
    read -r x y _ th <<<"$(rect xp-dlg-display-title)"
    [ -n "$y" ] && [ $((y + th)) -le "$by" ]
}
drag xp-dlg-display-title 0 $((h + 200))
settled "rect xp-dlg-display-title" 40
title_above || fail "RED: the title bar of Display Properties is over the taskbar while the button is down: $(rect xp-dlg-display-title), taskbar at $by (xp-60)"
let_go
settled "rect xp-dlg-display-title" 40
title_above || fail "RED: the title bar of Display Properties is over the taskbar after the release: $(rect xp-dlg-display-title), taskbar at $by (xp-60)"
ctl capture "$out/xp-60-dragged-down.png" >/dev/null
ok "a dialog dragged down keeps its title bar above the taskbar"
