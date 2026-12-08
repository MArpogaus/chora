#!/bin/bash
# Self-test of tests/trunk: the name of the trunk branch is one line in that
# file and no other script spells it out (tools/land.sh, tools/trunk-watch.sh,
# tests/merge-gate.sh, tests/cells-for.sh, tests/red-first.sh read it).
#
# Usage: tests/trunk-selftest.sh
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
failures=0
check() {
    if [ "$2" = "$3" ]; then
        echo "ok: $1"
    else
        echo "FAIL: $1: got '$2', want '$3'"
        failures=$((failures + 1))
    fi
}

file=$repo/tests/trunk
check "tests/trunk exists" "$([ -f "$file" ] && echo yes)" yes
check "tests/trunk is one line" "$(wc -l <"$file" 2>/dev/null)" 1
name=$(head -n 1 "$file" 2>/dev/null)
check "tests/trunk names a branch" "$(grep -cE '^[A-Za-z0-9._/-]+$' <<<"$name")" 1
check "tests/trunk is the session branch" "$name" claude/autonomous-dev-session-3w-i33pg7

for script in tools/land.sh tools/trunk-watch.sh tests/merge-gate.sh tests/cells-for.sh tests/red-first.sh tests/merge-gate-selftest.sh; do
    check "$script does not spell the trunk out" "$(grep -c "autonomous-dev-session" "$repo/$script")" 0
done
check "tests/cells-all.txt does not spell the trunk out" "$(grep -c "autonomous-dev-session" "$repo/tests/cells-all.txt")" 0

for script in tools/land.sh tools/trunk-watch.sh tests/merge-gate.sh tests/cells-for.sh tests/red-first.sh; do
    check "$script reads tests/trunk" "$(grep -q 'tests/trunk' "$repo/$script" && echo yes)" yes
done

[ "$failures" = 0 ] || {
    echo "FAIL: $failures checks of trunk-selftest"
    exit 1
}
echo "ok: trunk-selftest"
