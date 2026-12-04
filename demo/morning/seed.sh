#!/bin/sh
# Puts the sources of the morning page for a demo or a gate into DIR (agenda.org
# with the date of today, Maildir, reading.md); then
#   MC_MAILDIR=DIR/Maildir MC_READING=DIR/reading.md collectors/morning.py DIR/agenda.org
# fills the scene `morning` of a running chora-mc. The files are plain data:
# nothing here reaches the network or any program of the machine.
set -eu
[ $# -eq 1 ] || {
    echo "usage: seed.sh DIR" >&2
    exit 2
}
here=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"
cp -R "$here/Maildir" "$here/reading.md" "$1/"
sed "s/@TODAY@/$(date '+%Y-%m-%d %a')/" "$here/agenda.org" >"$1/agenda.org"
