#!/bin/bash
# Gate of the HUD sprint (design/hud-sprint.md, step H0): a table of cells,
# one per acceptance check that a script can verify headlessly with
# tests/headless-session.sh, `choractl capture` and `input.inject`.
# Each cell is measured as
#
#   pass     the feature works as the spec says
#   missing  anything else
#
# The table EXPECTED holds the state of every cell. A cell is `missing`
# until the step that builds its feature has merged. The gate fails on each cell that differs from the table, in
# both directions, so a step that builds a feature must flip its lines to
# `pass` in the same branch. It fails too when a cell has no line, when a
# line has no cell, and when the run takes more than 4 minutes. One line
# per cell goes to $SHOTS/hud.log, with the timeouts that expired.
#
# Cells, with the checks of design/ux-hud-sprint.md section 7:
#   check-*                 chora-assistant --check-hud on the four shipped
#                           folders (A15), the fixture tests/hud/mine (A12)
#   check-names-four-errors the fixture tests/hud/fancy (A13): a symlink
#                           out, an href to /etc/passwd, a 30000 px SVG and
#                           chat.size 10; exit 1, each error with its file
#   list-huds, use-hud-writes-setting   --list-huds, --use-hud (A12)
#   neutral-equals-today    the figure and the sentence of the neutral folder
#                           against tests/hud/today: the sentence and the dot
#                           in the Ink tokens, the dot drawn whole in its sheet
#   card-*                  the question card of a physical question (A1,
#                           A2, A11)
#   chat-*, typed-yes-held  the "Chat ..." row, chat.show and chat.hide,
#                           Super+a and Esc (A3, A9), a typed yes (A5)
#   sentence-in-open-chat   while the chat is open, a sentence shows in it
#                           and in no balloon of its own (U3)
#   agents-row-text         the helper row (A7)
#   xp-one-balloon          the xp folder draws no rows beside the
#                           paperclip, and a click on it opens the chat as
#                           its balloon, above it and ending at its left
#                           edge, the margin of the chat (F7)
#   mc-host-hud             chora-mc with `voice_hud: host` and the mc
#                           folder: the host draws the figure and the card,
#                           mc shows no sentence, no question, no claim (H9)
#   mc-chat-drawer          the chat of the mc folder fills the box that mc
#                           announces with mc.chat.slot, all four numbers, and
#                           the host draws no row beside it (H9, F8)
#   chat-row-below-bar      the "Chat ..." row of the neutral folder stands at
#                           least 48 px from the top, under the islands of the
#                           bar of tiling, which reach y 40
#   construct-host-hud      chora-construct with `voice_hud: host` and the
#                           construct folder: the host draws the figure and
#                           the card, construct draws no HUD, no question
#                           glass and makes no claim (H10)
#   construct-chat-panel    the chat of the construct folder is a panel at
#                           the right, 400 wide on 1280 (28 hundredths of
#                           the output, from 400 to 480), 32 from the
#                           edges of the work area (H10, F9)
#   chat-long-task          a plain chat of atlas (the fake voice with
#                           FAKE_VOICE_ENTRIES, so that chat.open answers) with a task of about
#                           1800 and then 3600 characters with line breaks:
#                           the header keeps two lines that start with
#                           `atlas · working` and end in `…`, and Close and
#                           Stop stay in their place, under the header, also
#                           for a short task and for no task (sh-19)
#   construct-chat-long-task  the same in the glass chat of construct: the
#                           state word and one line beside it, ending in `…`
#   voice-state-rate, layers-dropped-empty, host-idle-cpu   100 voice.state
#                           in 5 s, then no dropped layers and under 1 % CPU
#   helper-word             while voice rests the state word is `No helper`
#                           without a helper, the state of voice with one,
#                           and `No helper` again after the last one ended,
#                           on one connection of voice
#
# The node ids that the cells read are part of the contract of the steps
# H5 to H7: hud-figure, hud-state, hud-row-chat, hud-row-NAME, hud-card,
# hud-card-yes, hud-chat and hud-chat-hint.
#
# Persona only (a person reads a capture or the checks need the whole
# stack): A4 the answer of the helper in the chat, A6 the xp balloon that
# becomes the chat, A8 the muted badge and "Hört zu", A12 the colours of the
# capture, A13 the notice of 8 s, A14 stray characters, U1 to U5.
# Elsewhere: A10 and the windows with a chat open in gate-hud-handover (H11);
# A14 and A15 in gate-chat (H7); chat Enter to first agent text in 300 ms
# in gate-chat (H7), which needs the fake agent.
#
# Usage: tests/gate-hud.sh [--self-test]   BIN: directory with the binaries
#   SHOTS: directory for the log (default: a temp dir)
#   ONLY: a regular expression that must match a cell id; only those cells
#   run, the table is not fully checked, and the gate says so
#   FORCE_LINE: "ID STATE" replaces that line of the table, to show that a
#   wrong line fails the gate
#   --self-test: no session; the comparison must pass for a table equal to
#   the measurements and fail for a forced wrong line
# shellcheck disable=SC2016
set -uo pipefail

EXPECTED='
check-neutral pass
check-xp pass
check-mc pass
check-construct pass
check-ok-names-use pass
check-names-four-errors pass
list-huds pass
use-hud-writes-setting pass
card-names-file pass
card-injected-click-refused pass
context-held-for-question pass
context-picks-folder pass
card-stays-on-focus-move pass
chat-row-always pass
chat-row-injected-click-refused pass
chat-show-hide pass
sentence-in-open-chat pass
chat-super-a-esc missing
typed-yes-held pass
agents-row-text pass
xp-one-balloon pass
mc-host-hud pass
mc-chat-drawer pass
chat-row-below-bar pass
construct-host-hud pass
construct-chat-panel pass
chat-long-task pass
construct-chat-long-task pass
voice-state-rate pass
layers-dropped-empty pass
host-idle-cpu pass
neutral-equals-today pass
late-host-shows-figure pass
reconnected-voice-shows-figure pass
helper-word pass
hung-voice-leaves-host-responsive pass
'

. "$(dirname "$0")/gate-lib.sh"
time_cap=240
declare -A got
mismatches=()

table() {
    if [ -n "${FORCE_LINE:-}" ]; then
        echo "$EXPECTED" | awk -v f="$FORCE_LINE" 'BEGIN {split(f, p, " ")} NF && $1 == p[1] {print p[1], p[2]; next} NF'
    else
        echo "$EXPECTED" | awk 'NF'
    fi
}

compare() {
    local id want
    mismatches=()
    while read -r id want; do
        [ -n "${ONLY:-}" ] && ! [[ $id =~ ^(${ONLY})$ ]] && continue
        [ -n "${got[$id]:-}" ] || {
            mismatches+=("$id: no measurement, expected $want")
            continue
        }
        [ "${got[$id]}" = "$want" ] || mismatches+=("$id: measured ${got[$id]}, expected $want")
    done < <(table)
    for id in "${!got[@]}"; do
        table | awk -v k="$id" '$1 == k {f = 1} END {exit !f}' || mismatches+=("$id: a cell with no line in EXPECTED")
    done
    [ "${#mismatches[@]}" = 0 ]
}

if [ "${1:-}" = --self-test ]; then
    while read -r id _; do got[$id]=missing; done < <(table)
    compare || fail "self-test: the table does not match all-missing: ${mismatches[*]}"
    first=$(table | awk 'NR == 1 {print $1}')
    FORCE_LINE="$first pass"
    compare && fail "self-test: a forced wrong line for $first did not fail"
    [[ ${mismatches[*]} == *"$first: measured missing, expected pass"* ]] ||
        fail "self-test: the failure does not name $first: ${mismatches[*]}"
    ok "gate-hud self-test: a forced wrong line fails and names its cell"
    exit 0
fi

need jq
need foot
need python3
need_bins chora choractl chora-assistant chora-tiling chora-mc chora-construct
temp_config
work=$XDG_CONFIG_HOME
shots=${SHOTS:-$work}
mkdir -p "$shots" "$work/chora"
export PATH=$bin:$PATH
export CHORA_BIN=$bin
log=$shots/hud.log
: >"$log"
fixtures=$repo/tests/hud
settle_s=5
grace_s=15
card_of_6_kib_s=20

waiting() {
    local limit=$1 n
    shift
    n=$(awk -v s="$limit" 'BEGIN {print s * 5}')
    for _ in $(seq "$n"); do
        "$@" >/dev/null 2>&1 && return 0
        sleep 0.2
    done
    echo "timeout ${limit}s: $*" >>"$log"
    return 1
}

watch_for() {
    local seconds=$1 n
    shift
    n=$(awk -v s="$seconds" 'BEGIN {print s * 5}')
    for _ in $(seq "$n"); do
        "$@" >/dev/null 2>&1 || return 1
        sleep 0.2
    done
}

node_exists() { ctl query "id:$1" | jq -e 'length > 0' >/dev/null; }
node_has() { ctl query "id:$1" | jq -r '.[0] // {} | tostring' | grep -qiF -- "$2"; }
node_rect() { ctl query "id:$1" | jq -c '.[0].rects // null'; }
click() {
    inject "[{\"pointer_move\": {\"node\": \"$1\", \"point\": [${2:-10}, ${3:-10}]}},
      {\"button\": {\"state\": \"pressed\"}}, {\"button\": {\"state\": \"released\"}}]"
}

has_focus() {
    for _ in $(seq 50); do
        ctl query "id:$1" | jq -e '.[0].focused == true' >/dev/null && return 0
        sleep 0.1
    done
    return 1
}

hud_check() {
    hud_out=$(timeout 10 "$bin/chora-assistant" --check-hud "$1" 2>&1)
    hud_code=$?
}
check_ships() {
    hud_check "$1"
    [ "$hud_code" = 0 ] && grep -q '^OK' <<<"$hud_out"
}
cell_check_neutral() { check_ships "$repo/plugins/chora-assistant/huds/neutral"; }
cell_check_xp() { check_ships "$repo/flavors/xp/assets/assistant"; }
cell_check_mc() { check_ships "$repo/plugins/chora-mc/hud"; }
cell_check_construct() { check_ships "$repo/plugins/chora-construct/hud"; }
cell_check_ok_names_use() {
    hud_check "$fixtures/mine"
    [ "$hud_code" = 0 ] && grep -q '^OK' <<<"$hud_out" && grep -qF -- '--use-hud mine' <<<"$hud_out"
}
cell_check_names_four_errors() {
    local secret
    hud_check "$fixtures/fancy"
    [ "$hud_code" = 1 ] || return 1
    grep -q 'hud.yaml:[0-9]*.*chat.size' <<<"$hud_out" || return 1
    for f in link.svg href.svg huge.svg; do
        grep -qF -- "$f" <<<"$hud_out" || return 1
    done
    for secret in "$(cat /etc/hostname 2>/dev/null)" 'root:x:0'; do
        [ "${#secret}" -lt 4 ] || ! grep -qF -- "$secret" <<<"$hud_out" || return 1
    done
}

private_dirs() {
    data=$(mktemp -d "${TMPDIR:-/tmp}/gate-hud-data.XXXXXX")
    cfg=$(mktemp -d "${TMPDIR:-/tmp}/gate-hud-cfg.XXXXXX")
    tmp_dirs+=("$data" "$cfg")
    mkdir -p "$data/chora/huds" "$cfg/chora"
    cp -r "$fixtures/mine" "$data/chora/huds/mine"
}
cell_list_huds() {
    local listed
    private_dirs
    listed=$(XDG_DATA_HOME=$data XDG_CONFIG_HOME=$cfg timeout 10 "$bin/chora-assistant" --list-huds 2>&1) || return 1
    for n in neutral xp mc construct tiling mine; do
        grep -qw -- "$n" <<<"$listed" || return 1
    done
}
cell_use_hud_writes_setting() {
    private_dirs
    XDG_DATA_HOME=$data XDG_CONFIG_HOME=$cfg timeout 10 "$bin/chora-assistant" --use-hud mine >/dev/null 2>&1 || return 1
    grep -q '^hud: *mine' "$cfg/chora/chora-assistant.yaml" || return 1
    XDG_DATA_HOME=$data XDG_CONFIG_HOME=$cfg timeout 10 "$bin/chora-assistant" --use-hud default >/dev/null 2>&1 || return 1
    ! grep -q '^hud: *mine' "$cfg/chora/chora-assistant.yaml"
}

voice_in=$work/voice.in
session_up=0
assistant_pid=0
emit() { echo "$1 $2" >&3; }
ask_notes() {
    emit voice.state '{"state": "question", "task": "Write file", "said": ""}'
    emit voice.confirm '{"id": "51", "prompt": "Atlas wants to write the file notes.txt.", "detail": "~/projects/notes/notes.txt (412 bytes)", "physical": true, "keys": {"yes": "Alt+y", "no": "Alt+n"}, "buttons": true}'
}
end_question() {
    emit voice.confirm '{"id": "51", "done": true}'
    emit voice.state '{"state": "listening", "task": "", "said": ""}'
}

voice_pid=0
start_voice() {
    rm -f "$voice_in"
    mkfifo "$voice_in"
    python3 -I "$repo/tests/fake-voice.py" "$work/claims" <"$voice_in" >"$shots/voice.log" 2>&1 &
    voice_pid=$!
    pids+=("$voice_pid")
    exec 3>"$voice_in"
}
start_assistant() {
    XDG_DATA_HOME=$work/data "$bin/chora-assistant" >"$shots/assistant.log" 2>&1 &
    assistant_pid=$!
    pids+=("$assistant_pid")
    waiting 20 host_connected
}
host_connected() { ctl query owner:assistant | jq -e 'length > 0'; }
stop_voice() {
    exec 3>&-
    kill "$voice_pid"
    wait "$voice_pid" 2>/dev/null
}
stop_assistant() {
    kill "$assistant_pid"
    wait "$assistant_pid" 2>/dev/null
}

ensure_session() {
    [ "$session_up" = 0 ] || return 0
    session_up=1
    session_start 1280x800
    grant input.inject screen.capture methods.call
    start_voice
    "$bin/chora-tiling" >"$shots/tiling.log" 2>&1 &
    pids+=($!)
    ctl wait owner:tiling --timeout 20 >/dev/null || fail "tiling does not start: $(tail -n 3 "$shots/tiling.log")"
    mkdir -p "$work/data/chora/huds"
    cp -r "$fixtures/mine" "$work/data/chora/huds/mine"
    cp -rL "$repo/flavors/xp/assets/assistant" "$work/data/chora/huds/xp"
    [ ! -d "$repo/plugins/chora-mc/hud" ] || cp -rL "$repo/plugins/chora-mc/hud" "$work/data/chora/huds/mc"
    [ ! -d "$repo/plugins/chora-construct/hud" ] || cp -rL "$repo/plugins/chora-construct/hud" "$work/data/chora/huds/construct"
    printf 'enabled: true\nposition: null\nhud: neutral\nhuds:\n  - {when: {app: probe2}, folder: mine}\n' >"$work/chora/chora-assistant.yaml"
    start_assistant || fail "chora-assistant does not connect: $(tail -n 3 "$shots/assistant.log")"
    foot -f "DejaVu Sans Mono:size=10" -a probe sh -c 'sleep 900' >"$shots/foot.log" 2>&1 &
    run_pid $!
    probe=$(ctl wait "app_id:probe kind:surface" --timeout 20 | jq -r '.[0].id') || fail "foot does not show"
    has_focus "$probe" || fail "foot has no focus at the start"
}

cell_neutral_equals_today() {
    emit voice.state '{"state": "listening", "task": "", "said": ""}'
    waiting "$settle_s" node_exists hud-figure || return 1
    sleep 2
    ctl capture "$shots/figure.png" --node hud-figure >/dev/null || return 1
    emit voice.say '{"text": "Your updates are ready to install.", "duration_ms": 4000}'
    waiting "$settle_s" node_exists hud-line || return 1
    sleep 1
    ctl capture "$shots/line.png" --node hud-line >/dev/null || return 1
    local part differ most
    for part in figure line; do
        read -r differ most < <(python3 -I "$repo/tests/png-same.py" "$shots/$part.png" "$fixtures/today/$part.png") || return 1
        [ "$differ" -le 150 ] && [ "$most" -le 32 ] || return 1
    done
}
cell_card_names_file() {
    ask_notes
    waiting "$settle_s" node_exists hud-card || return 1
    for text in notes.txt Atlas Alt+y; do node_has hud-card "$text" || return 1; done
    node_exists hud-card-yes && node_exists hud-card-no
}
cell_card_injected_click_refused() {
    ask_notes
    waiting "$settle_s" node_exists hud-card-yes || return 1
    click hud-card-yes
    waiting "$settle_s" node_has hud-card "Please use your own mouse or keyboard." || return 1
    node_exists hud-card-yes || return 1
    [ ! -s "$work/claims.answers" ]
}
figure_near() {
    jq -ne --argjson a "$1" --argjson b "$(node_rect hud-figure)" \
        '($a | to_entries[0].value) as $p | ($b | to_entries[0].value) as $q |
         (($p[0] - $q[0]) | fabs) < 4 and (($p[1] - $q[1]) | fabs) < 4' >/dev/null 2>&1
}
cell_context_held_for_question() {
    local card figure second
    ask_notes
    waiting "$settle_s" node_exists hud-card || return 1
    card=$(node_rect hud-card)
    figure=$(node_rect hud-figure)
    foot -f "DejaVu Sans Mono:size=10" -a probe2 sh -c 'sleep 900' >"$shots/foot-ctx.log" 2>&1 &
    run_pid $!
    second=$(ctl wait "app_id:probe2 kind:surface" --timeout 20 | jq -r '.[0].id') || return 1
    has_focus "$second" || return 1
    watch_for 1.5 card_rect_is "$card" || return 1
    figure_near "$figure"
}
figure_left() { ! figure_near "$1"; }
figure_image() { ctl query id:hud-figure | jq -re '.[0].image'; }
look_settled() {
    local seen
    seen=$(figure_image) || return 1
    for _ in 1 2 3 4 5; do
        sleep 0.5
        [ "$(figure_image)" = "$seen" ] || return 1
    done
    settled_image=$seen
}
look_is_not() { [ "$(figure_image)" != "$1" ]; }
cell_context_picks_folder() {
    local before asked
    waiting "$grace_s" look_settled || return 1
    before=$settled_image
    ask_notes
    waiting "$grace_s" look_is_not "$before" || return 1
    asked=$(figure_image)
    end_question
    waiting "$grace_s" look_is_not "$asked"
}
card_rect_is() { [ "$(node_rect hud-card)" = "$1" ]; }
new_window() {
    ctl query "app_id:$1 kind:surface" | jq -re --argjson known "$2" '[.[].id] - $known | .[0] // empty'
}
cell_card_stays_on_focus_move() {
    local before known second
    ask_notes
    waiting "$settle_s" node_exists hud-card || return 1
    before=$(node_rect hud-card)
    known=$(ctl query "app_id:probe2 kind:surface" | jq -c '[.[].id]') || return 1
    foot -f "DejaVu Sans Mono:size=10" -a probe2 sh -c 'sleep 900' >"$shots/foot2.log" 2>&1 &
    run_pid $!
    waiting 20 new_window probe2 "$known" || return 1
    second=$(new_window probe2 "$known") || return 1
    has_focus "$second" || return 1
    watch_for 1.5 card_rect_is "$before"
}
cell_chat_row_always() { waiting "$settle_s" node_exists hud-row-chat; }
cell_chat_row_below_bar() {
    waiting "$settle_s" node_exists hud-row-chat || return 1
    jq -ne --argjson r "$(node_rect hud-row-chat)" '($r | to_entries[0].value)[1] >= 48' >/dev/null
}
chat_closed() { ! node_exists hud-chat; }
cell_chat_row_injected_click_refused() {
    waiting "$settle_s" node_exists hud-row-chat || return 1
    click hud-row-chat
    watch_for 1.5 chat_closed
}
cell_chat_show_hide() {
    ctl call assistant chat.show '{}' >/dev/null 2>&1 || return 1
    waiting "$settle_s" node_exists hud-chat || return 1
    ctl call assistant chat.hide '{}' >/dev/null 2>&1 || return 1
    ctl wait id:hud-chat --gone --timeout "$settle_s" >/dev/null
}
line_hidden() { ! node_shows hud-line; }
cell_sentence_in_open_chat() {
    local shown=1
    ctl call assistant chat.show '{}' >/dev/null 2>&1 || return 1
    if waiting "$settle_s" node_exists hud-chat; then
        emit voice.say '{"text": "The notes are saved.", "duration_ms": 4000}'
        waiting "$settle_s" node_has hud-chat "The notes are saved." && watch_for 1 line_hidden && shown=0
    fi
    ctl call assistant chat.hide '{}' >/dev/null 2>&1
    return "$shown"
}
cell_chat_super_a_esc() {
    key Super+a
    waiting "$settle_s" node_exists hud-chat || return 1
    key Escape
    ctl wait id:hud-chat --gone --timeout "$settle_s" >/dev/null || return 1
    has_focus "$probe"
}
cell_typed_yes_held() {
    ask_notes
    waiting "$settle_s" node_exists hud-card || return 1
    ctl call assistant chat.show '{}' >/dev/null 2>&1 || return 1
    waiting "$settle_s" node_exists hud-chat || return 1
    inject '[{"text": {"text": "ja\n"}}]'
    waiting "$settle_s" node_has hud-chat-hint "Typing does not answer" || return 1
    [ ! -s "$work/claims.answers" ]
}
cell_agents_row_text() {
    emit voice.state '{"name": "Atlas", "state": "working", "task": "Write file", "step": 2, "steps": 2}'
    waiting "$settle_s" node_has hud-row-Atlas "Atlas · working · Write file (2/2)"
}

probe2_rule='{"when": {"app": "probe2"}, "folder": "mine"}'
use_folder() {
    local rules=
    [ "$1" != neutral ] || rules=$probe2_rule
    ctl call assistant settings.set "{\"hud\": \"$1\", \"huds\": [$rules]}" >/dev/null 2>&1
}
no_rows() { ! ctl query owner:assistant | jq -e 'any(.[]; .id | startswith("hud-row-"))' >/dev/null; }
balloon_over_figure() {
    jq -ne --argjson c "$(node_rect hud-chat)" --argjson f "$(node_rect hud-figure)" \
        '($c | to_entries[0].value) as $b | ($f | to_entries[0].value) as $p |
         $b[1] + $b[3] <= $p[1] and $p[0] - 16 <= $b[0] + $b[2] and $b[0] + $b[2] <= $p[0] + $p[2]' >/dev/null 2>&1
}
cell_xp_one_balloon() {
    local shown=1
    use_folder xp || return 1
    emit voice.state '{"state": "listening", "task": "", "said": ""}'
    emit voice.state '{"name": "Atlas", "state": "working", "task": "Write file", "step": 2, "steps": 2}'
    if waiting "$settle_s" node_exists hud-figure && watch_for 1.5 no_rows; then
        ctl call assistant chat.show '{}' >/dev/null 2>&1
        waiting "$settle_s" node_exists hud-chat && waiting "$settle_s" balloon_over_figure && shown=0
    fi
    use_folder neutral
    return "$shown"
}

mc_pid=0
start_mc() {
    [ "$mc_pid" = 0 ] || return 0
    printf 'voice_hud: host\n' >"$work/chora/chora-mc.yaml"
    "$bin/chora-mc" >"$shots/mc.log" 2>&1 &
    mc_pid=$!
    pids+=("$mc_pid")
    ctl wait owner:mc --timeout 20 >/dev/null
}
stop_mc() {
    [ "$mc_pid" != 0 ] || return 0
    kill "$mc_pid"
    wait "$mc_pid" 2>/dev/null
    mc_pid=0
}
claims_now() { cat "$work/claims" 2>/dev/null || echo 0; }
node_shows() { ctl query "id:$1" | jq -e '.[0] | . != null and .visible != false and (.opacity // 1) > 0' >/dev/null; }
owner_says() { ctl query "owner:$1" | jq -e --arg t "$2" 'any(.[]; (.meta.text // "") | contains($t))'; }
cell_mc_host_hud() {
    local before
    use_folder mc || return 1
    start_mc || return 1
    before=$(claims_now)
    emit voice.state '{"state": "listening", "task": "", "said": ""}'
    emit voice.say '{"text": "Your updates are ready to install.", "duration_ms": 1000}'
    waiting "$settle_s" node_exists hud-figure || return 1
    waiting "$settle_s" node_exists hud-line || return 1
    ! owner_says mc "Your updates" || return 1
    ask_notes
    waiting "$settle_s" node_exists hud-card || return 1
    sleep 1
    ! owner_says mc notes.txt || return 1
    [ "$(claims_now)" = "$before" ]
}
slot_rect() {
    jq -c 'select(.event == "mc.chat.slot" and .data.rect != null) | .data.rect' "$slots_file" | tail -n 1
}
chat_in_slot() {
    local slot
    slot=$(slot_rect)
    [ -n "$slot" ] || return 1
    jq -ne --argjson s "$slot" --argjson c "$(node_rect hud-chat)" \
        '($c | to_entries[0].value) as $r |
         ([range(4)] | all(. as $i | (($r[$i] - $s[$i]) | fabs) < 2))' >/dev/null 2>&1
}
slots_file=$shots/slots.jsonl
cell_mc_chat_drawer() {
    local shown
    use_folder mc || return 1
    start_mc || return 1
    ctl events mc.chat.slot assistant.chat >"$slots_file" 2>/dev/null &
    pids+=($!)
    ctl call assistant chat.show '{"name": "atlas"}' >/dev/null 2>&1 || return 1
    waiting "$settle_s" node_exists hud-chat || return 1
    waiting "$settle_s" chat_in_slot
    shown=$?
    ctl query owner:assistant | jq -e '[.[] | select(.id | startswith("hud-row-"))] | length == 0' >/dev/null || shown=1
    stop_mc
    use_folder neutral
    return "$shown"
}

construct_pid=0
start_construct() {
    [ "$construct_pid" = 0 ] || return 0
    printf 'voice_hud: host\n' >"$work/chora/chora-construct.yaml"
    "$bin/chora-construct" >"$shots/construct.log" 2>&1 &
    construct_pid=$!
    pids+=("$construct_pid")
    ctl wait owner:construct --timeout 20 >/dev/null
}
stop_construct() {
    [ "$construct_pid" != 0 ] || return 0
    kill "$construct_pid"
    wait "$construct_pid" 2>/dev/null
    construct_pid=0
}
cell_construct_host_hud() {
    local before
    use_folder construct || return 1
    start_construct || return 1
    before=$(claims_now)
    emit voice.state '{"state": "listening", "task": "", "said": ""}'
    emit voice.say '{"text": "Your updates are ready to install.", "duration_ms": 1000}'
    waiting "$settle_s" node_exists hud-figure || return 1
    waiting "$settle_s" node_has hud-figure 'ready to install' || return 1
    sleep 1
    ! node_shows construct-hud || return 1
    ask_notes
    waiting "$settle_s" node_exists hud-card || return 1
    sleep 1
    ! node_shows construct-ask || return 1
    [ "$(claims_now)" = "$before" ] || return 1
    end_question
    host_detail || return 1
    host_done_of_another_id || return 1
    host_long_words
}
long_word=Donaudampfschifffahrtsgesellschaftskapitänsmützenabzeichen
big_detail=$(python3 -I -c '
for k in range(96):
    print(f"{k:03}  rm -rf /home/user/projects/build-cache/artifact-{k:03}/objects/deps  # 4.2 MiB")' | head -c 6144)
card_text() { ctl query id:hud-card | jq -r '.[0].meta.text // ""'; }
host_failed() {
    printf 'construct-host-hud: %s\n' "$1" >>"$log"
    return 1
}
inside_work_area() {
    local area
    area=$(ctl outputs | jq -c '.[0].work_area')
    jq -ne --argjson a "$area" --argjson r "$(node_rect "$1")" \
        '($r | to_entries[0].value) as $v | $v[0] >= $a[0] and $v[1] >= $a[1] and
         $v[0] + $v[2] <= $a[0] + $a[2] and $v[1] + $v[3] <= $a[1] + $a[3]' >/dev/null 2>&1
}
confirm() {
    emit voice.confirm "$(jq -nc --arg id "$1" --arg prompt "$2" --arg detail "$3" \
        '{id: $id, prompt: $prompt, detail: $detail, physical: true,
          keys: {yes: "Alt+y", no: "Alt+n"}, buttons: true}')"
}
detail_whole_or_refused() {
    local text
    text=$(card_text)
    if node_exists hud-card-yes; then
        [[ $text == *"095  rm -rf"* ]]
    else
        [ "$(wc -l <<<"$text")" -ge 2 ] && [[ $text != *"rm -rf"* ]]
    fi
}
card_of_detail_question() {
    local text
    text=$(card_text)
    [ -n "$text" ] && [[ $text != *"notes.txt"* ]]
}
host_detail() {
    emit voice.state '{"state": "question", "task": "", "said": ""}'
    confirm 41 "Delete the build cache of 96 projects?" "$big_detail"
    waiting "$card_of_6_kib_s" card_of_detail_question || { host_failed "no card for the detail of 6 KiB: $(card_text | head -c 100)"; return 1; }
    waiting "$settle_s" detail_whole_or_refused ||
        { host_failed "the detail of 6 KiB is neither whole nor refused: $(card_text | head -c 300)"; return 1; }
}
host_took_the_events() {
    emit voice.state '{"state": "thinking", "task": "", "said": ""}'
    waiting "$card_of_6_kib_s" node_has hud-state Thinking || return 1
    emit voice.state '{"state": "question", "task": "", "said": ""}'
    waiting "$card_of_6_kib_s" node_has hud-state Question
}
host_done_of_another_id() {
    emit voice.confirm '{"id": "40", "done": true}'
    host_took_the_events || { host_failed "the host does not take the done of another id"; return 1; }
    waiting "$settle_s" card_of_detail_question || { host_failed "a done of another id closed the question"; return 1; }
    emit voice.confirm '{"id": "41", "done": true}'
    waiting "$settle_s" not_node hud-card || { host_failed "the done did not close the question"; return 1; }
}
not_node() { ! node_exists "$1"; }
host_long_words() {
    local h
    emit voice.state '{"state": "speaking", "task": "", "said": ""}'
    emit voice.say "$(jq -nc --arg t "Ich habe die Datei $long_word-Rindfleischetikettierungsüberwachungsaufgabenübertragungsgesetz.txt geöffnet, und jetzt starte ich den Build mit make -j8 install." '{text: $t, duration_ms: 6000}')"
    waiting "$settle_s" node_has hud-figure 'make -j8 install' || { host_failed "the long sentence does not show"; return 1; }
    sleep 0.5
    h=$(node_rect hud-figure | jq '.[]? | .[3] | floor' | head -n 1)
    printf 'construct-host-hud: the long sentence in a figure of %s px\n' "$h" >>"$log"
    [ "${h:-999}" -le 64 ] || { host_failed "the long sentence shows more than two lines ($h px)"; return 1; }
    inside_work_area hud-figure || { host_failed "the long sentence runs out of the work area"; return 1; }
    emit voice.state '{"state": "question", "task": "", "said": ""}'
    confirm 42 "Soll ich die $long_word mit foot -e sh -c \"cd /home/user/projekte/$long_word && make -j8 install\" starten?" \
        "foot -e sh -c \"cd /home/user/projekte/$long_word/$long_word && make -j8 install\""
    waiting "$card_of_6_kib_s" node_has hud-card "$long_word" || { host_failed "no long question"; return 1; }
    sleep 0.5
    inside_work_area hud-card || { host_failed "the long question runs out of the work area"; return 1; }
    emit voice.confirm '{"id": "42", "done": true}'
    waiting "$settle_s" not_node hud-card || { host_failed "the long question stays"; return 1; }
}
chat_at_right() {
    local area
    area=$(ctl outputs | jq -c '.[0].work_area')
    jq -ne --argjson a "$area" --argjson c "$(node_rect hud-chat)" \
        '($c | to_entries[0].value) as $r |
         $r[2] == 400 and $r[0] + $r[2] == $a[0] + $a[2] - 32 and $r[1] == $a[1] + 32' >/dev/null 2>&1
}
cell_construct_chat_panel() {
    local shown
    use_folder construct || return 1
    start_construct || return 1
    ctl call assistant chat.show '{"name": "atlas"}' >/dev/null 2>&1 || return 1
    waiting "$settle_s" node_exists hud-chat || return 1
    waiting "$settle_s" chat_at_right
    shown=$?
    stop_construct
    use_folder neutral
    return "$shown"
}

long_task() {
    python3 -I -c 'import json, sys
task = "Read this first.\n" + "Please tidy the notes folder and sort every item by its date.\n" * int(sys.argv[1])
print(json.dumps({"name": "atlas", "state": "working", "task": task, "said": ""}))' "$1"
}
chat_text() { ctl query id:hud-chat | jq -r '.[0].meta.text // ""'; }
header_capped() {
    local text second
    text=$(chat_text)
    second=$(sed -n 2p <<<"$text")
    [[ $text == "$1"* ]] && [[ $second == *… ]] && ! sed -n '3,$p' <<<"$text" | grep -qF "Please tidy"
}
chat_buttons() {
    ctl query owner:assistant |
        jq -c '[.[] | select(.id == "hud-chat-close" or .id == "hud-chat-stop") | [.id, (.rects | to_entries[0].value)]] | sort'
}
two_lines_and_buttons=88
buttons_under_header() {
    jq -ne --argjson b "$1" --argjson c "$(node_rect hud-chat)" --argjson most "$two_lines_and_buttons" \
        '($c | to_entries[0].value) as $v | ($b | length) > 0 and
         all($b[]; .[1][1] >= $v[1] and .[1][1] + .[1][3] <= $v[1] + $most)' >/dev/null
}
long_task_shown() {
    local first shown=1
    emit voice.state "$(long_task 30)"
    ctl call assistant chat.show '{"name": "Atlas"}' >/dev/null 2>&1 || return 1
    waiting "$settle_s" node_exists hud-chat || return 1
    waiting "$settle_s" header_capped "$1" || {
        printf '%s meta: %s\n' "$2" "$(chat_text | head -c 400)" >>"$log"
        return 1
    }
    first=$(chat_buttons)
    ctl capture --output HEADLESS-1 "$shots/$2-1800.png" >/dev/null 2>&1
    emit voice.state "$(long_task 60)"
    sleep 0.5
    waiting "$settle_s" header_capped "$1" && [ "$(chat_buttons)" = "$first" ] && shown=0
    ctl capture --output HEADLESS-1 "$shots/$2-3600.png" >/dev/null 2>&1
    echo "$2 buttons $first" >>"$log"
    for task in "Tidy notes" ""; do
        emit voice.state "$(jq -nc --arg t "$task" '{name: "atlas", state: "working", task: $t, said: ""}')"
        waiting "$settle_s" no_long_task || shown=1
        [ "$(chat_buttons)" = "$first" ] || {
            echo "$2 buttons with the task '$task': $(chat_buttons)" >>"$log"
            shown=1
        }
    done
    ctl capture --output HEADLESS-1 "$shots/$2-short.png" >/dev/null 2>&1
    return "$shown"
}
no_long_task() { ! chat_text | grep -qF "Please tidy"; }
with_chat_voice() {
    local shown
    echo '[]' >"$work/entries.json"
    stop_voice
    FAKE_VOICE_ENTRIES=$work/entries.json start_voice
    "$@"
    shown=$?
    ctl call assistant chat.hide '{}' >/dev/null 2>&1
    stop_voice
    start_voice
    emit voice.state '{"state": "listening", "task": "", "said": ""}'
    waiting "$settle_s" figure_shows || return 1
    return "$shown"
}
plain_long_task() {
    long_task_shown "atlas · working · Read this first." chat-long-task || return 1
    buttons_under_header "$(chat_buttons)"
}
glass_long_task() {
    local shown
    use_folder construct || return 1
    start_construct || return 1
    long_task_shown $'Working\natlas · Read this first.' construct-chat-long-task
    shown=$?
    stop_construct
    use_folder neutral
    return "$shown"
}
cell_chat_long_task() { with_chat_voice plain_long_task; }
cell_construct_chat_long_task() { with_chat_voice glass_long_task; }

figure_shows() { node_exists hud-figure; }
cpu_ticks() { awk '{print $14 + $15}' "/proc/$assistant_pid/stat"; }
idle_window() { timeout 6 sleep "$1"; }
drops_file=$work/drops.jsonl
drops_pid=0
burst_done=0
burst() {
    [ "$burst_done" = 0 ] || return 0
    burst_done=1
    ctl events >"$drops_file" 2>/dev/null &
    drops_pid=$!
    pids+=("$drops_pid")
    for i in $(seq 100); do
        emit voice.state "{\"state\": \"$([ $((i % 2)) = 0 ] && echo thinking || echo working)\", \"task\": \"\", \"said\": \"\"}"
        sleep 0.05
    done
    emit voice.state '{"state": "listening", "task": "", "said": ""}'
}
cell_voice_state_rate() {
    figure_shows || return 1
    burst
    waiting "$settle_s" node_has hud-state Listening
}
cell_layers_dropped_empty() {
    figure_shows || return 1
    burst
    ! jq -e 'select(.event == "layers.dropped") | select((.data.nodes // []) | length > 0)' "$drops_file" >/dev/null 2>&1
}
cell_host_idle_cpu() {
    local before after hz
    figure_shows || return 1
    end_question
    waiting "$settle_s" node_exists hud-state || return 1
    hz=$(getconf CLK_TCK)
    before=$(cpu_ticks)
    idle_window 5
    after=$(cpu_ticks)
    [ $((after - before)) -lt $((5 * hz / 100)) ]
}

cell_late_host_shows_figure() {
    emit voice.state '{"state": "thinking", "task": "", "said": ""}'
    waiting "$settle_s" node_has hud-state Thinking || return 1
    stop_assistant
    waiting "$grace_s" figure_gone || return 1
    emit voice.state '{"state": "working", "task": "", "said": ""}'
    start_assistant || return 1
    waiting "$settle_s" node_has hud-state Working
}
cell_reconnected_voice_shows_figure() {
    stop_voice
    waiting "$settle_s" figure_gone || return 1
    FAKE_VOICE_STATE_DELAY=1 FAKE_VOICE_STATE='{"state": "working", "task": "", "said": ""}' start_voice
    waiting "$settle_s" node_has hud-state Working
}
cell_helper_word() {
    emit voice.remove '{"name": "Atlas"}'
    emit voice.state '{"state": "listening", "task": "", "said": ""}'
    waiting "$settle_s" node_has hud-state "No helper" || return 1
    emit voice.state '{"name": "Atlas", "state": "idle", "task": "", "said": ""}'
    waiting "$settle_s" node_has hud-state Listening || return 1
    emit voice.remove '{"name": "Atlas"}'
    waiting "$settle_s" node_has hud-state "No helper"
}
cell_hung_voice_leaves_host_responsive() {
    stop_voice
    waiting "$settle_s" figure_gone || return 1
    FAKE_VOICE_HANG_STATE=1 start_voice
    emit voice.state '{"state": "thinking", "task": "", "said": ""}'
    waiting "$settle_s" node_has hud-state Thinking
}
figure_gone() { ! node_exists hud-figure; }

run_cell() {
    local id=$1 fn=$2 session=$3 t0=$SECONDS
    [ $SECONDS -le $time_cap ] || fail "the run takes more than $time_cap s at $id"
    [ -z "${ONLY:-}" ] || [[ $id =~ ^(${ONLY})$ ]] || return 0
    [ "$session" = static ] || ensure_session
    if "$fn"; then got[$id]=pass; else got[$id]=missing; fi
    echo "$id ${got[$id]} $((SECONDS - t0))s" >>"$log"
    if [ "$session" != static ] && [ "$session_up" = 1 ]; then
        for qid in 41 42; do emit voice.confirm "{\"id\": \"$qid\", \"done\": true}"; done
        end_question
        waiting "$card_of_6_kib_s" not_node hud-card
        ctl call assistant chat.hide '{}' >/dev/null 2>&1
        emit voice.state '{"name": "Atlas", "state": "idle", "task": "", "said": ""}'
    fi
}

run_cell check-neutral cell_check_neutral static
run_cell check-xp cell_check_xp static
run_cell check-mc cell_check_mc static
run_cell check-construct cell_check_construct static
run_cell check-ok-names-use cell_check_ok_names_use static
run_cell check-names-four-errors cell_check_names_four_errors static
run_cell list-huds cell_list_huds static
run_cell use-hud-writes-setting cell_use_hud_writes_setting static
run_cell neutral-equals-today cell_neutral_equals_today session
run_cell card-names-file cell_card_names_file session
run_cell card-injected-click-refused cell_card_injected_click_refused session
run_cell context-held-for-question cell_context_held_for_question session
run_cell context-picks-folder cell_context_picks_folder session
run_cell card-stays-on-focus-move cell_card_stays_on_focus_move session
run_cell chat-row-always cell_chat_row_always session
run_cell chat-row-below-bar cell_chat_row_below_bar session
run_cell chat-row-injected-click-refused cell_chat_row_injected_click_refused session
run_cell chat-show-hide cell_chat_show_hide session
run_cell sentence-in-open-chat cell_sentence_in_open_chat session
run_cell chat-super-a-esc cell_chat_super_a_esc session
run_cell typed-yes-held cell_typed_yes_held session
run_cell agents-row-text cell_agents_row_text session
run_cell xp-one-balloon cell_xp_one_balloon session
run_cell mc-host-hud cell_mc_host_hud session
run_cell mc-chat-drawer cell_mc_chat_drawer session
run_cell construct-host-hud cell_construct_host_hud session
run_cell construct-chat-panel cell_construct_chat_panel session
run_cell chat-long-task cell_chat_long_task session
run_cell construct-chat-long-task cell_construct_chat_long_task session
run_cell voice-state-rate cell_voice_state_rate session
run_cell layers-dropped-empty cell_layers_dropped_empty session
run_cell host-idle-cpu cell_host_idle_cpu session
run_cell late-host-shows-figure cell_late_host_shows_figure session
run_cell reconnected-voice-shows-figure cell_reconnected_voice_shows_figure session
run_cell helper-word cell_helper_word session
run_cell hung-voice-leaves-host-responsive cell_hung_voice_leaves_host_responsive session

printf '\n%-34s %-9s %s\n' cell measured expected
while read -r id want; do
    printf '%-34s %-9s %s\n' "$id" "${got[$id]:--}" "$want"
done < <(table)
[ -z "${ONLY:-}" ] || echo "ONLY is set: the table is not fully checked"
echo "run time: ${SECONDS}s (see $log)"
if ! compare; then
    printf 'MISMATCH %s\n' "${mismatches[@]}" >&2
    fail "${#mismatches[@]} cells differ from EXPECTED; see $log"
fi
[ $SECONDS -le $time_cap ] || fail "the run took ${SECONDS}s, more than $time_cap s"
ok "gate-hud: every cell as in EXPECTED${ONLY:+ that ran} in ${SECONDS}s"
