#!/bin/bash
# Self-test of `--keep-going` of tests/merge-gate.sh: a red step does not
# stop the steps after it, a red build does, and the run names every red step.
#
# Usage: tests/merge-gate-keep-going-selftest.sh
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
before_build=$("$gate" --commands | awk -F'|' '$1 == "build" { built = 1 } !built && index($0, "target/debug") { print $1 }' | paste -sd' ' -)
check "the build step runs before every cell that needs a binary" "$before_build" ""

run_fake() {
    rm -f "$work/ran-"*
    env -u CHORA_GATE_LOCK_HELD MERGE_GATE_NESTED=1 CHORA_GATE_LOCK="$work/gate.lock" MERGE_GATE_STEPS="$work/steps" \
        MERGE_GATE_RUNS="$work/runs" "$gate" "$@" >"$work/out" 2>&1
    rc=$?
}
printf 'one|touch %s/ran-one\ntwo|exit 1\nthree|touch %s/ran-three\nfour|echo "FAIL: x"\n' "$work" "$work" >"$work/steps"
run_fake
check "without --keep-going the first red step stops the gate" "$(test -e "$work/ran-three" && echo ran)" ""
run_fake --keep-going
check "--keep-going: a red step does not stop the steps after it" "$(test -e "$work/ran-three" && echo ran)" ran
check "--keep-going: the run exits 1" "$rc" 1
check "--keep-going: the run names every red step" "$(grep -c '^red steps: two four$' "$work/out")" 1
printf 'one|true\nbuild|exit 1\nthree|touch %s/ran-three\n' "$work" >"$work/steps"
run_fake --keep-going
check "--keep-going: a red build stops the gate (no binary, no cells)" "$(test -e "$work/ran-three" && echo ran)" ""
check "--keep-going: a red build exits 1" "$rc" 1
printf 'one|true\ntwo|true\n' >"$work/steps"
run_fake --keep-going
check "--keep-going: a green run exits 0" "$rc" 0
run_fake --keep-going --push session
check "--keep-going and --push exclude each other" "$rc" 2

[ "$failures" = 0 ] || {
    echo "FAIL: $failures checks of merge-gate-keep-going-selftest"
    exit 1
}
echo "ok: merge-gate-keep-going-selftest"
