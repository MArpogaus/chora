#!/bin/bash
# `tiling.get_tags` answers the tags of each output, and the jq filter of
# the tags module of waybar turns the answer into the text of the module:
# a window on tag 1 makes it focused and occupied, the tag that the other
# output shows is away, a move to tag 3 makes tag 3 occupied.
#
# Usage: tests/gate-0.9-tiling-tags.sh   BIN: directory with the binaries
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need_bins chora choractl chora-tiling chora-probe
temp_config
session_start 640x480,640x480+640+0 -- "$bin/chora-tiling"
tags() {
    local answer
    answer=$(ctl call tiling get_tags) || return 1
    WAYBAR_OUTPUT_NAME=$1 \
        jq -c --argjson n "${2:-1}" -f "$repo/flavors/tiling/waybar/tags.jq" <<<"$answer"
}

started=$(ctl run "$bin/chora-probe" window 255 0 0) || fail "the run of the window"
pid=$(sed -n 's/.*"pid":[[:space:]]*\([0-9]*\).*/\1/p' <<<"$started")
[ -n "$pid" ] || fail "the run of the window"
run_pid "$pid"
for _ in $(seq 50); do
    surface=$(ctl query 'app_id:chora-probe kind:surface' |
        sed -n 's/^ *"id": *"\([^"]*\)".*/\1/p' | head -n 1)
    [ -n "$surface" ] && break
    sleep 0.2
done
[ -n "$surface" ] || fail "no window"
answer=$(ctl call tiling get_tags)
[ "$(echo "$answer" | jq '.outputs | length')" = 2 ] || fail "not two outputs: $answer"
first=$(echo "$answer" | jq -r '.outputs[] | select(.focused) | .name')
echo "$answer" | jq -e --arg o "$first" '.outputs[] | select(.name == $o) | .tags[0]
    | .shown and .focused and .occupied and (.urgent | not)' >/dev/null ||
    fail "tag 1 of $first: $answer"
[ "$(tags "$first" 1)" = '{"text":"1","class":["current"]}' ] || fail "the module: $(tags "$first" 1)"
other=$(echo "$answer" | jq -r '.outputs[] | select(.focused | not) | .name')
[ "$(tags "$other" 1)" = '{"text":"1","class":["current","away"]}' ] ||
    fail "tag 1 of the other screen: $(tags "$other" 1)"
ok "a window makes tag 1 of $first focused and occupied, and tag 1 of $other is away"

ctl call tiling move_to_tag "{\"surface\": \"$surface\", \"tag\": 3}" >/dev/null ||
    fail "move_to_tag"
[ "$(tags "$first" 3)" = '{"text":"3","class":["occupied"]}' ] || fail "the module: $(tags "$first" 3)"
[ "$(tags "$first" 2)" = '{"text":"2","class":["empty"]}' ] || fail "tag 2: $(tags "$first" 2)"
ok "the window on tag 3 makes it occupied"
