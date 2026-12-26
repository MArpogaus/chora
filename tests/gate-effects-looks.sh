#!/bin/bash
# The burn effect in a look (S3, beat 9): in xp, mc and construct a burn
# with --all takes every window (in mc the cards behind the shown one too) and leaves no window and no frame of the look behind. Per look:
# a dry run restores the windows; a hide leaves the rect of every hidden
# window (with a margin for the frame) as it is with no window at all
# (pixel check against a capture of the look without windows); restore
# brings the windows back; a burn with --close leaves no window.
#
# The empty picture is taken once the look stands: it has more than one
# colour and is the same as the one before.
# Usage: tests/gate-effects-looks.sh LOOK   LOOK: xp, mc or construct
#   BIN: directory with the binaries
#   EFFECTS_CAPTURES  a directory that keeps the captures
set -u
. "$(dirname "$0")/gate-lib.sh"
look=${1:?usage: gate-effects-looks.sh xp|mc|construct}
for what in chora choractl "chora-$look" chora-effects chora-probe; do
    test -x "$bin/$what" || fail "no $bin/$what; build it first"
done
python3 -I -c 'import PIL' 2>/dev/null || skip "python3 has no Pillow"
export PATH=$bin:$PATH
config=$(mktemp -d "${TMPDIR:-/tmp}/gate-effects-looks.XXXXXX")
tmp_dirs+=("$config")
export XDG_CONFIG_HOME=$config XDG_STATE_HOME=$config/state HOME=$config/home
mkdir -p "$HOME" "$XDG_STATE_HOME" "$config/chora/constructs"
shots=${EFFECTS_CAPTURES:-$config/shots}
mkdir -p "$shots"
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-100000}
case $look in
xp) startup=("$bin/chora-xp" --theme "$repo/flavors/xp/theme") ;;
mc) printf 'theme: light\n' >"$config/chora/chora-mc.yaml"; startup=("$bin/chora-mc") ;;
construct) startup=("$bin/chora-construct") ;;
*) fail "no look $look" ;;
esac
session_start 1280x800 -- "${startup[@]}"
grant screen.capture
"$bin/choractl" grant choractl methods.call >/dev/null || fail "the grant"

windows() { ctl query 'kind:surface' | jq 'length'; }
windows_are() { [ "$(windows)" = "$1" ]; }
effect_nodes() { ctl query 'owner:effects' | jq 'length'; }
effect_nodes_are() { [ "$(effect_nodes)" = "$1" ]; }
hidden() { ctl call effects state.get | jq '.hidden | length'; }
hidden_are() { [ "$(hidden)" = "$1" ]; }
faded() { if [ "$look" = mc ]; then ctl query 'kind:surface' | jq '[.[] | select(.opacity == 0)] | length'; else hidden; fi; }
faded_are() { [ "$(faded)" = "$1" ]; }
shot() { ctl capture --output HEADLESS-1 "$shots/$look-$1.png" >/dev/null || fail "the capture $1"; }
rects() { ctl query 'kind:surface' | jq -r '.[] | .rects["HEADLESS-1"] // empty | map(floor) | @tsv'; }
ink() {
    python3 -I - "$shots/$look-$1.png" "$shots/$look-$2.png" "$rect_file" "$mask_file" <<'PY'
import sys
from PIL import Image, ImageChops, ImageDraw

a, b = (Image.open(p).convert("RGB") for p in sys.argv[1:3])
for line in open(sys.argv[4]):
    x, y, w, h = (int(v) for v in line.split())
    for image in (a, b):
        ImageDraw.Draw(image).rectangle((x - 2, y - 2, x + w + 2, y + h + 2), fill=(0, 0, 0))
margin = 12
total = bad = 0
for line in open(sys.argv[3]):
    x, y, w, h = (int(v) for v in line.split())
    box = (max(x - margin, 0), max(y - margin, 0), min(x + w + margin, a.width), min(y + h + margin, a.height))
    diff = ImageChops.difference(a.crop(box), b.crop(box)).convert("L").point(lambda v: 255 if v > 24 else 0)
    total += diff.width * diff.height
    bad += sum(diff.histogram()[255:])
print(f"{100 * bad / max(total, 1):.2f}")
PY
}

stands() {
    mv "$shots/$look-empty.png" "$shots/$look-before.png" 2>/dev/null
    shot empty
    python3 -I - "$shots/$look-before.png" "$shots/$look-empty.png" <<'PY'
import os
import sys
from PIL import Image, ImageChops

if not os.path.exists(sys.argv[1]):
    sys.exit(1)
before, now = (Image.open(p).convert("RGB") for p in sys.argv[1:3])
flat = all(low == high for low, high in now.getextrema())
sys.exit(flat or ImageChops.difference(before, now).getbbox() is not None)
PY
}
until_ok stands 80 || fail "$look draws no picture that stays"
mask_file=$config/mask
: >"$mask_file"
[ "$look" != construct ] || ctl query 'owner:construct' | jq -r '[.[] | select(.id | startswith("construct-start")) | .rects["HEADLESS-1"] // empty] | if length == 0 then empty else [(map(.[0]) | min), (map(.[1]) | min), ((map(.[0] + .[2]) | max) - (map(.[0]) | min)), ((map(.[1] + .[3]) | max) - (map(.[1]) | min))] | map(floor) | @tsv end' >"$mask_file"
"$bin/chora-effects" >"$GATE_ENV.effects" 2>&1 &
pids+=($!)
until_ok 'ctl call effects state.get >/dev/null 2>&1' 80 ||
    fail "no chora-effects: $(tail -n 3 "$GATE_ENV.effects")"
ctl call effects settings.set '{"enabled": true}' >/dev/null || fail "enable the effect"

if [ "$look" = construct ]; then
    printf 'panes:\n' >"$config/chora/constructs/probes.yaml"
    for color in "255 0 0" "0 255 0" "0 0 255"; do
        printf '  - kind: program\n    command: %s window %s --exit-on-close\n    size: [640, 400]\n' "$bin/chora-probe" "$color" >>"$config/chora/constructs/probes.yaml"
    done
    until_ok 'ctl query id:construct-look | jq -e "length > 0" >/dev/null' 80 || fail "no construct space"
    ctl call construct construct.load '{"name": "probes"}' >/dev/null || fail "construct.load"
else
    for color in "255 0 0" "0 255 0" "0 0 255"; do
        # shellcheck disable=SC2086 # the three numbers are separate arguments
        pid=$(ctl run "$bin/chora-probe" window $color --exit-on-close | sed -n 's/.*"pid":[[:space:]]*\([0-9]*\).*/\1/p')
        [ -n "$pid" ] || fail "the run of a window"
        run_pid "$pid"
    done
fi
until_ok 'windows_are 3' 80 || fail "three windows did not show: $(windows)"
settle
shot shown
rect_file=$config/rects
rects >"$rect_file"
[ -s "$rect_file" ] || fail "no window shows: $(cat "$rect_file")"
shown=$(ink empty shown)
awk -v s="$shown" 'BEGIN { exit !(s > 5) }' || fail "the windows show only $shown % over the rects"
ok "$look: three windows show ($shown % of their rects differ from the empty look)"

reply=$(ctl effect burn --all --dry-run --duration 1500) || fail "dry: $reply"
burned=$(jq '.burned | length' <<<"$reply")
[ "$burned" = 3 ] || fail "dry: $burned of the three windows burned, burn all takes every window of the look: $reply"
until_ok 'effect_nodes_are 0' 60 || fail "dry: the snapshots did not end"
hidden_are 0 || fail "dry: the plugin lists hidden windows: $(hidden)"
settle
shot dry
dry=$(ink shown dry)
awk -v d="$dry" 'BEGIN { exit !(d < 2) }' || fail "dry: the look differs from before by $dry % over the rects"
ok "$look dry run: the windows show again as before ($dry % differ)"

ctl effect burn --all --duration 1500 >/dev/null || fail "hide: the burn failed"
until_ok 'effect_nodes_are 0' 60 || fail "hide: the snapshots did not end"
until_ok "hidden_are $burned" 40 || fail "hide: the plugin lists $(hidden) hidden windows"
faded_are 3 || fail "hide: $(faded) of the three windows are hidden"
settle
shot hidden
left=$(ink empty hidden)
awk -v l="$left" 'BEGIN { exit !(l < 2) }' || fail "hide: the look leaves $left % of the rects of the hidden windows drawn (frame, tile, focus fill): $(ctl query kind:surface | jq -c "[.[] | {id, owner, visible, opacity}]")"
ok "$look hide: the rects of the hidden windows are as with no window ($left % differ)"
ctl effect restore >/dev/null || fail "restore"
hidden_are 0 || fail "restore: still listed: $(hidden)"
until_ok 'faded_are 0' 40 || fail "restore: $(faded) windows are still hidden"
settle
shot restored
back=$(ink shown restored)
awk -v b="$back" 'BEGIN { exit !(b < 2) }' || fail "restore: the look differs from before by $back %"
ok "$look restore: the windows and their frames are back ($back % differ)"

reply=$(ctl effect burn --all --close --duration 1000) || fail "close: the burn failed: $reply"
closing=$(jq '.burned | length' <<<"$reply")
[ "$closing" = 3 ] || fail "close: $closing of the three windows burned: $reply"
until_ok 'windows_are 0' 80 || fail "close: $(windows) windows left, $closing burned"
until_ok 'effect_nodes_are 0' 40 || fail "close: snapshots left"
settle
shot closed
gone=$(ink empty closed)
awk -v g="$gone" 'BEGIN { exit !(g < 2) }' || fail "close: the look leaves $gone % of the rects drawn"
ok "$look close: $closing windows closed, no frame ($gone % differ)"
ok "burn effect in $look: dry run, hide, restore, close"
