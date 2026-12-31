#!/bin/bash
# The screenshot of the construct in the walk, where no program has the
# keyboard: the notice of chora-notify names the file, and wl-copy has put
# the picture on the clipboard, which wl-paste reads. A tool that copies a
# text ends too, and the text is what the next one reads.
#
# Usage: tests/gate-construct-screenshot.sh   BIN: directory with the binaries
# shellcheck disable=SC2016 # until_ok evaluates its code later
set -u
. "$(dirname "$0")/gate-lib.sh"
need grim
need wl-copy
need jq
need_bins chora choractl chora-construct chora-notify
temp_config
export PATH=$bin:$PATH
export HOME=$XDG_CONFIG_HOME/home LC_ALL=C.UTF-8
export XDG_PICTURES_DIR=$HOME/Pictures CHORA_SHARED_DIR=$repo/flavors/shared
mkdir -p "$HOME"
session_start 1280x800 -- "$bin/chora-construct"
grant input.inject
ctl wait id:construct-look >/dev/null || fail "no space: $(core_diag)"
notify_start
key Super+Print
until_ok 'shown_notices | grep -q "Screenshot saved .*\.png in ~/Pictures/Screenshots"' 40 ||
    fail "no notice names the screenshot: $(shown_notices)"
ok "a screenshot in the walk of the construct shows its notice"
until_ok 'timeout 5 wl-paste -l 2>/dev/null | grep -qx image/png' 40 ||
    fail "the screenshot is not on the clipboard: $(timeout 5 wl-paste -l 2>&1)"
ok "the screenshot is on the clipboard as image/png"
echo "a line" | timeout 5 wl-copy >/dev/null 2>&1 || fail "wl-copy waits for the keyboard"
[ "$(timeout 5 wl-paste)" = "a line" ] || fail "wl-paste reads: $(timeout 5 wl-paste 2>&1)"
ok "wl-copy and wl-paste work without a window"
