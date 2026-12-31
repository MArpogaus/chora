#!/bin/sh
# The tags of the panel: asks chora-tiling once and writes the JSON of the
# custom modules of waybar, one line for each of the nine tags, into
# tags-OUTPUT of CHORA_PANEL, the folder that waybar.sh names. Then it sends
# SIGRTMIN+5 to waybar, and each module reads its line. It prints nothing.
# Without an answer it asks again after a second, three times in all, and
# leaves the file as it was. A waybar that names no output to its modules
# (seen with 0.9.24) has the file "tags-", of the output in use. jq is needed.
# Usage: sh tags.sh [PID]   PID: the waybar that runs it; without one, before
#   a waybar starts, there is nobody to tell
file=$CHORA_PANEL/tags-$WAYBAR_OUTPUT_NAME
ask() {
    choractl call tiling get_tags 2>/dev/null | jq -c -f "${0%/*}/tags.jq" >"$file.new" 2>/dev/null
    [ -s "$file.new" ]
}
ask || { sleep 1 && ask; } || { sleep 1 && ask; } || exit 0
mv "$file.new" "$file"
[ -z "${1:-}" ] || kill -s RTMIN+5 "$1"
