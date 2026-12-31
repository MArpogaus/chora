#!/bin/bash
# Shared helpers for the gate scripts (tests/gate-*.sh).
# A gate script answers "ok: ..." or "SKIP: <why>" with exit 0 (non-zero
# when CI is set), or
# "FAIL: <why>" with exit 1. Sources cleanly from any directory.
# TILING_LOAD=N: session_start also starts N busy shell loops per CPU for the
# run (a loaded host), the stress of the timed checks of the tiling gates.
# cpu_probe_ms prints the ms of a fixed small piece of work that runs in 4 processes
# at once (CHORA_PROBE_WORKERS), as many as the threads of the renderer that the timed
# calls load: one process slows 1.3x at a load of 20 where the call of mc takes 2.5x
# (sh-66); load_scaled_limit FLOOR
# NOW_MS MIN_MS prints the bound in ms of a timed call on a host of unknown load (sh-37):
# FLOOR times the slowdown of the probe above its idle noise (a ratio of 2: an idle probe
# jitters 44..69 ms), at least FLOOR, at most 9000 ms. A loaded host slows the probe too
# and raises the bound; an idle one keeps exactly FLOOR, so a 2x regression still fails.
# A host that is loaded from the start has a loaded baseline too, so the bound is also
# FLOOR times the 1-minute load per CPU (CHORA_LOAD_PER_CPU in per-mille, for the selftest).
# The cap is below the 10 s that the core waits for a method call (TIMEOUT,
# crates/chora/src/methods.rs:29), past which mc fails anyway.
# A gate without a locale takes LANG=C.UTF-8: foot warns in its window about a locale
# without UTF-8, which no session of a person has.
# fail TEXT ends the cell with FAIL, unless tests/known-red.txt lists the text for the
# step in CHORA_GATE_STEP (`step|FAIL text|finding id|date`, known_red_id): then
# `KNOWN-RED: TEXT` is printed and fail returns, the cell goes on, and the gate fails
# the step when a listed text did not fire.
# fail prints the last lines of the log of a core that ended, as headless-session.sh
# leaves them in the env file (sh-64: a cell that met a closed connection named
# no cause); the log itself goes with the runtime directory.
# core_diag prints one line on the core of the session: its pid, the files
# of its socket directory and the last lines of its log, for the FAIL line of
# a step that finds the socket gone or an input lost (sh-43, sh-45).
# session_pids PGREP_ARGS... prints the pids that pgrep finds whose
# environment has the XDG_RUNTIME_DIR of the gate, so that a gate beside
# it never counts, and exits 1 when it finds none.
# session_start OUTPUTS [-- STARTUP...] starts a headless session; its env
# file (env_file, else a new one) is emptied first, so that a session of a
# name used before never reads the socket of the old one (F21).
# Its ready (the nodes of the owner answer) holds the keys that need no claim
# too: each look grabs them before its first node exists (sh-44; the unit
# tests `*_holds_its_keys_before_its_first_node_exists`), so a chord
# injected right after it never meets a look with no holder. The pointer
# buttons and the media keys wait for the claim of the look.
# gate_elapsed prints the seconds since the gate has the lock: the wait in
# the queue for the lock is not in it (SECONDS counts from the shell start).
# gate_programs [NAME] prints the pids of every program that the gate started
# (only those called NAME), also of an orphan, of a bus that detached itself and of the portals that a bus
# started: each carries CHORA_GATE_PID, the pid of the gate shell, in its
# environment, or is a chora-probe with the XDG_RUNTIME_DIR of the session of
# the gate (one that `choractl run` started). gate_cleanup ends them (sh-30: a
# leaked probe spun at a full core for hours).
# fuzzel_older MIN is true when the fuzzel on PATH is older than MIN (1.11);
# fuzzel_version holds the version found ("unknown" when it has none).
# need_fuzzel MIN is the one version check of the fuzzel cells (launcher-click,
# the Run box of xp-fields): below MIN the gate is SKIP with the version, not red.
# cell_skip NAME REASON: a cell of a script of several cells does not run; its
# line says SKIP, the others go on (under CI a skip fails, as skip does).
# cells_end RAN SKIPPED ends such a script: with no cell run it is SKIP, else ok.
repo=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
bin=${BIN:-$repo/target/debug}
# software EGL for the headless renderer (CONTRIBUTING.md)
# where that copy exists; elsewhere the system EGL serves
if [ -d "$HOME/.local/opt/mesa-egl" ]; then
    export __EGL_VENDOR_LIBRARY_DIRS=${__EGL_VENDOR_LIBRARY_DIRS:-$HOME/.local/opt/mesa-egl/usr/share/glvnd/egl_vendor.d}
    export LD_LIBRARY_PATH=$HOME/.local/opt/mesa-egl/usr/lib64${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}
fi
skip() {
    echo "SKIP: $*"
    if [ -n "${CI:-}" ]; then
        echo "FAIL: a skip does not pass in CI: $*" >&2
        exit 1
    fi
    exit 0
}
ok() { echo "ok: $*"; }

cpu_probe_ms() {
    local started workers=${CHORA_PROBE_WORKERS:-4} probes=() _
    started=$(date +%s%3N)
    for _ in $(seq "$workers"); do
        python3 -I -c 'sum(range(2000000))' &
        probes+=($!)
    done
    wait "${probes[@]}"
    echo $(($(date +%s%3N) - started))
}
load_scaled_limit() {
    local noise=2 cap=9000 load
    load=${CHORA_LOAD_PER_CPU:-$(awk -v n="$(nproc)" '{ printf "%d", 1000 * $1 / n }' /proc/loadavg)}
    local scaled=$(($1 * $2 / (noise * ($3 > 0 ? $3 : 1))))
    scaled=$((scaled > $1 ? scaled : $1))
    scaled=$((scaled > $1 * load / 1000 ? scaled : $1 * load / 1000))
    echo $((scaled < cap ? scaled : cap))
}
core_death() {
    [ -r "${GATE_ENV:-/none}" ] && grep -aq '^the core ended with' "$GATE_ENV" || return 0
    sed -n '/^the core ended with/,$p' "$GATE_ENV" | cut -c1-300
}
known_red_id() {
    local file=${CHORA_KNOWN_RED:-$(dirname "${BASH_SOURCE[0]}")/known-red.txt}
    [ -n "${CHORA_GATE_STEP:-}" ] && [ -r "$file" ] || return 1
    TEXT=$1 awk -F'|' '$1 == ENVIRON["CHORA_GATE_STEP"] && $2 == ENVIRON["TEXT"] { print $3; found = 1 } END { exit !found }' "$file"
}
fail() {
    if known_red_id "$*" >/dev/null; then
        echo "KNOWN-RED: $*" >&2
        return 0
    fi
    echo "FAIL: $*" >&2
    core_death >&2
    exit 1
}
need() { command -v "$1" >/dev/null 2>&1 || skip "$1 is not installed here"; }
fuzzel_version=
fuzzel_older() {
    fuzzel_version=$(fuzzel --version 2>/dev/null | sed -n 's/^fuzzel version: \([0-9][0-9.]*\).*/\1/p')
    [ -n "$fuzzel_version" ] || {
        fuzzel_version=unknown
        return 0
    }
    [ "$(printf '%s\n%s\n' "$1" "$fuzzel_version" | sort -V | head -n 1)" != "$1" ]
}
need_fuzzel() {
    need fuzzel
    ! fuzzel_older "$1" || skip "fuzzel $fuzzel_version < $1"
}
cell_skip() {
    echo "SKIP: cell $1: $2"
    [ -z "${CI:-}" ] || {
        echo "FAIL: a skip does not pass in CI: cell $1: $2" >&2
        exit 1
    }
    return 0
}
cells_end() {
    [ "$1" != 0 ] || skip "no subtest ran (skipped: ${2:-none})"
    ok "$1 cells ran"
}
# need_bins NAME...: the binaries of the build in $bin.
need_bins() {
    local b
    for b in "$@"; do
        test -x "$bin/$b" || fail "no $bin/$b; build it first"
    done
}
[ -n "${LC_ALL:-}${LC_CTYPE:-}${LANG:-}" ] || export LANG=C.UTF-8
export CHORA_TEST_ACCEPT_INJECTED_KEYS=${CHORA_TEST_ACCEPT_INJECTED_KEYS:-1}
. "$repo/tests/gate-lock.sh"
gate_lock "$(basename "$0")" || fail "cannot take the gate lock"
gate_t0=$SECONDS
export CHORA_GATE_PID=$$
session_runtime=
gate_elapsed() { echo $((SECONDS - gate_t0)); }
pids=()
tmp_dirs=()
# shellcheck disable=SC2120 # tests/gate-leak.sh passes a name
gate_programs() {
    local file pid
    while read -r file; do
        pid=${file#/proc/}
        pid=${pid%/environ}
        [ -z "${1:-}" ] || [ "$(cat "/proc/$pid/comm" 2>/dev/null)" = "$1" ] || continue
        [ ! -e "/proc/$pid" ] || echo "$pid"
    done < <(grep -lzx "CHORA_GATE_PID=$$" /proc/[0-9]*/environ 2>/dev/null)
    [ -z "$session_runtime" ] || XDG_RUNTIME_DIR=$session_runtime session_pids -x chora-probe
    return 0
}
# gate_cleanup [STATUS]: the EXIT trap. It ends the session and the
# programs, and removes the temporary directories when the gate did not
# fail; a failed gate keeps them for its logs.
gate_cleanup() {
    local status=${1:-$?} programs pid
    mapfile -t programs < <(gate_programs | sort -u)
    kill "${pids[@]}" "${run_pids[@]}" "${programs[@]}" 2>/dev/null
    kill -CONT "${pids[@]}" "${run_pids[@]}" "${programs[@]}" 2>/dev/null
    for pid in "${run_pids[@]}"; do
        kill -- "-$pid" 2>/dev/null
    done
    wait 2>/dev/null
    # shellcheck disable=SC2016 # until_ok expands it
    until_ok '[ -z "$(gate_programs)" ]' 6
    mapfile -t programs < <(gate_programs | sort -u)
    [ "${#programs[@]}" = 0 ] || kill -KILL "${programs[@]}" 2>/dev/null
    case $session_runtime in */chora-hl.*) rm -rf "$session_runtime" ;; esac
    [ "$status" != 0 ] || rm -rf "${tmp_dirs[@]}"
}
# temp_config: a new empty XDG_CONFIG_HOME, so that no file of the user
# reaches the gate; gate_cleanup removes it.
temp_config() {
    XDG_CONFIG_HOME=$(mktemp -d "${TMPDIR:-/tmp}/gate-config.XXXXXX")
    export XDG_CONFIG_HOME
    tmp_dirs+=("$XDG_CONFIG_HOME")
    trap gate_cleanup EXIT
}
write_dark() {
    local dark
    case $2 in dark | ink) dark=true ;; light | paper) dark=false ;; *) dark=null ;; esac
    mkdir -p "$1"
    printf 'appearance:\n  dark: %s\n' "$dark" >"$1/settings.yaml"
}
session_start() {
    local env_file=${env_file:-}
    [ -n "$env_file" ] || { env_file=$(mktemp "${TMPDIR:-/tmp}/gate-env.XXXXXX"); }
    tmp_dirs+=("$env_file" "$env_file.notify")
    # shellcheck disable=SC2034 # read by the gate scripts that source this file
    GATE_ENV=$env_file
    : >"$env_file"
    "$repo/tests/headless-session.sh" "$@" >"$env_file" 2>&1 &
    pids+=($!)
    trap gate_cleanup EXIT
    if [ "${TILING_LOAD:-0}" -gt 0 ] && [ -z "${load_started:-}" ]; then
        load_started=1
        for _ in $(seq $((TILING_LOAD * $(nproc)))); do
            (while :; do :; done) &
            pids+=($!)
        done
    fi
    trap 'exit 130' INT
    trap 'exit 143' TERM
    for _ in $(seq 60); do
        grep -q CHORA_SOCKET "$env_file" && break
        sleep 0.5
    done
    grep -q CHORA_SOCKET "$env_file" || fail "no core: $(tail -n 3 "$env_file")"
    CHORA_SOCKET=$(sed -n 's/^CHORA_SOCKET=//p' "$env_file")
    WAYLAND_DISPLAY=$(sed -n 's/^WAYLAND_DISPLAY=//p' "$env_file")
    # The plugins that a gate starts write their shaders there, as in a
    # session; they refuse the shared /tmp.
    XDG_RUNTIME_DIR=$(sed -n 's/^XDG_RUNTIME_DIR=//p' "$env_file")
    export CHORA_SOCKET WAYLAND_DISPLAY XDG_RUNTIME_DIR
    session_runtime=$XDG_RUNTIME_DIR
    local owner=''
    while [ $# -gt 0 ] && [ "$1" != -- ]; do shift; done
    [ $# -lt 2 ] || owner=$(basename "$2")
    case $owner in chora-*) owner=${owner#chora-} ;; *) owner='' ;; esac
    until_ok "ctl query 'owner:${owner:-core}' | jq -e 'length > 0' >/dev/null || { [ -z '$owner' ] && ctl query '*' >/dev/null; }" 60 ||
        fail "the nodes of ${owner:-the core} do not answer queries"
}
picker_scrims() {
    ctl query kind:rect | jq '[.[] | select(.id | startswith("picker-scrim-"))] | length'
}
core_diag() {
    local dir
    dir=$(dirname "${CHORA_SOCKET:-/none/x}")
    echo "core pids: $(XDG_RUNTIME_DIR=$session_runtime session_pids -x chora | tr '\n' ' '); socket dir: $(find "$dir" -maxdepth 1 2>&1 | tr '\n' ' '); log: $(tail -n 6 "$session_runtime/chora.log" 2>&1 | cut -c1-200 | tr '\n' '|')"
}
settled() {
    until_ok "a=\$($1); sleep ${3:-0.3}; [ -n \"\$a\" ] && [ \"\$a\" = \"\$($1)\" ]" "${2:-30}" || true
}
settle() { settled "ctl render-stats | jq -c '.outputs | map_values(.damaged_frames)'" 30 1; }
pace() { sleep "$1"; }
until_ok() {
    local rounds=${2:-40}
    local end=$((SECONDS + rounds / 2))
    local tries_left=5
    while :; do
        eval "$1" && return 0
        tries_left=$((tries_left - 1))
        [ "$SECONDS" -lt "$end" ] || [ "$tries_left" -gt 0 ] || return 1
        sleep 0.25
    done
}
xp_stands() {
    until_ok "ctl query 'id:xp-panel-$1' | jq -e '.[0].rects | length > 0' >/dev/null" 80 || fail "xp shows no taskbar on $1"
}
tiling_stands() {
    command -v waybar >/dev/null || return 0
    until_ok "ctl outputs | jq -e '.[0].work_area[1] > 0' >/dev/null" 80 || fail "the bar of tiling did not come"
}
wait_exported() { until_ok "ctl call '$1' state.get >/dev/null 2>&1" "${2:-120}"; }
centre_of() {
    local spot
    until_ok "spot=\$(ctl query '$1' | jq -er '.[0].rects | to_entries[0].value | \"\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)\"' 2>/dev/null)" 40 || return 1
    echo "$spot"
}
tile_spot() { centre_of kind:surface; }
click_node() {
    local x y
    read -r x y < <(centre_of "id:$1") || fail "no node $1 on a screen"
    click_xy "$x" "$y"
}
grant() { "$bin/choractl" grant agent "$@" || fail "the grant $*"; }
holds() {
    local step
    step=$(awk -v w="${2:-1}" 'BEGIN { print w / 4 }')
    eval "$1" || return 1
    for _ in 1 2 3 4; do
        sleep "$step"
        eval "$1" || return 1
    done
}
ctl() { timeout 10 "$bin/choractl" --name agent "$@"; }
inject() { echo "$1" | ctl inject >/dev/null || fail "inject $1"; }
key() { inject "[{\"shortcut\": {\"keys\": \"$1\"}}]"; }
click_xy() { inject "[{\"pointer_move\": {\"position\": [$1, $2]}}, {\"click\": {}}]"; }
notify_start() {
    need_bins chora-notify
    env -u DBUS_SESSION_BUS_ADDRESS "$bin/chora-notify" \
        --assets "$repo/plugins/chora-notify/assets" >"${GATE_ENV:?}.notify" 2>&1 &
    pids+=($!)
    for _ in $(seq 40); do
        ctl call notify state.get >/dev/null 2>&1 && return 0
        sleep 0.25
    done
    fail "no chora-notify: $(tail -n 3 "$GATE_ENV.notify")"
}
notices() {
    ctl call notify state.get 2>/dev/null |
        python3 -I -c 'import json, sys; print("\n".join(n["summary"] for n in json.load(sys.stdin).get("shown", [])))'
}

start_notify() {
    "$bin/chora-notify" >"${1:-/dev/null}" 2>&1 &
    pids+=($!)
    for _ in $(seq 40); do
        ctl call notify state.get >/dev/null 2>&1 && return 0
        sleep 0.5
    done
    fail "chora-notify does not answer state.get"
}
shown_notices() { ctl call notify state.get 2>&1 | jq -r '.shown[]? | "\(.summary) \(.body)"'; }
dismiss_notices() {
    local id
    for id in $(ctl call notify state.get 2>/dev/null | jq -r '.shown[]?.id'); do
        ctl call notify notify.close "{\"id\": $id}" >/dev/null 2>&1
    done
}
layout_audit() {
    local tag=$1 dir out
    shift
    dir=$(mktemp -d "${TMPDIR:-/tmp}/gate-audit.XXXXXX")
    tmp_dirs+=("$dir")
    ctl outputs >"$dir/outputs.json" || fail "$tag: no outputs"
    ctl query '*' >"$dir/nodes.json" || fail "$tag: no nodes"
    out=$(python3 -I "$repo/tests/hud-audit.py" "$dir/outputs.json" "$dir/nodes.json" "$@") ||
        fail "$tag: layout audit: $out"
    ok "$tag: $out"
}
# run_pid <pid> remembers a program of `choractl run` (D42): it lives in
# a unit or outside the group of the core, so gate_cleanup must end it.
run_pids=()
run_pid() { run_pids+=("$1"); }
session_pids() {
    local pid found=1
    for pid in $(pgrep "$@"); do
        grep -qzx "XDG_RUNTIME_DIR=$XDG_RUNTIME_DIR" "/proc/$pid/environ" 2>/dev/null || continue
        echo "$pid"
        found=0
    done
    return "$found"
}
pixel() { python3 -I "$repo/tests/png-pixel.py" "$@"; }
# crash_lines SINCE: the journal lines of the chora units since a time
# that show a crash, a hang or a failed start. secureblue disables core
# dumps, so coredumpctl alone sees nothing there.
crash_lines() {
    journalctl --user -u 'chora@*' -u 'wayland-wm@*' --since "$1" --no-pager 2>/dev/null |
        grep -E 'the watchdog aborts|chora: SIG|the main loop stalls|the startup command failed'
}
# mcp_py runs one python MCP check with tests/gate_mcp.py importable.
mcp_py() {
    PYTHONPATH=$repo/tests python3 - "$@"
}
