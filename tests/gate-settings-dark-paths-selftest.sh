#!/bin/bash
# Self-test of the failure of a launcher cell in tests/gate-settings-dark-paths.sh
# (demo-hang-r1): when a click on a launcher row misses (the launcher is not
# there yet on a slow host), the step must end red with the FAIL line of the
# cell, at once, and leave no persona session behind. It had hung: the cell's
# session was no job of the gate, the EXIT trap of an earlier cell (gate_cleanup)
# waited for it, and the session waited for the end of the step.
#
# The launcher is a stand-in (a process named fuzzel, as the real one) that
# never shows a row, so the row is never drawn and the cell fails after
# its 40 s. mouse-xp runs first, so that
# the trap of temp_config is set as in a full run of the step.
#
# A session is counted by the XDG_DATA_DIRS in its environment, which only the
# cells of the step set (a folder of /tmp/settings-dark-paths.*), so that the
# persona sessions of another gate never count.
#
# The second case is a launcher that lists one row more than before (a
# product that adds a program, demo-hang-r2: foot.desktop moved the rows of
# tiling and a fixed y clicked "Screenshot of an area"): the cell finds the row
# Dark theme where the list puts it, and the clicks set appearance.dark.
#
# Usage: tests/gate-settings-dark-paths-selftest.sh   BIN: directory with the binaries
repo=$(cd "$(dirname "$0")/.." && pwd)
. "$repo/tests/gate-lock.sh"
gate_lock "$(basename "$0")" || exit 1
stub=$(mktemp -d "${TMPDIR:-/tmp}/sdp-selftest.XXXXXX")
out=$stub/out
trap 'rm -rf "$stub"' EXIT
printf '#!/bin/sh\ntail -f /dev/null\n' >"$stub/fuzzel"
chmod +x "$stub/fuzzel"
sessions() { grep -lz '^XDG_DATA_DIRS=/tmp/settings-dark-paths\.' /proc/[0-9]*/environ 2>/dev/null | wc -l; }
before=$(sessions)
started=$SECONDS
PATH=$stub:$PATH timeout -k 5 150 "$repo/tests/gate-settings-dark-paths.sh" mouse-xp mouse-construct >"$out" 2>&1
rc=$?
took=$((SECONDS - started))
for _ in $(seq 20); do
    [ "$(sessions)" -gt "$before" ] || break
    timeout 0.25 tail -f /dev/null
done
after=$(sessions)
status=0
if [ "$rc" = 124 ] || [ "$rc" = 137 ]; then
    echo "FAIL: the step did not end after a failed launcher cell (killed at ${took} s)"
    status=1
elif [ "$rc" != 1 ] || ! grep -q '^FAIL: construct: the launcher row Dark theme is not drawn after 40 s' "$out"; then
    echo "FAIL: the step ended with $rc, want 1 and the FAIL line of the construct cell: $(tail -n 3 "$out")"
    status=1
fi
if [ "$after" -gt "$before" ]; then
    echo "FAIL: persona sessions grew from $before to $after after the failed cell"
    status=1
fi
[ "$status" != 0 ] || echo "ok: a failed launcher cell ends the step in ${took} s, sessions $before -> $after"
started=$SECONDS
PERSONA_EXTRA_ROWS=1 timeout -k 5 200 "$repo/tests/gate-settings-dark-paths.sh" mouse-tiling >"$out" 2>&1
rc=$?
took=$((SECONDS - started))
if [ "$rc" != 0 ] || ! grep -q '^ok: tiling: two clicks' "$out"; then
    echo "FAIL: with one more row in the launcher the cell ended with $rc, want 0 and its ok line: $(tail -n 3 "$out")"
    status=1
else
    echo "ok: the cell finds the launcher rows where the list puts them, one row more, in ${took} s"
fi
exit $status
