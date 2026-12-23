#!/bin/bash
# The cylinder (D76, beats 7 and 8 of the playbook): a ring of seats of its
# own in the space, beside the cube, that a person fills with panes.
#
# One session: the construct opens a cube of four xp faces, a probe window
# stands in the space, then
#   key      Super+Shift+C puts a cylinder of 8 seats two steps ahead of the
#            person; the cube, its faces and the window stay.
#   drag     a drag with the modifier puts the window on a card: it glides
#            there and has the size of the seat; a drag off the cylinder puts
#            it down with the size that it had before.
#   seat     `geometry.seat` puts the window on the front seat.
#   note     `pane.note` puts a fact on the next seat, which turns to the
#            front; its words are text nodes on the pane.
#   turn     Ctrl+Alt+Right turns the cylinder that the person looks at, and
#            not the cube; a click on a card turns that seat to the front.
#            Eight turns bring it round, and each pane is on its seat.
#   voice    the methods are tools of the voice agent, and its prompt has the
#            words for them.
#   despawn  `geometry.despawn` takes the cards away; the panes stay.
#
# Usage: tests/gate-cylinder.sh
#   BIN: directory with the binaries; SHOTS: a directory that keeps the captures
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-xp chora-probe
temp_config
work=$XDG_CONFIG_HOME
export PATH=$bin:$PATH
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}

call() { ctl call construct "$@"; }
inject() { echo "$1" | ctl inject >/dev/null || fail "inject $1"; }
key() { inject "[{\"shortcut\": {\"keys\": \"$1\"}}]"; }
nodes() { ctl query "id:$1" | jq length; }
box() { ctl query "id:$1" | jq -c '.[0].rects["HEADLESS-1"] // empty | map(round)'; }
centre_of() { box "$1" | jq -r '"\(.[0] + .[2] / 2 | round) \(.[1] + .[3] / 2 | round)"'; }
cube() { call cube.list 2>/dev/null; }
all_up() { cube | jq -e '(.faces | length) == 4 and all(.faces[]; .health == "up")' >/dev/null; }
spaces() { call construct.list; }
cylinder() { spaces | jq -c '.cylinders[0]'; }
front() { cylinder | jq .front; }
rests() { cylinder | jq -e '.turning == false' >/dev/null && [ "$(ctl call construct state.get 2>/dev/null | jq -c '.busy // []')" = '[]' ]; }
size() { pane "$1" | jq -c '.size | map(round)'; }
pane() { spaces | jq -c --arg n "$1" '.panes[] | select(.name == $n)'; }
seat_of() { cylinder | jq --arg n "$1" '.seats | index($n)'; }
near() { jq -ne --argjson a "$1" --argjson b "$2" --argjson by "$3" '[range(4)] | all(.[]; ($a[.] - $b[.] | fabs) <= $by)' >/dev/null; }
sits() {
    local seat here card
    seat=$(seat_of "$1")
    here=$(box "$2")
    card=$(box "construct-cylinder-cylinder-$seat")
    [ -n "$here" ] && [ -n "$card" ] && near "$here" "$card" 6
}
end_managers() {
    local p
    for p in $(pgrep -f "chora-xp --output" || true); do
        ! grep -qz "CHORA_SOCKET=$CHORA_SOCKET" "/proc/$p/environ" 2>/dev/null || kill "$p"
    done
}
drag() {
    local steps
    steps=$(jq -nc --argjson a "[$1, $2]" --argjson b "[$3, $4]" '
        [{key: {key: "Super_L", state: "pressed"}}, {pointer_move: {position: $a}}, {button: {state: "pressed", hold: true}}]
        + [range(1; 13) as $k | {pointer_move: {position: [$a[0] + ($b[0] - $a[0]) * $k / 12, $a[1] + ($b[1] - $a[1]) * $k / 12]}}]')
    inject "$steps"
    settle
    inject '[{"button": {"state": "released"}}, {"key": {"key": "Super_L", "state": "released"}}]'
}
shot() {
    settle
    [ -z "${SHOTS:-}" ] || ctl capture "$SHOTS/cylinder-$1.png" >/dev/null
}
mcp_tools() {
    python3 -I -c '
import sys
sys.path.insert(0, sys.argv[1])
from gate_mcp import Mcp
mcp = Mcp()
for tool in mcp.request("tools/list")["tools"]:
    print(tool["name"])
mcp.server.kill()' "$repo/tests"
}

mkdir -p "$work/chora"
printf 'cube_manager: chora-xp\ntest_accept_injected_keys: true\n' >"$work/chora/chora-construct.yaml"
session_start 1280x800 -- "$bin/chora-construct"
trap 'status=$?; end_managers; gate_cleanup $status' EXIT
grant input.inject screen.capture
ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
"$bin/chora-probe" window 40 120 200 --report >"$work/probe.log" 2>&1 &
pids+=($!)
until_ok '[ "$(spaces | jq ".panes | length")" = 1 ]' 80 || fail "the window came to no pane: $(spaces)"
name=$(spaces | jq -r '.panes[0].name')
node=construct-pane-$(spaces | jq -r '.panes[0].surface')
call cube.open >/dev/null || fail "cube.open"
until_ok all_up 120 || fail "the xp faces are not up: $(cube)"
key Alt+Escape
until_ok '[ "$(cube | jq -r .mode)" = navigate ]' 40 || fail "no step back from the cube: $(cube)"
settle
was=$(size "$name")

key Super+Shift+c
until_ok '[ "$(cylinder)" != null ] && rests' 60 || fail "key: no cylinder came: $(spaces)"
[ "$(cylinder | jq -c '[.name, (.seats | length)]')" = '["cylinder",8]' ] || fail "key: $(cylinder)"
[ "$(cube | jq -c '[(.faces | length), .mode]')" = '[4,"navigate"]' ] || fail "key: the cube changed: $(cube)"
[ -n "$(pane "$name")" ] || fail "key: the window lost its pane"
[ -n "$(box "construct-cylinder-cylinder-$(front)")" ] || fail "key: the front card does not show"
shot key
ok "key: Super+Shift+C puts a cylinder of 8 seats into the space, the cube and the window stay"

answer=$(call geometry.seat "{\"pane\": \"$name\"}") || fail "geometry.seat: $answer"
until_ok "rests && sits $name $node" 60 || fail "seat: $name does not lie on its card: $(box "$node") $(cylinder)"
[ "$(size "$name")" = '[960,600]' ] || fail "seat: the size is $(pane "$name")"
shot seat
ok "seat: geometry.seat puts the window on the front seat, in the size of the seat"

read -r x y <<<"$(centre_of "$node")"
drag "$x" "$y" 40 700
until_ok "[ \"\$(seat_of $name)\" = null ] && rests" 60 || fail "drag: the window did not leave its seat: $(cylinder)"
[ "$(size "$name")" = "$was" ] || fail "drag: put down it is $(size "$name"), before the seat it was $was"
read -r x y <<<"$(centre_of "$node")"
read -r tx ty <<<"$(centre_of "construct-cylinder-cylinder-$(front)")"
drag "$x" "$y" "$tx" "$ty"
until_ok "rests && sits $name $node" 60 || fail "drag: the window did not take the seat: $(box "$node") $(cylinder)"
shot drag
ok "drag: a drag takes the window off its seat with the size of before, and puts it on a card"

answer=$(call pane.note '{"title": "One scene", "text": "Every window is a node of one scene.", "onto": "cylinder"}') || fail "pane.note: $answer"
note=$(echo "$answer" | jq -r .name)
until_ok "rests && sits '$note' 'construct-note-$note'" 60 || fail "note: it does not lie on its card: $(cylinder)"
[ "$(front)" = "$(echo "$answer" | jq .seat)" ] || fail "note: its seat is not at the front: $(cylinder)"
[ "$(ctl query "id:construct-words-$note-title" | jq -r '.[0].text')" = "One scene" ] || fail "note: no title on the pane"
shot note
ok "note: pane.note puts a fact on the next seat and turns it to the front"

at=$(front)
faces=$(cube | jq .front)
for _ in $(seq 8); do
    now=$(front)
    key Ctrl+Alt+Right
    until_ok "[ \"\$(front)\" != $now ] && rests" 40 || fail "turn: Ctrl+Alt+Right did not turn it: $(cylinder)"
done
[ "$(front)" = "$at" ] || fail "turn: 8 turns end on seat $(front), not $at"
[ "$(cube | jq .front)" = "$faces" ] || fail "turn: the cube turned too"
sits "$note" "construct-note-$note" || fail "turn: the note left its seat"
card=construct-cylinder-cylinder-$(((at + 7) % 8))
[ "$(seat_of "$name")" != $(((at + 7) % 8)) ] || card=construct-cylinder-cylinder-$(((at + 1) % 8))
read -r x y <<<"$(centre_of "$card")"
inject "[{\"pointer_move\": {\"position\": [$x, $y]}}, {\"click\": {}}]"
until_ok "[ \"\$(front)\" = ${card##*-} ] && rests" 40 || fail "turn: a click on $card did not turn it: $(cylinder)"
ok "turn: the turn keys turn the cylinder ahead and not the cube, a click turns a card to the front"

tools=$(mcp_tools) || fail "no tools of the MCP client"
for need in geometry.spawn geometry.seat geometry.turn geometry.despawn pane.note; do
    echo "$tools" | grep -qx "construct.$need" || fail "voice: the tools of the agent lack $need"
done
prompt=$repo/services/voice/src/prompt.md
for words in '"add a cylinder" or' 'geometry.seat with the name' 'pane.note with a title'; do
    grep -q "$words" "$prompt" || fail "voice: the prompt lacks $words"
done
ok "voice: the methods of the cylinder are tools of the agent with words in its prompt"

call geometry.despawn >/dev/null || fail "geometry.despawn"
until_ok '[ "$(spaces | jq ".cylinders | length")" = 0 ]' 40 || fail "despawn: $(spaces)"
[ "$(nodes construct-cylinder-cylinder-0)" = 0 ] || fail "despawn: a card stays"
[ -n "$(pane "$name")" ] && [ -n "$(pane "$note")" ] || fail "despawn: a pane went: $(spaces)"
shot despawn
ok "despawn: the cylinder goes, its panes stay in the space"
