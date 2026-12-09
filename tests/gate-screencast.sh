#!/bin/bash
# Gate of the screencast door (playbook beat 2, "Start the screencast from
# the task card"): mc with the task card "Record a chora screencast", the
# HUD host, the voice agent with a stand-in helper
# (tests/screencast-helper.sh), chora-notify, and a stand-in wf-recorder
# that records the real screen of the session with grim and ffmpeg.
#
#   offer    the card offers Start and says Not recording
#   ask      a click on Start records nothing: the helper asks first, and
#            the question stands on the screen as a card (hud-card)
#   no       No on the card: nothing records, no file, no sign
#   yes      Yes on the card: a recording runs, its file grows, the card
#            says Recording the screen and offers Stop, and a critical
#            notice of chora-notify stands on the screen (the sign in every
#            look)
#   stop     a click on Stop ends it: the file is a video of a length above
#            zero (ffprobe), and the sign is gone
#   key      Super+Shift+Print stops a second recording the same way
#
# The same door in the other looks (beat 2 in every look): with LOOK
# tiling, xp or construct the look runs instead of mc (no task card), and
# the cells are the door itself: state, ask, no, yes, stop.
#
#   state    `screencast.state` answers idle
#   ask      Super+Shift+Print records nothing: the helper asks first
#   no       No: nothing records, no file, no sign
#   yes      Yes: it records, the file grows, the notice is the sign
#   stop     `screencast.stop`: a video of a length above zero (ffprobe),
#            the notice is gone
#
# Usage: tests/gate-screencast.sh [LOOK]   BIN: directory with the binaries
#   LOOK  mc (default), tiling, xp, construct
set -u
LOOK=${1:-mc}
. "$(dirname "$0")/gate-lib.sh"
. "$(dirname "$0")/doors/lib.sh"
need jq
need ffmpeg
need ffprobe
need grim
need_bins chora choractl "chora-$LOOK" chora-voice chora-assistant chora-chat chora-notify
temp_config
fakes=$(mktemp -d /tmp/gate-screencast.XXXXXX)
tmp_dirs+=("$fakes")
export CHORA_BIN=$bin HOME=$fakes/home XDG_VIDEOS_DIR=$fakes/videos
unset DBUS_SESSION_BUS_ADDRESS
mkdir -p "$HOME" "$XDG_CONFIG_HOME/chora" "$XDG_CONFIG_HOME/data/chora/huds"
printf '#!/bin/sh\nexec python3 -I "%s/tests/fake-wf-recorder.py" "$@"\n' "$repo" >"$fakes/wf-recorder"
chmod +x "$fakes/wf-recorder"
export PATH=$fakes:$bin:$PATH
printf 'theme: light\ntest_accept_injected_keys: true\nvoice_hud: host\n' >"$XDG_CONFIG_HOME/chora/chora-mc.yaml"
printf 'enabled: true\nposition: null\nhud: mc\n' >"$XDG_CONFIG_HOME/chora/chora-assistant.yaml"
cp -rL "$repo/plugins/chora-mc/hud" "$XDG_CONFIG_HOME/data/chora/huds/mc"
case $LOOK in
mc) start=("$bin/chora-mc" --manage-windows) ;;
tiling) start=("$bin/chora-tiling" --no-companions) ;;
xp) start=("$bin/chora-xp" --theme "$repo/flavors/xp/theme") ;;
construct)
    export CHORA_FLAVOR_DIR=$repo/flavors/construct CHORA_FRAME_BUDGET_US=500000
    start=("$bin/chora-construct")
    ;;
*) fail "no look $LOOK" ;;
esac
CHORA_TEST_FLAGS=--test-injected-press-is-real session_start 1280x800 -- "${start[@]}"
trap 'status=$?; kill "$(cat "$XDG_RUNTIME_DIR/screencast.pid" 2>/dev/null)" 2>/dev/null; gate_cleanup "$status"' EXIT
grant screen.capture input.inject methods.call methods.privileged
ctl wait owner:"$LOOK" --timeout 20 >/dev/null || fail "$LOOK does not start"
notify_start

work=$XDG_CONFIG_HOME
export XDG_DATA_HOME=$work/data XDG_STATE_HOME=$work/state
mkdir -p "$work/demo"
cat >"$work/chora/chora-voice.yaml" <<YAML
capture_cmd: [tail, -f, /dev/null]
playback_cmd: [sh, -c, exec cat >/dev/null]
asr_url: ws://127.0.0.1:9
tts_url: ws://127.0.0.1:9
llm_url: http://127.0.0.1:9/v1
earcons: false
indicator: false
unsandboxed: true
agent_cmd: [sh, $repo/tests/screencast-helper.sh]
agent_projects: {demo: $work/demo}
YAML
"$bin/chora-voice" >>"$work/voice.log" 2>&1 &
pids+=($!)
until_ok 'ctl call voice state >/dev/null 2>&1' 80 || fail "voice does not answer"
doors_assistant || fail "the HUD host does not start"
helper_start || fail "no helper starts"

shown='select(.visible and (.rects | length) > 0)'
texts() { ctl query "owner:mc kind:text" | jq -r ".[] | $shown | .text"; }
shows() { texts | grep -qxF -- "$1"; }
click_text() {
    local at
    at=$(ctl query "owner:mc kind:text" | jq -r --arg t "$1" \
        "[.[] | $shown | select(.text == \$t)][0].rects | to_entries[0].value | \"\\(.[0] + .[2] / 2 | floor) \\(.[1] + .[3] / 2 | floor)\"") || return 1
    # shellcheck disable=SC2086 # two words, X and Y
    click $at
}
node_exists() { ctl query "id:$1" 2>/dev/null | jq -e 'length > 0' >/dev/null; }
recording() { ctl call "$LOOK" screencast.state 2>/dev/null | jq -e '.recording == true' >/dev/null; }
videos() { find "$XDG_VIDEOS_DIR" -name '*.mp4' 2>/dev/null; }
recorders() { kill -0 "$(cat "$XDG_RUNTIME_DIR/screencast.pid" 2>/dev/null)" 2>/dev/null; }
has_video() { [ -n "$(videos)" ]; }
idle() { ! recording && ! recorders && ! has_video && ! sign; }
sign() { notices | grep -qxF "Recording the screen"; }
if [ "$LOOK" != mc ]; then
    ctl call "$LOOK" screencast.state | jq -e '.recording == false' >/dev/null ||
        fail "state: $LOOK does not answer screencast.state with recording false"
    ok "state: $LOOK answers screencast.state"
    key Super+Shift+Print
    until_ok 'node_exists hud-card' 80 || fail "ask: no question card after the key: $(tail -n 5 "$work/voice.log")"
    holds idle 1 || fail "ask: it records before the answer"
    ok "ask: the key asks and nothing records"
    click_node hud-card-no || fail "no: no click on No"
    until_ok '! node_exists hud-card' 40 || fail "no: the card stays after No"
    holds idle 1 || fail "no: it records after a No"
    ok "no: nothing records after No"
    key Super+Shift+Print
    until_ok 'node_exists hud-card' 80 || fail "yes: no question card"
    holds 'node_exists hud-card' 1
    click_node hud-card-yes || fail "yes: no click on Yes"
    until_ok recording 80 || fail "yes: no recording after Yes: $(tail -n 5 "$work/voice.log")"
    until_ok sign 40 || fail "yes: no sign: $(notices | tr '\n' '|')"
    until_ok has_video 40 || fail "yes: no file"
    file=$(videos | head -n 1)
    first=$(stat -c %s "$file")
    until_ok "[ \$(stat -c %s '$file') -gt $first ]" 160 || fail "yes: the file does not grow"
    ok "yes: it records, the file grows, the notice is the sign"
    ctl call "$LOOK" screencast.stop >/dev/null || fail "stop: the call fails"
    until_ok '! recording' 80 || fail "stop: still recording"
    until_ok '! sign' 40 || fail "stop: the sign stays"
    duration=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$file")
    awk -v d="${duration:-0}" 'BEGIN { exit !(d > 0) }' || fail "stop: no video (duration '${duration:-}')"
    ok "stop: $file is a video of $duration s, and the sign is gone"
    ok "gate-screencast $LOOK: state, ask, no, yes, stop"
    exit 0
fi
ctl call mc region.put '{"content": "screencast", "region": "right", "slot": -3}' >/dev/null ||
    fail "the task card cannot be put into the column"

until_ok 'shows "RECORD A CHORA SCREENCAST" && shows "Start"' 80 ||
    fail "offer: the card does not offer Start: $(texts | tr '\n' '|')"
shows "Not recording" || fail "offer: the card does not say Not recording"
ok "offer: the card Record a chora screencast offers Start"

click_text "Start" || fail "ask: no click on Start"
until_ok 'node_exists hud-card' 80 || fail "ask: no question card after Start: $(tail -n 5 "$work/voice.log")"
holds idle 1 || fail "ask: it records before the answer: recorder $(recorders && echo runs), files $(videos), sign $(sign && echo yes)"
ok "ask: the question stands on the screen and nothing records"
card_text() { ctl query "id:hud-card" | jq -r '.[0].meta.text // ""'; }
words=$(card_text)
case $words in
*wants\ to*) ;;
*) fail "words: the card has no sentence of the helper: $words" ;;
esac
[ "$(grep -o 'screencast\.start' <<<"$words" | wc -l)" -le 1 ] ||
    fail "words: the card names the method more than once: $words"
case $words in
*"("*".start of "*) fail "words: the card says the method of the client in brackets: $words" ;;
esac
ok "words: the question is a sentence and names no method twice"

click_node hud-card-no || fail "no: no click on No"
until_ok '! node_exists hud-card' 40 || fail "no: the card stays after No"
holds idle 1 || fail "no: it records after a No"
ok "no: nothing records after No"

click_text "Start" || fail "yes: no click on Start"
until_ok 'node_exists hud-card' 80 || fail "yes: no question card"
holds 'node_exists hud-card' 1
click_node hud-card-yes || fail "yes: no click on Yes"
until_ok recording 80 || fail "yes: no recording after Yes: $(tail -n 5 "$work/voice.log")"
until_ok 'shows "Recording the screen" && shows "Stop"' 40 ||
    fail "yes: the card does not say Recording the screen with Stop: $(texts | tr '\n' '|')"
until_ok sign 40 || fail "yes: no sign of the recording on the screen: $(notices | tr '\n' '|')"
until_ok has_video 40 || fail "yes: no file"
file=$(videos | head -n 1)
first=$(stat -c %s "$file")
until_ok "[ \$(stat -c %s '$file') -gt $first ]" 40 || fail "yes: the file does not grow ($first bytes)"
ok "yes: it records, the file grows, the card and the notice are the sign"

click_text "Stop" || fail "stop: no click on Stop"
until_ok '! recording' 80 || fail "stop: still recording"
until_ok '! sign' 40 || fail "stop: the sign stays"
duration=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$file")
awk -v d="${duration:-0}" 'BEGIN { exit !(d > 0) }' || fail "stop: $file is no video of a length above 0 (duration '${duration:-}')"
until_ok 'shows "Start" && shows "Not recording"' 40 || fail "stop: the card does not offer Start again"
ok "stop: $file is a video of $duration s, and the sign is gone"

click_text "Start" || fail "key: no click on Start"
until_ok 'node_exists hud-card' 80 || fail "key: no question card"
holds 'node_exists hud-card' 1
click_node hud-card-yes || fail "key: no click on Yes"
until_ok recording 80 || fail "key: no recording after Yes"
key Super+Shift+Print
until_ok '! recording' 80 || fail "key: Super+Shift+Print does not stop"
last=$(find "$XDG_VIDEOS_DIR/Screencasts" -name "*.mp4" -newer "$file" | head -n 1)
duration=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$last")
awk -v d="${duration:-0}" 'BEGIN { exit !(d > 0) }' || fail "key: $last is no video (duration '${duration:-}')"
ok "key: Super+Shift+Print ended the second recording: $last, $duration s"
ok "gate-screencast: confirm, record, stop, valid file, indicator"
