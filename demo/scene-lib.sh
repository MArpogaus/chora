#!/bin/bash
# The headless session of a demo scene, sourced by scene-cube.sh and
# scene-construct.sh: it makes the folder `config`, which goes when the
# script ends. The caller writes the settings of its look into
# $config/chora and calls scene_start, which starts the construct and waits
# for its core; CHORA_TEST_FLAGS reaches the core.
#
# Needs foot with sixel, python3 with Pillow and the font DejaVu Sans
# Mono.
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
bin=${CHORA_BIN:-$repo/target/debug}
theme=${1:-light}
size=${DEMO_SIZE:-1280x720}
for tool in foot python3; do
    command -v "$tool" >/dev/null || {
        echo "$0: $tool is not installed" >&2
        exit 1
    }
done
python3 -I -c 'import PIL' 2>/dev/null || {
    echo "$0: python3 has no Pillow" >&2
    exit 1
}

config=$(mktemp -d "${TMPDIR:-/tmp}/chora-demo.XXXXXX")
mkdir -p "$config/foot" "$config/chora"
printf '[main]\nfont=DejaVu Sans Mono:size=13\n' > "$config/foot/foot.ini"
session=
cleanup() {
    trap - EXIT INT TERM HUP
    [[ -z $session ]] || kill "$session" 2>/dev/null || true
    wait 2>/dev/null || true
    rm -rf "$config"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP

scene_start() {
    local dark
    case $theme in dark) dark=true ;; *) dark=false ;; esac
    printf 'appearance:\n  dark: %s\n' "$dark" >"$config/chora/settings.yaml"
    env_file=$config/env
    XDG_CONFIG_HOME=$config CHORA_BIN=$bin PATH=$bin:$PATH CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000} \
        CHORA_XP_THEME=$repo/flavors/xp/theme \
        "$repo/tests/headless-session.sh" "$size" -- "$bin/chora-construct" >"$env_file" 2>&1 &
    session=$!
    for _ in $(seq 120); do
        grep -q '^CHORA_SOCKET=' "$env_file" && break
        kill -0 "$session" 2>/dev/null || break
        sleep 0.25
    done
    grep -q '^CHORA_SOCKET=' "$env_file" || {
        cat "$env_file" >&2
        exit 1
    }
    CHORA_SOCKET=$(sed -n 's/^CHORA_SOCKET=//p' "$env_file")
    WAYLAND_DISPLAY=$(sed -n 's/^WAYLAND_DISPLAY=//p' "$env_file")
    XDG_RUNTIME_DIR=$(sed -n 's/^XDG_RUNTIME_DIR=//p' "$env_file")
    export CHORA_SOCKET WAYLAND_DISPLAY XDG_RUNTIME_DIR
    ctl grant choractl input.inject methods.call methods.privileged screen.capture >/dev/null
}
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
