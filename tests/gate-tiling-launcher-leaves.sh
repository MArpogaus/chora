#!/bin/bash
# The Apps launcher of the tiling bar leaves when the person goes elsewhere
# (ti-66, ti-67, swarm-7 r4 ricer5/007, 008, 023): a click on the desktop and a
# tag switch (Super+2 and a click on
# the number 2 of the bar) close it (a press on the bar itself reaches no plugin: the
# core tells of presses over nodes, so the empty part of the bar is not tested), and the next launcher opens with an
# empty field, not with the query typed before. The real waybar and the real
# fuzzel run on a headless session with one window tiled. The key list that
# Super+F1 shows over the open launcher takes its place (ti-72, swarm-8 r1
# wave 2): fuzzel holds the keyboard, so the Escape that the list says closes
# it went to the picker and the list stayed; now the launcher leaves when the
# list opens and one Escape closes the list. The clear rect that the launcher
# holds over the screen goes with it at once, for it takes every click.
# The power menu leaves in the same way, and gives way to the Apps launcher
# in one press. The settings and the chat with a helper take the place of an
# open launcher too: no list lies over them.
#
# Usage: tests/gate-tiling-launcher-leaves.sh   BIN: directory with the binaries
# shellcheck disable=SC2016
set -u
. "$(dirname "$0")/gate-lib.sh"
need waybar
need_fuzzel 1.9
need jq
need_bins chora choractl chora-tiling chora-probe chora-chat
flavor=$repo/flavors/tiling
export PATH=$bin:$PATH
export CHORA_FLAVOR_DIR=$flavor
temp_config
session_start 1280x800 -- "$bin/chora-tiling" --no-companions
CHORA_FLAVOR_DIR=$flavor setsid dbus-run-session -- sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >/dev/null 2>&1 &
run_pid $!
grant screen.capture input.inject methods.call
shot=$(mktemp "${TMPDIR:-/tmp}/gate-leaves.XXXXXX")
tmp_dirs+=("$shot")
pill_x() { python3 -I "$repo/tests/png-find.py" "$shot" 14 300 24 167 139 250; }
until_ok 'ctl capture --output HEADLESS-1 "$shot" >/dev/null 2>&1 && [ -n "$(pill_x)" ]' 120 || fail "no accent pill of tag 1 in the bar"
tag2=$(($(pill_x) + 26 + 12))
started=$(ctl run "$bin/chora-probe" window 255 255 255 --exit-on-close) || fail "the run of a window"
run_pid "$(sed -n 's/.*"pid":[[:space:]]*\([0-9]*\).*/\1/p' <<<"$started")"
until_ok '[ "$(ctl query "app_id:chora-probe kind:surface" | jq length)" = 1 ]' 120 || fail "the window did not open"

launcher=
picker() { pgrep -P "$launcher" fuzzel >/dev/null 2>&1; }
gone() { ! picker; }
scrim_gone() { [ "$(picker_scrims)" = 0 ]; }
open_apps() {
    [ "${1:-}" = over ] || until_ok scrim_gone 4 || fail "the scrim of the last picker stays: it takes every click"
    "$bin/chora-tiling" --launch fuzzel >/dev/null 2>&1 &
    launcher=$!
    pids+=("$launcher")
    until_ok picker 80 || fail "the Apps launcher did not open"
    until_ok '[ "$(picker_scrims)" = 1 ]' 40 || fail "the launcher holds no scrim"
}
typed() { echo "[{\"text\": {\"text\": \"ls\"}}]" | ctl inject - >/dev/null; }

open_apps
click_xy 5 400
until_ok gone 20 || fail "a click on the desktop left the Apps launcher open"
ok "a click on the desktop closes the Apps launcher"

open_apps
typed
echo '[{"shortcut": {"keys": "Super+2"}}]' | ctl inject - >/dev/null
until_ok gone 20 || fail "Super+2 left the Apps launcher with a query open"
ok "a tag switch by key closes the Apps launcher"

ctl call tiling view_tag '{"tag": 1}' >/dev/null
open_apps
typed
click_xy "$tag2" 24
until_ok "ctl call tiling get_tags | jq -e '.outputs[0].tags[1].shown' >/dev/null" 20 || fail "a click on the number 2 did not view tag 2"
until_ok gone 20 || fail "a click on the number 2 of the bar left the Apps launcher open"
ok "a tag switch by the bar closes the Apps launcher"

ctl call tiling view_tag '{"tag": 1}' >/dev/null
open_apps
ctl capture --output HEADLESS-1 "$shot" >/dev/null
query_row=$(python3 -I "$repo/tests/png-runs.py" "$shot" 700 380 40 20 4 | wc -l)
[ "$query_row" -le 1 ] || fail "the next launcher shows text in its field: $query_row runs"
ok "the next Apps launcher opens with an empty field"

echo '[{"shortcut": {"keys": "Escape"}}]' | ctl inject - >/dev/null || fail "inject Escape"
until_ok gone 20 || fail "Escape did not close the launcher of the cell before"
until_ok scrim_gone 4 || fail "the launcher closed and its scrim stays: it takes every click"
ok "the scrim of the launcher goes with it"
keys_open() { ctl query id:tiling-keys 2>/dev/null | jq -e '.[0] | .visible and .opacity == 1' >/dev/null; }
keys_gone() { ! keys_open; }
open_apps
echo '[{"shortcut": {"keys": "Super+F1"}}]' | ctl inject - >/dev/null || fail "inject Super+F1"
until_ok keys_open 40 || fail "Super+F1 over the Apps launcher did not show the key list"
until_ok gone 20 || fail "the key list opened over the Apps launcher and the launcher stays (ti-72): an Escape goes to fuzzel"
echo '[{"shortcut": {"keys": "Escape"}}]' | ctl inject - >/dev/null || fail "inject Escape"
until_ok keys_gone 20 || fail "one Escape did not close the key list that opened over the launcher (ti-72)"
ok "the key list opened over the Apps launcher closes the launcher, and one Escape closes the list"

power=
power_menu() { session_pids -f 'fuzzel .*--prompt Power' >/dev/null 2>&1; }
power_gone() { ! power_menu; }
open_power() {
    until_ok scrim_gone 4 || fail "the scrim of the last picker stays: it takes every click"
    "$bin/chora-tiling" --launch power >/dev/null 2>&1 &
    power=$!
    pids+=("$power")
    until_ok power_menu 80 || fail "the power menu did not open"
}
open_power
until_ok '[ "$(picker_scrims)" = 1 ]' 40 || fail "the power menu holds no scrim"
click_xy 5 400
until_ok power_gone 20 || fail "a click on the desktop left the power menu open"
ok "a click on the desktop closes the power menu"

open_power
open_apps over
power_gone || fail "the power menu stays behind the Apps launcher"
ok "the Apps launcher opens in place of the power menu"

echo '[{"shortcut": {"keys": "Escape"}}]' | ctl inject - >/dev/null || fail "inject Escape"
until_ok gone 20 || fail "Escape did not close the launcher"
open_apps
ctl call tiling show_settings >/dev/null || fail "show_settings"
until_ok gone 20 || fail "the Apps launcher stays over the settings"
ctl call tiling hide_keys >/dev/null
ok "the settings take the place of the Apps launcher"

open_apps
"$bin/chora-chat" >/dev/null 2>&1
until_ok gone 20 || fail "the Apps launcher stays over the chat with a helper"
ok "the chat with a helper takes the place of the Apps launcher"

refused=$(grep -c 'refused .*client="chora-tiling.launch' "$session_runtime/chora.log")
[ "$refused" = 0 ] || fail "the core refused $refused drawings of the pickers"
ok "a picker that opens over a closing one draws nothing twice"
