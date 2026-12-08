#!/bin/bash
# frame-look: the frame interval of a client in a session of its own, per
# look, during a scripted workload that runs as long as the probe takes for DURATION*50 frames (about DURATION seconds, default 120):
# three windows, then moves, focus changes and desktop or page switches. The
# probe (`chora-probe live`) is the only client besides the windows of the
# workload, so no persona session is touched (swarm-7 r1: a probe window in
# the persona session took focus and drew the squares the personas saw).
# Usage: LOOK=tiling|xp|mc|construct [RUNS=3] [DURATION=120] tests/battle/frame-look.sh
# Output: one line per run in $RUN (default /tmp/bt-frame-look.run):
#   frame-look: LOOK run N: N frames, mean M ms, p99 P ms, max X ms; rss start S kB end E kB
WF=framelook; . "$(dirname "$0")/lib.sh"
LOOK=${LOOK:-tiling}; RUNS=${RUNS:-3}; DURATION=${DURATION:-120}
RUN=${RUN:-/tmp/bt-frame-look.run}; : > "$RUN"
FRAMES=${FRAMES:-$((DURATION * 50))}
config_home
xp_settings
case $LOOK in
tiling) cmd=("$bin/chora-tiling") ;;
xp) cmd=("$bin/chora-xp" --theme flavors/xp/theme --config "/tmp/bt-$WF-xp.yaml") ;;
mc) cmd=("$bin/chora-mc" --manage-windows) ;;
construct) cmd=("$bin/chora-construct") ;;
*) echo "frame-look: unknown LOOK $LOOK" >&2; exit 2 ;;
esac
session_start "1280x800" tests/battle/keep.sh "/tmp/bt-$WF-$LOOK.pid" "${cmd[@]}" || exit 1
nap() { read -r -t "$1" <> <(:) || true; }
nap 3
for i in 1 2 3; do open $((i * 60)) $((255 - i * 60)) 90 --server-deco >/dev/null; done
wait_count "app_id:chora-probe kind:surface" 3 || step "frame-look: $(count_windows) of 3 windows"
keys() { inject "[{\"shortcut\": {\"keys\": \"$1\"}}]" >/dev/null 2>&1; }
layouts=(tile fair spiral dwindle max floating)
workload() {
    local i=0 end=$((SECONDS + 3 * DURATION))
    while kill -0 "$pp" 2>/dev/null && [ "$SECONDS" -lt "$end" ]; do
        i=$((i + 1))
        keys Alt+Tab
        case $LOOK in
        tiling) ctl call tiling set_layout "{\"layout\": \"${layouts[$((i % 6))]}\"}" >/dev/null 2>&1 ;;
        xp) ctl call xp start_menu "{\"open\": $([ $((i % 2)) = 0 ] && echo true || echo false)}" >/dev/null 2>&1 ;;
        mc) keys Super+Space; nap 0.3; keys Escape; keys Right ;;
        construct) keys Super+Right; nap 0.3; keys Super+Left ;;
        esac
        nap 0.7
    done
}
for r in $(seq "$RUNS"); do
    rss0=$(rss chora)
    out=$(mktemp)
    "$bin/chora-probe" live "$FRAMES" >"$out" 2>&1 &
    pp=$!
    nap 1.5
    workload
    wait "$pp" 2>/dev/null
    line=$(grep -a "frames, mean" "$out" | tail -1)
    rm -f "$out"
    echo "frame-look: $LOOK run $r: ${line:-no line}; rss start ${rss0:-?} kB end $(rss chora) kB" | tee -a "$RUN"
done
health "frame-look end"
log_scan
session_stop
