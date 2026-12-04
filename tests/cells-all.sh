#!/bin/bash
# Prints the cells of the merge gate, sorted, one per line: each command of
# a step (the `&&` chain of a step is split into its commands; BIN and
# CHORA_BIN assignments, the repo path and the merge base are normalized),
# and for a tests/e2e-sequence.sh command each command of the e2e job it runs
# (as `e2e: <command>`, with its --shard taken into account). The union over
# all steps is the same however the steps are cut into shards.
#
# Usage: tests/cells-all.sh [--dup]
#   --dup  print only the cells that more than one step runs
set -u

repo=$(cd "$(dirname "$0")/.." && pwd)
cd "$repo" || exit 2
all=$(
    "$repo/tests/merge-gate.sh" --commands | while IFS='|' read -r _ command; do
        command=${command//$repo/.}
        command=$(sed -E 's/[0-9a-f]{40}/<merge-base>/g' <<<"$command")
        while IFS= read -r cell; do
            cell=$(sed -E 's/^ *((BIN|CHORA_BIN)=[^ ]+ )+//; s/ +$//' <<<"$cell")
            case $cell in
            "tests/e2e-sequence.sh "*)
                shard=""
                [[ $cell =~ --shard\ ([0-9]+/[0-9]+) ]] && shard="--shard ${BASH_REMATCH[1]}"
                # shellcheck disable=SC2086
                "$repo/tests/e2e-sequence.sh" $shard --list | sed 's/^/e2e: /'
                ;;
            *) echo "$cell" ;;
            esac
        done <<<"${command// && /$'\n'}"
    done
)
if [ "${1:-}" = --dup ]; then
    sort <<<"$all" | uniq -d
else
    sort -u <<<"$all"
fi
