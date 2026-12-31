#!/bin/bash
# The act contracts (NET2, NET3, design 3.2 of the arch plan): the selftest of
# the harness without a session (tests/test_acts.py), then
# tests/acts/run.py: the live selftest, which plants a breach of each
# invariant in a session of mc and must see it fail, and the acts of every
# look in its own headless session, judged against
# tests/acts/known-red.toml. A listed failure does not block; a listed
# pass and an unlisted failure print `FAIL:` and fail the gate.
#
# The live selftest also plants a breach in a persona session and must see it
# in breaches.jsonl; tests/persona-selftest.sh is a step of its own.
#
# Usage: tests/gate-acts.sh [--no-unit] [--no-selftest] [LOOK[:PART]...]   BIN: the binaries
#   LOOK  xp, tiling, mc, construct (default all); LOOK:PART one part of it
#         (PARTS of tests/acts/looks/LOOK.py)
#   --no-unit      leave out the selftests of the harness and the tour
#   --no-selftest  leave out the live selftest (tests/acts/run.py)
set -u
. "$(dirname "$0")/gate-lib.sh"
need python3
command -v ffmpeg >/dev/null 2>&1 || fail "ffmpeg is missing: the video checker tests would skip (tests/tour-video-check.py)"
need_bins chora choractl chora-xp chora-mc chora-tiling chora-construct chora-probe
unit=1
args=()
for arg in "$@"; do
    if [ "$arg" = --no-unit ]; then unit=""; else args+=("$arg"); fi
done
if [ -n "$unit" ]; then
    python3 -I "$repo/tests/test_pnglib.py" || fail "the selftest of the picture reader"
    python3 -I "$repo/tests/test_acts.py" || fail "the selftest of the harness"
    python3 -I "$repo/tests/test_acts_guide.py" || fail "the selftest of the guide of the acts"
    python3 -I "$repo/tests/test_tour.py" || fail "the selftest of the tour rows (demo/tour)"
    python3 -I "$repo/tests/test_tour_diff.py" || fail "the selftest of the tour comparison and video checker"
    python3 -I "$repo/tests/test_tour_gaps.py" || fail "the selftest of the gaps of a tour"
    python3 -I "$repo/tests/test_soak.py" || fail "the selftest of the long run (tests/soak.py)"
    python3 -I "$repo/tests/test_walk.py" || fail "the selftest of the walk over screens (tests/walk.py)"
fi
python3 -I "$repo/tests/acts/run.py" "${args[@]}" || fail "acts: a cell blocks (see the FAIL lines)"
ok "every act and invariant passes or is listed as known red"
