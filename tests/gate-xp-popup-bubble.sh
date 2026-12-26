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
shots=${SHOTS:-$(mktemp -d "${TMPDIR:-/tmp}/gate-xp-popup-bubble.XXXXXX")}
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
opened() { [ -n "$(rect xp-ctx-0-thumb)" ]; }
echo "[{\"pointer_move\": {\"position\": [$((sx + sw / 2)), $((sy + sh / 2))]}}, {\"click\": {}}]" | ctl inject >/dev/null || fail "inject"
until_ok opened 30 || fail "a click on the speaker opens no volume control"
ctl capture "$shots/popup.png" >/dev/null || fail "no capture"
read -r x y w h <<<"$(rect xp-ctx-0-frame)"
points=0
reds=0
for px in $((x + 6)) $((x + w / 2)) $((x + w - 6)); do
    for py in $((y + 6)) $((y + 28)) $((y + h - 6)); do
        points=$((points + 1))
        [ "$px" -ge "$cx" ] && [ "$px" -lt $((cx + cw)) ] && [ "$py" -ge "$cy" ] && [ "$py" -lt $((cy + ch + 20)) ] || continue
        read -r r g b _ <<<"$(python3 -I "$repo/tests/png-pixel.py" "$shots/popup.png" "$px" "$py")"
        if [ "$r $g $b" != "236 233 216" ]; then
            echo "RED: the control at $px,$py shows $r $g $b, not its own face: the bubble covers it (xp-52)" >&2
            reds=$((reds + 1))
        fi
    done
done
[ "$points" = 9 ] || fail "only $points points read"
[ "$reds" = 0 ] || fail "$reds points of the control lie under the helper bubble (capture $shots/popup.png)"
echo "ok: the helper bubble leaves the volume popup uncovered"
