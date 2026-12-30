#!/bin/bash
# A full-screen window covers the bar on its own screen, also while the
# person works on the other one, where the bar stays: a film on the monitor
# and the work on the laptop.
#
# Usage: tests/gate-tiling-full-two.sh   BIN: directory with the binaries
#   SHOT  a directory that keeps the captures
# waybar, foot, jq and the binaries are needed.
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/doors/lib.sh"
need waybar
need foot
need jq
need_bins chora choractl chora-tiling
temp_config
doors_fakes
export CHORA_FLAVOR_DIR=$repo/flavors/tiling HOME=$fakes/home
mkdir -p "$HOME"
[ -z "${SHOT:-}" ] || mkdir -p "$SHOT"
laptop=HEADLESS-1 monitor=HEADLESS-2 red="192 32 64 255"

at() {
    ctl capture --output "$1" "$fakes/$1.png" >"$fakes/capture.log" 2>&1 && pixel "$fakes/$1.png" "$2" 24
}
keep() { [ -z "${SHOT:-}" ] || cp "$fakes/$1.png" "$SHOT/$1-$2.png"; }
islands() { [ "$(at "$1" 640)" != "$(at "$1" 4)" ]; }
film() { [ "$(at "$monitor" 640)" = "$red" ] && [ "$(at "$monitor" 60)" = "$red" ]; }
current() { ctl call tiling get_tags | jq -r '.outputs[] | select(.focused) | .name'; }
screen() {
    echo '[{"shortcut": {"keys": "Super+Ctrl+j"}}]' | ctl inject - >/dev/null
    until_ok "[ \"\$(current)\" = $1 ]" 20 || fail "the keyboard is on $(current), not on $1"
}

session_start "1280x800,1280x800+1280+0" -- "$bin/chora-tiling"
grant screen.capture input.inject methods.call
until_ok 'islands "$laptop" && islands "$monitor"' 80 || fail "the bar does not show on both screens"
[ "$(current)" = "$monitor" ] || screen "$monitor"
ctl run "$bin/chora-tiling" --launch foot -F sh -c 'printf "\033]11;#c02040\a\033[2J\033[20H"; exec tail -f /dev/null' >/dev/null || fail "the run of foot"
until_ok film 60 || { keep "$monitor" film; fail "the full-screen window does not cover the bar: $(at "$monitor" 640)"; }
screen "$laptop"
settle
film || { keep "$monitor" other; fail "the bar covers the full-screen window of the other screen: $(at "$monitor" 640)"; }
islands "$laptop" || { keep "$laptop" other; fail "the screen in use has no bar"; }
keep "$monitor" other
keep "$laptop" other
ok "a full-screen window covers the bar on its own screen, and the other screen keeps it"
