#!/bin/bash
# Self-test of the tiers of tests/merge-gate.sh: `--tier fast` runs the fast
# tier (red-first, identity, ratchets, gate-lib, ci-check, build, test, clippy,
# 2d-guard, package-deps, package-lists), `--areas REF` runs the steps that
# tests/areas.toml maps to the paths changed since REF (a core or harness path
# maps to the full gate, a path no rule names too), and both together run the
# union. `--list` with either prints the steps that would run, in gate order.
# MERGE_GATE_AREAS_FILES names a file of changed paths instead of the git diff.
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
    MERGE_GATE_AREAS_FILES="$work/changed" "$gate" --list "$@" 2>/dev/null | paste -sd, -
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

all=$("$gate" --list | grep -v '^known-red-' | paste -sd, -)

printf 'plugins/chora-xp/src/lib.rs\n' >"$work/changed"
p=$(plan --areas origin/x)
check "areas: a change in chora-xp picks the xp step" "$(has "$p" xp)" yes
check "areas: a change in chora-xp picks acts-xp" "$(has "$p" acts-xp)" yes
check "areas: a change in chora-xp leaves out mc-paths" "$(has "$p" mc-paths)" no
check "areas: a change in chora-xp leaves out the fast tier" "$(has "$p" build)" no
p=$(plan --areas origin/x --tier fast)
check "areas and tier: the union holds build and xp" "$(has "$p" build)$(has "$p" xp)" yesyes
check "areas and tier: the union keeps gate order" "${p%%,*}" red-first

printf 'plugins/chora-mc/src/lib.rs\nplugins/chora-xp/src/lib.rs\n' >"$work/changed"
p=$(plan --areas origin/x)
check "areas: two areas give the union" "$(has "$p" mc-paths)$(has "$p" xp-faces)" yesyes

printf 'crates/chora/src/lib.rs\n' >"$work/changed"
check "areas: a core path maps to the full gate" "$(plan --areas origin/x)" "$all"
printf 'Cargo.lock\n' >"$work/changed"
check "areas: Cargo.lock maps to the full gate" "$(plan --areas origin/x)" "$all"
printf 'tests/gate-lib.sh\n' >"$work/changed"
check "areas: the gate library maps to the full gate" "$(plan --areas origin/x)" "$all"
printf 'no/such/dir/file.rs\n' >"$work/changed"
check "areas: a path no rule names maps to the full gate" "$(plan --areas origin/x)" "$all"

printf 'docs/index.md\n' >"$work/changed"
p=$(plan --areas origin/x)
check "areas: a docs change picks docs and pre-commit" "$p" "pre-commit,docs"

: >"$work/changed"
check "areas: no change picks no step" "$(plan --areas origin/x)" ""

printf 'tests/merge-gate.sh\ntools/land.sh\n' >"$work/changed"
p=$(plan --areas origin/x)
check "areas: the gate script picks gate-lib, not the full gate" "$(has "$p" gate-lib)$(has "$p" xp)" yesno

steps=$("$gate" --list | paste -sd' ' -)
aliases=$(sed -n 's/^alias:\([^|]*\)|.*/\1/p' "$gate" | paste -sd' ' -)
bad=""
while read -r s; do
    case " $steps $aliases " in *" $s "*) ;; *) bad+=" $s" ;; esac
done < <("$repo/tests/areas.py" --steps 2>/dev/null)
check "table: every step of tests/areas.toml is a step or alias of the gate" "$bad" ""
check "table: tests/areas.toml names at least 20 steps" "$([ "$("$repo/tests/areas.py" --steps 2>/dev/null | wc -l)" -ge 20 ] && echo yes)" yes
unmapped=$(git -C "$repo" ls-files | "$repo/tests/areas.py" --unmapped 2>&1 | paste -sd' ' -)
check "table: every tracked file is named by a rule" "$unmapped" ""

printf 'build|touch %s/built\nxp|touch %s/xp\nmc-paths|touch %s/mc\nhud|touch %s/hud\n' "$work" "$work" "$work" "$work" >"$work/steps"
printf 'plugins/chora-xp/src/lib.rs\n' >"$work/changed"
env -u CHORA_GATE_LOCK_HELD MERGE_GATE_NESTED=1 CHORA_GATE_LOCK="$work/gate.lock" MERGE_GATE_STEPS="$work/steps" \
    MERGE_GATE_RUNS="$work/runs" MERGE_GATE_AREAS_FILES="$work/changed" \
    "$gate" --tier fast --areas origin/x >"$work/out" 2>&1
check "a run with --tier fast --areas exits 0" "$?" 0
check "a run starts the fast step" "$(test -e "$work/built" && echo yes)" yes
check "a run starts the step of the area" "$(test -e "$work/xp" && echo yes)" yes
check "a run leaves the other area out" "$(test -e "$work/mc" && echo ran)" ""
check "a tier run says it is partial" "$(grep -c 'partial run' "$work/out")" 1

rules_of() { printf '%s\n' "$1" | "$repo/tests/areas.py" --rules 2>&1 | paste -sd' ' -; }
check "rules: a gate script is in the rule of tests and tools" "$(rules_of tests/gate-xp-run.sh)" "tests/gate-xp-run.sh: tests-and-tools"
check "rules: the gate script itself is the harness, not tests and tools" "$(rules_of tests/merge-gate.sh)" "tests/merge-gate.sh: harness"
check "rules: the gate library is the core" "$(rules_of tests/gate-lib.sh)" "tests/gate-lib.sh: core"
check "rules: tools/land.sh is the harness" "$(rules_of tools/land.sh)" "tools/land.sh: harness"
check "rules: a plugin path is the plugin rule" "$(rules_of plugins/chora-mc/src/lib.rs)" "plugins/chora-mc/src/lib.rs: mc"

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
