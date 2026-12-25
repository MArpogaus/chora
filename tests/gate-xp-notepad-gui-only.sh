#!/bin/bash
# Notepad of the xp start menu opens only an editor with a window
# (xp-polish r7, j1-2/N1): with nano as the only editor on PATH (and
# EDITOR=nano) a click on Notepad opens no window and says that no text
# editor is installed; with a fake editor with a window on PATH its window
# opens. A terminal editor serves only when the setting `editor` names it.
#
# Usage: tests/gate-xp-notepad-gui-only.sh   BIN: directory with the binaries
#   SHOTS  a directory that keeps the capture xp-notepad-no-gui-editor.png
set -u
. "$(dirname "$0")/xp-notepad-lib.sh"
export EDITOR=nano
notepad_path nano
notepad_session

surfaces() { ctl query kind:surface | jq -c '[.[].app_id] | sort'; }

before=$(surfaces)
click_notepad
wait_notice "Cannot open Notepad" "No text editor installed"
sleep 5
[ "$(surfaces)" = "$before" ] || fail "a window opened with nano as the only editor: $(surfaces)"
[ -z "${SHOTS:-}" ] || ctl capture --output HEADLESS-1 "$SHOTS/xp-notepad-no-gui-editor.png" >/dev/null || fail "the capture"
ok "nano is the only editor: a notice says no text editor is installed and no window opens"

echo gui >"$case_file"
fake_window mousepad
set_editor chora-no-such-editor
click_notepad
opens notepad-gui "with a fake mousepad on PATH no window opened"
ok "a fake editor with a window on PATH opens its window"

rm "$work/fakes/mousepad"
set_editor "foot -a notepad-terminal nano"
click_notepad
opens notepad-terminal "with a terminal editor in the settings no window opened"
ok "a terminal editor named in the settings opens from the start menu"
