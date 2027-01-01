#!/bin/sh
# The helper module of the panel: prints the word of the helper door as
# chora-chat --door reads it from the presenter chora-assistant ("No
# helper", or the name and the state of a helper), as the JSON of a
# custom module of waybar. The word is the one
# door of the chat in the tiling flavor, and it has no tooltip. German with
# a German locale. A name can have any length, and a longer word pushes the
# doors of settings and power off the screen: when the word is longer than
# "atlas · question for you", or with "short", for the short bar of waybar.sh,
# longer than "atlas · listening", it says only the state of the helper.
# Usage: sh helper.sh [short]
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*) none="Kein Helfer" ;;
*) none="No helper" ;;
esac
word=$(chora-chat --door 2>/dev/null)
[ "${1:-}" = short ] && longest=18 || longest=25
[ "${#word}" -le "$longest" ] || word=${word##* · }
jq -cn --arg text "${word:-$none}" '{$text}'
