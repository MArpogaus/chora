#!/bin/bash
# sim-long r3 (sl-1 = W9, sl-2 = W11): the RSS of the core after every window
# is closed and a 30 s settle, against its start. The bar (design/rc.md row 9):
# settled RSS at most start + 10 %, and no rise from run to run in one core.
# fresh: W9 and W11, N runs each, a fresh core per run (step 1).
# keep:  one core for the whole series, N rounds of W9 then W11 (step 2);
#        W11 removes the output that it added, so every round ends alike;
#        WFS="w9" (or "w11") runs only those workflows in each round.
# cold:  one core as fresh W9 (tiling alone): marks after the start, one
#        text node, one window, one offscreen layer, then N rounds of W9
#        (mem-settle r2: the cold rise split by component, <id> cold).
# Rows of the marks: $SL3_DIR/settle.csv (see sl3_mark in lib.sh); the run
# logs: $SL3_DIR/<id>.run and <id>.out. Raw data is not in git.
# Run: setsid nohup bash -c 'tests/battle/sl3-runs.sh fresh; tests/battle/sl3-runs.sh keep' >/dev/null 2>&1 </dev/null &
# Clean up with tests/battle/kill-session.sh sl3 w9 w11 (never by process name).
repo=$(cd "$(dirname "$0")/../.." && pwd) || exit 1
cd "$repo" || exit 1
mode=${1:?usage: sl3-runs.sh fresh|keep|cold}
N=${N:-5}
SL3_DIR=${SL3_DIR:-/tmp/sim-long-r3}
mkdir -p "$SL3_DIR"
export SL3_CSV=$SL3_DIR/settle.csv
[ -s "$SL3_CSV" ] || echo "id,workflow,phase,windows,core_rss_kb,core_hwm_kb,core_fds,mc_rss_kb,mc_hwm_kb,tiling_rss_kb,epoch" > "$SL3_CSV"
driver=$SL3_DIR/driver.log
case $mode in
fresh)
  for n in $(seq "$N"); do
    for wf in w9 w11; do
      id=fresh-$wf-$n
      env -u SL3_KEEP SL3_ID="$id" RUN="$SL3_DIR/$id.run" bash "tests/battle/$wf.sh" > "$SL3_DIR/$id.out" 2>&1
      echo "$(date -u +%FT%TZ) $id exit $?" >> "$driver"
    done
  done
  ;;
keep)
  export WF=sl3 RUN=$SL3_DIR/keep-driver.run
  : > "$RUN"
  # shellcheck disable=SC1091 # the library of the battle workflows
  . tests/battle/lib.sh
  config_home
  session_start "1280x800,1280x800+1280+0" sh -c "tests/battle/keep.sh /tmp/bt-sl3-mc.pid $bin/chora-mc --manage-windows & tests/battle/keep.sh /tmp/bt-sl3-tiling.pid $bin/chora-tiling --output HEADLESS-2 & wait" || exit 1
  ready mc scene.list '{}' || echo "sl3-runs: mc silent at start" >> "$driver"
  ready tiling get_layout '{}' || echo "sl3-runs: tiling silent at start" >> "$driver"
  { cat "$hlenv"; echo "HLPID=$HLPID"; echo "CHORA_LOG=$CHORA_LOG"; } > "$SL3_DIR/keep.env"
  export SL3_KEEP=$SL3_DIR/keep.env
  for n in $(seq "$N"); do
    for wf in ${WFS:-w9 w11}; do
      id=keep-$wf-$n
      env SL3_ID="$id" RUN="$SL3_DIR/$id.run" bash "tests/battle/$wf.sh" > "$SL3_DIR/$id.out" 2>&1
      echo "$(date -u +%FT%TZ) $id exit $?" >> "$driver"
    done
    pgrep -P "$HLPID" -x chora >/dev/null || { echo "$(date -u +%FT%TZ) core gone after round $n" >> "$driver"; break; }
  done
  unset SL3_KEEP SL3_CSV
  session_stop
  ;;
cold)
  export WF=sl3 RUN=$SL3_DIR/cold-driver.run SL3_ID=cold
  : > "$RUN"
  # shellcheck disable=SC1091 # the library of the battle workflows
  . tests/battle/lib.sh
  config_home
  session_start "1280x800,1280x800+1280+0" tests/battle/keep.sh /tmp/bt-sl3-tiling.pid "$bin/chora-tiling" || exit 1
  ready tiling get_layout '{}' || echo "sl3-runs: tiling silent at start" >> "$driver"
  { cat "$hlenv"; echo "HLPID=$HLPID"; echo "CHORA_LOG=$CHORA_LOG"; } > "$SL3_DIR/keep.env"
  cold_mark start
  echo '[{"create": {"id": "cold-text", "kind": "text", "parent": "screen:HEADLESS-1", "props": {"text": "cold start 0123456789", "font_size": 32, "color": [1, 1, 1, 1]}}}]' | ctl apply - >> "$RUN" 2>&1
  cold_mark text
  echo '[{"remove": {"id": "cold-text"}}]' | ctl apply - >> "$RUN" 2>&1
  cold_mark text-gone
  open 200 30 30 > /dev/null
  wait_count "app_id:chora-probe kind:surface" 1
  cold_mark window
  ctl call tiling settings.set '{"style": {"opacity": 0.8}}' >> "$RUN" 2>&1
  cold_mark layer
  ctl call tiling settings.set '{"style": {"opacity": 1}}' >> "$RUN" 2>&1
  end_probes
  cold_mark window-gone
  export SL3_KEEP=$SL3_DIR/keep.env
  for n in $(seq "$N"); do
    env SL3_ID="cold-w9-$n" RUN="$SL3_DIR/cold-w9-$n.run" bash tests/battle/w9.sh > "$SL3_DIR/cold-w9-$n.out" 2>&1
    echo "$(date -u +%FT%TZ) cold-w9-$n exit $?" >> "$driver"
  done
  unset SL3_KEEP SL3_CSV
  session_stop
  ;;
*) echo "usage: sl3-runs.sh fresh|keep|cold" >&2; exit 2 ;;
esac
bash tests/battle/kill-session.sh sl3 w9 w11
echo "$(date -u +%FT%TZ) sl3-runs $mode DONE" >> "$driver"
