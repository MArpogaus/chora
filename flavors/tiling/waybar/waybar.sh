#!/bin/bash
# Starts waybar with the configuration of the tiling flavor on the outputs
# of chora-tiling only: an output of another window manager, such as
# chora-xp beside tiling, gets no panel. The outputs come from
# `choractl call tiling get_tags`; every other output is left out. After a
# SIGUSR1, which chora-tiling sends when an output comes or goes, and every
# 30 seconds in case that signal is lost, the script reads the outputs again, and when the left-out
# ones changed it starts waybar again with them. It ends when waybar
# ends, and passes SIGUSR2, the reload of the unit, on to waybar. When the
# configuration changed, as with the hours of the clock, it starts waybar
# again instead: a waybar that reads it again keeps each value that it had.
# A SIGRTMIN+6, which chora-tiling sends when a screen goes, or one that came has no
# panel, ends a waybar that hangs and starts the next.
# Without an answer of tiling within 10 seconds, the panel shows on every
# output, with a line on stderr. jq is needed.
# The pids of this script and of waybar are written to panel.pid and
# waybar.pid in chora-tiling of the runtime directory, so that chora-tiling
# can push a change (SIGRTMIN+1), a new word of the helper door (SIGRTMIN+2)
# and a new theme (SIGUSR2) without a unit. While waybar starts again there is
# no waybar.pid, so that no signal goes to a pid that ended.
# The style is copied into the runtime directory with the colours and the
# icons of the theme that chora-tiling wrote there, or else of the flavor;
# the colors.css of the folder chora/tiling of the config directory wins
# when it is newer than the one that chora-tiling wrote. A SIGUSR2 copies
# them again, so a new theme shows after the reload of the unit.
# Waybar starts with SIGUSR1, SIGUSR2 and SIGRTMIN+1 to SIGRTMIN+5 ignored: a push from
# chora-tiling that arrives before waybar has its handlers is lost, where
# the default action would end waybar without a word. Waybar sets its own
# handlers later.
# One panel per session: the script holds the lock panel.lock in that folder
# for as long as it and its waybar run, and a second start (the panel unit
# beside the panel that chora-tiling started, or the other way round) says so
# on stderr and ends with 0, so that a session never draws two bars.
# With a German locale words-de.json gives the bar its fixed words.
# The clock of waybar stays empty when the locale of the session is not
# installed, so it gets the locale C then.
# The clock reads 12 hours when clock.hours of the system settings says so.
# The bar and its text are as large as appearance.text_size of the system
# settings says. Where the doors would not fit beside each other on the
# narrowest output of tiling, also one that comes later, the bar is short: it
# leaves out the month, which the tooltip of the clock has, the network, the
# name of the helper, of which it says only the state, and the layout, of which
# it says only how many windows are hidden, and takes the largest size that
# fits then (bar_form). The whole bar needs 1280 pixels at
# 100 percent, and 1400 in German; the short one 1000, and 1030 in German, and
# 55 more with a battery. The height and each length of the style are times
# the percent, the hairlines stay, and the icons come from their large files
# (sized_style).
# The file waybar.json in chora/tiling of the config directory, when it holds a
# JSON object, is merged over the config of the flavor, `include` and `output`
# excepted. The commands of the bar find their scripts in CHORA_FLAVOR_DIR, by
# default the folder above DIR.
# Usage: sh waybar.sh DIR   DIR: the waybar folder of the flavor
command -v jq >/dev/null 2>&1 || {
    echo "waybar.sh: jq is not installed; the panel of the tiling flavor needs it" >&2
    exit 1
}
dir=$1
export CHORA_FLAVOR_DIR="${CHORA_FLAVOR_DIR:-$(cd "$dir/.." && pwd)}"
# shellcheck source=flavors/shared/runtime.sh
. "${CHORA_SHARED_DIR:-$(dirname "$0")/../../shared}/runtime.sh"
config=$runtime/chora-tiling-waybar.json
style=$runtime/chora-tiling-waybar

pids=$runtime/chora-tiling
# shellcheck disable=SC2174
mkdir -p -m 700 "$pids"
export CHORA_PANEL="$pids"
if command -v flock >/dev/null 2>&1; then
    exec 9>"$pids/panel.lock"
    flock -n 9 || {
        echo "waybar.sh: the panel of this session already runs; this start ends" >&2
        exit 0
    }
else
    echo "waybar.sh: flock (util-linux) is not installed; this start cannot tell whether the panel already runs" >&2
fi

clock_config() {
    [ "$(choractl get clock.hours 2>/dev/null)" = 12 ] || {
        echo '{}'
        return
    }
    echo '{"clock": {"format": "{0:L%a %d %b} {0:%I:%M %p}"}}'
}

locale_config() {
    if command -v locale >/dev/null 2>&1 && [ -n "$(locale 2>&1 >/dev/null)" ]; then
        echo '{"clock": {"locale": "C"}}'
    else
        echo '{}'
    fi
}

text_size() {
    size=$(choractl get appearance.text_size 2>/dev/null)
    case $size in 125 | 150) echo "$size" ;; *) echo 100 ;; esac
}

fitting_percent() {
    fits=$(choractl outputs 2>/dev/null | jq -r --argjson wanted "$wanted" --argjson need "$1" --argjson tiling "${tiling:-[]}" \
        '[.[] | select(.name as $n | $tiling | index($n)) | .size[0] * 100 / $need | floor] + [$wanted] | [min, 100] | max' 2>/dev/null)
    echo "${fits:-$wanted}"
}

bar_form() {
    case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in de*) need=1400 ;; *) need=1280 ;; esac
    whole=$(fitting_percent "$need")
    need=$((need == 1400 ? 1030 : 1000))
    for battery in /sys/class/power_supply/BAT*; do
        [ ! -e "$battery" ] || {
            need=$((need + 55))
            break
        }
    done
    if [ "$whole" -lt "$wanted" ]; then
        echo "$(fitting_percent "$need") short"
    else
        echo "$whole whole"
    fi
}

size_config() {
    height="{\"height\": $((32 * ${form% *} / 100))}"
    case $form in
    "100 whole") echo '{}' ;;
    *whole) echo "$height" ;;
    *) jq -n --argjson height "$height" --argjson clock "$(clock_config)" \
        '$height + {
            "modules-left": (["custom/apps", "custom/looks", "custom/sep1", "custom/tags"] + [range(1; 10) | "custom/tag\(.)"] + ["custom/layout"]),
            "custom/layout": {exec: "sh \"$CHORA_FLAVOR_DIR/waybar/layout.sh\" short"},
            "custom/helper": {exec: "sh \"$CHORA_FLAVOR_DIR/waybar/helper.sh\" short"},
            "modules-right": ["custom/helper", "custom/volume", "battery", "tray", "custom/sep3", "custom/keys", "custom/settings", "custom/power"],
            clock: {format: (if $clock == {} then "{:L%a %d %H:%M}" else "{0:L%a %d} {0:%I:%M %p}" end)}
        }' ;;
    esac
}

sized_style() {
    awk -v percent="$1" '{
        line = percent == 100 ? "" : $0
        while (match(line, /[0-9]+px/)) {
            size = substr(line, RSTART, RLENGTH - 2)
            out = out substr(line, 1, RSTART - 1) (size == 1 ? size : size * percent / 100) "px"
            line = substr(line, RSTART + RLENGTH)
        }
        if (percent != 100) {
            $0 = out line
            gsub(/\.svg"\), url/, "@2.svg\"), url")
        }
        out = ""
        print
    }'
}

words_config() {
    case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
    de*) cat "$dir/words-de.json" 2>/dev/null || echo "{}" ;;
    *) echo '{}' ;;
    esac
}

prepare() {
    wanted=$(text_size)
    form=$(bar_form)
    jq -n --arg include "$dir/config.jsonc" --argjson outputs "${outputs:-[\"*\"]}" \
        --argjson clock "$(clock_config)" --argjson size "$(size_config)" --argjson words "$(words_config)" --argjson own "$(own_config)" \
        --argjson locale "$(locale_config)" \
        '$words * $clock * $size * $locale * $own + {include: [$include], output: $outputs}' >"$config"
    # shellcheck disable=SC2174
    mkdir -p -m 700 "$style" "$style/icons"
    sized_style "${form% *}" <"$dir/style.css" >"$style/style.css"
    case $form in *short) echo '#clock, #custom-layout { min-width: 0; }' >>"$style/style.css" ;; esac
    from=$dir
    own=${XDG_CONFIG_HOME:-$HOME/.config}/chora/tiling
    made=$pids/theme
    [ -f "$made/colors.css" ] && from=$made
    if [ -f "$own/colors.css" ] && { [ "$from" = "$dir" ] || [ "$own/colors.css" -nt "$made/colors.css" ]; }; then
        from=$own
    fi
    cp "$from/colors.css" "$style/colors.css"
    cp "$from"/icons/*.svg "$style/icons/" 2>/dev/null || cp "$dir"/icons/*.svg "$style/icons/"
}

first_tags() {
    printf '%s' "$tiling" | jq -r '"", .[]' | while IFS= read -r name; do
        WAYBAR_OUTPUT_NAME=$name sh "$dir/tags.sh" 2>/dev/null
    done
}

bar_ends() {
    while :; do
        wait "$pid"
        ended=$?
        kill -0 "$pid" 2>/dev/null || return 0
    done
}

stop_bar() {
    rm -f "$pids/waybar.pid"
    kill "$pid" 2>/dev/null
    { timeout 5 tail -f --pid="$pid" /dev/null || kill -s KILL "$pid"; } 2>/dev/null 9>&- &
}

renew() {
    before=$(cat "$config" 2>/dev/null)
    prepare
    [ -n "$pid" ] || return
    if [ "$before" = "$(cat "$config")" ]; then
        kill -USR2 "$pid" 2>/dev/null
    else
        again=1
        stop_bar
    fi
}

anew() {
    [ -n "$pid" ] || return
    again=1
    rm -f "$pids/waybar.pid"
    kill -s KILL "$pid" 2>/dev/null
}

pid=""
again=""
look=""
trap '[ -z "$pid" ] || kill "$pid" 2>/dev/null; exit 0' TERM INT
trap 'look=1' USR1
trap renew USR2
trap anew RTMIN+6
echo $$ >"$pids/panel.pid"

tiling_outputs() {
    choractl call tiling get_tags 2>/dev/null | jq -c '[.outputs[].name]' 2>/dev/null
}

panel_outputs() {
    choractl outputs 2>/dev/null | jq -c --argjson tiling "$1" \
        '[.[].name | select(. as $n | $tiling | index($n) | not) | "!" + .] + ["*"]'
}

own_config() {
    file=${XDG_CONFIG_HOME:-$HOME/.config}/chora/tiling/waybar.json
    [ -f "$file" ] && jq -c 'if type == "object" then del(.include, .output) else {} end' "$file" 2>/dev/null || echo '{}'
}

tiling=""
for _ in 1 2 3 4 5 6 7 8 9 10; do
    tiling=$(tiling_outputs) && [ -n "$tiling" ] && break
    sleep 1
done
if [ -z "$tiling" ]; then
    echo "waybar.sh: chora-tiling did not name its outputs; the panel shows on every output" >&2
fi

while :; do
    pid=""
    again=""
    if [ -n "$tiling" ]; then
        outputs=$(panel_outputs "$tiling")
        first_tags
    else
        outputs='["*"]'
    fi
    prepare
    trap '' USR1 USR2 RTMIN+1 RTMIN+2 RTMIN+3 RTMIN+4 RTMIN+5
    waybar --config "$config" --style "$style/style.css" 9>&- &
    pid=$!
    trap - RTMIN+1 RTMIN+2 RTMIN+3 RTMIN+4 RTMIN+5
    trap 'look=1' USR1
    trap renew USR2
    look=1
    echo "$pid" >"$pids/waybar.pid"
    while kill -0 "$pid" 2>/dev/null; do
        if [ -z "$look" ]; then
            timeout 30 tail -f --pid="$pid" /dev/null 9>&- &
            rest=$!
            wait "$rest"
            kill "$rest" 2>/dev/null
        fi
        look=""
        [ -z "$again" ] || break
        now=$(tiling_outputs) || now=""
        [ -n "$now" ] || continue
        next=$(panel_outputs "$now")
        tiling=$now
        if { [ -n "$next" ] && [ "$next" != "$outputs" ]; } ||
            { [ "$wanted" != 100 ] && [ "$(bar_form)" != "$form" ]; }; then
            stop_bar
            bar_ends
            continue 2
        fi
    done
    bar_ends
    [ -n "$again" ] || exit "$ended"
done
