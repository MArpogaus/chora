#!/bin/bash
# The notice of flavors/shared/screenshot.sh in a session without a
# session bus (rw-7 of kit5): notify-send reaches no server there, so the
# script shows the notice through `choractl call notify notify.show`, the
# live API of chora-notify, and names the file. grim and choractl are
# fakes in a folder of the test; no session runs. The clock stands still, so
# the second screenshot has the second of the first and must not replace it.
# A press on the notice opens the file of that notice; one that ends by
# itself, or the press of another notice, opens nothing.
#
# Usage: tests/screenshot-notice.sh
set -u
repo=$(cd "$(dirname "$0")/.." && pwd)
work=$(mktemp -d "${TMPDIR:-/tmp}/screenshot-notice.XXXXXX")
trap 'rm -rf "$work"' EXIT
mkdir -p "$work/bin" "$work/home" "$work/run"
cat >"$work/bin/grim" <<'SH'
#!/bin/sh
for last; do :; done
printf png >"$last"
SH
printf '#!/bin/sh\necho 2026-12-27_08-00-00\n' >"$work/bin/date"
cat >"$work/bin/choractl" <<SH
#!/bin/sh
printf '%s\n' "\$*" >>"$work/calls"
SH
chmod +x "$work/bin/grim" "$work/bin/date" "$work/bin/choractl"
env -u DBUS_SESSION_BUS_ADDRESS -u CHORA_NOTIFIER HOME="$work/home" \
    XDG_RUNTIME_DIR="$work/run" XDG_PICTURES_DIR="$work/home/Pictures" \
    PATH="$work/bin:$PATH" LC_ALL=C sh "$repo/flavors/shared/screenshot.sh" 2>"$work/err" ||
    { echo "FAIL: screenshot.sh failed: $(cat "$work/err")"; exit 1; }
file=$(find "$work/home" -name '*.png' | head -n 1)
[ -n "$file" ] || { echo "FAIL: no screenshot saved"; exit 1; }
grep -q "^call notify notify.show .*Screenshot saved.*$(basename "$file")" "$work/calls" 2>/dev/null ||
    { echo "FAIL: no notify.show through choractl: calls $(cat "$work/calls" 2>/dev/null), stderr $(cat "$work/err")"; exit 1; }
if grep -q CHORA_NOTIFIER "$repo/flavors/shared/screenshot.sh"; then
    echo "FAIL: screenshot.sh still reads CHORA_NOTIFIER, which no flavor sets"
    exit 1
fi
rm -f "$work/calls" "$work/sent"
cat >"$work/bin/notify-send" <<SH
#!/bin/sh
printf '%s\\n' "\$*" >>"$work/sent"
SH
chmod +x "$work/bin/notify-send"
env -u CHORA_NOTIFIER HOME="$work/home" XDG_RUNTIME_DIR="$work/run" \
    XDG_PICTURES_DIR="$work/home/Pictures" PATH="$work/bin:$PATH" LC_ALL=C \
    sh "$repo/flavors/shared/screenshot.sh" 2>"$work/err" ||
    { echo "FAIL: screenshot.sh failed: $(cat "$work/err")"; exit 1; }
grep -q '"expire_ms": 6000' "$work/calls" 2>/dev/null ||
    { echo "FAIL: a notify-send that answers is no balloon of chora-notify; calls $(cat "$work/calls" 2>/dev/null)"; exit 1; }
saved=$(find "$work/home" -name '*.png' | wc -l)
[ "$saved" = 2 ] || { echo "FAIL: two screenshots in one second leave $saved file"; exit 1; }
echo "ok: two screenshots in one second are two files"
echo "ok: the screenshot notice goes through choractl to chora-notify, a short balloon"
presses() {
    rm -f "$work/calls"
    cat >"$work/bin/choractl" <<SH
#!/bin/sh
printf '%s\\n' "\$*" >>"$work/calls"
case \$1 in
call) echo '{"id":7}' ;;
events) printf '%s\\n' '{"event":"notify.closed","data":{"id":6,"pressed":true}}' '{"event":"notify.closed","data":{"id":7,"pressed":$1}}'; exec tail -f /dev/null ;;
esac
SH
    printf '#!/bin/sh\n' >"$work/bin/xdg-open"
    chmod +x "$work/bin/xdg-open"
    HOME="$work/home" XDG_RUNTIME_DIR="$work/run" XDG_PICTURES_DIR="$work/home/Pictures" \
        PATH="$work/bin:$PATH" LC_ALL=C timeout 10 sh "$repo/flavors/shared/screenshot.sh" 2>"$work/err" ||
        { echo "FAIL: screenshot.sh does not end with its notice: $(cat "$work/err")"; exit 1; }
    newest=$(find "$work/home" -name '*.png' | sort -V | tail -n 1)
    grep -c "^run -- xdg-open $newest$" "$work/calls"
}
[ "$(presses true)" = 1 ] || { echo "FAIL: a press on the notice does not open the picture: $(cat "$work/calls")"; exit 1; }
[ "$(presses false)" = 0 ] || { echo "FAIL: a notice that ends by itself opens the picture: $(cat "$work/calls")"; exit 1; }
echo "ok: a press on the notice opens the picture, and nothing else does"
