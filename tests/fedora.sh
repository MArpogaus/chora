#!/usr/bin/env bash
# Runs a command in the Fedora container of the CI, so that a gate meets the
# programs of a real Fedora here too: another foot, fuzzel or jq than the one
# of this machine has hidden bugs before. The first call makes the container
# `chora-fedora` with podman or docker, the later ones reuse it.
#
# Usage: tests/fedora.sh cargo build --workspace
#        tests/fedora.sh env BIN=$PWD/target/debug bash tests/gate-tiling-audit.sh
#        tests/fedora.sh --remove
# CHORA_ENGINE names the program for containers. The screens of several
# programs need more shared memory than the 64 MB that a container has.
set -euo pipefail
repo=$(cd "$(dirname "$0")/.." && pwd)
name=chora-fedora
engine=${CHORA_ENGINE:-$(command -v podman || command -v docker)} || {
    echo "tests/fedora.sh needs podman or docker" >&2
    exit 1
}
if [ "${1:-}" = --remove ]; then
    exec "$engine" rm -f "$name"
fi
if [ -z "$("$engine" ps -q --filter "name=^$name\$")" ]; then
    "$engine" rm -f "$name" >/dev/null 2>&1 || true
    image=$(sed -n 's/^ *image: \(registry\.fedoraproject\.org.*\)/\1/p' "$repo/.github/workflows/gates.yaml" | head -n 1)
    common=$(cd "$repo" && cd "$(git rev-parse --git-common-dir)" && pwd)
    mounts=(-v "$repo:$repo" -v "${CARGO_HOME:-$HOME/.cargo}/registry:/root/.cargo/registry")
    [[ $common == "$repo"/* ]] || mounts+=(-v "$common:$common")
    "$engine" run -d --init --name "$name" --privileged --shm-size=1g --network host --security-opt label=disable "${mounts[@]}" \
        -e https_proxy -e http_proxy -e no_proxy "$image" tail -f /dev/null >/dev/null
    [ -z "${CHORA_CA:-}" ] || {
        "$engine" cp "$CHORA_CA" "$name:/etc/pki/ca-trust/source/anchors/extra.pem"
        "$engine" exec "$name" update-ca-trust
    }
    "$engine" exec "$name" "$repo/tests/fedora-setup.sh" >&2 || {
        "$engine" rm -f "$name" >/dev/null
        exit 1
    }
fi
exec "$engine" exec -w "$repo" "$name" env "PATH=$repo/dist/sandbox:/usr/local/bin:/usr/bin:/usr/sbin" "$@"
