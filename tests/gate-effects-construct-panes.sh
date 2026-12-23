#!/bin/bash
# The burn of everything in the construct takes the pane of a window
# manager too (beat 9, take 9): a burn with --close closes the window on
# the output of the pane, hides the pane with its mirror image, and the
# pane stays hidden while the person walks; restore shows it again.
#
# Usage: tests/gate-effects-construct-panes.sh   BIN: directory with the binaries
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-tiling chora-effects chora-probe
temp_config
work=$XDG_CONFIG_HOME
export PATH=$bin:$PATH
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}

camera() { ctl call construct construct.list | jq -c .camera; }
inject() { echo "$1" | ctl inject >/dev/null || fail "inject $1"; }
opacity() { ctl query "id:$1" | python3 -I -c 'import json, sys; n = json.load(sys.stdin); print(float(n[0].get("opacity", 1)) if n else "gone")'; }
rect() { ctl query "id:construct-manager-tiling-source" | python3 -I -c 'import json, sys; n = json.load(sys.stdin); print(*[round(v) for v in n[0]["rects"]["HEADLESS-1"]] if n and n[0]["rects"] else [0, 0, 0, 0])'; }
windows() { ctl query 'kind:surface owner:tiling' | python3 -I -c 'import json, sys; print(len([n for n in json.load(sys.stdin) if n["surface"].get("app_id") == "chora-probe"]))'; }
nodes_of_pane() { ctl query '*' | python3 -I -c 'import json, sys; print([(n["id"], n.get("kind"), n.get("parent"), n.get("uniforms"), n.get("rects")) for n in json.load(sys.stdin) if n["id"].startswith("construct-manager-") or (n.get("kind") == "surface" and n.get("owner") == "tiling")])'; }
effect_nodes() { ctl query 'owner:effects' | python3 -I -c 'import json, sys; print(len(json.load(sys.stdin)))'; }
pane=construct-manager-tiling

session_start 1280x800 -- "$bin/chora-construct"
grant input.inject
"$bin/choractl" grant choractl methods.call >/dev/null || fail "the grant"
ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
ctl call construct pane.manager '{"manager": "tiling", "size": [560, 400]}' >/dev/null || fail "pane.manager tiling"
ctl wait "owner:tiling" --timeout 10 >/dev/null || fail "tiling is not live within 10 s"
until_ok 'read -r _ _ w _ <<<"$(rect)"; test "$w" -gt 100' 20 || fail "the pane of tiling does not show: $(rect)"
read -r px py pw ph <<<"$(rect)"
inject "[{\"pointer_move\": {\"position\": [$((px + pw / 2)), $((py + ph / 2))]}}]"
"$bin/chora-probe" window 200 40 40 --exit-on-close >"$work/probe.log" 2>&1 &
pids+=($!)
until_ok 'test "$(windows)" = 1' 80 || fail "the window did not go to tiling: $(ctl query kind:surface | python3 -I -c 'import json, sys; print([(n["id"], n.get("owner")) for n in json.load(sys.stdin)])')"
ok "a window runs in the pane of tiling"

"$bin/chora-effects" >"$GATE_ENV.effects" 2>&1 &
pids+=($!)
until_ok 'ctl call effects state.get >/dev/null 2>&1' 80 || fail "no chora-effects: $(tail -n 3 "$GATE_ENV.effects")"
ctl call effects settings.set '{"enabled": true}' >/dev/null || fail "enable the effect"

reply=$(ctl effect burn --all --close --duration 800) || fail "the burn: $reply"
until_ok 'test "$(effect_nodes)" = 0' 80 || fail "the burn did not end: $(effect_nodes) nodes of effects"
until_ok 'test "$(windows)" = 0' 80 || fail "the window in the pane of tiling stays open after the burn: $reply; $(nodes_of_pane)"
ok "the burn closed the window on the output of the pane"
for id in "$pane" "$pane-mirror"; do
    [ "$(opacity "$id")" = 0.0 ] || fail "$id shows after the burn: opacity $(opacity "$id"): $reply"
done
before=$(camera)
inject '[{"key": {"key": "w", "state": "pressed"}}]'
until_ok 'test "$(camera)" != "$before"' 40 || fail "the person does not walk: $before"
inject '[{"key": {"key": "w", "state": "released"}}]'
settled camera
for id in "$pane" "$pane-mirror"; do
    [ "$(opacity "$id")" = 0.0 ] || fail "$id shows again after a walk: opacity $(opacity "$id")"
done
ok "the pane of tiling and its mirror image burned and stay hidden while the person walks"

ctl effect restore >/dev/null || fail "restore"
until_ok 'test "$(opacity "$pane")" = 1.0' 40 || fail "restore: $pane stays hidden"
ok "restore shows the pane of tiling again"
ok "a burn of everything takes the pane of a window manager in the construct"
