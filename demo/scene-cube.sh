#!/bin/bash
# Starts a headless chora session with chora-construct and its cube for
# demo media: four faces of chora-xp, each with two windows that show a
# generated picture, a Rust file with syntax colours, a page or a chart.
# The pictures are text in a small font: a terminal on a face must not
# depend on sixel here.
# Every window is a foot terminal that runs demo/content.py; nothing
# comes from outside the repository.
#
# Usage: demo/scene-cube.sh [THEME]
#   THEME  light or dark (default light)
#   DEMO_SPACE=1  only the construct, an empty space: the take of
#                 demo/playbook.yaml opens mc as a pane and the voice
#                 spawns the cube (its windows: demo/cube-windows.sh)
#
# The windows draw their content when all of them are placed, and the
# cube turns once around before the scene stands, so that every face
# has shown its windows. Then the script prints the lines
# KEY=VALUE of tests/headless-session.sh (XDG_RUNTIME_DIR,
# WAYLAND_DISPLAY, CHORA_SOCKET) and DEMO_READY=1, and waits until a
# signal. The client name choractl holds the grants that demo/record.sh
# needs. The core runs with --test-injected-press-is-real, so that an
# injected drag of a title bar pulls a window out of its face.
#
# Needs foot with sixel, python3 with Pillow and the font DejaVu Sans
# Mono.
#
# Environment:
#   CHORA_BIN  the directory with the binaries (default: target/debug)
#   DEMO_SIZE  the output (default 1280x720)
set -euo pipefail
. "$(dirname "$0")/scene-lib.sh"

cat >"$config/chora/chora-construct.yaml" <<YAML
effects: [wobbly]
voice_hud: host
test_accept_injected_keys: true
managers:
  mc: sh $repo/demo/manager.sh $config mc chora-mc --manage-windows
  tiling: sh $repo/demo/manager.sh $config tiling chora-tiling
  xp: chora-xp
YAML
cat >"$config/chora/chora-xp.yaml" <<YAML
taskbar:
  locked: true
  auto_hide: false
  on_top: true
  pager: false
  clock: true
YAML
CHORA_TEST_FLAGS=--test-injected-press-is-real scene_start
ctl wait id:construct-look >/dev/null || die "the construct did not start"
if [[ -n ${DEMO_SPACE:-} ]]; then
    cat "$env_file"
    echo "XDG_CONFIG_HOME=$config"
    echo "DEMO_READY=1"
    wait "$session"
    exit 0
fi
ctl call construct cube.open '{}' >/dev/null || die "cube.open"
until_ok 'ctl query id:xp-bar-VIRTUAL-4 | grep -q xp-bar' || die "chora-xp shows no taskbar on the last face"
echo '[{"pointer_move": {"position": [640, 360]}}]' | ctl inject >/dev/null

"$repo/demo/cube-windows.sh" "$config" VIRTUAL-1 VIRTUAL-2 VIRTUAL-3 VIRTUAL-4 || die "the windows of the cube"

front_is() { ctl query "id:construct-cube-face-$1" | grep -q '"forward": true'; }
sleep 4
for face in 1 2 3 0; do
    ctl call construct cube.turn '{"by": 1}' >/dev/null
    until_ok "front_is $face" 40 || die "the cube did not turn to face $face"
    sleep 1.5
done
cat "$env_file"
echo "XDG_CONFIG_HOME=$config"
echo "DEMO_READY=1"
wait "$session"
