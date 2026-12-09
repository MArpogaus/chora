#!/bin/bash
# commit-msg hook: a staged change that raises a count in
# tools/lint-ratchet.list, tools/size-ratchet.list, tools/sleep-ratchet.list,
# tools/style-ratchet.list or tools/clippy-ratchet.list needs a
# `ratchet-raise: <reason>` line in the message. $1 is the message file.
# Falling counts and new lines with a lower value need nothing, nor does a
# merge commit: the commits that it brings passed this hook, and tools/land.sh
# looks for the line in their messages.
set -u
git rev-parse -q --verify MERGE_HEAD >/dev/null && exit 0
lists="tools/lint-ratchet.list tools/size-ratchet.list tools/sleep-ratchet.list tools/style-ratchet.list tools/clippy-ratchet.list"
counts() { sed 's/#.*//' | awk 'NF >= 2 { print $1, $2 }'; }
raised=""
for list in $lists; do
    git diff --cached --quiet -- "$list" && continue
    old=$(git show "HEAD:$list" 2>/dev/null | counts)
    new=$(git show ":$list" 2>/dev/null | counts)
    while read -r name count; do
        [ -n "$name" ] || continue
        was=$(awk -v k="$name" '$1 == k { print $2 }' <<<"$old")
        if [ -z "$was" ] || [ "$count" -gt "$was" ]; then
            raised="$raised $list:$name"
        fi
    done <<<"$new"
done
[ -z "$raised" ] && exit 0
grep -Eq '^ratchet-raise: .+' "$1" && exit 0
echo "ratchet raised without a 'ratchet-raise: <reason>' line:$raised" >&2
exit 1
