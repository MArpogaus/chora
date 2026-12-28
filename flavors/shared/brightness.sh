#!/bin/sh
# The brightness of the screen of a laptop in every look, the keys
# XF86MonBrightnessUp and XF86MonBrightnessDown: 5 % of the most a step, 1 %
# below 5 %, at least one level of the screen, and never dark. logind sets
# it for the session of the person, so that no other program and no right is
# needed. A short notice says the level; the next press replaces it.
# CHORA_BACKLIGHT_DIR stands for /sys/class/backlight in a test.
# Usage: sh brightness.sh up|down
. "$(dirname "$0")/runtime.sh"
. "$(dirname "$0")/notice.sh"
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*)
    app=Helligkeit
    none="Die Helligkeit dieses Bildschirms lässt sich nicht einstellen"
    ;;
*)
    app=Brightness
    none="This screen has no brightness to set"
    ;;
esac
light=""
for dir in "${CHORA_BACKLIGHT_DIR:-/sys/class/backlight}"/*; do
    [ -r "$dir/max_brightness" ] && light=$dir && break
done
[ -n "$light" ] || {
    flash "$app" "$none"
    exit 1
}
most=$(cat "$light/max_brightness")
now=$(cat "$light/brightness")
percent=$(((now * 100 + most / 2) / most))
case ${1:-} in
up)
    percent=$((percent < 5 ? percent + 1 : (percent / 5 + 1) * 5))
    next=$((now + 1))
    ;;
down)
    percent=$((percent <= 5 ? percent - 1 : ((percent + 4) / 5 - 1) * 5))
    next=$((now - 1))
    ;;
*)
    echo "usage: sh brightness.sh up|down" >&2
    exit 2
    ;;
esac
percent=$((percent < 1 ? 1 : percent > 100 ? 100 : percent))
level=$(((most * percent + 50) / 100))
[ "$level" -ne "$now" ] || [ "$percent" -eq 1 ] || level=$next
level=$((level < 1 ? 1 : level > most ? most : level))
percent=$(((level * 100 + most / 2) / most))
timeout 2 busctl call org.freedesktop.login1 /org/freedesktop/login1/session/auto \
    org.freedesktop.login1.Session SetBrightness ssu backlight "$(basename "$light")" "$level" >/dev/null 2>&1 || {
    flash "$app" "$none"
    exit 1
}
flash "$app" "$app $percent%"
