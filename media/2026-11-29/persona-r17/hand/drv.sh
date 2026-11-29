#!/bin/bash
# usage: drv.sh start NAME | begin NAME | probe NAME | end NAME TASK | stop NAME
repo=/home/user/chora; export ROUND_DIR=/tmp/persona-round
S=/tmp/claude-0/r17
cmd=$1 name=$2; shift 2
case $cmd in
start)
  out=$(bash $repo/tests/persona/round.sh start $name construct 1280x800 2>&1)
  f=$(echo "$out" | sed -n 's/^PERSONA_ENV=//p'); echo "$f" >$S/$name.env
  set -a; . $f; set +a
  echo '[{"seq":1,"role":"agent","text":"Hi, I am atlas, your helper."}]' >"$PERSONA_DIR/voice/entries.json"
  echo "PERSONA_ENV=$f" ;;
begin) export PERSONA_ENV=$(cat $S/$name.env); bash $repo/tests/persona/round.sh begin $name ;;
probe) export PERSONA_ENV=$(cat $S/$name.env); bash $repo/tests/persona/round.sh probe $name | tee $S/$name.probe ;;
end) export PERSONA_ENV=$(cat $S/$name.env); set -a; . $PERSONA_ENV; set +a
  mkdir -p $S/ends; t=$1; extra=()
  if [[ $t == T5 ]]; then extra=(--probe "$(sed -n 's/^PROBE_REPORT=//p' $S/$name.probe)"); fi
  python3 -I $repo/tests/persona/check.py end "$@" "${extra[@]}" >$S/ends/$name-${t//:/_}.txt 2>&1; grep -v "^breach I6" $S/ends/$name-${t//:/_}.txt | head -8 ;;
stop) bash $repo/tests/persona/round.sh stop $name ;;
esac
