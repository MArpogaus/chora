#!/bin/bash
# The clock calendar of the tiling bar takes no key from a client (ti-76,
# ti-74, swarm-8 r1 wave 5): the calendar is a tooltip of the real waybar, it
# owns no keyboard, and the Escape that a person presses to close it went to
# the terminal under it. The probe window is orange (200 100 50): the calendar
# shows where a pixel under it has another color. A shell reads Escape and then a letter as one Meta
# key, so the "l" of "ls" was gone ("echo SVEN1 ;s" on screen): the key that
# looked dropped was a stray Escape. Now one Escape closes the calendar and
# reaches no client; the keys after it, and the keys typed while the calendar
# shows, all reach the client.
#
# Usage: tests/gate-tiling-calendar-keys.sh   BIN: directory with the binaries
# shellcheck disable=SC2016
set -u
. "$(dirname "$0")/gate-lib.sh"
need waybar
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
shot=$XDG_CONFIG_HOME/calendar.png
log=$XDG_CONFIG_HOME/client.log
"$bin/chora-probe" window 200 100 50 --report >"$log" 2>&1 &
pids+=($!)
until_ok 'grep -q "^enter" "$log"' 120 || fail "the client did not get the keyboard"
until_ok 'ctl capture --output HEADLESS-1 "$shot" >/dev/null 2>&1 && [ -n "$(python3 -I "$repo/tests/png-find.py" "$shot" 14 300 24 167 139 250)" ]' 120 || fail "no accent pill of tag 1 in the bar"

calendar() { ctl capture --output HEADLESS-1 "$shot" >/dev/null 2>&1 && [ "$(pixel "$shot" 560 120)" != "200 100 50 255" ]; }
no_calendar() { ! calendar; }
keys() { grep -c '^key' "$log"; }
inject() { echo "$1" | ctl inject - >/dev/null || fail "inject $1"; }

show_calendar() {
    inject '[{"pointer_move": {"position": [600, 300]}}]'
    until_ok no_calendar 20 || fail "the calendar stays with the pointer off the clock"
    for wiggle in 0 1 2 3 4 5 6 7; do
        inject "[{\"pointer_move\": {\"position\": [$((630 + wiggle * 2)), 24]}}]"
        until_ok calendar 14 && return 0
    done
    fail "the calendar did not show over the clock"
}

show_calendar
: >"$log"
inject '[{"text": {"text": "ls"}}]'
until_ok '[ "$(keys)" = 2 ]' 40 || fail "typing ls under the calendar gave the client: $(tr '\n' ' ' <"$log")"
grep -qx 'key 38' "$log" || fail "the l did not reach the client: $(tr '\n' ' ' <"$log")"
ok "the keys typed while the calendar shows all reach the client"

show_calendar
: >"$log"
inject '[{"shortcut": {"keys": "Escape"}}]'
until_ok no_calendar 40 || fail "one Escape did not close the calendar (ti-74)"
inject '[{"text": {"text": "ls"}}]'
until_ok '[ "$(keys)" -ge 2 ]' 40 || fail "typing ls after the Escape gave the client: $(tr '\n' ' ' <"$log")"
grep -qx 'key 1' "$log" && fail "the Escape that closes the calendar reached the client (ti-76): $(tr '\n' ' ' <"$log")"
[ "$(keys)" = 2 ] || fail "the client got other keys than the two of ls: $(tr '\n' ' ' <"$log")"
ok "one Escape closes the calendar and reaches no client, the keys after it all do"

: >"$log"
inject '[{"shortcut": {"keys": "Escape"}}]'
until_ok '[ "$(keys)" = 1 ]' 40 || fail "an Escape with no calendar did not reach the client: $(tr '\n' ' ' <"$log")"
ok "an Escape with no calendar is the client's"
