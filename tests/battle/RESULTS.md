# Results of the 0.6 review loop and battle test (2026-10-19/20)

Review: `git diff v0.5.4..HEAD`, seven round reports in
`target/review-loop/round-*.md`, each audited (session JSONL: diff calls,
no repo mutations). Two consecutive CLEAN rounds closed the phase.

Fixes that came out of it (all on `dev`, nothing pushed):

- `2c2125e` fix(transaction): re-check the remove target at the end of a wait
- `683145f` fix(headless): cap the live virtual outputs at 16
- `6d492ab` fix(protocols): drop early surface requests beyond 64
- `77db138` fix(choractl): let clients up go on past a name in its grace time
- `1dbc003` test(probe): ask for server-side decorations with --server-deco

Battle: four passes of W1-W8; pass 3 and 4 were clean (THE END per TODO).
One finding: "tag moves landed on 3 windows" — proven a harness race by a
unit test over the tiling core (fix.log), the workflow tolerance is >= 3.
Everything else green, including 40 windows through 108 layout changes,
50 hotplug rounds and 20 plugin restarts, snake at 16.4 tick/s, the
17th-connection refusal, the watchdog as the de-facto node limit at
~14.6k nodes, and every sandbox escape attempt refused.

Design friction with API/doc consequences: see [FRICTION.md](FRICTION.md).

# 0.7 battle re-run (2026-10-21 .. 2026-10-23)

Same W1-W8 suite, rebuilt on the 0.7 primitives (`choractl wait`,
`input.inject` dry run and `hold`, compact `spawn`). Driver
`tests/battle/battle.sh` under the `local-pi-session` heartbeat.

Two consecutive passes with no new distinct finding closed the phase.
W5 reproduced its stress finding in the first of those passes; the
finding title was already known and judged, so the pass still counted
clean under the distinct-title judge (see FRICTION backlog).

- harness: `b6f00af` (wait the WM handoff after drags, first-block
  parse), `79f74b6` (fix agents got starved by stdin hijack)
- product: `a55a764` fix(ipc) - a refused client reads its error line
- open, by judgement not by time: silent core death after the budgets
  probe under load, W7 tiling silent after SIGUSR1, watchdog
  tolerance against stress clients -> FRICTION.md

# prep-0.8 validation (2026-10-24)

Branch `prep-0.8` = `dev` + `b3a6d84` (WM plugins reconnect after the
emergency reset). Full battle suite: two clean passes, THE END at
02:56 UTC. W7 (SIGUSR1) passes without a finding for the first time;
the W5 stress finding did not appear at all on this branch.

# 0.8 agent read model (2026-10-24)

Plan `plans/0.8.md` on `dev`, nine tasks done, three open (see
`plans/0.8-report.md`). Battle suite after the last task: two clean
passes with zero new finding titles, THE END at 14:53 UTC. The open
0.7 findings (silent core death, snake stress) appeared nowhere; the
owner budget of D57 (`2e4934a`) is the likely reason. Ten more W5
iterations ran inside plan task T11, also clean.

## sim-long 2026-11-22

Plan slice 23 (SIM-LONG): W9, W10, W11, W12 and W16 one after another,
detached, on `7a6c0eb8` (build green: `cargo check` and `cargo build
--workspace`). Run 06:53:47Z to 09:58:47Z: **3 h 05 min**. Each pass
starts a fresh core, so no core ran longer than a pass (35 s to 3 min).
RSS and fds of the core and its plugins were sampled every 10 min
(44 rows; the raw csv stays out of git).

Passes per workflow:

| workflow | passes | rc 0 | rc 1 (core death) |
|---|---|---|---|
| W9 tiling | 18 | 18 | 0 |
| W10 xp | 18 | 18 | 0 |
| W11 mc | 18 | 18 | 0 |
| W12 cross | 18 | 0 | 18 |
| W16 voice | 17 | 17 | 0 |

W16 pass 18 did not start: the 3 h 05 min deadline came first.

RSS per session, linear fit of start and end values over the hours of the
run (`%/h` = slope relative to the mean; `in-session` = mean of
(end - start) / start, per session):

| workflow | process | sessions | start kB first -> last | start %/h | end kB first -> last | end %/h | in-session |
|---|---|---|---|---|---|---|---|
| W9 | chora | 18 | 161876 -> 154444 | -0.5 | 529496 -> 517204 | +0.9 | +236 % |
| W9 | chora-tiling | 18 | 11520 -> 11536 | -0.1 | 12628 -> 12708 | +0.0 | +9 % |
| W10 | chora | 18 | 147768 -> 144664 | -0.2 | 199308 -> 191496 | -0.1 | +31 % |
| W10 | chora-xp | 18 | 27096 -> 27224 | +0.0 | 39340 -> 23308 | +9.4 (see sl-6) | +19 % |
| W11 | chora | 18 | 144760 -> 138720 | -0.4 | 243728 -> 242224 | +0.1 | +73 % |
| W11 | chora-mc | 18 | 15012 -> 15136 | -0.0 | 31332 -> 31300 | -0.4 | +122 % |

W12 has no end values (the core dies before its end). W16 logs no RSS.

fds: one sample per process per tick, so no per-process fit is possible
(each pid appears once). Values seen: chora 25 (W9), 26 (W16), 37 (W11),
54 (W12, one sample); the plugins 5.

Deaths: **W12, 18 of 18 passes**: the core is aborted by its own hang
watchdog (SIGABRT). No other death in the run.

Stalls (a step over its bound, or the core watchdog acting):

- W12, 18 of 18: the 5000-nested-groups step took 15.0 s (its client
  timeout is 10 s); the 10000-creates transaction timed out.
- W10, 16 of 18: the core watchdog warns "frames are slow; no client
  alone reaches the owner budget; the watchdog drops all effects".

Findings:

- **sl-1** (W9, growth): chora RSS rises within each session, mean
  +236 % (154 MB to about 520 MB), in 18 of 18 sessions. The start RSS
  is flat over the run (-0.5 %/h), so the growth is not carried from one
  session to the next. A per-hour rate cannot be measured with sessions
  of 35 s. Log: `run-w9-pN.log`, "FINDING: w9: chora RSS grew from ...".
- **sl-2** (W11, growth): chora +73 % (139 MB to 243 MB) and chora-mc
  +122 % (15 MB to 31 MB) within each session, 18 of 18. Log:
  `run-w11-pN.log`, "FINDING: w11: chora RSS grew from ...".
- **sl-3** (W12, death): the core dies in 18 of 18 passes. Sequence in
  the core log (`shots-w12-pN/chora-w12.log`; the repo copy
  `tests/battle/chora-w12.log` is overwritten per run): the 5000-nested-
  groups step takes 15.0 s; the 10000-creates transaction times out; a
  1 MiB line breaks the pipe; the next connect is refused. The core log
  shows "the main loop stalls ... (stalled 3 s)", then "the main loop
  hangs; the watchdog aborts chora with a core dump (stalled 30 s)", then
  SIGABRT. The cause is not pinned by these logs. The script also reports
  "a confined client got through a refusal" in 16 of 18 passes.
- **sl-4** (W16, breaks): nine voice-path findings in 17 of 17 passes:
  no restart of the tool process in the log; a tool call after the
  reload did not use the new `chora_mcp`; Alt+y and the key yes did not
  answer or change the setting (`a security setting waits for the user`);
  push_to_talk speech without the key reached the ASR; the turn did not
  end; the words said with the key held did not reach the LLM. No stall
  or death. Whether the fakes or the flow cause it is not decided here.
- **sl-5** (W10, stall): the core watchdog fires in 16 of 18 passes:
  "frames are slow; no client alone reaches the owner budget; the
  watchdog drops all effects load=197" (e.g. `shots-w10-p10/chora-w10.log`).
  No step timed out in those passes.
- **sl-6** (W10, growth above 5 %/h by the fit): chora-xp end RSS fits
  +9.4 %/h, but its raw end values fall from 39 MB to 23 MB, so this is
  not confirmed growth. Watch it on a longer run.
- **sl-7** (method): sessions last 35 s to 3 min, so a leak that shows
  only over hours inside one core cannot be seen here. Follow-up: one
  core kept alive for 3 h on the same host.
- **sl-8** (environment, noise): every core log has `sh: 0: cannot open
  /waybar/*.sh` (tag.sh, helper.sh, volume.sh): the bar config points at a
  missing directory. Not a core fault.

## soak r3 2026-11-23

Head `claude/soak-r3` `0e41f658` (script change; session head `1ec04694`). One core for the whole run, one session: chora-tiling on output HEADLESS-2, chora-mc with `--manage-windows` (restarted every 5th round), confined client box0. `SOAK_MIN=180 SAMPLE_S=600`, started 16:49:01 UTC, DONE 19:49:08 UTC. Rounds: 911. Each round ends every probe of the session with `end_probes` (sl-9 fix). Raw data, not in git: `/tmp/sim-long-r3/samples.csv` (per 600 s: RSS kB and fd count by pid), `/tmp/sim-long-r3/soak.run` (round log), `tests/battle/chora-soak.log` (core log).

Per process, first hour (samples at t <= 3600 s) against last hour (t >= 7207 s); fit is a least-squares slope over all samples.

| process | RSS first hour | RSS last hour | RSS fit per hour | fds first hour | fds last hour | fds fit per hour |
|---|---|---|---|---|---|---|
| chora (core) | 244.7 MB | 306.6 MB | +21.5 MB (about 7 % of the 291 MB sample mean) | 44 | 45 | +0.7 |
| chora-tiling | 13.9 MB | 14.0 MB | +0.1 MB (0.4 %) | 5 | 5 | 0.0 |
| chora-mc | 18.3 MB | 18.5 MB | +0.1 MB (0.5 %) | 5 | 5 | 0.0 |

Core round-end RSS (after every window is closed, the r2 measure): round 1 246 MB, round 911 208 MB, mean 237 MB, max 249 MB; each 100-round block 226 to 234 MB. Core fds at the samples: 30 to 63, the 63 at 6601 s; the r2 run went 32 to 1050.

- **Window count:** 0 probe windows open after `end_probes` in all 911 rounds (`soak: round N: windows open 0 after end_probes`); no "windows left after close" line.
- **Deaths:** none. Core pid 23635 alive to DONE; no "core gone" line; no "did not come back" line for the mc restarts.
- **Watchdog disconnects:** 0 (`-- watchdog lines: 0` at the end; grep for `watchdog|disconnect` in `tests/battle/chora-soak.log`: 0 lines).
- **Findings in the run file:** none.
- **Not in this run:** W10 (chora-xp) and W16 (voice), as in r2.

Verdict against the bar (growth at most 5 %/h with the window count flat):

- **sl-9** (r2 window and fd leak, the soak's own fault): closed. Windows are flat at 0 over 911 rounds and fds are flat (fit +0.7 per hour, 30 at the end). The r2 round-end growth (273 MB to 2.25 GB) does not recur: round-end RSS is 246 MB at round 1 and 208 MB at round 911.
- **sl-10** (new, sampled core RSS): open. The sampled fit is +21.5 MB/h, about 7 %/h, over the bar, with the window count flat. The sampled series is a sawtooth between 212 and 496 MB, so the rise rests on the peaks at 5401, 6601, 7801 and 8401 s. The round-end series does not rise. Whether the sampled peaks grow with the round count is not decided by this run: they recur at the sample instants, which fall at different round phases. A follow-up samples RSS at a fixed phase of the round (after the window close) and keeps the round count.

Chora-tiling and chora-mc are flat on both RSS and fds.

## soak r4 2026-11-23

Head `claude/soak-r4` `47da935a` (script change: settled and peak RSS per round; the report is in the next commit). One core for the whole run, one session: chora-tiling on output HEADLESS-2, chora-mc with `--manage-windows` (restarted every 5th round), confined client box0. `SOAK_MIN=180 SAMPLE_S=600`, started 20:31:16 UTC, DONE 23:31:18 UTC. Rounds: 1008. Raw data, not in git: the run file `soak.run` and `samples.csv` in the session scratchpad (`sim-long-r4/`), the core log `tests/battle/chora-soak.log` (git-ignored).

Per round, the run file has two RSS sets (kB) per process, chora, chora-tiling and chora-mc:

- **settled:** after `end_probes`, read only when no probe window is open (`settled RSS kB:`; `n/a` otherwise). Window count was 0 in all 1008 rounds, so every round has a settled value.
- **peak:** VmHWM of the process, reset at the round start by writing 5 to `/proc/PID/clear_refs` (the kernel sets the peak back to the current RSS), so VmHWM read at the round end is the peak of that round (`peak RSS kB (VmHWM since round start):`). Checked on this kernel: a 216 MB peak reset to the 11 MB current RSS.

Fits are least-squares slopes against the round number, converted to MB per hour at the run average of 336 rounds per hour (1008 rounds in 3 h). First hour = rounds 1 to 336, last hour = rounds 673 to 1008. The per-round time is assumed uniform.

| process | settled first h | settled last h | settled fit per hour | peak first h | peak last h | peak fit per hour |
|---|---|---|---|---|---|---|
| chora (core) | 249.4 MB | 258.0 MB | +4.2 MB (+1.7 % of the first-hour mean) | 479.6 MB | 474.9 MB | -3.6 MB (-0.7 %) |
| chora-tiling | 14.4 MB | 14.4 MB | 0.0 MB (0.0 %) | 14.5 MB | 14.5 MB | 0.0 MB (0.0 %) |
| chora-mc | 18.4 MB | 18.4 MB | 0.0 MB (0.0 %) | 18.4 MB | 18.4 MB | 0.0 MB (0.0 %) |

Other measures:

- **Core settled series** by 100-round block (mean, max): 246 / 310, 255 / 356, 250 / 357, 248 / 311, 249 / 311, 251 / 341, 255 / 327, 257 / 341, 253 / 311, 263 / 379, 260 / 295 MB (the last block is rounds 1001 to 1008). Means stay between 246 and 263 MB. The maxima are single-round excursions of 40 to 130 MB above the mean; they do not climb block by block.
- **Core peak series** by block (mean, max): 485 / 647, 477 / 615, 478 / 617, 479 / 615, 486 / 679, 482 / 639, 476 / 648, 480 / 646, 472 / 618, 469 / 615, 462 / 582 MB. No upward trend; the last block is the lowest mean.
- **Core fds** at the samples: 30 to 56 (the 30 at the start and at the end); fit +2.9 per hour. Flat.
- **Sampled RSS** (the 600 s samples, the r3 measure): core fit +18 MB per hour (first hour 241 MB, last hour 278 MB). The samples land at random round phases, so this fit follows the phase of the sample instants, not the growth of the process: the settled and peak series, measured at fixed phases, do not rise. The sampled measure is kept for the record only, and the verdict below does not use it.
- **Deaths:** none. Core pid 23613 alive to DONE; no `core gone` and no `did not come back` line.
- **Watchdog disconnects:** 0 (`-- watchdog lines: 0`; `grep -ci 'watchdog|disconnect' tests/battle/chora-soak.log`: 0).
- **Panics** in the core log: 0.
- **Findings in the run file:** none.
- **Probe windows:** 0 open after `end_probes` in all 1008 rounds; no `windows left after close` line.
- **Box0 client:** the 200 creates and the 200 removes returned ok in all 1008 rounds; the 1008 `box0 settings.set: refused` lines are the expected refusal (no `TOOK` line).
- **Not in this run:** W10 (chora-xp) and W16 (voice), as in r2 and r3.

Verdict against the bar (growth at most 5 %/h with the window count flat; design/rc.md row 9):

- **sh-36** (sampled core RSS rise: peaks or growth?): **closed.** The settled fit is +1.7 %/h, under the 5 %/h bar; the peak fit is -0.7 %/h, under the bar and flat after the first hour; the window count is 0 in every round. The round-end level is flat, and the rise in the sampled series came from where the sample instants fell in the round, as the r3 note suspected. The sampled measure stays phase-dependent and is not a verdict basis.

## sim-long r3 2026-11-28

Head `claude/sim-long-r3` at `f0c322cb` (t166 green). `cargo check --workspace` and `cargo build --workspace` (debug) green. Scripts: `sl3-runs.sh` (the driver: `fresh` for step 1, `keep` for step 2), `sl3_table.py` (tables and fits), and in `lib.sh` the marks `sl3_mark` and `sl3_settle`, plus the reuse of one core (`SL3_KEEP`). These are env-gated: without `SL3_CSV` and `SL3_KEEP` the workflows run as before.

Measure (bar, design/rc.md row 9): core RSS after every probe window is closed and a 30 s settle, against its start (the workflow's first `ready`, VmHWM reset there). Bar: at most start + 10 %, and no rise from run to run in one core. Every end row has 0 windows open at settle (`windows` column). Raw data, not in git: `/tmp/sim-long-r3/settle.csv` (one row per mark), `/tmp/sim-long-r3/fresh-w9-N.run`, `fresh-w11-N.run`, `keep-w9-N.run`, `keep-w11-N.run` (run logs), `driver.log`; core logs `tests/battle/chora-w9.log`, `chora-w11.log` and `chora-sl3.log` (git-ignored).

### Step 1: fresh core per run (MB)

| run | core start | core settled | end/start | core peak (VmHWM) | fds start/end | chora-mc start / settled |
|---|---|---|---|---|---|---|
| W9 run 1 | 153.1 | 190.8 | 124.6 % | 411.3 | 24 / 27 | - |
| W9 run 2 | 149.6 | 182.4 | 121.9 % | 377.2 | 27 / 27 | - |
| W9 run 3 | 150.5 | 182.6 | 121.4 % | 380.6 | 27 / 27 | - |
| W9 run 4 | 150.3 | 194.0 | 129.1 % | 365.5 | 27 / 27 | - |
| W9 run 5 | 150.2 | 178.2 | 118.6 % | 368.5 | 27 / 27 | - |
| W11 run 1 | 139.3 | 200.6 | 143.9 % | 233.6 | 20 / 25 | 18.9 / 29.4 |
| W11 run 2 | 134.0 | 201.0 | 150.0 % | 234.5 | 20 / 25 | 18.8 / 38.0 |
| W11 run 3 | 134.1 | 195.4 | 145.7 % | 228.8 | 20 / 25 | 18.8 / 29.4 |
| W11 run 4 | 133.8 | 195.5 | 146.2 % | 229.2 | 20 / 23 | 18.8 / 38.0 |
| W11 run 5 | 134.3 | 196.3 | 146.1 % | 229.0 | 20 / 25 | 18.8 / 29.4 |

W9: settled +19 to +29 % over start (mean +23 %). W11: settled +44 to +50 % (mean +46 %); chora-mc settled +55 to +100 %. All 10 runs fail the +10 % bar. Each run's own log holds only the workflow's `rss grew` findings (5 W9, 5 W11); watchdog lines 0 in all 10.

### Step 2: one core, rounds of W9 then W11 (MB)

| round | W9 start | W9 settled | W11 start | W11 settled | fds settled (after W11) |
|---|---|---|---|---|---|
| 1 | 169.0 | 178.8 | 178.8 | 253.7 | 28 |
| 2 | 253.7 | 251.4 | 251.4 | 265.9 | 32 |
| 3 | 265.9 | 256.5 | 256.5 | 277.5 | 35 |
| 4 | 277.5 | 272.4 | 272.4 | 290.3 | 39 |
| 5 | 290.3 | 283.4 | 283.3 | 302.9 | 42 |

Least-squares fit of the settled RSS across the 5 rounds: W9 settled +23.0 MB per round, W11 settled +12.3 MB per round (fds +3.5 per round, 28 to 45 at the last W11 settle). Windows 0 at every settle in all 10 passes, so open windows do not explain the rise. Within each pass the end is close to its start (W9 97 to 106 %, W11 106 to 142 %). Caveat: this is not the fresh-core setup. The shared core runs chora-mc and chora-tiling on two outputs; W11's hotplug step removes HEADLESS-1 (its `remove-output` fails from round 2 on), and the shared core logs 20 to 645 "frames are slow" lines (fresh runs: 0). W11 findings "mc lost its connection during panel.set floods" and "a long hud.say ends the connection of mc" appear in rounds 2 to 5 only. The rise is measured; its cause is not settled by this run.

### Verdicts

- **sl-1** (W9 growth): **open**. Settled +19 to +29 % over start in 5 fresh cores (bar +10 %); round-to-round +23 MB per round in one core.
- **sl-2** (W11 growth): **open**. Settled +44 to +50 % in 5 fresh cores, chora-mc +55 to +100 %; round-to-round +12 MB per round in one core.
- **sl-11** (new, W9, fresh cores): settled core RSS after close is 119 to 129 % of start. Look: W9 steps 1 to 7. Log: `/tmp/sim-long-r3/fresh-w9-N.run`, row in `settle.csv`.
- **sl-12** (new, W11, fresh cores): settled core RSS 144 to 150 % of start, chora-mc 19 MB to 29 to 38 MB. Look: W11 steps 1 to 8. Log: `/tmp/sim-long-r3/fresh-w11-N.run`.
- **sl-13** (new, one core, with the caveat above): round-to-round rise of settled core RSS (+23 MB W9, +12 MB W11 per round) and fds (+3.5 per round), with 0 windows at settle. Look: W9 then W11, 5 rounds. Log: `/tmp/sim-long-r3/keep-*.run` and `tests/battle/chora-sl3.log`. Not closed by r3: the shared-layout stalls are a second variable.

Gate `tests/merge-gate.sh --only pre-commit,ci-check` on this branch: **FAIL**, one check. `sleep-ratchet`: sleep-all is 930, the list holds 929. The one extra sleep is the 30 s settle in `sl3_settle` (lib.sh); the ratchet has no exception and `--update` does not raise, so the list needs a decision (raise by one with a reason, or lower one sleep elsewhere). Shellcheck, typos and the other pre-commit and ci-check steps pass. The 0.2 s window poll in `sl3_settle` was removed after the measurements; every end row had 0 windows, and the 30 s settle is the only wait.

## mem-settle r1 2026-11-28

Head `claude/mem-settle-r1` (on `0dee767d`, merged with the session head `96a54a72`). New measure tools: `render.stats` answers `held`, the counts of what the core holds (nodes, windows, layer textures and their kB, connections, the maps keyed by them) and the heap of all arenas from `mallinfo2` (in use, free, mmap). Every settle mark writes `<id>.proc` beside the csv: core RSS split (anon, file), fds by kind (`sl3_proc.py`) and `held`. The settle polls for 0 windows and a core RSS that moved at most 1 % (deadline 30 s) instead of sleeping 30 s. It ends foot as well as the probes, because mc starts a foot for its app scenes. In a kept core, W11 removes the output it added. Raw data, not in git: `/tmp/claude-0/.../scratchpad/{m1,m2,m3,r}`.

### Step 1: the cause, split (one W9 run each, fresh core)

| what | start | settled | owner / reading |
|---|---|---|---|
| core fds | 27 | 27 | same kinds: 3 eventfd, 2 eventpoll, signalfd, timerfd, memfds of the session's own clients (keymap, cursor, gdk, a shm pool), 3 wayland, 3 IPC (listener + 1 conn, 2 fds per conn) |
| core RSS | 152.6 MB | 183.4 MB | anon +27.4 MB, file +3.3 MB |
| heap live (in use + mmap) | 66.0 MB | 91.9 MB | +25.9 MB live; arena free +28.3 MB is trimmed (not resident) |
| `MALLOC_ARENA_MAX=2 MALLOC_TRIM_THRESHOLD_=0` | 152.5 MB | 177.3 MB | +24.8 MB: allocator settings do not remove it |
| held counts | - | - | all back at start, except `scene.nodes` and `scene.default_cameras` +1 per removed virtual output (D43 overlay root) |

Open and close 12 windows, 3 times in one core: live heap after close 79.0, 90.0, 83.2 MB (start 66.0); up and down, not cumulative. Frames keep rendering after the close (no texture waits for a render). The fake-core test `held_counts_return_to_start_after_the_windows_close` shows the core's objects back at start after 3 rounds of open/close and a client disconnect.

### Step 3: re-measure (`sl3-runs.sh`, 5 fresh runs each, then 5 rounds in one core)

| run | core start MB | core settled MB | end/start | fds start/end | mc start/end MB |
|---|---|---|---|---|---|
| W9 fresh 1..5 | 148.7 to 149.3 | 173.7 to 190.1 | 116.9 to 127.8 % (mean 122.2 %) | 27 / 27 | - |
| W11 fresh 1..5 | 132.8 to 133.4 | 189.0 to 191.7 | 142.1 to 143.8 % (mean 143.0 %) | 20 / 22 (3 to 5 IPC fds: a choractl conn still closing at the mark) | 18.9 to 19.0 / 35.1 to 38.0 |

| round (one core) | W9 settled MB | W9 live heap MB | W11 settled MB | W11 live heap MB | fds after W11 |
|---|---|---|---|---|---|
| 1 | 183.5 | 97.6 | 208.3 | 96.3 | 27 |
| 2 | 240.8 | 135.6 | 209.4 | 97.1 | 27 |
| 3 | 209.0 | 97.1 | 212.1 | 97.1 | 27 |
| 4 | 248.0 | 144.0 | 208.6 | 97.1 | 27 |
| 5 | 207.8 | 97.1 | 210.0 | 97.1 | 27 |

W11 rounds: +0.26 MB per round, live heap flat at 96.3 to 97.1 MB, fds flat at 27, mc flat at 34.2 to 34.5 MB. W9 rounds 2 and 4 are high because mc still showed W11's 300-panel scene at that mark (942 text nodes, 134 layer textures, 49.7 MB, plus a pending mc call). In rounds 3 and 5 mc showed a small scene (12 texts, 9.8 MB) and the core was back at 209.0 and 207.8 MB, so nothing piles up. A W9-only series in one core (`WFS=w9`, 5 rounds): settled 191.5, 191.1, 190.2, 185.9, 188.7 MB, live heap 92.2 to 100.7 MB, fds 28. Before the fixes to the series, r3's +12 to +23 MB per round came from one more foot window and one more 1280x800 output per W11 round: windows 0 to 3 and outputs 2 to 4 over 3 rounds, and fds +3 to 4 per round, all of them foot's (socket, shm pools, cursor).

**Verdicts:**
- No fd and no core object outlives its window. Every new fd belongs to a live client. The one count that grows is one overlay root plus one default camera per removed virtual output (D43 keeps them for the output's return, but headless names never return): +7 per W11 round, a few hundred bytes each. Named, not fixed (design question).
- W9 (sl-1, sl-11): the rise of a fresh core (+17 to +28 %) is a one-time warm-up of live heap outside the core's own objects (the GL stack). It does not repeat: flat over 5 rounds in one core. It is not allocator retention either: the arena settings leave it. Not a leak.
- W11 (sl-2, sl-12): the settled state is not the start state. mc shows its 300-panel scene (1888 nodes, 996 text nodes), the output is 1280x800 rather than 640x480, and RssFile is +20 MB of mapped fonts. In one core: +0.26 MB per round.
- Proposed bar (design/rc.md row 9, for the PM): compare a settled core to a settled core in the same state, not to the cold start. In one core, after round 1: settled RSS slope at most 1 MB per round over 5 rounds, fds flat, and `held` counts back at their values after round 1. The cold-start rise is a one-time allowance of at most +30 % (W9 max seen: 127.8 %).

## mem-settle r2 2026-11-29

Head `claude/mem-settle-r2` (on `9dd8eb21`, merged with the session head). Raw data, not in git: `/tmp/sl3-foot-red` (red, head before the fix), `/tmp/sl3-w11`, `/tmp/sl3-w9`, `/tmp/sl3-w9b`, `/tmp/sl3-cold` (`settle.csv`, `<id>.run`, `<id>.proc`). Tables: `tests/battle/sl3_slope.py <dir> w9|w11|cold`.

### rmsr1-1: the extra foot per W11 round

`end_probes` no longer ends foot; only the settle of a fresh run does (`SL3_CSV` without `SL3_KEEP`). W11 in a kept core counts the foot of the session; `sl3-foot.sh` runs N >= 3 kept rounds and fails on more than one.

- Red on head (old mc): round 1 `foot in the session: 1 processes, 1 windows`, round 2 `2 processes, 2 windows`; held round 1 → 2: `windows 1->2 scene.surfaces 1->2 foreign_toplevels 1->2`.
- Cause: `Mc::show` (plugins/chora-mc/src/show.rs, `launch_scene`) started the terminal again after a restart of mc (W11 step 7 restarts it 4 times). The restarted mc had lost `starting` and `launched`. The first foot was not its window. The core hands the windows of a client that goes to a connected window manager (D55, `execute_gone`), here tiling, and with the pointer on tiling's output a new window goes there in the first place (D72 pointer rule; token routing is planned for 0.10). Live (`choractl query app_id:foot`): both foot under `tc-s1` and `tc-s10`, owner tiling. Single-WM cores (fresh W11) lose it the same way: the free window comes back as a scene `foot` of its own.
- Fix: the group of a scene of the settings carries `meta` `app.pid` and `app.window`. The core keeps mc's groups over a restart, and `scene_commands` writes the meta on every build. The start reads them back: a window that comes back free goes to its scene, and an app that still runs counts as started until it ends. Fake-core tests: `a_restart_gives_a_scene_back_the_window_it_started`, `a_restart_starts_no_second_app_while_the_first_runs` (with a rebuild before the restart). Two earlier fix commits modelled a fake core that keeps a gone client's windows; they did nothing live and were taken out (`5f811448`).
- Green: `SL3_DIR=/tmp/sl3-w11 N=10 tests/battle/sl3-foot.sh`: `sl3-foot: PASS`, `1 processes, 1 windows` in all 10 rounds.

### rmsr1-2: N rounds in one kept core, mc on `agenda` before each mark

The settle waits at least 6 s (past `RESERVATION` 5 s) for two equal `held` snapshots without `heap.*` and RSS within 1 % (rmsr1-5). In a kept core it shows mc's `agenda` first. 0 `settle: ... still moving` lines in all runs.

W11, N=10 (mc + tiling, the foot of mc's terminal stays open: windows 1):

| round | core RSS MB | live heap MB | fds | windows | default cameras |
|---|---|---|---|---|---|
| 1 | 243.6 | 119.5 | 30 | 1 | - |
| 2 | 240.6 | 119.5 | 30 | 1 | 14 |
| 3 | 237.9 | 119.5 | 30 | 1 | 20 |
| 4 | 238.9 | 119.5 | 29 | 1 | 26 |
| 5 | 239.8 | 119.6 | 30 | 1 | 32 |
| 6 | 238.6 | 119.6 | 29 | 1 | 38 |
| 7 | 238.3 | 119.6 | 30 | 1 | 44 |
| 8 | 241.0 | 119.6 | 30 | 1 | 50 |
| 9 | 238.9 | 119.7 | 30 | 1 | 56 |
| 10 | 239.4 | 119.7 | 30 | 1 | 62 |

live heap slope rounds 2..10: +0.023 MB/round, 95 % upper bound +0.029 MB/round (n=9). fds 29 or 30 (rounds 4 and 6: 29).

W9, N=10:

| round | core RSS MB | live heap MB | fds | windows | default cameras |
|---|---|---|---|---|---|
| 1 | 185.4 | 92.8 | 28 | 0 | - |
| 2 | 185.8 | 92.9 | 28 | 0 | 4 |
| 3 | 187.5 | 92.9 | 28 | 0 | 5 |
| 4 | 195.6 | 99.6 | 28 | 0 | 6 |
| 5 | 187.9 | 94.2 | 28 | 0 | 7 |
| 6 | 189.5 | 94.5 | 28 | 0 | 8 |
| 7 | 188.8 | 95.0 | 28 | 0 | 9 |
| 8 | 188.9 | 96.1 | 28 | 0 | 10 |
| 9 | 190.4 | 95.1 | 28 | 0 | 11 |
| 10 | 191.1 | 96.1 | 28 | 0 | 12 |

live heap slope rounds 2..10: +0.219 MB/round, 95 % upper bound +0.856 MB/round (n=9). The bound is over 0.5 because single rounds jump +3 to +7 MB and fall back the next round (4, and 10 in the run below). W9, N=25 in a second kept core: live heap 92.7 to 100.2 MB, fds 28; live heap slope rounds 2..25: +0.053 MB/round, 95 % upper bound +0.155 MB/round (n=24). No trend: not a leak.

Held counts from round 2: equal except `scene.default_cameras` and `scene.nodes`, +1 per W9 round and +6 per W11 round, one per removed virtual output (D43 overlay root and default camera, rmsr1-4, out of scope).

### Cold rise split (`sl3-runs.sh cold`: a fresh core as W9, tiling alone)

| mark | live heap MB | step MB | RssAnon MB | RssFile MB | texts.nodes | layers.texture_kb | fds |
|---|---|---|---|---|---|---|---|
| start | 65.5 |  | 51.4 | 91.2 | 0 | 0 | 27 |
| text | 64.4 | -1.1 | 51.7 | 92.9 | 1 | 0 | 27 |
| text-gone | 65.2 | +0.8 | 51.7 | 92.9 | 0 | 0 | 27 |
| window | 128.8 | +63.6 | 112.4 | 93.1 | 0 | 37779 | 29 |
| layer | 112.9 | -15.9 | 128.3 | 93.1 | 0 | 37779 | 29 |
| window-gone | 69.5 | -43.4 | 56.2 | 93.2 | 0 | 0 | 27 |
| W9 round 1 end | 99.3 | +29.8 | 86.2 | 96.2 | 0 | 0 | 27 |
| W9 round 2 end | 95.8 | -3.6 | 92.1 | 96.2 | 0 | 0 | 27 |

Core RSS: start 150.8, after one text node 152.7, one window shown 217.2, its offscreen layer 233.0, all closed 157.5, W9 round 1 end 190.5 (+26.3 %), round 2 196.5 MB. Fonts: about 0 MB of live heap on the first text node (the font database loads on its own thread at the core start, text.rs; RssFile +1.7 MB). GL: a shown window holds +63.6 MB of live heap (37.8 MB of layer textures). After it closes, +4.0 MB stays (GL state of the first frames). The rest of W9 round 1 adds +29.8 MB (12 windows at once, a third output, 5 tiling restarts), and round 2 takes back 3.6 MB. mc scene (kept W11 core, round 1): RSS 169.6 → 243.6 MB (+43.6 %). Of that, live heap +36 MB, layer textures 7.0 → 32.2 MB (4 → 14 layers: mc's scene and the foot window), RssFile +18 MB (fonts of mc's text).

### Target bar (review r1, not in rc.md)

| item | W9 | W11 |
|---|---|---|
| >= 10 rounds | met (10 and 25) | met (10) |
| held minus heap/layers/texts equal from round 2 | not met: `scene.default_cameras`/`scene.nodes` +1 per round (D43, rmsr1-4) | not met: +6 per round (D43, rmsr1-4) |
| live-heap slope <= 0.25 MB/round | met: +0.219 (N=10), +0.053 (N=25) | met: +0.023 |
| 95 % bound <= 0.5 | not met at N=10 (+0.856), met at N=25 (+0.155) | met: +0.029 |
| fds equal | met: 28 | not met: 29 or 30 |
| cold <= +30 % once | met: RSS +26.3 % (fresh W9 core) | not met: +43.6 % (kept core with mc's scenes and the foot) |

## mem-settle r3 2026-11-29

Head `claude/mem-settle-r3` (on `cbd95989`, merged with the session head `68a14dad`). Raw data, not in git: `/tmp/sl3r3-w9`, `/tmp/sl3r3-w11` (`settle.csv`, `<id>.run`, `<id>.proc`); A/B of the W11 hotplug findings: `/tmp/ab-new`, `/tmp/ab-old`, `/tmp/ab-mc`. Tables: `tests/battle/sl3_slope.py <dir> w9|w11`.

### rmsr2-2: held from round 2 (`WFS=w9 N=10` and `WFS=w11 N=10`, `sl3-runs.sh keep`)

The headless `output.remove` now forgets the output in the scene: its default camera goes at once, and its overlay root goes once the clients removed their nodes on it. `HEADLESS-n` counts up and never comes back; a tty connector (replug) and a `VIRTUAL-n` slot can, and keep both (D43).

W9, N=10:

| round | core RSS MB | live heap MB | heap in use MB | heap mmap MB | fds | windows | held keys off round 2 |
|---|---|---|---|---|---|---|---|
| 1 | 189.2 | 93.0 | 58.9 | 34.0 | 28 | 0 |  |
| 2 | 196.2 | 100.4 | 59.2 | 41.1 | 28 | 0 |  |
| 3 | 191.7 | 94.7 | 59.6 | 35.1 | 28 | 0 | none |
| 4 | 190.4 | 94.7 | 60.8 | 33.9 | 28 | 0 | none |
| 5 | 195.1 | 95.7 | 60.8 | 34.9 | 28 | 0 | none |
| 6 | 196.3 | 94.7 | 59.7 | 35.1 | 28 | 0 | none |
| 7 | 198.3 | 94.7 | 59.6 | 35.1 | 28 | 0 | none |
| 8 | 190.4 | 94.7 | 59.8 | 34.9 | 28 | 0 | none |
| 9 | 194.2 | 94.6 | 59.7 | 34.9 | 28 | 0 | none |
| 10 | 213.6 | 115.1 | 61.8 | 53.3 | 28 | 0 | none |

live heap slope rounds 2..10: +0.966 MB/round, 95 % upper bound +3.013 MB/round (n=9). Round 10 holds one mapping of +18.4 MB (`heap.mmap_kb` 35748 → 54580) at its mark; round 2 one of +6 MB that is gone in round 3. `heap.in_use_kb` stays at 59.2 to 61.8 MB. As in r2 (single rounds +3 to +7 MB that fall back), a jump in the last round cannot fall back within N=10.

W11, N=10 (mc + tiling, the foot of mc's terminal stays open):

| round | core RSS MB | live heap MB | fds | windows | held keys off round 2 |
|---|---|---|---|---|---|
| 1 | 244.4 | 119.9 | 30 | 1 |  |
| 2 | 240.5 | 119.9 | 30 | 1 |  |
| 3 | 240.1 | 119.9 | 30 | 1 | none |
| 4 | 240.9 | 119.9 | 30 | 1 | none |
| 5 | 241.5 | 119.9 | 30 | 1 | none |
| 6 | 241.8 | 119.9 | 30 | 1 | none |
| 7 | 241.1 | 119.9 | 30 | 1 | none |
| 8 | 243.2 | 119.9 | 30 | 1 | none |
| 9 | 240.6 | 120.0 | 30 | 1 | none |
| 10 | 240.3 | 120.0 | 30 | 1 | none |

live heap slope rounds 2..10: +0.015 MB/round, 95 % upper bound +0.024 MB/round (n=9).

Held minus heap/layers/texts: equal from round 2 in both (r2: `scene.default_cameras` 4 → 12 over W9 and 14 → 62 over W11).

W11 findings in the kept core: `mc owns 0 of 8 app windows after 4 restarts` (10/10), `remove-output HEADLESS-1 failed` (rounds 2 to 10), as in r2. Also `scene.show refused with only HEADLESS-3` (round 1) and `output frozen: same picture after after-hotplug` (5 of 10 rounds). A/B with `WFS=w11 N=2`: both also show with the core fix taken out (`/tmp/ab-old`) and with the mc fix taken out (`/tmp/ab-mc`), so neither fix causes them. The refusal is a timeout: mc answers the call after 10 s (`chora-mc: no call 355 waits for this connection`), busy with its rebuild on the output that stays.

### Target bar (review r1, not in rc.md)

| item | W9 | W11 |
|---|---|---|
| >= 10 rounds | met (10) | met (10) |
| held minus heap/layers/texts equal from round 2 | met | met |
| live-heap slope <= 0.25 MB/round | not met at N=10: +0.966 (one +18.4 MB mapping in round 10; r2 N=25 +0.053) | met: +0.015 |
| 95 % bound <= 0.5 | not met at N=10: +3.013 | met: +0.024 |
| fds equal | met: 28 | met: 30 |
| cold <= +30 % once | not rerun (r2: +26.3 % on a fresh W9 core) | not rerun (r2: +43.6 % kept, rmsr2-5) |
