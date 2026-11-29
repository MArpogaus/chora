#!/bin/bash
# rmsr1-1: W11 in one core for N >= 3 rounds; after each round the session
# holds at most one foot, the one of mc's terminal scene. Exit 1 when a
# round holds more (a second terminal that mc started, or one it orphaned).
# Run: setsid nohup tests/battle/sl3-foot.sh >/dev/null 2>&1 </dev/null &
# Clean up with tests/battle/kill-session.sh sl3 w9 w11.
repo=$(cd "$(dirname "$0")/../.." && pwd) || exit 1
cd "$repo" || exit 1
export SL3_DIR=${SL3_DIR:-/tmp/sl3-foot} N=${N:-3} WFS=w11
[ "$N" -ge 3 ] || { echo "sl3-foot: N must be at least 3" >&2; exit 2; }
rm -rf "$SL3_DIR"
bash tests/battle/sl3-runs.sh keep
fail=0
for n in $(seq "$N"); do
  line=$(grep -h "^-- foot in the session:" "$SL3_DIR/keep-w11-$n.run" 2>/dev/null | tail -1)
  echo "round $n: ${line:-no foot line}"
  case $line in
    *": 0 processes, 0 windows" | *": 0 processes, 1 windows" | *": 1 processes, 0 windows" | *": 1 processes, 1 windows") ;;
    *) fail=1 ;;
  esac
done
echo "sl3-foot: $([ "$fail" = 0 ] && echo PASS || echo FAIL)"
exit "$fail"
