#!/bin/bash
# chora-mc with a scene of 300 panels: scene.save, scene.show and
# settings.set each answer within half the 10 s that a method call of
# the core waits, on a debug build, and the core drops no late answer.
#
# Measured on 2026-12-26 on a debug build: a save of the scene takes 0.6 s, a
# settings.set that builds all scenes anew 1.4 s. A save took 3.4 s while mc
# worked out the rows of the page for each panel and the core counted the pixels
# of a layer for each command in it. A save and a show have 2500 ms, so that
# neither comes back; settings.set has the 5000 ms.
#
# The bound is not a fixed time (sh-37: a settings.set took 9316 ms in a
# lane that ran cargo beside the gate, 16 s in a train cell, and a baseline
# taken once at the start of the cell was too old when the load rose later).
# Before and after each call the cell times a fixed piece of work (cpu_probe_ms);
# the bound is that time times the slowdown of the slower of the two above the idle noise of the
# best probe of the cell (ratio 2), at least the time, at most 9000 ms. A loaded host slows the probe and
# the call alike; a call that is slow on an idle host still fails. A call that
# the core does not answer in the 10 s that it waits fails by itself, and the
# check at the end fails on a late answer.
#
# Usage: tests/gate-mc-scale.sh   BIN: directory with the binaries
. "$(dirname "$0")/gate-lib.sh"
need_bins chora choractl chora-mc
export PATH=$bin:$PATH
export CHORA_BIN=$bin
unset DBUS_SESSION_BUS_ADDRESS
work=$(mktemp -d "${TMPDIR:-/tmp}/gate-mc-scale.XXXXXX")
tmp_dirs+=("$work")
temp_config
export CHORA_LOG=$work/chora.log
session_start 640x480 -- "$bin/chora-mc" --manage-windows
mc() { ctl call mc "$@" >/dev/null 2>&1; }
for _ in $(seq 75); do
    mc scene.list '{}' && break
    sleep 0.2
done

probe_best=$(cpu_probe_ms)
answers_within() {
    local time=$1 what=$2 started before after worst limit
    shift 2
    before=$(cpu_probe_ms)
    started=$(date +%s%3N)
    mc "$@" || fail "$what fails after $(($(date +%s%3N) - started)) ms (probe before $before ms, after $(cpu_probe_ms) ms, best $probe_best ms; the call has the 10 s of ctl and of the core)"
    took=$(($(date +%s%3N) - started))
    after=$(cpu_probe_ms)
    worst=$((before > after ? before : after))
    probe_best=$((worst < probe_best ? worst : probe_best))
    limit=$(load_scaled_limit "$time" "$worst" "$probe_best")
    [ "$took" -le "$limit" ] || fail "$what takes $took ms, more than $limit ms (probe $worst ms, best $probe_best ms)"
    ok "$what in $took ms (limit $limit ms)"
}

panels=$(python3 -I -c 'import json
print(json.dumps([{"id": "p%d" % i, "cell": [i % 20, i // 20, 1, 1],
    "title": "T%d" % i, "lines": ["%d\tline" % i]} for i in range(300)]))')
answers_within 2500 "scene.save of 300 panels" scene.save \
    "{\"name\": \"many\", \"grid\": [20, 15], \"panels\": $panels}"
mc scene.save '{"name": "day", "grid": [1, 1], "panels": [
    {"id": "a", "cell": [0, 0, 1, 1], "title": "A", "lines": ["one"]}]}'
answers_within 2500 "scene.show of 300 panels" scene.show '{"name": "many"}'
answers_within 5000 "settings.set of the panel size beside 300 panels" settings.set '{"min_panel": [2, 2]}'
answers_within 2500 "scene.show of a small scene after it" scene.show '{"name": "day"}'
answers_within 2500 "scene.show of 300 panels again" scene.show '{"name": "many"}'
answers_within 5000 "settings.set of the write time beside 300 panels" settings.set \
    '{"write": {"duration_ms": 300}}'
late=$(grep -ac "no call .* waits for this connection" "$CHORA_LOG")
[ "$late" = 0 ] || fail "the core dropped $late late answers of chora-mc"
ok "no answer of chora-mc came late"
