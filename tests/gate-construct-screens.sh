#!/bin/bash
# Gate of the construct on two screens (docs/configuration.md, "More than
# one screen"): each screen shows the room, a window in full view on each
# takes the first click and the keys, and no window is lost when a screen,
# a look or the construct itself goes.
#
# The terminal of the construct is a probe that writes what it hears to a log
# of its own, 1.log for the first and so on. The still screens wait for the
# hint of the way out, which fades three seconds after the person came in.
#
# Usage: tests/gate-construct-screens.sh   BIN: directory with the binaries
# shellcheck disable=SC2016
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-tiling chora-probe
need jq
temp_config
work=$XDG_CONFIG_HOME
export PATH=$bin:$PATH CHORA_TEST_FLAGS=--test-injected-press-is-real
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}

cat >"$work/program.sh" <<SH
#!/bin/sh
n=1
until mkdir "$work/\$n.taken" 2>/dev/null; do n=\$((n + 1)); done
exec "$bin/chora-probe" window \$((n * 60)) 80 160 --report >"$work/\$n.log" 2>&1
SH
chmod +x "$work/program.sh"
mkdir -p "$work/chora"
printf 'terminal: %s\n' "$work/program.sh" >"$work/chora/chora-construct.yaml"

room() { ctl query "id:construct-rest-$1-construct" | jq -e 'length == 1' >/dev/null; }
parent() { ctl query "id:$1" | jq -r '.[0].parent'; }
space_on() { [ "$(parent construct)" = "screen:$1" ]; }
heard() { grep -c "^$2" "$work/$1.log" 2>/dev/null || true; }
window_on() {
    ctl state construct | jq -e --arg s "$1" --arg o "$2" '.windows[] | select(.surface == $s) | .output == $o and .shown' >/dev/null
}
windows() { ctl query 'kind:surface owner:construct' | jq length; }
rests() { ctl state construct | jq -e '.busy == []' >/dev/null; }
click_on() { inject "[{\"pointer_move\": {\"position\": [$2, $3], \"output\": \"$1\"}}, {\"click\": {}}]"; }
picture_click() {
    local x y
    read -r x y < <(ctl query "id:construct-rest-$1-construct-pane-$2" | jq -r --arg o "$1" '.[0].rects[$o] | "\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)"')
    click_on "$1" "$x" "$y"
}
in_the_middle() {
    local size
    size=$(ctl outputs | jq -c --arg o "$2" '.[] | select(.name == $o) | .size')
    ctl query "id:$1" | jq -e --arg o "$2" --argjson s "$size" '.[0].rects[$o] as [$x, $y, $w, $h]
        | (2 * $x + $w - $s[0] | fabs) <= 2 and (2 * $y + $h - $s[1] | fabs) <= 2' >/dev/null
}
open_window() {
    local before
    before=$(windows)
    key Super+t
    until_ok "[ \"\$(windows)\" = $((before + 1)) ] && rests" 60 || fail "Super+t opened no window"
    until_ok "ctl state construct | jq -e '.focus.surface == \"s$((before + 1))\"' >/dev/null" || fail "the new window has no keyboard"
}

session_start 1280x800 -- "$bin/chora-construct"
grant input.inject screen.capture methods.call
ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
open_window
[ "$(ctl query 'owner:construct' | jq '[.[] | select(.id | startswith("construct-rest-"))] | length')" = 0 ] ||
    fail "one screen has nodes of a second one"
ok "one screen has no resting room"

"$bin/choractl" add-output 1600x900+1280+0 >/dev/null || fail "add-output"
until_ok 'room HEADLESS-2' || fail "the second screen shows no room"
until_ok "ctl query 'id:construct-rest-HEADLESS-2-construct-pane-s1' | jq -e '.[0].rects[\"HEADLESS-2\"]' >/dev/null" ||
    fail "the room of the second screen has no picture of the window"
ok "a screen that comes shows the room with a picture of the window"

key Super+Ctrl+j
until_ok 'space_on HEADLESS-2 && window_on s1 HEADLESS-1' || fail "Super+Ctrl+j did not go to the second screen, or the window left the first"
open_window
until_ok 'window_on s2 HEADLESS-2 && window_on s1 HEADLESS-1' || fail "no window in full view on each screen: $(ctl state construct | jq -c .windows)"
ok "each screen has a window in full view"

frames() { ctl render-stats | jq -c '.outputs | map_values(.damaged_frames)'; }
still() { before=$(frames) && holds '[ "$(frames)" = "$before" ]' 4; }
until_ok still 20 || fail "two still screens draw: $before, then $(frames)"
ok "two still screens draw nothing"

clicks=$(heard 1 press)
click_on HEADLESS-1 400 300
until_ok "[ \"\$(heard 1 press)\" -gt $clicks ]" || fail "the first click did not reach the window on the other screen"
until_ok 'space_on HEADLESS-1' || fail "the click did not make its screen the one in use"
one=$(heard 1 'key ') two=$(heard 2 'key ')
key x
until_ok "[ \"\$(heard 1 'key ')\" -gt $one ]" || fail "the clicked window does not hear the keys"
[ "$(heard 2 'key ')" = "$two" ] || fail "the window on the screen left behind hears the keys"
ok "the first click and the keys go to the window on the other screen"

key Alt+Escape
until_ok 'rests && [ "$(parent s1)" = construct-pane-s1 ]' || fail "Alt+Escape did not step out on the screen in use"
key Super+Ctrl+j
until_ok 'space_on HEADLESS-2 && rests' || fail "no way to the second screen"
clicks=$(heard 1 press)
picture_click HEADLESS-1 s1
until_ok "space_on HEADLESS-1 && ctl state construct | jq -e '.focus.surface == \"s1\"' >/dev/null" || fail "a click on the picture did not give its window the keyboard"
[ "$(heard 1 press)" = "$clicks" ] || fail "the click on a picture reached the program, which the docs deny"
ok "a click on a picture gives its window the keyboard and goes to no program"

pose() { ctl query "id:$1-pose" | jq -ce '.[0].transform'; }
all_windows() { ctl query id:construct-hint-overview | jq -e '.[0].visible' >/dev/null; }
rested=$(pose construct-rest-HEADLESS-2-construct) || fail "the camera of the second screen has no place"
key Super+w
until_ok 'rests && all_windows' || fail "Super+w does not show all windows"
[ "$(pose construct-rest-HEADLESS-2-construct)" = "$rested" ] || fail "Super+w moved the camera of the second screen"
key Super+Ctrl+j
until_ok 'space_on HEADLESS-2 && rests && ! all_windows' || fail "Super+Ctrl+j did not end the view of all windows, or stayed"
key Super+w
until_ok 'rests && all_windows' || fail "Super+w does not show all windows on the second screen"
picture_click HEADLESS-1 s1
until_ok "space_on HEADLESS-1 && rests && ! all_windows && ctl state construct | jq -e '.focus.surface == \"s1\"' >/dev/null" || fail "a click on a picture did not end the view of all windows, or did not reach its window"
ok "the view of all windows stays on its screen and ends with a change of the screen"

key Super+o
until_ok 'space_on HEADLESS-2 && window_on s1 HEADLESS-2 && rests && in_the_middle s1 HEADLESS-2' || fail "Super+o did not take the window to the second screen: $(ctl query id:s1 | jq -c '.[0].rects')"
until_ok "ctl query id:s1 | jq -e '.[0].rects[\"HEADLESS-2\"][2] == 1600' >/dev/null" || fail "the window did not get the size of the second screen"
ok "Super+o takes the window along at the size of the other screen"

key Super+Ctrl+k
until_ok 'space_on HEADLESS-1 && rests' || fail "Super+Ctrl+k did not go back"
"$bin/choractl" remove-output HEADLESS-2 || fail "remove-output"
until_ok '! room HEADLESS-2 && [ "$(parent s1)" = construct-pane-s1 ]' || fail "the window of the screen that went is not in the room: $(parent s1)"
[ "$(windows)" = 2 ] || fail "a window is lost with the screen"
ok "a screen that goes leaves its window in the room"

new=$("$bin/choractl" add-output 1600x900+1280+0 | jq -r .name)
until_ok "room $new" || fail "the screen that came back shows no room"
"$bin/chora-tiling" --no-companions --output "$new" >"$work/tiling.log" 2>&1 &
tiling=$!
pids+=("$tiling")
until_ok "! room $new" || fail "the room covers the screen of tiling"
holds "! room $new" 2 || fail "the room came back over tiling"
kill "$tiling"
until_ok "room $new" || fail "the room did not come back after tiling went"
ok "a screen of another look stays with that look"

key Super+Ctrl+j
until_ok "space_on $new && rests" || fail "no way to $new"
key Tab
until_ok "ctl state construct | jq -e '.open != []' >/dev/null" || fail "Tab opened no list"
key Return
until_ok "rests && ctl state construct | jq -e '.open == []' >/dev/null && window_on \"\$(ctl state construct | jq -r .focus.surface)\" $new" || fail "no window in full view on $new"
used=$(ctl state construct | jq -r .focus.surface)
until_ok "ctl query id:$used | jq -e '.[0].rects[\"$new\"][2] == 1600' >/dev/null" || fail "$used does not fill $new"
construct=$(session_pids -x chora-construct)
kill -KILL "$construct"
"$bin/chora-construct" >"$work/again.log" 2>&1 &
pids+=($!)
until_ok "[ \"\$(windows)\" = 2 ] && room HEADLESS-1 && ctl state construct | jq -e '.windows | length == 2' >/dev/null" 60 ||
    fail "a construct that starts after a crash has $(windows) of 2 windows: $(tail -n 3 "$work/again.log")"
until_ok "space_on $new && rests && window_on $used $new && ctl state construct | jq -e '.focus.surface == \"$used\"' >/dev/null" ||
    fail "after the crash the person is not in $used on $new: $(ctl state construct | jq -c '[.windows, .focus]')"
ok "after a crash both windows are back, and the person in theirs on its screen"

"$bin/choractl" remove-output "$new" || fail "remove-output $new"
until_ok "space_on HEADLESS-1 && window_on $used HEADLESS-1" || fail "the window in use did not come to the screen that is left"
[ "$(windows)" = 2 ] || fail "a window is lost with the screen in use"
ok "the window in use comes to the screen that is left"
if until_ok "in_the_middle $used HEADLESS-1" 10; then
    ok "it lies in the middle of that screen"
else
    fail "the window in full view is not in the middle of the screen that is left"
fi
