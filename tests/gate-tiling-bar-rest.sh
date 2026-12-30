#!/bin/bash
# The bar of tiling costs next to nothing while nobody does anything, and
# is right all the same. In 10 seconds at rest few processes start and few
# frames have damage. The bar asked for its tags, its layout and its other
# words with 220 new processes in that time. A tag that changes shows in
# the bar at once, and when the signal of tiling is lost, within the
# safety net of 30 seconds.
#
# The processes are those of the PID namespace, from /proc/loadavg, so
# nothing else may run beside the gate.
#
# Usage: tests/gate-tiling-bar-rest.sh   BIN: directory with the binaries
#   STARTS  the most processes in 10 seconds (default 60)
#   FRAMES  the most frames with damage in 10 seconds (default 10)
set -u
. "$(dirname "$0")/gate-lib.sh"
need waybar
need jq
need_bins chora choractl chora-tiling
flavor=$repo/flavors/tiling
temp_config
session_start 1280x800 -- "$bin/chora-tiling" --no-companions
grant screen.capture
PATH=$bin:$PATH CHORA_FLAVOR_DIR=$flavor setsid dbus-run-session -- sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >"$XDG_CONFIG_HOME/waybar.log" 2>&1 &
run_pid $!
shot=$XDG_CONFIG_HOME/bar.png
accent=$(sed -n 's/^@define-color accent #\(......\);.*/\1/p' "$flavor/waybar/colors.css")

pill() {
    ctl capture --output HEADLESS-1 "$shot" >/dev/null 2>&1 || return 0
    python3 -I - "$repo/tests" "$shot" "$accent" <<'PY'
import sys
sys.path.insert(0, sys.argv[1])
from pnglib import load
row = load(sys.argv[2])[0][16]
accent = tuple(bytes.fromhex(sys.argv[3]))
near = [all(abs(a - b) <= 24 for a, b in zip(row[x * 4:x * 4 + 3], accent)) for x in range(640)]
print(next((x for x in range(632) if all(near[x:x + 8])), ""))
PY
}
shows() { [ "$(pill)" = "$1" ]; }
moved() {
    third=$(pill)
    [ -n "$third" ] && [ "$third" != "$first" ]
}
stands() {
    first=$(pill)
    [ -n "$first" ]
}
view() { ctl call tiling view_tag "{\"tag\": $1}" >/dev/null || fail "view_tag $1"; }

until_ok stands 80 || fail "no tag of the bar is the current one: $(tail -n 3 "$XDG_CONFIG_HOME/waybar.log")"
settle

drawn() { ctl render-stats | jq '[.outputs[].damaged_frames] | add'; }
frames=$(drawn)
read -r _ _ _ _ started </proc/loadavg
pace 10
read -r _ _ _ _ after </proc/loadavg
started=$((after - started - 1))
frames=$(($(drawn) - frames))
echo "at rest for 10 s: $started new processes, $frames frames with damage"
[ "$started" -le "${STARTS:-60}" ] || fail "the bar starts $started processes in 10 s at rest"
[ "$frames" -le "${FRAMES:-10}" ] || fail "the bar draws $frames frames in 10 s at rest"
ok "the bar rests"

view 3
until_ok moved 6 || fail "the bar does not show the new tag at once"
view 1
until_ok "shows $first" 6 || fail "the bar does not show the first tag at once"
ok "the bar follows a tag at once"

pid_file=$XDG_RUNTIME_DIR/chora-tiling/waybar.pid
mv "$pid_file" "$pid_file.away"
view 3
mv "$pid_file.away" "$pid_file"
until_ok "shows $third" 70 || fail "the bar shows the old tag 35 s after a lost signal"
ok "after a lost signal the bar is right within the safety net"
