#!/bin/bash
# The settings of every look, drawn by each look in its own style: with
# Super+comma they open, the arrows and the pointer change them, and the
# look, the sound server and settings.yaml follow at once. For each look:
# 1. Super+comma opens them, and they name the level of the sound server.
# 2. Left and Right switch between light and dark, live.
# 3. A click takes the word 12 hours, one on the track of the volume sets
#    the level, and a change of the volume by its key shows.
# 4. Escape closes them.
#
# The nodes that take the pointer are named GROUP-ROW-track, the words of
# the volume GROUP-sound-level.
#
# Usage: tests/gate-settings-rows.sh [LOOK...]   BIN: directory with the binaries
#   LOOK   tiling or construct (default: all)
#   SHOTS  a directory that keeps the captures as settings-rows-LOOK-CASE.png
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-tiling
need python3
export PATH=$bin:$PATH
unset DBUS_SESSION_BUS_ADDRESS
looks=("$@")
[ ${#looks[@]} -gt 0 ] || looks=(tiling construct)

fake_sound() {
    mkdir -p "$XDG_CONFIG_HOME/fakes"
    cat >"$XDG_CONFIG_HOME/fakes/wpctl" <<SH
#!/bin/sh
level=$XDG_CONFIG_HOME/level
case \$1 in
get-volume) echo "Volume: \$(cat "\$level")" ;;
set-volume)
    for share; do :; done
    case \$share in
    *%+) awk -v p="\${share%\%+}" '{ printf "%.2f\n", \$1 + p / 100 }' "\$level" >"\$level.new" ;;
    *%-) awk -v p="\${share%\%-}" '{ printf "%.2f\n", \$1 - p / 100 }' "\$level" >"\$level.new" ;;
    *) awk -v p="\${share%\%}" 'BEGIN { printf "%.2f\n", p / 100 }' >"\$level.new" ;;
    esac
    mv "\$level.new" "\$level"
    ;;
esac
SH
    chmod +x "$XDG_CONFIG_HOME/fakes/wpctl"
    echo 0.40 >"$XDG_CONFIG_HOME/level"
    export PATH=$XDG_CONFIG_HOME/fakes:$PATH
}
start() {
    mkdir -p "$XDG_CONFIG_HOME/chora"
    echo 'test_accept_injected_keys: true' >"$XDG_CONFIG_HOME/chora/chora-$1.yaml"
    case $1 in
        construct) session_start 1280x800 -- "$bin/chora-construct" ;;
        tiling) session_start 1280x800 -- "$bin/chora-tiling" --no-companions ;;
    esac
    grant input.inject screen.capture
    wait_exported "$1" || fail "$1 exports no methods"
    settle
}
stop() {
    ctl quit >/dev/null 2>&1
    wait "${pids[-1]}" 2>/dev/null
    unset 'pids[-1]'
}
shot() {
    [ -n "${SHOTS:-}" ] || return 0
    settle
    ctl capture --output HEADLESS-1 "$SHOTS/settings-rows-$1-$2.png" >/dev/null || fail "$1: the capture $2"
}
opened() { ctl query "id:$1-settings-sound-level" | jq -e 'length > 0' >/dev/null; }
closed() { ctl call "$1" state.get '{}' | jq -e '.open | length == 0' >/dev/null; }
sound_says() { ctl query "id:$1-settings-sound-level" | jq -e --arg t "$2" '.[0].text == $t' >/dev/null; }
system_has() { [ "$(ctl get "$1")" = "$2" ]; }
click_share() {
    local x y
    read -r x y < <(ctl query "id:$1" | jq -r --argjson s "$2" '.[0].rects | to_entries[0].value | "\(.[0] + .[2] * $s | round) \(.[1] + .[3] / 2 | round)"')
    click_xy "$x" "$y"
}

for look in "${looks[@]}"; do
    temp_config
    fake_sound
    start "$look"
    key Super+comma
    until_ok "opened $look" 60 || fail "$look: Super+comma opens no settings"
    until_ok "sound_says $look 40%" 60 || fail "$look: the settings do not say 40%"
    ok "$look: Super+comma opens the settings, and they name the level of the sound"

    key Right
    key Left
    until_ok "system_has appearance.dark false" 60 || fail "$look: Left did not make it light: $(ctl get appearance.dark)"
    shot "$look" light
    key Right
    until_ok "system_has appearance.dark true" 60 || fail "$look: Right did not make it dark: $(ctl get appearance.dark)"
    ok "$look: the arrows switch between light and dark"

    click_share "$look-settings-clock-track" 0.75
    until_ok "system_has clock.hours 12" 60 || fail "$look: a click on 12 hours: $(ctl get clock.hours)"
    click_share "$look-settings-sound-track" 0.7
    until_ok "sound_says $look 70%" 60 || fail "$look: a click on the track gave no 70%"
    until_ok "grep -qx 0.70 '$XDG_CONFIG_HOME/level'" 60 || fail "$look: the sound server has $(cat "$XDG_CONFIG_HOME/level")"
    key XF86AudioRaiseVolume
    until_ok "sound_says $look 75%" 60 || fail "$look: the key of the volume did not show"
    shot "$look" dark
    ok "$look: the pointer takes a word and a level, and a volume key shows"

    key Escape
    until_ok "closed $look" 60 || fail "$look: Escape leaves the settings open"
    ok "$look: Escape closes the settings"
    stop
done
