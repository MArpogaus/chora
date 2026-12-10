#!/bin/bash
# The post-landing run of the merge strategy (design/merge-strategy.md, "New
# way", 3): the full gate on the newest trunk head that has not run yet, and
# the report of what turned red since the last green head. It pushes nothing
# and reverts nothing: the runner session decides (fix forward or a revert
# commit within 12 h).
#
# Without an argument: fetch trunk; when its head has not run and no run is in
# progress, start `tests/merge-gate.sh --keep-going` on it detached (a work tree
# of its own, one log per head), print the log path and return. A head that
# landed while a run was in progress is skipped when a newer one lands: the
# newest head only. Run it again, or from a loop, after each landing.
#   --report [SHA]  print the verdict of a head (default: the newest run):
#                   its red cells, `new red` against the run before it and
#                   `still red` since then, the `flaky` cells (red in the full
#                   run, green alone: the runner files a flakes row), the last
#                   green head and the landings in between (first parent)
#   --trunk BRANCH  the trunk (default TRUNK_WATCH_TRUNK or the branch in tests/trunk)
# State in TRUNK_WATCH_DIR (default ~/.cache/chora-trunk-watch): runs/SHA/gate.log,
# result (green or red), red, flaky; last-green; history; wt (the work tree).
#   TRUNK_WATCH_REMOTE  the remote (default origin)
#   TRUNK_WATCH_JOBS    cells run at once in the full gate (default 4: --jobs)
#   TRUNK_WATCH_GATE    the gate script (default tests/merge-gate.sh of the work
#                       tree; tests/trunk-watch-selftest.sh stubs it)
# A cell that is red in the full run runs once more alone; green alone is a flake.
# A new container has no last green of its own: it is the newest full green row
# of reports/gate-runs.tsv on the log branch, and a head whose tree has such a
# row has run already.
# Each full run is one line in gate-runs.tsv and its step seconds are lines in
# gate-steps.tsv of the log branch, one commit (tools/land.sh --record).
# Exit status: 0 (also for a red head: read the report), 2 a usage error.
set -u

self=$(readlink -f "$0")
repo=$(git rev-parse --show-toplevel) || {
    echo "trunk-watch: not in a git work tree" >&2
    exit 2
}
remote=${TRUNK_WATCH_REMOTE:-origin}
trunk=${TRUNK_WATCH_TRUNK:-$(head -n 1 "$repo/tests/trunk")}
state=${TRUNK_WATCH_DIR:-$HOME/.cache/chora-trunk-watch}
mode=start
target=""
inner=""

usage() { sed -n '2,/^set -u/p' "$0" | sed '$d; s/^# \{0,1\}//'; }
say() { echo "trunk-watch: $*"; }
g() { git -C "$repo" "$@"; }
log_branch=${LAND_LOG_BRANCH:-claude/session-log}

full_green_rows() {
    g fetch -q "$remote" "$log_branch" 2>/dev/null || true
    g show "$remote/$log_branch:reports/gate-runs.tsv" 2>/dev/null |
        awk -F'\t' '$5 == "full" && $7 == "green" {print $2 "\t" $3}'
}

recorded_green() {
    local tree
    tree=$(g rev-parse -q --verify "$1^{tree}" 2>/dev/null) || return 1
    full_green_rows | awk -F'\t' -v h="$1" -v t="$tree" '$1 == h || $2 == t {f = 1} END {exit !f}'
}

recorded_last_green() {
    local h
    full_green_rows | cut -f1 | tac | while read -r h; do
        if g cat-file -e "$h^{commit}" 2>/dev/null; then
            echo "$h"
            break
        fi
    done
}

while [ $# -gt 0 ]; do
    case $1 in
    -h | --help)
        usage
        exit 0
        ;;
    --report)
        mode=report
        shift
        case ${1:-} in "" | -*) ;; *)
            target=$1
            shift
            ;;
        esac
        ;;
    --run)
        mode=run
        inner=${2:?--run needs a sha}
        shift 2
        ;;
    --trunk)
        [ $# -ge 2 ] || {
            echo "trunk-watch: --trunk needs a branch" >&2
            exit 2
        }
        trunk=$2
        shift 2
        ;;
    *)
        echo "trunk-watch: unknown argument $1" >&2
        exit 2
        ;;
    esac
done

mkdir -p "$state/runs" && chmod 700 "$state" || exit 2

in_progress() {
    local d pid
    for d in "$state"/runs/*/; do
        [ -d "$d" ] && [ ! -s "${d}result" ] && [ -s "${d}pid" ] || continue
        pid=$(cat "${d}pid")
        if kill -0 "$pid" 2>/dev/null; then
            basename "$d"
            return 0
        fi
    done
    return 1
}

start() {
    local head dir busy
    g fetch -q "$remote" "$trunk" || {
        echo "trunk-watch: cannot fetch $remote $trunk" >&2
        exit 2
    }
    head=$(g rev-parse "$remote/$trunk")
    dir=$state/runs/$head
    if [ -s "$dir/result" ]; then
        say "$head already run: $(cat "$dir/result"); log $dir/gate.log"
        return 0
    fi
    if busy=$(in_progress); then
        if [ "$busy" = "$head" ]; then
            say "$head in progress; log $dir/gate.log"
        else
            say "the run of $busy is in progress; $head waits for the next call"
        fi
        return 0
    fi
    if recorded_green "$head"; then
        say "$head already run: green (gate-runs.tsv)"
        return 0
    fi
    rm -rf "$dir"
    mkdir -p "$dir"
    (cd "$repo" && setsid nohup "$self" --run "$head" >"$dir/runner.log" 2>&1 </dev/null &
        echo $! >"$dir/pid")
    say "started the full gate on $head; log $dir/gate.log"
}

work_tree() {
    local sha=$1
    if [ -e "$state/wt/.git" ]; then
        git -C "$state/wt" checkout -q -f --detach "$sha"
    else
        g worktree prune
        g worktree add -q -f --detach "$state/wt" "$sha"
    fi
}

run_inner() {
    local sha=$inner dir=$state/runs/$inner last base gate code step reds="" flaky="" kept="" verdict
    echo $$ >"$dir/pid"
    last=$(cat "$state/last-green" 2>/dev/null)
    [ -n "$last" ] || last=$(recorded_last_green)
    base=${last:-$(g rev-parse -q --verify "$sha~1" || echo "$sha")}
    echo "$base" >"$dir/base"
    work_tree "$sha" || {
        echo "cannot check out $sha in $state/wt" >"$dir/gate.log"
        echo red >"$dir/result"
        echo gate >"$dir/red"
        return 0
    }
    gate=${TRUNK_WATCH_GATE:-$state/wt/tests/merge-gate.sh}
    (cd "$state/wt" && "$gate" --keep-going --jobs "${TRUNK_WATCH_JOBS:-4}" --base "$base") >"$dir/gate.log" 2>&1
    code=$?
    if [ "$code" != 0 ]; then
        reds=$(grep -E '^[A-Za-z0-9._-]+ +FAIL ' "$dir/gate.log" | awk '{print $1}')
        [ -n "$reds" ] || reds=gate
        for step in $reds; do
            if [ "$step" != gate ] &&
                (cd "$state/wt" && "$gate" --only "$step" --base "$base") >"$dir/rerun-$step.log" 2>&1; then
                flaky+="$step "
            else
                kept+="$step "
            fi
        done
    fi
    : >"$dir/red"
    for step in $kept; do echo "$step" >>"$dir/red"; done
    : >"$dir/flaky"
    for step in $flaky; do echo "$step" >>"$dir/flaky"; done
    if [ -n "$kept" ]; then
        echo red >"$dir/result"
    else
        echo green >"$dir/result"
        echo "$sha" >"$state/last-green"
    fi
    echo "$sha $(cat "$dir/result")" >>"$state/history"
    verdict=$(cat "$dir/result")
    [ -z "$kept" ] || verdict="red:$(tr ' ' ',' <<<"${kept% }")"
    (cd "$repo" && LAND_REMOTE=$remote "$(dirname "$self")/land.sh" --record --head "$sha" --lane trunk-watch \
        --tier full --cells full --result "$verdict" --wall "$SECONDS" --steps "$dir/gate.log" --jobs "${TRUNK_WATCH_JOBS:-4}") \
        >>"$dir/runner.log" 2>&1
}

words() { tr '\n' ' ' <"$1" | sed 's/ *$//'; }

report() {
    local sha=$target dir result prev prev_red last new="" still="" r
    [ -n "$sha" ] || sha=$(tail -n 1 "$state/history" 2>/dev/null | cut -d' ' -f1)
    [ -n "$sha" ] || {
        say "no run yet"
        return 0
    }
    sha=$(g rev-parse -q --verify "$sha^{commit}" 2>/dev/null || echo "$sha")
    dir=$state/runs/$sha
    [ -d "$dir" ] || {
        say "$sha has not run"
        return 0
    }
    if [ ! -s "$dir/result" ]; then
        say "$sha running; log $dir/gate.log"
        return 0
    fi
    result=$(cat "$dir/result")
    say "$sha $result"
    last=$(cat "$state/last-green" 2>/dev/null)
    [ "$result" = green ] || echo "last green: ${last:-none}"
    prev=$(grep -n "^$sha " "$state/history" | head -n 1 | cut -d: -f1)
    prev_red=""
    if [ -n "$prev" ] && [ "$prev" -gt 1 ]; then
        prev=$(sed -n "$((prev - 1))p" "$state/history" | cut -d' ' -f1)
        [ ! -s "$state/runs/$prev/red" ] || prev_red=$(tr '\n' ' ' <"$state/runs/$prev/red")
    fi
    while read -r r; do
        case " $prev_red " in *" $r "*) still+="$r " ;; *) new+="$r " ;; esac
    done <"$dir/red"
    [ -z "$new" ] || echo "new red: ${new% }"
    [ -z "$still" ] || echo "still red: ${still% }"
    [ ! -s "$dir/flaky" ] || echo "flaky: $(words "$dir/flaky")"
    if [ "$result" = red ] && [ -n "$last" ]; then
        echo "landings since the last green head:"
        g log --first-parent --format='  %h %s' "$last..$sha"
    fi
    echo "log: $dir/gate.log"
}

case $mode in
start) start ;;
report) report ;;
run) run_inner ;;
esac
