#!/bin/bash
# Fails when a path that dist/build-arch.sh expects in the Arch package has
# no install rule in dist/arch/PKGBUILD, or when a path under
# /usr/share/chora/ has no asset in crates/chora/Cargo.toml, or when one
# package has a program that the other lacks, or when the RPM does not own
# a folder that only chora uses, which then stays after a removal. It builds nothing, so a
# missing install rule shows before the package job.
#
# Usage: tests/gate-package-lists.sh
# Exit status: 0 every path has its rules, 1 a rule is missing.
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo" || exit 2

expected_paths() {
    sed -n '/^for path in /,/; do$/p' dist/build-arch.sh |
        sed 's/^for path in //; s/; do$//; s/\\$//' |
        tr -s ' \t' '\n' | grep -v '^$'
}

has_install_rule() {
    local candidate=$1
    while [ "$candidate" != . ] && [ "$candidate" != usr ] && [ "$candidate" != etc ]; do
        grep -Eq "pkgdir/${candidate}/?(\"| |\$)" dist/arch/PKGBUILD && return 0
        candidate=$(dirname "$candidate")
    done
    return 1
}

arch_programs() {
    sed -n 's/^  for bin in \(.*\); do$/\1/p' dist/arch/PKGBUILD | tr ' ' '\n' | sort
}

rpm_programs() {
    sed -n 's|.*source = "target/release/\([^"]*\)", dest = "/usr/bin/.*|\1|p' crates/chora/Cargo.toml | sort
}

failed=0
while read -r program; do
    echo "FAIL $program is in one package only"
    failed=1
done < <(comm -3 <(arch_programs) <(rpm_programs) | tr -d '\t' | grep .)
while read -r path; do
    directory=$(dirname "$path")
    if ! has_install_rule "$path"; then
        echo "FAIL PKGBUILD: no install rule for $path"
        failed=1
    fi
    case $path in
        usr/share/chora/*)
            if ! grep -qF -e "dest = \"/$directory/\"" -e "dest = \"/$path\"" crates/chora/Cargo.toml; then
                echo "FAIL Cargo.toml: no asset for $path"
                failed=1
            fi
            ;;
    esac
done < <(expected_paths)

own_folders() {
    sed -n 's|.*dest = "\(/[^"]*\)".*|\1|p' crates/chora/Cargo.toml | sed 's|/[^/]*$||' | sort -u |
        while read -r folder; do
            while [ "$folder" != "${folder#*/chora}" ] || [ "$folder" != "${folder#*/ModernXP}" ]; do
                echo "$folder"
                folder=${folder%/*}
            done
        done | sort -u
}
while read -r folder; do
    if ! grep -qF "dest = \"$folder\", dir = true" crates/chora/Cargo.toml; then
        echo "FAIL Cargo.toml: the RPM leaves $folder behind"
        failed=1
    fi
done < <(own_folders)

[ "$failed" = 0 ] && echo "ok   every expected path has its install rules"
exit "$failed"
