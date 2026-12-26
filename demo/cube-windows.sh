#!/bin/bash
# The windows of the cube of the demo: on each of four xp faces, two foot
# terminals that run demo/content.py (a generated picture, a Rust file
# with syntax colours, a page or a chart), moved to their place by xp.
# A new window goes to the look with the keyboard, which is not xp while
# the cube stands back: `choractl give xp` hands it over then.
# demo/scene-cube.sh runs it once its cube stands; the take of
# demo/playbook.yaml runs it once the voice has spawned the cube, with
# `-` for a face that stays empty.
#
# Usage: demo/cube-windows.sh CONFIG FACE1 FACE2 FACE3 FACE4
#   CONFIG  the config folder of the scene (the windows wait for
#           CONFIG/placed before they draw)
#   FACEn   the output of a face, or - for none
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
bin=${CHORA_BIN:-$repo/target/debug}
config=$1
shift
ctl() { timeout 20 "$bin/choractl" "$@"; }
until_ok() {
    for _ in $(seq "${2:-80}"); do
        eval "$1" && return 0
        sleep 0.25
    done
    return 1
}
die() {
    echo "$0: $1" >&2
    exit 1
}
surface_of() {
    ctl query kind:surface | python3 -I -c '
import json, sys
of, owner = sys.argv[1:]
print(next((n["id"] for n in json.load(sys.stdin) if n["surface"].get("app_id") == of and n.get("owner") and owner in ("", n["owner"])), ""))' "$1" "${2:-}"
}
window() {
    local name=$1 face=$2 x=$3 y=$4 width=$5 height=$6 pad=14x12 font=13 surface
    shift 6
    [[ $face != - ]] || return 0
    if [[ $1 == mosaic || $1 == bars ]]; then
        pad=0x0
        font=3
    fi
    # shellcheck disable=SC2016 # the shell of the terminal expands it
    LANG=C.UTF-8 DEMO_PLACED=$config/placed foot --app-id="$name" --title="$name" --window-size-pixels="${width}x${height}" \
        -o pad=$pad -o colors-dark.background=1a1b26 -o colors-dark.foreground=c0caf5 \
        -o "font=DejaVu Sans Mono:size=$font" -o cursor.blink=no \
        -e sh -c 'until [ -e "$DEMO_PLACED" ]; do sleep 0.2; done; exec python3 -I "$0" --follow "$@"' \
        "$repo/demo/content.py" "$@" \
        >/dev/null 2>&1 &
    until_ok "test -n \"\$(surface_of $name)\"" || die "the window $name did not open"
    surface=$(surface_of "$name")
    if [[ -z $(surface_of "$name" xp) ]]; then
        ctl give xp --surface "$surface" --stay >/dev/null || die "give xp $name"
        until_ok "test -n \"\$(surface_of $name xp)\"" || die "xp did not take the window $name"
    fi
    ctl call xp window.move \
        "{\"surface\": \"$surface\", \"output\": \"$face\", \"at\": [$((x + width / 2)), $((y - 15))]}" \
        >/dev/null || die "window.move $name"
}
window sunset "$1" 96 64 560 375 mosaic
window chora "$1" 690 262 520 400 notes
window wobbly.rs "$2" 110 90 560 420 code "$repo/crates/chora-kit/src/wobbly.rs"
window top "$2" 90 330 470 290 top
window cube.rs "$3" 600 80 560 420 code "$repo/plugins/chora-construct/src/cube.rs"
window chart "$3" 120 300 518 330 bars
window wobble.rs "$4" 100 70 540 380 code "$repo/plugins/chora-construct/src/wobble.rs"
window dusk "$4" 560 240 602 405 mosaic 3
sleep 1
touch "$config/placed"
