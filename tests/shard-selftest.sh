#!/bin/bash
# Self-test of the sharding of the merge gate: the union of the cells over
# all steps is the list of tests/cells-all.txt (so no cell was lost when a
# long step was cut into shards), no cell runs in two steps, the shards of
# tests/e2e-sequence.sh together hold each command of the e2e job once, and
# `--only OLD` runs every shard of an `alias:OLD|A,B` line. Each step of the
# merge gate is in the table of .github/workflows/gates.yaml or in one of its
# lines `not here:`.
#
# Regenerate the list after a cell is added or removed on purpose:
#   tests/cells-all.sh >tests/cells-all.txt
#
# Usage: tests/shard-selftest.sh
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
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

"$repo/tests/cells-all.sh" >"$work/now.txt"
check "the union of the cells equals tests/cells-all.txt" \
    "$(diff "$repo/tests/cells-all.txt" "$work/now.txt" | head -n 10)" ""
check "no cell runs in two steps" "$("$repo/tests/cells-all.sh" --dup)" ""

total=$("$repo/tests/e2e-sequence.sh" --list | wc -l)
shards=$("$repo/tests/merge-gate.sh" --commands | grep -c '^e2e-[0-9]*|')
[ "$shards" -ge 2 ] || shards=1
got=$(for k in $(seq "$shards"); do "$repo/tests/e2e-sequence.sh" --shard "$k/$shards" --list; done | sort | uniq -c | awk '{print $1}' | sort -u | tr '\n' ' ')
check "the shards of e2e hold each of the $total commands once" "$got" "1 "
check "e2e is cut into shards" "$([ "$shards" -ge 2 ] && echo yes || echo no)" yes

alias_lines=$(sed -n '/^default_steps/,/^STEPS$/p' "$repo/tests/merge-gate.sh" | grep '^alias:')
check "default steps carry an alias for e2e" "$(grep -c '^alias:e2e|' <<<"$alias_lines")" 1
names=$("$repo/tests/merge-gate.sh" --list)
bad=""
while IFS='|' read -r old list; do
    [ -n "$old" ] || continue
    old=${old#alias:}
    for s in ${list//,/ }; do grep -qx "$s" <<<"$names" || bad="$bad $old:$s"; done
done <<<"$alias_lines"
check "every shard of an alias is a step" "$bad" ""

gates=$repo/.github/workflows/gates.yaml
in_ci=$(sed -n 's/^ *steps: //p; s/^# not here: \([^(]*\) (.*/\1/p' "$gates" | tr -s ', ' '\n' | grep . | sort)
check "gates.yaml runs each step once or says why not" \
    "$(diff <(sort <<<"$names") - <<<"$in_ci" | grep '^[<>]' | tr '\n' ' ')" ""

mkdir "$work/bin"
cat >"$work/bin/git" <<'FAKE'
#!/bin/bash
[ "$1" != -C ] || shift 2
case $1 in
rev-parse)
    case $* in
    *--is-shallow-repository*) echo false ;;
    *refs/heads/*) exit 1 ;;
    esac
    ;;
esac
exit 0
FAKE
chmod +x "$work/bin/git"
printf 'one-a|touch %s/a\none-b|touch %s/b\nother|touch %s/c\nalias:one|one-a,one-b\n' "$work" "$work" "$work" >"$work/steps"
run_only() {
    rm -f "$work/a" "$work/b" "$work/c"
    env -u CHORA_GATE_LOCK_HELD MERGE_GATE_NESTED=1 CHORA_GATE_LOCK="$work/gate.lock" \
        PATH="$work/bin:$PATH" MERGE_GATE_STEPS="$work/steps" MERGE_GATE_RUNS="$work/runs" \
        "$repo/tests/merge-gate.sh" "$@" >"$work/out" 2>&1
    rc=$?
    echo "rc=$rc $(for f in a b c; do [ ! -e "$work/$f" ] || printf %s "$f"; done)"
}
check "--only one runs both shards" "$(run_only --only one)" "rc=0 ab"
check "--only one-a runs the one shard" "$(run_only --only one-a)" "rc=0 a"
check "--only one,other runs the alias and the step" "$(run_only --only one,other)" "rc=0 abc"
check "the alias is no step in --list" \
    "$(MERGE_GATE_STEPS="$work/steps" "$repo/tests/merge-gate.sh" --list | tr '\n' ' ')" "one-a one-b other "
check "an unknown step is still refused" "$(run_only --only nothing | cut -d' ' -f1)" "rc=2"

if [ "$failures" != 0 ]; then
    echo "FAIL: $failures checks of shard-selftest"
    exit 1
fi
echo "ok: shard-selftest"
