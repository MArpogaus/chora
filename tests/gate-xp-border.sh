#!/bin/bash
# A drag that starts on any of the outer 4 px of the left border of a window
# resizes it (xp-55): XP resizes from the whole frame border. For each press
# offset 0 to 3 px inside the frame, the drag 20 px to the left makes the
# window wider, and the frame image reaches 10 px of shadow beyond the frame.
#
# Usage: tests/gate-xp-border.sh   BIN: directory with the binaries
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need foot
need_bins chora choractl chora-xp
shots=${SHOTS:-$(mktemp -d "${TMPDIR:-/tmp}/gate-xp-border.XXXXXX")}
mkdir -p "$shots"
temp_config
session_start "1280x800@1" -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
grant screen.capture input.inject
foot -f "DejaVu Sans Mono:size=10" -a probe sh -c 'tail -f /dev/null' >"$shots/foot.log" 2>&1 &
pids+=($!)
w=$(ctl wait "app_id:probe kind:surface" --timeout 20 | jq -r '.[0].id') || fail "foot does not show"
frame() { ctl query "id:xp-frame-$w" | jq -r '(.[0].rects // {}) | to_entries[0].value // [] | map(floor) | join(" ")'; }
shown() { [ -n "$(frame)" ]; }
last=
rests() {
    local before=$last
    last=$(frame)
    [ -n "$last" ] && [ "$last" = "$before" ]
}
until_ok shown 40 || fail "the window has no frame"
shadow=10
reds=0
for off in 0 1 2 3; do
    until_ok rests 20 || fail "the frame does not come to rest"
    read -r x y fw fh <<<"$(frame)"
    px=$((x + shadow + off))
    py=$((y + fh / 2))
    echo "[{\"pointer_move\": {\"position\": [$px, $py]}},
      {\"button\": {\"state\": \"pressed\", \"hold\": true}},
      {\"pointer_move\": {\"position\": [$((px - 10)), $py]}},
      {\"pointer_move\": {\"position\": [$((px - 20)), $py]}},
      {\"button\": {\"state\": \"released\"}}]" | ctl inject >/dev/null || fail "inject"
    grown() { read -r nx _ nw _ <<<"$(frame)"; [ "${nw:-0}" -gt "$fw" ]; }
    if ! until_ok grown 20; then
        read -r nx _ nw _ <<<"$(frame)"
        echo "RED: a drag from $off px inside the left border does not resize: frame x $x w $fw -> x ${nx:-?} w ${nw:-?} (xp-55)" >&2
        reds=$((reds + 1))
    fi
    until_ok "! ctl query id:xp-frame-$w | jq -e '.[0].rects | length == 0' >/dev/null" 8
done
ctl capture "$shots/border.png" >/dev/null
[ "$reds" = 0 ] || fail "$reds presses on the left border do not resize"
ok "a drag from each of the outer 4 px of the left border resizes the window"
