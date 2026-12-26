#!/bin/bash
# Runs the unit tests of the workspace with a temporary directory of their
# own, which goes at the end: a socket or folder that an older run left in
# /tmp then cannot refuse a test whose process got the same number.
#
# Usage: tests/unit.sh [ARGUMENTS OF CARGO TEST...]
set -u

cd "$(dirname "$0")/.." || exit 2
own=$(mktemp -d "${TMPDIR:-/tmp}/unit.XXXXXX") || exit 2
trap 'rm -rf "$own"' EXIT
TMPDIR=$own cargo test --workspace --locked --no-fail-fast "$@"
