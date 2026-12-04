#!/bin/bash
# Gate of the remote and mouse path of chora-mc (RC bar: remote and mouse are a
# full second path; no stray keys into clients), run with the hands of a persona
# (tests/persona/act.py: a look, then keys and clicks in the pixels of that
# look) on a private headless session of the mc look, where an injected press
# is an act of the person. Each cell starts a session of its own.
#
#   programs-click  a click on the Programs door of the column, in the pixels
#                   of a look at 1280x800 and at 2560x1440@2 (the scales of
#                   swarm-7), opens the launcher: a fuzzel on the screen
#                   (mc-66)
#
#   foot-keys       a program that the Programs door started has a page that holds
#                   the keyboard as the page of a plain turn does: Up and Down
#                   never reach the program as raw escapes, Left and Escape go
#                   back, the key list names the plain arrows, and Return
#                   gives the keyboard to the program (mc-65)
#
#   chat-esc        the chat that shows "Esc Close" closes by Escape also after
#                   a click on the page took the keyboard from its field,
#                   opened by Super+a and by a click on the Chat door; the
#                   page then holds the keyboard (mc-67)
#
#   doors-keys      from the overview, with arrows, Return and Escape only, Down
#                   reaches the Programs door (its mark shows), Return opens the
#                   launcher, Down four more times reaches Volume, Right and
#                   Left raise and lower it, Up goes back up the doors and
#                   Escape leaves them (mc-68)
#
#   foot-typing     a program that Super+Space started has the keyboard at once:
#                   text typed right after the start reaches it (mc-65, r2)
#
# Usage: tests/gate-mc-remote.sh   BIN: directory with the binaries
#   CELLS  a regex of the cells (default all)
# shellcheck disable=SC2016
set -u
. "$(dirname "$0")/gate-lib.sh"
need python3
need_fuzzel 1.11
need jq
need foot
need_bins chora choractl chora-mc chora-assistant chora-probe

act() { PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/act.py" "$@"; }
env_of() { sed -n "s/^$1=//p" "$dir/session.env"; }
admin() {
    CHORA_SOCKET=$(env_of CHORA_SOCKET) XDG_RUNTIME_DIR=$(env_of XDG_RUNTIME_DIR) "$bin/choractl" "$@"
}
launcher_up() { XDG_RUNTIME_DIR=$(env_of XDG_RUNTIME_DIR) session_pids -x fuzzel >/dev/null; }
launcher_down() { ! launcher_up; }
current() { admin call mc scene.list '{}' | jq -r '.current'; }
texts() { admin query "owner:mc kind:text" | jq -r '.[] | select(.visible and (.rects | length) > 0) | .text'; }
spid=
dir=
stop_session() {
    [ -z "$spid" ] || {
        "$repo/tests/persona/session.sh" --stop "$dir/session.env" >/dev/null 2>&1
        wait "$spid" 2>/dev/null
        spid=
    }
}
trap 'status=$?; stop_session; gate_cleanup $status' EXIT

start_session() {
    dir=$(mktemp -d /tmp/mc-remote.XXXXXX)
    tmp_dirs+=("$dir")
    mkdir -p "$dir/data/applications" "$dir/config/chora"
    printf 'theme: dark\ntest_accept_injected_keys: true\n' >"$dir/config/chora/chora-mc.yaml"
}
run_session() {
    local size=$1 what=$2
    (
        export XDG_CACHE_HOME=$dir/cache
        PERSONA_DIR=$dir CHORA_BIN=$bin CHORA_TEST_FLAGS=--test-injected-press-is-real exec "$repo/tests/persona/session.sh" mc "$size" >"$dir.out" 2>"$dir.err"
    ) &
    spid=$!
    until_ok "grep -q '^PERSONA_ENV=' '$dir.out'" 200 || fail "$what: the session did not start: $(cat "$dir.err")"
    admin grant choractl screen.capture >/dev/null || fail "$what: grant of the capture"
    until_ok 'door doors-programs >/dev/null' 120 || fail "$what: the column shows no Programs door"
    pace 1
}

door() {
    admin query "owner:mc kind:rect" | jq -er --arg s "-$1-hit" '[.[] | select(.visible and (.id | endswith($s))
        and (.rects | length) > 0) | .rects | to_entries[0].value][0] // empty | "\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)"'
}

click_door() {
    local at x y scale
    at=$(door "$1") || return 1
    act look --max-side 1280 >/dev/null || return 1
    scale=$(jq -r .scale "$dir/last_look.json")
    read -r x y <<<"$at"
    act click "$(python3 -c "print($x * $scale)")" "$(python3 -c "print($y * $scale)")" >/dev/null
}

on_screen() {
    local after=$dir/after.png n info w h
    info=$(admin capture "$after") || return 1
    w=$(jq -r .width <<<"$info")
    h=$(jq -r .height <<<"$info")
    n=$(python3 -I "$repo/tests/capture-diff.py" "$1" "$after" $((w * 3 / 10)) $((h / 5)) $((w * 6 / 10)) $((h * 6 / 10)))
    [ "$n" != 0 ] && [ "$n" != size ]
}

cell_programs_click() {
    local size what base
    for size in 1280x800 2560x1440@2; do
        what="programs-click at $size"
        start_session
        run_session "$size" "$what"
        base=$dir/base.png
        admin capture "$base" >/dev/null || fail "$what: capture before"
        click_door doors-programs || fail "$what: click on Programs"
        until_ok launcher_up 80 || fail "$what: no launcher after a click on Programs (mc-66)"
        until_ok 'on_screen "$base"' 40 || fail "$what: the launcher process runs but nothing is drawn (mc-66)"
        act key Escape >/dev/null || fail "$what: Escape"
        until_ok launcher_down 40 || fail "$what: the launcher stays open after Escape"
        ok "$what: a click on Programs opens the launcher, Escape closes it"
        stop_session
    done
}

keycat() {
    local keys=$dir/keys.out
    : >"$keys"
    printf '#!/bin/sh\nstty raw -echo\nexec cat >"%s"\n' "$keys" >"$dir/keycat.sh"
    printf '[Desktop Entry]\nType=Application\nName=Keycat\nExec=foot --app-id=keycat sh %s\n' "$dir/keycat.sh" >"$dir/data/applications/keycat.desktop"
}
window_of() { admin call mc state.get '{}' | jq -e --arg s "$1" '.windows[] | select(.scene == $s)' >/dev/null; }
plain_list() { texts | grep -qE '^←.*→$'; }

cell_foot_keys() {
    local what=foot-keys keys
    start_session
    keycat
    keys=$dir/keys.out
    run_session 1280x800 "$what"
    click_door doors-programs || fail "$what: click on Programs"
    until_ok launcher_up 80 || fail "$what: no launcher"
    pace 1
    act type Keycat >/dev/null || fail "$what: type"
    pace 1
    act key Return >/dev/null || fail "$what: Return"
    until_ok '[ "$(current)" = keycat ] && window_of keycat' 120 || fail "$what: the program of the launcher has no page: $(current)"
    pace 2
    until_ok plain_list 40 || fail "$what: the page of the program does not name the plain arrows (mc-65): $(texts | grep -F '←' | tr '\n' '|')"
    act key Up >/dev/null
    act key Down >/dev/null
    pace 1
    [ ! -s "$keys" ] || fail "$what: Up and Down reached the program as raw escapes (mc-65): $(od -An -c "$keys" | tr -s ' ' | tr '\n' ' ')"
    act key Left >/dev/null
    until_ok '[ "$(current)" != keycat ]' 40 || fail "$what: Left does nothing on the page of the program (mc-65)"
    [ ! -s "$keys" ] || fail "$what: Left reached the program (mc-65): $(od -An -c "$keys" | tr -s ' ')"
    act key Right >/dev/null
    until_ok '[ "$(current)" = keycat ]' 40 || fail "$what: Right does not come back to the page of the program: $(current)"
    act key Escape >/dev/null
    until_ok '[ "$(current)" != keycat ]' 40 || fail "$what: Escape does nothing on the page of the program (mc-65)"
    [ ! -s "$keys" ] || fail "$what: Escape reached the program (mc-65): $(od -An -c "$keys" | tr -s ' ')"
    act key Right >/dev/null
    until_ok '[ "$(current)" = keycat ]' 40 || fail "$what: no page of the program for Return: $(current)"
    act key Return >/dev/null
    pace 1
    act type x >/dev/null
    until_ok 'grep -q x "$keys"' 40 || fail "$what: after Return the program gets no key (mc-42)"
    ok "$what: the arrows and Escape act on the page, the program gets keys after Return"
    stop_session
}

chat_open() { admin query "id:hud-chat" | jq -e '[.[] | select(.visible and (.rects | length) > 0)] | length > 0' >/dev/null; }
chat_closed() { ! chat_open; }

cell_chat_esc() {
    local what=chat-esc how
    start_session
    run_session 1280x800 "$what"
    for how in keys door; do
        case $how in
        keys) act key Super+a >/dev/null || fail "$what: Super+a" ;;
        door) click_door chat-door || fail "$what: click on the Chat door" ;;
        esac
        until_ok chat_open 40 || fail "$what: the chat does not open by $how"
        pace 1
        act click 400 400 >/dev/null || fail "$what: click on the page"
        pace 1
        act key Escape >/dev/null || fail "$what: Escape"
        until_ok chat_closed 40 || fail "$what: Escape does not close the chat after a click on the page, opened by $how (mc-67)"
        act key Right >/dev/null || fail "$what: Right"
        until_ok '[ "$(current)" != agenda ]' 40 || fail "$what: after Escape the page does not hold the keyboard, opened by $how"
        act key Left >/dev/null || fail "$what: Left"
        until_ok '[ "$(current)" = agenda ]' 40 || fail "$what: Left does not come back to the agenda: $(current)"
    done
    ok "$what: Escape closes the chat after a click on the page, opened by keys and by the door"
    stop_session
}

mark_on() {
    admin query "owner:mc kind:rect" | jq -e --arg s "-doors-$1-mark" '[.[] | select((.id | endswith($s))
        and .opacity == 1 and (.rects | length) > 0)] | length > 0' >/dev/null
}
no_mark() { ! admin query "owner:mc kind:rect" | jq -e '[.[] | select((.id | test("-doors-.*-mark$")) and .opacity == 1 and (.rects | length) > 0)] | length > 0' >/dev/null; }
volume_calls() { grep -c "wpctl set-volume .*$1" "$(env_of PERSONA_CALLS)"; }

cell_doors_keys() {
    local what=doors-keys door raised
    start_session
    run_session 1280x800 "$what"
    act key Left >/dev/null || fail "$what: Left"
    until_ok '[ "$(current)" = overview ]' 40 || fail "$what: no overview by Left from the agenda: $(current)"
    pace 1
    act key Down >/dev/null || fail "$what: Down"
    until_ok 'mark_on programs' 40 || fail "$what: Down on the overview does not reach the Programs door (mc-68)"
    act key Return >/dev/null || fail "$what: Return"
    until_ok launcher_up 80 || fail "$what: Return on the Programs door does not open the launcher (mc-68)"
    pace 1
    act key Escape >/dev/null || fail "$what: Escape"
    until_ok launcher_down 40 || fail "$what: the launcher stays open after Escape"
    pace 1
    mark_on programs || fail "$what: the Programs door lost its mark with the launcher"
    for door in lock power screenshot volume; do
        act key Down >/dev/null || fail "$what: Down to $door"
        until_ok "mark_on $door" 40 || fail "$what: Down does not reach the $door door (mc-68)"
    done
    raised=$(volume_calls '%+')
    act key Right >/dev/null || fail "$what: Right"
    until_ok "[ \"\$(volume_calls '%+')\" -gt $raised ]" 40 || fail "$what: Right on the Volume door does not raise the volume (mc-68): $(cat "$(env_of PERSONA_CALLS)" | tr '\n' '|')"
    act key Left >/dev/null || fail "$what: Left"
    until_ok "[ \"\$(volume_calls '%-')\" -ge 1 ]" 40 || fail "$what: Left on the Volume door does not lower the volume (mc-68)"
    [ "$(current)" = overview ] || fail "$what: Left and Right on the Volume door turned the page: $(current)"
    act key Up >/dev/null || fail "$what: Up"
    until_ok 'mark_on screenshot' 40 || fail "$what: Up does not go back up the doors (mc-68)"
    act key Escape >/dev/null || fail "$what: Escape"
    until_ok no_mark 40 || fail "$what: Escape does not leave the doors (mc-68)"
    [ "$(current)" = overview ] || fail "$what: the Escape that left the doors went back a page: $(current)"
    act key Right >/dev/null || fail "$what: Right"
    until_ok '[ "$(current)" = agenda ]' 40 || fail "$what: after the doors Right does not turn the page: $(current)"
    ok "$what: the arrows reach the doors, Return acts, Left and Right set the volume, Escape leaves"
    stop_session
}

cell_foot_typing() {
    local what=foot-typing keys
    start_session
    keycat
    keys=$dir/keys.out
    run_session 1280x800 "$what"
    act key Super+space >/dev/null || fail "$what: Super+space"
    until_ok launcher_up 80 || fail "$what: no launcher"
    pace 1
    act type Keycat >/dev/null || fail "$what: type"
    pace 1
    act key Return >/dev/null || fail "$what: Return"
    until_ok '[ "$(current)" = keycat ] && window_of keycat' 120 || fail "$what: the program of the launcher has no page: $(current)"
    pace 2
    act type "echo ok" >/dev/null || fail "$what: type into the program"
    until_ok 'grep -q "echo ok" "$keys"' 40 || fail "$what: the text typed after a Super+Space start does not reach the program (mc-65): $(od -An -c "$keys" | tr -s ' ' | tr '\n' ' ')"
    ok "$what: a keyboard start gives the program the keyboard at once"
    stop_session
}

cells="programs_click foot_keys foot_typing chat_esc doors_keys"
for cell in $cells; do
    [[ "${cell//_/-}" =~ ${CELLS:-.} ]] || continue
    "cell_$cell"
done
