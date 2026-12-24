#!/bin/bash
# The Looks picker and the Apps launcher close by itself (ti-63, swarm-7 r3 beginner3 016-018): the
# menu of the bar word Looks ("chora-tiling --launch looks", a fuzzel) leaves
# with a click outside it and with a switch to another workspace, and Escape
# closes it as before. Real fuzzel in a headless session, one window tiled,
# a client named xp stands in for another look that runs.
#
# Usage: tests/gate-tiling-picker.sh   BIN: directory with the binaries
# shellcheck disable=SC2016
set -u
. "$(dirname "$0")/gate-lib.sh"
need_fuzzel 1.9
need jq
need_bins chora choractl chora-tiling chora-probe
export CHORA_FLAVOR_DIR=$repo/flavors/tiling
temp_config
session_start 1280x800 -- "$bin/chora-tiling" --no-companions
grant screen.capture input.inject methods.call
started=$(ctl run "$bin/chora-probe" window 255 255 255 --exit-on-close) || fail "the run of a window"
run_pid "$(sed -n 's/.*"pid":[[:space:]]*\([0-9]*\).*/\1/p' <<<"$started")"
until_ok '[ "$(ctl query "app_id:chora-probe kind:surface" | jq length)" = 1 ]' 120 || fail "the window did not open"

launcher=
picker() { pgrep -P "$launcher" fuzzel >/dev/null 2>&1; }
open_picker() {
    open_launch looks picker-scrim-HEADLESS-1
}
open_launch() {
    until_ok scrim_gone 80 || fail "the scrim of the last picker stays"
    "$bin/chora-tiling" --launch "$1" >/dev/null 2>&1 &
    launcher=$!
    pids+=("$launcher")
    until_ok picker 80 || fail "the $1 picker did not open"
    until_ok "[ \"\$(ctl query id:$2 | jq length)\" = 1 ]" 40 || fail "the $1 picker holds no scrim"
}
gone() { ! picker; }
scrim_gone() { [ "$(ctl query id:picker-scrim-HEADLESS-1 | jq length)" = 0 ]; }

"$bin/choractl" --name xp wait id:never --timeout 300 >/dev/null 2>&1 &
pids+=("$!")
until_ok '"$bin/chora-tiling" --launch looks-word | grep -q xp' 20 || fail "the stand-in for a look that runs did not connect"

open_picker
echo '[{"shortcut": {"keys": "Escape"}}]' | ctl inject - >/dev/null
until_ok gone 20 || fail "Escape did not close the Looks picker"
ok "Escape closes the Looks picker"

open_picker
echo '[{"pointer_move": {"position": [5, 400]}}, {"click": {"button": 272}}]' | ctl inject - >/dev/null
until_ok gone 20 || fail "a click in the gap beside the tile left the Looks picker open"
ok "a click outside closes the Looks picker"

open_picker
echo '[{"shortcut": {"keys": "Super+2"}}]' | ctl inject - >/dev/null
until_ok gone 20 || fail "a switch to workspace 2 left the Looks picker open"
ok "a workspace switch closes the Looks picker"

open_apps() { open_launch fuzzel picker-scrim-HEADLESS-1; }

open_apps
echo '[{"shortcut": {"keys": "Escape"}}]' | ctl inject - >/dev/null
until_ok gone 20 || fail "Escape did not close the Apps launcher"
ok "Escape closes the Apps launcher"

open_apps
echo '[{"pointer_move": {"position": [5, 400]}}, {"click": {"button": 272}}]' | ctl inject - >/dev/null
until_ok gone 20 || fail "a click in the gap beside the tile left the Apps launcher open"
ok "a click outside closes the Apps launcher"

open_apps
echo '[{"shortcut": {"keys": "Super+1"}}]' | ctl inject - >/dev/null
until_ok gone 20 || fail "a switch to workspace 1 left the Apps launcher open"
ok "a workspace switch closes the Apps launcher"
