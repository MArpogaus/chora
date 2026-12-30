#!/bin/bash
# Gate of a file that is dragged with the mouse from one window into another,
# in each look: Thunar starts the drag with the newest serial that it has, and
# the file lies in the folder of the other window afterwards.
#
# tiling, xp, construct: two windows of Thunar, each with a folder of its own.
#   The window with the empty folder is in use. In xp and construct the press on
#   the file brings its window the keyboard, in tiling the pointer on its way
#   there does, and the drag must start all the same. In xp
#   the windows open over each other: one moves away first.
# mc shows one window at a time: the file goes onto a folder in its window.
#
# The hands are those of a persona (tests/persona/act.py). The file is the only
# item of its window, so it stands at the same place in each. The rects of a
# window that draws its own frame hold its shadow, so a point counts from the
# middle. Thunar runs without the session bus of the caller, whose Thunar would
# open the window elsewhere.
#
# Usage: tests/gate-file-drag.sh [LOOK...]   BIN: directory with the binaries
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
. "$repo/tests/persona-lib.sh"
need jq
need python3
need thunar
need_bins chora choractl chora-tiling chora-xp chora-construct chora-mc chora-assistant chora-notify chora-probe

unset DBUS_SESSION_BUS_ADDRESS
FIRST_ITEM=(235 175)
SECOND_ITEM=(370 175)

place() {
    admin query kind:surface | jq -c --arg t "$1" '[.[] | select(.surface.title // "" | startswith($t))][0]
        | (.rects["HEADLESS-1"] // empty) + .surface.size'
}
point() {
    jq -r --argjson x "$2" --argjson y "$3" '
        def at($start; $long; $size; $p): $start + $long / 2 + ($p - $size / 2) * ([1, $long / $size] | min) | round;
        "\(at(.[0]; .[2]; .[4]; $x)) \(at(.[1]; .[3]; .[5]; $y))"' <<<"$1"
}
in_use() { admin query kind:surface | jq -e --arg t "$1" 'any(.[]; .focused == true and (.surface.title // "" | startswith($t)))' >/dev/null; }
inside() { point "$1" "$(jq '.[4] * 0.8 | floor' <<<"$1")" "$(jq '.[5] * 0.6 | floor' <<<"$1")"; }
browse() {
    WAYLAND_DISPLAY=$(sed -n 's/^WAYLAND_DISPLAY=//p' "$dir/headless.out") admin run thunar "$dir/$1" >/dev/null ||
        fail "$look: the start of Thunar"
    until_ok "[ -n \"\$(place $1)\" ]" 60 || fail "$look: no window shows the folder $1"
}

cell() {
    look=$1
    persona_dir "file-drag-$look"
    mkdir -p "$dir/from" "$dir/into"
    echo text >"$dir/from/note.txt"
    PERSONA_DIR=$dir CHORA_BIN=$bin "$repo/tests/persona/session.sh" "$look" 1920x1200 >"$dir.out" 2>"$dir.err" &
    persona_up "the $look session"
    local from into x1 y1 x2 y2
    if [ "$look" = mc ]; then
        mkdir "$dir/from/folder"
        browse from
        settled "place from"
        from=$(place from)
        read -r x1 y1 <<<"$(point "$from" "${SECOND_ITEM[@]}")"
        read -r x2 y2 <<<"$(point "$from" "${FIRST_ITEM[@]}")"
        into=$dir/from/folder
    else
        browse from
        browse into
        settled "place from"
        settled "place into"
        if [ "$look" = xp ]; then
            admin call xp window.move "$(admin query kind:surface | jq -c '[.[] | select(.surface.title // "" | startswith("into"))][0]
                | {surface: .id, output: "HEADLESS-1", at: [1400, 60]}')" >/dev/null || fail "xp: the move of the window"
            settled "place into"
        fi
        read -r x2 y2 <<<"$(inside "$(place into)")"
        act click "$x2" "$y2" >/dev/null || fail "$look: the click into the window of the empty folder"
        until_ok "in_use into" 20 || fail "$look: the window of the empty folder is not in use"
        read -r x1 y1 <<<"$(point "$(place from)" "${FIRST_ITEM[@]}")"
        into=$dir/into
    fi
    act drag "$x1" "$y1" "$x2" "$y2" >/dev/null || fail "$look: the drag of the file"
    until_ok "[ -e '$into/note.txt' ]" 20 ||
        fail "$look: the file dragged from $x1 $y1 to $x2 $y2 did not go there: $(find "$dir/from" "$dir/into" -name note.txt)"
    ok "$look: a file dragged into $([ "$look" = mc ] && echo "a folder of its window" || echo "the other window, which was in use,") lies there"
    stop_session
}

[ $# -gt 0 ] || set -- tiling xp construct mc
for l in "$@"; do
    cell "$l"
done
