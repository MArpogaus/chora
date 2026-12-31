#!/bin/bash
# The power and screenshot doors of tiling,
# in a session where chora-tiling has no CHORA_FLAVOR_DIR, as in a test
# session: Super+Shift+e opens the power menu within 2 s, three clicks on
# the power icon open it three times, a click on it while it is open closes it, Super+Print writes a file and says so
# in a notice, the Apps list has an entry "Screenshot" that takes one, and
# a missing script is an error on stderr and a notice, never a silent
# `true`. Needs fuzzel, grim, waybar and jq; notify-send is a stand-in
# for the screenshot script, chora-notify shows the notice of a missing script.
#
# One tiling overlay at a time (ti-27, POLS): the power menu and the Apps
# list close an open key list, so that Escape closes the one layer and
# nothing stays open behind it.
#
# Usage: tests/gate-tiling-power.sh   BIN: directory with the binaries
set -u
. "$(dirname "$0")/gate-lib.sh"
need waybar
need fuzzel
need grim
need jq
need_bins chora choractl chora-tiling
flavor=$repo/flavors/tiling
fake=$(mktemp -d "${TMPDIR:-/tmp}/gate-power.XXXXXX")
tmp_dirs+=("$fake")
marks=$fake/marks
: >"$marks"
printf '#!/bin/sh\necho notify "$@" >>"%s"\n' "$marks" >"$fake/notify-send"
printf '#!/bin/sh\necho loginctl "$@" >>"%s"\n' "$marks" >"$fake/loginctl"
chmod +x "$fake/notify-send" "$fake/loginctl"
export PATH=$fake:$bin:$PATH
export HOME=$fake/home
export XDG_PICTURES_DIR=$fake/pictures
mkdir -p "$HOME"
unset CHORA_FLAVOR_DIR
temp_config
session_start 1280x800 -- "$bin/chora-tiling" --no-companions
CHORA_FLAVOR_DIR=$flavor setsid dbus-run-session -- sh "$flavor/waybar/waybar.sh" "$flavor/waybar" >/dev/null 2>&1 &
run_pid $!
grant screen.capture input.inject methods.call
start_notify "$fake/notify.log"
shot=$fake/bar.png
for _ in $(seq 40); do
    sleep 0.5
    ctl capture --output HEADLESS-1 "$shot" >/dev/null 2>&1 || continue
    [ "$(pixel "$shot" 640 24)" != "$(pixel "$shot" 640 300)" ] && break
done
menu_open() {
    ctl capture --output HEADLESS-1 "$fake/menu.png" >/dev/null 2>&1 || return 1
    python3 -I - "$repo/tests/pnglib.py" "$fake/menu.png" <<'PY'
import os.path, sys
sys.path.insert(0, os.path.dirname(sys.argv[1]))
from pnglib import load
rows, px = load(sys.argv[2])
hits = sum(px(x, y) == (0x1a, 0x1d, 0x27) for x in range(580, 700, 4) for y in range(340, 460, 4))
sys.exit(0 if hits > 200 else 1)
PY
}
wait_menu() {
    for _ in $(seq 8); do
        sleep 0.25
        menu_open && return 0
    done
    return 1
}
close_menu() {
    key Escape
    for _ in $(seq 20); do
        menu_open || return 0
        sleep 0.25
    done
    fail "the menu did not close"
}

key Super+Shift+e
wait_menu || fail "Super+Shift+e opened no power menu within 2 s"
close_menu
ok "Super+Shift+e opens the power menu within 2 s"

for n in 1 2 3; do
    click_xy 1238 24
    wait_menu || fail "click $n of 3 on the power icon opened no menu"
    close_menu
done
ok "the power icon opens the menu 3 of 3 times"

click_xy 1238 24
wait_menu || fail "the power icon opened no menu"
settle
click_xy 1238 24
until_ok '! menu_open' 20 || fail "a second click on the power icon left the menu open"
holds '! menu_open' || fail "a second click on the power icon opened the menu anew"
ok "a second click on the power icon closes the menu"

click_xy 1238 24
wait_menu || fail "the power icon opened no menu"
settle
echo '[{"text": {"text": "Shut"}}]' | ctl inject - >/dev/null || fail "typing Shut"
settle
key Return
until_ok 'pgrep -f -- "--prompt Unsaved work will be lost. Shut down" >/dev/null' 40 || fail "Shut down asks nothing"
wait_menu || fail "the question of Shut down does not show"
settle
click_xy 1238 24
until_ok '! pgrep -f -- "--prompt Unsaved work will be lost. Shut down" >/dev/null' 20 || fail "a click on the power icon left the question open"
until_ok '! menu_open' 20 || fail "a click on the power icon under the question opened the menu"
ok "a click on the power icon closes the question of Shut down"

list_open() { ctl query 'kind:text' 2>/dev/null | grep -q "Move focus"; }
open_list() {
    key Super+slash
    until_ok list_open 10 || fail "Super+slash opened no key list"
}
list_gone() { until_ok '! list_open' 10; }
open_list
click_xy 1238 24
wait_menu || fail "the power menu did not open over the key list"
list_gone || fail "the key list stays open under the power menu (ti-27)"
key Escape
for _ in $(seq 20); do
    menu_open || break
    sleep 0.25
done
menu_open && fail "the first Escape did not close the power menu"
list_open && fail "Escape closed the power menu and the key list shows again (ti-27)"
ok "the power menu closes the key list; Escape leaves no overlay open (ti-27)"
open_list
key Super+space
wait_menu || fail "the Apps list did not open over the key list"
list_gone || fail "the key list stays open under the Apps list (ti-27)"
key Escape
for _ in $(seq 20); do
    menu_open || break
    sleep 0.25
done
menu_open && fail "Escape did not close the Apps list"
list_open && fail "Escape closed the Apps list and the key list shows again (ti-27)"
ok "the Apps list closes the key list; Escape leaves no overlay open (ti-27)"

key Super+Print
for _ in $(seq 20); do
    ls "$XDG_PICTURES_DIR"/Screenshots/*.png >/dev/null 2>&1 && break
    sleep 0.5
done
file=
for f in "$XDG_PICTURES_DIR"/Screenshots/*.png; do
    file=$f
    break
done
[ -s "$file" ] || fail "Super+Print wrote no file"
seen=
for _ in $(seq 20); do
    shown_notices | grep -q "Screenshot saved.*$(basename "$file")" && seen=1 && break
    sleep 0.5
done
[ -n "$seen" ] || fail "Super+Print showed no notice in chora-notify: $(shown_notices)"
ok "Super+Print writes $(basename "$file") and notifies"

: >"$marks"
if [ -f "$repo/flavors/shared/applications/chora-screenshot.desktop" ]; then
    grep -q '^Name=Screenshot$' "$repo/flavors/shared/applications/chora-screenshot.desktop" || fail "the entry is not named Screenshot"
else
    fail "no Apps entry Screenshot in the flavor"
fi
rm -f "$XDG_PICTURES_DIR"/Screenshots/*.png
key Super+space
wait_menu || fail "Super+space opened no launcher"
settle
echo '[{"text": {"text": "Screenshot"}}]' | ctl inject - >/dev/null || fail "typing Screenshot"
settle
key Return
for _ in $(seq 20); do
    ls "$XDG_PICTURES_DIR"/Screenshots/*.png >/dev/null 2>&1 && break
    sleep 0.5
done
ls "$XDG_PICTURES_DIR"/Screenshots/*.png >/dev/null 2>&1 || fail "the Apps entry Screenshot took no screenshot"
ok "Apps lists Screenshot, and it takes one"

lost=$(mktemp -d "$fake/lost.XXXXXX")
cp "$bin/chora-tiling" "$lost/chora-tiling"
out=$(env LC_ALL=C CHORA_FLAVOR_DIR="$lost/none" CHORA_SHARED_DIR="$lost/none" \
    "$lost/chora-tiling" --launch power 2>&1)
status=$?
[ "$status" != 0 ] || fail "a missing power.sh exited 0"
grep -q 'power' <<<"$out" || fail "a missing power.sh said nothing on stderr: $out"
for _ in $(seq 60); do
    shown_notices | grep -q '^Power menu' && break
    sleep 0.5
done
shown_notices | grep -q '^Power menu' || fail "a missing power.sh showed no notice: $out; $(shown_notices)"
ok "a missing script is an error and a notice"

stub=$(mktemp -d "$fake/stub.XXXXXX")
printf '#!/bin/sh\necho "$@" >"%s/args"\ncat >"%s/rows"\n' "$stub" "$stub" >"$stub/fuzzel"
chmod +x "$stub/fuzzel"
PATH=$stub:$PATH sh "$repo/flavors/shared/power.sh" >/dev/null 2>&1
grep -q -- '--prompt Power' "$stub/args" || fail "the power menu has no prompt: $(cat "$stub/args" 2>/dev/null)"
LANG=de_DE.UTF-8 PATH=$stub:$PATH sh "$repo/flavors/shared/power.sh" >/dev/null 2>&1
grep -q -- '--prompt Ausschalten' "$stub/args" || fail "the German power menu has no prompt: $(cat "$stub/args" 2>/dev/null)"
ok "the power menu shows a prompt, in German too"
LC_ALL=C PATH=$stub:$PATH sh "$repo/flavors/shared/power.sh" >/dev/null 2>&1
rows=$(tr '\n' ' ' <"$stub/rows")
[ "$rows" = "Lock Log out Restart Shut down " ] || fail "the power menu has the rows $rows, not the four of the session"
ok "the power menu has the four rows of the session and nothing beside Shut down"
