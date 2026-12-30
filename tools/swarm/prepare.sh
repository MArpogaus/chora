#!/usr/bin/env bash
# Makes a fresh cloud machine ready to test chora: the Fedora container of the CI and a release build of the checkout.
#
# Usage: prepare.sh REPO        REPO: a clone of chora at the commit under test
# Prints "ready" at the end; about 20 minutes on a new machine. A second call only does what is missing.
set -euo pipefail
repo=$(cd "$1" && pwd)
export DOCKER_HOST=unix:///var/run/docker.sock CHORA_ENGINE=docker
ca=/root/.ccr/ca-bundle.crt
[ -f "$ca" ] && export CHORA_CA=$ca
if ! docker info >/dev/null 2>&1; then
    mkdir -p /home/user/docker-data
    setsid nohup dockerd --data-root /home/user/docker-data >/home/user/dockerd.log 2>&1 </dev/null &
    for _ in $(seq 60); do
        docker info >/dev/null 2>&1 && break
        sleep 1
    done
fi
docker info >/dev/null
docker start chora-fedora >/dev/null 2>&1 || true
mkdir -p "$HOME/.cargo/registry" "$repo/target/two"
cd "$repo"
tests/fedora.sh true
[ -x target/release/chora ] || tests/fedora.sh bash -c "export PATH=/root/.cargo/bin:\$PATH; cargo build --release --locked --workspace"
tests/fedora.sh ls target/release/chora target/release/choractl target/release/chora-tiling
echo ready
