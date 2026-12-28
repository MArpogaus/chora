#!/bin/sh
# Opens a file with the program that the person has for it (xdg-open), and
# says so in a notice when there is none, or no xdg-open. The press on the
# notice of a screenshot or a recording runs it (notice.sh). xdg-open ends
# with 3 when it finds no program and with 4 when the program fails; other
# codes can be those of the program itself. German with a German locale.
# Usage: sh open.sh FILE
. "$(dirname "$0")/notice.sh"
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*) none="Kein Programm öffnet diese Datei" ;;
*) none="No program opens this file" ;;
esac
xdg-open "$1" >/dev/null 2>&1
case $? in
3 | 4 | 127) notice Files "$none" "$1" ;;
esac
