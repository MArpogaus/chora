#!/bin/bash
# Runs a chora session on the headless backend, for tests and agents: no
# host display, GPU or seat. The core gets a private XDG_RUNTIME_DIR and
# XDG_STATE_HOME (its log files) in a temp dir and never sees
# WAYLAND_DISPLAY or DISPLAY of the host.
#
# Usage: tests/headless-session.sh [OUTPUTS] [-- STARTUP [ARGS...]]
#   OUTPUTS  virtual outputs, WxH[@SCALE][+X+Y][#SERIAL] comma separated
#            (default 1280x800)
#   STARTUP  the startup command, for example a window manager plugin
#
# When the IPC socket is up, it prints lines KEY=VALUE for the clients:
# XDG_RUNTIME_DIR, WAYLAND_DISPLAY (an absolute path) and CHORA_SOCKET.
# A watcher in a session of its own ends the core and removes the temp dir
# when this script or its parent is gone without a trap (SIGKILL: the end of
# a gate step after its grace, timeout -k); the core leads its own group, so
# a group kill of the script does not reach it. Then it waits until the
# core ends or until a signal; either way it
# stops the process group of the core and removes the temp dir. An end of
# the core is the exit status of the script, with the last log lines on
# stderr; a signal of the script itself answers 130 or 143.
#
# Environment:
#   CHORA_BIN  the directory with chora (default: target/debug of the repo)
#   CHORA_LOG  the log of the core (default: chora.log in the temp dir)
#   CHORA_TEST_ACCEPT_INJECTED_KEYS  1 by default here: the window managers
#              of the session take the keys of `input.inject`
#   CHORA_TEST_FLAGS  flags of chora after `--headless OUTPUTS`, for tests,
#              for example --test-injected-press-is-real; the core and its
#              programs do not get the variable
set -euo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
bin=${CHORA_BIN:-$repo/target/debug}
outputs=1280x800
if [[ $# -gt 0 && $1 != -- ]]; then
    outputs=$1
    shift
fi
if [[ $# -gt 0 ]]; then
    [[ $1 == -- ]] || {
        echo "usage: $0 [OUTPUTS] [-- STARTUP [ARGS...]]" >&2
        exit 2
    }
    shift
fi

# A short path, because a socket path has at most 107 bytes.
runtime=$(mktemp -d "${TMPDIR:-/tmp}/chora-hl.XXXXXX")
log=${CHORA_LOG:-$runtime/chora.log}
pid=
watcher=
# shellcheck disable=SC2329 # runs as the EXIT trap
cleanup() {
    trap - EXIT INT TERM HUP
    [[ -z $watcher ]] || kill "$watcher" 2>/dev/null || true
    if [[ -n $pid ]]; then
        # chora leads its process group, which holds its startup command
        # and the programs that its plugins started without a user
        # manager.
        kill -TERM -- "-$pid" 2>/dev/null || true
        for _ in $(seq 50); do
            kill -0 "$pid" 2>/dev/null || break
            sleep 0.1
        done
        kill -KILL -- "-$pid" 2>/dev/null || true
    fi
    fusermount3 -uzq "$runtime/doc" 2>/dev/null || true
    rm -rf "$runtime"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM HUP

# llvmpipe starts a thread per core; 4 render a headless frame at half the
# CPU cost of 32.
export LP_NUM_THREADS=${LP_NUM_THREADS:-4}
export CHORA_TEST_ACCEPT_INJECTED_KEYS=${CHORA_TEST_ACCEPT_INJECTED_KEYS:-1}
read -ra test_flags <<<"${CHORA_TEST_FLAGS:-}"
no_bus=(-u DBUS_SESSION_BUS_ADDRESS)
[[ -z ${CHORA_TEST_KEEP_BUS:-} ]] || no_bus=()
env -u WAYLAND_DISPLAY -u DISPLAY -u WAYLAND_SOCKET "${no_bus[@]}" -u CHORA_TEST_FLAGS \
    XDG_RUNTIME_DIR="$runtime" XDG_STATE_HOME="$runtime/state" \
    setsid "$bin/chora" --headless "$outputs" "${test_flags[@]}" -- "$@" >"$log" 2>&1 &
pid=$!

# shellcheck disable=SC2016 # the watcher expands its own arguments
setsid bash -c 'tail --pid="$1" -f /dev/null 2>/dev/null &
tail --pid="$4" -f /dev/null 2>/dev/null &
wait -n
kill -TERM -- "-$2" 2>/dev/null
for _ in $(seq 50); do kill -0 "$2" 2>/dev/null || break; sleep 0.1; done
kill -KILL -- "-$2" 2>/dev/null
fusermount3 -uzq "$3/doc" 2>/dev/null
rm -rf "$3"' watcher $$ "$pid" "$runtime" "$PPID" >/dev/null 2>&1 </dev/null &
watcher=$!

for _ in $(seq 100); do
    socket=$(compgen -G "$runtime/chora/wayland-*[0-9].sock" || true)
    [[ -n $socket ]] && break
    kill -0 "$pid" 2>/dev/null || {
        cat "$log" >&2
        exit 1
    }
    sleep 0.1
done
[[ -n $socket ]] || {
    echo "chora opened no IPC socket; see $log" >&2
    exit 1
}
echo "XDG_RUNTIME_DIR=$runtime"
echo "WAYLAND_DISPLAY=$runtime/$(basename "$socket" .sock)"
echo "CHORA_SOCKET=$socket"
# wait returns at once on a signal, so that the traps run.
rc=0
wait "$pid" || rc=$?
if ((rc != 0)); then
    echo "the core ended with $rc; last lines of the log:" >&2
    tail -n 20 "$log" >&2 || true
fi
exit "$rc"
