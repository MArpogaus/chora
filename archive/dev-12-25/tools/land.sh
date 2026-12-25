#!/bin/bash
# Lands the lane on trunk: the one way to push a lane, trunk or the session log
# (design/merge-strategy.md, "New way"). No train, no batch, no force.
#
# One landing is one merge commit on trunk, made in a detached work tree that
# this script keeps under the git directory (so cargo keeps its build there):
#
# 1. fetch trunk; in the work tree at origin/<trunk>: `git merge --no-ff` of the
#    lane head with the owner identity, subject "Merge branch 'LANE' into TRUNK"
#    (a conflict stops the run: merge trunk into the lane, resolve, run again);
#    the first parent of that commit is the old trunk head, so `git revert -m 1`,
#    `git bisect --first-parent` and the count of landings stay clean;
# 2. refusals before the gate: a raised number in tools/*-ratchet.list or fewer
#    `fail "` lines in tests/gate-*.sh without a findings id (like ti-5) in a
#    commit message of the lane; more than 3 entries in tests/known-red.txt
#    (with the steps named known-red-*) or one older than 48 h, unless the
#    landing removes an entry;
# 3. the gate on that merge commit: `tests/merge-gate.sh --tier fast --areas
#    <trunk head>` (the fast tier and the cells that tests/cells-for.sh picks
#    for the lane); a cell that ends in SKIP is refused, and a tool below its
#    pinned minimum fails the gate (land.sh never allows a skip); with
#    --keep-going, and each red step runs once more alone: green alone is a
#    flake (verdict green:flake:STEPS, the landing goes on); red alone runs
#    once more alone on the trunk head: red there too is an old red (verdict
#    green:old-red:STEPS, `OLD-RED step` on stdout for the PM, the landing goes
#    on, no entry in tests/known-red.txt), green there is a new red and stops;
# 4. trunk moved meanwhile: the merge is made again on the new head and the gate
#    runs the fast tier plus the cells that the lane diff and the trunk delta
#    both pick, with no known-red-* step (two lanes can be green alone and red
#    together); 3 tries in all;
# 5. `git push origin HEAD:TRUNK` from the work tree (never forced), then the
#    lane branch itself, then one line in reports/gate-runs.tsv on the session log:
#    UTC time, head, tree, lane, tier, cells, result, wall seconds, box.
#    A full green on a tree counts for every head with that tree.
# There is no lock: two lanes that land at once race on the push, and the one
# that loses merges the winner and runs the gate again.
#
# The output is one line per step; on a red gate the last 30 lines of the first
# red log. The gate itself runs into <git dir>/land/gate.log; `--status` prints
# one line on the run that is going (try, step n of m, last result, wall).
# Run it as a background task and poll it in the same turn.
#
# Usage: tools/land.sh [--dry-run] [--push-only]
#        tools/land.sh --status
#        tools/land.sh --revert MERGE_SHA
#        tools/land.sh --record --head SHA --lane NAME --tier TIER --cells LIST --result R --wall S
#                      [--steps GATE_LOG --jobs N]
#   --dry-run     merge and run the gate, push and record nothing
#   --push-only   no gate and no trunk: merge origin/<this branch> and push the
#                 branch fast-forward (claude/session-log)
#   --status      one line on the last or running land.sh (the red steps so far)
#   --revert SHA  `git revert -m 1 SHA` on the trunk head, the fast tier plus the
#                 cells of the reverted diff, push, one line in gate-runs.tsv;
#                 prints the steps to land the lane again: on the lane branch
#                 revert the revert, add the red check, fix, land
#   --record      append one line to gate-runs.tsv (a full gate run by hand); with
#                 --steps LOG --jobs N the step lines of that gate log go to
#                 gate-steps.tsv in the same commit (tools/trunk-watch.sh does)
#   The trunk is the branch in tests/trunk; no other branch is a push target
#   (the trunk, the lane branch, the log branch for the run line).
#   LAND_REMOTE   the remote (default origin)
#   LAND_JOBS     --jobs N for the gate (default 4; 5 gave 6 flakes and a slower gate)
#   LAND_LOG_BRANCH  the branch with reports/gate-runs.tsv (default claude/session-log)
#   LAND_GATE, LAND_CELLS_FOR  stand-ins for tests/merge-gate.sh and
#                 tests/cells-for.sh (tests/land-selftest.sh)
# Exit status: 0 landed (or nothing to land, or a dry run that is green),
# 1 conflict, refusal, red gate, trunk that keeps moving or a refused push, 2 usage.
set -u

repo=$(git rev-parse --show-toplevel) || {
    echo "land: not in a git work tree" >&2
    exit 2
}
remote=${LAND_REMOTE:-origin}
trunk=$(head -n 1 "$repo/tests/trunk" 2>/dev/null)
log_branch=${LAND_LOG_BRANCH:-claude/session-log}
max_tries=3
dry_run=""
push_only=""
mode=land
revert_sha=""
rec_head="" rec_lane="" rec_tier="" rec_cells="" rec_result="" rec_wall=""
steps_log="" steps_jobs=""

owner=(-c "user.name=Marcel Arpogaus" -c "user.email=38564291+MArpogaus@users.noreply.github.com")

usage() { sed -n '2,/^set -u/p' "$0" | sed '$d; s/^# \{0,1\}//'; }
say() { echo "land: $*"; }
g() { git -C "$repo" "$@"; }

common=$(cd "$repo" && realpath "$(git rev-parse --git-common-dir)")
state=$common/land
mkdir -p "$state"
start_epoch=$(date +%s)

set_status() {
    printf 'start=%s\ntry=%s\nphase=%s\nlane=%s\nresult=\n' "$start_epoch" "${try:-1}" "$1" "${lane:-}" >"$state/status"
}
finish() {
    printf 'start=%s\nend=%s\ntry=%s\nphase=done\nlane=%s\nresult=%s\n' "$start_epoch" "$(date +%s)" "${try:-1}" "${lane:-}" "$1" >"$state/status"
}
die() {
    echo "land: $*" >&2
    finish "stopped: $*"
    exit 1
}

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
    --status)
        mode=status
        shift
        ;;
    --revert)
        [ $# -ge 2 ] || {
            echo "land: --revert needs a merge sha" >&2
            exit 2
        }
        mode=revert
        revert_sha=$2
        shift 2
        ;;
    --record)
        mode=record
        shift
        ;;
    --head | --lane | --tier | --cells | --result | --wall | --steps | --jobs)
        [ $# -ge 2 ] || {
            echo "land: $1 needs a value" >&2
            exit 2
        }
        case $1 in
        --head) rec_head=$2 ;;
        --lane) rec_lane=$2 ;;
        --tier) rec_tier=$2 ;;
        --cells) rec_cells=$2 ;;
        --result) rec_result=$2 ;;
        --wall) rec_wall=$2 ;;
        --steps) steps_log=$2 ;;
        --jobs) steps_jobs=$2 ;;
        esac
        shift 2
        ;;
    *)
        echo "land: unknown argument $1" >&2
        exit 2
        ;;
    esac
done

if [ "$mode" = status ]; then
    if [ ! -r "$state/status" ]; then
        echo "land: no run"
        exit 0
    fi
    field() { sed -n "s/^$1=//p" "$state/status" | head -n 1; }
    start=$(field start)
    end=$(field end)
    phase=$(field phase)
    lane=$(field lane)
    result=$(field result)
    try=$(field try)
    now=${end:-$(date +%s)}
    wall=$((now - start))
    if [ "$phase" = "done" ]; then
        echo "land: $result ($lane), ${wall}s"
        exit 0
    fi
    glog=$state/gate.log
    plan=$(sed -n 's/^plan: //p' "$glog" 2>/dev/null | head -n 1)
    total=$(tr ',' '\n' <<<"$plan" | grep -c .)
    done_n=$(grep -cE '^[A-Za-z0-9._-]+ +(PASS|FAIL|SKIP) ' "$glog" 2>/dev/null)
    last=$(grep -E '^[A-Za-z0-9._-]+ +(PASS|FAIL|SKIP) ' "$glog" 2>/dev/null | tail -n 1 | awk '{print $1 " " $2}')
    red=$(grep -E '^[A-Za-z0-9._-]+ +FAIL ' "$glog" 2>/dev/null | awk '{print $1}' | paste -sd, -)
    echo "land: try $try of $max_tries, $phase, step $done_n of ${total:-0} (last ${last:-none})${red:+, red $red}, ${wall}s"
    exit 0
fi

lane=$(g symbolic-ref -q --short HEAD) || lane=""
if [ "$mode" = land ] || [ -n "$push_only" ]; then
    [ -n "$lane" ] || die "HEAD is detached: check out the lane branch"
fi
if [ "$mode" = land ]; then
    [ -z "$(g status --porcelain)" ] || die "the work tree has uncommitted changes: commit them first"
fi

fetch() { g fetch -q "$remote" "$1" || die "cannot fetch $remote $1"; }

push_ref() {
    local branch=$1 ref=${2:-HEAD}
    case $branch in
    "$trunk" | "$lane" | "$log_branch") ;;
    *) die "refusing to push $branch: only $trunk, $lane and $log_branch are push targets" ;;
    esac
    if [ -n "$dry_run" ]; then
        say "dry-run: would push $ref to $remote $branch"
        return 0
    fi
    g push -q "$remote" "$ref:refs/heads/$branch" 2>&1
}

if [ -n "$push_only" ]; then
    [ "$lane" != "$trunk" ] || die "the lane is the trunk $trunk: land from a lane branch"
    attempt=0
    while :; do
        if g ls-remote --exit-code --heads "$remote" "$lane" >/dev/null 2>&1; then
            fetch "$lane"
            if ! g merge-base --is-ancestor "$remote/$lane" HEAD; then
                say "merging $remote/$lane into $lane"
                if ! g "${owner[@]}" merge --no-edit "$remote/$lane" >/dev/null 2>&1; then
                    g merge --abort >/dev/null 2>&1
                    die "merge conflict with $remote/$lane: resolve it, commit, run again"
                fi
            fi
        fi
        if push_ref "$lane"; then
            say "pushed $lane"
            exit 0
        fi
        attempt=$((attempt + 1))
        [ "$attempt" -le "$max_tries" ] || die "push of $lane refused $attempt times"
        say "push of $lane refused: fetching and merging again"
    done
fi

box() {
    local bin=${CHORA_TOOLS_BIN:-${HOME:-/root}/.local/bin} fuzzel=none v
    for f in "$bin/fuzzel" "$(command -v fuzzel 2>/dev/null)"; do
        [ -x "$f" ] || continue
        v=$("$f" --version 2>/dev/null | sed -n 's/^fuzzel version: \([0-9][0-9.]*\).*/\1/p')
        [ -z "$v" ] || {
            fuzzel=$v
            break
        }
    done
    echo "nproc=$(nproc) fuzzel=$fuzzel"
}

record() {
    local head=$1 lane_name=$2 tier=$3 cells=$4 result=$5 wall=$6 tree tmp tries=0 line
    [ -z "$dry_run" ] || return 0
    if ! g ls-remote --exit-code --heads "$remote" "$log_branch" >/dev/null 2>&1; then
        say "WARNING: no $remote/$log_branch: the run is not recorded"
        return 0
    fi
    tree=$(g rev-parse "$head^{tree}") || tree=unknown
    line=$(printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s' "$(date -u +%Y-%m-%dT%H:%M:%SZ)" "$head" "$tree" "$lane_name" "$tier" "$cells" "$result" "$wall" "$(box)")
    while [ "$tries" -lt "$max_tries" ]; do
        tries=$((tries + 1))
        fetch "$log_branch"
        tmp=$(mktemp -d "${TMPDIR:-/tmp}/land-log.XXXXXX")
        if g worktree add -q --detach "$tmp" "$remote/$log_branch" >/dev/null 2>&1; then
            mkdir -p "$tmp/reports"
            printf '%s\n' "$line" >>"$tmp/reports/gate-runs.tsv"
            git -C "$tmp" add reports/gate-runs.tsv
            if [ -r "$steps_log" ]; then
                [ -s "$tmp/reports/gate-steps.tsv" ] || printf '# utc\thead\tjobs\tstep\tresult\ts\n' >"$tmp/reports/gate-steps.tsv"
                awk -v utc="$(date -u +%Y-%m-%dT%H:%M:%SZ)" -v head="$head" -v jobs="${steps_jobs:-?}" \
                    '$2 ~ /^(PASS|FAIL|SKIP)$/ && $3 ~ /^[0-9]+s$/ { sub(/s$/, "", $3); printf "%s\t%s\t%s\t%s\t%s\t%s\n", utc, head, jobs, $1, $2, $3 }' \
                    "$steps_log" >>"$tmp/reports/gate-steps.tsv"
                git -C "$tmp" add reports/gate-steps.tsv
            fi
            if git -C "$tmp" "${owner[@]}" commit -q -m "chore(log): gate run of ${head:0:9} on $lane_name" >/dev/null 2>&1 &&
                git -C "$tmp" push -q "$remote" "HEAD:refs/heads/$log_branch" >/dev/null 2>&1; then
                g worktree remove --force "$tmp" >/dev/null 2>&1
                rm -rf "$tmp"
                return 0
            fi
            g worktree remove --force "$tmp" >/dev/null 2>&1
        fi
        rm -rf "$tmp"
    done
    say "WARNING: the run line was not pushed to $log_branch"
}

if [ "$mode" = record ]; then
    [ -n "$rec_head" ] && [ -n "$rec_lane" ] && [ -n "$rec_tier" ] && [ -n "$rec_result" ] || {
        echo "land: --record needs --head, --lane, --tier and --result" >&2
        exit 2
    }
    record "$(g rev-parse "$rec_head")" "$rec_lane" "$rec_tier" "$rec_cells" "$rec_result" "${rec_wall:-0}"
    say "recorded $rec_lane $rec_result"
    exit 0
fi

[ -n "$trunk" ] || die "no tests/trunk in $repo: land from a lane branch of the trunk"
[ "$lane" != "$trunk" ] || [ "$mode" = revert ] || die "the lane is the trunk $trunk: land from a lane branch"

wt=$common/land/wt
prepare_wt() {
    g worktree prune
    if [ -d "$wt/.git" ] || [ -f "$wt/.git" ]; then
        git -C "$wt" merge --abort >/dev/null 2>&1
        git -C "$wt" reset -q --hard >/dev/null 2>&1
        git -C "$wt" clean -fdq >/dev/null 2>&1
        git -C "$wt" checkout -q --detach "$1" || die "cannot check out $1 in $wt"
    else
        rm -rf "$wt"
        g worktree add -q --detach "$wt" "$1" || die "cannot make the work tree $wt"
    fi
}

gate_log=$state/gate.log
run_gate() {
    local gate=${LAND_GATE:-$wt/tests/merge-gate.sh} jobs=(--jobs "${LAND_JOBS:-4}")
    steps_log=$gate_log steps_jobs=${LAND_JOBS:-4}
    set_status "gate"
    (cd "$wt" && "$gate" "$@" --keep-going "${jobs[@]}") >"$gate_log" 2>&1
}

flake_rerun() {
    local gate=${LAND_GATE:-$wt/tests/merge-gate.sh} trunk_head=$1 reds step flakes="" olds="" news="" alone=() merge_head only
    case $verdict in red:*) ;; *) return 0 ;; esac
    reds=$(grep -E '^[A-Za-z0-9._-]+ +FAIL ' "$gate_log" | awk '{print $1}' | sort -u)
    [ -n "$reds" ] || return 0
    for step in $reds; do
        say "rerunning $step alone (flake rule)"
        if (cd "$wt" && "$gate" --only "$step") >"$gate_log.$step" 2>&1; then
            echo "land: FLAKE $step: red in the landing gate, green alone; add a flake row"
            flakes=${flakes:+$flakes,}$step
        else
            say "$step is red alone too"
            alone+=("$step")
        fi
    done
    if [ "${#alone[@]}" -gt 0 ]; then
        merge_head=$(git -C "$wt" rev-parse HEAD)
        only=build
        for step in "${alone[@]}"; do
            [ "$step" = build ] || only+=",$step"
        done
        say "rerunning ${alone[*]} alone on the trunk head ${trunk_head:0:9} (old-red rule)"
        wt_at "$trunk_head"
        (cd "$wt" && "$gate" --only "$only") >"$gate_log.trunk" 2>&1
        wt_at "$merge_head"
        for step in "${alone[@]}"; do
            if grep -Eq "^$step +FAIL " "$gate_log.trunk"; then
                olds=${olds:+$olds,}$step
            else
                news=${news:+$news,}$step
            fi
        done
        if [ -n "$news" ]; then
            say "${news%%,*} is red on the lane and green on the trunk head: a new red"
            verdict="red:${news%%,*}"
            return 0
        fi
        for step in ${olds//,/ }; do
            echo "land: OLD-RED $step: red on the trunk head too; the landing goes on, start a fix lane"
        done
    fi
    verdict=green
    [ -z "$flakes" ] || verdict+=":flake:$flakes"
    [ -z "$olds" ] || verdict+=":old-red:$olds"
}

wt_at() {
    git -C "$wt" reset -q --hard >/dev/null 2>&1
    git -C "$wt" clean -fdq >/dev/null 2>&1
    git -C "$wt" checkout -q --detach "$1" || die "cannot check out $1 in $wt"
}

gate_verdict() {
    local rc=$1 red log skips
    plan=$(sed -n 's/^plan: //p' "$gate_log" | head -n 1)
    skips=$(grep -E '^skipped:|^[A-Za-z0-9._-]+ +SKIP ' "$gate_log" | head -n 3)
    red=$(grep -E '^[A-Za-z0-9._-]+ +FAIL ' "$gate_log" | head -n 1)
    verdict=green
    if [ "$rc" != 0 ]; then
        verdict=red
        if [ -n "$red" ]; then
            verdict="red:$(awk '{print $1}' <<<"$red")"
            echo "land: $red"
            log=$(awk '{print $NF}' <<<"$red")
            [ ! -r "$log" ] || tail -n 30 "$log"
        else
            tail -n 5 "$gate_log"
        fi
    elif [ -n "$skips" ]; then
        verdict=skip
        echo "land: a cell ended in SKIP: no SKIP lands, fix the host or the cell"
        echo "$skips"
    fi
}

cells_for() {
    local script=${LAND_CELLS_FOR:-$wt/tests/cells-for.sh}
    (cd "$wt" && "$script" "$@")
}

drop_known_red() {
    tr ',' '\n' <<<"$1" | grep -v '^known-red-' | grep . | paste -sd, -
}

intersect() {
    comm -12 <(tr ',' '\n' <<<"$1" | grep . | sort -u) <(tr ',' '\n' <<<"$2" | grep . | sort -u) | paste -sd, -
}

known_red_entries() {
    git -C "$wt" show "$1:tests/known-red.txt" 2>/dev/null | grep -vE '^(#|$)'
}

refusals() {
    local old_trunk=$1 lane_head=$2 mb msgs ids file old new key num was fails_then fails_now
    mb=$(g merge-base "$old_trunk" "$lane_head")
    msgs=$(g log --format=%B "$mb..$lane_head")
    ids=$(grep -oE '\b[a-z]{1,6}-[0-9]+[a-z]?\b' <<<"$msgs" | grep -vE '^(utf|sha|base|ipv|gate|gtk)-')
    while read -r file; do
        [ -n "$file" ] || continue
        old=$(g show "$mb:$file" 2>/dev/null)
        new=$(g show "$lane_head:$file" 2>/dev/null)
        while read -r key num; do
            case $key in "" | "#"*) continue ;; esac
            was=$(awk -v k="$key" '$1 == k { print $2 }' <<<"$old")
            [ -n "$was" ] && [ "$num" -gt "$was" ] 2>/dev/null || continue
            [ -n "$ids" ] || die "refused: $file raises $key from $was to $num and no commit names a findings id"
        done <<<"$new"
    done < <(g diff --name-only "$mb" "$lane_head" -- 'tools/*-ratchet.list')
    fails_then=$(g grep -h -F 'fail "' "$mb" -- 'tests/gate-*.sh' 2>/dev/null | wc -l)
    fails_now=$(g grep -h -F 'fail "' "$lane_head" -- 'tests/gate-*.sh' 2>/dev/null | wc -l)
    if [ "$fails_now" -lt "$fails_then" ] && [ -z "$ids" ]; then
        die "refused: tests/gate-*.sh lose $((fails_then - fails_now)) lines of fail and no commit names a findings id"
    fi
    known_red_refusals "$old_trunk"
}

known_red_refusals() {
    local now_entries was removed n steps line step_date epoch limit=172800
    now_entries=$(known_red_entries HEAD)
    was=$(known_red_entries "$1")
    removed=$(comm -23 <(sort <<<"$was") <(sort <<<"$now_entries") | grep -c .)
    steps=$(git -C "$wt" show HEAD:tests/merge-gate.sh 2>/dev/null | grep -c '^known-red-[A-Za-z0-9._-]*|')
    n=$(($(grep -c . <<<"$now_entries") + steps))
    [ "$removed" -gt 0 ] && return 0
    [ "$n" -le 3 ] || die "refused: tests/known-red.txt and the known-red steps hold $n entries, at most 3"
    while IFS='|' read -r _ _ _ step_date; do
        [ -n "$step_date" ] || continue
        epoch=$(date -u -d "${step_date%Z}" +%s 2>/dev/null) || continue
        [ $(($(date +%s) - epoch)) -le "$limit" ] || die "refused: a known-red entry of $step_date is older than 48 h"
    done <<<"$now_entries"
}

land_lane() {
    local lane_head new_trunk prev_trunk="" mb lane_cells delta_cells cells args head tree wall
    lane_head=$(g rev-parse HEAD)
    try=0
    while :; do
        try=$((try + 1))
        fetch "$trunk"
        new_trunk=$(g rev-parse "$remote/$trunk")
        if g merge-base --is-ancestor "$lane_head" "$new_trunk"; then
            say "nothing to land: $lane is at $remote/$trunk"
            finish "nothing to land"
            exit 0
        fi
        set_status "merge"
        prepare_wt "$new_trunk"
        say "try $try of $max_tries: merging $lane into $trunk at ${new_trunk:0:9}"
        if ! git -C "$wt" "${owner[@]}" merge --no-ff -q -m "Merge branch '$lane' into $trunk" "$lane_head" >/dev/null 2>&1; then
            git -C "$wt" merge --abort >/dev/null 2>&1
            die "merge conflict with $remote/$trunk: merge it into the lane (git merge $remote/$trunk), resolve, commit, run again"
        fi
        refusals "$new_trunk" "$lane_head"
        if [ "$try" = 1 ] || [ -z "$prev_trunk" ]; then
            args=(--tier fast --areas "$new_trunk" --base "$new_trunk")
            say "gate: the fast tier and the cells of the lane"
        else
            mb=$(g merge-base "$prev_trunk" "$lane_head")
            lane_cells=$(cells_for --base "$mb" --head "$lane_head")
            delta_cells=$(cells_for --base "$prev_trunk" --head "$new_trunk")
            cells=$(drop_known_red "$(intersect "$lane_cells" "$delta_cells")")
            args=(--tier fast)
            [ -z "$cells" ] || args+=(--cells "$cells")
            args+=(--base "$new_trunk")
            say "gate: the fast tier and the cells that the lane and the trunk delta both pick (${cells:-none})"
        fi
        run_gate "${args[@]}"
        gate_verdict $?
        flake_rerun "$new_trunk"
        head=$(git -C "$wt" rev-parse HEAD)
        wall=$(($(date +%s) - start_epoch))
        if [ "${verdict%%:*}" != green ]; then
            record "$head" "$lane" fast+cells "$plan" "$verdict" "$wall"
            die "the gate is not green ($verdict): nothing is pushed"
        fi
        say "gate green in ${wall}s ($(tr ',' '\n' <<<"$plan" | grep -c .) steps)"
        fetch "$trunk"
        if [ "$(g rev-parse "$remote/$trunk")" != "$new_trunk" ]; then
            prev_trunk=$new_trunk
            [ "$try" -lt "$max_tries" ] || die "trunk keeps moving: $try tries, nothing is pushed; run again"
            say "trunk moved during the gate: merging again"
            continue
        fi
        if [ -n "$dry_run" ]; then
            say "dry-run: would push ${head:0:9} to $remote $trunk"
            finish "dry run green"
            exit 0
        fi
        set_status "push"
        if git -C "$wt" push -q "$remote" "HEAD:refs/heads/$trunk" >/dev/null 2>&1; then
            say "landed ${head:0:9} on $trunk"
            push_ref "$lane" "$lane_head" || say "WARNING: the lane branch $lane was not pushed (not a fast-forward): trunk has the work"
            record "$head" "$lane" fast+cells "$plan" "$verdict" "$wall"
            tree=$(g rev-parse "$head^{tree}")
            finish "landed ${head:0:9} (tree ${tree:0:9})"
            exit 0
        fi
        prev_trunk=$new_trunk
        [ "$try" -lt "$max_tries" ] || die "trunk keeps moving: the push was refused $try times; run again"
        say "push refused, trunk moved: merging again"
    done
}

revert_merge() {
    local full new_trunk cells head wall
    full=$(g rev-parse --verify -q "$revert_sha^{commit}") || die "no commit $revert_sha"
    [ "$(g rev-list --parents -n 1 "$full" | wc -w)" = 3 ] || die "$revert_sha is not a merge commit: land.sh --revert reverts one landing"
    try=0
    while :; do
        try=$((try + 1))
        fetch "$trunk"
        new_trunk=$(g rev-parse "$remote/$trunk")
        g merge-base --is-ancestor "$full" "$new_trunk" || die "$revert_sha is not on $remote/$trunk"
        set_status "revert"
        prepare_wt "$new_trunk"
        say "try $try of $max_tries: reverting ${full:0:9} on $trunk at ${new_trunk:0:9}"
        if ! git -C "$wt" "${owner[@]}" revert -m 1 --no-edit "$full" >/dev/null 2>&1; then
            git -C "$wt" revert --abort >/dev/null 2>&1
            die "the revert of ${full:0:9} conflicts with later work: revert by hand on a lane"
        fi
        cells=$(drop_known_red "$(cells_for --base "$full^1" --head "$full")")
        say "gate: the fast tier and the cells of the reverted diff"
        run_gate --tier fast --cells "$cells" --base "$new_trunk"
        gate_verdict $?
        head=$(git -C "$wt" rev-parse HEAD)
        wall=$(($(date +%s) - start_epoch))
        lane="revert:${full:0:9}"
        if [ "$verdict" != green ]; then
            record "$head" "$lane" fast+cells "$plan" "$verdict" "$wall"
            die "the gate is not green ($verdict): nothing is pushed"
        fi
        fetch "$trunk"
        if [ "$(g rev-parse "$remote/$trunk")" = "$new_trunk" ] && { [ -n "$dry_run" ] || git -C "$wt" push -q "$remote" "HEAD:refs/heads/$trunk" >/dev/null 2>&1; }; then
            say "reverted ${full:0:9} as ${head:0:9} on $trunk${dry_run:+ (dry run: not pushed)}"
            record "$head" "$lane" fast+cells "$plan" green "$wall"
            say "reland: on the lane branch revert the revert (git revert ${head:0:9}), add the red check, fix, land"
            finish "reverted ${full:0:9}"
            exit 0
        fi
        [ "$try" -lt "$max_tries" ] || die "trunk keeps moving: $try tries, nothing is pushed; run again"
        say "trunk moved: reverting again"
    done
}

case $mode in
land) land_lane ;;
revert) revert_merge ;;
esac
