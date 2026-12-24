#!/bin/bash
# Customize Start Menu works from the start button on: the right button on
# Start opens the properties, Customize opens its dialog, and OK changes the
# menu at once and in the settings file: small icons and no
# Search. The menu stays on the screen.
#
# Usage: tests/gate-xp-customize.sh   BIN: directory with the binaries
#        SHOTS=DIR keeps the captures in DIR
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need_bins chora choractl chora-xp
shots=${SHOTS:-$(mktemp -d /tmp/gate-xp-customize.XXXXXX)}
mkdir -p "$shots"
temp_config
export HOME=$XDG_CONFIG_HOME/home
mkdir -p "$HOME"
session_start "1280x800@${SCALE:-1}" -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
grant screen.capture input.inject

nodes() { ctl query "$1" | jq -c '[.[] | select(.visible != false)]'; }
rect() { nodes "id:$1" | jq -r '(.[0].rects // {}) | to_entries[0].value // [] | map(floor) | join(" ")'; }
shown() { [ -n "$(rect "$1")" ]; }
start() { nodes kind:image | jq -r '[.[] | select(.id | startswith("xp-start-"))][0].id'; }
inject() { ctl inject >/dev/null || fail "inject"; }
click() {
    until_ok "shown $1" 30 || fail "$1 does not show"
    read -r x y w h <<<"$(rect "$1")"
    echo "[{\"pointer_move\": {\"position\": [$((x + w / 2)), $((y + h / 2))]}}, {\"click\": {\"button\": ${2:-272}}}]" | inject
}
start_shows() { shown "$(start)"; }
menu_open() { shown xp-item-0; }
titles() { nodes kind:image | jq -r '.[] | select(.id | startswith("xp-item-")) | .meta.text'; }

until_ok start_shows 60 || fail "no start button"
click "$(start)"
until_ok menu_open 30 || fail "the start menu does not open"
before=$(titles | wc -l)
titles | grep -qx Search || fail "the start menu has no Search"
read -r _ _ _ large <<<"$(rect xp-item-0)"
click "$(start)"
until_ok "! menu_open" 30 || fail "the start menu does not close"

click "$(start)" 273
click xp-ctx-0-4
dialog=xp-dlg-start-content-c
click xp-dlg-taskbar-content-c-customize-start
click "$dialog-small"
ctl capture "$shots/general.png" >/dev/null
click "$dialog-tab-1"
click "$dialog-Search"
ctl capture "$shots/advanced.png" >/dev/null
click "$dialog-ok"
until_ok "! shown $dialog-ok" 30 || fail "OK does not close the dialog"
click xp-dlg-taskbar-content-c-cancel
ok "the right button on Start leads to Customize"

click "$(start)"
until_ok menu_open 30 || fail "the start menu does not open again"
ctl capture "$shots/menu.png" >/dev/null
titles | grep -qx Search && fail "Search still shows"
[ "$(titles | wc -l)" = $((before - 1)) ] || fail "the menu has $(titles | wc -l) entries, it had $before with Search"
read -r _ y _ small <<<"$(rect xp-item-0)"
[ "$small" -lt "$large" ] || fail "the rows are $small pixels high with small icons, $large with large ones"
[ "$y" -gt 0 ] || fail "the menu starts above the screen"
grep -A6 "^start_menu:" "$XDG_CONFIG_HOME/chora/chora-xp.yaml" | grep -q "icons: small" || fail "the settings file does not keep the change"
ok "the start menu follows, now and after a restart"
