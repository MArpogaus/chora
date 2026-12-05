#!/bin/bash
# The Apps launcher of the tiling bar leaves when the person goes elsewhere
# (ti-66, ti-67, swarm-7 r4 ricer5/007, 008, 023): a click on the desktop and a
# tag switch (Super+2 and a click on
# the number 2 of the bar) close it (a press on the bar itself reaches no plugin: the
# core tells of presses over nodes, so the empty part of the bar is not tested), and the next launcher opens with an
# empty field, not with the query typed before. The real waybar and the real
# fuzzel run on a headless session with one window tiled.
#
# Usage: tests/gate-tiling-launcher-leaves.sh   BIN: directory with the binaries
# shellcheck disable=SC2016
set -u
. "$(dirname "$0")/gate-lib.sh"
need waybar
need_fuzzel 1.9
need jq
need_bins chora choractl chora-tiling chora-probe
flavor=$repo/flavors/tiling
export PATH=$bin:$PATH
export CHORA_FLAVOR_DIR=$flavor
temp_config
session_start 1280x800 -- "$bin/chora-tiling" --no-companions
CHORA_FLAVOR_DIR=$flavor setsid dbus-run-session -- sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >/dev/null 2>&1 &
run_pid $!
grant screen.capture input.inject methods.call
shot=$(mktemp /tmp/gate-leaves.XXXXXX)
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
scrim_gone() { [ "$(ctl query id:picker-scrim-HEADLESS-1 | jq length)" = 0 ]; }
open_apps() {
    until_ok scrim_gone 80 || fail "the scrim of the last picker stays"
    "$bin/chora-tiling" --launch fuzzel >/dev/null 2>&1 &
    launcher=$!
    pids+=("$launcher")
    until_ok picker 80 || fail "the Apps launcher did not open"
    until_ok '[ "$(ctl query id:picker-scrim-HEADLESS-1 | jq length)" = 1 ]' 40 || fail "the launcher holds no scrim"
}
mouse() {
    echo "[{\"pointer_move\": {\"position\": [$1, $2]}}, {\"click\": {\"button\": 272}}]" | ctl inject - >/dev/null || fail "the click at $1,$2"
}
typed() { echo "[{\"text\": {\"text\": \"ls\"}}]" | ctl inject - >/dev/null; }

open_apps
mouse 5 400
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
mouse "$tag2" 24
until_ok "ctl call tiling get_tags | jq -e '.outputs[0].tags[1].shown' >/dev/null" 20 || fail "a click on the number 2 did not view tag 2"
until_ok gone 20 || fail "a click on the number 2 of the bar left the Apps launcher open"
ok "a tag switch by the bar closes the Apps launcher"

ctl call tiling view_tag '{"tag": 1}' >/dev/null
open_apps
ctl capture --output HEADLESS-1 "$shot" >/dev/null
query_row=$(python3 -I "$repo/tests/png-runs.py" "$shot" 700 380 40 20 4 | wc -l)
[ "$query_row" -le 1 ] || fail "the next launcher shows text in its field: $query_row runs"
ok "the next Apps launcher opens with an empty field"
