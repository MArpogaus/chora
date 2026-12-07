#!/bin/bash
# Self-test of tools/style-ratchet over a fixture tree: each count says what
# its name says (test files, #[cfg(test)] items and the files of a
# `#[cfg(test)] mod name;` are no production lines, a
# doc above an attribute documents the item, `//!` documents a `pub mod`), a
# planted inline test module over 150 lines, duplicate window and undocumented
# pub item each fail, a lower count asks to lower the list.
#
# Usage: tests/style-ratchet-selftest.sh
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
tool=$repo/tools/style-ratchet
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
failures=0

fail() {
    echo "FAIL: $*"
    failures=$((failures + 1))
}
run() {
    "$tool" --root "$work/repo" >"$work/out" 2>&1
    echo $?
}
want() {
    local got
    got=$(awk -v k="$1" '$1 == k { print $2 }' "$work/repo/tools/style-ratchet.list")
    [ "$got" = "$2" ] || fail "$label: $1 listed $got, want $2"
}
body() { seq 1 "$1" | sed 's/.*/        let value_of_the_line = &;/'; }
shared() { seq 1 9 | sed "s/.*/    let shared_value_number_& = compute_the_value(&, $1);/"; }
expect_fail() {
    [ "$(run)" = 1 ] || fail "$1 does not fail: $(tail -2 "$work/out")"
    grep -q "^FAIL: style-ratchet: $2" "$work/out" || fail "$1: no FAIL line '$2': $(tail -2 "$work/out")"
}

src=$work/repo/crates/chora-kit/src
mkdir -p "$src/testing" "$work/repo/tools" "$work/repo/plugins/p/src" && cd "$work/repo" || exit 2
{
    printf '//! Fixture.\n\n/// Documented.\n#[must_use]\n#[allow(\n    clippy::x,\n    reason = "y"\n)]\npub fn documented() {}\n\npub mod shown;\n'
    printf '\n/// A struct.\npub struct S {\n    /// A field.\n    pub a: u8,\n    pub(crate) b: u8,\n}\n'
    printf '\n#[cfg(test)]\nfn helper() {\n'
    shared 2
    printf '}\n\n#[cfg(test)]\nmod fixture;\n\n#[cfg(test)]\nmod tests {\n'
    body 150
    printf '}\n'
} >"$src/lib.rs"
printf '//! Shown.\n' >"$src/shown.rs"
{ printf 'fn a() {\n'; shared 2; printf '}\n'; } >"$src/tests_moved.rs"
{ printf 'fn a() {\n'; shared 2; printf '}\n'; } >"$src/testing/fake.rs"
mkdir -p "$src/fixture" && printf 'mod deep;\n' >"$src/fixture.rs"
{ printf 'pub fn d() {\n'; shared 2; printf '}\n'; } >"$src/fixture/deep.rs"
{ printf 'fn b() {\n'; shared 2; printf '}\n'; } >"$work/repo/plugins/p/src/one.rs"

label="fixture"
"$tool" --root "$work/repo" --update
want test-mods 0
want dup-windows 0
want missing-docs 0
[ "$(run)" = 0 ] || fail "fixture as listed: $(tail -2 "$work/out")"

cp "$src/lib.rs" "$work/lib.rs"
sed -i 's/^    pub(crate) b: u8,$/    pub b: u8,/' "$src/lib.rs"
expect_fail "planted undocumented field" 'missing-docs is 1, the list holds 0'
grep -q 'most in: crates/chora-kit/src/lib.rs (1)' "$work/out" || fail "missing-docs does not name the file"
cp "$work/lib.rs" "$src/lib.rs"
printf '\npub fn bare() {}\n' >>"$src/lib.rs"
expect_fail "planted undocumented fn" 'missing-docs is 1, the list holds 0'
cp "$work/lib.rs" "$src/lib.rs"
sed -i 's/^\/\/! Shown.$/\/\/ Shown./' "$src/shown.rs"
expect_fail "pub mod without //!" 'missing-docs is 1, the list holds 0'
printf '//! Shown.\n' >"$src/shown.rs"

sed -i 's/^mod tests {$/mod tests {\n        let one_more_line = 1;/' "$src/lib.rs"
expect_fail "planted test module of 151 lines" 'test-mods is 1, the list holds 0'
"$tool" --root "$work/repo" --show test-mods | grep -q 'lib.rs:.*inline test module of 151 lines' || fail "--show test-mods does not name the module"
cp "$work/lib.rs" "$src/lib.rs"

{ printf 'fn c() {\n'; shared 2; printf '}\n'; } >"$work/repo/plugins/p/src/two.rs"
expect_fail "planted duplicate window" 'dup-windows is 6, the list holds 0'
"$tool" --root "$work/repo" --show dup-windows | grep -q 'plugins/p/src/one.rs:2: window .* at .*plugins/p/src/two.rs:2' || fail "--show dup-windows does not name both places"
"$tool" --root "$work/repo" --update
rm "$work/repo/plugins/p/src/two.rs"
[ "$(run)" = 0 ] || fail "removed duplicate: $(tail -2 "$work/out")"
grep -q 'lower the list: dup-windows is 0, listed 6' "$work/out" || fail "a removed duplicate does not ask to lower the list"

[ "$failures" = 0 ] || exit 1
echo "ok: style-ratchet-selftest"
