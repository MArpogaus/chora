#!/bin/bash
# Notepad of the xp start menu when its editor does not open (xp-polish
# r5, j1-2/N1): the start menu tries the setting `editor`, then the
# installed editors with a window, then the editor of the terminal. A
# start that falls back says which editor serves and why the one before
# it did not; when none opens, one notice says Notepad cannot open.
#
# The editors here are fakes on a PATH that has no other editor: a
# gedit that opens a foot, a lowriter that ends without a window.
#
# Usage: tests/gate-xp-notepad-fallback.sh   BIN: directory with the binaries
#   SHOTS  a directory that keeps the capture xp-notepad-fallback.png
set -u
. "$(dirname "$0")/xp-notepad-lib.sh"
notepad_path
fake_window gedit
notepad_session chora-no-such-editor

echo missing >"$case_file"
click_notepad
opens notepad-missing "with the editor of the settings missing no window opened"
wait_notice "Notepad opened with gedit" "chora-no-such-editor is not installed"
ok "the editor of the settings is missing: gedit opens and the notice names it and why"

echo exits >"$case_file"
fake lowriter "exit 1"
set_editor lowriter
click_notepad
opens notepad-exits "with an editor that ends without a window no window opened"
wait_notice "Notepad opened with gedit" "lowriter ended without a window"
[ -z "${SHOTS:-}" ] || ctl capture --output HEADLESS-1 "$SHOTS/xp-notepad-fallback.png" >/dev/null || fail "the capture"
ok "the editor ends without a window: gedit opens and the notice names both"

echo second >"$case_file"
fake kate "(sleep 4; exec foot -a notepad-handoff sh -c 'sleep 600') >/dev/null 2>&1 &" "exit 0"
rm "$work/fakes/lowriter"
set_editor kate
click_notepad
opens notepad-handoff "a hand-off editor opened no window"
sleep 8
! ctl query 'app_id:notepad-second kind:surface' | jq -e 'length > 0' >/dev/null ||
    fail "a second editor opened over the slow hand-off editor"
! notice "Notepad opened with gedit" "kate" || fail "a notice names a fallback although kate opened"
ok "an editor that hands over and shows its window after 4 s is the only editor"

rm "$work/fakes/gedit" "$work/fakes/kate"
fake lowriter "exit 1"
fake mousepad "exit 3"
set_editor lowriter
click_notepad
wait_notice "Cannot open Notepad" "ended without a window"
! notice "Notepad opened with mousepad" "lowriter ended without a window" || fail "a notice says Notepad opened with mousepad, which ended without a window"
ok "no editor opens: one notice says Notepad cannot open and none says it opened"
