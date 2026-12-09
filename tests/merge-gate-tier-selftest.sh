#!/bin/bash
# Self-test of the tiers of tests/merge-gate.sh: `--tier fast` runs the fast
# tier (red-first, identity, ratchets, gate-lib, ci-check, build, test, clippy,
# 2d-guard, package-deps, package-lists), `--areas REF` runs the cells that
# tests/cells-for.sh picks for the paths changed since REF (the one map of
# area cells: there is no second table), `--cells LIST` adds named steps, and
# they run as a union. `--list` with any of them prints the steps that would
# run, in gate order. MERGE_GATE_CELLS_FOR names a script that stands in for
# tests/cells-for.sh.
#
# Usage: tests/merge-gate-tier-selftest.sh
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
plan() {
    MERGE_GATE_CELLS_FOR="$work/cells-for" "$gate" --list "$@" 2>/dev/null | paste -sd, -
}
has() { case ",$1," in *",$2,"*) echo yes ;; *) echo no ;; esac; }

fast=red-first,identity,ratchets,gate-lib,ci-check,build,test,clippy,2d-guard,package-deps,package-lists
check "--tier fast lists the fast tier in gate order" "$(plan --tier fast)" "$fast"
"$gate" --tier nosuch >/dev/null 2>&1
check "--tier with an unknown tier is a usage error" "$?" 2
"$gate" --tier fast --only build >/dev/null 2>&1
check "--tier and --only exclude each other" "$?" 2
"$gate" --areas origin/nosuch-ref >/dev/null 2>&1
check "--areas with a ref that does not exist is an error" "$?" 2

before_build=$("$gate" --commands | awk -F'|' '$1 == "build" { built = 1 } !built && index($0, "target/debug") { print $1 }' | paste -sd' ' -)
check "the build step runs before every cell that needs a binary" "$before_build" ""
check "land.sh and trunk-watch.sh never pass --allow-skip, so a tool below its minimum fails" \
    "$(grep -c -- '--allow-skip' "$repo/tools/land.sh" "$repo/tools/trunk-watch.sh" | paste -sd' ' -)" "$repo/tools/land.sh:0 $repo/tools/trunk-watch.sh:0"

all=$("$gate" --list | grep -v '^known-red-' | paste -sd, -)
cat >"$work/cells-for" <<'STUB'
#!/bin/bash
cat "$CELLS_OUT"
STUB
chmod +x "$work/cells-for"
export CELLS_OUT=$work/cells-out

echo "pre-commit,ci-check,build,test,clippy,xp,acts-xp" >"$CELLS_OUT"
p=$(plan --areas origin/x)
check "areas: the cells of cells-for.sh run" "$(has "$p" xp)$(has "$p" acts-xp)" yesyes
check "areas: a cell it does not name stays out" "$(has "$p" mc-paths)" no
check "areas: the fast tier stays out without --tier" "$(has "$p" red-first)" no
p=$(plan --areas origin/x --tier fast)
check "areas and tier: the union holds build and xp" "$(has "$p" build)$(has "$p" xp)" yesyes
check "areas and tier: the union keeps gate order" "${p%%,*}" red-first
p=$(plan --tier fast --cells xp,mc-paths)
check "--cells adds the named steps to the tier" "$(has "$p" xp)$(has "$p" mc-paths)$(has "$p" build)" yesyesyes
check "--cells alone runs only those steps" "$(plan --cells xp,hud)" "xp,hud"
echo "xp,known-red-playbook" >"$CELLS_OUT"
p=$(plan --areas origin/x)
check "areas: a known-red step that cells-for.sh names does not run" "$(has "$p" xp)$(has "$p" known-red-playbook)" yesno
p=$(plan --areas origin/x --tier fast)
check "areas and tier: a known-red step stays out too" "$(has "$p" known-red-playbook)" no
check "--cells names a known-red step: it runs" "$(has "$(plan --cells xp,known-red-playbook)" known-red-playbook)" yes
echo "pre-commit,ci-check,build,test,clippy,xp,acts-xp" >"$CELLS_OUT"
check "--cells with --only is a usage error" "$("$gate" --cells xp --only build >/dev/null 2>&1; echo $?)" 2

printf '%s\n' "$all" | tr ',' '\n' | paste -sd, - >"$CELLS_OUT"
check "areas: every cell picked is the full gate" "$(plan --areas origin/x)" "$all"
: >"$CELLS_OUT"
check "areas: no cell picked runs no step" "$(plan --areas origin/x)" ""

check "one map: tests/areas.py is gone" "$(test -e "$repo/tests/areas.py" && echo there)" ""
check "one map: tests/areas.toml is gone" "$(test -e "$repo/tests/areas.toml" && echo there)" ""
check "one map: the gate does not name areas.py" "$(grep -c 'areas\.py' "$gate")" 0

printf 'build|touch %s/built\nxp|touch %s/xp\nmc-paths|touch %s/mc\nhud|touch %s/hud\n' "$work" "$work" "$work" "$work" >"$work/steps"
echo "build,xp" >"$CELLS_OUT"
env -u CHORA_GATE_LOCK_HELD MERGE_GATE_NESTED=1 CHORA_GATE_LOCK="$work/gate.lock" MERGE_GATE_STEPS="$work/steps" \
    MERGE_GATE_RUNS="$work/runs" MERGE_GATE_CELLS_FOR="$work/cells-for" \
    "$gate" --tier fast --areas origin/x >"$work/out" 2>&1
check "a run with --tier fast --areas exits 0" "$?" 0
check "a run starts the fast step" "$(test -e "$work/built" && echo yes)" yes
check "a run starts the step of the area" "$(test -e "$work/xp" && echo yes)" yes
check "a run leaves the other area out" "$(test -e "$work/mc" && echo ran)" ""
check "a tier run says it is partial" "$(grep -c 'partial run' "$work/out")" 1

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
    echo "FAIL: $failures checks of merge-gate-tier-selftest"
    exit 1
}
echo "ok: merge-gate-tier-selftest"
