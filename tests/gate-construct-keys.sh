#!/bin/bash
# Gate of the keys that create and close panes in chora-construct:
# text typed into the space starts and closes nothing, and a notice of
# chora-notify says that the keys walk, also under the default
# voice_hud: host;
# a give key without a window says so; Super+t starts the terminal, and
# the camera flies into its new pane, which has the keyboard; after
# Alt+Escape, Super+F1 shows the help, Escape hides it and d walks, and none
# of these keys reaches the terminal, which keeps what it took before
# (co-2; SHOTS keeps construct-keys-help.png); a give key
# to a window manager that does not run says so, for the focused window
# and, after Alt+Escape, for the pane ahead; Super+space starts the
# launcher, whose own window shows without a pane, and the camera flies
# into the pane of the program that it starts;
# Super+x asks the window of the pane ahead to close, and its pane goes;
# pane.remove asks as well, and a window that refuses stays a pane; a
# radius of settings.set leashes the panes at once; a Super press during
# the flight into a pane ends it and leaves Alt+Escape and Super+t free
# in walk mode; a window audit checks that no window is lost; in a pane
# that the camera flew into, no Super chord that the construct does not
# bind (d, q, Tab, 1) reaches the window, a plain key does, and Super+F1
# and Super+t keep their actions (co-25, co-26), and in walk mode the same chords reach no window.
# The launcher here is a foot window that starts a second foot; where
# fuzzel is installed, the programs that it starts become panes too.
#
# Usage: tests/gate-construct-keys.sh   BIN: directory with the binaries
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-probe
need foot
need setsid
temp_config
work=$XDG_CONFIG_HOME
mkdir -p "$work/chora"
# chora-construct starts its programs with `choractl run`.
export PATH=$bin:$PATH
font='DejaVu Sans Mono:size=10'
cat >"$work/chora/chora-construct.yaml" <<EOF
terminal: foot -a term -f '$font' sh -c 'stty -icanon -echo; cat >"$work/typed"; sleep 600'
launcher: foot -a launcher -f '$font' sh -c 'sleep 1; setsid foot -a launched -f "$font" sh -c "sleep 600" & sleep 2'
EOF
# fuzzel, where it is installed, finds these entries. For one of them it
# asks for no token of its own, and the program inherits the token of
# fuzzel. fuzzel 1.14 reads StartupNotify inverted, so the gate has both.
export XDG_DATA_HOME=$work/data
mkdir -p "$XDG_DATA_HOME/applications" "$work/fuzzel"
for notify in true false; do
    cat >"$XDG_DATA_HOME/applications/notify-$notify.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Notify$notify
Exec=foot -a notify-$notify -f '$font' sh -c 'sleep 600'
StartupNotify=$notify
EOF
done
printf '[main]\nfont=%s\n' "$font" >"$work/fuzzel/fuzzel.ini"
# A debug core on the software renderer is slow for the space (as K1).
export CHORA_FRAME_BUDGET_US=${CHORA_FRAME_BUDGET_US:-500000}
session_start 1280x800 -- "$bin/chora-construct"
grant input.inject
notify_start
panes() {
    ctl call construct construct.list |
        python3 -I -c 'import json, sys; print(" ".join(sorted(p["name"] for p in json.load(sys.stdin)["panes"])))'
}
focused() { ctl query "$1" | python3 -I -c 'import json, sys; n = json.load(sys.stdin); print(n[0].get("focused") if n else "")'; }
app_focused() {
    ctl query kind:surface | python3 -I -c '
import json, sys
print(any(n.get("focused") and (n.get("surface") or {}).get("app_id") == sys.argv[1] for n in json.load(sys.stdin)))' "$1"
}
flown_in() { ctl query id:construct-look | python3 -I -c 'import json, sys; print(json.load(sys.stdin)[0]["visible"])' | grep -qx False; }
say() { notices; }
# until_ok CODE: waits up to 10 s for the shell code to succeed.

ctl wait id:construct-look >/dev/null || fail "no space: $(tail -n 5 "$GATE_ENV")"
echo '[{"text": {"text": "text x "}}]' | ctl inject || fail "inject text"
until_ok 'say | grep -q "keys walk"' ||
    fail "typed text got no notice: $(say)"
sleep 1
[ -z "$(panes)" ] || fail "typed text made panes: $(panes)"
ctl query kind:surface | grep -q '"term"' && fail "typed text started the terminal"
ok "typed text starts nothing, and a notice says that the keys walk"

key Super+Alt+2
until_ok 'say | grep -q "No window to give"' || fail "a give key without a window said nothing: $(say)"
ok "a give key without a window says so"

key Super+t
until_ok 'test "$(panes)" = term' || fail "Super+t: the panes are '$(panes)'"
ok "Super+t made the terminal the pane term"
until_ok 'test "$(app_focused term)" = True' || fail "the new pane term has no keyboard"
ok "the camera flew into the new pane term, which has the keyboard"
typed() { od -An -c "$work/typed" 2>/dev/null | tr -d ' \n'; }
until_ok 'echo "[{\"text\": {\"text\": \"k\"}}]" | ctl inject && test "$(typed)" != ""' ||
    fail "the terminal of the pane term takes no typed text"

key Super+Alt+1
until_ok 'say | grep -q "Tiling did not take the window: it is not running."' ||
    fail "a give of the focused window to tiling, which does not run, said nothing: $(say)"
until_ok flown_in || fail "the camera is in no pane"
key Alt+Escape
until_ok 'test "$(focused id:construct-look)" = True' || fail "Alt+Escape gave the walk no keyboard"
key Super+Alt+3
until_ok 'say | grep -q "Media center did not take the window: it is not running."' ||
    fail "a give of the pane ahead to mc, which does not run, said nothing: $(say)"
[ "$(panes)" = term ] || fail "the refused gives lost the pane: $(panes)"
ok "a give to a window manager that does not run says so, for the focused window and the pane ahead"

before=$(typed)
help_shown() { ctl query id:construct-help | python3 -I -c 'import json, sys; n = json.load(sys.stdin); sys.exit(0 if n and n[0].get("opacity") == 1.0 else 1)'; }
camera_x() { ctl call construct construct.list | python3 -I -c 'import json, sys; print(json.load(sys.stdin)["camera"]["x"])'; }
key Super+F1
until_ok help_shown || fail "Super+F1 after Alt+Escape shows no help: the terminal took '$(typed)'"
[ -z "${SHOTS:-}" ] || { "$bin/choractl" grant agent screen.capture && ctl capture "$SHOTS/construct-keys-help.png" >/dev/null; } || fail "the capture of the help"
key Escape
until_ok '! help_shown' || fail "Escape after Super+F1 keeps the help"
x0=$(camera_x)
echo '[{"key": {"key": "d", "state": "pressed"}}]' | ctl inject || fail "inject d"
sleep 0.4
echo '[{"key": {"key": "d", "state": "released"}}]' | ctl inject || fail "inject d"
until_ok 'test "$(camera_x)" != "$x0"' || fail "d after Alt+Escape does not walk: the camera stays at x $x0"
[ "$(typed)" = "$before" ] || fail "keys of the walk went into the terminal: '$before' became '$(typed)'"
ok "after Alt+Escape, Super+F1 shows the help, Escape hides it and d walks; the terminal took none of them"

key Return
until_ok 'test "$(focused id:construct-look)" != True' || fail "Return starts no flight into the pane"
echo '[{"pointer_move": {"position": [640, 400]}}, {"key": {"key": "Super_L", "state": "pressed"}}, {"button": {"state": "pressed", "hold": true}}]' | ctl inject >/dev/null || fail "inject the Super press during the flight"
until_ok 'test "$(focused id:construct-look)" = True' || fail "a Super press during the flight into the pane gave the walk no keyboard"
grabs() { mcp_py <<'PYEND'
import sys
from gate_mcp import Mcp
mcp = Mcp(stderr=sys.stderr)
result = mcp.call("subscribe_events", {"keys": ["Alt+Escape", "Super+q"]})
print("free" if not result.get("isError") else "held: " + str(result["content"]))
PYEND
}
until_ok 'test "$(grabs)" = free' 8 || fail "a Super press that ended the flight into a pane left keys grabbed: $(grabs)"
echo '[{"button": {"state": "released"}}, {"key": {"key": "Super_L", "state": "released"}}]' | ctl inject >/dev/null || fail "inject the release"
ok "a Super press during the flight into a pane ended it, and Alt+Escape and Super+t are free in walk mode"

key Super+space
until_ok 'ctl query kind:surface | grep -q \"launcher\"' ||
    fail "the launcher showed no window"
[ "$(panes)" = term ] || fail "the launcher became a pane: $(panes)"
until_ok 'test "$(panes)" = "launched term"' || fail "the program of the launcher is no pane: $(panes)"
ok "the launcher showed without a pane, and its program became the pane launched"
until_ok 'test "$(app_focused launched)" = True' || fail "the pane launched has no keyboard"
ok "the camera flew into the pane of the program of the launcher, which has the keyboard"
until_ok flown_in || fail "the camera is in no pane"
key Alt+Escape
until_ok 'test "$(focused id:construct-look)" = True' || fail "Alt+Escape gave the walk no keyboard"

before=$(panes)
key Super+x
until_ok 'test "$(panes)" != "$before"' || fail "Super+x closed no pane: $(panes)"
ok "Super+x closed a pane: $before -> $(panes)"

# pane.remove only asks the window to close, as x does: a window that
# refuses, as chora-probe does, stays a pane, and shows.
"$bin/chora-probe" window 200 40 40 &
probe=$!
pids+=("$probe")
until_ok 'panes | grep -qw chora-probe' || fail "chora-probe became no pane: $(panes)"
ctl call construct pane.remove '{"name": "chora-probe"}' >/dev/null || fail "pane.remove"
sleep 1
panes | grep -qw chora-probe || fail "pane.remove dropped the pane of a window that stays: $(panes)"
ok "pane.remove asked chora-probe to close; it refused and stays a pane"

# A radius of settings.set leashes at once, without a construct file.
ctl call construct settings.set '{"radius": 1000}' >/dev/null || fail "settings.set radius"
ctl call construct pane.move '{"name": "chora-probe", "ahead": 50000}' >/dev/null || fail "pane.move"
far=$(ctl call construct construct.list | python3 -I -c '
import json, math, sys
print(round(next(math.hypot(*p["at"]) for p in json.load(sys.stdin)["panes"] if p["name"] == "chora-probe")))')
[ "$far" -le 1000 ] || fail "settings.set radius 1000 did not leash: a pane at $far"
ok "settings.set radius 1000 leashed the pane at $far"

kill "$probe"
until_ok '! panes | grep -qw chora-probe' || fail "the pane of chora-probe stays: $(panes)"

until_ok 'test "$(ctl query kind:surface | jq length)" = "$(panes | wc -w)"' ||
    fail "a window is lost or left: $(ctl query kind:surface | jq length) windows for the panes '$(panes)'"
ok "window audit: every window is a pane, and no pane has lost its window"

"$bin/chora-probe" window 200 40 40 --report >"$work/probe.log" 2>&1 &
probe=$!
pids+=("$probe")
until_ok 'panes | grep -qw chora-probe' || fail "chora-probe (report) became no pane: $(panes)"
ctl call construct pane.fly '{"name": "chora-probe"}' >/dev/null || fail "pane.fly chora-probe"
until_ok 'test "$(app_focused chora-probe)" = True' || fail "the probe pane has no keyboard"
until_ok flown_in || fail "the camera is not in the probe pane"
sleep 1
down_up() { printf '{"key": {"key": "%s", "state": "pressed"}}, {"key": {"key": "%s", "state": "released"}}' "$1" "$1"; }
chord() { echo "[{\"key\": {\"key\": \"Super_L\", \"state\": \"pressed\"}}, $(down_up "$1"), {\"key\": {\"key\": \"Super_L\", \"state\": \"released\"}}]" | ctl inject || fail "inject Super+$1"; }
got() { grep -c "^key $1\$" "$work/probe.log"; }
chord d
chord q
chord Tab
chord 1
echo "[$(down_up a)]" | ctl inject || fail "inject a"
until_ok 'test "$(got 30)" -ge 1' || fail "a plain a did not reach the probe in its pane: $(grep ^key "$work/probe.log" | tr '\n' ' ')"
sleep 1
for code in 32 16 15 2; do
    [ "$(got "$code")" = 0 ] || fail "a Super chord that the construct does not bind reached the window in its pane (key $code): $(grep ^key "$work/probe.log" | tr '\n' ' ')"
done
ok "co-25: Super+d, q, Tab and 1 reach no window in a pane, a plain a does"
key Super+F1
until_ok help_shown || fail "Super+F1 in a pane shows no key list (co-26)"
key Escape
until_ok '! help_shown' || fail "Escape after Super+F1 in a pane keeps the key list"
until_ok 'test "$(app_focused chora-probe)" = True' || fail "the probe pane has no keyboard after the key list"
flown_in || fail "the key list took the camera out of the probe pane"
ok "co-26: Super+F1 in a pane shows the key list over it, and Escape gives the window its keyboard back"
key Alt+Escape
until_ok 'test "$(focused id:construct-look)" = True' || fail "walk mode: the walk has no keyboard after the step out"
chord d
chord q
chord Tab
chord 1
sleep 1
for code in 32 16 15 2; do
    [ "$(got "$code")" = 0 ] || fail "walk mode: a Super chord that the construct does not bind reached the window of a pane (key $code): $(grep ^key "$work/probe.log" | tr '\n' ' ')"
done
ok "co-25: in walk mode Super+d, q, Tab and 1 reach no window of a pane"
ctl call construct pane.fly '{"name": "chora-probe"}' >/dev/null || fail "pane.fly chora-probe again"
until_ok 'test "$(app_focused chora-probe)" = True' || fail "the probe pane has no keyboard again"
before=$(panes)
key Super+t
until_ok 'test "$(panes)" != "$before"' || fail "Super+t in a pane started no terminal: $(panes)"
ok "Super+t keeps its action in a pane"
kill "$probe"
until_ok '! panes | grep -qw chora-probe' || fail "the pane of chora-probe stays: $(panes)"

# fuzzel, a layer-shell launcher, may pass its own token on to the
# program that it starts; that program's window is a pane all the same.
if ! command -v fuzzel >/dev/null; then
    echo "skip: fuzzel is not installed here"
    exit 0
fi
ctl call construct settings.set '{"launcher": "fuzzel"}' >/dev/null || fail "settings.set launcher"
for notify in true false; do
    key Super+space
    sleep 2
    echo "[{\"text\": {\"text\": \"Notify$notify\"}}]" | ctl inject || fail "inject Notify$notify"
    sleep 0.5
    key Return
    until_ok "panes | grep -qw notify-$notify" || fail "the program notify-$notify of fuzzel is no pane: $(panes)"
    until_ok "test \"\$(app_focused notify-$notify)\" = True" || fail "notify-$notify has no keyboard after fuzzel"
    until_ok flown_in || fail "notify-$notify: the camera is in no pane"
    key Alt+Escape
    until_ok 'test "$(focused id:construct-look)" = True' || fail "Alt+Escape gave the walk no keyboard"
done
ok "the programs that fuzzel started became panes, with or without the token of fuzzel"
