#!/bin/bash
# The Apps word of the tiling bar starts the program list and the Looks word
# the Looks box, with the mouse, at 1280x800 and at 1920x1080 (ti-69, swarm-7
# r4 beginner5/002: a click on "Apps" was said to open the Looks box). The
# real waybar runs on a headless session; `chora-tiling` on the path of the
# session is a stand-in that writes the arguments of each launch (the word of
# the Looks door, `--launch looks-word`, goes to the real one, so the bar
# shows its real words). The ink of the first two words is read from a capture of
# the bar, so that the cell holds no x of the layout: the icon and the word
# Apps, at the first and the last column of their ink and at the middle, start
# the launcher (`--launch fuzzel`); the word Looks, at its first and last
# column, opens the Looks box (`--launch looks`). A click comes after three small
# moves that end on the target, as a hand makes it.
#
# Usage: tests/gate-tiling-bar-programs.sh   BIN: directory with the binaries
# shellcheck disable=SC2016
set -u
if [ "${1:-}" != "--one" ]; then
    for size in 1280x800 1920x1080; do
        "$0" --one "$size" || exit 1
    done
    exit 0
fi
size=$2
. "$(dirname "$0")/gate-lib.sh"
need waybar
need jq
need_bins chora choractl chora-tiling
flavor=$repo/flavors/tiling
fake=$(mktemp -d "${TMPDIR:-/tmp}/gate-programs.XXXXXX")
marks=$fake/marks
: >"$marks"
printf '#!/bin/sh\ncase "$*" in *looks-word*) exec %s "$@" ;; esac\necho "$*" >>"%s"\n' "$bin/chora-tiling" "$marks" >"$fake/chora-tiling"
chmod +x "$fake/chora-tiling"
export PATH=$fake:$bin:$PATH
export CHORA_FLAVOR_DIR=$flavor
temp_config
tmp_dirs+=("$fake")
session_start "$size" -- "$bin/chora-tiling" --no-companions
CHORA_FLAVOR_DIR=$flavor setsid dbus-run-session -- sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >/dev/null 2>&1 &
run_pid $!
grant screen.capture input.inject
shot=$fake/bar.png
words=
bar_words() {
    ctl capture --output HEADLESS-1 "$shot" >/dev/null 2>&1 || return 1
    words=$(python3 -I "$repo/tests/png-runs.py" "$shot" 12 14 400 20 6 | sed -n '1,3p')
    [ "$(wc -l <<<"$words")" = 3 ] && [ "$(sed -n 3p <<<"$words" | cut -d' ' -f2)" -gt 120 ]
}
until_ok bar_words 120
[ -n "$words" ] || fail "no words in the bar at $size"
icon_first=$(sed -n 1p <<<"$words" | cut -d' ' -f1)
apps_first=$(sed -n 2p <<<"$words" | cut -d' ' -f1)
apps_last=$(sed -n 2p <<<"$words" | cut -d' ' -f2)
looks_first=$(sed -n 3p <<<"$words" | cut -d' ' -f1)
looks_last=$(sed -n 3p <<<"$words" | cut -d' ' -f2)
[ "$apps_last" -lt "$looks_first" ] || fail "the words Apps ($apps_last) and Looks ($looks_first) overlap at $size"

hand() {
    local x=$1
    echo "[{\"pointer_move\": {\"position\": [640, 400]}}, {\"pointer_move\": {\"position\": [$((x - 3)), 21]}}, {\"pointer_move\": {\"position\": [$((x - 2)), 22]}}, {\"pointer_move\": {\"position\": [$((x - 1)), 23]}}, {\"pointer_move\": {\"position\": [$x, 24]}}, {\"click\": {\"button\": 272}}]" | ctl inject - >/dev/null || fail "the click at $x"
}
expect() {
    local x=$1 want=$2
    : >"$marks"
    hand "$x"
    until_ok '[ -n "$(cat "$marks")" ]' 20
    got=$(tr '\n' ' ' <"$marks")
    [ "$got" = "--launch $want " ] || fail "a click at x=$x ($3) at $size started '$got', not '--launch $want'"
}
for x in "$icon_first" $(((icon_first + apps_last) / 2)) "$apps_first" "$apps_last"; do
    expect "$x" fuzzel "the Apps word, ink $icon_first-$apps_last"
done
ok "a click on the icon and on the word Apps starts the program list at $size"
for x in "$looks_first" $(((looks_first + looks_last) / 2)) "$looks_last"; do
    expect "$x" looks "the Looks word, ink $looks_first-$looks_last"
done
ok "a click on the word Looks opens the Looks box at $size"
