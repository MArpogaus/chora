#!/bin/bash
# The notice of flavors/shared/screenshot.sh in a session without a
# session bus (rw-7 of kit5): notify-send reaches no server there, so the
# script shows the notice through `choractl call notify notify.show`, the
# live API of chora-notify, and names the file. grim and choractl are
# fakes in a folder of the test; no session runs. The clock stands still, so
# the second screenshot has the second of the first and must not replace it.
# A press on the notice opens the file of that notice; one that ends by
# itself, or the press of another notice, opens nothing. open.sh, which the
# press runs, says so when no program opens the file; an area without slurp and
# a picture without grim
# say so too.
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
cat >"$work/bin/wl-copy" <<SH
#!/bin/sh
printf 'wl-copy %s\n' "\$*" >>"$work/calls"
SH
chmod +x "$work/bin/grim" "$work/bin/date" "$work/bin/choractl" "$work/bin/wl-copy"
env -u DBUS_SESSION_BUS_ADDRESS -u CHORA_NOTIFIER HOME="$work/home" \
    XDG_RUNTIME_DIR="$work/run" XDG_PICTURES_DIR="$work/home/Pictures" \
    PATH="$work/bin:$PATH" LC_ALL=C sh "$repo/flavors/shared/screenshot.sh" 2>"$work/err" ||
    { echo "FAIL: screenshot.sh failed: $(cat "$work/err")"; exit 1; }
file=$(find "$work/home" -name '*.png' | head -n 1)
[ -n "$file" ] || { echo "FAIL: no screenshot saved"; exit 1; }
grep -q "^call notify notify.show .*Screenshot saved.*$(basename "$file")" "$work/calls" 2>/dev/null ||
    { echo "FAIL: no notify.show through choractl: calls $(cat "$work/calls" 2>/dev/null), stderr $(cat "$work/err")"; exit 1; }
grep -qF "\"body\": \"$(basename "$file") in ~/Pictures/Screenshots\"" "$work/calls" ||
    { echo "FAIL: the notice does not name the file first and then its folder: $(cat "$work/calls")"; exit 1; }
[ "$(tail -n 1 "$work/calls" | cut -d' ' -f1)" = wl-copy ] ||
    { echo "FAIL: the clipboard holds the notice back: $(cat "$work/calls")"; exit 1; }
echo "ok: the notice shows before the picture goes to the clipboard"
grep -qx "wl-copy --type image/png" "$work/calls" ||
    { echo "FAIL: wl-copy has to guess what the picture is: $(cat "$work/calls")"; exit 1; }
echo "ok: the clipboard hears that it is a picture"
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
mkdir -p "$work/config"
echo "XDG_PICTURES_DIR=\"\$HOME/Bilder\"" >"$work/config/user-dirs.dirs"
mkdir -p "$work/plain"
for tool in sh cat date dirname basename mkdir sed rm; do ln -sf "$(command -v "$tool")" "$work/plain/"; done
cp "$work/bin/grim" "$work/bin/choractl" "$work/plain/"
env -u XDG_PICTURES_DIR HOME="$work/home" XDG_CONFIG_HOME="$work/config" XDG_RUNTIME_DIR="$work/run" PATH="$work/plain" \
    LC_ALL=C sh "$repo/flavors/shared/screenshot.sh" 2>"$work/err"
ls "$work/home/Bilder/Screenshots/"*.png >/dev/null 2>&1 ||
    { echo "FAIL: without xdg-user-dir the picture misses the folder of user-dirs.dirs: $(find "$work/home" -name '*.png') $(cat "$work/err")"; exit 1; }
rm -rf "$work/home/Bilder"
echo "XDG_PICTURES_DIR=\"\$HOME/\"" >"$work/config/user-dirs.dirs"
folder=$(env -u XDG_PICTURES_DIR HOME=/h XDG_CONFIG_HOME="$work/config" PATH="$work/plain" sh -c ". '$repo/flavors/shared/notice.sh'; user_folder PICTURES Pictures")
[ "$folder" = /h/Pictures ] || { echo "FAIL: a pictures folder that is switched off is $folder"; exit 1; }
echo "ok: the picture goes to the folder of user-dirs.dirs without xdg-user-dir too"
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
    HOME="$work/home" XDG_RUNTIME_DIR="$work/run" XDG_PICTURES_DIR="$work/home/Pictures" \
        PATH="$work/bin:$PATH" LC_ALL=C timeout 10 sh "$repo/flavors/shared/screenshot.sh" 2>"$work/err" ||
        { echo "FAIL: screenshot.sh does not end with its notice: $(cat "$work/err")"; exit 1; }
    newest=$(find "$work/home" -name '*.png' | sort -V | tail -n 1)
    grep -c "^run -- sh $repo/flavors/shared/open.sh $newest$" "$work/calls"
}
[ "$(presses true)" = 1 ] || { echo "FAIL: a press on the notice does not open the picture: $(cat "$work/calls")"; exit 1; }
[ "$(presses false)" = 0 ] || { echo "FAIL: a notice that ends by itself opens the picture: $(cat "$work/calls")"; exit 1; }
echo "ok: a press on the notice opens the picture, and nothing else does"

opens() {
    : >"$work/calls"
    printf '#!/bin/sh\nexit %s\n' "$1" >"$work/bin/xdg-open"
    chmod +x "$work/bin/xdg-open"
    PATH="$work/bin:$PATH" LC_ALL=C sh "$repo/flavors/shared/open.sh" "$work/a.png" 2>"$work/err"
    grep -c "^call notify notify.show .*No program opens this file.*$work/a.png" "$work/calls"
}
[ "$(opens 0)" = 0 ] || { echo "FAIL: a file that opens gives a notice: $(cat "$work/calls")"; exit 1; }
for code in 3 4 127; do
    [ "$(opens "$code")" = 1 ] || { echo "FAIL: no notice when xdg-open ends with $code: $(cat "$work/calls" "$work/err" 2>&1)"; exit 1; }
done
echo "ok: a file that no program opens gives a notice that says so"

mkdir "$work/few"
for tool in sh dirname basename mkdir sed rm; do ln -s "$(command -v "$tool")" "$work/few/$tool"; done
cp "$work/bin/date" "$work/bin/choractl" "$work/bin/grim" "$work/few/"
rm -f "$work/calls"
if HOME="$work/home" XDG_PICTURES_DIR="$work/home/Pictures" PATH="$work/few" LC_ALL=C \
    sh "$repo/flavors/shared/screenshot.sh" area 2>"$work/err"; then
    echo "FAIL: the picture of an area without slurp ends with success"
    exit 1
fi
grep -q "^call notify notify.show .*Screenshot failed.*slurp is not installed" "$work/calls" ||
    { echo "FAIL: no notice names the missing slurp: $(cat "$work/calls" "$work/err" 2>&1)"; exit 1; }
echo "ok: the picture of an area names slurp when it is missing"
rm -f "$work/few/grim" "$work/calls"
if HOME="$work/home" XDG_PICTURES_DIR="$work/home/Pictures" PATH="$work/few" LC_ALL=C \
    sh "$repo/flavors/shared/screenshot.sh" 2>"$work/err"; then
    echo "FAIL: a picture without grim ends with success"
    exit 1
fi
grep -q "^call notify notify.show .*Screenshot failed.*\"body\": \"grim is not installed\"" "$work/calls" ||
    { echo "FAIL: no notice names the missing grim in plain words: $(cat "$work/calls" "$work/err" 2>&1)"; exit 1; }
echo "ok: a picture names grim when it is missing"
