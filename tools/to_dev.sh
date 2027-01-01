#!/bin/bash
# to_dev.sh SHA: pushes a commit of the session branch to dev, and only one that is tested.
# It refuses unless the runs `ci`, `gates` and `pre-commit` of exactly this commit on the session branch are all
# completed and green (RULES.md), dev can go forward to it, each author is the owner, each changed line stood in front of the
# session (tools/swarm/unread.py; read the lines it lists, then start again), and pre-commit is clean over all files.
set -eu
branch=ccr-972cd62a-5ol6rp
sha=$(git -C /home/user/wt/fix rev-parse "$1^{commit}")
runs=$(gh api "repos/MArpogaus/chora/actions/runs?head_sha=$sha&branch=$branch&per_page=50" \
    -q '.workflow_runs[] | [.name, .status, .conclusion] | @tsv')
for name in ci gates pre-commit; do
    grep -qP "^$name\tcompleted\tsuccess$" <<<"$runs" || { echo "refused: $name of ${sha:0:9} is not green yet"; echo "$runs"; exit 1; }
done
if grep -vP "\tcompleted\tsuccess$" <<<"$runs"; then echo "refused: a run of ${sha:0:9} is open or red"; exit 1; fi
cd /home/user/wt/push
git fetch -q origin dev
git merge-base --is-ancestor origin/dev "$sha" || { echo "refused: dev has commits that ${sha:0:9} lacks"; exit 1; }
if git log --format='%an' "origin/dev..$sha" | grep -vx 'Marcel Arpogaus'; then echo "refused: a commit has another author (RULES.md)"; exit 1; fi
unread=$(python3 -I "$(dirname "$(readlink -f "$0")")/swarm/unread.py" "origin/dev..$sha" 2>/dev/null) ||
    { cut -c1-240 <<<"$unread"; echo "refused: lines that nobody read, in /tmp/xr/unread.json"; exit 1; }
git checkout -q --detach "$sha"
out=$(CARGO_TARGET_DIR=/tmp/claude-0/ct/target CARGO_INCREMENTAL=0 pre-commit run --all-files 2>&1) ||
    { log=$(mktemp /tmp/to_dev.XXXXXX); echo "$out" >"$log"; grep -v "Passed\|Skipped" <<<"$out" | cut -c1-300 | head -30; echo "refused: pre-commit, all of it in $log"; exit 1; }
git push origin "$sha:dev" 2>&1 | tail -1
