#!/bin/sh
# The list of a call that asks what to share: the screens and the windows,
# one row each, on stdin; the chosen row goes to stdout. fuzzel shows it with
# the config file of the look that runs, wide enough for the names of the
# windows. A config file that the look wrote from its theme goes before
# the one of its folder. German with a German locale.
# Usage: sh share.sh   (chooser_cmd of xdg-desktop-portal-wlr)
#   CHORA_FLAVOR_DIR  the folder of the look
. "$(dirname "$0")/runtime.sh"
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*) prompt="Teilen  " ;;
*) prompt="Share  " ;;
esac
folder=${CHORA_FLAVOR_DIR:-}
written=${runtime:-}/chora-$(basename "$folder")
for file in "$written/theme/fuzzel.ini" "$written/fuzzel.ini" "$folder/theme/fuzzel.ini" "$folder/fuzzel.ini"; do
    [ -f "$file" ] || continue
    set -- --config "$file"
    break
done
exec fuzzel "$@" --dmenu --prompt "$prompt" --width 80
