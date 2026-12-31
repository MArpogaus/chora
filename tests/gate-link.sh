#!/bin/bash
# A link that the person opens in a terminal goes to a program that runs
# already, which activates its window with the token of the terminal. The
# look shows it: xp, mc and the construct go to the window with the
# keyboard, tiling marks its tag. A program that activates itself while the
# person types takes them nowhere. The terminal is foot in its URL mode,
# which hands the token to the program as a browser gets it.
#
# Usage: tests/gate-link.sh [LOOK...]   BIN: directory with the binaries
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
need foot
need jq
need_bins chora choractl
python3 -I -c 'import gi; gi.require_version("Gtk", "3.0")' 2>/dev/null || skip "no GTK 3 for Python"
if [ $# != 1 ]; then
    [ $# -gt 0 ] || set -- tiling xp mc construct
    for look; do "$0" "$look" || fail "the link in $look"; done
    exit 0
fi
look=$1
need_bins "chora-$look"
temp_config
work=$XDG_CONFIG_HOME
export PATH=$bin:$PATH GDK_BACKEND=wayland CHORA_TEST_FLAGS=--test-injected-press-is-real
mkdir "$work/foot"
mkfifo "$work/tokens"
printf '#!/bin/sh\necho "$XDG_ACTIVATION_TOKEN" >"%s"\n' "$work/tokens" >"$work/open"
chmod +x "$work/open"
printf '[url]\nlaunch=%s\n' "$work/open" >"$work/foot/foot.ini"
session_start 1280x800 -- "$bin/chora-$look"
grant input.inject
ctl wait "owner:$look" >/dev/null || fail "no $look: $(core_diag)"

window() { ctl query kind:surface | jq -r --arg app "$1" '.[] | select(.surface.app_id == $app)'; }
has_keys() { window "$1" | jq -e .focused >/dev/null; }
marked() { ctl call tiling get_tags '{}' | jq -e '.outputs[].tags[] | select(.tag == 1) | .urgent' >/dev/null; }
seen() { window "$1" | jq -c '[.focused, .rects]'; }

exec 3<>"$work/tokens"
"$repo/tests/link-window.py" <&3 >"$work/link.log" 2>&1 &
pids+=($!)
until_ok 'test -n "$(window link-window)"' 60 || fail "no window for the link: $(cat "$work/link.log")"
[ "$look" != tiling ] || key Super+2
foot sh -c 'echo; echo https://example.org/; exec cat' >"$work/foot.log" 2>&1 &
pids+=($!)
until_ok 'test -n "$(window foot)"' 60 || fail "no terminal: $(cat "$work/foot.log")"
if [ "$look" = construct ]; then
    pane=$(ctl call construct construct.list | jq -r '.panes[].name | select(test("foot"))')
    ctl call construct pane.fly "{\"name\": \"$pane\"}" >/dev/null || fail "no way to the terminal"
fi
until_ok 'has_keys foot' 40 || fail "$look: the terminal has no keyboard: $(seen foot)"
settled "seen foot" 40

ctl events surface.requested >"$work/events" 2>&1 &
pids+=($!)
until_ok 'test -e "$work/events"' 8
key a
echo >&3
until_ok 'grep -q activate "$work/events"' 40 || fail "the program does not activate itself: $(cat "$work/link.log")"
settled "seen foot" 40
has_keys foot || fail "$look: a program that activates itself takes the person away"
ok "$look: a program that activates itself leaves the person in the terminal"
[ "$look" != tiling ] || {
    key Super+1
    until_ok 'has_keys link-window' 40 || fail "tiling: no way to the first tag"
    key Super+2
    until_ok 'has_keys foot && ! marked' 40 || fail "tiling: the mark stays"
}

key Control+Shift+o
settled "seen foot" 20
key s
until_ok 'grep -q "\"asked\":true" "$work/events"' 40 || fail "$look: nobody asked: $(cat "$work/events" "$work/foot.log")"
if [ "$look" = tiling ]; then
    until_ok marked 40 || fail "tiling: the tag of the link has no mark"
    ok "tiling: the tag of the link has a mark"
else
    until_ok 'has_keys link-window' 40 || fail "$look: the link seems to do nothing: $(seen link-window)"
    ok "$look: the link shows its window, which has the keyboard"
fi
