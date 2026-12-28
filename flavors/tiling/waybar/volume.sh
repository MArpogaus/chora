#!/bin/sh
# The volume module of the panel: prints the volume of the default sound
# output, as wpctl of WirePlumber reads it within 2 seconds, as the JSON
# of a custom module of waybar: "Volume 40%" or "Muted" without a tooltip,
# which would say the word again and stand over the key list and the tiles
# under a pointer at rest, or "No sound" with the reason in the tooltip:
# "wpctl not found", "No output device" or "No answer". German with a
# German locale. The class of a level and of "Muted" is "level-en" or
# "level-de", for which style.css keeps the width of the longest word.
# Usage: sh volume.sh
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*)
    level_class="level-de"
    volume="Lautstärke" muted="Stumm" unavailable="Kein Ton"
    missing="wpctl nicht gefunden" none="Kein Ausgabegerät" hung="Keine Antwort"
    ;;
*)
    level_class="level-en"
    volume="Volume" muted="Muted" unavailable="No sound"
    missing="wpctl not found" none="No output device" hung="No answer"
    ;;
esac
say() { printf '{"text": "%s", "tooltip": "%s", "class": "%s"}\n' "$1" "$2" "$3"; }
command -v wpctl >/dev/null 2>&1 || {
    say "$unavailable" "$missing"
    exit 0
}
answer=$(timeout 2 wpctl get-volume @DEFAULT_AUDIO_SINK@ 2>/dev/null)
status=$?
case $status:$answer in
124:*) say "$unavailable" "$hung" ;;
0:"Volume: "*"[MUTED]"*) say "$muted" "" "$level_class" ;;
0:"Volume: "*)
    level=${answer#Volume: }
    shown=$(awk -v level="${level%% *}" -v word="$volume" 'BEGIN { printf "%s %d%%", word, level * 100 + 0.5 }')
    say "$shown" "" "$level_class"
    ;;
*) say "$unavailable" "$none" ;;
esac
