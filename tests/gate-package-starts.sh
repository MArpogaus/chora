#!/bin/bash
# The installed package starts: each look runs headless with the programs of
# its units and the files in /usr/share/chora, and the window manager, the
# notices and the helper answer. The layout of the keyboard is the one that
# /etc/xdg/uwsm/env-chora finds, as in chora-session. It needs neither systemd
# nor a session bus, and nothing of the checkout but its tests.
#
# Usage: tests/gate-package-starts.sh   with the package of chora installed
set -u

tests=$(cd "$(dirname "$0")" && pwd)
flavors=/usr/share/chora/flavors
work=$(mktemp -d "${TMPDIR:-/tmp}/package.XXXXXX")
trap 'rm -rf "$work"' EXIT
export HOME=$work/home LANG=C.UTF-8 CHORA_GATE_LOCK_HELD=1
unset WAYLAND_DISPLAY DISPLAY CHORA_SOCKET XDG_CONFIG_HOME XDG_DATA_HOME XDG_STATE_HOME
mkdir -p "$HOME"
# shellcheck source=/dev/null
. /etc/xdg/uwsm/env-chora

cat >"$work/session" <<'END'
#!/bin/bash
look=$1
export CHORA_FLAVOR_DIR=/usr/share/chora/flavors/$look
for unit in "$look" "$look-notify" "$look-assistant"; do
    command=$(sed -n 's/^ExecStart=//p' "$CHORA_FLAVOR_DIR/chora-$unit.service")
    [ -n "$command" ] || echo "no command in chora-$unit.service"
    $command &
done
. "$2/gate-lib.sh"
for name in "$look" notify assistant; do
    until_ok "choractl state $name >/dev/null 2>&1" 60 || echo "$name does not answer"
done
echo "looked at $look"
kill $(jobs -p)
choractl quit
END

failed=0
for look in tiling xp construct mc; do
    [ -d "$flavors/$look" ] || { echo "FAIL $look: no $flavors/$look"; failed=1; continue; }
    export XDG_RUNTIME_DIR=$work/$look
    mkdir -m 700 "$XDG_RUNTIME_DIR"
    timeout 120 chora --headless 1280x720 -- bash "$work/session" "$look" "$tests" >"$work/$look.log" 2>&1
    ended=$?
    wrong=$(grep -E "does not answer|no command in|panicked|command not found|: No such file or directory$" "$work/$look.log")
    if [ "$ended" = 0 ] && [ -z "$wrong" ] && grep -q "^looked at $look$" "$work/$look.log"; then
        echo "ok   $look starts from the package"
    else
        echo "FAIL $look: chora ended with $ended; $wrong"
        tail -n 15 "$work/$look.log"
        failed=1
    fi
done
exit "$failed"
