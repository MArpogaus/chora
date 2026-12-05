#!/bin/bash
# Gate of the handover into the cube (co-majors r1): no lost window, no
# stray keys.
#
# 1. co-83: two terminals that Super+T started in the empty space are
#    panes, each as large as the screen. Super+C stands the cube back with
#    both beside it; a step in with Return brings the camera to the front
#    face, where the panes would stand behind the face and show nowhere.
#    After the step in each of the two windows is a window of xp on a face
#    (the count per face is two in all) and has its entry in the taskbar of
#    xp (`open` of its state); no pane of the construct stays covered by
#    the face. The cell counts the windows before and after: two panes
#    before, two windows on faces after.
# 2. co-84: a terminal that fills the screen has the keyboard (Super+T
#    flew the camera into its pane, as the swarm did it). Super+C three
#    times is one toggle: stood back, into the face ahead, stood back
#    again; Super+T in the face starts a terminal. The construct binds
#    both, so a full-screen client sees neither key (the terminal reports
#    its keys to a file and holds no Super+C and no Super+T).
#
# 3. co-82: terminals started with Super+T while the cube stands back (the
#    overview) are on faces and in the taskbar after the step in (cell co82).
# 4. co-85: a step out of a pane and a step in again bring the keyboard back
#    to the window used before the step out: Super+T starts A, Super+T
#    starts B beside it, Alt+Escape and Return, and typed text lands in B.
# 5. co-86: a terminal started from the launcher while the camera is in
#    the pane of another one: within 500 ms of Alt+Escape no window stays
#    flat in front of the space (the view shows the space and its panes),
#    a pointer move changes nothing of that, and Return flies back into
#    the pane of the launched window.
# 6. co-88: on the start card, a click on its row Terminal starts a
#    terminal, and Super+Return starts one as Super+T does.
#
# 7. co-89: a window given to xp with Super+Alt+2 while xp runs on an
#    output of its own (the persona session construct+xp: two screens, the
#    construct on the first, xp on the second) is not lost: it exists, xp
#    owns it and shows it on its screen, and the construct, where the person
#    looks, says where it went (a notice), instead of the start card
#    "Nothing is open yet" and no word. A xp on the same screen needs no
#    notice (the window shows in front). The Terminal is a foot that starts
#    on its own: beside xp the injected Super+T of the walk starts none.
#
# 8. co-93: with xp beside the construct on the other screen (the same
#    session), the keys of the person at the construct, Super+F1 (the key
#    list), Super+T (a terminal) and Super+C (the cube), act in the
#    construct. Xp grabs them for its own screen; they must not open its
#    Help or a terminal there while the person looks at the construct.
#
# Every key goes the way of a person's key (`choractl inject` of the
# chord), not through a method of the construct. co-83 presses the second
# Super+T the moment the core gives the first terminal the keyboard, and
# no key may reach a terminal (each terminal writes its keys to a file of
# its own).
#
# Both at 1280x800 and at 2560x1440@2, the size of the swarm (SIZES).
#
# Usage: tests/gate-construct-handover.sh   BIN: directory with the binaries
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-xp chora-probe chora-notify
need foot
need jq
need_fuzzel 1.11
if [ -z "${HANDOVER_SIZE:-}" ]; then
    for size in ${SIZES:-1280x800 2560x1440@2}; do
        for cell in co83 co84 co82 co85 co86 co88; do
            HANDOVER_SIZE=$size HANDOVER_CELL=$cell "$0" || fail "cell $cell at $size"
        done
    done
    HANDOVER_SIZE=1280x800 HANDOVER_CELL=co89 HANDOVER_SESSION=1280x800,1280x800+1280+0 "$0" || fail "cell co89"
    HANDOVER_SIZE=1280x800 HANDOVER_CELL=co93 HANDOVER_SESSION=1280x800,1280x800+1280+0 "$0" || fail "cell co93"
    ok "no window is lost into the cube and no key reaches a full-screen client"
    exit 0
fi
temp_config
work=$XDG_CONFIG_HOME
export PATH=$bin:$PATH
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}

call() { ctl call construct "$@"; }
key() { echo "[{\"shortcut\": {\"keys\": \"$1\"}}]" | ctl inject >/dev/null || fail "inject $1"; }
virtuals() { ctl outputs | jq -r '[.[] | select(.virtual) | .name] | sort | join(" ")'; }
windows() { ctl query kind:surface | jq -r '[.[] | select(.surface.app_id == "term") | .owner] | group_by(.) | map("\(.[0]):\(length)") | join(" ")'; }
count_of() { windows | tr ' ' '\n' | sed -n "s/^$1://p" | head -n 1 | grep . || echo 0; }
on_faces() { ctl query kind:surface | jq -r '.[] | select(.surface.app_id == "term" and .owner == "xp") | (.rects | keys | join(","))'; }
taskbar() { ctl query owner:xp | jq -r '[.[].id | capture("^xp-task-(?<s>s[0-9]+)") | .s] | unique | length'; }

mkdir -p "$work/chora"
cat >"$work/chora/chora-construct.yaml" <<CONFIG
terminal: foot -a term -o pad=12x12 sh -c 'stty -icanon -echo; cat >>$work/typed.\$\$'
CONFIG
start() {
    session_start "${HANDOVER_SESSION:-$HANDOVER_SIZE}" -- "$bin/chora-construct"
    trap 'status=$?; end_cube_xp; gate_cleanup $status' EXIT
    grant input.inject screen.capture
    ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
}
pid_of() {
    python3 -I - "$CHORA_SOCKET" "$1" <<'EOF' | head -n 1
import os, sys
for pid in sorted(filter(str.isdigit, os.listdir("/proc")), key=int):
    try:
        cmd = open(f"/proc/{pid}/cmdline", "rb").read().split(b"\0")
        env = open(f"/proc/{pid}/environ", "rb").read().split(b"\0")
    except OSError:
        continue
    if cmd[0].endswith(sys.argv[2].encode()) and b"CHORA_SOCKET=" + sys.argv[1].encode() in env:
        print(pid)
EOF
}
end_cube_xp() {
    local xp
    xp=$(pid_of chora-xp)
    [ -z "$xp" ] || kill "$xp" 2>/dev/null
}
start
want_two() {
    until_ok 'test "$(count_of construct)" = 2' 80 || fail "$1: two Super+T started no two panes: $(windows)"
}

mode() { call cube.list 2>/dev/null | jq -r .mode; }
look_shown() { ctl query id:construct-look | jq -e '.[0].visible' >/dev/null; }
typed() { cat "$work"/typed.* 2>/dev/null | od -An -c | tr -d ' \n'; }
text() { echo "[{\"text\": {\"text\": \"$1\"}}]" | ctl inject >/dev/null || fail "inject text $1"; }
typed_in() { grep -l -F "$1" "$work"/typed.* 2>/dev/null | head -n 1; }
terms() { ctl query kind:surface | jq -r '[.[] | select(.surface.app_id == "term")] | length'; }
own_windows() { ctl query kind:surface | jq -r '[.[] | select(.owner == "construct")] | length'; }
at_front() { ctl query kind:surface | jq -r '[.[] | select(.parent == "construct-front") | .id] | join(" ")'; }

if [ "$HANDOVER_CELL" = co93 ]; then
    start_notify
    "$bin/chora-xp" --theme "$repo/flavors/xp/theme" --output HEADLESS-2 >"$work/xp.log" 2>&1 &
    pids+=($!)
    ctl wait id:xp-icons --timeout 20 >/dev/null || fail "co-93: xp does not start on HEADLESS-2: $(tail -n 3 "$work/xp.log")"
    settle
    help_shown() { ctl query id:construct-help | jq -e '.[0].opacity == 1' >/dev/null; }
    xp_help() { ctl query id:xp-dlg-help | jq -e 'length > 0' >/dev/null; }
    key Super+F1
    until_ok 'help_shown || xp_help' 60
    xp_help && fail "co-93: Super+F1 at the construct opened the Help of xp on the other screen and no key list here"
    help_shown || fail "co-93: Super+F1 at the construct shows no key list: [$(notices)]"
    key Escape
    until_ok '! help_shown' 40 || fail "co-93: Escape keeps the key list"
    key Super+c
    until_ok 'notices | grep -q .' 60 || fail "co-93: Super+C at the construct says nothing and opens no cube: mode [$(mode)]"
    before=$(terms)
    key Super+t
    until_ok "test \"\$(terms)\" -gt $before" 80 || fail "co-93: Super+T at the construct started no terminal of the construct: $(ctl query kind:surface | jq -c '[.[] | {id, owner}]')"
    [ "$(count_of construct)" = 1 ] || fail "co-93: the terminal of Super+T is not a pane of the construct: $(windows)"
    ok "co-93: Super+F1, Super+T and Super+C at the construct act at the construct with xp beside it, Super+C says: $(notices | head -n 1)"
    exit 0
fi

if [ "$HANDOVER_CELL" = co89 ]; then
    start_notify
    "$bin/chora-xp" --theme "$repo/flavors/xp/theme" --output HEADLESS-2 >"$work/xp.log" 2>&1 &
    pids+=($!)
    ctl wait id:xp-icons --timeout 20 >/dev/null || fail "co-89: xp does not start on HEADLESS-2: $(tail -n 3 "$work/xp.log")"
    foot -a term -o pad=12x12 cat >/dev/null 2>&1 &
    pids+=($!)
    until_ok 'test "$(count_of construct)" = 1' 80 || fail "co-89: the Terminal did not come to a pane: $(windows)"
    settle
    before=$(terms)
    key Super+Alt+2
    until_ok 'test "$(count_of xp)" = 1' 80 || fail "co-89: Super+Alt+2 gave the Terminal to no xp: $(windows)"
    [ "$(terms)" = "$before" ] || fail "co-89: a window is lost: $before before the give, $(terms) after"
    until_ok 'test "$(ctl query kind:surface | jq -r "[.[] | select(.owner == \"xp\" and .surface.app_id == \"term\" and (.rects.\"HEADLESS-2\" | length > 0))] | length")" = 1' 80 ||
        fail "co-89: the window of xp is not shown on its screen: $(ctl query kind:surface | jq -c '[.[] | {id, owner, rects}]')"
    until_ok 'notices | grep -q XP' 60 ||
        fail "co-89: the Terminal went to xp on the other screen and the construct, where the person looks, says nothing (start card and no notice): [$(notices)]"
    ! notices | grep -qi 'did not' || fail "co-89: the notice reads as a refusal: [$(notices)]"
    ok "co-89: the Terminal is with xp on its screen and the construct says so: $(notices | head -n 1)"
    exit 0
fi

if [ "$HANDOVER_CELL" = co84 ]; then
    key Super+t
    until_ok 'test "$(count_of construct)" = 1 && ! look_shown' 80 || fail "co-84: Super+T flew into no full-screen pane: $(windows)"
    settle
    text k
    until_ok 'test -n "$(typed)"' 40 || fail "co-84: the terminal of the pane takes no typed text"
    base=$(typed)
    key Super+c
    until_ok 'test "$(mode)" = navigate && look_shown' 80 ||
        fail "co-84: Super+C with a full-screen terminal focused opened no cube stood back (mode $(mode))"
    until_ok 'ctl query "id:xp-desk-0" | jq -e "length > 0" >/dev/null' 100 || fail "co-84: xp claims no face"
    settle
    key Super+c
    until_ok 'test "$(mode)" = use' 40 || fail "co-84: a second Super+C, stood back, changed nothing (mode $(mode)); it steps in as Return does"
    settle
    key Super+c
    until_ok 'test "$(mode)" = navigate' 40 || fail "co-84: a third Super+C, in the face, did not stand back (mode $(mode))"
    settle
    key Return
    until_ok 'test "$(mode)" = use' 40 || fail "co-84: Return did not step in: $(mode)"
    settle
    started=$(terms)
    key Super+t
    until_ok "test \"\$(terms)\" -gt $started" 80 || fail "co-84: Super+T in the face started no terminal: $(windows)"
    [ "$(typed)" = "$base" ] || fail "co-84: a key reached a terminal: '$base' became '$(typed)'"
    ok "co-84: Super+C toggles the cube from a full-screen terminal (stood back, in, back) and Super+T works, no key reaches a client"
    exit 0
fi

if [ "$HANDOVER_CELL" = co85 ]; then
    key Super+t
    until_ok 'test "$(count_of construct)" = 1 && ! look_shown' 80 || fail "co-85: Super+T flew into no pane: $(windows)"
    settle
    text a
    until_ok 'test -n "$(typed_in a)"' 40 || fail "co-85: terminal A takes no typed text"
    a=$(typed_in a)
    key Super+t
    until_ok 'test "$(count_of construct)" = 2 && ! look_shown' 80 || fail "co-85: the second Super+T flew into no second pane: $(windows)"
    settle
    text b
    until_ok 'test -n "$(typed_in b)"' 40 || fail "co-85: no terminal takes the text after the second Super+T"
    b=$(typed_in b)
    [ "$b" != "$a" ] || fail "co-85: the text typed after the second Super+T went into A"
    key Alt+Escape
    until_ok 'look_shown' 40 || fail "co-85: Alt+Escape did not step out of the pane"
    settle
    key Return
    until_ok '! look_shown' 40 || fail "co-85: Return did not step in again"
    settle
    text c
    until_ok 'test -n "$(typed_in c)"' 40 || fail "co-85: no terminal takes the text after the step in"
    [ "$(typed_in c)" = "$b" ] ||
        fail "co-85: after a step out of B and in again the text went into A, not into B, the window used before the step out"
    ok "co-85: after step out and in the keyboard is with the window used before"
    exit 0
fi

if [ "$HANDOVER_CELL" = co86 ]; then
    key Super+t
    until_ok 'test "$(count_of construct)" = 1 && ! look_shown' 80 || fail "co-86: Super+T flew into no pane: $(windows)"
    settle
    key Super+space
    until_ok 'test -n "$(pid_of fuzzel)"' 60 || fail "co-86: Super+Space opened no launcher"
    settle
    text Foot
    settle
    key Return
    until_ok 'test "$(own_windows)" = 2 && ! look_shown' 100 || fail "co-86: the launcher started no Foot in a pane: $(own_windows)"
    until_ok 'test -n "$(at_front)"' 40 || fail "co-86: the camera did not fly into the Foot of the launcher"
    launched=$(ctl query kind:surface | jq -r '.[] | select(.owner == "construct" and .surface.app_id != "term") | .id' | head -n 1)
    settle
    key Alt+Escape
    t0=$(date +%s%3N)
    until_ok 'look_shown && test -z "$(at_front)"' 40 ||
        fail "co-86: after the step out [$(at_front)] stays flat in front of the space, look shown: $(look_shown && echo yes || echo no)"
    took=$(($(date +%s%3N) - t0))
    [ "$took" -le 500 ] || fail "co-86: the stepped-out view came after $took ms (over 500)"
    echo '[{"pointer_move": {"position": [300, 300]}}, {"pointer_move": {"position": [700, 420]}}]' | ctl inject >/dev/null
    settle
    if [ -n "$(at_front)" ] || ! look_shown; then
        fail "co-86: a pointer move brought back [$(at_front)] in front of the space"
    fi
    settle
    key Return
    until_ok 'test "$(at_front)" = "$launched"' 40 ||
        fail "co-86: Return after the step out flew into [$(at_front)], not into $launched, the window used before"
    ok "co-86: the stepped-out view shows the space within $took ms, a pointer move keeps it, Return goes back into $launched"
    exit 0
fi

if [ "$HANDOVER_CELL" = co88 ]; then
    until_ok 'ctl query "id:construct-start-row-0" | jq -e ".[0].visible" >/dev/null' 40 || fail "co-88: no start card"
    settle
    read -r rx ry < <(ctl query "id:construct-start-row-0" | jq -r '.[0].rects | to_entries[0].value | "\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)"')
    echo "[{\"pointer_move\": {\"position\": [$rx, $ry]}}, {\"button\": {\"state\": \"pressed\"}}, {\"button\": {\"state\": \"released\"}}]" | ctl inject >/dev/null
    until_ok 'test "$(terms)" = 1' 80 || fail "co-88: a click on the row Terminal of the start card at $rx,$ry started no terminal: $(windows)"
    settle
    key Super+Return
    until_ok 'test "$(terms)" = 2' 80 || fail "co-88: Super+Return started no terminal, as Super+T does: $(windows)"
    [ -z "$(typed)" ] || fail "co-88: a key reached a terminal: '$(typed)'"
    ok "co-88: the row Terminal of the start card and Super+Return start a terminal"
    exit 0
fi

if [ "$HANDOVER_CELL" = co82 ]; then
    key Super+c
    until_ok 'test "$(mode)" = navigate' 80 || fail "co-82: Super+C opened no cube stood back: $(mode)"
    until_ok 'ctl query "id:xp-desk-0" | jq -e "length > 0" >/dev/null' 100 || fail "co-82: xp claims no face"
    key Super+t
    until_ok 'test "$(count_of construct)" = 1' 80 || fail "co-82: the first Super+T in the overview started no pane: $(windows)"
    key Super+t
    want_two co-82
    key Super+c
    until_ok 'look_shown' 40 || fail "co-82: Super+C did not bring the camera back to the overview (mode $(mode))"
    settle
    before=$(windows)
    key Return
    until_ok 'test "$(mode)" = use' 40 || fail "co-82: Return did not step in: $(mode)"
    until_ok 'test "$(on_faces | wc -l)" = 2 && test "$(taskbar)" = 2' 120 ||
        fail "co-82: two terminals in the overview ($before), after the step in $(windows) on faces [$(on_faces | tr '\n' ' ')] and $(taskbar) in the taskbar of xp"
    [ "$(count_of construct)" = 0 ] || fail "co-82: a pane stays behind the face: $(windows)"
    ok "co-82: two terminals of the overview are on faces and in the taskbar after the step in (before: $before)"
    exit 0
fi

(ctl events | grep -m 1 -q '"event":"focus.changed","surface":"s' && key Super+t) &
watcher=$!
key Super+t
until_ok 'test "$(count_of construct)" = 1' 80 || fail "co-83: the first Super+T started no pane: $(windows)"
wait "$watcher" || fail "co-83: no terminal got the keyboard after the first Super+T"
want_two co-83
[ -z "$(typed)" ] || fail "co-83: the second Super+T reached the first terminal: '$(typed)'"
key Super+c
until_ok 'test "$(virtuals | wc -w)" = 4' 80 || fail "co-83: Super+C opened no cube: $(virtuals)"
until_ok 'test "$(call cube.list 2>/dev/null | jq -r .mode)" = navigate' 40 || fail "co-83: Super+C did not stand back"
until_ok 'ctl query "id:xp-desk-0" | jq -e "length > 0" >/dev/null' 100 || fail "co-83: xp claims no face: $(virtuals)"
settle
before=$(windows)
key Return
until_ok 'test "$(call cube.list 2>/dev/null | jq -r .mode)" = use' 40 || fail "co-83: Return did not step in"
until_ok 'test "$(on_faces | wc -l)" = 2 && test "$(taskbar)" = 2' 120 ||
    fail "co-83: two windows before the step in ($before), after it $(windows) on faces [$(on_faces | tr '\n' ' ')] and $(taskbar) in the taskbar of xp (a window is lost behind the face)"
[ "$(count_of construct)" = 0 ] || fail "co-83: a pane of the construct stays behind the face: $(windows)"
[ -z "$(typed)" ] || fail "co-83: a key reached a terminal: '$(typed)'"
ok "co-83: two windows before the step in, two on faces and two in the taskbar after (before: $before)"
