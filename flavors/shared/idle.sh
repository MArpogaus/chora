#!/bin/sh
# The lock of every look that needs no key: swayidle runs `power.sh lock`
# after 5 minutes without input, before the machine sleeps and on
# `loginctl lock-session`. -w holds the sleep back until the screen is
# locked. -C keeps out ~/.config/swayidle/config, which has the times of
# another desktop. Without swayidle or swaylock a notice says at the start that
# nothing locks; while chora-notify does not answer yet the script fails, and
# its unit starts it again. German with a German locale.
# Usage: sh idle.sh
#   CHORA_LOCKER  the lock command of power.sh (default swaylock)
shared=$(cd "$(dirname "$0")" && pwd)
. "$shared/notice.sh"
case ${LC_ALL:-${LC_MESSAGES:-${LANG:-}}} in
de*) open="Der Bildschirm sperrt sich nicht von selbst" missing="ist nicht installiert. Nach dem Zuklappen sind alle Fenster zu sehen." ;;
*) open="The screen does not lock by itself" missing="is not installed. A closed lid opens to your windows." ;;
esac
case ${CHORA_LOCKER:-swaylock} in *swaylock*) locker=swaylock ;; *) locker= ;; esac
for program in swayidle $locker; do
    command -v "$program" >/dev/null 2>&1 || {
        echo "idle.sh: $program is not installed; nothing locks the screen by itself" >&2
        exec choractl call notify notify.show "{\"app\": \"Power\", \"summary\": $(json "$open"), \"body\": $(json "$program $missing"), \"urgency\": \"critical\"}"
    }
done
lock="sh '$shared/power.sh' lock"
exec swayidle -C /dev/null -w timeout 300 "$lock" before-sleep "$lock" lock "$lock"
