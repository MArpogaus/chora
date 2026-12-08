#!/bin/bash
# Self-test of tools/land.sh: a bare repository is the remote, a clone is the
# lane and a second clone moves trunk. LAND_GATE names a stub that stands in
# for tests/merge-gate.sh and logs its arguments, so no build runs.
#
# Usage: tests/land-selftest.sh
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
land=$repo/tools/land.sh
work=$(mktemp -d)
export GIT_CONFIG_GLOBAL=/dev/null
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

owner_name="Marcel Arpogaus"
owner_email="38564291+MArpogaus@users.noreply.github.com"
trunk="trunk-branch"
git_as() {
    git -c user.name=Hook -c user.email=hook@example.org -c commit.gpgsign=false "$@"
}

cat >"$work/gate" <<'STUB'
#!/bin/bash
echo "$*" >>"$STUB_LOG"
runs=$(wc -l <"$STUB_LOG")
case ",${STUB_MOVE_ON:-}," in
*",$runs,"* | *",all,"*)
    git -C "$STUB_OTHER" -c user.name=Hook -c user.email=hook@example.org commit -q --allow-empty -m "trunk moves $runs"
    git -C "$STUB_OTHER" push -q origin HEAD:trunk-branch
    ;;
esac
exit "${STUB_RC:-0}"
STUB
chmod +x "$work/gate"

fresh() {
    rm -rf "$work/remote.git" "$work/lane" "$work/other" "$work/log"
    git init -q --bare -b "$trunk" "$work/remote.git"
    git_as clone -q "$work/remote.git" "$work/seed" 2>/dev/null
    (
        cd "$work/seed" || exit 1
        git_as checkout -q -b "$trunk"
        echo base >file
        mkdir tests
        echo "$trunk" >tests/trunk
        git_as add file tests/trunk
        git_as commit -q -m "base"
        git_as push -q origin "$trunk"
    )
    rm -rf "$work/seed"
    git_as clone -q "$work/remote.git" "$work/lane" 2>/dev/null
    git_as clone -q "$work/remote.git" "$work/other" 2>/dev/null
    git -C "$work/lane" checkout -q -b lane
    echo lane >"$work/lane/lane.txt"
    git -C "$work/lane" add lane.txt
    git_as -C "$work/lane" commit -q -m "lane work"
    : >"$work/log"
}
other_commit() {
    echo "$1" >"$work/other/$1.txt"
    git -C "$work/other" add "$1.txt"
    git_as -C "$work/other" commit -q -m "other $1"
    git -C "$work/other" push -q origin "HEAD:$trunk"
}
run_land() {
    (
        cd "$work/lane" || exit 1
        env STUB_LOG="$work/log" STUB_OTHER="$work/other" LAND_GATE="$work/gate" \
            LAND_REMOTE=origin "$land" "$@"
    ) >"$work/out" 2>&1
    rc=$?
    remote_trunk=$(git --git-dir="$work/remote.git" rev-parse "$trunk")
    lane_head=$(git -C "$work/lane" rev-parse HEAD)
    gates=$(wc -l <"$work/log")
}

[ -x "$land" ] || { echo "FAIL: tools/land.sh is missing"; exit 1; }

fresh
run_land
check "a green lane lands: exit 0" "$rc" 0
check "a green lane lands: trunk is the lane head" "$remote_trunk" "$lane_head"
check "the first gate runs the fast tier and the areas of the lane" "$(head -n 1 "$work/log" | grep -c -- '--tier fast --areas origin/'"$trunk")" 1
check "the gate runs once" "$gates" 1
check "the lane branch is pushed too" "$(git --git-dir="$work/remote.git" rev-parse --verify -q refs/heads/lane)" "$lane_head"

fresh
other_commit one
run_land
check "trunk moved before: lands, exit 0" "$rc" 0
check "trunk moved before: trunk is the lane head" "$remote_trunk" "$lane_head"
check "trunk moved before: the lane holds the work of trunk" "$(git -C "$work/lane" show HEAD:one.txt 2>&1)" one
check "trunk moved before: the lane work is on trunk" "$(git --git-dir="$work/remote.git" show "$trunk:lane.txt")" lane
check "trunk moved before: the merge has the owner identity" \
    "$(git -C "$work/lane" log -1 --format='%an <%ae>|%cn <%ce>')" "$owner_name <$owner_email>|$owner_name <$owner_email>"
check "trunk moved before: the gate runs the areas once" "$(grep -c -- '--areas' "$work/log")" 1

fresh
STUB_MOVE_ON=1 run_land
check "trunk moves during the gate: lands, exit 0" "$rc" 0
check "trunk moves during the gate: trunk is the lane head" "$remote_trunk" "$lane_head"
check "trunk moves during the gate: the gate runs twice" "$gates" 2
check "trunk moves during the gate: the rerun is the fast tier only" "$(sed -n 2p "$work/log" | grep -c -- '--areas')" 0
check "trunk moves during the gate: the rerun is the fast tier" "$(sed -n 2p "$work/log" | grep -c -- '--tier fast')" 1
check "trunk moves during the gate: the move is on trunk" "$(git --git-dir="$work/remote.git" log --format=%s "$trunk" | grep -c 'trunk moves 1')" 1

fresh
before=$(git --git-dir="$work/remote.git" rev-parse "$trunk")
STUB_MOVE_ON=all run_land
check "trunk moves every time: exit 1" "$rc" 1
check "trunk moves every time: one run and three retries" "$gates" 4
check "trunk moves every time: the lane work is not on trunk" "$(git --git-dir="$work/remote.git" ls-tree "$trunk" | grep -c lane.txt)" 0
check "trunk moves every time: trunk only went forward" "$(git --git-dir="$work/remote.git" merge-base --is-ancestor "$before" "$trunk" && echo yes)" yes
check "trunk moves every time: it says so" "$(grep -c 'trunk keeps moving' "$work/out")" 1

fresh
before=$remote_trunk
STUB_RC=1 run_land
check "a red gate: exit 1" "$rc" 1
check "a red gate: nothing is pushed" "$(git --git-dir="$work/remote.git" ls-tree "$trunk" | grep -c lane.txt)" 0

fresh
echo dirty >>"$work/lane/lane.txt"
run_land
check "a dirty tree: exit 1" "$rc" 1
check "a dirty tree: no gate runs" "$gates" 0

fresh
echo clash >"$work/other/lane.txt"
git -C "$work/other" add lane.txt
git_as -C "$work/other" commit -q -m "other lane.txt"
git -C "$work/other" push -q origin "HEAD:$trunk"
run_land
check "a merge conflict: exit 1" "$rc" 1
check "a merge conflict: the merge is aborted" "$(test -e "$work/lane/.git/MERGE_HEAD" && echo open)" ""
check "a merge conflict: the tree is clean" "$(git -C "$work/lane" status --porcelain)" ""
check "a merge conflict: no gate runs" "$gates" 0
check "a merge conflict: trunk keeps the other work" "$(git --git-dir="$work/remote.git" show "$trunk:lane.txt")" clash

fresh
before=$(git --git-dir="$work/remote.git" rev-parse "$trunk")
run_land --dry-run
check "--dry-run: exit 0" "$rc" 0
check "--dry-run: the gate runs" "$gates" 1
check "--dry-run: nothing is pushed" "$(git --git-dir="$work/remote.git" rev-parse "$trunk")" "$before"
check "--dry-run: no lane branch is pushed" "$(git --git-dir="$work/remote.git" show-ref --heads lane | wc -l)" 0
check "--dry-run: it says it would push" "$(grep -c 'dry-run' "$work/out")" 1

fresh
git -C "$work/lane" reset -q --hard "origin/$trunk"
run_land
check "nothing to land: exit 0" "$rc" 0
check "nothing to land: no gate runs" "$gates" 0

fresh
git -C "$work/lane" checkout -q -b claude/session-log
git -C "$work/lane" push -q origin claude/session-log
git -C "$work/other" fetch -q origin claude/session-log
git -C "$work/other" checkout -q -b claude/session-log origin/claude/session-log
echo log >"$work/other/log.md"
git -C "$work/other" add log.md
git_as -C "$work/other" commit -q -m "log from other"
git -C "$work/other" push -q origin claude/session-log
echo mine >"$work/lane/mine.md"
git -C "$work/lane" add mine.md
git_as -C "$work/lane" commit -q -m "my log"
run_land --push-only
check "--push-only: exit 0" "$rc" 0
check "--push-only: no gate runs" "$gates" 0
check "--push-only: the branch holds both logs" "$(git --git-dir="$work/remote.git" ls-tree --name-only claude/session-log | grep -c '^\(log\|mine\).md$')" 2
check "--push-only: trunk is not touched" "$(git --git-dir="$work/remote.git" ls-tree "$trunk" | grep -c mine.md)" 0

check "the script never forces a push" "$(grep -cE 'push[^|]*(--force|-f |--force-with-lease|\+HEAD)' "$land")" 0
check "the script never skips a hook" "$(grep -c -- '--no-verify' "$land")" 0

[ "$failures" = 0 ] || {
    echo "FAIL: $failures checks of land-selftest"
    exit 1
}
echo "ok: land-selftest"
