# PM todo (GTD; owner 12-04 13:07: plan, delegate, self-optimize)
Format: `- [MM-DD ]HH:MMZ what | who | reminder`. tools/todo.py check runs on every log commit;
the hook prints DUE NOW after each compaction and on each prompt. Someday: backlog.md. Done: prune daily.

## Inbox
- 12-12 mc-remote-cause: trunk-watch and land.sh should keep mc-remote.log and /tmp/mc-remote.*/{typed.png,chora.log,fake/calls.log} on a red (harness landing, full gate); candidate B (wpctl kill, volume.rs:31) waits for a kept calls.log | PM
- 12-11 flake rows missing for the 076f9684 landing gate (acts-tiling, construct-extra, screencast green alone; xp-readable-flake wrote none): ask trunk-watch to file them if its run on 076f9684 repeats them | PM
- demo/tour/launch.py:17 hardcodes BIN=target/debug: release takes impossible (take-metrics); make it env-driven in a demo lane | PM
- 12-08 PM box disk 3.6 G free stopped the gate (needs 6 G): land.sh keeps its worktree target (7.2 G) beside lane worktrees; one target per landing, remove lane targets after (friction) | PM
- pull cell red 2x in full gate on a 4-core lane box (panel-env), green alone 514 s: flakes ledger, load | PM
- 12-07 sh-70 cube co-79 red 6/6 alone on 932e1052d+5f2482157 (lane container), green in demo-gate-r1: first item of the resume (cargo build --workspace, rerun cube) | PM
- settings-dark-paths fails 3/3 with only cargo check (stale chora-voice binary); passes after cargo build --workspace (train-runner t183 02:34): gate should build the workspace first or check binary age | PM
- mc-remote chat-enter 1920x1080 flake (t180 run 1 step 69 "no field with a send label"; 3/3 alone; load) to flakes ledger | PM
- layout-dark-s flake (dark twin of sh-63, refused-give notice reads ''; xp-61-r1 gate, 3/3 alone) to flakes ledger | PM
- chora-kit volume::tests mixer test flaked once in co-majors-r2 run 3 (NoOutput for Level 30; 3/3 alone) to flakes ledger | PM
- ti-66 residual (press on bar strip leaves launcher open; needs core layer-press event) to backlog | PM
- qc4-1 COSMETIC (tiling close_when_left polls get_tags 150 ms) to known issues / backlog after rc | PM
- lever: --jobs 5 trial after flake-load-r1 (shard floor 2626 s at --jobs 4; CPU 45 % idle) | PM
- swarm-7 MINORs N3-N6, N7; r3 rows mc-67/68, ti-61/63/64, xp-54/55, mc-69, ti-62 (open: PM) into lane briefs after the MAJORs
- swarm-7 wave 1 MINORs xp-51, mc-64, mc-65, co-82 into ledgers; pointer leads withdrawn (act.py scale fault, fixed 891058e9)

## Next

## Waiting

## Scheduled

## Self-optimize
- 12-13 09:23Z (paused) hourly lane pulse (+ tokens.py, pace line, METER: list_events kinds rate_limit_event of a lane, seven_day utilization) (also list_events of train-runner): list_sessions children status_bucket vs Lanes, no blind hour between handbacks | PM
- 12-13 12:50Z (paused) selfcheck: act on critic 12-12 (PM cost 32 % of the week, opus; every MAJOR a red take check before its fix lane) | PM
- 12-13 12:50Z (paused) daily selfcheck | PM
