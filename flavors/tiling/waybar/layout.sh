#!/bin/sh
# The layout word of the panel: prints the layout of the tag that the screen
# of the bar (WAYBAR_OUTPUT_NAME, else the current one) shows as the
# JSON of a custom module of waybar, a word of a person such as "Tile" or
# "Fair", never the internal name, and how many windows of the tag are
# hidden, so that nobody takes them for closed. The tooltip names the key
# that goes to the next layout, or the one that shows a hidden window
# again. German with a German locale. jq is needed.
# Usage: sh layout.sh
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*)
    tip="Nächste Anordnung"
    hidden="verborgen"
    tip_hidden="Fenster wieder zeigen"
    ;;
*)
    tip="Next layout"
    hidden="hidden"
    tip_hidden="Show the window again"
    ;;
esac
output=$(jq -nc --arg output "${WAYBAR_OUTPUT_NAME:-}" '{$output}')
state=$(choractl call tiling get_layout "$output" 2>/dev/null)
layout=$(printf '%s' "$state" | jq -r '.layout // empty' 2>/dev/null)
key=$(printf '%s' "$state" | jq -r '.keys.next_layout // empty' 2>/dev/null)
minimized=$(printf '%s' "$state" | jq -r '.minimized // 0' 2>/dev/null)
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*)
    case $layout in
    tile) word="Kacheln" ;;
    tile_left) word="Kacheln links" ;;
    tile_bottom) word="Kacheln unten" ;;
    tile_top) word="Kacheln oben" ;;
    fair) word="Raster" ;;
    fair_horizontal) word="Raster quer" ;;
    spiral) word="Spirale" ;;
    dwindle) word="Treppe" ;;
    max) word="Voll" ;;
    fullscreen) word="Vollbild" ;;
    magnifier) word="Lupe" ;;
    floating) word="Frei" ;;
    *) word="" ;;
    esac
    ;;
*)
    case $layout in
    tile) word="Tile" ;;
    tile_left) word="Tile left" ;;
    tile_bottom) word="Tile bottom" ;;
    tile_top) word="Tile top" ;;
    fair) word="Fair" ;;
    fair_horizontal) word="Fair rows" ;;
    spiral) word="Spiral" ;;
    dwindle) word="Dwindle" ;;
    max) word="Max" ;;
    fullscreen) word="Fullscreen" ;;
    magnifier) word="Magnifier" ;;
    floating) word="Floating" ;;
    *) word="" ;;
    esac
    ;;
esac
if [ "${minimized:-0}" -gt 0 ]; then
    word="$word · $minimized $hidden"
    tip=$tip_hidden
    key=$(printf '%s' "$state" | jq -r '.keys.restore_minimized // empty' 2>/dev/null)
fi
jq -nc --arg text "$word" --arg tooltip "$tip${key:+ ($key)}" '{$text, $tooltip}'
