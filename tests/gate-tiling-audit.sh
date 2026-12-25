#!/bin/bash
# The layout audit of the tiling look (reports/pixel-tiling-v2.md of the
# log, "Automatable checks"): tests/tiling-audit.py in each state, in each
# theme and at each scale. Each cell prints `ok:` or `FAIL:` with the
# findings of its flaw classes:
#   tokens      a helper surface fill that is no token of the theme, an
#               unfocused tile border that is not `line`
#   radius      corners of the helper surfaces outside the radius family
#   overlap     a helper surface under the bar or on a tile border
#   fullscreen  the bar islands over a fullscreen window
#   surface     the bar and the key list in the one `surface` fill
#   chip, chat  the state word and its orb; Close and the input field
#   terminal    the fill of the tiles is the `terminal` token
#   look        the wallpaper, the glow of the focus and the shadows
# The cells: desktop (two tiles; the bar word is the door of the chat, no
# row floats over them), chat (the chat
# open), question (the card), chatq (the chat open over the card), toast
# (a notice of chora-notify, started in the cell as its unit starts it),
# keys (the key list), layout (the chip of a layout change), tooltip (that of Keys),
# launcher (fuzzel), fullscreen
# (a fullscreen window).
#
# Usage: tests/gate-tiling-audit.sh   BIN: directory with the binaries
#   SIZES   the outputs (default "1280x800 2560x1600@2")
#   THEMES  the themes (default "ink paper")
#   CELLS   a regular expression of the cells that run (default all)
#   SHOTS   a directory that keeps a capture and the nodes of each cell,
#           and the logs of waybar and of the core of each round
#   BAR_FLIP  a toggle of the bar before the fullscreen window, as a
#           doubled or lost SIGUSR1 leaves it (sh-53): the bar must hide
#           all the same (default 1; empty leaves it out)
#   BAR_STALL  seconds that waybar stands stopped from the start of the
#           fullscreen window: the reproducer of F29, a panel that hides
#           late under load
#   CHORA_FRAME_BUDGET_US  the frame budget of the watchdog of the core
#           (default 500000): the audit checks the look, and a watchdog
#           that drops the effects of a slow software renderer at
#           2560x1600 takes the tile borders, glows and shadows with them
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-tiling chora-assistant
need foot
need fuzzel
need waybar
need gdbus
need jq
need mkfifo
temp_config
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}
work=$XDG_CONFIG_HOME
shots=${SHOTS:-$work/shots}
mkdir -p "$work/chora" "$work/data/chora/huds" "$shots"
cp -rL "$repo/plugins/chora-tiling/hud" "$work/data/chora/huds/tiling"
export PATH=$bin:$PATH
export CHORA_BIN=$bin
flavor=$repo/flavors/tiling
failed=0
bus=$(dbus-daemon --session --print-address --fork 2>/dev/null | head -n 1 | cut -d, -f1)
[ -n "$bus" ] || bus=
export DBUS_SESSION_BUS_ADDRESS=$bus

scaled() { awk -v a="$1" -v s="$scale" 'BEGIN { printf "%d", a * s }'; }
notify() {
    [[ toast =~ ^(${CELLS:-.*})$ ]] || return 0
    gdbus call --session --dest org.freedesktop.Notifications --object-path /org/freedesktop/Notifications \
        --method org.freedesktop.Notifications.Notify chora-audit 0 "" "Build finished" \
        "All 14 checks passed in 3.2 s." '[]' '{}' 20000 >/dev/null 2>&1 || echo "FAIL: $tag: no notification daemon"
}
emit() { echo "$1 $2" >&3; }
shows() { ctl query "id:$1" | jq -e '.[0].rects | length > 0' >/dev/null 2>&1; }

fullscreen_state() {
    local outputs
    outputs=$(ctl outputs) || return 1
    ctl query kind:surface | jq -c --argjson outputs "$outputs" '
        ($outputs[0]) as $o
        | {window: ([.[] | select(.surface.title == "fullscreen") | .rects[$o.name]][0]),
           output: $o.size, work_area: $o.work_area}'
}
fullscreen_rests() {
    local end=$((SECONDS + 20))
    while [ "$SECONDS" -lt "$end" ]; do
        fullscreen_state | jq -e '.window == [0, 0] + .output and .work_area[1] == 0' >/dev/null 2>&1 &&
            return 0
        sleep 0.25
    done
    return 1
}
audit() {
    local cell=$1 tag=$2 theme=$3 scale=$4 out bar='' wall='' lead=${5:-1}
    [[ $cell =~ ^(${CELLS:-.*})$ ]] || return 0
    sleep "$lead"
    ctl query '*' >"$shots/audit-$cell-$tag.json"
    ctl capture "$shots/audit-$cell-$tag.png" >/dev/null 2>&1
    [ -z "${wallpaper_pid:-}" ] || wall=wall
    [ "$(pixel "$shots/audit-$cell-$tag.png" "$(scaled 570)" "$(scaled 24)")" != "$(pixel "$shots/audit-$cell-$tag.png" "$(scaled 570)" "$(scaled 44)")" ] && bar=bar
    if [ "$cell" != fullscreen ] && [ -z "$bar" ]; then
        echo "FAIL: $cell $tag: the bar does not show"
        failed=1
    fi
    if out=$(python3 -I "$repo/tests/tiling-audit.py" "$shots/audit-$cell-$tag.png" "$shots/audit-$cell-$tag.json" "$theme" "$scale" "$cell" $bar $wall); then
        ok "$cell $tag${bar:+ (bar)}"
    else
        echo "FAIL: $cell $tag:"
        printf '  %s\n' "$out"
        grep -h "watchdog" "$core_log" | tail -n 3 | sed 's/\x1b\[[0-9;]*m//g; s/^/  the core: /'
        failed=1
    fi
}

round() {
    local theme=$1 size=$2 tag=$1-$2
    scale=1
    [[ $size == *@* ]] && scale=${size##*@}
    mkdir -p "$work/chora"
    printf 'enabled: true\nposition: null\nhud: tiling\nhuds: []\n' >"$work/chora/chora-assistant.yaml"
    "$bin/chora-tiling" --print-config >"$work/chora/chora-tiling.yaml"
    write_dark "$work/chora" "$theme"
    core_log=$shots/chora-$tag.log
    CHORA_LOG=$core_log CHORA_TEST_KEEP_BUS=1 session_start "$size" -- "$bin/chora-tiling" --no-companions
    grant screen.capture input.inject methods.call
    CHORA_FLAVOR_DIR=$flavor setsid sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >"$shots/waybar-$tag.log" 2>&1 &
    run_pid $!
    CHORA_FLAVOR_DIR=$flavor setsid sh "$flavor/wallpaper.sh" >/dev/null 2>&1 &
    wallpaper_pid=$!
    run_pid $wallpaper_pid
    rm -f "$work/voice.in"
    mkfifo "$work/voice.in"
    python3 -I "$repo/tests/fake-voice.py" "$work/claims" <"$work/voice.in" >"$shots/voice-$tag.log" 2>&1 &
    pids+=($!)
    exec 3>"$work/voice.in"
    XDG_DATA_HOME=$work/data "$bin/chora-assistant" >"$shots/assistant-$tag.log" 2>&1 &
    pids+=($!)
    for i in 1 2; do ctl run "$bin/chora-tiling" --launch foot -T "w$i" sh -c 'echo hello; sleep 600' >/dev/null || fail "$tag: foot"; done
    sleep 3
    bar_shows=''
    for _ in $(seq 30); do
        sleep 1
        ctl capture "$shots/probe-$tag.png" >"$shots/probe-$tag.log" 2>&1 &&
            [ "$(pixel "$shots/probe-$tag.png" "$(scaled 570)" "$(scaled 24)")" != "$(pixel "$shots/probe-$tag.png" "$(scaled 570)" "$(scaled 44)")" ] && bar_shows=1 && break
    done
    [ -n "$bar_shows" ] || {
        bar_pid=$(cat "$XDG_RUNTIME_DIR/chora-tiling/waybar.pid" 2>/dev/null)
        bar_state=dead
        kill -0 "${bar_pid:-0}" 2>/dev/null && bar_state=alive
        echo "FAIL: $tag: no bar after 30 s: waybar pid ${bar_pid:-none} is $bar_state, the last capture says $(tail -n 1 "$shots/probe-$tag.log"), waybar says $(tail -n 5 "$shots/waybar-$tag.log")"
        failed=1
    }
    token=$(sed -n 's/^@define-color line \(#[0-9a-f]*\);/\1/p' "$XDG_RUNTIME_DIR/chora-tiling/theme/colors.css")
    [ "$token" = "$(python3 -I -c "import sys; print({'ink': '#2e3344', 'paper': '#d5d8e1'}[sys.argv[1]])" "$theme")" ] ||
        { echo "FAIL: tokens colors.css: line is ${token:-missing} in $theme"; failed=1; }
    sleep 6
    audit desktop "$tag" "$theme" "$scale"

    start_notify "$shots/notify-$tag.log"
    sleep 2
    emit voice.state '{"state": "question", "task": "Write file", "said": ""}'
    emit voice.confirm '{"id": "51", "name": "Atlas", "prompt": "Atlas wants to write the file notes.txt.", "detail": "~/notes/notes.txt", "physical": true, "keys": {"yes": "Alt+y", "no": "Alt+n"}, "buttons": true, "timeout_s": 42}'
    until_ok 'shows hud-card' 40 || { echo "FAIL: $tag: no question card"; failed=1; }
    audit question "$tag" "$theme" "$scale"
    ctl call assistant chat.show '{"name": "atlas"}' >/dev/null 2>&1
    until_ok 'shows hud-chat' 40 || { echo "FAIL: $tag: no chat"; failed=1; }
    audit chatq "$tag" "$theme" "$scale"
    emit voice.confirm '{"id": "51", "done": true}'
    emit voice.state '{"state": "listening", "task": "", "said": ""}'
    until_ok '! shows hud-card' 40 || { echo "FAIL: $tag: the question card stays"; failed=1; }
    until_ok '! shows hud-figure' 40 || { echo "FAIL: $tag: the orb stays after the question"; failed=1; }
    audit chat "$tag" "$theme" "$scale"
    ctl call assistant chat.hide >/dev/null 2>&1
    sleep 1
    notify
    sleep 1.5
    audit toast "$tag" "$theme" "$scale"
    dismiss_notices
    echo '[{"shortcut": {"keys": "Super+slash"}}]' | ctl inject - >/dev/null
    sleep 1.5
    audit keys "$tag" "$theme" "$scale"
    echo '[{"shortcut": {"keys": "Super+slash"}}]' | ctl inject - >/dev/null
    sleep 1
    ctl call tiling next_layout >/dev/null 2>&1
    audit layout "$tag" "$theme" "$scale" 0.3
    sleep 1
    echo "[{\"pointer_move\": {\"position\": [1180, 24]}}]" | ctl inject - >/dev/null
    sleep 0.3
    echo "[{\"pointer_move\": {\"position\": [1182, 25]}}]" | ctl inject - >/dev/null
    audit tooltip "$tag" "$theme" "$scale" 2.5
    echo "[{\"pointer_move\": {\"position\": [640, 500]}}]" | ctl inject - >/dev/null
    launcher=$(ctl run "$bin/chora-tiling" --launch fuzzel | sed -n 's/.*"pid":[[:space:]]*\([0-9]*\).*/\1/p')
    [ -z "$launcher" ] || run_pid "$launcher"
    audit launcher "$tag" "$theme" "$scale" 3
    echo '[{"shortcut": {"keys": "Escape"}}]' | ctl inject - >/dev/null
    [ -z "$launcher" ] || kill "$launcher" 2>/dev/null
    sleep 1
    if [ -n "${BAR_FLIP-1}" ]; then
        kill -USR1 "$(cat "$XDG_RUNTIME_DIR/chora-tiling/waybar.pid")"
        until_ok 'fullscreen_state | jq -e ".work_area[1] == 0" >/dev/null 2>&1' 40
    fi
    if [ -n "${BAR_STALL:-}" ]; then
        stalled=$(cat "$XDG_RUNTIME_DIR/chora-tiling/waybar.pid")
        kill -STOP "$stalled"
        (sleep "$BAR_STALL" && kill -CONT "$stalled") &
    fi
    ctl run "$bin/chora-tiling" --launch foot -F -T fullscreen sh -c 'printf "\\n\\n\\n\\n\\n\\n\\n\\n"; echo fullscreen; sleep 600' >/dev/null || fail "$tag: foot"
    if [ -n "${BAR_FLIP-1}" ]; then
        until_ok 'fullscreen_state | jq -e ".work_area[1] != 0" >/dev/null 2>&1' 40
    fi
    if [[ fullscreen =~ ^(${CELLS:-.*})$ ]] && ! fullscreen_rests; then
        echo "FAIL: fullscreen $tag: the bar does not hide over the fullscreen window within 20 s: $(fullscreen_state)"
        bar_pid=$(cat "$XDG_RUNTIME_DIR/chora-tiling/waybar.pid" 2>/dev/null)
        echo "  the bar: waybar.pid ${bar_pid:-none}, $(grep -E 'Sig(Ign|Cgt)' "/proc/${bar_pid:-0}/status" 2>/dev/null | tr -s '\t\n' ' ')"
        echo "  the fullscreen flag: $(ctl query kind:surface | jq -c '[.[] | {title: .surface.title, fullscreen: .surface.fullscreen}]' 2>&1)"
        echo "  the outputs: $(ctl outputs 2>&1 | jq -c . 2>&1)"
        tail -n 5 "$shots/waybar-$tag.log" | sed 's/^/  waybar: /'
        failed=1
    fi
    audit fullscreen "$tag" "$theme" "$scale"
    exec 3>&-
    for p in "${pids[@]}" "${run_pids[@]}"; do kill "$p" 2>/dev/null; done
    wait 2>/dev/null
    pids=()
    run_pids=()
    wallpaper_pid=
}

for theme in ${THEMES:-ink paper}; do
    for size in ${SIZES:-1280x800 2560x1600@2}; do
        round "$theme" "$size"
    done
done
[ "$failed" = 0 ] || fail "the layout audit found flaws"
ok "the layout audit"
