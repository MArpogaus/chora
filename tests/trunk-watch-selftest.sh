#!/bin/bash
# Self-test of tools/trunk-watch.sh: a bare repository is the remote, a clone
# is the box of the runner, a second clone lands on trunk. TRUNK_WATCH_GATE is
# a stub for tests/merge-gate.sh: it logs its arguments, and the steps named in
# STUB_RED are red in a full run, those in STUB_FLAKY pass when run alone.
#
# Usage: tests/trunk-watch-selftest.sh
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
watch=$repo/tools/trunk-watch.sh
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
trunk="trunk-branch"
git_as() {
    git -c user.name=Hook -c user.email=hook@example.org -c commit.gpgsign=false "$@"
}

cat >"$work/gate" <<'STUB'
#!/bin/bash
echo "$*" >>"$STUB_LOG"
[ -z "${STUB_HOLD:-}" ] || read -r _ <"$STUB_HOLD"
case " $* " in
*" --only "*)
    step=$2
    case ",${STUB_RED:-}," in *",$step,"*) ;; *) exit 0 ;; esac
    case ",${STUB_FLAKY:-}," in *",$step,"*) exit 0 ;; esac
    printf '%-10s %-4s %5ss %s\n' "$step" FAIL 1 /log
    exit 1
    ;;
esac
bad=0
for step in build xp mc-paths hud; do
    case ",${STUB_RED:-}," in
    *",$step,"*)
        printf '%-10s %-4s %5ss %s\n' "$step" FAIL 1 /log
        bad=1
        ;;
    *) printf '%-10s %-4s %5ss %s\n' "$step" PASS 1 /log ;;
    esac
done
[ "$bad" = 0 ] || echo "red steps: ${STUB_RED//,/ }"
exit "$bad"
STUB
chmod +x "$work/gate"

git init -q --bare -b "$trunk" "$work/remote.git"
git_as clone -q "$work/remote.git" "$work/seed" 2>/dev/null
git -C "$work/seed" checkout -q -b "$trunk"
echo base >"$work/seed/file"
git -C "$work/seed" add file
git_as -C "$work/seed" commit -q -m "base"
git -C "$work/seed" push -q origin "$trunk"
git -C "$work/seed" checkout -q -b claude/session-log
mkdir "$work/seed/reports"
printf '# utc\thead\ttree\tlane\ttier\tcells\tresult\twall\tbox\n' >"$work/seed/reports/gate-runs.tsv"
git -C "$work/seed" add reports
git_as -C "$work/seed" commit -q -m "log"
git -C "$work/seed" push -q origin claude/session-log
git -C "$work/seed" checkout -q "$trunk"
git_as clone -q "$work/remote.git" "$work/box" 2>/dev/null
land() {
    echo "$1" >"$work/seed/$1.txt"
    git -C "$work/seed" add "$1.txt"
    git_as -C "$work/seed" commit -q -m "landing $1"
    git -C "$work/seed" push -q origin "HEAD:$trunk"
}
head_sha() { git --git-dir="$work/remote.git" rev-parse "$trunk"; }

state=$work/state
watch_run() {
    (
        cd "$work/box" || exit 1
        env TRUNK_WATCH_DIR="$state" TRUNK_WATCH_TRUNK="$trunk" TRUNK_WATCH_GATE="$work/gate" \
            STUB_LOG="$work/log" "$watch" "$@"
    ) >"$work/out" 2>&1
    rc=$?
}
finished() { [ -s "$state/runs/$1/result" ]; }
wait_for() {
    local pid
    pid=$(cat "$state/runs/$1/pid" 2>/dev/null) || return 1
    timeout 30 tail --pid="$pid" -f /dev/null
    finished "$1"
}

[ -x "$watch" ] || { echo "FAIL: tools/trunk-watch.sh is missing"; exit 1; }

: >"$work/log"
h1=$(head_sha)
watch_run
check "the first head starts a run: exit 0" "$rc" 0
check "the first head: the output names the head and the log" "$(grep -c "$h1.*gate.log" "$work/out")" 1
wait_for "$h1"
check "the first head: the run ends" "$?" 0
check "the first head is green" "$(cat "$state/runs/$h1/result")" green
check "the first green head is the last green head" "$(cat "$state/last-green")" "$h1"
check "the gate runs the full gate with --keep-going and no --push" \
    "$(head -n 1 "$work/log" | grep -c -- '--keep-going' )$(grep -c -- '--push' "$work/log")" 10
logshow() { git --git-dir="$work/remote.git" show "claude/session-log:$1"; }
steps=$(logshow reports/gate-steps.tsv 2>/dev/null | grep -v -e '^#' -e '^$')
check "gate-steps.tsv: one line per step of the full run" "$(grep -c . <<<"$steps")" 4
check "gate-steps.tsv: the fields utc head jobs step result s" "$(grep -c "^[0-9TZ:-]*	$h1	4	build	PASS	1$" <<<"$steps")" 1
check "gate-steps.tsv: every step of the run is named" "$(cut -f4 <<<"$steps" | tr '\n' ' ')" "build xp mc-paths hud "
check "gate-runs.tsv: the full run has its line" "$(logshow reports/gate-runs.tsv | grep -c "	$h1	.*	trunk-watch	full	.*	green	")" 1
check "gate-runs.tsv and gate-steps.tsv: one commit" \
    "$(git --git-dir="$work/remote.git" show --name-only --format= claude/session-log | sort | tr '\n' ' ')" "reports/gate-runs.tsv reports/gate-steps.tsv "
check "the gate is not told to use only steps in the full run" "$(head -n 1 "$work/log" | grep -c -- '--only')" 0

watch_run
check "the same head again: it says it ran" "$(grep -c 'already run' "$work/out")" 1
check "the same head again: the gate does not run again" "$(wc -l <"$work/log")" 1

land a
land b
h2=$(head_sha)
STUB_RED=xp,mc-paths STUB_FLAKY=mc-paths watch_run
wait_for "$h2"
check "the second head is red" "$(cat "$state/runs/$h2/result")" red
check "a red cell stays red when it runs alone" "$(cat "$state/runs/$h2/red")" xp
check "a cell that is green alone is a flake" "$(cat "$state/runs/$h2/flaky")" mc-paths
check "the last green head stays the first one" "$(cat "$state/last-green")" "$h1"
check "the base of the run is the last green head" "$(sed -n 2p "$work/log" | grep -c -- "--base $h1")" 1
check "the red cell is rerun alone once" "$(grep -c -- '--only xp' "$work/log")" 1
check "the flaky cell is rerun alone once" "$(grep -c -- '--only mc-paths' "$work/log")" 1

watch_run --report
check "the report says red" "$(grep -c "^trunk-watch: $h2 red" "$work/out")" 1
check "the report names the new red cell" "$(grep -c '^new red: xp$' "$work/out")" 1
check "the report names the flake" "$(grep -c '^flaky: mc-paths$' "$work/out")" 1
check "the report names the last green head" "$(grep -c "last green: $h1" "$work/out")" 1
check "the report lists the landings between" "$(grep -c 'landing a$\|landing b$' "$work/out")" 2
check "the report does not list a landing that is not between" "$(grep -c 'base$' "$work/out")" 0
check "the runner pushes nothing: trunk is the head of the lander" "$(head_sha)" "$h2"

land c
land d
h4=$(head_sha)
h3=$(git --git-dir="$work/remote.git" rev-parse "$trunk~1")
STUB_RED=xp watch_run
wait_for "$h4"
check "two landings in a row: only the newest head runs" "$(test -e "$state/runs/$h3" && echo ran)" ""
check "the newest head is red" "$(cat "$state/runs/$h4/result")" red
watch_run --report
check "a cell that was red on the run before is still red, not new" "$(grep -c '^still red: xp$' "$work/out")" 1
check "no new red cell on the run after" "$(grep -c '^new red' "$work/out")" 0

land e
h5=$(head_sha)
watch_run
wait_for "$h5"
check "a green head after a red one is green" "$(cat "$state/runs/$h5/result")" green
check "a green head is the last green head" "$(cat "$state/last-green")" "$h5"

land f
h6=$(head_sha)
mkfifo "$work/hold"
STUB_HOLD="$work/hold" watch_run
land g
h7=$(head_sha)
watch_run
check "a run in progress: the next head waits, it says so" "$(grep -c 'in progress' "$work/out")" 1
check "a run in progress: no second run starts" "$(test -e "$state/runs/$h7" && echo started)" ""
timeout 10 tee "$work/hold" <<<go >/dev/null
wait_for "$h6"
check "the run in progress ends" "$?" 0
watch_run
wait_for "$h7"
check "after it the newest head runs" "$(cat "$state/runs/$h7/result")" green

check "the full run of the last head passes --jobs 4 when TRUNK_WATCH_JOBS is unset" \
    "$(grep -- '--keep-going' "$work/log" | tail -n 1 | grep -c -- '--jobs 4')" 1

logrow() {
    local t
    t=$(git --git-dir="$work/remote.git" rev-parse "$1^{tree}")
    git -C "$work/seed" fetch -q origin claude/session-log
    git -C "$work/seed" checkout -q -B claude/session-log origin/claude/session-log
    printf '2026-12-10T00:00:00Z\t%s\t%s\tolder-box\tfull\tall\tgreen\t100\tnproc=4\n' "$1" "$t" \
        >>"$work/seed/reports/gate-runs.tsv"
    git -C "$work/seed" add reports/gate-runs.tsv
    git_as -C "$work/seed" commit -q -m "row $1"
    git -C "$work/seed" push -q origin claude/session-log
    git -C "$work/seed" checkout -q "$trunk"
}
land z
hz=$(head_sha)
logrow "$hz"
state=$work/state-new1
n=$(wc -l <"$work/log")
watch_run
check "an empty state directory: a head with a full green row in gate-runs.tsv already ran" "$(grep -c 'already run' "$work/out")" 1
check "an empty state directory: that head does not run again" "$(wc -l <"$work/log")" "$n"
land w
land y
hy=$(head_sha)
state=$work/state-new2
watch_run
wait_for "$hy"
check "an empty state directory: the base is the last green head of gate-runs.tsv" \
    "$(grep -- '--keep-going' "$work/log" | tail -n 1 | grep -c -- "--base $hz")" 1
land x
hx=$(head_sha)
TRUNK_WATCH_JOBS=2 watch_run
wait_for "$hx"
check "TRUNK_WATCH_JOBS=2 passes --jobs 2" "$(grep -- '--keep-going' "$work/log" | tail -n 1 | grep -c -- '--jobs 2')" 1

check "the script never pushes" "$(grep -cE 'git[^|]* push' "$watch")" 0
check "the script never reverts or resets the remote" "$(grep -cE 'git[^|]* (revert|reset --hard origin|push)' "$watch")" 0

[ "$failures" = 0 ] || {
    echo "FAIL: $failures checks of trunk-watch-selftest"
    exit 1
}
echo "ok: trunk-watch-selftest"
