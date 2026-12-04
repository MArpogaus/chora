#!/bin/bash
# A tile moves by mouse (ti-60, swarm-7 r2 beginner/015): the focused tile
# wears a grip beside its close button, and a drag from the grip to another
# tile swaps the two. Two probe windows open, the second on the right and
# focused; the pointer takes its grip, moves over the left tile in steps and
# lets go: the second window is now on the left.
#
# Usage: tests/gate-tiling-drag.sh   BIN: directory with the binaries
# shellcheck disable=SC2016,SC2034
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need_bins chora choractl chora-tiling chora-probe
temp_config
session_start 1280x800 -- "$bin/chora-tiling"
grant screen.capture input.inject

for color in "255 255 255" "0 0 0"; do
    # shellcheck disable=SC2086 # the three channels
    started=$(ctl run "$bin/chora-probe" window $color) || fail "the run of a window"
    run_pid "$(sed -n 's/.*"pid":[[:space:]]*\([0-9]*\).*/\1/p' <<<"$started")"
done
until_ok '[ "$(ctl query "app_id:chora-probe kind:surface" | jq length)" = 2 ]' 120 || fail "two tiles did not open"

lefts() { ctl query 'app_id:chora-probe kind:surface' | jq -c '[.[] | {id, x: .rects["HEADLESS-1"][0]}] | sort_by(.x) | map(.id)'; }
settled lefts
before=$(lefts)
grips() {
    ctl query 'owner:tiling kind:rect' |
        jq -c '[.[] | select((.id | startswith("txg-")) and .rects["HEADLESS-1"] != null) | .rects["HEADLESS-1"]]'
}
settled grips
grip=$(grips)
[ "$(jq length <<<"$grip")" = 1 ] || fail "not exactly one grip shows (the focused tile's): $grip"
read -r x y w h < <(jq -r '.[0] | map(floor) | @tsv' <<<"$grip")
gx=$((x + w / 2))
gy=$((y + h / 2))
echo "[{\"pointer_move\": {\"position\": [$gx, $gy]}}, {\"button\": {\"state\": \"pressed\", \"hold\": true}}, {\"pointer_move\": {\"position\": [$((gx - 150)), $((gy + 150))]}}, {\"pointer_move\": {\"position\": [$((gx - 400)), $((gy + 250))]}}, {\"pointer_move\": {\"position\": [300, 400]}}, {\"button\": {\"state\": \"released\"}}]" |
    ctl inject - >/dev/null || fail "inject the drag"
want=$(jq -c 'reverse' <<<"$before")
until_ok '[ "$(lefts)" = "$want" ]' 40 || fail "the drag from the grip to the left tile did not swap them: before $before, after $(lefts)"
ok "a drag from the grip to another tile swaps the two tiles"
