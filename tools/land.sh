#!/bin/bash
# Lands the lane on trunk: the one way to push a lane, trunk or the session log
# (design/merge-strategy.md, "New way"). No train, no batch, no force.
#
# 1. fetch trunk; merge it into the lane with the owner identity
#    (a conflict aborts the merge and stops: resolve it in the lane, run again);
# 2. run `tests/merge-gate.sh --tier fast --areas TRUNK`: the fast tier and the
#    steps of the areas the lane touched (tests/areas.toml);
# 3. green: fetch trunk once more; when it moved, merge it and run the fast tier
#    only (the areas passed on a near base), at most 3 retries in all;
# 4. push `HEAD:TRUNK` (fast-forward, never forced), then the lane branch itself.
# There is no lock: two lanes that land at once race on the push, and the one
# that loses merges the winner and reruns the fast tier.
#
# Usage: tools/land.sh [--dry-run] [--push-only] [--trunk BRANCH]
#   --dry-run     merge and run the gate, push nothing
#   --push-only   no gate and no trunk: merge origin/<this branch> and push the
#                 branch fast-forward (claude/session-log)
#   --trunk BRANCH  the trunk (default LAND_TRUNK or
#                 claude/autonomous-dev-session-3w-i33pg7)
#   LAND_REMOTE   the remote (default origin)
#   LAND_GATE     the gate script (default tests/merge-gate.sh; the self-test
#                 tests/land-selftest.sh stubs it)
# Exit status: 0 landed (or nothing to land, or a dry run that is green),
# 1 conflict, red gate, trunk that keeps moving or a refused push, 2 usage.
set -u

repo=$(git rev-parse --show-toplevel) || {
    echo "land: not in a git work tree" >&2
    exit 2
}
remote=${LAND_REMOTE:-origin}
trunk=${LAND_TRUNK:-claude/autonomous-dev-session-3w-i33pg7}
gate=${LAND_GATE:-$repo/tests/merge-gate.sh}
max_retries=3
dry_run=""
push_only=""

owner=(-c "user.name=Marcel Arpogaus" -c "user.email=38564291+MArpogaus@users.noreply.github.com")

usage() { sed -n '2,/^set -u/p' "$0" | sed '$d; s/^# \{0,1\}//'; }
say() { echo "land: $*"; }
die() {
    echo "land: $*" >&2
    exit 1
}
g() { git -C "$repo" "$@"; }

while [ $# -gt 0 ]; do
    case $1 in
    -h | --help)
        usage
        exit 0
        ;;
    --dry-run)
        dry_run=1
        shift
        ;;
    --push-only)
        push_only=1
        shift
        ;;
    --trunk)
        [ $# -ge 2 ] || {
            echo "land: --trunk needs a branch" >&2
            exit 2
        }
        trunk=$2
        shift 2
        ;;
    *)
        echo "land: unknown argument $1" >&2
        exit 2
        ;;
    esac
done

lane=$(g symbolic-ref -q --short HEAD) || die "HEAD is detached: check out the lane branch"
[ -z "$(g status --porcelain)" ] || die "the work tree has uncommitted changes: commit them first"

fetch() { g fetch -q "$remote" "$1" || die "cannot fetch $remote $1"; }

merge_in() {
    local ref=$1
    g merge-base --is-ancestor "$ref" HEAD && return 0
    say "merging $ref into $lane"
    if ! g "${owner[@]}" merge --no-edit "$ref" >/dev/null 2>&1; then
        g merge --abort >/dev/null 2>&1
        die "merge conflict with $ref: resolve it in the lane (git merge $ref), commit, run again"
    fi
}

push_ref() {
    local branch=$1
    if [ -n "$dry_run" ]; then
        say "dry-run: would push HEAD to $remote $branch"
        return 0
    fi
    g push -q "$remote" "HEAD:refs/heads/$branch" 2>&1
}

if [ -n "$push_only" ]; then
    attempt=0
    while :; do
        if g ls-remote --exit-code --heads "$remote" "$lane" >/dev/null 2>&1; then
            fetch "$lane"
            merge_in "$remote/$lane"
        fi
        if push_ref "$lane"; then
            say "pushed $lane"
            exit 0
        fi
        attempt=$((attempt + 1))
        [ "$attempt" -le "$max_retries" ] || die "push of $lane refused $attempt times"
        say "push of $lane refused: fetching and merging again"
    done
fi

[ "$lane" != "$trunk" ] || die "the lane is the trunk $trunk: land from a lane branch"

attempt=0
first=1
while :; do
    fetch "$trunk"
    merge_in "$remote/$trunk"
    if [ "$(g rev-parse HEAD)" = "$(g rev-parse "$remote/$trunk")" ]; then
        say "nothing to land: $lane is at $remote/$trunk"
        exit 0
    fi
    if [ -n "$first" ]; then
        say "gate: fast tier and the areas of $lane"
        "$gate" --tier fast --areas "$remote/$trunk" --base "$remote/$trunk" || die "the gate is red: nothing is pushed"
        first=""
    else
        say "gate: fast tier (trunk moved)"
        "$gate" --tier fast --base "$remote/$trunk" || die "the gate is red: nothing is pushed"
    fi
    fetch "$trunk"
    if ! g merge-base --is-ancestor "$remote/$trunk" HEAD; then
        attempt=$((attempt + 1))
        [ "$attempt" -le "$max_retries" ] || die "trunk keeps moving: $attempt retries, nothing is pushed; run again"
        say "trunk moved during the gate: merging again (retry $attempt of $max_retries)"
        continue
    fi
    if [ -n "$dry_run" ]; then
        say "dry-run: would push HEAD to $remote $trunk"
        exit 0
    fi
    if push_ref "$trunk"; then
        say "landed $(g rev-parse --short HEAD) on $trunk"
        push_ref "$lane" || say "WARNING: the lane branch $lane was not pushed (not a fast-forward): trunk has the work"
        exit 0
    fi
    attempt=$((attempt + 1))
    [ "$attempt" -le "$max_retries" ] || die "trunk keeps moving: the push was refused $attempt times; run again"
    say "push refused, trunk moved: merging again (retry $attempt of $max_retries)"
done
