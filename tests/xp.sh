#!/bin/bash
# End-to-end test of the XP flavor: chora runs nested in a headless sway
# with chora-xp, and chora-notify and chora-assistant as units of their
# own, with the XP assets. The taskbar and the start button show, two foot windows
# get title bars, a drag of a title bar moves its window and bends its
# mesh, the minimize button sends the window through the magic lamp and
# the task button brings it back, the start menu opens and starts a
# terminal, the buttons of the title bar maximize and close a window, and
# the desktop buttons show another desktop and back, flat (DB12), My
# Documents of the start menu starts the file manager, and the exported
# methods do what the clicks do. A notification of a private session bus
# shows as the balloon of XP and a click closes it, and the paperclip shows
# the state and the sentence of a fake voice agent. Buttons light up under
# the pointer.
#
# A virtual pointer of the host drives chora, as in tests/nested.sh. Its
# coordinates are those of the 1280x800 output, which shows the scene
# from its origin. The effects run five times slower, so that screenshots
# catch them half way; they go to OUT_DIR as wobbly.png, lamp.png,
# restore.png and desktop2.png. The software renderer of the
# host is slow, so a frame budget keeps the watchdog of the core calm.
#
# The layout audit of tests/hud-audit.py runs on the nodes of xp, the
# paperclip and the balloon once the paperclip speaks.
#
# XP_SCALE=2 runs the sway output at scale 2: the screenshots are
# 2560x1600 and the coordinates stay those of the logical 1280x800.
# CHORA_XP_ASSETS names a folder of imported XP assets (tests/xp-assets.sh).
#
# Usage: tests/xp.sh BIN_DIR [OUT_DIR]
#   BIN_DIR  holds chora, choractl, chora-xp, chora-notify, chora-assistant
#            and chora-probe
#   OUT_DIR  receives the logs and screenshots (default: a temp dir)
# A wait for a state (wait_for) gives up after 10 s on an idle host and after
# up to 60 s on a loaded one: the 1-minute load per CPU scales it, 1 to 6 (sh-65:
# at a load of 21 on 4 CPUs six of ten runs ran out of their 10 s on states that
# came, the windows, the menu). A hang still ends the run.
# Needs: sway, foot, grim, jq, pgrep, dbus-daemon, busctl, python3 and a
# Mesa driver. The file manager
# is thunar when it is installed, else foot in the folder.
set -euo pipefail
. "$(dirname "$0")/gate-lock.sh"
. "$(dirname "$0")/proc-lib.sh"
gate_lock "$(basename "$0")"

bin=$(realpath "$1")
# The plugins start apps with `choractl run` from PATH (D42).
export PATH="$bin:$PATH"
out=$(realpath "${2:-$(mktemp -d)}")
theme=$(realpath "$(dirname "$0")/../flavors/xp/theme")
assets=$(realpath "$(dirname "$0")/../flavors/xp/assets")
mkdir -p "$out"
# A short path, because a socket path has at most 107 bytes.
XDG_RUNTIME_DIR=$(mktemp -d "${TMPDIR:-/tmp}/chora-xp-e2e.XXXXXX")
export XDG_RUNTIME_DIR
# No user manager of the host: apps of the start menu run as children
# of choractl, which the cleanup ends.
unset DBUS_SESSION_BUS_ADDRESS
pids=()
descendants() {
    local child
    for child in $(pgrep -P "$1" || true); do
        echo "$child"
        descendants "$child"
    done
}
cleanup() {
    local doomed=("${pids[@]}")
    local pid
    for pid in "${pids[@]}"; do
        mapfile -t -O "${#doomed[@]}" doomed < <(descendants "$pid")
    done
    kill "${doomed[@]}" 2>/dev/null || true
    remove_after_exit "$XDG_RUNTIME_DIR" "${doomed[@]}"
}
trap cleanup EXIT
fail() {
    echo "FAIL: $*" >&2
    grim "$out/failure.png" 2>/dev/null || true
    exit 1
}
step() { echo "== $*"; }

wait_for() {
    local rounds
    rounds=$(awk -v n="$(nproc)" '{ r = $1 / n; r = r < 1 ? 1 : (r > 6 ? 6 : r); printf "%d", 50 * r }' /proc/loadavg)
    for _ in $(seq "$rounds"); do
        if "$@" >/dev/null 2>&1; then return 0; fi
        sleep 0.2
    done
    fail "timeout: $*"
}

step "host: headless sway"
scale=${XP_SCALE:-1}
printf 'output HEADLESS-1 resolution %sx%s scale %s\ndefault_border none\n' \
    $((1280 * scale)) $((800 * scale)) "$scale" >"$out/sway.conf"
WLR_BACKENDS=headless WLR_RENDERER=pixman WLR_LIBINPUT_NO_DEVICES=1 \
    sway -c "$out/sway.conf" >"$out/sway.log" 2>&1 &
pids+=($!)
wait_for test -S "$XDG_RUNTIME_DIR/wayland-1"
export WAYLAND_DISPLAY=wayland-1
# A home of its own: step 13 opens it in the file manager.
export HOME=$XDG_RUNTIME_DIR
unset XDG_CONFIG_HOME XDG_DATA_HOME

if command -v thunar >/dev/null; then
    file_manager=thunar
else
    file_manager="foot --working-directory"
fi

sed "s|^file_manager: .*|file_manager: $file_manager|" \
    "$(dirname "$0")/../plugins/chora-xp/xp.yaml" >"$out/chora-xp.yaml"

bus="unix:path=$XDG_RUNTIME_DIR/bus"
dbus-daemon --session --nofork --address="$bus" >"$out/dbus.log" 2>&1 &
pids+=($!)
wait_for test -S "$XDG_RUNTIME_DIR/bus"
busctl --address "$bus" monitor --json=short org.freedesktop.Notifications >"$out/bus.jsonl" 2>/dev/null &
pids+=($!)

step "1. chora -- chora-xp starts nested"
DBUS_SESSION_BUS_ADDRESS=$bus CHORA_FRAME_BUDGET_US=500000 "$bin/chora" -- "$bin/chora-xp" --theme "$theme" --slow-motion 5 \
    --config "$out/chora-xp.yaml" >"$out/chora.log" 2>&1 &
chora_pid=$!
pids+=("$chora_pid")
wait_for compgen -G "$XDG_RUNTIME_DIR/chora/wayland-*[0-9].sock"
CHORA_SOCKET=$(compgen -G "$XDG_RUNTIME_DIR/chora/wayland-*[0-9].sock")
export CHORA_SOCKET
inner=$(basename "$CHORA_SOCKET" .sock)
query() { "$bin/choractl" query "$@"; }
has_node() { test "$(query "$1" | jq length)" = 1; }
has_node_count() { test "$(query "$2" | jq length)" = "$1"; }
wait_for has_node id:xp-tray-winit

step "1b. chora-notify and chora-assistant start with the XP assets"
DBUS_SESSION_BUS_ADDRESS=$bus "$bin/chora-notify" --assets "$assets/notify" >"$out/notify.log" 2>&1 &
notify_pid=$!
pids+=("$notify_pid")
"$bin/chora-assistant" --assets "$assets/assistant" >"$out/assistant.log" 2>&1 &
assistant_pid=$!
pids+=("$assistant_pid")
wait_for "$bin/choractl" call notify settings.get
wait_for "$bin/choractl" call assistant settings.get

# Prints the color of a pixel of a new screenshot as "r g b". The header
# of a 1280x800 PPM file has 16 bytes. The screenshot goes to a file: a
# pipe that ends early would fail under pipefail.
pixel() {
    grim -t ppm "$out/pixel.ppm"
    od -An -tu1 -j $((16 + (scale > 1) + (($2 * scale) * 1280 * scale + $1 * scale) * 3)) -N 3 "$out/pixel.ppm" |
        awk '{print $1, $2, $3}'
}
# Succeeds when the pixel at X Y passes an awk condition on r, g and b.
pixel_is() {
    pixel "$1" "$2" | awk "{r = \$1; g = \$2; b = \$3; exit !($3)}"
}
blue='b > 180 && b > r + 80'
green='g > r + 40 && g > b + 40'
white='r > 240 && g > 240 && b > 240'

step "2. the taskbar is blue, and the start button at its left is green"
wait_for pixel_is 640 790 "$blue"
wait_for pixel_is 60 795 "$green"
grim "$out/desktop.png"

step "2b. the work area of the core ends above the taskbar, for the other clients"
area_above_bar() { "$bin/choractl" outputs | jq -e '.[0] | .work_area[3] == .size[1] - 30' >/dev/null; }
wait_for area_above_bar

step "3. two foot windows get title bars"
for _ in 1 2; do
    WAYLAND_DISPLAY=$inner foot >>"$out/foot.log" 2>&1 &
    pids+=($!)
done
# The windows show once their groups are visible.
shown() { test "$(query meta:xp=window | jq '[.[] | select(.visible)] | length')" = 2; }
wait_for shown
sleep 0.5
query kind:surface >"$out/surfaces.json"
query meta:xp=window >"$out/windows.json"
grim "$out/windows.png"
# Prints "x y" of the frame of a surface: the translation of its group,
# which starts at the 10 pixel shadow. frame_width prints the width of the
# client plus the borders.
frame() {
    query "id:xp-win-$1" |
        jq -r '.[0].transform.matrix | "\(.[12] + 10 | floor) \(.[13] + 10 | floor)"'
}
frame_width() { query "id:$1" | jq -r '.[0].surface.size[0] + 8'; }
mapfile -t ids < <(jq -r '[.[] | select(.owner == "xp") | .id] | sort_by(.[1:] | tonumber) | .[]' \
    "$out/surfaces.json")
test "${#ids[@]}" = 2 || fail "surfaces: $out/surfaces.json"
for id in "${ids[@]}"; do
    read -r x y <<<"$(frame "$id")"
    w=$(frame_width "$id")
    # The top of the title bar, right of the title text, is blue in both
    # the active and the inactive look.
    wait_for pixel_is $((x + w / 2)) $((y + 3)) "$blue"
done

# Succeeds when a point of the mesh of a window group lies more than N
# pixels from its place in the flat grid.
bent() {
    query "id:xp-win-$1" | jq -e --argjson n "$2" '.[0] | .mesh as $m | .size as $s
      | $m != null and ([range(0; $m.points | length) as $i
          | ($m.points[$i][0] - $s[0] * ($i % ($m.cols + 1)) / $m.cols | fabs)
          + ($m.points[$i][1] - $s[1] * (($i / ($m.cols + 1)) | floor) / $m.rows | fabs)]
          | max > $n)' >/dev/null
}
flat() { query "id:xp-win-$1" | jq -e '.[0].mesh == null' >/dev/null; }

step "3b. the caption buttons are 21 by 21 with 2 pixels between and 6 from the edge of a window"
button_rect() { query "id:xp-$1-${ids[1]}" | jq -c '.[0].rects | to_entries[0].value | map(floor)'; }
read -r cx cy cw ch < <(button_rect close | jq -r 'join(" ")')
read -r mx _ mw _ < <(button_rect max | jq -r 'join(" ")')
read -r nx _ nw _ < <(button_rect min | jq -r 'join(" ")')
test "$cw $ch $mw $nw" = "21 21 21 21" || fail "button sizes: $cw $ch $mw $nw"
test $((mx + mw + 2)) = "$cx" && test $((nx + nw + 2)) = "$mx" || fail "button gaps: $nx $mx $cx"
read -r fx fy <<<"$(frame "${ids[1]}")"
test $((fx + $(frame_width "${ids[1]}") - 6)) = $((cx + cw)) || fail "the close button is not 6 pixels from the edge"
test $((cy - fy)) = 6 || fail "the buttons are not 6 pixels below the frame top"

step "4. the close button and the start button light up under the pointer"
image_of() { query "id:$1" | jq -r '.[0].image'; }
lit() { test "$(image_of "$1")" != "$2"; }
read -r x y <<<"$(frame "${ids[1]}")"
w=$(frame_width "${ids[1]}")
close=$(image_of "xp-close-${ids[1]}")
start=$(image_of xp-start-winit)
timeout 20 "$bin/chora-probe" point $((x + w - 16)) $((y + 15)) 1500 >>"$out/probe.log" 2>&1 &
job=$!
wait_for lit "xp-close-${ids[1]}" "$close"
grim "$out/hover.png"
wait "$job" || fail "the pointer failed: $out/probe.log"
timeout 20 "$bin/chora-probe" point 50 785 1500 >>"$out/probe.log" 2>&1 &
job=$!
wait_for lit xp-start-winit "$start"
# The close button is back to its look without the pointer.
test "$(image_of "xp-close-${ids[1]}")" = "$close" || fail "the close button stayed lit"
wait "$job" || fail "the pointer failed: $out/probe.log"

step "5. a drag of a title bar moves the window and bends it like jelly"
top=${ids[1]}
read -r x y <<<"$(frame "$top")"
# The button stays down for 1.5 s while the pointer circles.
timeout 20 "$bin/chora-probe" wiggle $((x + 60)) $((y + 15)) $((x + 260)) $((y + 115)) 1500 \
    >>"$out/probe.log" 2>&1 &
wiggle=$!
pids+=("$wiggle")
wait_for bent "$top" 5
grim "$out/wobbly.png"
query "id:xp-win-$top" >"$out/wobbly.json"
wait "$wiggle" || fail "the drag failed: $out/probe.log"
moved() { test "$(frame "$top")" = "$((x + 200)) $((y + 100))"; }
wait_for moved
# The window settles and loses its mesh.
wait_for flat "$top"
read -r x y <<<"$(frame "$top")"
w=$(frame_width "$top")
wait_for pixel_is $((x + w / 2)) $((y + 3)) "$blue"
grim "$out/dragged.png"

step "6. the minimize button hides the window, its task button shows it"
click() { timeout 20 "$bin/chora-probe" drag "$1" "$2" "$1" "$2" >>"$out/probe.log" 2>&1; }
title_button() { click $(($2 + $4 - 16 - 26 * $1)) $(($3 + 15)) || fail "the click failed"; }
visible() { test "$(query "id:xp-win-$top" | jq '.[0].visible')" = "$1"; }
title_button 2 "$x" "$y" "$w" &
job=$!
wait_for bent "$top" 50
# The lamp takes 2 s in slow motion; this is about half way.
sleep 0.7
grim "$out/lamp.png"
query "id:xp-win-$top" >"$out/lamp.json"
wait "$job" || fail "the click failed"
wait_for visible false
wait_for flat "$top"
click $((105 + 162 + 80)) 785 &
job=$!
wait_for bent "$top" 50
sleep 0.7
grim "$out/restore.png"
wait "$job" || fail "the click failed"
wait_for visible true
wait_for flat "$top"

step "7. the start button opens the start menu"
click 50 785 || fail "the click failed"
menu_visible() { test "$(query id:xp-menu | jq '.[0].visible')" = "$1"; }
wait_for menu_visible true
# The menu sits on the taskbar; its left column is white.
menu_y=$(query id:xp-menu | jq -r '.[0].transform.matrix[13] | floor')
wait_for pixel_is 170 $((menu_y + 90)) "$white"
pixel_is 200 $((menu_y + 30)) "$blue" || fail "header: $(pixel 200 $((menu_y + 30)))"
grim "$out/menu.png"
click 50 785 || fail "the click failed"
wait_for menu_visible false

step "7b. resting on the label of All Programs for 400 ms opens its cascade"
click 50 785 || fail "the click failed"
wait_for menu_visible true
read -r cx cy cw ch < <(query kind:image | jq -r '[.[] | select(.meta.text == "All Programs" and (.id | startswith("xp-item-")))] | .[0].rects | to_entries[0].value | map(floor) | join(" ")')
timeout 20 "$bin/chora-probe" point $((cx + 60)) $((cy + ch / 2)) 2500 >>"$out/probe.log" 2>&1 &
job=$!
wait_for has_node id:xp-menu-cascade-0
grim "$out/cascade.png"
wait "$job" || fail "the pointer failed: $out/probe.log"
click 50 785 || fail "the click failed"
wait_for menu_visible false

step "8. the Terminal entry of the start menu starts a terminal"
count_is() { test "$(query "kind:surface owner:xp" | jq length)" = "$1"; }
click 50 785 || fail "the click failed"
wait_for menu_visible true
click 100 $((menu_y + 75)) || fail "the click failed"
wait_for menu_visible false
wait_for count_is 3

step "9. the maximize button fills the area above the taskbar"
top=$(query "kind:surface owner:xp" | jq -r '[.[].id] | sort_by(.[1:] | tonumber) | last')
wait_for visible true
read -r x y <<<"$(frame "$top")"
w=$(frame_width "$top")
title_button 1 "$x" "$y" "$w"
size_is() { test "$(query "id:$top" | jq -c '.[0].surface.size')" = "$1"; }
wait_for size_is "[1280,744]"
test "$(frame "$top")" = "0 0" || fail "maximized at $(frame "$top")"
grim "$out/maximized.png"

step "10. the close button closes the window"
title_button 0 0 0 1280
wait_for count_is 2

step "11. the desktop buttons show the second desktop and back, flat, with no cube of xp"
desk_visible() { test "$(query "id:xp-desk-$1" | jq '.[0].visible')" = "$2"; }
pager_at() {
    query kind:image | jq -r --arg id "xp-pager-$(($1 - 1))-" '.[] | select(.id | startswith($id))
        | .rects | to_entries[0].value | "\((.[0] + .[2] / 2) | floor) \((.[1] + .[3] / 2) | floor)"' | head -n 1
}
pager() {
    local x y
    read -r x y <<<"$(pager_at "$1")"
    [ -n "$y" ] || fail "no desktop button $1"

    click "$x" "$y" || fail "the click failed"
}
pager 2
wait_for desk_visible 1 true
desk_visible 0 false || fail "the first desktop still shows"
has_node_count 0 id:xp-face-1 || fail "xp drew a cube of its own"
grim "$out/desktop2.png"
pager 1
wait_for desk_visible 0 true

step "11b. a tooltip names the desktop button that the pointer rests on, and goes with it"
read -r px py <<<"$(pager_at 3)"
timeout 20 "$bin/chora-probe" point "$px" "$py" 3000 >>"$out/probe.log" 2>&1 &
job=$!
wait_for has_node id:xp-tooltip
grim "$out/tooltip.png"
tip_above() {
    query id:xp-tooltip | jq -e --argjson y "$py" \
        '.[0].rects | to_entries[0].value | (.[1] + .[3]) <= $y' >/dev/null
}
wait_for tip_above
wait "$job" || fail "the pointer failed: $out/probe.log"
timeout 20 "$bin/chora-probe" point 640 300 600 >>"$out/probe.log" 2>&1 || fail "the pointer failed"
wait_for has_node_count 0 id:xp-tooltip

step "12. Ctrl+Alt+Right shows the next desktop, and Ctrl+Alt+Left the one before"
# A virtual keyboard of the host with its keymap: left Ctrl 29, left Alt
# 56, Right 106, Left 105.
keys() { timeout 20 "$bin/chora-probe" keys "$1" >>"$out/probe.log" 2>&1; }
keys 29+56+106 || fail "the keys failed: $out/probe.log"
wait_for desk_visible 1 true
desk_visible 0 false || fail "the first desktop still shows"
keys 29+56+105 || fail "the keys failed: $out/probe.log"
wait_for desk_visible 0 true

step "12b. Super+F1 opens Help with a task button, Escape closes both, Display Properties has one too"
keys 125+59 || fail "the keys failed: $out/probe.log"
wait_for has_node id:xp-dlg-help
wait_for has_node id:xp-task-helppanel-winit
grim "$out/help.png"
keys 1 || fail "the keys failed: $out/probe.log"
wait_for has_node_count 0 id:xp-dlg-help
wait_for has_node_count 0 id:xp-task-helppanel-winit
node_centre() { query "id:$1" | jq -r '.[0].rects | to_entries[0].value | "\((.[0] + .[2] / 2) | floor) \((.[1] + .[3] / 2) | floor)"'; }
click 50 785 || fail "the click failed"
wait_for menu_visible true
read -r cx cy cw ch < <(query kind:image | jq -r '[.[] | select(.meta.text == "Control Panel" and (.id | startswith("xp-item-")))] | .[0].rects | to_entries[0].value | map(floor) | join(" ")')
click $((cx + 60)) $((cy + ch / 2)) || fail "the click failed"
wait_for has_node id:xp-dlg-control
wait_for has_node id:xp-task-controlpanel-winit
grim "$out/control-panel.png"
for icon in category-0 item-0; do
    wait_for has_node "id:xp-dlg-control-content-c-$icon"
    read -r rx ry <<<"$(node_centre "xp-dlg-control-content-c-$icon")"
    click "$rx" "$ry" || fail "the click on $icon failed"
done
wait_for has_node id:xp-dlg-display
wait_for has_node id:xp-task-displaypanel-winit
grim "$out/display-task.png"
read -r rx ry <<<"$(node_centre xp-dlg-display-content-c-cancel)"
click "$rx" "$ry" || fail "the click on Cancel failed"
wait_for has_node_count 0 id:xp-dlg-display
wait_for has_node_count 0 id:xp-task-displaypanel-winit
keys 1 || fail "the keys failed: $out/probe.log"
wait_for has_node_count 0 id:xp-dlg-control

step "12c. Super alone opens and closes the start menu; Super+d shows the desktop and brings it back"
keys 125 || fail "the keys failed: $out/probe.log"
wait_for menu_visible true
keys 125 || fail "the keys failed: $out/probe.log"
wait_for menu_visible false
windows_shown() { test "$(query meta:xp=window | jq '[.[] | select(.visible)] | length')" = "$1"; }
before=$(query meta:xp=window | jq '[.[] | select(.visible)] | length')
test "$before" -ge 1 || fail "no window shows before Super+d"
keys 125+32 || fail "the keys failed: $out/probe.log"
wait_for windows_shown 0
menu_visible false || fail "Super+d opened the start menu"
keys 125+32 || fail "the keys failed: $out/probe.log"
wait_for windows_shown "$before"

step "13. My Documents of the start menu starts the file manager"
# Only its window is checked here. tests/gate-0.8-xp-token.sh checks the
# activation token of its surface.created (gate check 3 of 0.8).
"$bin/choractl" events surface.created >"$out/fm-created.jsonl" 2>/dev/null &
fm_job=$!
sleep 0.5
click 50 785 || fail "the click failed"
wait_for menu_visible true
# The first place sits right of the 189 pixel column, below the header.
click 280 $((menu_y + 85)) || fail "the click failed"
wait_for menu_visible false
wait_for count_is 3
# The event can reach the file after the window shows.
# shellcheck disable=SC2016 # a jq program, $app is a jq variable
created='select(.event == "surface.created" and (.app_id // "" | ascii_downcase) == $app)'
wait_for jq -e --arg app "${file_manager%% *}" "$created" "$out/fm-created.jsonl"
kill "$fm_job" 2>/dev/null || true
app=$(query "kind:surface owner:xp" | jq -r '[.[] | .surface.app_id // ""] | join(" ")')
grep -qiw "${file_manager%% *}" <<<"$app" || fail "no ${file_manager%% *} window: $app"
grim "$out/file-manager.png"

step "14. the exported methods do what the clicks do"
xp() { "$bin/choractl" call xp "$1" "${2:-null}"; }
# The start menu opens and closes without a click.
xp start_menu '{"open": true}' >/dev/null
wait_for menu_visible true
xp start_menu '{"open": false}' >/dev/null
wait_for menu_visible false
# Minimize pours a window into its task button, restore and activate
# pour it back.
win=$(query "kind:surface owner:xp" | jq -r '.[0].id')
poured() { test "$(query "id:xp-win-$win" | jq '.[0].visible')" = "$1"; }
xp minimize "{\"surface\": \"$win\"}" >/dev/null
wait_for poured false
xp restore "{\"surface\": \"$win\"}" >/dev/null
wait_for poured true
xp minimize "{\"surface\": \"$win\"}" >/dev/null
wait_for poured false
xp activate "{\"surface\": \"$win\"}" >/dev/null
wait_for poured true
xp turn_to '{"desktop": 1}' >/dev/null
wait_for desk_visible 1 true
xp turn_to '{"desktop": 0}' >/dev/null
wait_for desk_visible 0 true
# Restart runs the plugin again in the same process: the name xp says
# hello again, and its windows come back.
"$bin/choractl" events client.disconnected client.connected \
    >"$out/restart-events.jsonl" 2>/dev/null &
restart_job=$!
sleep 0.5
xp restart >/dev/null
wait_for jq -e 'select(.event == "client.disconnected" and .name == "xp")' \
    "$out/restart-events.jsonl"
wait_for jq -e 'select(.event == "client.connected" and .name == "xp")' \
    "$out/restart-events.jsonl"
kill "$restart_job" 2>/dev/null || true
wait_for count_is 3
grim "$out/after-restart.png"

step "14b. no name of a Microsoft product in the strings of the flavor"
root=$(realpath "$(dirname "$0")/..")
if grep -rIn "Windows U""pdate" "$root/plugins/chora-xp" "$root/plugins/chora-notify" "$root/flavors/xp" "$root/tests/xp.sh"; then
    fail "a string names a Microsoft product"
fi

step "15. a notification shows as the balloon of XP, and a click closes it"
notify() {
    busctl --address "$bus" call org.freedesktop.Notifications /org/freedesktop/Notifications \
        org.freedesktop.Notifications Notify 'susssasa{sv}i' app 0 "" "$1" "$2" 0 0 0
}
notify "Updates" "Your updates are ready to install."
wait_for has_node id:notify-card
read -r nx ny <<<"$(query id:notify-card | jq -r '.[0].transform.matrix | "\(.[12] | floor) \(.[13] | floor)"')"
read -r nw nh <<<"$(query id:notify-card-body | jq -r '.[0].size | "\(.[0] | floor) \(.[1] | floor)"')"
balloon='r > 240 && g > 240 && b > 190 && b < 235'
wait_for pixel_is $((nx + nw - 20)) $((ny + 20)) "$balloon"
grim "$out/balloon.png"
click $((nx + nw / 2)) $((ny + nh / 2)) || fail "the click failed"
wait_for has_node_count 0 id:notify-card

step "16. the paperclip shows the state and the sentence of the voice agent"
mkfifo "$out/voice.in"
cat >"$out/entries.json" <<'JSON'
[
 {"seq": 1, "role": "user", "text": "Please write notes.txt"},
 {"seq": 2, "role": "agent", "text": "I will write the file now."}
]
JSON
FAKE_VOICE_ENTRIES="$out/entries.json" python3 -I "$(dirname "$0")/fake-voice.py" "$out/claims" <"$out/voice.in" >"$out/voice.log" 2>&1 &
pids+=($!)
exec 5>"$out/voice.in"
echo 'voice.state {"state": "listening"}' >&5
wait_for has_node id:hud-figure
node_size() { query "id:$1" | jq -c '.[0].rects | to_entries[0].value | map(floor) | [.[2], .[3]]'; }
node_x() { query "id:$1" | jq -r '.[0].rects | to_entries[0].value | .[0] | floor'; }
has_node id:xp-helper-winit || fail "the tray has no helper"
test "$(node_size xp-helper-winit)" = "[32,30]" || fail "the helper is not 32 by 30"
test "$(node_size xp-tray-winit)" = "[128,30]" || fail "the tray is not 128 by 30: $(node_size xp-tray-winit)"
test "$(node_x xp-helper-winit)" = "$(node_x xp-tray-winit)" || fail "the helper does not start at the left edge of the tray"
tray_before=$(node_size xp-tray-winit)
echo 'voice.state {"state": "listening", "muted": {"mic": true}}' >&5
sleep 1
test "$(node_size xp-tray-winit)" = "$tray_before" || fail "a muted microphone changed the width of the tray"
echo 'voice.state {"state": "listening", "muted": {"mic": false}}' >&5
figure_rect() { query id:hud-figure | jq -c '.[0].rects | to_entries[0].value | map(floor)'; }
bin_rect() {
    query kind:image | jq -c '[.[] | select(.id | startswith("xp-icon-"))]
        | sort_by(.id[8:] | tonumber) | last | .rects | to_entries[0].value | map(floor)'
}
near() { test $(($1 - $2)) -le 3 && test $(($2 - $1)) -le 3; }
figure_placed() {
    read -r fx fy fw fh < <(figure_rect | jq -r 'join(" ")')
    near $((fx + fw)) 1272 && test $((fy + fh)) = 762
}
wait_for figure_placed
near $((fx + fw)) 1272 || fail "the paperclip is not 8 pixels from the right edge: $fx $fw"
test $((fy + fh)) = 762 || fail "the paperclip is not 8 pixels above the taskbar: $fy $fh"
read -r bx _ bw _ < <(bin_rect | jq -r 'join(" ")')
near $((bx + bw / 2)) $((fx + fw / 2)) || fail "the bin and the paperclip do not share a centre line: $bx $bw $fx $fw"
echo 'voice.say {"text": "Your updates are ready to install.", "duration_ms": 20000}' >&5
speech_visible() { test "$(query id:hud-line | jq '.[0].visible')" = true; }
wait_for speech_visible
grim "$out/paperclip.png"
"$bin/choractl" outputs >"$out/audit-outputs.json"
query '*' >"$out/audit-nodes.json"
AUDIT_KINDS=image python3 -I "$(dirname "$0")/hud-audit.py" "$out/audit-outputs.json" \
    "$out/audit-nodes.json" xp assistant notify >"$out/audit.log" || fail "layout audit: $(cat "$out/audit.log")"

notify "Updates" "Your updates are ready to install."
wait_for has_node id:notify-card
read -r nx ny <<<"$(query id:notify-card | jq -r '.[0].transform.matrix | "\(.[12] | floor) \(.[13] | floor)"')"
read -r nw nh <<<"$(query id:notify-card-body | jq -r '.[0].size | "\(.[0] | ceil) \(.[1] | ceil)"')"
read -r fx fy fw fh < <(figure_rect | jq -r 'join(" ")')
if test $((nx + nw)) -gt "$fx" && test $((fx + fw)) -gt "$nx" && test $((ny + nh)) -gt "$fy" && test $((fy + fh)) -gt "$ny"; then
    fail "the notification covers the paperclip: balloon $nx,$ny ${nw}x$nh, paperclip $fx,$fy ${fw}x$fh"
fi
click $((nx + nw / 2)) $((ny + nh / 2)) || fail "the click failed"
wait_for has_node_count 0 id:notify-card

step "16b. the chat has XP's form: a close box, Stop and Send, and a card with Yes and No of 80 by 28"
echo 'voice.state {"name": "Atlas", "state": "working", "task": "Write file", "step": 2, "steps": 2, "seq": 2}' >&5
"$bin/choractl" call assistant chat.show '{"name": "atlas"}' >/dev/null || fail "chat.show failed"
wait_for has_node id:hud-chat-send
has_node id:hud-chat-close || fail "no close box"
has_node id:hud-chat-stop || fail "no Stop button"
test "$(node_size hud-chat-send)" = "[64,28]" || fail "Send is not 64 by 28: $(node_size hud-chat-send)"
test "$(node_size hud-chat-close)" = "[21,21]" || fail "the close box is not 21 by 21"
chat_text() { query id:hud-chat | jq -r '.[0].meta.text // empty'; }
chat_says() { chat_text | grep -qF "$1"; }
wait_for chat_says "Atlas — Working"
wait_for chat_says "Write file, step 2 of 2"
echo 'voice.say {"text": "The notes are ready.", "duration_ms": 20000}' >&5
wait_for chat_says "The notes are ready."
echo 'voice.confirm {"id": "51", "name": "Atlas", "prompt": "Atlas wants to write the file notes.txt.", "detail": "~/notes.txt", "physical": true, "keys": {"yes": "Alt+y", "no": "Alt+n"}, "buttons": true}' >&5
wait_for has_node id:hud-card-yes
test "$(node_size hud-card-yes)" = "[80,28]" || fail "Yes is not 80 by 28: $(node_size hud-card-yes)"
test $(($(node_x hud-card-no) - $(node_x hud-card-yes))) = 88 || fail "Yes and No are not 8 pixels apart"
node_y() { query "id:$1" | jq -r '.[0].rects | to_entries[0].value | .[1] | floor'; }
node_h() { query "id:$1" | jq -r '.[0].rects | to_entries[0].value | .[3] | floor'; }
wait_for chat_says "Atlas — Question"
has_node id:hud-chat-stop || fail "the question hides Stop (scale ${XP_SCALE:-1})"
test "$(node_y hud-chat)" -le "$(node_y hud-card-yes)" || fail "the card stands above the balloon: chat y $(node_y hud-chat), Yes y $(node_y hud-card-yes)"
chat_high() { test "$(node_h hud-chat)" -ge 380; }
chat_high || fail "the balloon is $(node_h hud-chat) px high with a question, not 380 or more (scale ${XP_SCALE:-1})"
grim "$out/chat-question.png"
echo 'voice.confirm {"id": "51", "done": true}' >&5
"$bin/choractl" call assistant chat.hide '{}' >/dev/null || fail "chat.hide failed"
wait_for has_node_count 0 id:hud-chat

step "17. a second chora-notify says another chora-notify serves the session and ends cleanly"
DBUS_SESSION_BUS_ADDRESS=$bus timeout 20 "$bin/chora-notify" --assets "$assets/notify" \
    >"$out/notify2.log" 2>&1 || fail "the second chora-notify did not exit 0 within 20 s: $out/notify2.log"
grep -q "another chora-notify serves the session" "$out/notify2.log" ||
    fail "no word of the first chora-notify: $out/notify2.log"

step "17b. a program that cannot start or is slow gets a message that names it"
said() {
    "$bin/choractl" call notify state.get 2>/dev/null |
        jq -e --arg s "$2" '.shown[]? | select(.summary | startswith($s))' >/dev/null
}
closed() {
    ! "$bin/choractl" call notify state.get 2>/dev/null |
        jq -e '.shown[]? | select(.summary | startswith("Starting"))' >/dev/null
}
open_my_documents_with() {
    xp settings.set "{\"file_manager\": \"$1\"}" >/dev/null
    click 50 785 || fail "the click failed"
    wait_for menu_visible true
    click 280 $((menu_y + 85)) || fail "the click failed"
    wait_for menu_visible false
}
open_my_documents_with chora-no-such-manager
wait_for said Notify "No file manager"
grim "$out/cannot-open.png"
item_text() { query kind:image | jq -r --arg t "$1" '[.[] | select(.meta.text == $t)] | .[0].rects | to_entries[0].value | map(floor) | join(" ")'; }
click_text() {
    read -r ix iy iw ih < <(item_text "$1")
    click $((ix + iw / 2)) $((iy + ih / 2)) || fail "the click on $1 failed"
}
step "16c. the start menu opens the Turn Off Computer dialog and Run"
click 50 785 || fail "the click failed"
wait_for menu_visible true
click 287 751 || fail "the click on Turn Off Computer failed"
wait_for has_node id:xp-session
grim "$out/turn-off.png"
click 745 478 || fail "the click on Cancel failed"
wait_for has_node_count 0 id:xp-session
click 50 785 || fail "the click failed"
wait_for menu_visible true
click_text "Run..."
sleep 1
grim "$out/run.png"
release="$out/slow-manager.go"
rm -f "$release"
printf '#!/bin/sh\nuntil [ -e "%s" ]; do sleep 0.1; done\nexec foot\n' "$release" >"$out/slow-manager"
chmod +x "$out/slow-manager"
open_my_documents_with "$out/slow-manager"
wait_for said Notify "Starting slow-manager"
grim "$out/starting.png"
touch "$release"
wait_for closed
"$bin/choractl" call xp settings.set "{\"file_manager\": \"$file_manager\"}" >/dev/null

step "17c. a Start menu name that the row cuts shows in full in a tooltip"
long_name="ImageMagick (color depth=q16) and other settings of the display"
"$bin/choractl" call xp settings.set "{\"programs\": [{\"title\": \"$long_name\", \"command\": \"true\", \"icon\": \"\"}]}" >/dev/null
click 50 785 || fail "the click failed"
wait_for menu_visible true
item_is() { query kind:image | jq -e --arg t "$1" '[.[] | select(.meta.text == $t)] | length > 0' >/dev/null; }
wait_for item_is "$long_name"
read -r ix iy iw ih <<<"$(item_text "$long_name")"
timeout 20 "$bin/chora-probe" point $((ix + iw / 2)) $((iy + ih / 2)) 1500 >>"$out/probe.log" 2>&1 &
job=$!
wait_for has_node id:xp-tooltip
tip_says() { test "$(query id:xp-tooltip | jq -r '.[0].meta.text')" = "$1"; }
tip_says "$long_name" || fail "the tooltip does not say the full name: $(query id:xp-tooltip | jq -r '.[0].meta.text')"
grim "$out/menu-row-tip.png"
wait "$job" || fail "the pointer failed: $out/probe.log"
click 50 785 || fail "the click failed"
wait_for menu_visible false
wait_for has_node_count 0 id:xp-tooltip

# A token given before or with the first commit reaches plugins
# through surface.created.
"$bin/choractl" events surface.created >"$out/created.jsonl" 2>/dev/null &
events_job=$!
sleep 0.5
activated=$(WAYLAND_DISPLAY=$inner timeout 20 "$bin/chora-probe" activated)
sleep 0.5
kill "$events_job" 2>/dev/null || true
token=${activated##* }
test -n "$token" || fail "the probe found no token"
jq -e --arg t "$token" \
    'select(.event == "surface.created" and .token == $t and .pid >= 1)' \
    "$out/created.jsonl" >/dev/null ||
    fail "no surface.created with the token and the pid: $out/created.jsonl"

step "18. a program of the look that dies comes back, and every window stays"
windows=$(query "kind:surface owner:xp" | jq -c '[.[].id] | sort')
[ "$windows" != "[]" ] || fail "no window is open"
part_pid() { pgrep -P "$(pgrep -P "$chora_pid" -x chora-xp)" -x "$1"; }
came_back() { local now; now=$(part_pid "$1") && [ "$now" != "$2" ] && has_node "id:$3"; }
for part in chora-desk:xp-icon-0 chora-panel:xp-start-winit; do
    name=${part%%:*}
    node=${part#*:}
    old=$(part_pid "$name") || fail "xp runs no $name"
    kill -9 "$old"
    wait_for came_back "$name" "$old" "$node"
done
[ "$(query "kind:surface owner:xp" | jq -c '[.[].id] | sort')" = "$windows" ] || fail "a window went with a program of the look"
click 50 785 || fail "the click failed"
wait_for menu_visible true
click 50 785 || fail "the click failed"
wait_for menu_visible false

running "$chora_pid" || fail "chora died"
live_child "$chora_pid" chora-xp >/dev/null || fail "chora-xp died: $out/chora.log"
running "$notify_pid" || fail "chora-notify died: $out/notify.log"
running "$assistant_pid" || fail "chora-assistant died: $out/assistant.log"

echo "PASS (logs and screenshots in $out)"
