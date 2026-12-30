#!/usr/bin/env bash
# One action of a simulated user: look, click, move, drag, type, key or scroll (tests/persona/act.py).
#
# Usage: REPO=/path/to/chora act.sh NAME ACTION ...
set -euo pipefail
cd "$REPO"
export DOCKER_HOST=unix:///var/run/docker.sock CHORA_ENGINE=docker
name=$1
shift
exec tests/fedora.sh env PERSONA_ENV="$PWD/target/two/$name/session.env" python3 -I tests/persona/act.py "$@"
