#!/bin/bash
# Prints the cells of the merge gate, sorted, one per line: each command of
# a step (the `&&` chain of a step is split into its commands; BIN and
# CHORA_BIN assignments, the repo path and the merge base are normalized).
# A command that runs several cells by its arguments or environment is
# written out as one line per cell, so that the union is the same however the
# steps are cut into shards:
#   tests/e2e-sequence.sh [--shard K/N]  `e2e: <command of the e2e job>`
#   tests/gate-construct-layout.sh       `layout THEME SIZE` (THEMES, SIZES)
#   tests/gate-construct-hud.sh          `hud THEME` (THEMES)
#   tests/gate-doors.sh [LOOK...]        `doors LOOK`
#   tests/gate-acts.sh [--no-unit] [--no-selftest] [LOOK...]
#                                        `acts unit`, `acts live-selftest`, `acts LOOK`
#
# Usage: tests/cells-all.sh [--dup]
#   --dup  print only the cells that more than one step runs
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo" || exit 2

default_of() {
    sed -n "s/.*\${$2:-\([^}]*\)}.*/\1/p" "$repo/tests/$1" | head -n 1
}

expand() {
    local script=$1 words=$2 theme size look arg unit=1 live=1 looks=""
    local themes=${THEMES:-} sizes=${SIZES:-}
    case $script in
    gate-construct-layout.sh)
        for theme in ${themes:-$(default_of "$script" THEMES)}; do
            for size in ${sizes:-$(default_of "$script" SIZES)}; do echo "layout $theme $size"; done
        done
        ;;
    gate-construct-hud.sh)
        for theme in ${themes:-$(default_of "$script" THEMES)}; do echo "hud $theme"; done
        ;;
    gate-doors.sh)
        for look in ${words:-xp tiling mc construct}; do echo "doors $look"; done
        ;;
    gate-acts.sh)
        for arg in $words; do
            case $arg in
            --no-unit) unit="" ;;
            --no-selftest) live="" ;;
            *) looks="$looks $arg" ;;
            esac
        done
        [ -z "$unit" ] || echo "acts unit"
        [ -z "$live" ] || echo "acts live-selftest"
        for look in ${looks:-xp tiling mc construct}; do echo "acts $look"; done
        ;;
    *) return 1 ;;
    esac
}

cells_of() {
    local cell=$1 assign name value script words
    THEMES="" SIZES=""
    while [[ $cell =~ ^([A-Z_]+)=([^\ ]*)\ +(.*)$ ]]; do
        name=${BASH_REMATCH[1]}
        value=${BASH_REMATCH[2]}
        cell=${BASH_REMATCH[3]}
        case $name in
        THEMES | SIZES) printf -v "$name" %s "$value" ;;
        BIN | CHORA_BIN) ;;
        *) assign="$assign $name=$value" ;;
        esac
    done
    cell=${cell%"${cell##*[! ]}"}
    script=${cell%% *}
    case $script in
    tests/e2e-sequence.sh)
        local shard=""
        [[ $cell =~ --shard\ ([0-9]+/[0-9]+) ]] && shard="--shard ${BASH_REMATCH[1]}"
        # shellcheck disable=SC2086
        "$repo/tests/e2e-sequence.sh" $shard --list | sed 's/^/e2e: /'
        return
        ;;
    tests/gate-construct-layout.sh | tests/gate-construct-hud.sh | tests/gate-doors.sh | tests/gate-acts.sh)
        words=${cell#"$script"}
        expand "$(basename "$script")" "$words" && return
        ;;
    esac
    echo "${assign:+$assign }$cell"
}

all=$(
    "$repo/tests/merge-gate.sh" --commands | while IFS='|' read -r _ command; do
        command=${command//$repo/.}
        command=${command//"origin/$(head -n 1 "$repo/tests/trunk")"/origin/TRUNK}
        command=$(sed -E 's/[0-9a-f]{40}/<merge-base>/g' <<<"$command")
        while IFS= read -r cell; do
            cells_of "$cell"
        done <<<"${command// && /$'\n'}"
    done
)
if [ "${1:-}" = --dup ]; then
    sort <<<"$all" | uniq -d
else
    sort -u <<<"$all"
fi
