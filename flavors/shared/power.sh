#!/bin/sh
# The power menu of every look: the launcher in menu mode with the
# prompt Power and four words, Lock, Log out, Restart and Shut down (German
# with a German locale), and the action of the one that you choose. Log out,
# Restart and Shut down end the programs, so each says that unsaved work will
# be lost and asks once, with Cancel first: Return alone keeps the session. A word as the argument skips the
# menu and the question: lock, logout, restart or shutdown. Log out ends
# chora where chora-session runs it, which then ends the login; elsewhere the
# session in XDG_SESSION_ID, else all sessions of the user. Lock ends
# when the screen is locked, and at once when it is locked already; a notice
# says so when the locker does not start. The core keeps the session locked
# and shows black when a locker dies: keep-locked, which Lock runs in a unit
# of its own, as a child where no user manager runs, then starts it again,
# once a second, until the person unlocks. It writes 0 when the screen is
# locked, or the status of a locker that never locked it. A locker that a
# signal ends before it says so may have locked the core: one more try takes
# that lock over. The unit lasts as
# long as its last process: a locker whose configuration sends it to the
# background stays, but nobody starts it again. A restart or a shut
# down that the system refuses is a notice too.
# Usage: sh power.sh [lock|logout|restart|shutdown]
#   CHORA_MENU    the menu command (default fuzzel); it gets --dmenu
#   CHORA_LOCKER  the lock command (default swaylock, 1.8 or later); it stays in the
#                 foreground until the person unlocks, and with --ready-fd 1
#                 it writes an empty line when the screen is locked
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*) lock="Sperren" logout="Abmelden" restart="Neustart" shutdown="Herunterfahren" prompt="Ausschalten  " cancel="Abbrechen" lost="Nicht Gespeichertes geht verloren." nolock="Sperren fehlgeschlagen" unlocked="Der Bildschirm ist nicht gesperrt."
    norestart="Neustart nicht möglich" noshutdown="Herunterfahren nicht möglich"
    refused="Das System hat es abgelehnt. Vielleicht ist noch jemand angemeldet, oder es wird gerade etwas installiert." ;;
*) lock="Lock" logout="Log out" restart="Restart" shutdown="Shut down" prompt="Power  " cancel="Cancel" lost="Unsaved work will be lost." nolock="Cannot lock the screen" unlocked="The screen is not locked."
    norestart="Cannot restart" noshutdown="Cannot shut down"
    refused="The system refused it. Maybe someone else is logged in, or something is being installed." ;;
esac
tell() {
    command -v notify-send >/dev/null 2>&1 && notify-send -a Power -u critical "$1" "$2"
    exit 1
}
name_locker() {
    locker=${CHORA_LOCKER:-swaylock}
    runtime=$(. "$(dirname "$0")/runtime.sh" && echo "$runtime")
    held=$runtime/chora-lock-$(basename "${WAYLAND_DISPLAY:-none}")
}
start_keeper() {
    # shellcheck disable=SC2086 # the words of the command
    ($1 sh "$0" keep-locked 8>&- &) | {
        read -r ended
        echo "$ended"
    }
}
keep_locked() {
    command exec 9>"$held" && flock -n 9
    {
        $locker --ready-fd 1
        echo "$?"
    } | {
        read -r ended || ended=1
        [ "${ended:-0}" -le 128 ] || [ -n "$1" ] || exit 1
        echo "${ended:-0}"
        [ -z "$ended" ] || exit 0
        exec >/dev/null
        read -r ended || ended=1
        while [ "$ended" != 0 ] && choractl outputs; do
            sleep 1
            $locker
            ended=$?
        done
    }
}
ask() {
    question=$1
    shift
    width=$((${#question} > 18 ? ${#question} + 2 : 20))
    printf '%s\n' "$@" | ${CHORA_MENU:-fuzzel} --dmenu --prompt "$question" --lines $# --width "$width"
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
    unset CHORA_MENU_DOOR
    [ "$choice" = lock ] || [ "$(ask "$lost $row?  " "$cancel" "$row")" = "$row" ] || exit 0
fi
case $choice in
lock)
    name_locker
    own_unit="systemd-run --user --quiet --collect --same-dir --pipe -p OOMPolicy=continue -p ExitType=cgroup"
    own_unit="$own_unit -E PATH -E XDG_RUNTIME_DIR -E WAYLAND_DISPLAY -E CHORA_SOCKET -E CHORA_LOCKER"
    if command exec 8>"$held.start"; then
        flock 8
        flock -n "$held" true
        [ $? != 1 ] || exit 0
    fi
    for runner in "$own_unit" env; do
        ended=$(start_keeper "$runner")
        [ -z "$ended" ] || break
    done
    [ "$ended" != 0 ] || exit 0
    echo "power.sh: $locker did not lock the screen" >&2
    tell "$nolock" "$unlocked"
    ;;
keep-locked)
    name_locker
    keep_locked || keep_locked again
    ;;
logout)
    [ "$(systemctl --user show -P ActiveState 'chora@*.service' 2>/dev/null)" = active ] && choractl quit && exit 0
    if [ -n "${XDG_SESSION_ID:-}" ]; then
        exec loginctl terminate-session "$XDG_SESSION_ID"
    fi
    exec loginctl terminate-user "${USER:-$(id -un)}"
    ;;
restart) systemctl reboot || tell "$norestart" "$refused" ;;
shutdown) systemctl poweroff || tell "$noshutdown" "$refused" ;;
esac
