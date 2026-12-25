#!/bin/bash
# Self-test of tests/cells-for.sh: in a temp git repo with a stub
# merge-gate.sh, a change to a plugin picks the cells that name its binary,
# a change to a gate script or a lib it sources picks its cells, a change
# to the core picks the fixed five and one smoke cell per look, a change to the
# harness picks every cell, and a docs-only change picks the fixed five.
#
# Usage: tests/cells-for-selftest.sh
# shellcheck disable=SC2016 # the stub scripts hold a literal $0
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
fails=0
fail() { echo "FAIL: $*"; fails=1; }

[ -x "$repo/tests/cells-for.sh" ] || { echo "FAIL: tests/cells-for.sh is missing"; exit 1; }

g=(git -c user.name=t -c user.email=t@example.org -c commit.gpgsign=false)
cd "$work" || exit 1
git init -q -b main . || exit 1
mkdir -p tests tools plugins/chora-notify plugins/chora-xp services/voice crates/chora crates/chora-kit crates/chora-scene docs
cp "$repo/tests/cells-for.sh" "$repo/tests/trunk" tests/
cat >tests/merge-gate.sh <<'STUB'
#!/bin/bash
[ "${1:-}" = --commands ] || exit 2
cat <<'STEPS'
red-first|tests/merge-gate.sh --red-first-check
identity|tests/merge-gate.sh --identity-check
pre-commit|pre-commit run
gate-lib|tests/gate-lib-selftest.sh
build|cargo build
test|cargo test
clippy|cargo clippy
ci-check|tests/ci-a.sh
xp|tests/xp.sh target/debug
hud|BIN=x tests/gate-hud.sh
chat|BIN=x tests/gate-chat.sh
new|tests/gate-x.sh
docs|mkdocs build --strict
demo|BIN=x tests/gate-demo.sh
playbook|BIN=x tests/gate-playbook.sh
package-deps|tests/gate-package-deps.sh
package-lists|tests/gate-package-lists.sh
e2e-1|tests/e2e-sequence.sh --shard 1/2
e2e-2|tests/e2e-sequence.sh --shard 2/2
xp-paperclip|BIN=x tests/gate-xp-paperclip.sh
tiling-empty|BIN=x tests/gate-tiling-empty-output.sh
mc-scale|BIN=x tests/gate-mc-scale.sh
walk|BIN=x tests/gate-construct-walk.sh
STEPS
STUB
chmod +x tests/merge-gate.sh tests/cells-for.sh
echo '. "$(dirname "$0")/hud-lib.sh"' >tests/gate-hud.sh
printf 'chora-voice --x\nimport chatlib\n' >tests/gate-chat.sh
echo 'x = 1' >tests/chatlib.py
echo 'chora-notify prints' >tests/xp.sh
echo 'x' >tests/hud-lib.sh
echo 'a' >tests/ci-a.sh
echo 'a' >tests/gate-lib-selftest.sh
echo a >plugins/chora-notify/a.rs
echo a >plugins/chora-xp/a.rs
echo a >services/voice/a.rs
echo a >crates/chora/a.rs
echo a >crates/chora-kit/a.rs
echo a >crates/chora-scene/a.rs
echo a >Cargo.toml
echo a >Cargo.lock
echo a >tools/land.sh
echo a >tools/trunk-watch.sh
echo a >docs/a.md
mkdir -p demo dist .github
echo a >demo/a.py
echo a >dist/a.toml
echo a >.github/a.yaml
echo a >tests/gate-demo.sh
echo a >tests/gate-playbook.sh
echo a >tests/gate-package-deps.sh
echo a >tests/gate-package-lists.sh
echo a >tests/e2e-sequence.sh
"${g[@]}" add -A && "${g[@]}" commit -qm base || exit 1

fixed=pre-commit,ci-check,build,test,clippy
case_() {
    local name=$1 file=$2 want=$3 got
    git checkout -q -B work main
    echo '# change' >>"$file"
    "${g[@]}" commit -qam "$name"
    got=$(tests/cells-for.sh --base main | tr ',' '\n' | sort | paste -sd,)
    want=$(tr ',' '\n' <<<"$want" | sort | paste -sd,)
    [ "$got" = "$want" ] || fail "$name: got $got, want $want"
}
case_ "notify picks xp" plugins/chora-notify/a.rs "$fixed,xp"
case_ "hud script picks hud" tests/gate-hud.sh "$fixed,hud"
case_ "hud lib picks hud" tests/hud-lib.sh "$fixed,hud"
case_ "an imported module picks chat" tests/chatlib.py "$fixed,chat"
case_ "voice picks chat" services/voice/a.rs "$fixed,chat"
case_ "xp plugin picks nothing extra" plugins/chora-xp/a.rs "$fixed"
case_ "docs picks the docs step" docs/a.md "$fixed,docs"
case_ "demo picks the demo steps" demo/a.py "$fixed,demo,playbook"
case_ "dist picks the package and e2e steps" dist/a.toml "$fixed,package-deps,package-lists,e2e-1,e2e-2"
case_ "the CI files pick the package and e2e steps" .github/a.yaml "$fixed,package-deps,package-lists,e2e-1,e2e-2"
all=$(tests/merge-gate.sh --commands | cut -d'|' -f1 | paste -sd,)
case_ "core picks the fast cells and the smoke cells (land-fast)" crates/chora/a.rs "$fixed,xp-paperclip,tiling-empty,mc-scale,walk"

smoke=xp-paperclip,tiling-empty,mc-scale,walk
case_ "chora-kit picks the fast cells and one smoke cell per look" crates/chora-kit/a.rs "$fixed,$smoke"
case_ "chora-scene picks the fast cells and the smoke cells" crates/chora-scene/a.rs "$fixed,$smoke"
case_ "the root Cargo.toml picks the fast cells and the smoke cells" Cargo.toml "$fixed,$smoke"
case_ "the Cargo.lock picks the fast cells and the smoke cells" Cargo.lock "$fixed,$smoke"
git checkout -q -B work main
echo '# change' >>crates/chora/a.rs
echo '# change' >>plugins/chora-notify/a.rs
"${g[@]}" commit -qam "core and a plugin"
got=$(tests/cells-for.sh --base main | tr ',' '\n' | sort | paste -sd,)
want=$(tr ',' '\n' <<<"$fixed,$smoke,xp" | sort | paste -sd,)
[ "$got" = "$want" ] || fail "core and a plugin: got $got, want $want"
core_count=$(tests/cells-for.sh --base main --head HEAD | tr ',' '\n' | grep -c .)
[ "$core_count" -le 15 ] || fail "a core diff picks $core_count cells, at most 15"
case_ "tools/land.sh picks every cell" tools/land.sh "$all"
case_ "tools/trunk-watch.sh picks every cell" tools/trunk-watch.sh "$all"
case_ "tests/cells-for.sh picks every cell" tests/cells-for.sh "$all"
case_ "tests/gate-lib-selftest.sh picks every cell" tests/gate-lib-selftest.sh "$all"

case_ "merge-gate picks every cell (land-fast)" tests/merge-gate.sh "$all"
git checkout -q -B work main
echo 'x' >tests/gate-x.sh
got=$(tests/cells-for.sh --base main | tr ',' '\n' | sort | paste -sd,)
want=$(tr ',' '\n' <<<"$fixed,new" | sort | paste -sd,)
[ "$got" = "$want" ] || fail "untracked gate script: got $got, want $want"
rm -f tests/gate-x.sh

[ "$fails" = 0 ] && echo "cells-for-selftest: ok"
exit "$fails"
