#!/bin/bash
# The knob of the tray volume slider sits at the level that wpctl reports
# (xp-61): after a click on the track the popup, which stays open, draws the
# new level, not the one it read when it opened, and the check mark follows
# the level (a preset level is checked, a level between the presets is not).
# A stand-in wpctl keeps the level in a file; the pointer clicks the track at
# 50%, 82%, 11% and 25% in a row, and after each click the gate reads the
# thumb and the check marks from a capture of the scene.
#
# Usage: tests/gate-xp-volume-knob.sh   BIN: directory with the binaries
set -u
. "$(dirname "$0")/gate-lib.sh"
need jq
need_bins chora choractl chora-xp
shots=${SHOTS:-$(mktemp -d /tmp/gate-xp-volume-knob.XXXXXX)}
mkdir -p "$shots/fake" "${SHOTS_OUT:-$shots}"
echo 0.30 >"$shots/level"
cat >"$shots/fake/wpctl" <<EOF
#!/bin/sh
level=$shots/level
case " \$* " in
*" get-volume "*) echo "Volume: \$(cat \$level)" ;;
*" set-volume "*)
    for a in "\$@"; do v=\$a; done
    percent=\${v%\%}
    printf '%s.%02d\n' "\$((percent / 100))" "\$((percent % 100))" >\$level
    echo "\$percent" >>$shots/calls
    ;;
esac
EOF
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

cat >"$shots/read.py" <<'EOF'
import importlib.util
import sys

spec = importlib.util.spec_from_file_location("pixel", sys.argv[1])
pixel = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pixel)
png, left, my, rows = sys.argv[2], int(sys.argv[3]), int(sys.argv[4]), sys.argv[5:]
grid = list(pixel.rows(open(png, "rb").read()))


def dark(y, x):
    p = grid[y][x * 4:x * 4 + 3]
    return p[0] < 110 and p[1] < 110 and p[2] < 110


edges = [x for x in range(left - 8, left + 93) if dark(my - 5, x)]
thumb = (min(edges) + max(edges)) / 2 if edges else -1
marks = []
for r in rows:
    rx, ry, rh = map(int, r.split(","))
    count = sum(dark(yy, xx) for yy in range(ry, ry + rh) for xx in range(rx + 2, rx + 18))
    marks.append(count > 6)
print(thumb, " ".join("1" if m else "0" for m in marks))
EOF
state() {
    local out=$1 specs=() i rx ry rh
    ctl capture "$out" >/dev/null || fail "capture"
    for i in 0 1 2 3; do
        read -r rx ry _ rh <<<"$(rect xp-ctx-0-$i)"
        specs+=("$rx,$ry,$rh")
    done
    python3 -I "$shots/read.py" "$repo/tests/png-pixel.py" "$out" "$left" "$my" "${specs[@]}"
}
click_track() {
    echo "[{\"pointer_move\": {\"position\": [$((left + $1)), $my]}}, {\"click\": {}}]" | ctl inject >/dev/null || fail "inject click"
}
near() { awk -v a="$1" -v b="$2" 'BEGIN { d = a - b; exit !(d < 2.5 && d > -2.5) }'; }
check() {
    local percent=$1 marks=$2 got thumb seen want
    want=$(awk -v l="$left" -v p="$percent" 'BEGIN { print l + 84 * p / 100 }')
    for _ in $(seq 20); do
        got=$(state "${SHOTS_OUT:-$shots}/xp-61-at-$percent.png")
        thumb=${got%% *}
        seen=${got#* }
        [ "$seen" = "$marks" ] && near "$thumb" "$want" && break
        sleep 0.3
    done
    [ "$(tail -n 1 "$shots/calls")" = "$percent" ] || fail "wpctl got $(tail -n 1 "$shots/calls")%, wanted $percent%"
    popup_rows || fail "the popup closed after the click at $percent%"
    near "$thumb" "$want" ||
        fail "RED: after the click at $percent% (wpctl reports $(cat "$shots/level")) the knob is at x=$thumb, wanted $want (xp-61)"
    [ "$seen" = "$marks" ] || fail "RED: after the click at $percent% the check marks (100 75 50 25) are '$seen', wanted '$marks' (xp-61)"
    ok "at $percent%: knob at $thumb (wanted $want), checks '$seen'"
}
: >"$shots/calls"
click_track 42
check 50 "0 0 1 0"
click_track 69
check 82 "0 0 0 0"
click_track 9
check 11 "0 0 0 0"
click_track 21
check 25 "0 0 0 1"
ok "the knob and the check marks follow the level after each click on the track"
