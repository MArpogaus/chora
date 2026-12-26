#!/bin/bash
# The session of the gates of Notepad in the start menu of xp.
# notepad_path [EDITOR] makes a PATH without any editor, except EDITOR;
# fake NAME LINE... puts a fake editor on it that runs the lines, and
# fake_window NAME one whose window has the app id notepad-CASE, for the case
# that the gate wrote last to $case_file. notepad_session [EDITOR] starts xp
# with this setting `editor`, and notices; opens APP_ID WORDS wants a window.
#
# Usage: . tests/xp-notepad-lib.sh
. "$(dirname "$0")/gate-lib.sh"
need foot
need jq
need dbus-daemon
need_bins chora choractl chora-xp

notepad_path() {
    local tool
    temp_config
    work=$XDG_CONFIG_HOME
    export HOME=$work/home
    export XDG_DATA_HOME=$work/data
    export XDG_DATA_DIRS=$work/none
    mkdir -p "$HOME" "$XDG_DATA_HOME" "$work/chora" "$work/path" "$work/fakes"
    for tool in /usr/bin/*; do
        case ${tool##*/} in
        "${1:-none}") ln -sf "$tool" "$work/path/${tool##*/}" ;;
        lowriter | mousepad | gedit | gnome-text-editor | kwrite | kate | xed | pluma | featherpad | leafpad | l3afpad | geany | nano | vim | vi | vim.* | vi.*) ;;
        *) ln -sf "$tool" "$work/path/${tool##*/}" ;;
        esac
    done
    export PATH=$bin:$work/fakes:$work/path
    case_file=$work/case
    echo none >"$case_file"
}

fake() {
    printf '%s\n' '#!/bin/sh' "${@:2}" >"$work/fakes/$1"
    chmod +x "$work/fakes/$1"
}

fake_window() { fake "$1" "exec foot -a \"notepad-\$(cat $case_file)\" sh -c 'sleep 600'"; }

notepad_session() {
    sed "s|^editor:.*|editor:${1:+ $1}|" "$repo/plugins/chora-xp/xp.yaml" >"$work/chora/chora-xp.yaml"
    export CHORA_LOG=$work/chora.log
    session_start 1280x800 -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
    xp_stands HEADLESS-1
    local bus="unix:path=$XDG_RUNTIME_DIR/bus"
    dbus-daemon --session --nofork --address="$bus" >"$work/dbus.log" 2>&1 &
    pids+=($!)
    for _ in $(seq 50); do
        [ -S "$XDG_RUNTIME_DIR/bus" ] && break
        sleep 0.2
    done
    grant screen.capture input.inject methods.call
    start_notify "$work/notify.log"
}

menu_visible() { ctl query id:xp-menu | jq -e '.[0].visible == true' >/dev/null; }
notice() {
    ctl call notify state.get 2>/dev/null |
        jq -e --arg s "$1" --arg b "$2" '.shown[]? | select(.summary == $s and (.body | contains($b)))' >/dev/null
}
wait_notice() {
    for _ in $(seq 60); do
        notice "$1" "$2" && return 0
        sleep 0.5
    done
    fail "no notice $1 / $2: $(ctl call notify state.get 2>&1)"
}
click_notepad() {
    local item x y w h
    click_xy 50 785
    for _ in $(seq 40); do
        menu_visible && break
        sleep 0.25
    done
    menu_visible || fail "the start button opens no start menu"
    sleep 1
    item=$(ctl query kind:image | jq -c '[.[] | select(.meta.text == "Notepad" and (.id | startswith("xp-item-")))] | .[0]')
    [ "$item" != null ] || fail "the start menu has no entry Notepad"
    read -r x y w h < <(jq -r '.rects | to_entries[0].value | map(floor) | join(" ")' <<<"$item")
    click_xy $((x + w / 2)) $((y + h / 2))
}
set_editor() { ctl call xp settings.set "{\"editor\": \"$1\"}" >/dev/null || fail "settings.set editor $1"; }
opens() { ctl wait --timeout 15 "app_id:$1 kind:surface" >/dev/null || fail "$2: $(ctl query kind:surface | jq -c "[.[].app_id]")"; }
