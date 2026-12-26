# PM procedures (injected after compaction with rules, routines, state)

Identity: git -c user.name="Marcel Arpogaus" -c user.email="38564291+MArpogaus@users.noreply.github.com".
Trunk: dev (owner 12-08). main: release only.

1. Log commit. Fetch and merge origin/claude/session-log; commit; push HEAD:claude/session-log (reject: fetch, merge, push).
Guard: check_log.py (sizes; state lines <= 300 chars; Now <= `date -u`; the budget line names tokens.py HH:MM).

2. Lane start. Run the one command on dev first: green means no brief. Brief: Model line (opus or Fable "because <reason>"); `Red on head: <check id> red on <dev sha>`; `Base: <sha on dev>`; the command; Done when; at most 5 files to read, with line ranges; the third brief on one check id needs `Cause: <file>`; a later-beat demo red uses the full take, never `--beats N` alone. No Rules text: start_lane.sh adds lane-rules.md. Then: Lanes row -> commit, push -> git push origin <fullsha>:refs/heads/claude/X -> tools/start_lane.sh -> create_session(source_url https://github.com/MArpogaus/chora, source_revision claude/X, model claude-sonnet-5-5 | claude-opus-5-5, effort, tags ["chora-lane"], prompt = what start_lane.sh prints). PENDING after 15 min: recreate once.
Guard: start_lane.sh.

3. Land (by the lane; the PM never merges). tools/land.sh merges the lane into origin/dev as one --no-ff commit; runs the fast tier plus the tests/cells-for.sh cells (core or harness paths: the full gate); green: push HEAD:dev and append the run to reports/gate-runs.tsv. dev moved: redo the merge, rerun the fast tier and the cells the dev delta shares; 3 tries. Handback: lane-rules.md 10.
Guard: land.sh (refuses another target, a SKIP, a ratchet raise or a removed check without a finding id).

4. Trunk red (the trunk-watch runner; an hourly cron wakes it). tools/trunk-watch.sh: the newest dev head without a full run in gate-runs.tsv; full gate with --keep-going as a tracked background task, polled in the same turn; each red rerun alone once (green: a flake row in findings/shared.md). A real red: `git bisect --first-parent` from the last full-green head with `--only <red steps>`; `tools/land.sh --revert <landing>`; a findings row; messages to lane and PM. The lane relands: revert the revert, red check first, fix, land. A cell with two flake rows in 7 days: a fix lane before any MINOR.
Guard: trunk-watch.sh; the pulse (new heads and no full run for 6 h: alarm).

5. Review, take, release. No per-lane review (owner 12-04); one review loop (dev-conventions 4) before the demo record and the rc. A take: a full-green dev head; the PM reads the 2 fps frame sheet; 2 opus judges. Release: freeze landings; rc 3; `cz bump` on dev; CI PR dev -> main; merge; tag (the owner pushes it).
Guard: gate-runs.tsv; manual.

6. Ids. Status page: status/index.html -> publish with url=https://claude.ai/artifact/GXmcSEwuzRMXF1QiyUXHFe (always pass url). PM pulse trig_011UMxwYQRqwjHmDdYnz6mQa (hourly). Transcript: /root/.claude/projects/-home-user/.
Guard: manual.
