#!/bin/bash
# The voice look switch (playbook beat 4): the four utterances "open a
# tiling desktop", "switch to xp", "back to construct" and "go to mission
# control" switch the look through the tools of the assistant, once by
# voice (vlook) and once by text (tlook), and no window is lost. The
# cells are those of tests/gate-handover-matrix.sh: the real chora-voice
# with the fakes of tests/battle/w16.sh, four looks on four outputs.
#
# Usage: tests/gate-voice-look.sh   BIN: directory with the binaries
set -uo pipefail

repo=$(cd "$(dirname "$0")/.." && pwd)
export ONLY='(mc tiling|tiling xp|xp construct|construct mc) vlook|(construct tiling|tiling xp|xp mc|mc construct) tlook'
exec "$repo/tests/gate-handover-matrix.sh"
