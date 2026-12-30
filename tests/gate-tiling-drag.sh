#!/bin/bash
# A tile moves by mouse (ti-60, swarm-7 r2 beginner/015): the focused tile
# wears a grip beside its close button, and a drag from the grip to another
# tile swaps the two. Two probe windows open, the second, focused, is
# the master; the pointer takes its grip, moves over the other tile in steps
# and lets go: the two have changed places.
# A drag of the space between the two moves it with the pointer: one tile gets
# wider by what the other loses, and the space keeps its width. Its pill shows
# while the pointer is over it, and goes with the pointer.
# Then the focused tile floats. A drag from its grip moves it with the pointer,
# and it stays where the button goes up. Super and the right button take its
# left top corner: it follows the pointer, and the right bottom corner stays.
# While a window is held by its grip, a strip with the tags shows beside the bar
# of the screen: let go on its last cell the floating window tiles again, and
# let go on a number it goes to that tag. The strip goes with the button.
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
over=320
[ "$gx" -ge 640 ] || over=960
echo "[{\"pointer_move\": {\"position\": [$gx, $gy]}}, {\"button\": {\"state\": \"pressed\", \"hold\": true}}, {\"pointer_move\": {\"position\": [$(((gx + over) / 2)), $((gy + 150))]}}, {\"pointer_move\": {\"position\": [$over, 400]}}, {\"button\": {\"state\": \"released\"}}]" |
    ctl inject - >/dev/null || fail "inject the drag"
want=$(jq -c 'reverse' <<<"$before")
until_ok '[ "$(lefts)" = "$want" ]' 40 || fail "the drag from the grip to the left tile did not swap them: before $before, after $(lefts)"
ok "a drag from the grip to another tile swaps the two tiles"

sides() { ctl query 'app_id:chora-probe kind:surface' | jq -c '[.[].rects["HEADLESS-1"] | map(round) | [.[0], .[2]]] | sort'; }
settled sides
parted=$(sides)
read -r sx sy want < <(jq -r '. as [$l, $r] | ($l[0] + $l[1]) as $end | [(($end + $r[0]) / 2 | floor), 400,
    ([[$l[0], $l[1] + 160], [$r[0] + 160, $r[1] - 160]] | tojson)] | join(" ")' <<<"$parted")
echo "[{\"pointer_move\": {\"position\": [$sx, $sy]}}, {\"button\": {\"state\": \"pressed\", \"hold\": true}}, {\"pointer_move\": {\"position\": [$((sx + 70)), $sy]}}, {\"pointer_move\": {\"position\": [$((sx + 160)), $((sy + 30))]}}, {\"button\": {\"state\": \"released\"}}]" |
    ctl inject - >/dev/null || fail "inject the drag of the space between the tiles"
until_ok '[ "$(sides)" = "$want" ]' 40 || fail "the space between the tiles does not follow the pointer from $parted to $want: $(sides)"
shared=$want
ok "a drag of the space between two tiles shares the width anew"
pill() { ctl query 'id:tsm-HEADLESS-1' | jq -c '.[0].rects != {}'; }
until_ok '[ "$(pill)" = true ]' 40 || fail "no pill shows under the pointer"
echo "[{\"pointer_move\": {\"position\": [200, 500]}}]" | ctl inject - >/dev/null || fail "move off the space"
until_ok '[ "$(pill)" = false ]' 40 || fail "the pill stays when the pointer has left"
ok "the pill of the space shows under the pointer only"

box() { ctl query 'app_id:chora-probe kind:surface' | jq -c '[.[] | select(.focused)][0].rects["HEADLESS-1"] | map(round)'; }
key Super+Ctrl+space
settled box
settled grips
floats=$(box)
read -r x y w h < <(jq -r '@tsv' <<<"$floats")
read -r gx gy < <(jq -r '.[0] | "\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)"' <<<"$(grips)")
echo "[{\"pointer_move\": {\"position\": [$gx, $gy]}}, {\"button\": {\"state\": \"pressed\", \"hold\": true}}, {\"pointer_move\": {\"position\": [$((gx - 40)), $((gy + 30))]}}, {\"pointer_move\": {\"position\": [$((gx - 100)), $((gy + 60))]}}, {\"button\": {\"state\": \"released\"}}]" |
    ctl inject - >/dev/null || fail "inject the drag of the floating window"
want="[$((x - 100)),$((y + 60)),$w,$h]"
until_ok '[ "$(box)" = "$want" ]' 40 || fail "the grip does not move the floating window from $floats to $want: $(box)"
ok "a drag from the grip moves a floating window"
read -r x y w h < <(jq -r '@tsv' <<<"$want")
floats=$want
inject "[{\"pointer_move\": {\"position\": [$((x + 20)), $((y + 20))]}}, {\"key\": {\"key\": \"Super_L\", \"state\": \"pressed\"}},
    {\"button\": {\"button\": 273, \"state\": \"pressed\", \"hold\": true}}, {\"pointer_move\": {\"position\": [$((x + 80)), $((y + 60))]}},
    {\"button\": {\"button\": 273, \"state\": \"released\"}}, {\"key\": {\"key\": \"Super_L\", \"state\": \"released\"}}]"
want="[$((x + 60)),$((y + 40)),$((w - 60)),$((h - 40))]"
until_ok '[ "$(box)" = "$want" ]' 40 || fail "Super and the right button do not resize the floating window from $floats to $want: $(box)"
ok "Super and the right button resize a floating window from its near corner"

strip() { ctl query "id:tiling-strip-$1" | jq -c '.[0].rects["HEADLESS-1"] // empty'; }
carry() {
    cell=$1
    settled grips
    read -r gx gy < <(jq -r '.[0] | "\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)"' <<<"$(grips)")
    inject "[{\"pointer_move\": {\"position\": [$gx, $gy]}}, {\"button\": {\"state\": \"pressed\", \"hold\": true}},
        {\"pointer_move\": {\"position\": [$((gx - 20)), $((gy + 20))]}}]"
    until_ok '[ -n "$(strip "$cell")" ]' 40 || fail "no cell $cell shows while the grip is held"
    read -r cx cy < <(jq -r '"\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)"' <<<"$(strip "$cell")")
    inject "[{\"pointer_move\": {\"position\": [$cx, $cy]}}]"
    [ -z "${SHOTS:-}" ] || ctl capture "$SHOTS/strip-$cell.png" >/dev/null
    inject "[{\"button\": {\"state\": \"released\"}}]"
    until_ok '[ -z "$(strip "$cell")" ]' 40 || fail "the strip stays after the button went up"
}
carry float
until_ok '[ "$(sides)" = "$shared" ]' 40 || fail "the window does not tile again as $shared: $(sides)"
ok "let go on the last cell of the strip, a floating window tiles again"
held=$(ctl query 'app_id:chora-probe kind:surface' | jq -r '.[] | select(.focused).id')
carry 3
shown() { ctl query 'app_id:chora-probe kind:surface' | jq -c '[.[] | select(.rects["HEADLESS-1"] != null).id]'; }
until_ok '[ "$(shown | jq length)" = 1 ]' 40 || fail "two windows still show on tag 1: $(shown)"
key Super+3
until_ok '[ "$(shown)" = "[\"$held\"]" ]' 40 || fail "tag 3 does not show the window $held: $(shown)"
ok "let go on a number of the strip, a window goes to that tag"
