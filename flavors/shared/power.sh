#!/bin/sh
# The power menu of every look: the launcher in menu mode with the
# prompt Power and four words, Lock, Log out, Restart and Shut down (German
# with a German locale), and the action of the one that you choose. Log out,
# Restart and Shut down end the programs, so each asks once, with Cancel
# first: Return alone keeps the session. A word as the argument skips the
# menu and the question: lock, logout, restart or shutdown. Log out ends
# the session in XDG_SESSION_ID, else all sessions of the user. Lock runs
# the locker and says so in a notice when it does not start.
# Usage: sh power.sh [lock|logout|restart|shutdown]
#   CHORA_MENU    the menu command (default fuzzel); it gets --dmenu
#   CHORA_LOCKER  the lock command (default swaylock -f)
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*) lock="Sperren" logout="Abmelden" restart="Neustart" shutdown="Herunterfahren" prompt="Ausschalten  " cancel="Abbrechen" nolock="Sperren fehlgeschlagen" unlocked="Der Bildschirm ist nicht gesperrt." ;;
*) lock="Lock" logout="Log out" restart="Restart" shutdown="Shut down" prompt="Power  " cancel="Cancel" nolock="Cannot lock the screen" unlocked="The screen is not locked." ;;
esac
ask() {
    question=$1
    shift
    printf '%s\n' "$@" | ${CHORA_MENU:-fuzzel} --dmenu --prompt "$question" --lines $# --width 20
}
choice=$1
if [ -z "$choice" ]; then
    row=$(ask "$prompt" "$lock" "$logout" "$restart" "$shutdown") || exit 0
    case $row in
    "$lock") choice=lock ;;
    "$logout") choice=logout ;;
    "$restart") choice=restart ;;
    "$shutdown") choice=shutdown ;;
    *) exit 0 ;;
    esac
    [ "$choice" = lock ] || [ "$(ask "$row?  " "$cancel" "$row")" = "$row" ] || exit 0
fi
case $choice in
lock)
    locker=${CHORA_LOCKER:-swaylock -f}
    $locker && exit 0
    echo "power.sh: $locker did not lock the screen" >&2
    command -v notify-send >/dev/null 2>&1 && notify-send -a Power -u critical "$nolock" "$unlocked"
    exit 1
    ;;
logout)
    if [ -n "${XDG_SESSION_ID:-}" ]; then
        exec loginctl terminate-session "$XDG_SESSION_ID"
    fi
    exec loginctl terminate-user "${USER:-$(id -un)}"
    ;;
restart) exec systemctl reboot ;;
shutdown) exec systemctl poweroff ;;
esac
