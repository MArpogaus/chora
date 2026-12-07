#!/bin/bash
# Self-test of tools/clippy-ratchet over a one-crate fixture workspace: the
# tree as listed passes, a planted site of a listed lint fails, --update
# writes the count, a removed site asks to lower the list, a member without
# `[lints] workspace = true` fails.
#
# Usage: tests/clippy-ratchet-selftest.sh
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
tool=$repo/tools/clippy-ratchet
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

fail() {
    echo "FAIL: $*"
    failures=$((failures + 1))
}
run() {
    "$tool" --root "$work/ws" >"$work/out" 2>&1
    echo $?
}

mkdir -p "$work/ws/tools" "$work/ws/crates/a/src" && cd "$work/ws" || exit 2
printf '[workspace]\nmembers = ["crates/*"]\nresolver = "3"\n\n[workspace.lints.clippy]\npedantic = { level = "warn", priority = -1 }\n' >Cargo.toml
printf '[package]\nname = "a"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n\n[lints]\nworkspace = true\n' >crates/a/Cargo.toml
printf '//! Fixture.\n\n/// First.\n#[must_use]\npub fn first(v: &[u8]) -> Option<u8> {\n    v.first().copied()\n}\n' >crates/a/src/lib.rs
printf '# fixture\nclippy::get_unwrap 0\n' >tools/clippy-ratchet.list
cargo generate-lockfile --offline -q 2>/dev/null || cargo generate-lockfile -q

[ "$(run)" = 0 ] || fail "clean tree: $(tail -2 "$work/out")"

printf '\n/// Second.\n#[must_use]\n#[allow(clippy::unwrap_used, reason = "fixture")]\npub fn second(v: &[u8]) -> u8 {\n    *v.get(1).unwrap()\n}\n' >>crates/a/src/lib.rs
[ "$(run)" = 1 ] || fail "planted get_unwrap does not fail"
grep -q '^FAIL: clippy-ratchet: clippy::get_unwrap is 1, the list holds 0' "$work/out" || fail "no FAIL line naming get_unwrap: $(tail -2 "$work/out")"
grep -q 'sites in: crates/a/src/lib.rs (1)' "$work/out" || fail "the FAIL line does not name the file: $(tail -2 "$work/out")"

"$tool" --root "$work/ws" --update >/dev/null 2>&1
grep -q '^clippy::get_unwrap 1$' tools/clippy-ratchet.list || fail "--update did not write the count: $(cat tools/clippy-ratchet.list)"
grep -q '^# fixture$' tools/clippy-ratchet.list || fail "--update dropped the comment"
[ "$(run)" = 0 ] || fail "tree as updated: $(tail -2 "$work/out")"

sed -i 's/\*v.get(1).unwrap()/v[1]/' crates/a/src/lib.rs
[ "$(run)" = 0 ] || fail "removed site: $(tail -2 "$work/out")"
grep -q 'lower the list: clippy::get_unwrap is 0; move it to \[workspace.lints\]' "$work/out" || fail "a removed site does not ask to lower the list"

sed -i '/^\[lints\]/,$d' crates/a/Cargo.toml
[ "$(run)" = 1 ] || fail "a member without the workspace lints passes"
grep -q '^FAIL: clippy-ratchet: crates/a/Cargo.toml does not inherit' "$work/out" || fail "no FAIL line naming the member"

[ "$failures" = 0 ] || exit 1
echo "ok: clippy-ratchet-selftest"
