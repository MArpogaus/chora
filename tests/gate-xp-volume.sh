#!/bin/bash
# The volume control of the tray works as XP's: a click on the speaker opens
# a sheet of 81 by 136 pixels on the taskbar. The sound follows the thumb
# while the button holds it, and the control stays after the drag (xp-54,
# xp-61). The check box mutes, the arrows move the thumb by a step, and
# Escape or a click outside closes. The right button on the speaker leads to
# Sounds and Audio Devices, whose slider and Mute work the same sound and
# whose OK takes the speaker off the taskbar. A stand-in wpctl keeps the
# level in a file.
#
# Usage: tests/gate-xp-volume.sh   BIN: directory with the binaries
#        SHOTS=DIR keeps the captures in DIR
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need_bins chora choractl chora-xp
shots=${SHOTS:-$(mktemp -d /tmp/gate-xp-volume.XXXXXX)}
mkdir -p "$shots/fake"
echo 0.40 >"$shots/level"
: >"$shots/muted"
cat >"$shots/fake/wpctl" <<EOF
#!/bin/sh
for last in "\$@"; do :; done
case " \$* " in
*" get-volume "*) echo "Volume: \$(cat $shots/level)\$(cat $shots/muted)" ;;
*" set-volume "*) awk -v p="\${last%\%}" 'BEGIN { printf "%.2f\n", p / 100 }' >$shots/level ;;
*" set-mute "*" toggle "*) if [ -s $shots/muted ]; then : >$shots/muted; else printf ' [MUTED]' >$shots/muted; fi ;;
*" set-mute "*) : >$shots/muted ;;
esac
EOF
chmod +x "$shots/fake/wpctl"
export PATH=$shots/fake:$PATH
temp_config
export HOME=$XDG_CONFIG_HOME/home
mkdir -p "$HOME"
session_start "1280x800@${SCALE:-1}" -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
grant screen.capture input.inject

rect() { ctl query "id:$1" | jq -r '(.[0].rects // {}) | to_entries[0].value // [] | map(floor) | join(" ")'; }
speaker() { rect "$(ctl query kind:image | jq -r '[.[] | select(.id | startswith("xp-speaker-"))][0].id')"; }
speaker_ready() { [ -n "$(speaker)" ]; }
opened() { [ -n "$(rect xp-ctx-0-thumb)" ]; }
level_is() { [ "$(cat "$shots/level")" = "$1" ]; }
is_muted() { [ -s "$shots/muted" ]; }
inject() { ctl inject >/dev/null || fail "inject"; }
click() { echo "[{\"pointer_move\": {\"position\": [$1, $2]}}, {\"click\": {}}]" | inject; }
key() { echo "[{\"shortcut\": {\"keys\": \"$1\"}}]" | inject; }
move() { echo "[{\"pointer_move\": {\"position\": [$1, $2]}}]" | inject; }
button() { echo "[{\"button\": {\"state\": \"$1\", \"hold\": true}}]" | inject; }

until_ok speaker_ready 60 || fail "no speaker in the tray"
read -r sx sy sw sh <<<"$(speaker)"
open() {
    click $((sx + sw / 2)) $((sy + sh / 2))
    until_ok opened 30 || fail "a click on the speaker opens no volume control"
}
open
read -r x y w h <<<"$(rect xp-ctx-0-frame)"
[ "$w $h" = "81 136" ] || fail "the sheet is $w by $h pixels, XP's is 81 by 136"
[ $((y + h)) = 770 ] || fail "the sheet ends at $((y + h)), the taskbar starts at 770"
ctl capture "$shots/volume-open.png" >/dev/null
ok "the speaker opens the sheet of XP on the taskbar"

read -r tx ty tw th <<<"$(rect xp-ctx-0-thumb)"
move $((tx + tw / 2)) $((ty + th / 2))
button pressed
move $((tx + tw / 2)) $((ty + th / 2 - 27))
until_ok "level_is 0.90" 30 || fail "RED: the level is $(cat "$shots/level") while the button holds the thumb at 90 %"
read -r _ now _ _ <<<"$(rect xp-ctx-0-thumb)"
[ "$now" = $((ty - 27)) ] || fail "the thumb stands at $now, the pointer holds it at $((ty - 27))"
move $((x - 300)) $((y - 300))
until_ok "level_is 1.00" 30 || fail "a drag past the end gives $(cat "$shots/level")"
button released
until_ok "! opened" 6 && fail "RED: the control closed after the drag (xp-54)"
ok "the sound follows the thumb, and the control stays"

click $((x + 15)) $((y + 122))
until_ok is_muted 30 || fail "the check box does not mute"
ctl capture "$shots/volume-muted.png" >/dev/null
key space
until_ok "! is_muted" 30 || fail "the space bar does not turn the check box"
key Tab
key Down
until_ok "level_is 0.95" 30 || fail "Down gives $(cat "$shots/level")"
ctl capture "$shots/volume-keys.png" >/dev/null
ok "the check box and the keys work"

key Escape
until_ok "! opened" 30 || fail "Escape does not close the control"
open
click 300 300
until_ok "! opened" 30 || fail "a click outside does not close the control"
ok "Escape and a click outside close it"

nodes() { ctl query "$1" | jq -c '[.[] | select(.visible != false)]'; }
shown() { [ "$(nodes "id:$1")" != "[]" ]; }
press_node() {
    until_ok "shown $1" 30 || fail "$1 does not show"
    read -r nx ny nw nh <<<"$(rect "$1")"
    click $((nx + nw / 2)) $((ny + nh / 2))
}
dialog=xp-dlg-sound-content-c
echo "[{\"pointer_move\": {\"position\": [$((sx + sw / 2)), $((sy + sh / 2))]}}, {\"click\": {\"button\": 273}}]" | inject
press_node xp-ctx-0-1
until_ok "shown $dialog-volume" 30 || fail "the menu of the speaker does not lead to Sounds and Audio Devices"
ctl capture "$shots/sound-volume.png" >/dev/null
press_node "$dialog-volume"
until_ok "level_is 0.50" 30 || fail "the middle of the slider gives $(cat "$shots/level")"
press_node "$dialog-mute"
until_ok is_muted 30 || fail "Mute of the dialog does not mute"
press_node "$dialog-mute"
until_ok "! is_muted" 30 || fail "Mute of the dialog does not turn back"
ok "Sounds and Audio Devices works the same sound"

press_node "$dialog-speaker"
press_node "$dialog-tab-1"
press_node "$dialog-events"
ctl capture "$shots/sound-events.png" >/dev/null
press_node "$dialog-ok"
until_ok "! shown $dialog-ok" 30 || fail "OK does not close the dialog"
speaker_gone() { [ "$(nodes kind:image | jq '[.[] | select(.id | startswith("xp-speaker-"))] | length')" = 0 ]; }
until_ok speaker_gone 30 || fail "the speaker still shows in the taskbar"
grep -A9 "^taskbar:" "$XDG_CONFIG_HOME/chora/chora-xp.yaml" | grep -q "speaker: false" || fail "the settings file does not keep the speaker"
ctl capture "$shots/no-speaker.png" >/dev/null
ok "the speaker leaves the taskbar when the dialog says so"
