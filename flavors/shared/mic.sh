#!/bin/sh
# The microphone of the machine in every look, the key XF86AudioMicMute:
# off for every program, and the voice agent is told, so that the bar, the
# chat and the badge say so too. A helper that the person had switched off
# before stays off when the key switches the microphone on again: the file
# `chora-mic.helper` in the runtime directory says that the key did it. (A
# click on the mark of the helper only stops the helper, so that a call in
# the browser goes on.) A short notice says what holds now; the next press
# replaces it.
# Usage: sh mic.sh [toggle|on|off]
. "$(dirname "$0")/runtime.sh"
. "$(dirname "$0")/notice.sh"
source=@DEFAULT_AUDIO_SOURCE@
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*)
    app=Mikrofon
    on="Mikrofon an"
    off="Mikrofon aus"
    none="Kein Mikrofon gefunden"
    ;;
*)
    app=Microphone
    on="Microphone on"
    off="Microphone off"
    none="No microphone found"
    ;;
esac
helper=$runtime/chora-mic.helper
hears() {
    choractl call voice state 2>/dev/null | tr -d ' \n' | grep -q '"mic":false'
}
level=$(timeout 2 wpctl get-volume "$source" 2>/dev/null) || {
    flash "$app" "$none"
    exit 1
}
want=${1:-toggle}
if [ "$want" = toggle ]; then
    want=off
    case $level in *MUTED*) want=on ;; esac
fi
case $want in
on)
    timeout 2 wpctl set-mute "$source" 0
    [ ! -e "$helper" ] || choractl call voice mute '{"mic": false}' >/dev/null 2>&1
    rm -f "$helper"
    flash "$app" "$on"
    ;;
off)
    timeout 2 wpctl set-mute "$source" 1
    case $level in
    *MUTED*) ;;
    *) rm -f "$helper" ;;
    esac
    if hears; then
        : >"$helper"
        choractl call voice mute '{"mic": true}' >/dev/null 2>&1
    fi
    flash "$app" "$off"
    ;;
*)
    echo "usage: sh mic.sh [toggle|on|off]" >&2
    exit 2
    ;;
esac
exit 0
