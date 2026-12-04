#!/bin/bash
# The frame numbers of a round come from a session of their own, never from
# a probe window in a persona session: tests/battle/frame-look.sh gives one
# line per run with mean, p99 and max, and starts no persona
# session (no PERSONA_ENV, no run folder of round.sh).
#
# Usage: tests/persona/frame-look-check.sh
# Needs: target/debug binaries, setsid and dbus-run-session.
set -euo pipefail

here=$(cd "$(dirname "$0")" && pwd)
repo=$(cd "$here/../.." && pwd)
fail() {
    echo "FAIL: $*" >&2
    exit 1
}

[[ -x $repo/tests/battle/frame-look.sh ]] || fail "tests/battle/frame-look.sh is missing"
run=$(mktemp /tmp/frame-look-check.XXXXXX)
trap 'rm -f "$run"' EXIT
env -u PERSONA_ENV RUN="$run" LOOK=xp RUNS=1 DURATION=4 "$repo/tests/battle/frame-look.sh" >/dev/null 2>&1 || fail "frame-look.sh failed"
grep -Eq 'xp run 1: live: [0-9]+ frames, mean [0-9.]+ ms, p99 [0-9.]+ ms, max [0-9.]+ ms; rss start [0-9]+ kB end [0-9]+ kB' "$run" || fail "no frame line: $(cat "$run")"
grep -q 'round.sh probe' "$repo/tests/battle/frame-look.sh" && fail "frame-look.sh uses the persona probe"
echo "frame-look-check: ok"
