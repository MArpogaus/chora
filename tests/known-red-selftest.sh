#!/bin/bash
# Self-test of the known-red entries of tests/known-red.txt, lines
# `step|FAIL text|finding id|date`. `fail` of tests/gate-lib.sh prints
# `KNOWN-RED: <text>` and returns for a text that is listed for the step in
# CHORA_GATE_STEP; any other text still ends the cell with FAIL. The merge gate
# fails a step that ends without the KNOWN-RED line of an entry for it ("remove
# the entry"), also --keep-going. tests/known-red.txt itself is empty at
# the start and holds at most 3 entries (tools/land.sh refuses more).
#
# Usage: tests/known-red-selftest.sh
# shellcheck disable=SC2016 # the inner shell expands its own arguments
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
gate=$repo/tests/merge-gate.sh
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0
check() {
    if [ "$2" = "$3" ]; then
        echo "ok: $1"
    else
        echo "FAIL: $1: got '$2', want '$3'"
        failures=$((failures + 1))
    fi
}

printf '# step|FAIL text|finding id|date\ncellA|the bar is wrong|ti-1|2026-12-08T10:00Z\n' >"$work/known"
run_fail() {
    env CHORA_GATE_STEP="$1" CHORA_KNOWN_RED="$work/known" bash -c '. "$1/tests/gate-lib.sh"; fail "$2"; echo after' _ "$repo" "$3" >"$work/out" 2>&1
    rc=$?
}
run_fail cellA x "the bar is wrong"
check "fail on a listed text returns" "$rc" 0
check "fail on a listed text says KNOWN-RED" "$(grep -c '^KNOWN-RED: the bar is wrong$' "$work/out")" 1
check "fail on a listed text lets the cell go on" "$(grep -c '^after$' "$work/out")" 1
run_fail cellA x "the bar is right"
check "fail on another text exits 1" "$rc" 1
check "fail on another text says FAIL" "$(grep -c '^FAIL: the bar is right$' "$work/out")" 1
check "fail on another text does not go on" "$(grep -c '^after$' "$work/out")" 0
run_fail cellB x "the bar is wrong"
check "fail of another step exits 1" "$rc" 1
env -u CHORA_GATE_STEP CHORA_KNOWN_RED="$work/known" bash -c '. "$1/tests/gate-lib.sh"; fail "the bar is wrong"' _ "$repo" >"$work/out" 2>&1
check "fail outside a gate step exits 1 whatever is listed" "$?" 1

run_gate() {
    rm -f "$work/runs"/*/*.log 2>/dev/null
    env -u CHORA_GATE_LOCK_HELD MERGE_GATE_NESTED=1 CHORA_GATE_LOCK="$work/gate.lock" MERGE_GATE_STEPS="$work/steps" \
        MERGE_GATE_RUNS="$work/runs" CHORA_KNOWN_RED="$work/known" "$gate" "$@" >"$work/out" 2>&1
    rc=$?
}
printf 'cellA|echo "KNOWN-RED: the bar is wrong"\ncellC|true\n' >"$work/steps"
run_gate
check "a listed text that fired: the gate is green" "$rc" 0
check "a listed text that fired: the step is PASS" "$(grep -c '^cellA *PASS' "$work/out")" 1
printf 'cellA|true\ncellC|true\n' >"$work/steps"
run_gate
check "a listed text that did not fire: the gate is red" "$rc" 1
check "a listed text that did not fire: the step is FAIL" "$(grep -c '^cellA *FAIL' "$work/out")" 1
check "a listed text that did not fire: it says remove the entry" "$(grep -c 'remove the entry' "$work/out")" 1
run_gate --keep-going
check "--keep-going: the unfired entry is red too" "$(grep -c '^red steps: cellA$' "$work/out")" 1
run_gate --only cellC
check "a step with no entry is not touched" "$rc" 0

check "tests/known-red.txt exists" "$([ -f "$repo/tests/known-red.txt" ] && echo yes)" yes
check "tests/known-red.txt starts without entries" "$(grep -cvE '^(#|$)' "$repo/tests/known-red.txt" 2>/dev/null)" 0

[ "$failures" = 0 ] || {
    echo "FAIL: $failures checks of known-red-selftest"
    exit 1
}
echo "ok: known-red-selftest"
