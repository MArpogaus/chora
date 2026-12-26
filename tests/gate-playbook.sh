#!/bin/bash
# The playbook of the demo, "A morning with chora" (design/demo-playbook.md), as an end-to-end test: the selftest
# of demo/playbook.py (the file has the nine beats, each with a caption, a beat without its feature is pending), then
# demo/playbook.yaml in one headless session, one take (demo/playbook.py --check): every beat that is not pending
# must be green, the pending beats are listed with their backlog id and neither pass nor fail.
#
# Usage: tests/gate-playbook.sh
#   BIN  the directory with the binaries (default: target/debug)
#   PLAYBOOK_BEATS  the beats to run, as `3,5` (default: all)
#   PLAYBOOK_CUBE_SCENE  start from the cube scene (a cube of xp with windows on its faces) and not from the empty
#                   space, for beats that run without beat 3, which builds the cube (the cylinder cell: beats 7, 8)
#   PLAYBOOK_OUT    records the take there (playbook.mp4 with the captions, captions.json) instead of
#                   --check; the length of the take is then checked too (`take.seconds` of the playbook)
set -u
. "$(dirname "$0")/gate-lib.sh"
need foot
python3 -I -c 'import PIL, yaml' 2>/dev/null || skip "python3 has no Pillow or PyYAML"

python3 -I "$repo/tests/test_playbook.py" || fail "the selftest of the playbook"
ok "the playbook file has nine beats with captions and the selftest of its runner passes"

log=$(mktemp "${TMPDIR:-/tmp}/gate-playbook.XXXXXX")
tmp_dirs+=("$log")
trap gate_cleanup EXIT
check=--check
[ -z "${PLAYBOOK_OUT:-}" ] || check=
TOUR_REPO=$repo CHORA_BIN=$bin python3 -I "$repo/demo/playbook.py" ${check:+"$check"} ${PLAYBOOK_BEATS:+--beats "$PLAYBOOK_BEATS"} >"$log" 2>&1
status=$?
grep -E '^(beat |  stage |    RED |playbook:)' "$log"
[ "$status" = 0 ] || fail "the playbook has a red stage (exit $status): $(grep -E 'RED|BROKE|playbook:' "$log" | tail -n 5)"
grep -q '^playbook: [0-9]* PASS, 0 FAIL' "$log" || fail "the playbook gave no summary line: $(tail -n 3 "$log")"
ok "$(grep '^playbook:' "$log")"

PLAYBOOK_CUBE_SCENE=1 TOUR_REPO=$repo CHORA_BIN=$bin python3 -I "$repo/demo/playbook.py" --check --file "$repo/tests/configs/costumes.yaml" --beats 5 >"$log" 2>&1
status=$?
grep -E '^(beat |  stage |    RED |playbook:)' "$log"
[ "$status" = 0 ] || fail "the question and the toast do not wear Luna in the xp face (exit $status): $(grep -E 'RED|BROKE|playbook:' "$log" | tail -n 5)"
ok "the question card and the toast in the xp face wear Luna (do-4): $(grep '^playbook:' "$log")"
