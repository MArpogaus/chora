#!/bin/bash
# A tile closes by mouse (ti-58, swarm-7 N2): the focused tile wears a small
# close button on its top edge, and a click on it closes that tile and only
# it, with no key. Two windows open; exactly one close button shows, on the
# focused tile; the pointer moves to it in three steps, as a hand does, and
# clicks; one window is left and it fills the work area again, 12 px
# outer gap and the 2 px border (14,14 and 1252 by 772 at 1280x800).
# Before the click the pointer goes over the cross and away again: the cross
# has its colour of a warning only under the pointer.
#
# Usage: tests/gate-tiling-close.sh [SCALE]   BIN: directory with the binaries
# shellcheck disable=SC2016
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-tiling chora-probe
temp_config
scale=${1:-1}
session_start "$((1280 * scale))x$((800 * scale))@$scale" -- "$bin/chora-tiling"
grant screen.capture input.inject

for color in "255 255 255" "0 0 0"; do
    # shellcheck disable=SC2086 # the three channels
    started=$(ctl run "$bin/chora-probe" window $color --exit-on-close) || fail "the run of a window"
    run_pid "$(sed -n 's/.*"pid":[[:space:]]*\([0-9]*\).*/\1/p' <<<"$started")"
done
until_ok '[ "$(ctl query "app_id:chora-probe kind:surface" | jq "[.[] | select(.owner == \"tiling\")] | length")" = 2 ]' 120 ||
    fail "two tiles did not open"

buttons() {
    ctl query 'owner:tiling kind:rect' |
        jq -c '[.[] | select((.id | startswith("txd-")) and .rects["HEADLESS-1"] != null)
                | {id, r: .rects["HEADLESS-1"]}]'
}
settled buttons
shown=$(buttons) || fail "the query of the buttons"
[ "$(jq length <<<"$shown")" = 1 ] || fail "not exactly one close button shows (the focused tile's): $shown"
mkdir -p "$XDG_CONFIG_HOME"
ctl capture --output HEADLESS-1 "$XDG_CONFIG_HOME/two.png" >/dev/null || fail "the capture of two tiles"

read -r x y w h < <(jq -r '.[0].r | map(floor) | @tsv' <<<"$shown")
cx=$((x + w / 2))
cy=$((y + h / 2))
cross() { ctl query 'owner:tiling kind:rect' | jq -c '[.[] | select((.id | startswith("txa-")) and .rects["HEADLESS-1"] != null)][0].color'; }
at_rest=$(cross)
echo "[{\"pointer_move\": {\"position\": [$cx, $cy]}}]" | ctl inject - >/dev/null || fail "move over the cross"
until_ok '[ "$(cross)" != "$at_rest" ]' 40 || fail "the cross keeps its colour under the pointer: $at_rest"
echo "[{\"pointer_move\": {\"position\": [$((cx - 40)), $((cy + 300))]}}]" | ctl inject - >/dev/null || fail "move off the cross"
until_ok '[ "$(cross)" = "$at_rest" ]' 40 || fail "the cross stays $(cross) when the pointer has left, not $at_rest"
ok "the cross shows its colour under the pointer only"
echo "[{\"pointer_move\": {\"position\": [$((cx - 40)), $((cy + 30))]}}, {\"pointer_move\": {\"position\": [$((cx - 10)), $((cy + 8))]}}, {\"pointer_move\": {\"position\": [$cx, $cy]}}, {\"click\": {\"button\": 272}}]" |
    ctl inject - >/dev/null || fail "inject the click"

until_ok '[ "$(ctl query "app_id:chora-probe kind:surface" | jq "length")" = 1 ]' 40 ||
    fail "the click on the close button left $(ctl query 'app_id:chora-probe kind:surface' | jq length) windows, not 1"
rect() { ctl query 'app_id:chora-probe kind:surface' | jq -c '.[0].rects["HEADLESS-1"] | map(floor)'; }
settled rect
[ "$(rect)" = "[14,14,1252,772]" ] || fail "the tile left does not fill the work area: $(rect)"
ctl capture --output HEADLESS-1 "$XDG_CONFIG_HOME/one.png" >/dev/null || fail "the capture of the tile left"
ok "a click on the close button of the focused tile closes it and the other fills the area"
