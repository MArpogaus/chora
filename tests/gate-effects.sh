#!/bin/bash
# The burn effect (S3, beat 9 of the demo playbook): `choractl effect burn
# --all` burns every window of the current look to ashes on a snapshot.
# Cells: the effect is off by default; a dry run keeps the windows; a burn
# hides them and `effect restore` brings them back; a burn with --close
# closes them; captures at the start, the middle and the end of a burn;
# the frame budget at 1080p holds (no effects.dropped, no layers.dropped, a
# frame rate that the host load allows).
#
# Usage: tests/gate-effects.sh   BIN: directory with the binaries
#   EFFECTS_CAPTURES  a directory that keeps the captures of the burn
set -u
. "$(dirname "$0")/gate-lib.sh"
for what in chora choractl chora-tiling chora-effects chora-probe; do
    test -x "$bin/$what" || fail "no $bin/$what; build it first"
done
python3 -I -c 'import PIL' 2>/dev/null || skip "python3 has no Pillow"
config=$(mktemp -d "${TMPDIR:-/tmp}/gate-effects.XXXXXX")
tmp_dirs+=("$config")
export XDG_CONFIG_HOME=$config XDG_STATE_HOME=$config/state
shots=${EFFECTS_CAPTURES:-$config/shots}
mkdir -p "$shots"
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-100000}
session_start 1920x1080 -- "$bin/chora-tiling" --no-companions
grant screen.capture
"$bin/choractl" grant choractl methods.call >/dev/null || fail "the grant"

shot() { ctl capture --output HEADLESS-1 "$shots/$1.png" >/dev/null || fail "the capture $1"; }
settle
shot empty
windows() { ctl query 'kind:surface' | jq 'length'; }
windows_are() { [ "$(windows)" = "$1" ]; }
tiles() { ctl query 'kind:surface' | jq '[.[] | select((.rects["HEADLESS-1"] // empty | length) == 4)] | length'; }
tiles_are() { [ "$(tiles)" = "$1" ]; }
for color in "255 0 0" "0 255 0" "0 0 255"; do
    # shellcheck disable=SC2086 # the three numbers are separate arguments
    pid=$(ctl run "$bin/chora-probe" window $color --exit-on-close | sed -n 's/.*"pid":[[:space:]]*\([0-9]*\).*/\1/p')
    [ -n "$pid" ] || fail "the run of a window"
    run_pid "$pid"
done
until_ok 'windows_are 3' 60 || fail "three windows did not show: $(windows)"
settle

start_effects() {
    "$bin/chora-effects" >>"$GATE_ENV.effects" 2>&1 &
    effects_pid=$!
    pids+=("$effects_pid")
    until_ok 'ctl call effects state.get >/dev/null 2>&1' 80 ||
        fail "no chora-effects: $(tail -n 3 "$GATE_ENV.effects")"
}
start_effects

rect_file=$config/rects
ctl query 'kind:surface' | jq -r '.[] | .rects["HEADLESS-1"] // empty | map(floor) | @tsv' >"$rect_file"
[ "$(wc -l <"$rect_file")" = 3 ] || fail "three windows have no rect: $(cat "$rect_file")"
ink() {
    python3 -I - "$shots/$1.png" "$shots/$2.png" "$rect_file" <<'PY'
import sys
from PIL import Image, ImageChops

a, b = (Image.open(p).convert("RGB") for p in sys.argv[1:3])
margin = 40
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

off=$(ctl effect burn --all 2>&1) && fail "a burn ran with the effect off: $off"
grep -qi 'off' <<<"$off" || fail "the refusal does not say off: $off"
[ "$(windows)" = 3 ] || fail "the refused burn changed the windows"
[ "$(ctl query 'id:fx-*' | jq 'length')" = 0 ] || fail "the refused burn left nodes"
ok "off by default: the burn is refused and touches nothing: $off"
ctl call effects settings.set '{"enabled": true}' >/dev/null || fail "enable the effect"

opacities() { ctl query 'kind:surface' | jq -r '[.[].opacity] | map(if . == 0 then "0" elif . == 1 then "1" else tostring end) | join(",")'; }
effect_nodes() { ctl query 'owner:effects' | jq 'length'; }
progress() { ctl query 'owner:effects' | jq -r '[.[].uniforms.progress // 0] | max'; }
progress_over() { awk -v p="$(progress)" -v at="$1" 'BEGIN { exit !(p > at) }'; }
effect_nodes_are() { [ "$(effect_nodes)" = "$1" ]; }
opacities_are() { [ "$(opacities)" = "$1" ]; }
differs() {
    python3 -I - "$shots/$1.png" "$shots/$2.png" <<'PY'
import sys
from PIL import Image, ImageChops

a, b = (Image.open(p).convert("RGB") for p in sys.argv[1:3])
diff = ImageChops.difference(a, b).convert("L").point(lambda v: 255 if v > 24 else 0)
print(f"{100 * sum(diff.histogram()[255:]) / (a.width * a.height):.2f}")
PY
}
burn_cell() {
    local name=$1 reply
    shift
    until_ok 'tiles_are 3' 40 || fail "$name: the windows have no tiles: $(tiles)"
    settle
    shot "$name-start"
    reply=$(ctl effect burn --all --duration 4000 "$@") || fail "$name: the burn failed: $reply"
    [ "$(jq '.burned | length' <<<"$reply")" = 3 ] || fail "$name: not three windows burned: $reply"
    until_ok 'progress_over 0.4' 40 || fail "$name: the burn did not reach its middle: $(progress)"
    shot "$name-middle"
    [ "$(effect_nodes)" -gt 0 ] || fail "$name: no snapshot node in the middle of the burn"
    until_ok 'effect_nodes_are 0' 40 || fail "$name: the snapshots did not end: $(effect_nodes)"
    settle
    shot "$name-end"
    middle=$(differs "$name-start" "$name-middle")
    end=$(differs "$name-start" "$name-end")
}

burn_cell dry --dry-run
[ "$(windows)" = 3 ] || fail "dry: windows lost: $(windows)"
[ "$(opacities)" = "1,1,1" ] || fail "dry: the windows do not show again: $(opacities)"
awk -v m="$middle" 'BEGIN { exit !(m > 5) }' || fail "dry: the middle of the burn differs from the start by $middle % only"
awk -v e="$end" 'BEGIN { exit !(e < 1) }' || fail "dry: the end differs from the start by $end %"
ok "dry run: three windows kept; the middle differs by $middle %, the end by $end %"

burn_cell hide
[ "$(windows)" = 3 ] || fail "hide: windows lost: $(windows)"
[ "$(opacities)" = "0,0,0" ] || fail "hide: the windows show: $(opacities)"
[ "$(ctl call effects state.get | jq '.hidden | length')" = 3 ] || fail "hide: the state does not list them"
awk -v m="$middle" 'BEGIN { exit !(m > 5) }' || fail "hide: the middle differs by $middle % only"
awk -v e="$end" 'BEGIN { exit !(e > 5) }' || fail "hide: the end shows the windows still, differs by $end %"
ok "hide: three windows hidden and listed; the middle differs by $middle %, the end by $end %"
left=$(ink empty hide-end)
awk -v l="$left" 'BEGIN { exit !(l < 2) }' || fail "hide: $left % of the rects of the hidden windows stay drawn (tile frame, focus fill)"
ok "hide: the rects of the hidden windows are as with no window ($left % differ)"
kill "$effects_pid"
wait "$effects_pid" 2>/dev/null
until_ok '! ctl call effects state.get >/dev/null 2>&1' 40 || fail "restart: the plugin still answers"
start_effects
until_ok 'ctl call effects state.get | jq -e "(.hidden | length) == 3" >/dev/null' 40 ||
    fail "restart: the hidden windows are forgotten: $(ctl call effects state.get)"
ok "restart: the plugin lists the three hidden windows again"
restored=$(ctl effect restore) || fail "restore: $restored"
until_ok 'opacities_are 1,1,1' 40 || fail "restore: $(opacities)"
settle
shot restored
back=$(ink hide-start restored)
awk -v b="$back" 'BEGIN { exit !(b < 2) }' || fail "restore: the tiles differ from before by $back %"
ok "restore: the windows show again in their tiles ($back % differ)"

"$bin/choractl" events effects.dropped layers.dropped >"$config/dropped.log" 2>&1 &
pids+=($!)
settle
before=$(ctl render-stats | jq '[.outputs[].frames] | add')
t0=$SECONDS
ctl effect burn --all --dry-run --duration 4000 >/dev/null || fail "budget: the burn failed"
until_ok 'effect_nodes_are 0' 60 || fail "budget: the burn did not end"
after=$(ctl render-stats | jq '[.outputs[].frames] | add')
seconds=$((SECONDS - t0))
frames=$((after - before))
[ ! -s "$config/dropped.log" ] || fail "budget: the core dropped effects or layers: $(head -c 300 "$config/dropped.log")"
floor=$((seconds * 4))
[ "$frames" -ge "$floor" ] || fail "budget: $frames frames in $seconds s, under $floor"
ok "frame budget: $frames frames in $seconds s at 1920x1080, nothing dropped"
until_ok 'effect_nodes_are 0' 40 || fail "budget: snapshots left"

until_ok 'tiles_are 3' 40 || fail "close: the windows have no tiles: $(tiles)"
ctl effect burn --all --close --duration 1500 >/dev/null || fail "close: the burn failed"
until_ok 'windows_are 0' 80 || fail "close: $(windows) windows left: $(ctl query kind:surface | jq -c "[.[] | {id, visible, opacity, focused}]")"
until_ok 'effect_nodes_are 0' 40 || fail "close: snapshots left"
ok "close: the windows closed and the snapshots ended"
ok "burn effect: off by default, dry run, hide, restore, close, captures, frame budget"
