#!/bin/bash
# The tray volume popup stays open after a drag of its slider (xp-54): XP
# closes it only on a click outside or Escape. The pointer presses the thumb
# of the slider, drags along the track and releases; the popup is still
# mapped afterwards, and a click outside closes it.
# A stand-in wpctl answers 50% so that the popup has its levels.
#
# Usage: tests/gate-xp-popup-drag.sh   BIN: directory with the binaries
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need_bins chora choractl chora-xp
shots=${SHOTS:-$(mktemp -d /tmp/gate-xp-popup-drag.XXXXXX)}
mkdir -p "$shots/fake"
printf '#!/bin/sh\ncase " $* " in *" get-volume "*) echo "Volume: 0.50" ;; esac\n' >"$shots/fake/wpctl"
chmod +x "$shots/fake/wpctl"
export PATH=$shots/fake:$PATH
temp_config
export HOME=$XDG_CONFIG_HOME/home
mkdir -p "$HOME"
session_start "1280x800@1" -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
rect() { ctl query "id:$1" | jq -r '(.[0].rects // {}) | to_entries[0].value // [] | map(floor) | join(" ")'; }
speaker() { ctl query kind:image | jq -r '[.[] | select(.id | startswith("xp-speaker-"))][0].id'; }
grant screen.capture input.inject
speaker_ready() { [ -n "$(rect "$(speaker)")" ]; }
until_ok speaker_ready 60 || fail "no speaker in the tray"
read -r sx sy sw sh <<<"$(rect "$(speaker)")"
popup_rows() { [ -n "$(rect xp-ctx-0-7)" ]; }
click_speaker() { echo "[{\"pointer_move\": {\"position\": [$((sx + sw / 2)), $((sy + sh / 2))]}}, {\"click\": {}}]" | ctl inject >/dev/null || fail "inject"; }
for _ in 1 2 3 4 5; do
    click_speaker
    until_ok popup_rows 8 && break
    echo '[{"shortcut": {"keys": "Escape"}}]' | ctl inject >/dev/null
done
popup_rows || fail "the volume popup does not open with its levels"
read -r x y w h <<<"$(rect xp-ctx-0-7)"
left=$((x + w - 8 - 84))
my=$((y + h / 2))
echo "[{\"pointer_move\": {\"position\": [$((left + 42)), $my]}},
  {\"button\": {\"state\": \"pressed\", \"hold\": true}},
  {\"pointer_move\": {\"position\": [$((left + 60)), $my]}},
  {\"pointer_move\": {\"position\": [$((left + 70)), $my]}},
  {\"button\": {\"state\": \"released\"}}]" | ctl inject >/dev/null || fail "inject drag"
mapped() { [ -n "$(rect xp-ctx-0-7)" ]; }
if until_ok "! mapped" 6; then
    fail "RED: the volume popup closed after the slider drag (xp-54)"
fi
ctl capture "${SHOTS_OUT:-$shots}/xp-54-after-drag.png" >/dev/null
echo '[{"shortcut": {"keys": "Escape"}}]' | ctl inject >/dev/null
until_ok "! mapped" 10 || fail "Escape does not close the volume popup"
ok "the volume popup stays open after a slider drag and closes on Escape"
