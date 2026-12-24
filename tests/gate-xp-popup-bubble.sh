#!/bin/bash
# The helper bubble never covers an open tray popup (xp-52): with the chat
# bubble of the helper open, a click on the speaker opens the volume popup,
# and every row of the popup that lies under the bubble shows white at its
# right edge (the bubble fill is #FFFFE1), measured on a capture at 1280x800.
# A stand-in wpctl answers 50% so that the popup has its levels.
#
# Usage: tests/gate-xp-popup-bubble.sh   BIN: directory with the binaries
#   SHOTS: directory for the captures (default: a temp dir)
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need_bins chora choractl chora-xp chora-assistant chora-notify
shots=${SHOTS:-$(mktemp -d /tmp/gate-xp-popup-bubble.XXXXXX)}
mkdir -p "$shots/fake"
printf '#!/bin/sh\ncase " $* " in *" get-volume "*) echo "Volume: 0.50" ;; esac\n' >"$shots/fake/wpctl"
chmod +x "$shots/fake/wpctl"
export PATH=$shots/fake:$PATH
temp_config
export HOME=$XDG_CONFIG_HOME/home
mkdir -p "$HOME"
session_start "1280x800@1" -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
"$bin/chora-assistant" >"$shots/assistant.log" 2>&1 &
pids+=($!)
"$bin/chora-notify" --assets "$repo/flavors/xp/assets/notify" >"$shots/notify.log" 2>&1 &
pids+=($!)
rect() { ctl query "id:$1" | jq -r '(.[0].rects // {}) | to_entries[0].value // [] | map(floor) | join(" ")'; }
speaker() { ctl query kind:image | jq -r '[.[] | select(.id | startswith("xp-speaker-"))][0].id'; }
grant screen.capture input.inject
speaker_ready() { [ -n "$(rect "$(speaker)")" ]; }
chat_shown() { [ -n "$(rect hud-chat)" ]; }
until_ok speaker_ready 60 || fail "no speaker in the tray"

wait_exported assistant || fail "the assistant exports no methods"
ctl call assistant chat.show '{"name": "atlas"}' >/dev/null || fail "chat.show failed"
until_ok chat_shown 20 || fail "the chat bubble does not show"
read -r cx cy cw ch <<<"$(rect hud-chat)"
read -r sx sy sw sh <<<"$(rect "$(speaker)")"
[ "${sw:-0}" -gt 0 ] || fail "no speaker in the tray"
popup_rows() { [ -n "$(rect xp-ctx-0-7)" ]; }
click_speaker() { echo "[{\"pointer_move\": {\"position\": [$((sx + sw / 2)), $((sy + sh / 2))]}}, {\"click\": {}}]" | ctl inject >/dev/null || fail "inject"; }
for _ in 1 2 3 4 5; do
    click_speaker
    until_ok popup_rows 8 && break
    echo '[{"shortcut": {"keys": "Escape"}}]' | ctl inject >/dev/null
done
popup_rows || fail "the volume popup does not open with its levels"
ctl capture "$shots/popup.png" >/dev/null || fail "no capture"
rows=0
reds=0
for row in 0 1 2 3 5 7; do
    read -r x y w h <<<"$(rect "xp-ctx-0-$row")"
    [ "${w:-0}" -gt 0 ] || continue
    rows=$((rows + 1))
    px=$((x + w - 8))
    py=$((y + h / 2))
    if [ "$px" -ge "$cx" ] && [ "$px" -lt $((cx + cw)) ] && [ "$py" -ge "$cy" ] && [ "$py" -lt $((cy + ch + 20)) ]; then
        read -r r g b _ <<<"$(python3 -I "$repo/tests/png-pixel.py" "$shots/popup.png" "$px" "$py")"
        if [ "$r $g $b" != "255 255 255" ]; then
            echo "RED: popup row $row at $px,$py shows $r $g $b, not the white of the popup: the bubble covers it (xp-52)" >&2
            reds=$((reds + 1))
        fi
    fi
done
[ "$rows" -ge 4 ] || fail "the volume popup has only $rows rows"
[ "$reds" = 0 ] || fail "$reds rows of the popup lie under the helper bubble (capture $shots/popup.png)"
echo "ok: the helper bubble leaves the volume popup uncovered"
