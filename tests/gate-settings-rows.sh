#!/bin/bash
# The settings of every look, drawn by each look in its own style: with
# Super+comma they open, the arrows and the pointer change them, and the
# look, the sound server and settings.yaml follow at once. For each look:
# 1. Super+comma opens them, and they name the level of the sound server.
# 2. Left and Right switch between light and dark, live.
# 3. A click takes the word 12 hours, one on the track of the volume sets
#    the level, and a change of the volume by its key shows.
# 4. The row of the text size steps to the next one, and names it.
# 5. The row of the terminal steps to the next installed one, and names it.
# 6. The last row has the voice agent, here a stand-in, mute the microphone.
# 7. Escape closes them, and the key of the terminal starts that one.
#
# xp keeps the dialogs of XP: Super+comma opens the Control Panel and closes
# it, the arrows and Return go through a category to Display Properties, and
# Effects switches the motion of the windows and dark mode of every look.
# Set Program Access and Defaults chooses the terminal.
#
# The nodes that take the pointer are named LOOK-settings-ROW-track, the
# words of the volume LOOK-settings-sound-level. In mc, whose column has two
# sets of nodes for its fades, each word takes the pointer by itself.
#
# Usage: tests/gate-settings-rows.sh [LOOK...]   BIN: directory with the binaries
#   LOOK   tiling, construct, mc or xp (default: all)
#   SHOTS  a directory that keeps the captures as settings-rows-LOOK-CASE.png
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-tiling chora-mc chora-xp
need python3
export PATH=$bin:$PATH
unset DBUS_SESSION_BUS_ADDRESS
looks=("$@")
[ ${#looks[@]} -gt 0 ] || looks=(tiling construct mc xp)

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
fake_kitty() {
    printf '#!/bin/sh\necho kitty >>%s\n' "$XDG_CONFIG_HOME/started" >"$XDG_CONFIG_HOME/fakes/kitty"
    chmod +x "$XDG_CONFIG_HOME/fakes/kitty"
}
fake_agent() {
    mkfifo "$XDG_CONFIG_HOME/voice"
    exec 3<>"$XDG_CONFIG_HOME/voice"
    python3 -I "$repo/tests/fake-voice.py" "$XDG_CONFIG_HOME/claims" <&3 >/dev/null 2>&1 &
    pids=("$!" "${pids[@]}")
    until_ok "ctl call voice state >/dev/null 2>&1" 60 || fail "the stand-in of the voice agent exports no methods"
    echo 'voice.state {"state": "listening"}' >&3
}
start() {
    mkdir -p "$XDG_CONFIG_HOME/chora"
    echo 'test_accept_injected_keys: true' >"$XDG_CONFIG_HOME/chora/chora-$1.yaml"
    case $1 in
        construct) session_start 1280x800 -- "$bin/chora-construct" ;;
        tiling) session_start 1280x800 -- "$bin/chora-tiling" --no-companions ;;
        mc) MC_WEATHER=off session_start 1280x800 -- "$bin/chora-mc" --manage-windows ;;
        xp) session_start 1280x800 -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme" ;;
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
part() {
    local set
    [ "$1" = mc ] || {
        ctl query "id:$1-settings-$2"
        return
    }
    for set in 0 1; do ctl query "id:mc-r$set-right-settings-$2"; done |
        jq -s 'add | map(select(.opacity > 0 and any(.rects[]?; .[2] * .[3] > 1)))'
}
opened() { part "$1" sound-level | jq -e 'length > 0' >/dev/null; }
closed() { ctl call "$1" state.get '{}' | jq -e '.open | length == 0' >/dev/null; }
terminal_is() { part "$1" terminal-program | jq -e --arg t "$2" '.[0].text == $t' >/dev/null; }
text_is() { part "$1" text-program | jq -e --arg t "$2" '.[0].text == $t' >/dev/null; }
sound_says() { part "$1" sound-level | jq -e --arg t "$2" '.[0].text == $t' >/dev/null; }
system_has() { [ "$(ctl get "$1")" = "$2" ]; }
click_share() {
    local x y
    until_ok "part $1 $2 | jq -e 'length > 0' >/dev/null" 60 || fail "$1: no part $2"
    read -r x y < <(part "$1" "$2" | jq -r --argjson s "$3" '.[0].rects | to_entries[0].value | "\(.[0] + .[2] * $s | round) \(.[1] + .[3] / 2 | round)"')
    click_xy "$x" "$y"
}

there() { ctl query "id:$1" | jq -e 'any(.[]; (.rects | length) > 0)' >/dev/null; }
gone() { ! there "$1"; }
click_id() {
    until_ok "there $1" 60 || fail "xp: no node $1"
    click_node "$1"
}
xp_effects() {
    key Super+comma
    until_ok "there $panel-category-0" 60 || fail "xp: Super+comma opens no Control Panel"
    key Down
    key Return
    until_ok "there $panel-task-0" 60 || fail "xp: Return on a category shows no tasks"
    key Down
    key Return
    until_ok "there xp-dlg-display-content-c-tab-3" 60 || fail "xp: Return on a task opens no Display Properties"
    click_id xp-dlg-display-content-c-tab-3
    click_id xp-dlg-display-content-c-effects
    until_ok "there xp-dlg-effects-content-c-motion" 60 || fail "xp: Effects does not open"
}
xp_look() {
    local panel=xp-dlg-control-content-c
    key Super+comma
    until_ok "there $panel-category-0" 60 || fail "xp: Super+comma opens no Control Panel"
    shot xp control
    key Super+comma
    until_ok "gone $panel-category-0" 60 || fail "xp: Super+comma leaves the Control Panel open"
    ok "xp: Super+comma opens the Control Panel and closes it"
    xp_effects
    click_id xp-dlg-effects-content-c-motion
    click_id xp-dlg-effects-content-c-dark
    shot xp effects
    click_id xp-dlg-effects-content-c-ok
    until_ok "system_has effects.motion false" 60 || fail "xp: Effects left effects.motion at $(ctl get effects.motion)"
    until_ok "system_has appearance.dark true" 60 || fail "xp: Effects left appearance.dark at $(ctl get appearance.dark)"
    until_ok "gone xp-dlg-effects-content-c-motion" 60 || fail "xp: OK leaves Effects open"
    ok "xp: Effects switches the motion of the windows and dark mode of every look"
    key Super+comma
    until_ok "there $panel-back" 60 || fail "xp: the Control Panel is not where it was"
    click_id "$panel-back"
    shot xp control-panel
    click_id "$panel-category-1"
    click_id xp-dlg-defaults-content-c-kitty
    shot xp defaults
    click_id xp-dlg-defaults-content-c-ok
    until_ok "system_has programs.terminal '\"kitty\"'" 60 || fail "xp: the defaults left programs.terminal at $(ctl get programs.terminal)"
    ok "xp: Set Program Access and Defaults chooses the terminal of every look"
}

for look in "${looks[@]}"; do
    temp_config
    fake_sound
    fake_kitty
    start "$look"
    if [ "$look" = xp ]; then
        xp_look
        stop
        continue
    fi
    fake_agent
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

    clock=(clock-track 0.75) sound=sound-track
    [ "$look" != mc ] || clock=(clock-1-hit 0.5) sound=sound-bar-hit
    click_share "$look" "${clock[@]}"
    until_ok "system_has clock.hours 12" 60 || fail "$look: a click on 12 hours: $(ctl get clock.hours)"
    click_share "$look" "$sound" 0.7
    until_ok "sound_says $look 70%" 60 || fail "$look: a click on the track gave no 70%"
    until_ok "grep -qx 0.70 '$XDG_CONFIG_HOME/level'" 60 || fail "$look: the sound server has $(cat "$XDG_CONFIG_HOME/level")"
    key XF86AudioRaiseVolume
    until_ok "sound_says $look 75%" 60 || fail "$look: the key of the volume did not show"
    shot "$look" dark
    ok "$look: the pointer takes a word and a level, and a volume key shows"

    until_ok "text_is $look Normal" 60 || fail "$look: the text is not Normal at first"
    text=(text-track 0.9)
    [ "$look" != mc ] || text=(text-program-hit 0.5)
    click_share "$look" "${text[@]}"
    until_ok "system_has appearance.text_size 125" 60 || fail "$look: the step to the next text size: $(ctl get appearance.text_size)"
    until_ok "text_is $look Large" 60 || fail "$look: the settings do not name the size Large"
    shot "$look" text
    ok "$look: the pointer steps to the next text size"

    until_ok "terminal_is $look Foot" 60 || fail "$look: the settings do not name foot"
    terminal=(terminal-track 0.9)
    [ "$look" != mc ] || terminal=(terminal-program-hit 0.5)
    click_share "$look" "${terminal[@]}"
    until_ok "system_has programs.terminal '\"kitty\"'" 60 || fail "$look: the step to the next terminal: $(ctl get programs.terminal)"
    until_ok "terminal_is $look Kitty" 60 || fail "$look: the settings do not name kitty"
    shot "$look" terminal
    ok "$look: the pointer steps to the next terminal"

    hears=(hears-track 0.75)
    [ "$look" != mc ] || hears=(hears-1-hit 0.5)
    click_share "$look" "${hears[@]}"
    until_ok "grep -qs '\"mic\": true' '$XDG_CONFIG_HOME/claims.mute'" 60 || fail "$look: the voice agent still hears"
    shot "$look" mute
    ok "$look: the pointer switches the microphone of the helper off"

    key Escape
    until_ok "closed $look" 60 || fail "$look: Escape leaves the settings open"
    ok "$look: Escape closes the settings"
    key Super+Return
    until_ok "grep -qs kitty '$XDG_CONFIG_HOME/started'" 60 || fail "$look: Super+Return does not start kitty"
    ok "$look: Super+Return starts the chosen terminal"
    stop
done
