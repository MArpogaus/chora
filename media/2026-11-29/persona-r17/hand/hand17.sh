#!/bin/bash
# usage: hand17.sh co80|co81|co81probe N   (fresh compositor per run, no earlier windows, fuzzel cache cleared, PERSONA_CHECK=1)
set -u
repo=/home/user/chora; export ROUND_DIR=/tmp/persona-round-h17
S=/tmp/claude-0/r17/hand; mkdir -p $S
v=$1 n=$2; out=$S/hand-$v${TAG:-}.log; : >"$out"
one() {
  local i=$1 name=hr17-$v-$1 env_file
  rm -rf "$ROUND_DIR/keep/$name"; rm -f "$HOME/.cache/fuzzel"
  env_file=$(bash $repo/tests/persona/round.sh start "$name" construct 1280x800 | sed -n 's/^PERSONA_ENV=//p')
  [[ -n $env_file ]] || { echo "run $i: no session"; return; }
  set -a; . "$env_file"; set +a
  export PERSONA_ENV=$env_file PERSONA_CHECK=1
  act() { python3 -I $repo/tests/persona/act.py "$@" >/dev/null; }
  bar() { choractl query '*' | python3 -c "
import sys,json
d=json.load(sys.stdin); by={x['id']:x for x in d}
def vis(i):
    while i:
        n=by.get(i)
        if not n or n.get('visible') is False: return False
        i=n.get('parent')
    return True
print(' '.join(x['text'] for x in d if x['id'].startswith('construct-hints-') and x.get('kind')=='text' and vis(x['id']) and x.get('rects')))"; }
  # state dump: mode, front, panes, holders, core focus, every surface (owner, output, rect)
  dump() { choractl call construct cube.list '{}' | python3 -c "
import sys,json; d=json.load(sys.stdin); print('mode', d.get('mode'), 'front', d.get('front'), end='')"
    choractl call construct construct.list '{}' | python3 -c "
import sys,json; d=json.load(sys.stdin); print(', panes', [p['name'] for p in d['panes']], end='')"
    for f in construct xp; do echo -n ", $f holder $(choractl state $f 2>/dev/null | python3 -c "import sys,json; print(json.dumps(json.load(sys.stdin).get('focus')))" 2>/dev/null)"; done
    echo -n ", core focus: $(choractl query '*' | python3 -c "import sys,json; print([x['id'] for x in json.load(sys.stdin) if x.get('focused')])")"; echo
    choractl query 'kind:surface' | python3 -c "
import sys,json
for x in json.load(sys.stdin):
    r=x.get('rects') or {}
    print('    surface', x['id'], 'owner', x['owner'], 'visible', x.get('visible'), 'rects', {k:[round(c) for c in v] for k,v in r.items()})"; }
  # windows: id owner output x y w h (any output), LOST when owner none or no rect
  wins() { choractl query 'kind:surface' | python3 -c "
import sys,json
o=[]
for x in json.load(sys.stdin):
    r=x.get('rects') or {}
    if r and x.get('owner'): k=next(iter(r)); o.append('%s:%s:%s:%s' % (x['id'], x['owner'], k, ','.join(str(round(c)) for c in r[k])))
    else: o.append('%s:LOST' % x['id'])
print(' '.join(sorted(o)))"; }
  box() { choractl query "id:$1" | python3 -c "import json,sys; n=json.load(sys.stdin); r=n[0]['rects'].get('HEADLESS-1') if n else None; print(' '.join(str(round(v)) for v in r) if r else '')"; }
  shot() { choractl --name persona capture $S/shots/$v-run$i-$1.png >/dev/null 2>&1; }
  mkdir -p $S/shots
  for _ in $(seq 40); do choractl query '*' | grep -q 'A cube of desktops' && break; sleep 0.5; done
  sleep 3
  res=pass
  case $v in
  co80)
    # Max: Terminal row, Super+C, drag the pane (Terminal face) into the XP face (face 0 at the front)
    act click 640 364; sleep 7; act key Super+c; sleep 8
    sid=$(choractl query 'kind:surface' | python3 -c "import sys,json; w=[x['id'] for x in json.load(sys.stdin) if (x.get('surface') or {}).get('app_id')=='foot']; print(w[-1] if w else '')")
    read -r px py pw ph <<<"$(box construct-pane-$sid)"; read -r fx fy fw fh <<<"$(box construct-cube-face-0)"
    echo "run $i stood back: pane [$px $py $pw $ph] face [$fx $fy $fw $fh]"; dump
    dx=$((fx + fw / 2 - 100)); dy=$((fy + fh / 2 + 80))   # a drop point off the face centre
    [[ -n $px && -n $fx ]] && act drag $((px + pw / 2)) $((py + ph / 2)) $dx $dy; sleep 6
    b=$(bar); echo "run $i dropped at ($dx,$dy): $(wins)"; dump; echo "  bar [$b]"
    [[ $i == 1 ]] && shot dropped
    # landed: xp owns it, whole inside its face (any output rect), or told Put back and acts
    landed=$(wins)
    [[ $b == *"Super Alt 4 Put back"* ]] && told=yes || told=NO; echo "  told Put back: $told"
    case $landed in *:xp:*) own=xp ;; *) own=NOT-xp ;; esac
    act key Super+Alt+4; sleep 6; back=$(wins); echo " after Super+Alt+4 (Put back): $back"; dump; echo "  bar [$(bar)]"
    [[ $i == 1 ]] && shot after-key
    case $back in *:construct:*) bk=pane ;; *) bk=NOT-pane ;; esac
    echo "  landed owner $own, told $told, put back $bk"
    [[ $own == xp && $told == yes && $bk == pane ]] || res=FAIL ;;
  co81)
    # windows on two faces: pane -> face 0 by drag, turn, a program from Programs lands on the face ahead, then every turn key
    act click 640 364; sleep 7; act key Super+c; sleep 8
    sid=$(choractl query 'kind:surface' | python3 -c "import sys,json; w=[x['id'] for x in json.load(sys.stdin) if (x.get('surface') or {}).get('app_id')=='foot']; print(w[-1] if w else '')")
    read -r px py pw ph <<<"$(box construct-pane-$sid)"; read -r fx fy fw fh <<<"$(box construct-cube-face-0)"
    [[ -n $px && -n $fx ]] && act drag $((px + pw / 2)) $((py + ph / 2)) $((fx + fw / 2)) $((fy + fh / 2)); sleep 6
    act key Alt+Escape; sleep 4
    act key Ctrl+Alt+Right; sleep 4
    act click 154 51; sleep 3; act click 550 294; sleep 8   # Programs, Foot: lands on the face ahead
    echo "run $i two faces: $(wins)"; dump; echo "  bar [$(bar)]"
    [[ $i == 1 ]] && shot twofaces
    nwin=$(choractl query 'kind:surface' | python3 -c "import sys,json; print(len(json.load(sys.stdin)))")
    owners=$(wins | tr ' ' '\n' | awk -F: '{print $2}' | sort -u | tr '\n' ' ')
    echo "  windows $nwin, owners: $owners"
    if [[ ${STOOD:-0} == 1 ]]; then act key Alt+Escape; sleep 5; echo " stood back (Alt+Escape): $(wins)"; dump; echo "  bar [$(bar)]"; fi
    for key in Ctrl+Alt+Left Ctrl+Alt+Left Ctrl+Alt+Right Ctrl+Alt+Right Ctrl+Alt+Left; do
      before=$(wins); act key $key; sleep 4; after=$(wins); sleep 3; later=$(wins)
      lost=no; [[ $after == *LOST* || $later == *LOST* ]] && lost=YES
      cnt=$(echo "$later" | wc -w); [[ $cnt -eq $nwin ]] || lost=YES
      echo " $key: before [$before] after [$after] +3s [$later] lost: $lost"; dump
      [[ $lost == no ]] || res=FAIL
    done
    [[ $nwin -ge 2 ]] || res=FAIL ;;
  co75)
    act click 640 364; sleep 6; act key Super+c; sleep 6; act key Return; sleep 5; act key Super+t; sleep 6   # a pane, the cube, face 0 in use, a face window
    echo "run $i before Super+x: $(wins)"; dump
    n0=$(choractl query 'kind:surface' | python3 -c "import sys,json; print(len(json.load(sys.stdin)))")
    act key Super+x; sleep 5
    echo " after Super+x: $(wins)"; dump
    n1=$(choractl query 'kind:surface' | python3 -c "import sys,json; print(len(json.load(sys.stdin)))")
    panes=$(choractl call construct construct.list '{}' | python3 -c "import sys,json; print(len(json.load(sys.stdin)['panes']))")
    echo "  surfaces $n0 -> $n1, panes $panes"; [[ $n1 -eq $((n0-1)) && $panes -ge 1 ]] || res=FAIL ;;
  co76)
    act click 640 364; sleep 6; echo "run $i in the pane, 9 s wait"; sleep 9
    b=$(bar); echo "  bar [$b]"; dump
    [[ $b == *"Step back"* && $b == *"All keys"* ]] || res=FAIL ;;
  co79)
    act click 640 364; sleep 6; act key Alt+Escape; sleep 5
    b1=$(bar); echo "run $i stood back from the pane: bar [$b1]"; dump
    act key Super+Alt+2; sleep 7
    b2=$(bar); echo " after Super+Alt+2: $(wins) bar [$b2]"; dump
    [[ $b1 == *"Super Alt 2 Into face"* && $b2 == *"Super Alt 4"* && $(wins) == *:xp:* ]] || res=FAIL ;;
  co81probe)
    # Max run 2 path to the I3 of r17: Terminal row, Super+C, two turns, drag the pane onto the front face,
    # Super+Alt+4 Put back (flown into the pane), the probe window starts, a click on the probe pane at the side
    act click 640 364; sleep 7; act key Super+c; sleep 8; if [[ ${NOTURN:-0} != 1 ]]; then act key Ctrl+Alt+Left; sleep 4; act key Ctrl+Alt+Left; sleep 4; fi
    sid=$(choractl query 'kind:surface' | python3 -c "import sys,json; w=[x['id'] for x in json.load(sys.stdin) if (x.get('surface') or {}).get('app_id')=='foot']; print(w[-1] if w else '')")
    read -r px py pw ph <<<"$(box construct-pane-$sid)"; read -r fx fy fw fh <<<"$(box construct-cube-face-0)"
    [[ -n $px && -n $fx ]] && act drag $((px + pw / 2)) $((py + ph / 2)) $((fx + fw / 2)) $((fy + fh / 2)); sleep 6
    act key Super+Alt+4; sleep 6
    bash $repo/tests/persona/round.sh probe "$name" >/dev/null 2>&1; sleep 5
    echo "run $i before the click: $(wins)"; dump; echo "  bar [$(bar)]"
    pid=$(choractl query 'kind:surface' | python3 -c "import sys,json; w=[x['id'] for x in json.load(sys.stdin) if (x.get('surface') or {}).get('app_id')!='foot' and x['owner']=='construct']; print(w[-1] if w else '')")
    read -r qx qy qw qh <<<"$(box construct-pane-$pid)"
    if [[ -n $qx ]]; then cx=$((qx + qw / 2)); cy=$((qy + qh / 2)); else cx=1128; cy=400; echo "  no probe pane box, clicking where Max did (1128,400)"; fi
    act click $cx $cy; sleep 5
    echo " after the click on the probe pane ($pid at $qx $qy $qw $qh, click $cx,$cy): $(wins)"; dump; echo "  bar [$(bar)]"
    [[ $i == 1 ]] && shot probe-click
    act key Alt+Tab; sleep 3; act key Ctrl+Alt+Left; sleep 4
    echo " after Alt+Tab, Ctrl+Alt+Left: $(wins)"; dump ;;
  esac
  bash $repo/tests/persona/round.sh stop "$name" >/dev/null 2>&1
  i3=$(grep -c "\"invariant\": \"I3\"" $ROUND_DIR/keep/$name/breaches.jsonl 2>/dev/null); i3=${i3:-0}
  echo "  I3 breach lines (checker): $i3"; [[ $v == co81probe ]] || { [[ $i3 == 0 ]] || res=FAIL; }
  echo "  RESULT $res"
}
for i in $(seq "$n"); do ( one "$i" ) 2>&1 | tee -a "$out"; done
