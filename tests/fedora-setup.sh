#!/usr/bin/env bash
# Makes a Fedora container ready for the gates of tests/merge-gate.sh: the
# packages of dist/fedora-gate-requires.txt and of the build, the fonts, and
# a sway that may start as root in a container. The workflow gates.yaml and
# tests/fedora.sh run it. A mirror slower than minrate for 30 s gives way to
# the next one. Usage, as root: tests/fedora-setup.sh
set -euo pipefail
cd "$(dirname "$0")/.."
cat dist/fedora-gate-requires.txt dist/fedora-build-requires.txt | tr -s ' \n' '\n' |
    xargs dnf install -y --setopt=install_weak_deps=False --setopt=minrate=100k
install -m755 /usr/bin/sway /usr/local/bin/sway
git config --global --add safe.directory '*'
tests/e2e-fonts.sh
