#!/bin/bash
# A full-screen tile closes by mouse too (ti-64, swarm-7 r3 beginner3 014/015):
# a terminal that asked for full screen (foot -F) covers the output, and the
# close button of the focused tile still shows, inside the top right corner of
# the screen; a click on it, moved to in three steps, closes the window.
#
# Usage: tests/gate-tiling-close-full.sh   BIN: directory with the binaries
# shellcheck disable=SC2016
set -u
. "$(dirname "$0")/gate-lib.sh"
need foot
need jq
need_bins chora choractl chora-tiling
export CHORA_FLAVOR_DIR=$repo/flavors/tiling
temp_config
session_start 1280x800 -- "$bin/chora-tiling" --no-companions
grant screen.capture input.inject
ctl run "$bin/chora-tiling" --launch foot -F -T fullscreen tail -f /dev/null >/dev/null || fail "the run of foot"
window() { ctl query 'kind:surface' | jq -c '[.[] | select(.surface.title == "fullscreen") | .rects["HEADLESS-1"]][0]'; }
until_ok '[ "$(window)" = "[0.0,0.0,1280.0,800.0]" ]' 120 || fail "the terminal does not fill the output: $(window)"

buttons() {
    ctl query 'owner:tiling kind:rect' |
        jq -c '[.[] | select((.id | startswith("txd-")) and .rects["HEADLESS-1"] != null)
                | {id, r: .rects["HEADLESS-1"]}]'
}
settled buttons
shown=$(buttons) || fail "the query of the buttons"
[ "$(jq length <<<"$shown")" = 1 ] || fail "a full-screen tile shows no close button: $shown"
read -r x y w h < <(jq -r '.[0].r | map(floor) | @tsv' <<<"$shown")
[ "$x" -ge 0 ] && [ "$y" -ge 0 ] && [ $((x + w)) -le 1280 ] || fail "the close button is not on the screen: $shown"
cx=$((x + w / 2))
cy=$((y + h / 2))
echo "[{\"pointer_move\": {\"position\": [$((cx - 40)), $((cy + 30))]}}, {\"pointer_move\": {\"position\": [$((cx - 10)), $((cy + 8))]}}, {\"pointer_move\": {\"position\": [$cx, $cy]}}, {\"click\": {\"button\": 272}}]" |
    ctl inject - >/dev/null || fail "inject the click"
until_ok '[ "$(ctl query "kind:surface" | jq length)" = 0 ]' 40 ||
    fail "the click on the close button left the full-screen window open"
ok "a click on the close button of a full-screen tile closes it"
