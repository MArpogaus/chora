#!/bin/sh
# The look of the tiling flavor: light (Paper), dark (Ink) or system (the
# colour scheme of the desktop, the default). It sets appearance.dark of
# the settings of the system, which every look follows, and applies it at
# once. A refusal shows as a notice that says what stayed; the reason of
# choractl goes to stderr, as its words are English and name the tool.
# German with a German locale.
# Usage: sh look.sh light|dark|system
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*)
    app="Design"
    failed="Design nicht geändert"
    stayed="Das Design ist geblieben, wie es war."
    ;;
*)
    app="Theme"
    failed="Theme not changed"
    stayed="The theme stayed as it was."
    ;;
esac
case ${1:-} in
light) dark=false ;;
dark) dark=true ;;
system) dark=null ;;
*)
    echo "usage: sh look.sh light|dark|system" >&2
    exit 2
    ;;
esac
if ! reason=$(choractl set appearance.dark "$dark" 2>&1 >/dev/null); then
    command -v notify-send >/dev/null 2>&1 && notify-send -a "$app" "$failed" "$stayed"
    echo "look.sh: $reason" >&2
    exit 1
fi
