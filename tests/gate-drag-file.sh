#!/bin/bash
# A file dragged out of one GTK window into another one, in each look. In xp
# and the construct the window that gives the file is not the one in use, so
# the press focuses it and GTK starts the drag with the serial of that focus.
# In tiling the focus follows the pointer, so the window is in use before the
# press. mc shows one window at a time, and the person turns the page during
# the drag.
#
# Usage: tests/gate-drag-file.sh [LOOK...]   BIN: directory with the binaries
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need_bins chora choractl
python3 -I -c 'import gi; gi.require_version("Gtk", "3.0")' 2>/dev/null || skip "no GTK 3 for Python"
if [ $# != 1 ]; then
    [ $# -gt 0 ] || set -- tiling xp mc construct
    for look; do "$0" "$look" || fail "the drag in $look"; done
    exit 0
fi
look=$1
need_bins "chora-$look"
temp_config
work=$XDG_CONFIG_HOME
export PATH=$bin:$PATH GDK_BACKEND=wayland CHORA_TEST_FLAGS=--test-injected-press-is-real
mkdir "$work/in"
echo "a line" >"$work/a.txt"
session_start 1280x800 -- "$bin/chora-$look"
grant input.inject
ctl wait "owner:$look" >/dev/null || fail "no $look: $(core_diag)"

window() { ctl query kind:surface | jq -r --arg app "drag-$1" '.[] | select(.surface.app_id == $app)'; }
box() { window "$1" | jq -r '.rects["HEADLESS-1"] // empty | map(round) | join(" ")'; }
starts() {
    "$repo/tests/drag-window.py" "$1" "$2" >>"$work/windows.log" 2>&1 &
    pids+=($!)
    until_ok "test -n \"\$(box $1)\"" 60 || fail "the window drag-$1 does not show: $(cat "$work/windows.log")"
    settled "box $1" 40
}
moves() { inject "[{\"pointer_move\": {\"position\": [$1, $2]}}]"; }
starts give "$work/a.txt"
starts take "$work/in"
[ "$look" != mc ] || {
    key Super+Left
    until_ok 'test -n "$(box give)"' 40 || fail "mc does not turn the page back"
    settled "box give" 40
}
read -r x y _ h <<<"$(box give)"
x=$((x + 40)) y=$((y + h - 45))
moves "$x" "$y"
focused() { window give | jq -e .focused >/dev/null; }
case $look in
tiling) until_ok focused 40 || fail "tiling does not focus the window under the pointer" ;;
xp | construct) ! focused || fail "the window that gives the file is in use already" ;;
esac
inject '[{"button": {"button": 272, "state": "pressed", "hold": true}}]'
until_ok focused 40 || fail "the press does not focus the window"
for step in 8 16 24 32 40; do moves $((x + step)) "$y"; done
until_ok 'grep -q begins "$work/windows.log"' 20 || fail "$look: no drag starts: $(cat "$work/windows.log")"
[ "$look" != mc ] || key Super+Right
until_ok 'test -n "$(box take)"' 40 || fail "the window that takes the file does not show"
settled "box take" 40
read -r x y w h <<<"$(box take)"
for step in 30 20 10 0; do moves $((x + w - 36 - step)) $((y + h - 36)); done
until_ok 'grep -q accepts "$work/windows.log"' 20 || fail "$look: the other window does not take the file: $(cat "$work/windows.log")"
inject '[{"button": {"button": 272, "state": "released"}}]'
until_ok 'cmp -s "$work/a.txt" "$work/in/a.txt"' 20 ||
    fail "$look: the file did not arrive: $(cat "$work/windows.log"; ls "$work/in")"
ok "$look: a file dragged out of one window arrives in the other one"
