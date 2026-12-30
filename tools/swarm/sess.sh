#!/usr/bin/env bash
# Starts a private session of a look for a simulated user in the Fedora container and prints its env file.
#
# Usage: REPO=/path/to/chora sess.sh LOOK SIZE NAME     SIZE: 1920x1200, or two screens 1920x1200,1920x1080+1920+0
#        REPO=/path/to/chora sess.sh --stop NAME
# Environment: FLAGS  more words NAME=VALUE for the environment of the session
set -euo pipefail
cd "$REPO"
export DOCKER_HOST=unix:///var/run/docker.sock CHORA_ENGINE=docker
if [ "$1" = --stop ]; then
    exec tests/fedora.sh bash tests/persona/session.sh --stop "$PWD/target/two/$2/session.env"
fi
d=$PWD/target/two/$3
[ -e "$d.out" ] && {
    echo "the name $3 is taken, choose a new one" >&2
    exit 1
}
mkdir -p "$d"
read -ra more <<<"${FLAGS:-}"
setsid nohup tests/fedora.sh env "${more[@]}" PERSONA_DIR="$d" CHORA_BIN="$PWD/target/release" tests/persona/session.sh "$1" "$2" >"$d.out" 2>"$d.err" </dev/null &
for _ in $(seq 120); do
    grep -q PERSONA_ENV= "$d.out" && break
    sleep 1
done
sleep 4
sed -n 's/^PERSONA_ENV=//p' "$d.out" | grep . || {
    tail -5 "$d.err" >&2
    exit 1
}
