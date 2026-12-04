#!/bin/bash
# The settings service (backlog N2, beat 6 of design/demo-playbook.md):
# one setting, appearance.dark in chora/settings.yaml, switches every look
# live and survives a restart. For each look:
# 1. `choractl set appearance.dark false` shows the light variant and
#    `true` the dark one, at once, in a capture: construct its dark sky
#    and glass, tiling its palette Ink (the focus border of a window), mc
#    its dark background; xp keeps Luna, since XP has no dark theme
#    (docs/configuration.md#system-settings).
# 2. `choractl get appearance.dark` answers the value, and the file has it.
# 3. After a restart of the session the look starts in the value of the
#    file: the value other than the default of the look.
# Last, the MCP tool set_setting, which the assistant calls after the
# person confirmed it, changes the setting the same way.
#
# The look `names` is no session: it fails while a look or the assistant
# reads a theme of its own, as a key of its settings or by a name of its own
# (`construct.theme`, `mc.theme`, `tiling.theme`, `xp.theme`, `CLIENT.theme`,
# the settings `theme` and `look.theme`, the `voice_hud: own` reader, the
# old key `keys`). The theme is one setting, `appearance.dark`, that
# `chora_kit::settings::Common` carries to every look (ar-4, ar-12). The
# same patterns are rows of tools/copies.toml at max 0.
#
# A probe is a pixel that the theme of the look colours: the sky and a
# glass panel of construct (light or dark by their brightness), the focus
# border of tiling near its top, where its gradient starts at the accent
# of Ink (#a78bfa) or Paper (#6d4aff), the background of mc and the
# taskbar of xp. `expect LOOK CASE WANT` waits up to 10 s for WANT, light
# or dark, or for xp the colour of the probe that dark mode keeps.
#
# Usage: tests/gate-settings-dark.sh [LOOK...]   BIN: directory with the binaries
#   LOOK   names, construct, tiling, mc or xp (default: all five)
#   SHOTS  a directory that keeps the captures as settings-dark-LOOK-CASE.png
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-tiling chora-mc chora-xp chora-probe
need jq
need python3
export PATH=$bin:$PATH
unset DBUS_SESSION_BUS_ADDRESS
looks=("$@")
[ ${#looks[@]} -gt 0 ] || looks=(names construct tiling mc xp)

start() {
    case $1 in
        construct) session_start 1280x800 -- "$bin/chora-construct" ;;
        tiling) session_start 1280x800 -- "$bin/chora-tiling" --no-companions ;;
        mc) session_start 1280x800 -- "$bin/chora-mc" ;;
        xp) session_start 1280x800 -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme" ;;
    esac
    grant screen.capture
    if [ "$1" = tiling ]; then
        local started
        started=$(ctl run "$bin/chora-probe" window 0 0 0) || fail "tiling: the run of a window"
        run_pid "$(sed -n 's/.*"pid":[[:space:]]*\([0-9]*\).*/\1/p' <<<"$started")"
        until_ok "ctl query 'kind:surface' | jq -e 'length > 0' >/dev/null" 40 || fail "tiling: no window"
    fi
    settle
}
stop() {
    ctl quit >/dev/null 2>&1
    wait "${pids[-1]}" 2>/dev/null
    unset 'pids[-1]'
}
shot() {
    local file=$shots/settings-dark-$1-$2.png
    settle
    ctl capture --output HEADLESS-1 "$file" >/dev/null || fail "$1: the capture $2"
    echo "$file"
}
probe() {
    case $1 in
        construct) echo "640 40 600 500" ;;
        tiling) echo "12 60" ;;
        mc) echo "4 796" ;;
        xp) echo "640 790" ;;
    esac
}
luma() {
    local r g b
    read -r r g b _ < <(pixel "$@")
    echo $(((r * 299 + g * 587 + b * 114) / 1000))
}
shade() {
    if [ "$(luma "$@")" -lt 90 ]; then echo dark; else echo light; fi
}
nearest_accent() {
    local r g b
    read -r r g b _ < <(pixel "$@")
    local ink=$(((r - 167) ** 2 + (g - 139) ** 2 + (b - 250) ** 2))
    local paper=$(((r - 109) ** 2 + (g - 74) ** 2 + (b - 255) ** 2))
    if [ "$ink" -lt 400 ] && [ "$ink" -lt "$paper" ]; then
        echo dark
    elif [ "$paper" -lt 400 ]; then
        echo light
    else
        echo "unknown($r $g $b)"
    fi
}
variant() {
    local p sky glass
    read -r -a p < <(probe "$1")
    case $1 in
        construct)
            sky=$(shade "$2" "${p[0]}" "${p[1]}")
            glass=$(shade "$2" "${p[2]}" "${p[3]}")
            if [ "$sky" = "$glass" ]; then echo "$sky"; else echo "sky $sky, glass $glass"; fi
            ;;
        tiling) nearest_accent "$2" "${p[@]}" ;;
        xp) pixel "$2" "${p[@]}" | cut -d' ' -f1-3 ;;
        *) shade "$2" "${p[@]}" ;;
    esac
}
shows() {
    file=$(shot "$1" "$2")
    got=$(variant "$1" "$file")
    [ "$got" = "$3" ]
}
expect() {
    file='' got=''
    until_ok "shows '$1' '$2' '$3'" 20 || fail "$1: $2 shows $got, want $3 ($file)"
}
set_dark() {
    ctl set appearance.dark "$2" >/dev/null || fail "$1: choractl set appearance.dark $2"
    [ "$(ctl get appearance.dark)" = "$2" ] || fail "$1: choractl get appearance.dark answers $(ctl get appearance.dark), want $2"
    grep -qx "  dark: $2" "$XDG_CONFIG_HOME/chora/settings.yaml" ||
        fail "$1: settings.yaml lacks dark: $2: $(cat "$XDG_CONFIG_HOME/chora/settings.yaml" 2>&1)"
}

own_theme() {
    local rs=(plugins crates services)
    grep -rnE --include='*.rs' '\b(construct|mc|tiling|xp)\.theme\b|\{client\}\.theme|theme_event\(' "${rs[@]}"
    grep -nE '^\s*pub theme: (Theme|String),|shown_theme|\blook\.theme\b' \
        plugins/chora-construct/src/*.rs plugins/chora-mc/src/*.rs plugins/chora-tiling/src/*.rs \
        plugins/chora-assistant/src/*.rs
    grep -rnE --include='*.rs' '== "own"|\("keys", "bindings"\)' plugins crates
    grep -nE '\btheme\b' flavors/tiling/look.sh | grep -E 'settings\.set|\\"theme\\"'
}
for look in "${looks[@]}"; do
    if [ "$look" = names ]; then
        found=$(own_theme)
        [ -z "$found" ] || fail "a theme or a name of its own, appearance.dark is the one: $(wc -l <<<"$found") lines: $(head -8 <<<"$found")"
        ok "names: no look and no assistant reads a theme of its own"
        continue
    fi
    temp_config
    shots=${SHOTS:-$XDG_CONFIG_HOME}
    mkdir -p "$shots"
    start "$look"
    if [ "$look" = xp ]; then
        luna=$(variant xp "$(shot xp before)")
        set_dark xp true
        expect xp dark "$luna"
        set_dark xp false
        expect xp light "$luna"
        ok "xp: dark mode keeps Luna, XP has no dark theme"
        stop
        continue
    fi
    set_dark "$look" false
    expect "$look" light light
    set_dark "$look" true
    expect "$look" dark dark
    ok "$look: appearance.dark switches the look live, light and dark"
    case $look in
        construct) kept=true want=dark ;;
        *) kept=false want=light ;;
    esac
    set_dark "$look" "$kept"
    stop
    start "$look"
    expect "$look" restart "$want"
    ok "$look: appearance.dark $kept survives a restart"
    if [ "$look" = construct ]; then
        out=$(mcp_py <<'PY' 2>&1
from gate_mcp import Mcp

mcp = Mcp()
answer = mcp.json("set_setting", {"key": "appearance.dark", "value": False})
if answer.get("value") is not False:
    raise SystemExit(f"set_setting answered {answer}")
print("set_setting set appearance.dark false")
PY
        ) || fail "construct: the MCP tool set_setting: $out"
        expect construct mcp light
        ok "construct: the MCP tool set_setting switches the look"
    fi
    stop
done
ok "appearance.dark: ${looks[*]}"
