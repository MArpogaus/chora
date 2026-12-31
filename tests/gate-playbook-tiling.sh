#!/bin/bash
# Beats 3 and 5 of the playbook (RC 11, F7, sh-89): the panes that give way at the step back lie beside the
# cube, clear of it and of each other with their labels, when a pane is pulled out of its face (beat 3) and
# when a tiling desktop opens by voice (beat 5). The two beats need the beats before them, which build
# the space; the beats of the take that run past them (the frame metrics of beat 0) are other gates.
#
# Usage: tests/gate-playbook-tiling.sh
#   BIN  the directory with the binaries (default: target/debug)
#   CHORA_CHROMIUM  the Chromium that the person asks for in beat 3 (default: the one of Playwright, else `chromium`)
set -u
. "$(dirname "$0")/gate-lib.sh"
need_bins chora chora-construct chora-mc chora-tiling chora-xp
need foot
python3 -I -c 'import PIL, yaml' 2>/dev/null || skip "python3 has no Pillow or PyYAML"
browsers=${CHORA_CHROMIUM:-/opt/pw-browsers/chromium-*/chrome-linux64/chrome}
compgen -G "$browsers" >/dev/null || command -v chromium >/dev/null || skip "no Chromium for the browser of beat 3 (CHORA_CHROMIUM)"

log=$(mktemp "${TMPDIR:-/tmp}/gate-playbook-tiling.XXXXXX")
tmp_dirs+=("$log")
trap gate_cleanup EXIT
TOUR_REPO=$repo CHORA_BIN=$bin python3 -I "$repo/demo/playbook.py" --check --beats 1,2,3,4,5 >"$log" 2>&1
grep -E '^(beat |    RED |playbook:)' "$log"
for beat in 3 5; do
    grep -Eq "^beat $beat .*: PASS$" "$log" ||
        fail "beat $beat of the playbook is not green: $(grep -E "RED|BROKE|^beat $beat " "$log" | tail -n 5)"
done
ok "beats 3 and 5 of the playbook pass: the panes lie beside the cube clear of each other"
