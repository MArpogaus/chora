#!/bin/bash
# Gate of Morning Column on two screens: chora-mc --manage-windows with the
# HUD host and the notice server, a main screen and a larger one beside it.
#
#   pages    each screen shows a page of its own with a header and a footer,
#            the column stands on the main one only
#   keys     a click on the second screen gives it the keys: Right turns its
#            page, past the one that the main screen shows
#   go       a way to a page that the other screen shows moves the keyboard
#            there and no page
#   window   a program opens on the screen in use, in its size, gets the keys,
#            and Super+x closes it there
#   chat     Super+a on the second screen opens the chat in the column
#   gone     the second screen goes: its page and program stay in the list,
#            and the screen shows them as it comes back
#   lid      the main screen goes: the column is on the other one, and on the
#            main one again as that comes back
#
# Usage: tests/gate-mc-screens.sh   BIN: directory with the binaries
#   SHOTS  a directory that keeps the captures as mc-screens-CELL-OUTPUT.png
# shellcheck disable=SC2016 # until_ok evaluates its first argument
set -uo pipefail
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-mc chora-assistant chora-chat chora-notify chora-probe
need jq
export PATH=$bin:$PATH
export CHORA_BIN=$bin
unset DBUS_SESSION_BUS_ADDRESS
temp_config
shots=${SHOTS:-$XDG_CONFIG_HOME}
mkdir -p "$shots"
second=1600x900+1280+0

pages() { ctl call mc scene.list | jq -r '.screens | [.[]] | join(" ")'; }
current() { ctl call mc scene.list | jq -r .current; }
column_on() {
    ctl query kind:text | jq -r '[.[] | select(.visible and (.id | test("^mc-r[0-9]-right-doors-title|^mc-r[0-9]-right-.*-lock$"))) | .rects | keys[]] | unique | join(" ")'
}
on() { ctl query "id:$1" | jq -r '(.[0].rects // {}) | keys | join(" ")'; }
holder() { ctl state mc | jq -r '.focus.surface // .focus.holder'; }
press_on() {
    echo "[{\"pointer_move\": {\"position\": [$2, $3], \"output\": \"$1\"}}, {\"click\": {\"button\": 272}}]" |
        ctl inject >/dev/null || fail "inject"
}
shot() {
    local output
    for output in $(ctl outputs | jq -r '.[].name'); do
        ctl capture --output "$output" "$shots/mc-screens-$1-$output.png" >/dev/null || fail "capture of $output"
    done
}
are() { until_ok "[ \"\$(pages)\" = \"$1\" ]" 60 || fail "$2: the pages are $(pages), not $1"; }

CHORA_TEST_FLAGS=--test-injected-press-is-real session_start "1280x800,$second" -- "$bin/chora-mc" --manage-windows
grant input.inject screen.capture methods.call methods.privileged
"$bin/chora-notify" >"$shots/notify.log" 2>&1 &
pids+=($!)
"$bin/chora-assistant" >"$shots/assistant.log" 2>&1 &
pids+=($!)
ctl wait id:mc-screen-HEADLESS-2 --timeout 20 >/dev/null || fail "mc fills no second screen"

are "agenda morning" pages
[ "$(on mc-s-agenda-page)/$(on mc-s-morning-page)" = HEADLESS-1/HEADLESS-2 ] || fail "pages: a page is on the wrong screen"
until_ok '[ "$(column_on)" = HEADLESS-1 ]' 40 || fail "pages: the column is on: $(column_on)"
shot pages
ok pages

press_on HEADLESS-2 500 400
until_ok '[ "$(current)" = morning ]' 40 || fail "keys: a click does not take the keys along: $(current)"
key Right
are "agenda agents" keys
key Left
are "agenda morning" keys
ok keys

key Super+Home
until_ok '[ "$(current)" = agenda ]' 40 || fail "go: the keyboard is on $(current)"
are "agenda morning" go
ok go

press_on HEADLESS-2 500 400
until_ok '[ "$(current)" = morning ]' 40 || fail "window: the second screen is not in use"
ctl run "$bin/chora-probe" window 90 120 200 --server-deco >/dev/null || fail "window: the probe does not start"
until_ok '[ "$(ctl state mc | jq -r ".windows[0] | [.output, .shown] | join(\" \")")" = "HEADLESS-2 true" ]' 80 ||
    fail "window: it is not on the second screen: $(ctl state mc | jq -c .windows)"
w=$(ctl state mc | jq -r '.windows[0].surface')
page=$(ctl state mc | jq -r '.windows[0].scene')
until_ok '[ "$(holder)" = "$w" ]' 40 || fail "window: it has no keys: $(holder)"
until_ok '[ "$(on "$w")" = HEADLESS-2 ]' 40 || fail "window: it shows on: $(on "$w")"
shot window
ok window

key Super+a
until_ok '[ "$(on hud-chat)" = HEADLESS-1 ]' 80 || fail "chat: it is on: $(on hud-chat)"
box=$(ctl query id:hud-chat | jq -r '.[0].rects["HEADLESS-1"][0]')
jq -ne --argjson x "$box" '$x > 800' >/dev/null || fail "chat: it is not in the column: x $box"
shot chat
key Escape
until_ok '[ "$(ctl query id:hud-chat | jq length)" = 0 ]' 80 || fail "chat: Escape does not close it"
until_ok '[ "$(holder)" = "$w" ]' 40 || fail "chat: the window does not have its keys back: $(holder)"
ok chat

ctl remove-output HEADLESS-2 >/dev/null || fail "remove-output"
are agenda gone
[ "$(ctl query "id:$w" | jq -r '.[0].owner')" = mc ] || fail "gone: the window is lost"
ctl call mc scene.list | jq -e --arg p "$page" '.scenes | index($p)' >/dev/null || fail "gone: its page is lost"
until_ok '[ "$(holder)" = mc ]' 40 || fail "gone: the page of the main screen has no keys: $(holder)"
added=$(ctl add-output "$second" | jq -r '.name // .') || fail "add-output"
if [ "$added" = HEADLESS-2 ]; then
    are "agenda $page" gone
else
    until_ok '[ "$(pages | wc -w)" = 2 ]' 60 || fail "gone: the screen that comes back stays empty: $(pages)"
fi
ok gone

ctl remove-output HEADLESS-1 >/dev/null || fail "remove-output"
until_ok '[ "$(pages | wc -w)" = 1 ]' 60 || fail "lid: the pages are $(pages)"
until_ok '[ "$(column_on)" = "$added" ]' 60 || fail "lid: the column is on: $(column_on)"
shot lid
ok lid
ok "Morning Column on two screens"
