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
#   foot-keys       a program that the keys of a remote started at the Programs
#                   door has a page that holds the keyboard as the page of a
#                   plain turn does: Up and Down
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
#                   launcher, Down five more times reaches Volume, Right and
#                   Left raise and lower it, Up goes back up the doors and
#                   Escape leaves them (mc-68)
#
#   foot-typing     a program that Super+Space or a click on Programs started has
#                   the keyboard at once: text typed right after the start
#                   reaches it (mc-65, r2; the click: 12-25)
#
#   volume-mouse    the Volume door of the column has a mouse path to a level
#                   (mc-72): the wheel over it steps the level by 5; a click
#                   opens a level control (a track with a fill, its words and
#                   Mute) and does not mute; a click or a drag on the track sets
#                   the level; a click on Mute mutes and unmutes; Escape and a
#                   click on the door close it; pixel asserts on the fill, at
#                   1280x800 and 1920x1080
#
#   window-back     a window in the left column has the Back of a page, in
#                   its place and look (mc-74): the line `<- N  Title` at the
#                   foot of the page under the window, with ink in the pixels of
#                   its hit and on the row of the Back of the agenda; a click on
#                   it shows the page before, the window stays; Escape still goes
#                   back; at 1280x800 and 1920x1080
#
#   chat-enter      the "Enter" label of the chat field in the column (its ink
#                   box is found in a capture, by the hairline of the field and
#                   the rightmost word of its first line) is a
#                   button (mc-75): a line typed into the field is sent by a
#                   click on the ink of the label, found in a capture (the
#                   field is empty, the helper works, the helper got the line),
#                   Return still sends, and the pointer over the label shows
#                   the hover mark of the other buttons, 12 px left of the
#                   word, as high as its capitals; pixel asserts, at 1280x800
#                   and 1920x1080
#
# Usage: tests/gate-mc-remote.sh   BIN: directory with the binaries
#   CELLS  a regex of the cells (default all)
#
# mc draws a changed page anew beside the old one, and a door that has no size
# yet has no place either: `door` passes over it, a click there meets nothing.
#   CHAT_CAPTURES  a directory that gets the captures of chat-enter
# shellcheck disable=SC2016
set -u
. "$(dirname "$0")/gate-lib.sh"
. "$repo/tests/persona-lib.sh"
need python3
need_fuzzel 1.11
need jq
need foot
need_bins chora choractl chora-mc chora-assistant chora-probe

launcher_down() { ! launcher_up; }
current() { admin call mc scene.list '{}' | jq -r '.current'; }
texts() { admin query "owner:mc kind:text" | jq -r '.[] | select(.visible and (.rects | length) > 0) | .text'; }

start_session() {
    persona_dir mc-remote
    mkdir -p "$dir/data/applications" "$dir/config/chora"
    printf 'test_accept_injected_keys: true\n' >"$dir/config/chora/chora-mc.yaml"
}
run_session() {
    local size=$1 what=$2
    (
        export XDG_CACHE_HOME=$dir/cache
        PERSONA_DIR=$dir CHORA_BIN=$bin CHORA_TEST_FLAGS=--test-injected-press-is-real exec "$repo/tests/persona/session.sh" mc "$size" >"$dir.out" 2>"$dir.err"
    ) &
    persona_up "$what: the session"
    admin grant choractl screen.capture >/dev/null || fail "$what: grant of the capture"
    until_ok 'door doors-programs >/dev/null' 120 || fail "$what: the column shows no Programs door"
    until_ok '[ "$(admin call mc state.get "{}" | jq -r .focus.holder)" = mc ]' 120 || fail "$what: the page does not take the keyboard"
}

door() {
    admin query "owner:mc kind:rect" | jq -er --arg s "-$1-hit" '[.[] | select(.visible and (.id | endswith($s))
        and (.rects | length) > 0) | .rects | to_entries[0].value | select(.[2] > 1)][0] // empty | "\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)"'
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
    act key Left >/dev/null || fail "$what: Left"
    until_ok '[ "$(current)" = overview ]' 40 || fail "$what: no overview by Left from the agenda: $(current)"
    pace 1
    act key Down >/dev/null || fail "$what: Down"
    until_ok 'mark_on programs' 40 || fail "$what: Down does not reach the Programs door"
    act key Return >/dev/null || fail "$what: Return on the Programs door"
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
    until_ok 'texts | grep -qx "Type in the window"' 40 || fail "$what: no row says that Enter lets the person type"
    act key Return >/dev/null
    pace 1
    act type x >/dev/null
    until_ok 'grep -q x "$keys"' 40 || fail "$what: after Return the program gets no key (mc-42)"
    ok "$what: the arrows and Escape act on the page, the program gets keys after Return"
    stop_session
}

chat_open() { admin query "id:hud-chat" | jq -e '[.[] | select(.visible and (.rects | length) > 0)] | length > 0' >/dev/null; }
chat_closed() { ! chat_open; }
chat_has_keys() { tail -n 1 "$dir/keyboard.jsonl" | jq -e '.. | objects | select(has("on")) | .on' >/dev/null; }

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
    for door in lock power screenshot settings volume; do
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
    until_ok 'mark_on settings' 40 || fail "$what: Up does not go back up the doors (mc-68)"
    act key Escape >/dev/null || fail "$what: Escape"
    until_ok no_mark 40 || fail "$what: Escape does not leave the doors (mc-68)"
    [ "$(current)" = overview ] || fail "$what: the Escape that left the doors went back a page: $(current)"
    act key Right >/dev/null || fail "$what: Right"
    until_ok '[ "$(current)" = agenda ]' 40 || fail "$what: after the doors Right does not turn the page: $(current)"
    ok "$what: the arrows reach the doors, Return acts, Left and Right set the volume, Escape leaves"
    stop_session
}

cell_foot_typing() {
    local what start keys
    for start in key click; do
        what="foot-typing by $start"
        start_session
        keycat
        keys=$dir/keys.out
        run_session 1280x800 "$what"
        if [ "$start" = key ]; then
            act key Super+space >/dev/null || fail "$what: Super+space"
        else
            click_door doors-programs || fail "$what: click on Programs"
        fi
        until_ok launcher_up 80 || fail "$what: no launcher"
        pace 1
        act type Keycat >/dev/null || fail "$what: type"
        pace 1
        act key Return >/dev/null || fail "$what: Return"
        until_ok '[ "$(current)" = keycat ] && window_of keycat' 120 || fail "$what: the program of the launcher has no page: $(current)"
        pace 2
        act type "echo ok" >/dev/null || fail "$what: type into the program"
        until_ok 'grep -q "echo ok" "$keys"' 40 || fail "$what: the text typed right after the start does not reach the program (mc-65): $(od -An -c "$keys" | tr -s ' ' | tr '\n' ' ')"
        ok "$what: the program has the keyboard at once"
        stop_session
    done
}

level_words() { texts | grep -E '^(Volume [0-9]+%|Muted)$' | head -1; }
rect_of() {
    admin query "owner:mc kind:rect" | jq -er --arg s "$1" '[.[] | select(.visible and (.id | endswith($s))
        and (.rects | length) > 0) | .rects | to_entries[0].value | select(.[2] > 1)][0] // empty | "\(.[0]) \(.[1]) \(.[2]) \(.[3])"'
}
point() {
    local scale
    scale=$(jq -r .scale "$dir/last_look.json")
    act move "$(python3 -c "print($1 * $scale)")" "$(python3 -c "print($2 * $scale)")" >/dev/null
}
mute_calls() { grep -c 'wpctl set-mute' "$(env_of PERSONA_CALLS)"; }
ctl_open() { rect_of -volume-ctl-track-hit >/dev/null; }
ctl_closed() { ! ctl_open; }
fill_width() { rect_of -volume-ctl-fill | awk '{print $3}'; }

cell_volume_mouse() {
    local what=volume-mouse size at x y w h before tx ty tw th fx fy fw inside outside
    for size in 1280x800 1920x1080; do
        what="volume-mouse at $size"
        start_session
        run_session "$size" "$what"
        act look --max-side 1280 >/dev/null || fail "$what: look"
        at=$(door doors-volume) || fail "$what: no Volume door"
        read -r x y <<<"$at"
        until_ok '[ "$(level_words)" = "Volume 50%" ]' 40 || fail "$what: the door says '$(level_words)' at the start"
        point "$x" "$y"
        pace 1
        act scroll 0 -40 >/dev/null || fail "$what: scroll up"
        until_ok '[ "$(level_words)" = "Volume 55%" ]' 40 || fail "$what: a scroll of one notch (40 px) up over the door does not raise the level by a step (mc-72): '$(level_words)' $(tr '\n' '|' <"$(env_of PERSONA_CALLS)")"
        pace 1
        act scroll 0 40 >/dev/null || fail "$what: scroll down"
        until_ok '[ "$(level_words)" = "Volume 50%" ]' 40 || fail "$what: a scroll of one notch (40 px) down over the door does not lower the level by a step (mc-72): '$(level_words)'"
        pace 1
        before=$(mute_calls)
        click_door doors-volume || fail "$what: click on Volume"
        until_ok ctl_open 40 || fail "$what: a click on the Volume door opens no level control (mc-72); the door says '$(level_words)'"
        [ "$(mute_calls)" = "$before" ] || fail "$what: a click on the Volume door muted (mc-72)"
        [ "$(level_words)" = "Volume 50%" ] || fail "$what: the click changed the level to '$(level_words)' (mc-72)"
        read -r tx ty tw th <<<"$(rect_of -volume-ctl-track-hit)"
        point "$(python3 -c "print($tx + $tw / 2)")" "$(python3 -c "print($ty + $th / 2)")"
        pace 1
        act scroll 0 -40 >/dev/null || fail "$what: scroll up over the control"
        until_ok '[ "$(level_words)" = "Volume 55%" ]' 40 || fail "$what: a wheel up over the level control does not raise the level (mc-72): '$(level_words)'"
        pace 1
        act scroll 0 40 >/dev/null || fail "$what: scroll down over the control"
        until_ok '[ "$(level_words)" = "Volume 50%" ]' 40 || fail "$what: a wheel down over the level control does not lower the level (mc-72): '$(level_words)'"
        act look --max-side 1280 >/dev/null || fail "$what: look"
        point "$(python3 -c "print($tx + $tw * 0.8)")" "$(python3 -c "print($ty + $th / 2)")"
        pace 1
        act click "$(python3 -c "print(($tx + $tw * 0.8) * $(jq -r .scale "$dir/last_look.json"))")" "$(python3 -c "print(($ty + $th / 2) * $(jq -r .scale "$dir/last_look.json"))")" >/dev/null || fail "$what: click on the track"
        until_ok '[ "$(level_words)" = "Volume 80%" ]' 40 || fail "$what: a click at 80% of the track does not set 80% (mc-72): '$(level_words)'"
        w=$(fill_width)
        python3 -c "import sys; sys.exit(0 if abs($w - 0.8 * $tw) <= 0.02 * $tw + 1 else 1)" || fail "$what: the fill is $w px of a $tw px track at 80% (mc-72)"
        read -r fx fy fw _ <<<"$(rect_of -volume-ctl-fill)"
        admin capture "$dir/level.png" >/dev/null || fail "$what: capture"
        inside=$(pixel "$dir/level.png" "$(python3 -c "print(int($fx + $fw / 2))")" "$(python3 -c "print(int($fy) + 1)")")
        outside=$(pixel "$dir/level.png" "$(python3 -c "print(int($fx + $fw + ($tw - $fw) / 2))")" "$(python3 -c "print(int($fy) + 1)")")
        [ "${inside%% *}" -gt "${outside%% *}" ] || fail "$what: the pixels of the fill ($inside) are not brighter than the pixels of the track after it ($outside) (mc-72)"
        act drag "$(python3 -c "print(($tx + $tw * 0.2) * $(jq -r .scale "$dir/last_look.json"))")" "$(python3 -c "print(($ty + $th / 2) * $(jq -r .scale "$dir/last_look.json"))")" "$(python3 -c "print(($tx + $tw * 0.6) * $(jq -r .scale "$dir/last_look.json"))")" "$(python3 -c "print(($ty + $th / 2) * $(jq -r .scale "$dir/last_look.json"))")" >/dev/null || fail "$what: drag"
        until_ok '[ "$(level_words)" = "Volume 60%" ]' 40 || fail "$what: a drag from 20% to 60% of the track does not end at 60% (mc-72): '$(level_words)'"
        click_door volume-ctl-mute || fail "$what: no Mute word in the level control (mc-72)"
        until_ok '[ "$(level_words)" = Muted ]' 40 || fail "$what: a click on Mute does not mute (mc-72): '$(level_words)'"
        click_door volume-ctl-mute || fail "$what: click on Mute again"
        until_ok '[ "$(level_words)" = "Volume 60%" ]' 40 || fail "$what: a second click on Mute does not unmute (mc-72): '$(level_words)'"
        act key Escape >/dev/null || fail "$what: Escape"
        until_ok ctl_closed 40 || fail "$what: Escape does not close the level control (mc-72)"
        [ "$(current)" = agenda ] || fail "$what: the Escape that closed the level control went back a page: $(current)"
        click_door doors-volume || fail "$what: click on Volume"
        until_ok ctl_open 40 || fail "$what: the level control does not open again (mc-72)"
        click_door doors-volume || fail "$what: click on Volume"
        until_ok ctl_closed 40 || fail "$what: a second click on the door does not close the level control (mc-72)"
        ok "$what: wheel steps, a click opens the level control, track click and drag set the level, Mute mutes and unmutes, Escape and the door close it"
        stop_session
    done
}

back_words() { texts | grep -E '^← [0-9]+  ' | head -1; }
back_rect() { rect_of -footer-prev-hit; }
ink_rows() { python3 -I "$repo/tests/png-ink.py" "$1" "$2" "$3" "$4" "$5"; }

cell_window_back() {
    local what size ay ah bx by bw bh shot scale
    for size in 1280x800 1920x1080; do
        what="window-back at $size"
        start_session
        keycat
        run_session "$size" "$what"
        until_ok 'back_rect >/dev/null' 40 || fail "$what: the agenda has no Back in its footer"
        read -r _ ay _ ah <<<"$(back_rect)"
        click_door doors-programs || fail "$what: click on Programs"
        until_ok launcher_up 80 || fail "$what: no launcher"
        pace 1
        act type Keycat >/dev/null || fail "$what: type"
        pace 1
        act key Return >/dev/null || fail "$what: Return"
        until_ok '[ "$(current)" = keycat ] && window_of keycat' 120 || fail "$what: the program of the launcher has no page: $(current)"
        pace 2
        until_ok 'back_rect >/dev/null' 40 || fail "$what: the page of a window has no Back, no mouse path out of it (mc-74)"
        [ -n "$(back_words)" ] || fail "$what: the Back of the window has no words (mc-74)"
        read -r bx by bw bh <<<"$(back_rect)"
        [ "$by" = "$ay" ] && [ "$bh" = "$ah" ] || fail "$what: the Back of the window is not on the row of the Back of a page: $by $bh against $ay $ah (mc-74)"
        shot=$dir/back.png
        admin capture "$shot" >/dev/null || fail "$what: capture"
        [ -n "$(ink_rows "$shot" "$(printf '%.0f' "$bx")" "$(printf '%.0f' "$by")" "$(printf '%.0f' "$bw")" "$(printf '%.0f' "$bh")")" ] || fail "$what: no ink in the pixels of the Back of the window (mc-74)"
        act look --max-side 1280 >/dev/null || fail "$what: look"
        scale=$(jq -r .scale "$dir/last_look.json")
        act click "$(python3 -c "print(($bx + $bw / 2) * $scale)")" "$(python3 -c "print(($by + $bh / 2) * $scale)")" >/dev/null || fail "$what: click on the Back"
        until_ok '[ "$(current)" != keycat ]' 40 || fail "$what: a click on the Back of the window does not leave it (mc-74): $(current)"
        window_of keycat || fail "$what: the Back closed the window"
        act key Right >/dev/null
        until_ok '[ "$(current)" = keycat ]' 40 || fail "$what: no page of the program again: $(current)"
        act key Escape >/dev/null || fail "$what: Escape"
        until_ok '[ "$(current)" != keycat ]' 40 || fail "$what: Escape no longer goes back from the window (mc-65)"
        ok "$what: the page of a window has the Back of a page, a click on it goes back, Escape too"
        stop_session
    done
}

chat_ink() { python3 -I "$repo/tests/chat-ink.py" "$@"; }
said() { grep -c '"tool": "agent_say"' "$(env_of PERSONA_VOICE)/claims.chat" 2>/dev/null || true; }
helper_state() { admin query "owner:mc kind:text" | jq -r '[.[] | select(.visible and (.rects | length) > 0 and (.id | endswith("-agents-0-state"))) | .text][0] // ""'; }
keep_shot() { [ -z "${CHAT_CAPTURES:-}" ] || { mkdir -p "$CHAT_CAPTURES" && cp "$1" "$CHAT_CAPTURES/$2.png"; }; }

label_box() {
    admin capture "$1" >/dev/null || return 1
    chat_ink label "$1"
}
field_text() { [ "$(chat_ink bright "$1" "$2" "$3" "$4" "$5")" -gt 20 ]; }

cell_chat_enter() {
    local what size shot scale x0 y0 x1 y1 left top n told w h mx cx cy outside
    for size in 1280x800 1920x1080; do
        what="chat-enter at $size"
        start_session
        run_session "$size" "$what"
        admin --name agent events assistant.chat.keyboard >"$dir/keyboard.jsonl" 2>/dev/null &
        act key Super+a >/dev/null || fail "$what: Super+a"
        until_ok chat_open 40 || fail "$what: the chat does not open"
        until_ok chat_has_keys 40 || fail "$what: the field of the open chat has no keyboard: $(cat "$dir/keyboard.jsonl")"
        act type "first line" >/dev/null || fail "$what: type"
        shot=$dir/typed.png
        until_ok 'label_box "$shot" >/dev/null' 40 || fail "$what: no field with a send label in the capture"
        read -r x0 y0 x1 y1 left top <<<"$(label_box "$shot")"
        w=$((x1 - x0 + 1))
        h=$((y1 - y0 + 1))
        [ "$w" -ge 20 ] && [ "$h" -ge 8 ] || fail "$what: the send label has no ink to speak of: $x0 $y0 $x1 $y1"
        until_ok 'admin capture "$shot" >/dev/null; field_text "$shot" "$left" "$top" $((x0 - left - 12)) 28' 40 || fail "$what: the typed line does not show in the field"
        keep_shot "$shot" "before-$size"
        told=$(said)
        act look --max-side 1280 >/dev/null || fail "$what: look"
        scale=$(jq -r .scale "$dir/last_look.json")
        cx=$(((x0 + x1) / 2))
        cy=$(((y0 + y1) / 2))
        act click "$(python3 -c "print($cx * $scale)")" "$(python3 -c "print($cy * $scale)")" >/dev/null || fail "$what: click on the label"
        until_ok "[ \"\$(said)\" -gt $told ]" 40 || fail "$what: a click on the Enter label sends nothing, the helper got no line (mc-75)"
        until_ok '[ "$(helper_state)" = working ]' 40 || fail "$what: the helper does not work after a click on the Enter label (mc-75): $(helper_state)"
        admin capture "$shot" >/dev/null || fail "$what: capture after the click"
        n=$(chat_ink bright "$shot" "$left" "$top" $((x0 - left - 12)) 28)
        [ "$n" -le 20 ] || fail "$what: the typed line stays in the field after a click on Enter (mc-75): $n bright pixels"
        keep_shot "$shot" "sent-$size"
        act type "second line" >/dev/null || fail "$what: type again"
        told=$(said)
        act key Return >/dev/null || fail "$what: Return"
        until_ok "[ \"\$(said)\" -gt $told ]" 40 || fail "$what: Return no longer sends"
        until_ok '[ "$(helper_state)" != working ]' 120 || fail "$what: the helper does not finish"
        act move "$(python3 -c "print(($x0 - 120) * $scale)")" "$(python3 -c "print($cy * $scale)")" >/dev/null || fail "$what: move away"
        act type "third line" >/dev/null || fail "$what: type a third time"
        until_ok 'label_box "$shot" >/dev/null && field_text "$shot" "$left" "$top" $((x0 - left - 12)) 28' 40 || fail "$what: the third line does not show"
        outside=$(chat_ink bright "$shot" $((x0 - 14)) "$((y0 - 2))" 8 14)
        [ "$outside" = 0 ] || fail "$what: a mark stands left of the label before the pointer is there: $outside"
        act move "$(python3 -c "print($cx * $scale)")" "$(python3 -c "print($cy * $scale)")" >/dev/null || fail "$what: move onto the label"
        until_ok 'admin capture "$shot" >/dev/null; [ "$(chat_ink bright "$shot" $((x0 - 14)) "$((y0 - 2))" 8 14)" -ge 6 ]' 40 || fail "$what: no hover mark 12 px left of the Enter label"
        keep_shot "$shot" "hover-$size"
        mx=$(chat_ink bright "$shot" $((x0 - 13)) "$((y0 - 2))" 1 14)
        [ "$mx" = 0 ] || fail "$what: the hover mark is wider than 2 px: $mx at 13 px"
        act move "$(python3 -c "print(($x0 - 120) * $scale)")" "$(python3 -c "print($cy * $scale)")" >/dev/null || fail "$what: move away again"
        until_ok 'admin capture "$shot" >/dev/null; [ "$(chat_ink bright "$shot" $((x0 - 14)) "$((y0 - 2))" 8 14)" = 0 ]' 40 || fail "$what: the hover mark stays after the pointer left"
        ok "$what: a click on the Enter label sends the line, Return too, the label has a hover mark"
        stop_session
    done
}

cells="programs_click foot_keys foot_typing chat_esc doors_keys volume_mouse window_back chat_enter"
for cell in $cells; do
    [[ "${cell//_/-}" =~ ${CELLS:-.} ]] || continue
    "cell_$cell"
done
