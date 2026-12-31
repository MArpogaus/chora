#!/bin/bash
# The frame of the doors gate (tests/gate-doors.sh): the cells that every
# look answers, and the helpers of the cell files tests/doors/LOOK.sh.
# A cell file sources this file, defines one function per cell, named
# cell_ID with `_` for `-`, and ends with `doors_run LOOK`. A cell returns
# 0 when the look has the key or the door; a cell without a function
# counts as missing.
#
# The cells, the same for every look:
#   keys-key        Super+? opens the key list
#   keys-alias      Super+/ opens it too
#   keys-names      the key list names Super+?, Super+Space, Super+a,
#                   Super+Shift+Esc, Super+Shift+e, Super+Print, the give
#                   keys Super+Alt+1 to 4 and the volume keys as Vol+,
#                   Vol- and Mute, with the words Volume up, Volume down
#                   and Mute; construct names a give key only while
#                   its view runs, so here none
#   keys-door       a visible door opens the key list by a click
#   f1-free         F1 is no binding of the look: it reaches the client
#                   (construct: F1 opens the key list in the walk, and
#                   reaches the client in a pane without input.grab-any)
#   launcher-key    Super+Space opens the launcher
#   launcher-door   a visible door opens the launcher by a click
#   launcher-chat   the launcher has the row Chat with a helper: a look
#                   that gives fuzzel its rows has that row, another
#                   gives fuzzel the shared folder in XDG_DATA_DIRS
#   helper-key      Super+a opens the chat with a helper
#   helper-door     a visible helper door shows a state word
#   helper-none     without a helper the door says No helper, and Super+a
#                   says so too
#   lock-key        Super+Shift+Esc locks (the stand-in swaylock)
#   lock-door       a visible door locks by a click
#   power-key       Super+Shift+e opens the power menu: Lock, Log out,
#                   Restart, Shut down
#   power-door      a visible door opens the power menu by a click
#   screenshot-key  Super+Print and Print alone take a screenshot (the stand-in grim)
#   screenshot-door a visible door takes a screenshot by a click
#                   (a look that has no such door by the owner's call
#                   answers `return "$doors_none"` after it checked that the
#                   door is not there: the table shows `none`, no red; xp,
#                   do-6: Print Screen is a key)
#   volume-key      XF86AudioRaiseVolume changes the volume (the stand-in
#                   wpctl)
#   volume-door     a visible door shows or changes the volume
#   mic-key         XF86AudioMicMute switches the source of the stand-in
#                   wpctl off, and the voice agent with it; the next press
#                   both on, and so does voice.mute, the mark of the helper
#   clock-door      a clock is visible
#   window-mouse    a click in the middle of the window reaches its
#                   program, after all the doors opened and closed: no
#                   node of the look lies over it
#
# Helpers:
#   doors_fakes     a folder in front of PATH whose swaylock, loginctl,
#                   systemctl, notify-send and wpctl write a line
#                   `NAME ARGS` to $marks, and whose grim writes an empty
#                   file where its last argument says; wpctl answers
#                   `Volume: ` and what $fakes/level holds (0.50)
#                   to get-volume
#   marked PATTERN  a stand-in wrote a line that matches, within 5 s
#   unmark          empties $marks
#   until_ok COMMAND [TRIES]  the command succeeds within TRIES quarters
#                   of a second (default 40)
#   key KEYS, click X Y       an injected shortcut, an injected click
#   has_text TEXT   a node of the scene shows the text
#   says_whole TEXT a node of the scene shows the text whole, its lines
#                   joined by spaces; a line cut at its edge ends in an
#                   ellipsis in the meta, so a cut fails
#   says_no_helper  the chat says both sentences of No helper whole
#   center ID       the middle of the node, `X Y`; click_node ID clicks it
#   doors_voice [none]  starts chora-voice with the stand-in helper of
#                   services/voice/tests/fake-acp.sh and the project demo;
#                   with `none` it has no project, so no helper can exist.
#                   voice_stop ends it
#   late_field S    before doors_assistant: the host runs from a tree of its
#                   own (links to the folders of the repository, a hard
#                   link of the host) where its chora-chat starts S s
#                   after the host asks for it, as a field does on a
#                   loaded machine
#   doors_assistant starts the HUD host chora-assistant
#   helper_start    starts the helper `coder` for the project demo
#   doors_window    shows a window that writes `key CODE` for each key it
#                   gets to $work/window; got_key CODE reads it;
#                   wait_for_field waits until the chat is open and the
#                   keyboard is neither in that window or a further one
#                   (its report in $work/window2) nor on a node of the
#                   scene (a surface keeps its mark under the field), so
#                   the chat field holds it,
#                   which an Escape needs
#   fuzzel_stand_in a fuzzel in $fakes that writes `fuzzel ARGS`, a line
#                   `data XDG_DATA_DIRS` and its rows as `row TEXT` to
#                   $marks, and answers the content of $fakes/choice
#   menus_gone      waits until no stand-in of fuzzel runs: a launch that
#                   meets one closes it and opens nothing; `unmark` waits too
#   chat_open       the chat of the HUD host shows (mc has its own words)
#   shots           a screenshot lies in the folder of the pictures
#   check_launcher_key, check_power_key  the cells launcher-key and
#                   power-key, for the looks where a plain press does them
#   doors_run LOOK  runs the cells, prints `cell LOOK ID pass|missing` for
#                   each and returns 1 when one is missing
#
# Usage: . tests/doors/lib.sh   (from tests/doors/LOOK.sh)
#   ONLY  a regular expression of cell names; the others do not run
# shellcheck source=../gate-lib.sh
. "$(dirname "${BASH_SOURCE[0]}")/../gate-lib.sh"

doors_cells="keys-key keys-alias keys-names keys-door f1-free launcher-key launcher-door launcher-chat helper-key helper-door helper-none lock-key lock-door power-key power-door screenshot-key screenshot-door volume-key volume-door mic-key clock-door window-mouse"

doors_fakes() {
    fakes=$(mktemp -d "${TMPDIR:-/tmp}/gate-doors.XXXXXX")
    tmp_dirs+=("$fakes")
    marks=$fakes/marks
    : >"$marks"
    local what
    for what in swaylock loginctl systemctl notify-send; do
        printf '#!/bin/sh\necho %s "$@" >>"%s"\n' "$what" "$marks" >"$fakes/$what"
    done
    # shellcheck disable=SC2016 # the stand-in reads the level itself
    printf '#!/bin/sh\necho wpctl "$@" >>"%s"\ncase " $* " in *" get-volume @DEFAULT_AUDIO_SOURCE@ "*) echo "Volume: 0.50$(cat "%s")" ;; *" get-volume "*) echo "Volume: $(cat "%s")" ;; *" set-mute @DEFAULT_AUDIO_SOURCE@ 1 "*) echo " [MUTED]" >"%s" ;; *" set-mute @DEFAULT_AUDIO_SOURCE@ 0 "*) : >"%s" ;; esac\n' "$marks" "$fakes/source" "$fakes/level" "$fakes/source" "$fakes/source" >"$fakes/wpctl"
    : >"$fakes/source"
    echo 0.50 >"$fakes/level"
    # shellcheck disable=SC2016 # the stand-in expands its own arguments
    printf '#!/bin/sh\necho grim "$@" >>"%s"\nfor last; do :; done\n: >"$last"\n' "$marks" >"$fakes/grim"
    chmod +x "$fakes"/*
    export PATH=$fakes:$bin:$PATH
}
marked() {
    until_ok "grep -Eq -- \"$1\" \"$marks\"" 20
}
menus_gone() { until_ok "! pgrep -f \"$fakes/fuzzel\" >/dev/null" 20; }
unmark() {
    menus_gone || echo "note: a stand-in of fuzzel still runs" >&2
    : >"$marks"
}
click() {
    echo "[{\"pointer_move\": {\"position\": [$1, $2]}}, {\"click\": {\"button\": ${3:-272}}}]" | ctl inject - >/dev/null
}
has_text() { ctl query '*' 2>/dev/null | grep -Fq -- "$1"; }
says_whole() {
    ctl query '*' 2>/dev/null |
        jq -e --arg text "$1" 'any(.[]; (.meta.text // "") | gsub("\n"; " ") | contains($text))' >/dev/null
}
says_no_helper() { says_whole "No helper is set up. Ask the person who set up this computer."; }
center() {
    ctl query "id:$1" 2>/dev/null |
        jq -er '.[0].rects | to_entries[0].value | "\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)"'
}
click_node() {
    local at
    at=$(center "$1") || return 1
    # shellcheck disable=SC2086 # two words, X and Y
    click $at
}
doors_voice() {
    work=$XDG_CONFIG_HOME
    export XDG_DATA_HOME=$work/data XDG_STATE_HOME=$work/state
    mkdir -p "$work/chora" "$work/demo"
    local projects="{demo: $work/demo}"
    [ "${1:-}" != none ] || projects="{}"
    cat >"$work/chora/chora-voice.yaml" <<YAML
capture_cmd: [sh, -c, exec sleep 1000]
playback_cmd: [sh, -c, exec cat >/dev/null]
asr_url: ws://127.0.0.1:9
tts_url: ws://127.0.0.1:9
llm_url: http://127.0.0.1:9/v1
earcons: false
indicator: false
unsandboxed: true
agent_cmd: [sh, $repo/services/voice/tests/fake-acp.sh]
agent_projects: $projects
YAML
    "$bin/chora-voice" >>"$work/voice.log" 2>&1 &
    voice_pid=$!
    pids+=("$voice_pid")
    until_ok 'ctl call voice state >/dev/null 2>&1' 80
}
voice_stop() {
    kill "$voice_pid" 2>/dev/null
    wait "$voice_pid" 2>/dev/null
    until_ok '! ctl call voice state >/dev/null 2>&1' 40
}
late_field() {
    local tree=$fakes/late name
    mkdir -p "$tree/target/debug"
    for name in "$repo"/*; do
        [ "${name##*/}" = target ] || ln -s "$name" "$tree/"
    done
    ln "$bin/chora-assistant" "$tree/target/debug/" 2>/dev/null ||
        cp "$bin/chora-assistant" "$tree/target/debug/"
    printf '#!/bin/sh\nsleep %s\nexec "%s" "$@"\n' "$1" "$bin/chora-chat" >"$tree/target/debug/chora-chat"
    chmod +x "$tree/target/debug/chora-chat"
    assistant_exe=$tree/target/debug/chora-assistant
}
doors_assistant() {
    "${assistant_exe:-$bin/chora-assistant}" >"$work/assistant.log" 2>&1 &
    pids+=($!)
    until_ok "ctl query owner:assistant | jq -e 'length > 0' >/dev/null" 80
}
helper_start() {
    ctl call voice agent '{"tool": "agent_start", "project": "demo", "name": "coder"}' >/dev/null
}
doors_window() {
    "$bin/chora-probe" window 40 120 200 --report >"$work/window" 2>&1 &
    pids+=($!)
    until_ok "grep -qx enter \"$work/window\"" 20 || echo "the probe window has no keyboard yet" >&2
}
got_key() { until_ok "grep -qx 'key $1' \"$work/window\"" 12; }
window_has_keyboard() {
    local log
    for log in "$work"/window "$work"/window[0-9]; do
        [ "$(grep -sE '^(enter|leave)$' "$log" | tail -n 1)" != enter ] || return 0
    done
    return 1
}
focus_held() { ctl query '*' 2>/dev/null | jq -e 'any(.[]; .focused == true and .kind != "surface")' >/dev/null; }
field_has_keyboard() { chat_open && ! window_has_keyboard && ! focus_held; }
field_state() {
    echo "chat open $(chat_open && echo yes || echo no), window $(grep -E '^(enter|leave)$' "$work/window" | tail -n 1), focused $(ctl query '*' 2>/dev/null | jq -c '[.[] | select(.focused == true) | .id]')"
}
wait_for_field() { until_ok field_has_keyboard || { echo "note: the chat field never held the keyboard: $(field_state)" >&2; return 1; }; }
fuzzel_stand_in() {
    cat >"$fakes/fuzzel" <<SH
#!/bin/sh
echo fuzzel "\$@" >>"$marks"
echo "data \$XDG_DATA_DIRS" >>"$marks"
case " \$* " in
*" --dmenu "*)
    # the last row has no newline: end it, or a line of another stand-in
    # (waybar polls wpctl) joins it and the row does not match
    sed 's/\\x00icon\\x1f.*\$//; s/^/row /; \$a\\' >>"$marks"
    cat "$fakes/choice" 2>/dev/null
    ;;
esac
SH
    chmod +x "$fakes/fuzzel"
}

shots() { ls "$XDG_PICTURES_DIR"/Screenshots/*.png >/dev/null 2>&1; }
chat_open() { ctl query id:hud-chat 2>/dev/null | jq -e 'length > 0' >/dev/null; }
check_launcher_key() {
    unmark
    key Super+space
    marked '^fuzzel'
}
source_hears() { [ ! -s "$fakes/source" ]; }
voice_hears() { ctl call voice state | jq -e ".muted.mic == ($1 | not)" >/dev/null; }
cell_mic_key() {
    source_hears || return 1
    key XF86AudioMicMute
    until_ok 'voice_hears false' 20 && ! source_hears || return 1
    key XF86AudioMicMute
    until_ok 'voice_hears true' 20 && source_hears || return 1
    key XF86AudioMicMute
    until_ok 'voice_hears false' 20 || return 1
    ctl call voice mute '{"mic": false}' >/dev/null
    until_ok source_hears 20
}
window_presses() { grep -c "^press " "$work/window"; }
window_mouse() {
    local before at
    before=$(window_presses)
    while read -r at; do
        # shellcheck disable=SC2086 # two words, X and Y
        click $at
        until_ok "[ \"\$(window_presses)\" -gt $before ]" 8 && return 0
    done < <(ctl query kind:surface | jq -r '.[] | select(.visible and (.rects | length) > 0) | .rects | to_entries[0].value | "\(.[0] + .[2] / 2 | floor) \(.[1] + .[3] / 2 | floor)"')
    echo "window-mouse: no press reaches the window; surfaces: $(ctl query kind:surface | jq -c '[.[] | {id, visible, rects}]')" >&2
    return 1
}
cell_window_mouse() { window_mouse; }
check_power_key() {
    unmark
    key Super+Shift+e
    marked '^row Shut down' && grep -qx 'row Lock' "$marks" && grep -qx 'row Log out' "$marks" && grep -qx 'row Restart' "$marks"
}

doors_none=3

doors_run() {
    local look=$1 id fn result bad=0 status
    for id in $doors_cells; do
        [ -z "${ONLY:-}" ] || [[ $id =~ ^(${ONLY})$ ]] || continue
        fn=cell_${id//-/_}
        result=missing
        if declare -F "$fn" >/dev/null; then
            "$fn"
            status=$?
            [ "$status" != 0 ] || result=pass
            [ "$status" != "$doors_none" ] || result=none
        fi
        [ "$result" = pass ] || [ "$result" = none ] || bad=1
        echo "cell $look $id $result"
    done
    return "$bad"
}
