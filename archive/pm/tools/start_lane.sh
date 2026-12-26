#!/usr/bin/env bash
# Usage: tools/start_lane.sh briefs/<lane>.md
# Workflow r3 (design/workflow-r3/land-r2.md item 18). Refuses unless the brief is under briefs/,
# committed unchanged, named by a row of state.md's Lanes table, and has a Model line (opus or
# Fable with a reason), a Red on head line and a Base sha that is an ancestor of origin/<trunk>.
# The third brief whose Red on head names the same check id needs a Cause file that exists.
# Prints the create_session prompt (the brief, then lane-rules.md) and the start check to schedule.
# LOG_ROOT overrides the log worktree, CHORA_REPO the chora checkout; START_LANE_NO_FETCH=1 skips the fetch.
set -u
root="${LOG_ROOT:-$(cd "$(dirname "$0")/.." && pwd)}"
repo="${CHORA_REPO:-/home/user/chora}"
trunk="${TRUNK:-dev}"
brief="${1:-}"
die() { echo "start_lane: $*" >&2; exit 1; }
[ -n "$brief" ] || die "usage: start_lane.sh briefs/<lane>.md"
rel="${brief#"$root"/}"
case "$rel" in briefs/*.md) ;; *) die "$brief is not a briefs/*.md file" ;; esac
file="$root/$rel"
[ -f "$file" ] || die "$rel does not exist"
git -C "$root" ls-files --error-unmatch "$rel" >/dev/null 2>&1 || die "$rel is not committed"
git -C "$root" diff --quiet HEAD -- "$rel" || die "$rel has uncommitted changes (a brief is fixed at start)"
name="$(basename "$rel")"
awk '/^## /{on=($0 ~ /^## Lanes/)} on && /^\|/' "$root/state.md" | grep -qF -- "$name" \
  || die "no row of the Lanes table in state.md names $name"

model="$(grep -m1 -E '^Model: (sonnet|opus|Fable)' "$file")"
[ -n "$model" ] || die "$rel has no 'Model: sonnet|opus|Fable, effort low|medium|high (reason)' line"
case "$model" in
  "Model: opus"* | "Model: Fable"*)
    printf '%s' "$model" | grep -qE 'because .{12,}' || die "an opus or Fable lane needs 'because <reason>' in its Model line (rules 9)"
    grep -m1 '^budget:' "$root/state.md" | grep -qiE 'no new opus' && die "state.md budget line says no new opus today (rules 9)"
    ;;
esac

red="$(grep -m1 -E '^Red on head: .{8,}' "$file")"
[ -n "$red" ] || die "$rel lacks 'Red on head: <check id> red on <dev sha>' (rules 5: run the command on dev first)"

base="$(grep -m1 -oE '^Base: [0-9a-f]{7,40}' "$file" | cut -d' ' -f2)"
[ -n "$base" ] || die "$rel lacks 'Base: <sha on dev>'"
[ "${START_LANE_NO_FETCH:-}" = 1 ] || git -C "$repo" fetch -q origin "$trunk" 2>/dev/null
git -C "$repo" merge-base --is-ancestor "$base" "origin/$trunk" 2>/dev/null \
  || die "Base $base is not an ancestor of origin/$trunk (rules 5: base on dev; no stacked branch)"

check="$(printf '%s' "$red" | sed -E 's/^Red on head: *//' | awk '{print $1}' | tr -d ',;:')"
same=0
for other in "$root"/briefs/*.md; do
  [ "$other" = "$file" ] && continue
  o="$(grep -m1 -E '^Red on head: ' "$other" | sed -E 's/^Red on head: *//' | awk '{print $1}' | tr -d ',;:')"
  [ "$o" = "$check" ] && same=$((same + 1))
done
case "$check" in none | unproven) same=0 ;; esac
if [ "$same" -ge 2 ]; then
  cause="$(grep -m1 -E '^Cause: ' "$file" | sed -E 's/^Cause: *//' | awk '{print $1}')"
  [ -n "$cause" ] || die "$rel is brief $((same + 1)) on $check: it needs 'Cause: <file>' from a read-only cause lane (rules 5)"
  [ -f "$root/$cause" ] || die "Cause file $cause does not exist"
fi
[ -f "$root/lane-rules.md" ] || die "lane-rules.md is missing in $root"

lane="${name%.md}"
echo "$model  -> pass model and effort to create_session"
echo "PROMPT (pass all of it to create_session):"
echo "You are a build lane of the chora session (PM session_016iS3kLFcYmUQ3S8Zp7sDaN, your parent). Your brief is $rel on claude/session-log, followed by the lane rules; both are below. Follow them exactly, in this same turn, until done or blocked."
echo
cat "$file"
echo
cat "$root/lane-rules.md"
echo "END PROMPT"
echo "send_later delay_minutes=6: Start check of $lane: is the worker running, did it read $rel, any error in its first turns? PENDING after 15 min: recreate once with the same brief; no scope message."
