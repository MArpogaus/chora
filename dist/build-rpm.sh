#!/bin/bash
# Build the chora RPM for the Fedora release of this host.
# Usage, from the repository root: dist/build-rpm.sh [OUTDIR]
# Needs the packages in dist/fedora-build-requires.txt, rpm-build and
# cargo-generate-rpm, and the whole history of git: the number of commits is in
# the release, so that dnf takes a newer build of the same version as an update.
set -euo pipefail
out=${1:-target/rpm}
cargo build --release --locked --workspace
release=1
if git rev-parse HEAD >/dev/null 2>&1; then
    [ "$(git rev-parse --is-shallow-repository)" = false ] || {
        echo "build-rpm.sh: the clone is shallow; run git fetch --unshallow first" >&2
        exit 1
    }
    release=1.$(git rev-list --count HEAD).g$(git rev-parse --short HEAD)
fi
release+=$(rpm --eval '%{?dist}')
# An RPM version takes no hyphen; rpm sorts 0.6.0~rc.1 before 0.6.0.
cargo_version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
version=${cargo_version/-/\~}
mkdir -p "$out" target/dist
# The unit of the checkout starts ~/.cargo/bin/chora-voice.
sed 's|^ExecStart=%h/\.cargo/bin/chora-voice$|ExecStart=/usr/bin/chora-voice|' \
    services/voice/systemd/chora-voice.service >target/dist/chora-voice.service
grep -qx 'ExecStart=/usr/bin/chora-voice' target/dist/chora-voice.service
# GitHub replaces a tilde in the name of an asset, so the file name keeps
# the version of Cargo.
cargo generate-rpm -p crates/chora -o "$out/chora-$cargo_version-$release.x86_64.rpm" \
    --set-metadata "version = \"$version\"" --set-metadata "release = \"$release\""
(cd "$out" && sha256sum ./*.rpm >SHA256SUMS)
