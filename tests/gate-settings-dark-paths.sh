#!/bin/bash
# The user paths to dark mode (beat 6 of design/demo-playbook.md), on top of
# the setting that tests/gate-settings-dark.sh proves. One cell per path:
#
#   voice    the real chora-voice with the fakes of tests/battle/w16-fakes.py
#            in a construct session. The person says "switch to dark mode";
#            the fake LLM calls the tool set_setting; the agent asks "Shall I
#            change the setting appearance.dark to true?" and the person says
#            yes; the setting is true and construct shows its dark sky. The
#            same for "switch to light mode" (false).
#   mouse    a hand that never touches a key (the click path of act.py and
#            node clicks) reaches the toggle in every look: the launcher of
#            construct, mc and tiling lists "Dark theme" and "Light theme"
#            (flavors/shared/applications), and a click on the row sets
#            appearance.dark; in xp it is Start, Control Panel, Display,
#            Appearance, Effects and its check box "Use dark mode for the
#            helper and the apps".
#   xp-hud   xp has no dark theme (XP had none) and emits no look.theme: with
#            appearance.dark true the taskbar stays Luna, pixel for pixel,
#            and the helper balloon of the assistant (with its question card)
#            turns dark, a flat dark palette, on the event setting.changed
#            alone; false turns it light again.
#
# The persona session of a launcher cell is a job of the gate, so that
# gate_cleanup ends it when the cell fails; each click on a door waits until
# the door is drawn (not black in the capture), then until
# fuzzel, the launcher, runs in that session, and the click on a row until the
# row is drawn: the rows are the ones that the launcher gave fuzzel (the
# stand-in of tests/persona/session.sh keeps them), the place of the first row
# and the height of one is the selected band in the capture, so no row is
# a fixed y; the next click waits until the launcher is gone. A cell that
# fails ends the step red (tests/gate-settings-dark-paths-selftest.sh).
#
# Usage: tests/gate-settings-dark-paths.sh [CELL...]   BIN: directory with the binaries
#   CELL   voice, mouse-xp, mouse-construct, mouse-mc, mouse-tiling or xp-hud (default: all)
#   SHOTS  a directory that keeps the captures
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-construct chora-tiling chora-mc chora-xp chora-assistant chora-voice chora-probe
need jq
need python3
export PATH=$bin:$PATH
unset DBUS_SESSION_BUS_ADDRESS
cells=("$@")
[ ${#cells[@]} -gt 0 ] || cells=(voice mouse-xp mouse-construct mouse-mc mouse-tiling xp-hud)

stop() {
    local p
    ctl quit >/dev/null 2>&1
    for p in "${pids[@]}"; do
        kill "$p" 2>/dev/null
        wait "$p" 2>/dev/null
    done
    pids=()
}
shot() {
    local file=$shots/settings-dark-paths-$1.png
    settle
    ctl capture --output HEADLESS-1 "$file" >/dev/null || fail "the capture $1"
    echo "$file"
}
luma() {
    local r g b
    read -r r g b _ < <(pixel "$@")
    echo $(((r * 299 + g * 587 + b * 114) / 1000))
}
shade() {
    if [ "$(luma "$@")" -lt 90 ]; then echo dark; else echo light; fi
}
dark_is() { [ "$(ctl get appearance.dark 2>/dev/null)" = "$1" ]; }
centre() {
    ctl query "id:$1" | jq -r '.[0].rects | to_entries[0].value | "\((.[0] + .[2] / 2) | floor) \((.[1] + .[3] / 2) | floor)"'
}
click_at() { echo "[{\"pointer_move\": {\"position\": [$1, $2]}}, {\"click\": {}}]" | ctl inject - >/dev/null; }
click_node() {
    local c
    until_ok "[ -n \"\$(ctl query 'id:$1' | jq -r '.[0].id // empty')\" ]" 40 || fail "no node $1"
    c=$(centre "$1")
    click_at "${c% *}" "${c#* }"
}
xp_item() {
    local n t
    for n in $(seq 0 40); do
        t=$(ctl query "id:xp-item-$n" | jq -r '.[0].meta.text // empty')
        [ "$t" = "$1" ] && { echo "xp-item-$n"; return; }
    done
}

cell_voice() {
    temp_config
    local work=$XDG_CONFIG_HOME/voice-work
    mkdir -p "$work" "$XDG_CONFIG_HOME/chora"
    session_start 1280x800 -- "$bin/chora-construct"
    grant screen.capture
    settle
    python3 -I - "$repo/services/voice/tests/data/corpus/hallo-chora/mic.wav" "$work/speech.pcm" <<'EOF'
import sys, wave
with wave.open(sys.argv[1]) as w, open(sys.argv[2], "wb") as out:
    out.write(w.readframes(w.getnframes()))
EOF
    : >"$work/mic.cmd"
    local fakes=$repo/tests/battle/w16-fakes.py
    python3 -I "$fakes" servers "$work" >"$work/fakes.log" 2>&1 &
    pids+=($!)
    until_ok "[ -s '$work/ports' ]" 50 || fail "the fakes write no ports"
    local asr tts llm
    asr=$(jq -r .asr "$work/ports")
    tts=$(jq -r .tts "$work/ports")
    llm=$(jq -r .llm "$work/ports")
    cat >"$XDG_CONFIG_HOME/chora/chora-voice.yaml" <<EOF
asr_url: ws://127.0.0.1:$asr
tts_url: ws://127.0.0.1:$tts
llm_url: http://127.0.0.1:$llm/v1
capture_cmd: [python3, -I, $fakes, mic, $work]
playback_cmd: [python3, -I, $fakes, play, $work]
playback_buffer_ms: 200
earcons: false
EOF
    ctl grant voice-mcp methods.call methods.privileged >/dev/null 2>&1 || "$bin/choractl" grant voice-mcp methods.call methods.privileged >/dev/null || fail "grant voice-mcp"
    RUST_LOG="chora_voice=debug,info,tract_linalg=warn,rmcp=warn" "$bin/chora-voice" >"$work/voice.log" 2>&1 &
    pids+=($!)
    until_ok "ctl call voice state >/dev/null 2>&1" 150 || fail "voice does not answer: $(tail -n 3 "$work/voice.log")"
    until_ok "grep -q Ready '$work/tts.log' 2>/dev/null" 150
    until_ok "grep -q '\"ev\": \"eof\"' '$work/play.log' 2>/dev/null" 50
    push() { curl -s -X POST --data-binary "$2" "http://127.0.0.1:$llm/$1" >/dev/null; }
    say() { push _asr "{\"text\": \"$1\"}"; echo speech >>"$work/mic.cmd"; }
    local words value l0
    for words in "switch to dark mode:true:dark" "switch to light mode:false:light"; do
        value=$(cut -d: -f2 <<<"$words")
        l0=$(wc -l <"$work/voice.log")
        push _llm "{\"tool\": \"set_setting\", \"args\": {\"key\": \"appearance.dark\", \"value\": $value}}"
        push _llm '{"text": "Done."}'
        say "$(cut -d: -f1 <<<"$words")"
        until_ok "grep -q 'Shall I change the setting appearance.dark to $value' '$work/tts.log'" 100 ||
            fail "voice: no question before the change to $value: $(tail -n 3 "$work/tts.log" 2>&1)"
        dark_is "$value" && fail "voice: appearance.dark is $value before the person said yes"
        pace 3
        say "yes"
        until_ok "dark_is $value" 100 || fail "voice: after yes, appearance.dark is $(ctl get appearance.dark 2>&1), want $value"
        until_ok "tail -n +$((l0 + 1)) '$work/voice.log' | grep -q 'llm: stop'" 100 || fail "voice: the turn did not end"
        ok "voice: \"$(cut -d: -f1 <<<"$words")\", the question, yes: appearance.dark $value"
    done
    stop
}

xp_check_dark() {
    click_node "$(xp_item 'Control Panel')"
    click_node xp-menu-row-0-2
    click_node xp-dlg-display-content-c-tab-3
    click_node xp-dlg-display-content-c-effects
    click_node xp-dlg-effects-content-c-dark
    click_node xp-dlg-effects-content-c-ok
}
cell_mouse_xp() {
    temp_config
    shots=${SHOTS:-$XDG_CONFIG_HOME}
    mkdir -p "$shots"
    session_start 1280x800 -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
    grant screen.capture input.inject
    settle
    local luna
    luna=$(pixel "$(shot xp-before)" 640 790)
    click_node "xp-start-HEADLESS-1"
    xp_check_dark
    until_ok "dark_is true" 50 || fail "xp: Start, Control Panel, Display, Appearance, Effects, Dark mode, OK left appearance.dark $(ctl get appearance.dark 2>&1), want true"
    [ "$(pixel "$(shot xp-dark)" 640 790)" = "$luna" ] || fail "xp: the taskbar is not Luna after the toggle"
    click_node "xp-start-HEADLESS-1"
    xp_check_dark
    until_ok "dark_is false" 50 || fail "xp: the second pass of the path left appearance.dark $(ctl get appearance.dark 2>&1), want false"
    ok "xp: Start, Control Panel, Display, Appearance, Effects: the check box sets appearance.dark true and false, Luna stays"
    stop
}

launcher_cell() {
    local look=$1 door_x=$2 door_y=$3 fixed_dark=$4 fixed_light=$5 row_x=${6:-470} dir spid _ row_y before
    dir=$(mktemp -d /tmp/settings-dark-paths.XXXXXX)
    tmp_dirs+=("$dir")
    (
        mkdir -m 700 "$dir/none"
        [ ! -d /usr/share/glib-2.0 ] || ln -s /usr/share/glib-2.0 "$dir/none/glib-2.0"
        export XDG_DATA_DIRS=$dir/none PERSONA_COMPANION_DATA_DIRS=$dir/none
        export XDG_CACHE_HOME=$dir/cache
        PERSONA_DIR=$dir CHORA_BIN=$bin exec "$repo/tests/persona/session.sh" "$look" >"$dir.out" 2>"$dir.err"
    ) &
    spid=$!
    pids+=("$spid")
    trap gate_cleanup EXIT
    until_ok "grep -q '^PERSONA_ENV=' '$dir.out'" 200 || fail "the $look session did not start: $(cat "$dir.err")"
    act() { PERSONA_ENV=$dir/session.env python3 -I "$repo/tests/persona/act.py" "$@"; }
    admin() {
        XDG_CONFIG_HOME=$dir/config CHORA_SOCKET=$(sed -n 's/^CHORA_SOCKET=//p' "$dir/session.env") \
            XDG_RUNTIME_DIR=$(sed -n 's/^XDG_RUNTIME_DIR=//p' "$dir/session.env") "$bin/choractl" "$@"
    }
    launcher_up() {
        XDG_RUNTIME_DIR=$(sed -n 's/^XDG_RUNTIME_DIR=//p' "$dir/session.env") session_pids -x fuzzel >/dev/null
    }
    launcher_rows() { sed 's/\x00.*//' "$dir"/fake/rows.* 2>/dev/null; }
    row_probe() {
        local at top height mid shot first
        row_why="the launcher shows no selected row in the capture"
        shot=$(act look 2>/dev/null | cut -d' ' -f1)
        [ -n "$shot" ] || return 1
        read -r top height < <(pixel --band "$shot" "$row_x") || return 1
        mid=$((top + height / 2))
        [ "$(pixel "$shot" "$row_x" "$mid")" != "$(pixel "$before" "$row_x" "$mid")" ] || {
            row_why="the capture shows no change from the one before the click on the door"
            return 1
        }
        [ -z "$2" ] || {
            row_y=$2
            return 0
        }
        at=$(launcher_rows | grep -nxF -m 1 "$1" | cut -d: -f1)
        [ -n "$at" ] || {
            row_why="the rows of the launcher are: $(launcher_rows | tr '\n' '|')"
            return 1
        }
        row_y=$((top + height * (2 * at - 1) / 2))
        first=$(pixel "$shot" "$row_x" $((top - 3)))
        [ "$(pixel "$shot" "$row_x" "$row_y")" = "$first" ] || {
            row_why="the row is below the rows that the launcher shows"
            return 1
        }
    }
    door_probe() {
        before=$(act look 2>/dev/null | cut -d' ' -f1)
        [ -n "$before" ] && [ "$(pixel "$before" "$door_x" "$door_y")" != "0 0 0 255" ]
    }
    local want name fixed
    for want in "Dark theme:true:$fixed_dark" "Light theme:false:$fixed_light"; do
        name=${want%%:*}
        fixed=${want##*:}
        want=${want%:*}
        until_ok door_probe 120 || fail "$look: the door at $door_x $door_y is not drawn after 60 s: the capture is black there"
        act click "$door_x" "$door_y" >/dev/null || fail "$look: click on the door"
        until_ok launcher_up 120 || fail "$look: the launcher did not start after a click on its door"
        until_ok "row_probe '$name' '$fixed'" 80 || fail "$look: the launcher row $name is not drawn after 40 s: $row_why"
        act click "$row_x" "$row_y" >/dev/null || fail "$look: click on the row"
        until_ok "[ \"\$(admin get appearance.dark 2>/dev/null)\" = '${want#*:}' ]" 60 ||
            fail "$look: a click on the launcher row $name at y $row_y left appearance.dark $(admin get appearance.dark 2>&1), want ${want#*:}"
        until_ok '! launcher_up' 80 || fail "$look: the launcher stays after the click on its row"
    done
    ok "$look: two clicks on the launcher rows Dark theme and Light theme set appearance.dark true and false"
    "$repo/tests/persona/session.sh" --stop "$dir/session.env" >/dev/null 2>&1
    wait "$spid" 2>/dev/null
}
cell_mouse_construct() { launcher_cell construct 96 32 184 196; }
cell_mouse_mc() { launcher_cell mc 575 464 "" ""; }
cell_mouse_tiling() { launcher_cell tiling 35 15 "" ""; }

cell_xp_hud() {
    temp_config
    shots=${SHOTS:-$XDG_CONFIG_HOME}
    mkdir -p "$shots"
    export HOME=$XDG_CONFIG_HOME/home
    mkdir -p "$HOME"
    session_start 1280x800 -- "$bin/chora-xp" --theme "$repo/flavors/xp/theme"
    grant screen.capture
    "$bin/chora-assistant" >"$shots/assistant.log" 2>&1 &
    pids+=($!)
    mkfifo "$shots/voice.in"
    python3 -I "$repo/tests/fake-voice.py" "$shots/claims" <"$shots/voice.in" >"$shots/voice.log" 2>&1 &
    pids+=($!)
    exec 5>"$shots/voice.in"
    until_ok "ctl call assistant state.get >/dev/null 2>&1" 100 || fail "the assistant never linked: $(tail -n 3 "$shots/assistant.log")"
    local luna
    luna=$(pixel "$(shot xp-hud-before)" 640 790)
    ask() {
        echo "voice.confirm {\"id\": \"$1\", \"prompt\": \"Write notes.txt?\", \"physical\": true, \"keys\": {\"yes\": \"Alt+y\", \"no\": \"Alt+n\"}, \"buttons\": true}" >&5
        ctl wait id:hud-card --timeout 10 >/dev/null || fail "no question card"
        local rect x y file
        rect=$(ctl query id:hud-card | jq -r '.[0].rects | to_entries[0].value | "\(.[0] | floor) \(.[1] | floor)"')
        read -r x y <<<"$rect"
        file=$(shot "xp-hud-$1")
        shade "$file" $((x + 12)) $((y + 12))
        echo "voice.confirm {\"id\": \"$1\", \"done\": true}" >&5
        until_ok "[ -z \"\$(ctl query id:hud-card | jq -r '.[0].id // empty')\" ]" 40
    }
    [ "$(ask 71)" = light ] || fail "xp: the card is not light before the setting"
    ctl set appearance.dark true >/dev/null || fail "set true"
    until_ok "[ \"\$(ask 72)\" = dark ]" 80 || fail "xp: the HUD card stays light after appearance.dark true (xp emits no look.theme)"
    [ "$(pixel "$(shot xp-hud-dark)" 640 790)" = "$luna" ] || fail "xp: the taskbar is not Luna while the HUD is dark"
    ctl set appearance.dark false >/dev/null || fail "set false"
    until_ok "[ \"\$(ask 73)\" = light ]" 80 || fail "xp: the HUD card stays dark after appearance.dark false"
    ok "xp: Luna stays, the assistant HUD follows setting.changed (dark and light)"
    exec 5>&-
    stop
}

for cell in "${cells[@]}"; do
    case $cell in
    voice) cell_voice ;;
    mouse-xp) cell_mouse_xp ;;
    mouse-construct) cell_mouse_construct ;;
    mouse-mc) cell_mouse_mc ;;
    mouse-tiling) cell_mouse_tiling ;;
    xp-hud) cell_xp_hud ;;
    *) fail "no cell $cell" ;;
    esac
done
ok "dark mode paths: ${cells[*]}"
