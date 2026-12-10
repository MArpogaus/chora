#!/bin/bash
# Self-test of tools/land.sh: a bare repository is the remote, a clone is the
# lane and a second clone moves trunk. LAND_GATE names a stub that stands in
# for tests/merge-gate.sh and logs its arguments, LAND_CELLS_FOR one that
# stands in for tests/cells-for.sh, so no build runs.
#
# One landing is one `--no-ff` merge commit on trunk (first parent: the old
# trunk head) made in a detached work tree, gated there and pushed from there.
# A trunk that moves redoes the merge on the new head and runs the fast tier
# and the cells that the lane diff and the trunk delta both pick, at most
# 3 tries. A SKIP, a raised ratchet, fewer `fail "` lines without a findings id
# and a known-red file over its cap or 48 h are refused. A run is one line in
# reports/gate-runs.tsv of claude/session-log. `--revert SHA` reverts a merge.
#
# A step that is red in the gate and red alone is rerun alone on the trunk head:
# red there too is an old red (green:old-red:STEPS, OLD-RED STEP on stdout, the
# landing goes on), green there is a new red and stops the landing. The stub
# gate takes STUB_RED="a,b" (red steps; STUB_RC=1 and STUB_FLAKE=1 name build),
# STUB_FLAKE (1 or steps that are green alone) and STUB_OLD (1 or steps that are
# red alone on the trunk head, the work tree with no lane.txt).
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
now=$(date -u +%Y-%m-%dT%H:%MZ)
git_as() {
    git -c user.name=Hook -c user.email=hook@example.org -c commit.gpgsign=false "$@"
}

cat >"$work/gate" <<'STUB'
#!/bin/bash
echo "$(git rev-parse HEAD) $(git rev-parse --show-toplevel) $*" >>"$STUB_LOG"
echo "run directory: /x"
echo "plan: ${STUB_PLAN:-build,test,xp}"
runs=$(wc -l <"$STUB_LOG")
case ",${STUB_MOVE_ON:-}," in
*",$runs,"* | *",all,"*)
    git -C "$STUB_OTHER" -c user.name=Hook -c user.email=hook@example.org commit -q --allow-empty -m "trunk moves $runs"
    git -C "$STUB_OTHER" push -q origin HEAD:trunk-branch
    ;;
esac
redlist=${STUB_RED:-}
if [ -z "$redlist" ] && { [ "${STUB_RC:-0}" != 0 ] || [ -n "${STUB_FLAKE:-}" ]; }; then redlist=build; fi
in_list() { case ",$2," in *",$1,"* | *",1,"*) return 0 ;; esac; return 1; }
case " $* " in *" --only "*) only=$(sed -n 's/.*--only \([^ ]*\).*/\1/p' <<<" $* ") ;; *) only= ;; esac
if [ -n "$only" ]; then
    bad=""
    for s in ${only//,/ }; do
        red=
        if case ",$redlist," in *",$s,"*) true ;; *) false ;; esac; then
            if [ -f lane.txt ]; then
                in_list "$s" "${STUB_FLAKE:-}" || red=1
            else
                in_list "$s" "${STUB_OLD:-}" && red=1
            fi
        fi
        if [ -n "$red" ]; then
            seq 1 40 | sed 's/^/log line /' >"$STUB_DIR/$s.log"
            echo "$s      FAIL     2s $STUB_DIR/$s.log"
            bad+="$s "
            [ "$s" != build ] || break
        else
            echo "$s      PASS     1s $STUB_DIR/$s.log"
        fi
    done
    [ -z "$bad" ] || { echo "red steps: ${bad% }"; exit 1; }
    exit 0
fi
if [ -n "$redlist" ]; then
    first=""
    for s in ${redlist//,/ }; do
        seq 1 40 | sed 's/^/log line /' >"$STUB_DIR/$s.log"
        echo "$s      FAIL     2s $STUB_DIR/$s.log"
        first=${first:-$s}
    done
    echo "exit code 1; last 30 lines of $STUB_DIR/$first.log:"
    tail -n 30 "$STUB_DIR/$first.log"
    echo "red steps: ${redlist//,/ }"
    exit 1
fi
echo "build      PASS     1s $STUB_DIR/build.log"
[ -z "${STUB_SKIP:-}" ] || echo "skipped: docs (mkdocs is not installed)"
echo "gate wall: 3 s"
exit 0
STUB
cat >"$work/cells-for" <<'STUB'
#!/bin/bash
while [ $# -gt 0 ]; do
    case $1 in --head) head=$2 ;; esac
    shift
done
if git log -1 --format=%s "$head" | grep -q "lane work\|Merge branch 'lane'"; then
    echo "${STUB_CELLS_LANE:-pre-commit,build,xp,hud}"
else
    echo "${STUB_CELLS_DELTA:-build,hud,mc-paths}"
fi
STUB
chmod +x "$work/gate" "$work/cells-for"

fresh() {
    rm -rf "$work/remote.git" "$work/lane" "$work/other" "$work/log" "$work/seed" "$work/runs"
    mkdir -p "$work/runs"
    git init -q --bare -b "$trunk" "$work/remote.git"
    git_as clone -q "$work/remote.git" "$work/seed" 2>/dev/null
    (
        cd "$work/seed" || exit 1
        git_as checkout -q -b "$trunk"
        echo base >file
        mkdir tests tools
        echo "$trunk" >tests/trunk
        printf '# step|FAIL text|finding id|date\n' >tests/known-red.txt
        printf '# c\nallow 5\n' >tools/lint-ratchet.list
        printf 'fail "one"\nfail "two"\n' >tests/gate-a.sh
        git_as add -A
        git_as commit -q -m "base"
        git_as push -q origin "$trunk"
        git_as checkout -q -b claude/session-log
        git_as rm -q tests/trunk
        mkdir reports
        printf '# utc\thead\ttree\tlane\ttier\tcells\tresult\twall\tbox\n' >reports/gate-runs.tsv
        git_as add reports
        git_as commit -q -m "log"
        git_as push -q origin claude/session-log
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
lane_commit() {
    local msg=$1
    git -C "$work/lane" add -A
    git_as -C "$work/lane" commit -q -m "$msg"
}
run_land() {
    (
        cd "$work/lane" || exit 1
        env STUB_LOG="$work/log" STUB_OTHER="$work/other" STUB_DIR="$work/runs" LAND_GATE="$work/gate" \
            LAND_CELLS_FOR="$work/cells-for" LAND_REMOTE=origin "$land" "$@"
    ) >"$work/out" 2>&1
    rc=$?
    remote_trunk=$(git --git-dir="$work/remote.git" rev-parse "$trunk")
    lane_head=$(git -C "$work/lane" rev-parse HEAD)
    gates=$(wc -l <"$work/log")
}
remote() { git --git-dir="$work/remote.git" "$@"; }
runs_line() { remote show claude/session-log:reports/gate-runs.tsv | tail -n 1; }

[ -x "$land" ] || { echo "FAIL: tools/land.sh is missing"; exit 1; }

fresh
old=$(remote rev-parse "$trunk")
run_land
check "a green lane lands: exit 0" "$rc" 0
check "one merge commit: trunk head has two parents" "$(remote rev-list --parents -n 1 "$trunk" | wc -w)" 3
check "one merge commit: the first parent is the old trunk head" "$(remote rev-parse "$trunk^1")" "$old"
check "one merge commit: the second parent is the lane head" "$(remote rev-parse "$trunk^2")" "$lane_head"
check "one merge commit: the lane work is on trunk" "$(remote show "$trunk:lane.txt")" lane
check "one merge commit: the first-parent line holds one commit more" "$(remote rev-list --first-parent --count "$old..$trunk")" 1
check "one merge commit: its subject names the lane and trunk" "$(remote log -1 --format=%s "$trunk")" "Merge branch 'lane' into $trunk"
check "one merge commit: the owner identity" "$(remote log -1 --format='%an <%ae>|%cn <%ce>' "$trunk")" "$owner_name <$owner_email>|$owner_name <$owner_email>"
check "the lane branch is left as it was" "$(git -C "$work/lane" rev-parse HEAD)" "$lane_head"
check "the lane branch is pushed too" "$(remote rev-parse --verify -q refs/heads/lane)" "$lane_head"
check "the gate runs once" "$gates" 1
check "the gate runs the fast tier and the cells of the lane" "$(head -n 1 "$work/log" | grep -c -- "--tier fast --areas $old --base $old")" 1
check "the gate runs on the merge commit" "$(cut -d' ' -f1 "$work/log")" "$remote_trunk"
check "the gate runs in a work tree of its own" "$([ "$(sed -n 's/^[0-9a-f]* \([^ ]*\) .*/\1/p' "$work/log")" != "$work/lane" ] && echo yes)" yes
check "the lane work tree is clean afterwards" "$(git -C "$work/lane" status --porcelain)" ""
check "one work tree is kept, detached" "$(git -C "$work/lane" worktree list | wc -l)$(git -C "$work/lane/.git/land/wt" symbolic-ref -q HEAD)" 2
check "the gate gets no --allow-skip" "$(grep -c -- '--allow-skip' "$work/log")" 0
check "a green landing prints a few lines" "$([ "$(wc -l <"$work/out")" -le 8 ] && echo yes)" yes
line=$(runs_line)
check "gate-runs.tsv: one line per run with 9 fields" "$(awk -F'\t' '{print NF}' <<<"$line")" 9
check "gate-runs.tsv: the head is the landed merge" "$(cut -f2 <<<"$line")" "$remote_trunk"
check "gate-runs.tsv: the tree of that head" "$(cut -f3 <<<"$line")" "$(remote rev-parse "$trunk^{tree}")"
check "gate-runs.tsv: the lane" "$(cut -f4 <<<"$line")" lane
check "gate-runs.tsv: the tier" "$(cut -f5 <<<"$line")" fast+cells
check "gate-runs.tsv: the cells are the plan of the gate" "$(cut -f6 <<<"$line")" build,test,xp
check "gate-runs.tsv: the result" "$(cut -f7 <<<"$line")" green
check "gate-runs.tsv: the box names the cpus" "$(cut -f9 <<<"$line" | grep -c 'nproc=[0-9]')" 1
check "gate-runs.tsv: the log commit has the owner identity" "$(remote log -1 --format='%an <%ae>' claude/session-log)" "$owner_name <$owner_email>"

fresh
unset LAND_JOBS
run_land
steps_tsv=$(remote show claude/session-log:reports/gate-steps.tsv 2>/dev/null)
check "gate-steps.tsv: one line per step of the gate log" "$(grep -vcE '^(#|$)' <<<"$steps_tsv")" 1
sline=$(grep -v '^#' <<<"$steps_tsv" | tail -n 1)
check "gate-steps.tsv: 6 fields" "$(awk -F'\t' '{print NF}' <<<"$sline")" 6
check "gate-steps.tsv: the head is the landed merge" "$(cut -f2 <<<"$sline")" "$remote_trunk"
check "gate-steps.tsv: the jobs of the gate" "$(cut -f3 <<<"$sline")" 4
check "gate-steps.tsv: the step" "$(cut -f4 <<<"$sline")" build
check "gate-steps.tsv: the result" "$(cut -f5 <<<"$sline")" PASS
check "gate-steps.tsv: the seconds" "$(cut -f6 <<<"$sline")" 1
check "gate-steps.tsv: the run line and the step lines are one commit" \
    "$(remote show --name-only --format= claude/session-log | sort | tr '\n' ' ')" "reports/gate-runs.tsv reports/gate-steps.tsv "
fresh
STUB_RED=xp LAND_JOBS=3 run_land
steps_tsv=$(remote show claude/session-log:reports/gate-steps.tsv 2>/dev/null)
check "gate-steps.tsv: a red step is recorded as FAIL with the jobs of the run" "$(grep -c "	3	xp	FAIL	2$" <<<"$steps_tsv")" 1

fresh
other_commit one
old=$(remote rev-parse "$trunk")
run_land
check "trunk moved before: lands, exit 0" "$rc" 0
check "trunk moved before: the first parent is the new trunk head" "$(remote rev-parse "$trunk^1")" "$old"
check "trunk moved before: both works are on trunk" "$(remote show "$trunk:one.txt")$(remote show "$trunk:lane.txt")" onelane
check "trunk moved before: the gate runs the areas once" "$(grep -c -- '--areas' "$work/log")" 1

fresh
STUB_MOVE_ON=1 run_land
check "trunk moves during the gate: lands, exit 0" "$rc" 0
check "trunk moves during the gate: the gate runs twice" "$gates" 2
check "trunk moves during the gate: the first parent is the move" "$(remote log -1 --format=%s "$trunk^1")" "trunk moves 1"
check "trunk moves during the gate: the rerun is a merge on the new head" "$(sed -n 2p "$work/log" | cut -d' ' -f1)" "$remote_trunk"
check "trunk moves during the gate: the rerun has no --areas" "$(sed -n 2p "$work/log" | grep -c -- '--areas')" 0
check "trunk moves during the gate: the rerun is the fast tier plus the cells both diffs pick" \
    "$(sed -n 2p "$work/log" | grep -c -- '--tier fast --cells build,hud --base ')" 1
check "trunk moves during the gate: the move is on trunk" "$(remote log --format=%s "$trunk" | grep -c 'trunk moves 1')" 1
check "trunk moves during the gate: one merge of the lane" "$(remote rev-list --merges --count "$trunk")" 1

fresh
STUB_MOVE_ON=1 STUB_CELLS_LANE=build,known-red-playbook,xp STUB_CELLS_DELTA=build,known-red-playbook,hud run_land
check "a known-red cell on the retry: lands, exit 0" "$rc" 0
check "a known-red cell on the retry: the rerun runs twice" "$gates" 2
check "a known-red cell on the retry: the rerun names no known-red step" "$(sed -n 2p "$work/log" | grep -c 'known-red')" 0
check "a known-red cell on the retry: the other shared cells stay" "$(sed -n 2p "$work/log" | grep -c -- '--tier fast --cells build --base ')" 1

fresh
STUB_MOVE_ON=1 STUB_CELLS_LANE=known-red-playbook,xp STUB_CELLS_DELTA=known-red-playbook,hud run_land
check "only a known-red cell shared on the retry: lands, exit 0" "$rc" 0
check "only a known-red cell shared on the retry: the rerun has no --cells" "$(sed -n 2p "$work/log" | grep -c -- '--cells')" 0

fresh
before=$(remote rev-parse "$trunk")
STUB_MOVE_ON=all run_land
check "trunk moves every time: exit 1" "$rc" 1
check "trunk moves every time: 3 tries" "$gates" 3
check "trunk moves every time: the lane work is not on trunk" "$(remote ls-tree "$trunk" | grep -c lane.txt)" 0
check "trunk moves every time: trunk only went forward" "$(remote merge-base --is-ancestor "$before" "$trunk" && echo yes)" yes
check "trunk moves every time: it says so" "$(grep -c 'trunk keeps moving' "$work/out")" 1

fresh
STUB_RC=1 run_land
check "a red gate: exit 1" "$rc" 1
check "a red gate: nothing is pushed" "$(remote ls-tree "$trunk" | grep -c lane.txt)" 0
check "a red gate: the last 30 lines of the red log" "$(grep -c '^log line' "$work/out")" 30
check "a red gate: not the 10th line" "$(grep -c '^log line 10$' "$work/out")" 0
check "a red gate: one work tree is kept" "$(git -C "$work/lane" worktree list | wc -l)" 2
check "a red gate: the run is on the log branch as red" "$(runs_line | cut -f7)" red:build
check "a red gate: the red step is rerun alone once on the merge commit" "$(grep -c "^$(git -C "$work/lane/.git/land/wt" rev-parse HEAD) .*--only build" "$work/log")" 1
check "a red gate: the landing gate keeps going past a red step" "$(head -n 1 "$work/log" | grep -c -- '--keep-going')" 1

fresh
STUB_FLAKE=1 run_land
check "a red step green alone (flake): exit 0" "$rc" 0
check "a flake: the lane lands" "$(remote show "$trunk:lane.txt")" lane
check "a flake: the rerun is alone, with --only" "$(sed -n 2p "$work/log" | grep -c -- '--only build')" 1
check "a flake: it says FLAKE and the step" "$(grep -c '^land: FLAKE build' "$work/out")" 1
check "a flake: the run is on the log branch as green with the flake" "$(runs_line | cut -f7)" green:flake:build

fresh
old=$(remote rev-parse "$trunk")
STUB_RC=1 STUB_OLD=1 run_land
check "an old red: exit 0" "$rc" 0
check "an old red: the lane lands" "$(remote show "$trunk:lane.txt")" lane
check "an old red: the push is the merge of the lane on the old head" "$(remote rev-parse "$trunk^1")$(remote rev-parse "$trunk^2")" "$old$lane_head"
check "an old red: the step is rerun alone on the lane merge first" "$(sed -n 2p "$work/log" | grep -c -- '--only build')" 1
check "an old red: then once on the trunk head" "$(sed -n 3p "$work/log" | cut -d' ' -f1)" "$old"
check "an old red: that run is alone, with --only" "$(sed -n 3p "$work/log" | grep -c -- '--only build')" 1
check "an old red: it says OLD-RED and the step" "$(grep -c '^land: OLD-RED build' "$work/out")" 1
check "an old red: the run is on the log branch as green with the old red" "$(runs_line | cut -f7)" green:old-red:build
check "an old red: no entry goes into tests/known-red.txt" "$(remote show "$trunk:tests/known-red.txt" | grep -vc '^#')" 0
check "an old red: the work tree is back on the merge commit" "$(git -C "$work/lane/.git/land/wt" rev-parse HEAD)" "$remote_trunk"

fresh
old=$(remote rev-parse "$trunk")
STUB_RC=1 run_land
check "a new red (green on the trunk head): exit 1" "$rc" 1
check "a new red: nothing is pushed" "$(remote ls-tree "$trunk" | grep -c lane.txt)" 0
check "a new red: the step is rerun on the trunk head" "$(sed -n 3p "$work/log" | cut -d' ' -f1)" "$old"
check "a new red: no OLD-RED is printed" "$(grep -c 'OLD-RED' "$work/out")" 0
check "a new red: the run is on the log branch as red" "$(runs_line | cut -f7)" red:build

fresh
STUB_RED=xp,hud STUB_FLAKE=xp STUB_OLD=hud run_land
check "a flake and an old red: exit 0" "$rc" 0
check "a flake and an old red: the verdict names both" "$(runs_line | cut -f7)" green:flake:xp:old-red:hud
check "a flake and an old red: it says FLAKE and OLD-RED" "$(grep -c '^land: FLAKE xp\|^land: OLD-RED hud' "$work/out")" 2

fresh
STUB_RED=xp,hud STUB_OLD=hud run_land
check "an old red and a new red: exit 1" "$rc" 1
check "an old red and a new red: the new red is the verdict" "$(runs_line | cut -f7)" red:xp
check "an old red and a new red: nothing is pushed" "$(remote ls-tree "$trunk" | grep -c lane.txt)" 0

fresh
unset LAND_JOBS
run_land
check "LAND_JOBS unset: the gate runs with --jobs 4 (test-strategy-6)" "$(head -n 1 "$work/log" | grep -c -- '--jobs 4')$(head -n 1 "$work/log" | grep -c -- '--jobs 5')" 10

fresh
LAND_JOBS=3 run_land
check "LAND_JOBS=3: the gate runs with --jobs 3, not 4" "$(head -n 1 "$work/log" | grep -c -- '--jobs 3')$(head -n 1 "$work/log" | grep -c -- '--jobs 4')" 10

fresh
STUB_SKIP=1 run_land
check "a SKIP in a cell: exit 1" "$rc" 1
check "a SKIP in a cell: nothing is pushed" "$(remote ls-tree "$trunk" | grep -c lane.txt)" 0
check "a SKIP in a cell: it says SKIP" "$(grep -c 'SKIP' "$work/out")" 1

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
check "a merge conflict: no gate runs" "$gates" 0
check "a merge conflict: the lane tree is clean" "$(git -C "$work/lane" status --porcelain)" ""
check "a merge conflict: one work tree is kept, clean" "$(git -C "$work/lane" worktree list | wc -l)$(git -C "$work/lane/.git/land/wt" status --porcelain)" 2
check "a merge conflict: trunk keeps the other work" "$(remote show "$trunk:lane.txt")" clash

fresh
before=$(remote rev-parse "$trunk")
run_land --dry-run
check "--dry-run: exit 0" "$rc" 0
check "--dry-run: the gate runs" "$gates" 1
check "--dry-run: nothing is pushed" "$(remote rev-parse "$trunk")" "$before"
check "--dry-run: no lane branch is pushed" "$(remote show-ref --heads lane | wc -l)" 0
check "--dry-run: no run line is written" "$(remote show claude/session-log:reports/gate-runs.tsv | wc -l)" 1
check "--dry-run: it says it would push" "$(grep -c 'dry-run' "$work/out")" 1

fresh
git -C "$work/lane" reset -q --hard "origin/$trunk"
run_land
check "nothing to land: exit 0" "$rc" 0
check "nothing to land: no gate runs" "$gates" 0

fresh
git -C "$work/lane" checkout -q "$trunk" 2>/dev/null
run_land
check "the lane is the trunk: exit 1" "$rc" 1
check "the lane is the trunk: no gate runs" "$gates" 0

fresh
git -C "$work/lane" checkout -q -b claude/session-log origin/claude/session-log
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
check "--push-only: the branch holds both logs" "$(remote ls-tree --name-only claude/session-log | grep -c '^\(log\|mine\).md$')" 2
check "--push-only: a branch without tests/trunk is no error" "$(grep -c 'No such file' "$work/out")" 0
check "--push-only: trunk is not touched" "$(remote ls-tree "$trunk" | grep -c mine.md)" 0

known=tests/known-red.txt
fresh
{ for i in 1 2 3 4; do echo "cell$i|text|ti-$i|$now"; done; } >"$work/lane/$known"
lane_commit "chore: four known-red entries"
run_land
check "known-red: four entries are refused" "$rc" 1
check "known-red: four entries: no gate runs" "$gates" 0
check "known-red: four entries: it says known-red" "$(grep -c 'known-red' "$work/out")" 1
fresh
{ for i in 1 2 3; do echo "cell$i|text|ti-$i|$now"; done; } >"$work/lane/$known"
lane_commit "chore: three known-red entries"
run_land
check "known-red: three fresh entries land" "$rc" 0
fresh
echo "cell1|text|ti-1|2026-01-01T00:00Z" >"$work/lane/$known"
lane_commit "chore: an old known-red entry"
run_land
check "known-red: an entry older than 48 h is refused" "$rc" 1
check "known-red: an old entry: it says 48 h" "$(grep -c '48 h' "$work/out")" 1
fresh
echo "cell1|text|ti-1|2026-01-01T00:00Z" >"$work/other/$known"
git -C "$work/other" add -A
git_as -C "$work/other" commit -q -m "old entry"
git -C "$work/other" push -q origin "HEAD:$trunk"
git -C "$work/lane" fetch -q origin
git -C "$work/lane" reset -q --hard origin/"$trunk"
git -C "$work/lane" checkout -q -B lane
: >"$work/lane/$known"
lane_commit "chore: remove the old entry"
run_land
check "known-red: a landing that removes an entry may keep an old one" "$rc" 0

fresh
printf '# c\nallow 6\n' >"$work/lane/tools/lint-ratchet.list"
lane_commit "chore: raise the lint ratchet"
run_land
check "a ratchet raise without a findings id is refused" "$rc" 1
check "a ratchet raise: no gate runs" "$gates" 0
check "a ratchet raise: it says ratchet" "$(grep -c 'ratchet' "$work/out")" 1
fresh
printf '# c\nallow 6\n' >"$work/lane/tools/lint-ratchet.list"
lane_commit "chore: raise the lint ratchet for ti-9"
run_land
check "a ratchet raise with a findings id lands" "$rc" 0
fresh
printf '# c\nallow 4\n' >"$work/lane/tools/lint-ratchet.list"
lane_commit "chore: lower the lint ratchet"
run_land
check "a lower ratchet lands" "$rc" 0

fresh
printf 'fail "one"\n' >"$work/lane/tests/gate-a.sh"
lane_commit "test: drop a fail line"
run_land
check "fewer fail lines without a findings id are refused" "$rc" 1
check "fewer fail lines: no gate runs" "$gates" 0
check "fewer fail lines: it says fail" "$(grep -c 'fail' "$work/out")" 1
fresh
printf 'fail "one"\n' >"$work/lane/tests/gate-a.sh"
lane_commit "test: drop a fail line that ti-7 retires"
run_land
check "fewer fail lines with a findings id land" "$rc" 0
fresh
printf 'fail "one"\nfail "two"\nfail "three"\n' >"$work/lane/tests/gate-a.sh"
lane_commit "test: one more fail line"
run_land
check "more fail lines land" "$rc" 0

fresh
run_land --status
check "--status without a run: one line" "$(wc -l <"$work/out")" 1
fresh
run_land
run_land --status
check "--status after a run: one line" "$(wc -l <"$work/out")" 1
check "--status after a run: it says landed" "$(grep -c 'landed' "$work/out")" 1

fresh
mkdir -p "$work/lane/.git/land"
printf 'start=%s\ntry=1\nphase=gate\nlane=lane\nresult=\n' "$(date +%s)" >"$work/lane/.git/land/status"
printf 'plan: build,test,xp,hud\nbuild      PASS     1s /x\ntest       FAIL     2s /x\nxp         FAIL     3s /x\nhud        PASS     4s /x\n' >"$work/lane/.git/land/gate.log"
run_land --status
check "--status of a running gate: one line" "$(wc -l <"$work/out")" 1
check "--status of a running gate: it names the red steps so far" "$(grep -c 'red test,xp' "$work/out")" 1
printf 'plan: build,test\nbuild      PASS     1s /x\n' >"$work/lane/.git/land/gate.log"
run_land --status
check "--status of a running gate: no red step, no red word" "$(grep -c 'red' "$work/out")" 0

fresh
run_land
merge=$(remote rev-parse "$trunk")
: >"$work/log"
run_land --revert "$merge"
check "--revert: exit 0" "$rc" 0
check "--revert: trunk gets one commit" "$(remote rev-list --count "$merge..$trunk")" 1
check "--revert: the first parent is the merge" "$(remote rev-parse "$trunk^1")" "$merge"
check "--revert: the lane work is gone from trunk" "$(remote ls-tree "$trunk" | grep -c lane.txt)" 0
check "--revert: the owner identity" "$(remote log -1 --format='%an <%ae>' "$trunk")" "$owner_name <$owner_email>"
check "--revert: the gate runs the fast tier and the cells of the reverted diff" "$(grep -c -- '--tier fast --cells pre-commit,build,xp,hud --base ' "$work/log")" 1
check "--revert: a run line with the lane revert" "$(runs_line | cut -f4)" "revert:${merge:0:9}"
check "--revert: it prints the reland steps" "$(grep -c 'reland' "$work/out")" 1
fresh
run_land --revert "$(remote rev-parse "$trunk")"
check "--revert: a commit that is no merge is refused" "$rc" 1

check "the script never forces a push" "$(grep -cE 'push[^|]*(--force|-f |--force-with-lease|\+HEAD)' "$land")" 0
check "the script never skips a hook" "$(grep -c -- '--no-verify' "$land")" 0
check "the script never passes --allow-skip" "$(grep -c -- '--allow-skip' "$land")" 0
check "trunk-watch never passes --allow-skip" "$(grep -c -- '--allow-skip' "$repo/tools/trunk-watch.sh")" 0
check "the trunk comes from tests/trunk only" "$(grep -c 'LAND_TRUNK\|--trunk' "$land")" 0

[ "$failures" = 0 ] || {
    echo "FAIL: $failures checks of land-selftest"
    exit 1
}
echo "ok: land-selftest"
