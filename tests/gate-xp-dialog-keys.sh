#!/bin/bash
# The keyboard in the dialogs of xp, with a terminal behind them that has
# the focus and keeps every line that a person types:
#
# 1. Taskbar and Start Menu Properties takes the keyboard when it opens:
#    typed text does not reach the terminal, and Tab, the space bar and
#    Enter change the setting.
# 2. Display Properties does so too, and Escape closes it.
# 3. After the dialogs the terminal hears the keys again.
#
# Usage: tests/gate-xp-dialog-keys.sh   BIN: directory with the binaries
#   SHOTS  a directory that keeps the capture xp-dialog-keys.png
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need foot
need_bins chora choractl chora-xp
temp_config
export HOME=$XDG_CONFIG_HOME/home
mkdir -p "$HOME"
typed=$HOME/typed
session_start 1280x800@1 -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
grant screen.capture input.inject
inj() { echo "$1" | ctl inject >/dev/null || fail "inject $1"; }
centre() { ctl query "id:$1" | jq -r '.[0].rects | to_entries[0].value | [.[0] + .[2] / 2, .[1] + .[3] / 2] | map(floor) | join(",")'; }
click_node() { inj "[{\"pointer_move\": {\"position\": [$(centre "$1")]}}, {\"click\": {}}]"; }
type_line() {
    inj "[{\"text\": {\"text\": \"$1\"}}]"
    key Return
}
menu_row() {
    inj "[{\"pointer_move\": {\"position\": [$1]}}, {\"click\": {\"button\": 273}}]"
    ctl wait "id:xp-ctx-0-$2" --timeout 10 >/dev/null || fail "the menu at $1 does not open"
    click_node "xp-ctx-0-$2"
}
ctl wait id:xp-panel-HEADLESS-1 --timeout 20 >/dev/null || fail "no taskbar"
foot -W 60x8 sh -c "while read -r line; do echo \"\$line\" >>'$typed'; done" >/dev/null 2>&1 &
pids+=($!)
heard() { grep -qxF "$1" "$typed" 2>/dev/null; }
for _ in $(seq 40); do
    type_line before
    heard before && break
    sleep 0.25
done
heard before || fail "the terminal does not get the keys"

rows=$(ctl query "id:xp-panel-HEADLESS-1" | jq -r '.[0].rects | to_entries[0].value | "\(.[0] + .[2] * 0.6 | floor),\(.[1] + 15 | floor)"')
inj "[{\"pointer_move\": {\"position\": [$rows]}}, {\"click\": {\"button\": 273}}]"
ctl wait id:xp-ctx-0-0 --timeout 10 >/dev/null || fail "the menu of the taskbar does not open"
key End
key Return
dialog=xp-dlg-taskbar
ctl wait "id:$dialog" --timeout 10 >/dev/null || fail "Taskbar Properties does not open"
type_line secret
ctl wait "id:$dialog" --gone --timeout 10 >/dev/null || fail "Enter does not press OK of Taskbar Properties"
heard secret && fail "RED: text typed over Taskbar Properties reached the terminal"
ok "Taskbar Properties takes the keyboard from the window behind it"

menu_row 900,150 6
dialog=xp-dlg-display
ctl wait "id:$dialog" --timeout 10 >/dev/null || fail "Display Properties does not open"
key Tab
key Tab
settled "ctl query 'id:$dialog'" 20
[ -z "${SHOTS:-}" ] || ctl capture "$SHOTS/xp-dialog-keys.png" >/dev/null
inj '[{"text": {"text": "hidden"}}]'
key Escape
ctl wait "id:$dialog" --gone --timeout 10 >/dev/null || fail "Escape does not close Display Properties"
ok "Escape closes Display Properties"

for _ in $(seq 20); do
    type_line after
    heard after && break
    sleep 0.25
done
heard after || fail "the terminal does not get the keys back"
grep -q "secret\|hidden" "$typed" && fail "RED: the terminal heard a dialog: $(tr '\n' '|' <"$typed")"
ok "the terminal hears the keys again after the dialogs"
