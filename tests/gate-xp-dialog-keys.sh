#!/bin/bash
# The keyboard in the dialogs of xp, with a terminal behind them that has
# the focus and keeps every line that a person types:
#
# 1. Taskbar and Start Menu Properties takes the keyboard when it opens:
#    typed text does not reach the terminal, and Tab, the space bar and
#    Enter change the setting.
# 2. Display Properties does so too, and Escape closes it.
# 3. After the dialogs the terminal hears the keys again.
# 4. The session locks and unlocks over the Start menu, Turn Off and the
#    Control Panel: Escape still closes each of them.
#
# Usage: tests/gate-xp-dialog-keys.sh   BIN: directory with the binaries
#   SHOTS  a directory that keeps the capture xp-dialog-keys.png
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need foot
need swaylock
need_bins chora choractl chora-xp
temp_config
export HOME=$XDG_CONFIG_HOME/home
mkdir -p "$HOME"
typed=$HOME/typed
session_start 1280x800@1 -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
grant screen.capture input.inject
type_line() {
    inject "[{\"text\": {\"text\": \"$1\"}}]"
    key Return
}
menu_row() {
    inject "[{\"pointer_move\": {\"position\": [$1]}}, {\"click\": {\"button\": 273}}]"
    ctl wait "id:xp-ctx-0-$2" --timeout 10 >/dev/null || fail "the menu at $1 does not open"
    click_node "xp-ctx-0-$2"
}
xp_stands HEADLESS-1
foot -W 60x8 sh -c "while read -r line; do echo \"\$line\" >>'$typed'; done" >/dev/null 2>&1 &
pids+=($!)
heard() { grep -qxF "$1" "$typed" 2>/dev/null; }
until_ok "type_line before; heard before" 40 || fail "the terminal does not get the keys"

rows=$(ctl query "id:xp-panel-HEADLESS-1" | jq -r '.[0].rects | to_entries[0].value | "\(.[0] + .[2] * 0.6 | floor),\(.[1] + 15 | floor)"')
inject "[{\"pointer_move\": {\"position\": [$rows]}}, {\"click\": {\"button\": 273}}]"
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
inject '[{"text": {"text": "hidden"}}]'
key Escape
ctl wait "id:$dialog" --gone --timeout 10 >/dev/null || fail "Escape does not close Display Properties"
ok "Escape closes Display Properties"

until_ok "type_line after; heard after" 20 || fail "the terminal does not get the keys back"
grep -q "secret\|hidden" "$typed" && fail "RED: the terminal heard a dialog: $(tr '\n' '|' <"$typed")"
ok "the terminal hears the keys again after the dialogs"

locked() { ctl capture "$HOME/locked.png" 2>&1 | grep -q "session is locked"; }
hears_usr1() { (($((16#$(sed -n 's/^SigCgt:\t//p' "/proc/$1/status"))) & 512)); }
is_open() { ctl call xp state.get '{}' | jq -e --arg id "$1" 'any(.open[]; .id == $id)' >/dev/null; }
over_a_lock() {
    local what=$1 id=$2 locker
    until_ok "is_open $id" 40 || fail "$what does not open"
    swaylock -c 000000 >/dev/null 2>&1 &
    locker=$!
    pids+=("$locker")
    until_ok locked 40 || fail "the session does not lock over $what"
    until_ok "hears_usr1 $locker" 40 || fail "the lock screen takes no signal to unlock"
    kill -USR1 "$locker"
    wait "$locker" 2>/dev/null
    until_ok "! locked" 40 || fail "the session does not unlock over $what"
    is_open "$id" || fail "$what went with the lock"
    key Escape
    until_ok "! is_open $id" 20 || fail "RED: Escape does not close $what after the unlock"
}
ctl call xp start_menu '{"open": true}' >/dev/null
over_a_lock "the Start menu" xp-menu
key Super+Shift+e
over_a_lock "Turn Off" xp-session
key Super+comma
over_a_lock "the Control Panel" xp-dlg-control
ok "Escape closes what was open over a lock"
