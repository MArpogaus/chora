#!/bin/bash
# Selftest of the persona session (tests/persona/session.sh): the programs
# that a click can run on a host (systemctl, wpctl, grim, loginctl) are
# stand-ins in the PATH of the session and write `NAME ARGS` to
# PERSONA_CALLS, so a persona that picks Stand By never suspends the host;
# a session can have a second look (FLAVOR+FLAVOR); the client persona-check
# has the grants that tests/persona/check.py needs. A green gate leaves
# nothing of its session behind.
#
# Usage: tests/persona-selftest.sh   BIN: the binaries (default target/debug)
set -u
. "$(dirname "$0")/gate-lib.sh"
. "$repo/tests/persona-lib.sh"
need jq
need_bins chora choractl chora-mc chora-tiling chora-assistant chora-xp chora-notify chora-probe

out=$(python3 -I "$repo/tests/persona/test_check.py" 2>&1) || fail "the selftest of check.py is red: $out"
ok "check.py: its contracts and reads on planted snapshots"

out=$(python3 -I "$repo/tests/persona/test_act_wait.py" 2>&1) || fail "the selftest of the wait of act.py is red: $out"
ok "act.py: a slow check does not hold the persona, every check runs, an input waits for the checks before it"

persona_dir persona-selftest

kept=$dir/kept
mkdir "$kept"
(
    tmp_dirs=()
    TMPDIR=$kept persona_dir gate
    : >"$dir.out"
    : >"$dir.err"
    gate_cleanup 0
)
[ -z "$(ls -A "$kept")" ] || fail "a green gate leaves files of its persona session: $(ls -A "$kept")"
ok "a green gate leaves nothing of its persona session"

start() {
    PERSONA_STAND_INS=${stand_ins-all} PERSONA_DIR=$dir CHORA_BIN=$bin "$repo/tests/persona/session.sh" "$@" >"$dir.out" 2>"$dir.err" &
    persona_up "the session $*"
}

start mc
grep -qzx -- --test-injected-press-is-real "/proc/$(env_of CHORA_CORE_PID)/cmdline" ||
    fail "the core does not take the input of a persona as the act of a person: the chat would get no key"
ok "the input of a persona counts as the act of a person"
calls=$(env_of PERSONA_CALLS)
session_path=$(env_of PATH)
display=$(basename "$(env_of CHORA_SOCKET)" .sock)
for what in systemctl wpctl grim loginctl notify-send; do
    found=$(PATH=$session_path command -v "$what" || true)
    case $found in
    "$dir"/fake/*) ;;
    *) fail "$what in the PATH of the session is $found, not a stand-in of the session" ;;
    esac
done
core_path=$(tr '\0' '\n' <"/proc/$(env_of CHORA_CORE_PID)/environ" | sed -n 's/^PATH=//p')
case $core_path in
"$dir"/fake:*) ;;
*) fail "the PATH of the core, which starts the programs of a click, is $core_path" ;;
esac
ok "systemctl, wpctl, grim, loginctl and notify-send are stand-ins, first in the PATH of the core"

: >"$calls"
PATH=$session_path systemctl suspend || fail "the stand-in systemctl failed"
grep -qx 'systemctl suspend' "$calls" || fail "systemctl suspend did not reach PERSONA_CALLS: $(cat "$calls")"
ok "systemctl suspend reaches the stand-in"
volume=$(PATH=$session_path wpctl get-volume @DEFAULT_AUDIO_SINK@)
[ "$volume" = "Volume: 0.50" ] || fail "wpctl get-volume answered '$volume'"
PATH=$session_path wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%+
grep -qx 'wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%+' "$calls" || fail "wpctl did not reach PERSONA_CALLS: $(cat "$calls")"
volume=$(PATH=$session_path wpctl get-volume @DEFAULT_AUDIO_SINK@)
[ "$volume" = "Volume: 0.55" ] || fail "wpctl get-volume after 5%+ answered '$volume', the set value is lost"
PATH=$session_path wpctl set-volume -l 1.0 @DEFAULT_AUDIO_SINK@ 10%-
volume=$(PATH=$session_path wpctl get-volume @DEFAULT_AUDIO_SINK@)
[ "$volume" = "Volume: 0.45" ] || fail "wpctl get-volume after 10%- answered '$volume'"
printf 'alpha\nbeta\n' | PATH=$session_path timeout 2 fuzzel --dmenu >/dev/null 2>&1
grep -qx 'fuzzel-first-row alpha' "$calls" || fail "the stand-in of fuzzel did not log the first row: $(cat "$calls")"
PATH=$session_path XDG_RUNTIME_DIR=$(env_of XDG_RUNTIME_DIR) WAYLAND_DISPLAY=$display grim "$dir/shot.png"
[ -e "$dir/shot.png" ] || fail "grim wrote no file"
grep -qx "grim $dir/shot.png" "$calls" || fail "grim did not reach PERSONA_CALLS: $(cat "$calls")"
PATH=$session_path wpctl set-volume @DEFAULT_AUDIO_SINK@ 80%
volume=$(PATH=$session_path wpctl get-volume @DEFAULT_AUDIO_SINK@)
[ "$volume" = "Volume: 0.80" ] || fail "wpctl get-volume answered '$volume' after set-volume 80%, not the level that was set"
PATH=$session_path wpctl set-mute @DEFAULT_AUDIO_SINK@ 1
volume=$(PATH=$session_path wpctl get-volume @DEFAULT_AUDIO_SINK@)
[ "$volume" = "Volume: 0.80 [MUTED]" ] || fail "wpctl get-volume answered '$volume' after set-mute 1"
PATH=$session_path wpctl set-mute @DEFAULT_AUDIO_SINK@ 0
PATH=$session_path wpctl set-volume @DEFAULT_AUDIO_SINK@ 5%-
volume=$(PATH=$session_path wpctl get-volume @DEFAULT_AUDIO_SINK@)
[ "$volume" = "Volume: 0.75" ] || fail "wpctl get-volume answered '$volume' after set-volume 5%-"
ok "wpctl answers and logs, keeps the level and the mute, grim writes its file and logs"

mapfile -d '' core_env <"/proc/$(env_of CHORA_CORE_PID)/environ"
host_before=$(find "$HOME" -path '*Screenshots/*.png' 2>/dev/null | sort)
env "${core_env[@]}" WAYLAND_DISPLAY="$display" sh "$repo/flavors/shared/screenshot.sh" >/dev/null 2>&1
shot=$(find "$dir" -path '*Screenshots/*.png' | head -n1)
host_new=$(find "$HOME" -path '*Screenshots/*.png' 2>/dev/null | sort | comm -13 <(echo "$host_before") - | head -n1)
[ -n "$shot" ] || fail "screenshot.sh wrote no file under $dir (new on the host: ${host_new:-none})"
[ -z "$host_new" ] || fail "screenshot.sh wrote $host_new on the host"
ok "screenshot.sh in the environment of the core writes under the session directory"

grants=$(admin grants)
for method in screen.capture methods.call; do
    echo "$grants" | jq -e --arg m "$method" '.["persona-check"] // [] | index($m)' >/dev/null ||
        fail "persona-check has no grant of $method: $grants"
done
echo "$grants" | jq -e '.["persona-check"] // [] | index("input.inject") | not' >/dev/null ||
    fail "persona-check may inject input"
ok "persona-check has screen.capture and methods.call, not input.inject"

stop_session
rm -rf "$dir"
mkdir "$dir"
start mc+tiling
client_names() {
    python3 -I -c '
import sys
sys.path.insert(0, sys.argv[1] + "/tests/acts")
from harness import Core
print(" ".join(sorted(c["name"] for c in Core(sys.argv[2], name="selftest").call("clients.list"))))
' "$repo" "$(env_of CHORA_SOCKET)"
}
until_ok "client_names | grep -qw mc && client_names | grep -qw tiling" 80 ||
    fail "mc+tiling: the clients are $(client_names)"
[ "$(env_of PERSONA_FLAVORS)" = "mc+tiling" ] || fail "PERSONA_FLAVORS is '$(env_of PERSONA_FLAVORS)'"
ok "mc+tiling starts both looks"
stop_session

rm -rf "$dir"
mkdir "$dir"
CHORA_TEST_FLAGS=--test-injected-press-is-real start tiling+xp
until_ok "client_names | grep -qw xp && client_names | grep -qw tiling" 80 ||
    fail "tiling+xp: the clients are $(client_names)"
until_ok "admin state tiling >/dev/null 2>&1 && admin state xp >/dev/null 2>&1" 80 ||
    fail "tiling+xp: a look does not answer state.get"
claims=$(admin query '*' | jq -c '[.[] | select(.claim) | {owner, claim}]')
jq -e '
    (map(select(.owner == "tiling")) | first | .claim) as $a
    | (map(select(.owner == "xp")) | first | .claim) as $b
    | ($a != null and $b != null)
      and ($a[0] + $a[2] <= $b[0] or $b[0] + $b[2] <= $a[0]
           or $a[1] + $a[3] <= $b[1] or $b[1] + $b[3] <= $a[1])' <<<"$claims" >/dev/null ||
    fail "tiling+xp: the claims of the two looks overlap, so the second look draws over the tags of the first: $claims"
ok "tiling+xp: each look has its own claim (xp does not draw over tag 1 of tiling)"
sleep 3
PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/act.py" key Super+Return >/dev/null || fail "tiling+xp: Super+Return failed"
until_ok "admin query kind:surface | jq -e 'length > 0' >/dev/null" 80 || fail "tiling+xp: Super+Return opened no window"
owner=$(admin query kind:surface | jq -r '.[0].owner')
[ "$owner" = tiling ] || fail "tiling+xp: Super+Return opened a window of $owner, not of tiling (the first look)"
admin state tiling | jq -e '.windows | length == 1 and (.[0].floating | not)' >/dev/null ||
    fail "tiling+xp: tiling shows no tile: $(admin state tiling | jq -c .windows)"
ok "tiling+xp: Super+Return opens a tile of tiling, the first look"
stop_session

rm -rf "$dir"
mkdir "$dir"
start xp
calls=$(env_of PERSONA_CALLS)
session_path=$(env_of PATH)
mapfile -d '' core_env <"/proc/$(env_of CHORA_CORE_PID)/environ"
state() { admin call xp state.get '{}'; }
wayland=$(sed -n 's/^WAYLAND_DISPLAY=//p' "$dir/headless.out")
run_in_session() { PATH=$session_path WAYLAND_DISPLAY=$wayland admin run "$@" >/dev/null; }
until_ok "state >/dev/null 2>&1" 80 || fail "the look xp does not answer state.get"

shared=$(printf '%s\n' "${core_env[@]}" | sed -n 's/^CHORA_SHARED_DIR=//p')
[ -n "$shared" ] || fail "the core has no CHORA_SHARED_DIR: the look cannot find power.sh and screenshot.sh"
for script in power.sh screenshot.sh; do
    [ -f "$shared/$script" ] || fail "$shared has no $script"
done
case $shared in
"$repo"/*) fail "CHORA_SHARED_DIR $shared is in the checkout, not installed like a package" ;;
esac
found=$(PATH=$session_path command -v swaylock || true)
case $found in
"$dir"/fake/*) ;;
*) fail "swaylock in the PATH of the session is '$found', not a stand-in" ;;
esac
: >"$calls"
env "${core_env[@]}" sh "$shared/power.sh" lock || fail "power.sh lock failed"
grep -Eq '^(swaylock|loginctl lock-session)' "$calls" || fail "power.sh lock left no mark in PERSONA_CALLS: $(cat "$calls")"
ok "shared scripts installed under the session, lock leaves a mark"

run_in_session swaylock -f
until_ok "state | jq -e 'any(.windows[]; .title == \"Screen locked\")' >/dev/null" 40 ||
    fail "swaylock draws no lock: $(state | jq -c '[.windows[].title]')"
until_ok "state | jq -e 'any(.windows[]; .title == \"Screen locked\") | not' >/dev/null" 60 ||
    fail "the lock of the stand-in stays: $(state | jq -c '[.windows[].title]')"
ok "swaylock stand-in draws a visible lock and goes"

found=$(PATH=$session_path command -v mousepad || true)
case $found in
"$dir"/fake/*) ;;
*) fail "mousepad in the PATH of the session is '$found', not a stand-in" ;;
esac
lag_file=$dir/row-lag
echo "${PERSONA_ROW_LAG:-3}" >"$lag_file"
row_lag() {
    local n
    n=$(cat "$lag_file")
    case $1 in xp-start-*) n=0 ;; esac
    if [ "$n" -gt 0 ]; then
        echo $((n - 1)) >"$lag_file"
        jq -c 'map(del(.rects))'
    else
        cat
    fi
}
click_node() {
    local at cx cy
    until_ok "at=\$(admin query 'id:$1' | row_lag '$1' | jq -er '.[0].rects | to_entries[0].value | \"\\(.[0] + .[2] / 2 | floor) \\(.[1] + .[3] / 2 | floor)\"' 2>/dev/null)" 40 ||
        { echo "row $1 not shown: no rect" >&2; return 1; }
    read -r cx cy <<<"$at"
    PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/act.py" click "$cx" "$cy" >/dev/null
}
click_node xp-start-HEADLESS-1 || fail "no Start button"
notepad=
until_ok "notepad=\$(admin query '*' | jq -r '.[] | select(.meta.text == \"Notepad\") | .id' | head -n1); [ -n \"\$notepad\" ]" 40 ||
    fail "the Start menu has no Notepad"
click_node "$notepad" || fail "no click on Notepad"
until_ok "state | jq -e 'any(.windows[]; .title == \"Untitled - Notepad\")' >/dev/null" 40 ||
    fail "mousepad shows no window titled Untitled - Notepad: $(state | jq -c '[.windows[].title]')"
ok "mousepad stand-in starts a window Untitled - Notepad"
PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/act.py" type "a note for Erika" >/dev/null || fail "act.py type failed"
PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/act.py" key Return >/dev/null || fail "act.py key failed"
until_ok "grep -q 'a note for Erika' '$dir/notepad.txt'" 40 ||
    fail "the Notepad stand-in took no typed text: $(cat "$dir/notepad.txt" 2>&1)"
ok "mousepad stand-in takes the text that is typed"

run_in_session xdg-open "$dir/a picture.png"
until_ok "state | jq -e 'any(.windows[]; .title == \"a picture.png\")' >/dev/null" 40 ||
    fail "xdg-open shows no window for the file: $(state | jq -c '[.windows[].title]')"
ok "xdg-open stand-in shows a window with the name of the file"
run_in_session persona-probe
until_ok "state | jq -e 'any(.windows[]; .title == \"Probe window\")' >/dev/null" 40 ||
    fail "persona-probe shows no window titled Probe window: $(state | jq -c '[.windows[].title]')"
surface=$(state | jq -r '.windows[] | select(.title == "Probe window") | .surface')
rect() { state | jq -c --arg s "$surface" '.windows[] | select(.surface == $s) | .rect'; }
before=$(rect)
title=$(admin query "id:xp-title-$surface" | jq -er '.[0].rects | to_entries[0].value | "\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)"') ||
    fail "the probe window has no title bar node xp-title-$surface"
read -r tx ty <<<"$title"
PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/act.py" drag "$tx" "$ty" "$((tx + 300))" "$((ty + 150))" >/dev/null ||
    fail "act.py drag failed"
until_ok "[ \"\$(rect)\" != '$before' ]" 20 || fail "the probe window did not move: still $before"
ok "the probe window has a title bar and a drag moves it ($before to $(rect))"
PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/check.py" wait-app chora-probe 5 ||
    fail "check.py wait-app does not find the probe window in the scene"
msg=$(PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/check.py" wait-app no-such-app 1 2>&1) &&
    fail "check.py wait-app passed for an app that has no window"
case $msg in *"no window of no-such-app"*) ;; *) fail "check.py wait-app gave no message: $msg" ;; esac
ok "check.py wait-app finds the probe window and fails with a message for a missing one"
body=$(state | jq -r --arg s "$surface" '.windows[] | select(.surface == $s) | .rect | "\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)"')
read -r bx by <<<"$body"
PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/act.py" click "$bx" "$by" >/dev/null || fail "act.py click failed"
report=$(env_of PERSONA_PROBE)
[ -n "$report" ] || fail "session.env has no PERSONA_PROBE, the report of the probe window for T5"
until_ok "grep -q '^press ' '$report'" 40 ||
    fail "the report of the probe window shows no press after a click in it: $(cat "$report" 2>&1)"
ok "the probe window reports its presses to PERSONA_PROBE"

until_ok "[ \"\$(state | jq -r .helper)\" = idle ]" 40 || fail "the helper is $(state | jq -c .helper), not idle, before anything was said"
admin call voice agent '{"tool": "agent_say", "name": "atlas", "text": "hello"}' >/dev/null ||
    fail "the call agent_say failed"
until_ok "[ \"\$(state | jq -r .helper)\" = working ]" 20 || fail "the helper never worked after hello: $(state | jq -c .helper)"
until_ok "[ \"\$(state | jq -r .helper)\" = idle ]" 80 || fail "the helper did not rest again: $(state | jq -c .helper)"
jq -e 'any(.[]; .role == "agent" and (.text | length > 0))' "$dir/voice/entries.json" >/dev/null ||
    fail "no agent entry answers hello: $(cat "$dir/voice/entries.json")"
ok "the helper works on hello, rests and answers"

check_py() { PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/check.py" "$@"; }
check_py start || fail "check.py start failed"
if out=$(check_py end T7 2>&1); then fail "check.py end T7 gave a verdict without a begin: $out"; fi
case $out in *begin*) ;; *) fail "check.py end without a begin does not name the begin: $out" ;; esac
check_py begin || fail "check.py begin failed"
out=$(check_py end T7 2>&1) || fail "check.py end T7 is red with its own begin: $out"
if out=$(check_py end T7 2>&1); then fail "a second check.py end T7 reused the begin or the end of the goal before: $out"; fi
ok "check.py end holds each goal to its own begin and uses it up"

stop_session
rm -rf "$dir"
mkdir "$dir"
PERSONA_CHECK=1 start construct
PERSONA_ENV=$(env_of PERSONA_ENV)
export PERSONA_ENV
check() { python3 -I "$repo/tests/persona/check.py" "$@"; }
sleep 2
act key Super+c >/dev/null
until_ok "admin state xp >/dev/null 2>&1" 80 || fail "construct: the cube starts no xp"
sleep 4
act key Super+t >/dev/null
until_ok "admin query kind:surface | jq -e 'length > 0' >/dev/null" 80 || fail "construct: no terminal came"
check begin || fail "construct: check.py begin failed"
admin give xp --surface s1 >/dev/null || fail "construct: the give of s1 to xp failed"
until_ok "admin state xp | jq -e '.windows | length > 0' >/dev/null" 80 ||
    fail "construct: no window in the face of xp: $(admin state xp | jq -c .windows)"
act look >/dev/null
out=$(check end C2 2>&1 || true)
echo "$out" | grep -q '^task C2 pass' || fail "construct: C2 is red with a window in the xp face: $out"
echo "$out" | grep -E '^breach I[13] ' >/dev/null &&
    fail "construct: the checker reads no state of the xp child: $(echo "$out" | grep -E '^breach I[13] ' | head -n 3)"
ok "the checker counts the windows of the xp child of a cube as shown (no I1, no I3)"
python3 -I "$repo/tests/test_acts.py" WithChildren >/dev/null 2>"$dir/unit" ||
    fail "the checker reads a child that is no face manager, or shows a face behind the front: $(tail -n 5 "$dir/unit")"
ok "the checker reads a child only as a face manager, and shows only the front face (negative cases)"

stop_session
rm -rf "$dir"
mkdir -p "$dir/host"
printf '#!/bin/sh\n' >"$dir/host/mousepad"
chmod +x "$dir/host/mousepad"
stand_ins='' PATH=$dir/host:$PATH start tiling
found=$(PATH=$(env_of PATH) command -v mousepad || true)
[ "$found" = "$dir/host/mousepad" ] || fail "a person meets '$found' in the place of the mousepad of the machine"
found=$(PATH=$(env_of PATH) command -v systemctl || true)
[ "$found" = "$dir/fake/systemctl" ] || fail "with the real editor systemctl is '$found', not a stand-in"
ok "a person gets the editor of the machine, and systemctl stays a stand-in"

stop_session
ok "persona session"
