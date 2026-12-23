#!/bin/bash
# The fire of a pane burns where the paper is: the glow goes in with the
# front and leaves the old edge of the pane, and flames rise above the
# paper. The last of the paper goes near the end of the burn, and glow and
# ash show almost to the end (dm-26: the film read the picture as settled
# 0.7 s early). The shader draws one frame at a fixed progress, so no timing.
#
# Usage: tests/gate-effects-fire.sh   BIN: directory with the binaries
#   FIRE_SHADER   the shader, plugins/chora-effects/shaders/fire.frag by default
#   FIRE_CAPTURES a directory that keeps the captures
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl
python3 -I -c 'import PIL' 2>/dev/null || skip "python3 has no Pillow"
temp_config
shots=${FIRE_CAPTURES:-$XDG_CONFIG_HOME/shots}
mkdir -p "$shots"
shader=${FIRE_SHADER:-$(cd "$(dirname "$0")/.." && pwd)/plugins/chora-effects/shaders/fire.frag}
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}
session_start 800x560
grant screen.capture

ctl apply >/dev/null <<EOF || fail "the paper and the fire"
[{"create": {"id": "paper", "kind": "rect", "parent": "screen:HEADLESS-1",
  "props": {"size": [480, 280], "color": [0.96, 0.94, 0.89, 1], "opacity": 0}}},
 {"create": {"id": "fire", "kind": "shader", "parent": "screen:HEADLESS-1",
  "props": {"size": [648, 448], "transform": {"translate": [76, 56]}, "shader": "$shader",
   "uniforms": {"win": {"node": "paper"}, "size": [480, 280], "margin": 84, "seed": 3.7, "progress": 0}}}}]
EOF
frame() {
    echo "[{\"update\": {\"id\": \"fire\", \"props\": {\"uniforms\": {\"win\": {\"node\": \"paper\"}, \"size\": [480, 280], \"margin\": 84, \"seed\": 3.7, \"progress\": $1}}}}]" |
        ctl apply >/dev/null || fail "progress $1"
    settle
    ctl capture --output HEADLESS-1 "$shots/$1.png" >/dev/null || fail "the capture at $1"
}
light() {
    python3 -I - "$shots/$1.png" "$2" "$3" "$4" "$5" <<'PY'
import sys
from PIL import Image, ImageStat

box = [int(v) for v in sys.argv[2:]]
print(round(ImageStat.Stat(Image.open(sys.argv[1]).convert("RGB").crop(box)).mean[0], 1))
PY
}
flames() {
    python3 -I - "$shots/$1.png" "$2" "$3" "$4" "$5" <<'PY'
import sys
from PIL import Image

red = Image.open(sys.argv[1]).convert("RGB").crop([int(v) for v in sys.argv[2:]]).getchannel(0)
print(round(100 * sum(red.histogram()[200:]) / (red.width * red.height), 1))
PY
}
over() { awk -v a="$1" -v b="$2" 'BEGIN { exit !(a > b) }'; }

for at in 0 0.3 0.7 0.85 0.96 1; do frame "$at"; done
dark=$(light 1 160 100 640 460)
over 6 "$(awk -v a="$dark" -v b="$(light 1 0 0 60 40)" 'BEGIN { print a - b }')" || fail "the end of the fire still lights the pane: $dark"
early=$(light 0.3 130 160 156 400)
over "$early" "$(awk -v d="$dark" 'BEGIN { print d + 8 }')" || fail "the fire does not light the space beside the pane: $early, dark $dark"
ok "the fire lights the space beside the paper: $early, dark $dark"
late=$(light 0.7 130 160 156 400)
over "$(awk -v d="$dark" 'BEGIN { print d + 6 }')" "$late" || fail "the glow stays at the old edge while the middle burns: $late, dark $dark"
ok "the glow leaves the old edge with the paper: $late"
above=$(flames 0.3 200 126 600 150)
below=$(flames 0.3 200 410 600 434)
over "$above" 5 || fail "no flames rise above the paper: $above %"
over 1 "$below" || fail "flames hang below the paper: $below %"
ok "flames rise above the paper: $above % of the row above it, $below % below"
last=$(flames 0.85 280 230 520 330)
over "$last" 0.3 || fail "no paper burns at 0.85 of the burn: $last %"
end=$(light 0.96 280 230 520 330)
over "$end" "$(awk -v d="$dark" 'BEGIN { print d + 4 }')" || fail "nothing shows at 0.96 of the burn: $end, dark $dark"
ok "the paper burns at 0.85 of the burn, $last % bright, and its glow shows at 0.96: $end"
