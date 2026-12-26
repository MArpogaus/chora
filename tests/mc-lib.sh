#!/bin/bash
# The readers of the mc gates, sourced after gate-lib.sh: which texts and
# marks mc shows, and where.
# has_text TEXT wants a whole line; text_rect TEXT and rect_of END print the
# rect [x, y, w, h] of a text or of the rect whose id ends with END; bars
# counts the focus bars; column_shows is true while the margin column shows,
# however few rows of the key list fit in it; click_text TEXT needs a `click X Y` of the gate.
# page_nodes text|rect answers the nodes of mc of that kind as a person sees
# them: without a new copy of a region that is not placed yet, whose areas
# have one pixel and whose texts lie at the top.
# A gate that needs another form of one defines its own after the source.
#
# Usage: . tests/mc-lib.sh

# shellcheck disable=SC2034 # the gates select with it too
shown='select(.visible and (.rects | length) > 0)'
page_nodes() {
    ctl query "owner:mc" | jq -c --arg kind "$1" '
        def copy: (.id | capture("^(?<name>mc-r[01]-[a-z]+)-").name)? // "";
        ([.[] | select((.id | endswith("-hit")) and any(.rects[]?; .[2] * .[3] <= 1)) | copy] | unique) as $unplaced |
        map(select(.kind == $kind and (copy as $c | $unplaced | index($c) | not)))'
}
texts() { page_nodes text | jq -r ".[] | $shown | .text"; }
has_text() { texts | grep -qxF -- "$1"; }
column_shows() { has_text KEYS; }
text_rect() {
    page_nodes text | jq -c --arg t "$1" \
        '[.[] | select(.visible and (.rects | length) > 0 and .text == $t)][0].rects | to_entries[0].value'
}
rect_of() {
    page_nodes rect | jq -c --arg s "$1" \
        '[.[] | select((.id | endswith($s)) and (.rects | length) > 0)][0].rects | to_entries[0].value'
}
bars() { page_nodes rect | jq -r '[.[] | select((.id | endswith("-mark")) and .opacity == 1 and (.rects | length) > 0)] | length'; }
current() { ctl call mc scene.list '{}' | jq -r '.current'; }
move_to() { echo "[{\"pointer_move\": {\"position\": [$1, $2]}}]" | ctl inject >/dev/null || fail "inject move"; }
click_text() {
    local at
    at=$(page_nodes text | jq -r --arg t "$1" \
        "[.[] | $shown | select(.text == \$t)][0].rects | to_entries[0].value | \"\\(.[0] + .[2] / 2 | floor) \\(.[1] + .[3] / 2 | floor)\"") || return 1
    # shellcheck disable=SC2086 # two words, X and Y
    click $at
}
