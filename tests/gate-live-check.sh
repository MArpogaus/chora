#!/bin/bash
# The measuring script for the real machine (tests/live-check.py) runs in
# every look and measures every row. The times themselves say nothing here,
# since a test session draws without a GPU in a debug build; what must hold
# on every machine is that a session that nobody touches draws no picture
# and that 60 windows leave nothing behind in the core. A choractl from
# another folder is connected all the time, as the bar of a session from the
# package has it, while the script brings the tools of a clone; it starts
# again when a short call of the look had the name just then.
#
# Usage: tests/gate-live-check.sh [LOOK...]   BIN: directory with the binaries
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need_bins chora choractl chora-probe chora-tiling chora-xp chora-mc chora-construct
looks=("$@")
[ ${#looks[@]} -gt 0 ] || looks=(tiling xp mc construct)

package=$(mktemp -d "${TMPDIR:-/tmp}/gate-package.XXXXXX")
tmp_dirs+=("$package")
cp "$bin/choractl" "$package/"

command_of() {
    case $1 in
    xp) printf '%s\n' "$bin/chora-xp" --theme "$repo/flavors/xp/theme" ;;
    mc) printf '%s\n' "$bin/chora-mc" --manage-windows ;;
    *) echo "$bin/chora-$1" ;;
    esac
}
package_holds() {
    if [ -z "$holder" ] || ! kill -0 "$holder" 2>/dev/null; then
        "$package/choractl" events >"$package/events" 2>&1 &
        holder=$!
        pids+=("$holder")
    fi
    "$bin/choractl" outputs 2>&1 | grep -q 'connected from another program'
}
check() {
    local look=$1 out row
    local -a start
    mapfile -t start < <(command_of "$look")
    temp_config
    session_start 1280x800 -- "${start[@]}"
    holder=
    until_ok package_holds 40 || fail "$look: the choractl of the package is not connected: $(cat "$package/events")"
    out=$("$repo/tests/live-check.py" --frames 60 --idle 5 "$bin" 2>&1)
    [ $? -ne 2 ] || fail "$look: $out"
    for row in "^$look, " "^PASS  idle pictures" "idle processor .* %" " p99 [0-9.]+ ms, worst" "^PASS  windows .*60 opened"; do
        grep -qE "$row" <<<"$out" || fail "$look: no row like '$row' in: $out"
    done
    ok "$look: every row is measured, nothing is drawn at rest, 60 windows leave nothing"
    ctl quit >/dev/null 2>&1
}
for look in "${looks[@]}"; do check "$look"; done
