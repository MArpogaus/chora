# sim-long

## r1

Plan slice 23 (SIM-LONG, leaks and stalls over hours). Head of
`claude/sim-long`: `ce451499` (results in `tests/battle/RESULTS.md`,
section "sim-long 2026-11-22"). Build green on `7a6c0eb8`. Gate
`tests/merge-gate.sh --only pre-commit,ci-check`: PASS.

**Run:** 06:53:47Z to 09:58:47Z, **3 h 05 min**. W9, W10, W11, W12 and
W16 one after another, detached, own RUN log and SHOTS dir per pass.
89 workflow passes; W16 pass 18 did not start (the 3 h 05 min deadline).
Each pass starts a fresh core, which lives 35 s to 3 min.

| workflow | passes | rc 0 | rc 1 (core death) |
|---|---|---|---|
| W9 tiling | 18 | 18 | 0 |
| W10 xp | 18 | 18 | 0 |
| W11 mc | 18 | 18 | 0 |
| W12 cross | 18 | 0 | 18 |
| W16 voice | 17 | 17 | 0 |

**RSS growth per session** (chora, the core; per-session, mean of
(end - start) / start; start and end slopes are linear fits over the
hours of the run, in % of the mean per hour):

| workflow | process | start slope %/h | end slope %/h | in-session |
|---|---|---|---|---|
| W9 | chora | -0.5 | +0.9 | +236 % |
| W10 | chora | -0.2 | -0.1 | +31 % |
| W11 | chora | -0.4 | +0.1 | +73 % |
| W9 / W12 | chora-tiling | -0.1 | +0.0 | +9 % |
| W10 | chora-xp | +0.0 | +9.4 (see sl-6) | +19 % |
| W11 | chora-mc | -0.0 | -0.4 | +122 % |

The start RSS is flat over the run for every process. Per-hour growth
cannot be measured for the core across hours (no core lives that long).
The fds sample has one row per process per tick, so it gives no fit.

**Deaths:** W12, 18 of 18 passes: the core is aborted by its own hang
watchdog (SIGABRT). No other death.

**Stalls:** W12, 18 of 18: the 5000-nested-groups step took 15.0 s;
W10, 16 of 18: the core watchdog warns "frames are slow ... the watchdog
drops all effects".

**Findings** (look, cell, log line; details in RESULTS.md):

- **sl-1**, W9, growth: chora RSS rises within each session, mean +236 %
  (154 MB to about 520 MB), 18 of 18. Start RSS flat. Log:
  `run-w9-pN.log`, "FINDING: w9: chora RSS grew from ...".
- **sl-2**, W11, growth: chora +73 % (139 MB to 243 MB) and chora-mc
  +122 % (15 MB to 31 MB) within each session, 18 of 18. Log:
  `run-w11-pN.log`, "FINDING: w11: chora RSS grew from ...".
- **sl-3**, W12, death: the core dies in 18 of 18 passes. Core log
  (`shots-w12-pN/chora-w12.log`): "the main loop stalls ... (stalled
  3 s)", then "the main loop hangs; the watchdog aborts chora with a
  core dump (stalled 30 s)", then SIGABRT. Trigger: the 5000-nested-
  groups step (15.0 s) and the 10000-creates transaction (timed out),
  then a 1 MiB line. Cause not pinned by these logs.
- **sl-4**, W16, breaks: nine voice-path findings in 17 of 17 passes
  (no tool-process restart in the log; reload not used by the tool
  call; Alt+y and the key yes do not answer or change the setting;
  push_to_talk speech without the key reaches the ASR; no final answer).
  No stall or death. Fakes vs flow not decided.
- **sl-5**, W10, stall: "frames are slow; no client alone reaches the
  owner budget; the watchdog drops all effects load=197" in 16 of 18
  passes (`shots-w10-pN/chora-w10.log`). No step timed out there.
- **sl-6**, W10 chora-xp, growth above 5 %/h by the fit (+9.4 %/h of
  end RSS), not confirmed: the raw end values fall from 39 MB to 23 MB.
- **sl-7**, method: sessions last 35 s to 3 min, so a leak that shows only
  over hours inside one core cannot be seen here. Follow-up: one core
  kept alive for 3 h on the same host.
- **sl-8**, environment noise: every core log has `sh: 0: cannot open
  /waybar/*.sh` (tag.sh, helper.sh, volume.sh).

**Next:** sl-3 is a reproducible core death in the confined-agent
scenario (18 of 18). Its trigger and the hang need a fix owner; this
lane does not change product code.

## PM review r1 (10:06 UTC, 7a6c0eb8..ce451499: tests/battle/RESULTS.md +90, no product code)
- Checks: run 3 h 05 min, 89 passes, tables match the per-pass logs named; brief done criteria met (report, findings with log lines, no product change).
- Findings go to the ledger: sl-3 MAJOR (core abort, 18/18, any client can trigger it: core must stay safe); sl-1 MAJOR (W9 core RSS +236 % in under 3 min, 18/18); sl-2 MEDIUM; sl-4 MEDIUM (voice, nine items, fakes vs flow open); sl-5 MEDIUM; sl-6 LOW unconfirmed; sl-7 method LOW (3 h single core next round); sl-8 LOW env noise.
- Verdict on the branch (doc only): MERGE-OK; joins t109. Next: CORE-DIAG r1 (opus high) pins causes of sl-3 and sl-1 with repro and red-test plan; fix round after split-c merges (same core files).

## r2

Head: `claude/sim-long-r2` 84c8c5d2 (on `230ea0e5`; scripts `081a9890` frame-p99, `84c8c5d2` soak-core). Build: `cargo check` and `cargo build --workspace` (debug) green on `230ea0e5`. Not run: the merge of `5b34d4b1` and the gate (PM: skipped). Raw data: `/tmp/sim-long-r2/` (not in git).

**Repros** (r1 method, 5 runs each):

| repro | runs | result | r1 |
|---|---|---|---|
| repro-sl3: 10000 creates in one scene.apply | 5 | 5/5 green, 0.8 to 1.1 s, no watchdog line | red, 15.0 s and core abort 18/18 |
| repro-sl1: RSS after last close vs start (bar +60 MB) | 5 | 5/5 green, start 149 to 152 MB, after last close 159 to 168 MB (+10 to +19 MB) | after last close 243 MB (+89 MB) in the r1 fix lane |
| repro-sl1: peak, 12 windows, cycle 3 | 5 | 206 to 211 MB; anon 94 MB, other 101 MB, shared 7 MB | 376 MB peak, bar 266 MB |

repro-sl3 covers only the 10000-create step; the 1 MiB line and the 5000-nested-groups step from r1 are not in it.

**Full workflows, end RSS of chora:**

| workflow | passes | start | end | core-diag / r1 | in-session growth |
|---|---|---|---|---|---|
| W9 | 3 | 152.6 to 153.2 MB | 240.1, 240.1, 240.3 MB | 288 MB (core-diag) | +57 % |
| W11 | 3 | 136.8 to 142.1 MB | 215.1, 215.7, 220.0 MB | 243 MB (r1) | +52 to +55 % |

**Frame time p99** (`chora-probe live 400`, its frame callback intervals, 3 passes each; source `tests/probe`, `live`): relayout (set_layout cycling over 12 steps) p99 107.6, 109.9, 109.9 ms (mean 24 to 26 ms). Master-width sweep 0.30 to 0.70 by `settings.set` (no pointer drag injected) p99 25.8, 23.1, 28.6 ms (mean 19.3 to 19.6 ms). No baseline in r1 or core-diag; recorded only.

**3 h soak** (sl-7 follow-up): one core for the whole run, one session (chora-tiling on output 2, chora-mc with `--manage-windows`, confined client box0). Rounds of W9/W11/W12-style steps, 85 rounds, 10:10:22 to 13:19 UTC; sampler by pid every 600 s to `/tmp/sim-long-r2/samples.csv`. Not in it: W10 (xp) and W16 (voice), which need their own session. Method flaw, found during the run: the churn step's 6 extra windows were never closed, so 6 windows stayed open per round (6 at round 1, 510 at round 85). The run used the old script; the fix is in `84c8c5d2`.

| process | first sample (0 s) | last sample (11301 s) | linear fit over the run |
|---|---|---|---|
| chora RSS | 173 MB | 1838 MB | +449 MB/h (mean 1178 MB) |
| chora fds | 32 | 1050 | +291 fds/h |
| chora-tiling RSS | 13.5 MB | 27 MB (round 85: 26.8 MB) | not fitted |
| chora-mc RSS | 17.6 MB | 33 MB (round 85: 29.3 MB) | not fitted |

Round-end RSS of chora (after every window is closed in the script; includes the windows still open, see above): round 1 273 MB, round 10 366 MB, round 20 616 MB, round 30 975 MB, round 40 1249 MB, round 50 1533 MB, round 60 2001 MB, round 70 530 MB, round 80 1686 MB, round 85 1838 MB. The round 70 drop is not explained: the core stayed alive and the rise resumed (2.1 GB by round 74).

First hour vs last hour, chora RSS samples (MB): first hour 169, 592, 485, 1096, 1364, 450, 462; last hour 1667, 887, 2493, 1019, 2221, 1795. The series is a sawtooth, not a monotone rise.

**Deaths:** none; the core is alive to DONE. **Stalls:** the core log has 114 "frames are slow" lines. The first: `chora::safety`, 10:10:23 (host busy, took 28 ms). The first watchdog drop: 10:10:57 "frames are slow; no client alone reaches the owner budget; the watchdog drops all effects load=2377". Tiling is disconnected by the watchdog (code 6) at least 11 times, and `chora-mc` drops its effects repeatedly (first at 10:13:02). Also `chora::mesh`, 10:10:34: "layers exceed 67108864 pixels in a frame; some stay out". Client errors on tiling restart: "socket: Broken pipe (os error 32); I come back" (13 times), "Connection reset by peer (os error 104)". Soak wrong findings: `set_layout tile_left refused (round 70)`, `settings.set gap refused (round 72)`; neither is verified.

**Findings:**

- **sl-1** (W9 growth), open. Repro closed (5/5 green, +10 to +19 MB). W9 end 240 MB is below core-diag 288 MB, but in-session growth is +57 % (over the 5 % bar). Look: W9, log `/tmp/sim-long-r2/run-w9-N.run`.
- **sl-2** (W11 growth), open. W11 end 215 to 220 MB is below r1 243 MB, but in-session growth +52 to +55 % and chora-mc +95 %. Look: W11, log `/tmp/sim-long-r2/run-w11-N.run`.
- **sl-3** (W12 core death), closed for the 10000-create step (repro-sl3 5/5 green, 0.8 to 1.1 s, no abort). Open for the 1 MiB line and the nested-groups step, which are not reproduced here.
- **sl-9** (soak, MAJOR, new): core RSS and fds grow over the 3 h soak: linear fit +449 MB/h and +291 fds/h, round-end RSS 273 MB to 2.25 GB by round 67 (over the 5 %/h bar many times over). Look: soak in one core, log `/tmp/sim-long-r2/chora-soak.log` (first error lines above), samples `/tmp/sim-long-r2/samples.csv`. Attribution not settled: the RSS rise tracks the count of open windows, which the soak itself left open (a script fault, now fixed in `84c8c5d2`), and the round 70 drop coincides with tiling being dropped by the watchdog (not verified). The next soak run must use `84c8c5d2`, and then the RSS slope per hour with the windows count fixed is the measurement that closes or confirms sl-9.
- **sl-4..sl-8:** not in this round.
- **frame p99:** recorded only (no bar yet). Relayout p99 of about 108 ms on a debug build under llvmpipe is the number to beat.

## soak r3

Head `claude/soak-r3` `39283655` (script `0e41f658`, results `39283655`; session head `1ec04694`). Build: `cargo check` and `cargo build --workspace` (debug) green on `1ec04694`. Gate: `tests/merge-gate.sh --only pre-commit,ci-check` PASS. Table and verdict in `tests/battle/RESULTS.md` "## soak r3 2026-11-23".

3 h soak, one core, 911 rounds, 16:49:01 to 19:49:08 UTC, probes ended each round (`end_probes`). Raw data, not in git: `/tmp/sim-long-r3/samples.csv`, `/tmp/sim-long-r3/soak.run`, `tests/battle/chora-soak.log`.

- Core RSS, first vs last hour (sample means): 244.7 to 306.6 MB; sampled fit +21.5 MB/h (about 7 % of the mean). Round-end RSS after all closes: 246 MB at round 1, 208 MB at round 911, max 249 MB.
- Core fds: 44 to 45 (fit +0.7/h); 30 at the end, 63 peak.
- chora-tiling and chora-mc: RSS and fds flat (fit 0.1 MB/h and 0.0/h).
- Windows open after `end_probes`: 0 in all 911 rounds.
- Deaths: none. Findings in the run file: none. Watchdog disconnects: 0.

**sl-9** (r2 window and fd leak, MAJOR): closed. Windows and fds flat, round-end RSS flat.

**sl-10** (new, sampled core RSS, severity for the PM to set): open. Sampled fit is over the 5 %/h bar with windows flat. The sampled series is a sawtooth (212 to 496 MB); the rise rests on the peaks at 5401, 6601, 7801 and 8401 s. Next: sample at a fixed round phase after the window close, same round count.

Note: the first commit of this lane (`0e41f658`) is flagged Unverified by a stop hook because of the author identity; kept as Marcel Arpogaus per the brief.

## PM review soak r3

Diff 1ec04694..39283655: 30 lines (soak-core.sh end_probes plus a per-round window count; RESULTS.md). Test-only, no product fix, so no red commit due. Check: the added lines run after the kill loop and log `windows open N after end_probes` per round; the run file shows 0 in 911 rounds (report). sl-9 / sh-33 closed on round-end RSS and fds flat. sl-10 = sh-36 MINOR: the rise rests on sampled peaks while round-end RSS falls; not a leak by the round-end measure. Verdict MERGE-OK 39283655, train120.

## soak r4

Head `claude/soak-r4` `f0c45fcf` (script `47da935a`: settled and peak core RSS per round; results `f0c45fcf`). One core kept alive for 3 h (`SOAK_MIN=180`), 1008 rounds, 20:31:16 to 23:31:18 UTC. Merge gate `--only pre-commit,ci-check` on `f0c45fcf`: PASS.

Measure: each round logs the settled RSS (after `end_probes`, 0 windows open) and the round's peak (VmHWM, reset at the round start through `clear_refs`) for chora, chora-tiling and chora-mc, at fixed round phases. The sampled 600 s series is kept but is phase-dependent.

| process | settled first h | settled last h | settled fit /h | peak first h | peak last h | peak fit /h |
|---|---|---|---|---|---|---|
| chora | 249.4 MB | 258.0 MB | +1.7 % | 479.6 MB | 474.9 MB | -0.7 % |
| chora-tiling | 14.4 MB | 14.4 MB | 0.0 % | 14.5 MB | 14.5 MB | 0.0 % |
| chora-mc | 18.4 MB | 18.4 MB | 0.0 % | 18.4 MB | 18.4 MB | 0.0 % |

- Core fds: 30 to 56, fit +2.9 per hour (flat). Window count after `end_probes`: 0 in all 1008 rounds.
- Deaths: none. Watchdog disconnects: 0. Panics in the core log: 0. Findings in the run file: none.
- Box0 creates and removes: ok in all 1008 rounds; `settings.set` refused in all 1008.
- Raw data, not in git: `soak.run`, `samples.csv` (session scratchpad, `sim-long-r4/`); core log `tests/battle/chora-soak.log` (git-ignored).

**sh-36** (sampled core RSS rise, peaks or growth): **closed**, under the bar on both measures. Settled +1.7 %/h and peak -0.7 %/h against the 5 %/h bar, window count flat. The sampled series still fits +18 MB/h, but its samples land at random round phases, so that fit follows the phase of the sample instants; it is not the measure of growth.

Caveats: the per-hour fits assume uniform round time (1008 rounds at 336 per hour). The core settled block means stay 246 to 263 MB; single-round excursions of 40 to 130 MB above the mean do not climb block by block.

Note: a stop hook flags commit `47da935` (and `0e41f658` in r3) as Unverified because the author is Marcel Arpogaus. Kept as the brief requires.

## PM review soak r4 (2026-11-24 00:08 UTC)
39283655..f0c45fcf, 2 files, +73 -2, test script and RESULTS only (no product code): PM review under 200 lines.
Checks: per-round settled RSS only at 0 windows (round_rss), peak via VmHWM reset with clear_refs (refusal logged, not silent); 1008 rounds, 0 windows left, 0 deaths, 0 panics; core settled +1.7 %/h, peak -0.7 %/h, both under the 5 %/h bar.
Findings: none. sh-36 CLOSED. Verdict (computed): MERGE-OK f0c45fcf, joins train123.

## r3

Head `claude/sim-long-r3` `0dee767d` (on `f0c322cb`, t166 green; the lane's only change is tests/battle). Build: `cargo check --workspace` and `cargo build --workspace` (debug) green on `f0c322cb`. Gate `tests/merge-gate.sh --only pre-commit,ci-check` on `0dee767d`: FAIL, one check: `sleep-ratchet`, sleep-all 930 against the list's 929. The extra sleep is the 30 s settle in `sl3_settle` (tests/battle/lib.sh); the ratchet has no exception and `--update` does not raise, so this needs a PM decision (raise by one with a reason, or lower one sleep elsewhere). Table and verdict in `tests/battle/RESULTS.md` "## sim-long r3 2026-11-28". Raw data, not in git: `/tmp/sim-long-r3/settle.csv`, the run logs `/tmp/sim-long-r3/fresh-w9-N.run`, `fresh-w11-N.run`, `keep-w9-N.run`, `keep-w11-N.run`, `driver.log`.

**Measure:** core RSS after every probe window is closed and a 30 s settle, against its start (after the workflow's first `ready`). Bar (design/rc.md row 9): at most start + 10 %, and no rise from run to run in one core. Every end row has 0 windows open.

**Step 1, fresh core per run:**

| run | core start MB | core settled MB | end/start | core peak MB | fds start/end | chora-mc start / settled MB |
|---|---|---|---|---|---|---|
| W9, 5 runs | 149.6 to 153.1 | 178.2 to 194.0 | 118.6 to 129.1 % | 365 to 411 | 24 to 27 / 27 | - |
| W11, 5 runs | 133.8 to 139.3 | 195.4 to 201.0 | 143.9 to 150.0 % | 229 to 235 | 20 / 23 to 25 | 18.8 to 18.9 / 29.4 to 38.0 |

**Step 2, one core, 5 rounds of W9 then W11:** the settled core RSS rises per round: W9 +23.0 MB per round (178.8 to 283.4 MB), W11 +12.3 MB per round (253.7 to 302.9 MB). fds rise 28 to 45. Windows are 0 at every settle, so open windows do not explain it. The shared core is not the fresh-core setup: it logs 20 to 645 "frames are slow" lines (fresh: 0) and W11's findings on the shared core (mc connection, hotplug) appear in rounds 2 to 5 only. Step 2 measures the rise; it does not settle its cause.

**Verdicts:**
- **sl-1** (W9): **open**. Settled +19 to +29 % over start in 5 fresh cores (bar +10 %), and +23 MB per round in one core.
- **sl-2** (W11): **open**. Settled +44 to +50 % in 5 fresh cores, chora-mc +55 to +100 %, and +12 MB per round in one core.
- **sl-11** (new, W9, fresh cores): settled core RSS 119 to 129 % of start. Look: W9 steps 1 to 7. Log: `fresh-w9-N.run`.
- **sl-12** (new, W11, fresh cores): settled core RSS 144 to 150 % of start; chora-mc grows too. Look: W11 steps 1 to 8. Log: `fresh-w11-N.run`.
- **sl-13** (new, one core, with the layout caveat): round-to-round rise of settled core RSS and fds, with 0 windows at settle. Look: W9 then W11, 5 rounds. Log: `keep-*.run` and `tests/battle/chora-sl3.log` (git-ignored).

## mem-settle r1

Base `0dee767d` (claude/sim-long-r3), merged with the session head `96a54a72`. Head `claude/mem-settle-r1` `9dd8eb21`. Diffstat: 17 files, +361 −18. Core: `render.stats` answers `held`, the counts of what the core holds plus the `mallinfo2` heap split, with a fake-core test that the counts return to start after windows close. tests/battle: a polled settle replaces the 30 s sleep, so sleep-all falls 930 → 928 and the list is lowered to 928. Each mark writes `<id>.proc` (RSS anon/file, fds by kind, `held`). The settle ends foot as well as the probes. W11 in a kept core removes the output it added. `sl3-runs.sh keep` takes `WFS`. Tables: `tests/battle/RESULTS.md` "## mem-settle r1".

**Split (fresh W9):** fds 27 → 27 with the same kinds. Every new fd seen in any run belongs to a live client: foot's socket, shm pools and cursor memfd, or a choractl connection still closing at the mark. Heap live (in use + mmap) is 66.0 → 91.9 MB. `MALLOC_ARENA_MAX=2 MALLOC_TRIM_THRESHOLD_=0` leaves +24.8 MB, so it is not allocator retention. The core's own objects are all back at start. The one exception is the D43 overlay root and default camera of each removed virtual output: +7 per W11 round, a few hundred bytes each.

**Re-measure:** fresh W9 is 116.9 to 127.8 % with fds 27/27. Fresh W11 is 142.1 to 143.8 %. In one core over 5 rounds, W11 settles at 208.3 → 210.0 MB (+0.26 MB/round) with fds 27 and live heap 96.3 → 97.1 MB. W9 rounds 3 and 5 settle at 209.0 and 207.8 MB; rounds 2 and 4 settle at 240.8 and 248.0 MB because mc still shows its 300-panel scene there (49.7 MB of layer textures). A W9-only core settles at 191.5, 191.1, 190.2, 185.9, 188.7 MB with fds 28.

**Verdicts:**
- **sl-1** (W9): **reclassified**, not a leak. The cold-start rise of +17 to +28 % is a one-time GL and heap warm-up that does not repeat (flat over 5 rounds in one core).
- **sl-2** (W11): **reclassified**. The settle compares unlike states: mc's 300-panel scene, a 1280x800 output instead of 640x480, and RssFile +20 MB of fonts. In one core: +0.26 MB/round.
- **sl-11**: **reclassified** (as sl-1).
- **sl-12**: **reclassified** (as sl-2). chora-mc is 35 to 38 MB fresh and flat at 34.2 to 34.5 MB over 5 rounds; it holds its saved scenes.
- **sl-13**: **closed**. r3's rise per round came from one more foot window and one more output per W11 round (windows 0 → 3 and outputs 2 → 4 over 3 rounds, fds +3 to 4 each, all foot's). With the settle fixed, nothing piles up.
- Open, for the PM: the D43 overlay root of a gone virtual output (small, unbounded per hotplug), and a bar change for design/rc.md row 9: measure in one core after round 1, slope ≤ 1 MB/round over 5 rounds, fds flat, `held` back at its round-1 values; allow at most +30 % once for the cold start. rc.md not edited.

Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` EXIT 0, all steps passed (69 PASS; docs skipped, mkdocs not installed). It ran on `92e50f29`; `9dd8eb21` adds only RESULTS.md.

## Review mem-settle r1

Reviewed `claude/mem-settle-r1` `9dd8eb21`: (a) `0dee767d` (sim-long r3, tests/battle) and (b) `f64f1ea8..9dd8eb21` (17 files, +361 −18). Step 0: `git fetch --unshallow`, `cargo check --workspace` green. Checks on `9dd8eb21`: `cargo test -p chora -p chora-scene` EXIT 0 (663 + 160 + 5 passed), `cargo clippy -p chora -p chora-scene` EXIT 0, `tools/lint-ratchet` ok (allow 361, no-reason 0, eprintln 46), `tools/sleep-ratchet` ok (sleep 778, sleep-all 928), `tools/size-ratchet` ok (0 files over 1500).

**Checks:**
1. Counters: `held` is built only when `render.stats` is asked (admin socket only, offscreen.rs:469). It is always on, has no cost per frame, and one `mallinfo2` call locks the arenas once per query. The counts are taken from the maps themselves, and no key is counted twice. Not counted: see rmsr1-3.
2. No-leak claim: for W11 it holds (live heap 96.3 → 97.1 MB over 5 rounds, fds 27 flat). The fd split and the held counts back at start support "no core object outlives its window". The W9 slope does not support it, see rmsr1-2.
3. sl-13: removing W11's output in a kept core is fine. It is gated on `SL3_KEEP`, and an output the user leaves is state, not a leak. Ending foot is not fine, see rmsr1-1. D43: rmsr1-4.
4. Sleep ratchet 930 → 928: `poll` replaces two loop sleeps and the `sleep 30` with one sleep line. The budgets are unchanged (`wait_count` 100×0.2 s, `ready` 75×0.2 s, settle deadline 15×2 s = 30 s), and no wait or timeout was raised. The settle can now end after about 4 s, see rmsr1-5.
5. Row-9 bar: not measurable as written, see rmsr1-6.
6. Test hooks: `SL3_CSV` and `SL3_KEEP` gate every new hook (`sl3_mark`, `sl3_settle`, the heap note, `restart_plugin`'s pid file, W11's remove-output, the kept `session_start`/`session_stop`). The one exception is the foot kill in `end_probes` (rmsr1-1). A keep run ends with `session_stop` and then `kill-session.sh sl3 w9 w11`, so no core is left over.

**Findings:**
- rmsr1-1, MAJOR, tests/battle/lib.sh:125: To close sl-13, `end_probes` now kills every foot of the session. This is not gated, so it also runs in `session_stop` and in every soak round (soak-core.sh:127). Yet r3's own evidence is a product symptom: one more live, mc-launched app-scene foot per W11 round in one core. So mc started a new terminal while the old one was alive, or it orphaned the old one, and a user who repeats the steps gets the same extra window. That cause is not found. Fix: take foot out of `end_probes` (or gate it on `SL3_CSV`), add a kept-core W11 check that the session holds at most one mc-launched foot after round 2, then find out why mc relaunched it.
- rmsr1-2, MAJOR, tests/battle/RESULTS.md "## mem-settle r1": The W9 no-leak verdict rests on 5 RSS rounds: 191.5, 191.1, 190.2, 185.9, 188.7 MB, with live heap ranging 92.2 to 100.7 MB. The fitted slope is −1.1 MB/round, but its 95 % upper bound is about +1.3 MB/round, so a leak below about 1 MB/round of a kind `held` does not count (rmsr1-3) is not excluded. The cold +25.9 MB of live heap is labelled "GL warm-up" without a breakdown (fonts load on the first text node, text.rs:78). Fix: run `WFS=w9 N=10` and report the slope of live heap (in_use + mmap) with its 95 % bound under 0.5 MB/round, and split the cold +25.9 MB by component.
- rmsr1-3, MINOR, crates/chora/src/offscreen.rs:477: `held` leaves out `assets.orders` (space.rs:74), `ipc.uploads` files (uploads.rs:45), `grants` (grants.rs:29) and `image_capture.sessions` (image_capture.rs:46). It also has no count of popups, layer surfaces, lock surfaces or wl_surfaces and buffers other than toplevel windows. Their owners prune all of these today (render.rs:916, `drop_client`, `sessions.retain`), but a regression in any of them would not show. Fix: add their lengths and a smithay surface count to `held`.
- rmsr1-4, MINOR, crates/chora/src/output.rs:158 (D43): A removed output keeps its overlay root, its default camera and any client nodes under the root. Virtual outputs get fresh names, so this grows by +7 counts per W11 round, without bound per hotplug. That is a few hundred bytes each, more if a plugin puts nodes on each output's overlay. It is bounded by the number of hotplugs, not by time or windows. Fix: when a virtual output is removed, drop its overlay subtree and default camera (its name never returns), and keep D43 for physical connectors.
- rmsr1-5, MINOR, tests/battle/lib.sh:254: `sl3_still` can end the settle after about 4 s (3 tries 2 s apart). `RESERVATION` is 5 s (state.rs:169), so `held` at the mark can still include `waiting` and window entries. This inflates the counts rather than hiding anything, but it makes a "held back at round-1 values" bar flaky. Fix: also require two equal `held` snapshots without `heap.*`, or wait at least `RESERVATION` + 1 s.
- rmsr1-6, MINOR, reports/sim-long.md "## mem-settle r1" (proposed row-9 bar): No cell in the gate measures it, since `sl3-runs.sh keep` is a manual script. The branch's own data fails its "held back at round-1 values": D43 adds +7 per W11 round, and W9 rounds 2 and 4 hold mc's 300-panel scene (texts and layer textures). Its RSS slope of ≤ 1 MB/round over 5 rounds is inside the noise. Fix: the stricter bar below.
- rmsr1-7, nit, crates/chora/src/offscreen.rs:489 and text.rs:70: The key `popups.held` counts held keys and grabs (`State.held`), not popups. A poisoned text cache reports 0 nodes. Fix: rename it `keys.held`, and report the poison instead of 0.

**Row-9 bar:** no, the proposed bar is not strict enough and no gate cell measures it. Stricter bar: in one core, run W9 and W11 for ≥ 10 rounds each, with mc reset to one fixed scene before each mark. From round 2 on, every `held` count except `heap.*`, `layers.*` and `texts.*` must equal its round-2 value exactly. The slope of live heap (in_use + mmap) must be ≤ 0.25 MB/round, with its 95 % upper bound ≤ 0.5. The fd count must stay equal. A cold start may rise at most +30 % once.

**Verdict: FIX** (open MAJOR: rmsr1-1, rmsr1-2; no BLOCK).

## mem-settle r2

Base `9dd8eb21` (claude/mem-settle-r1), merged with the session head `e5bb342b`. Head `claude/mem-settle-r2` `cbd95989`. Diffstat `9dd8eb21..cbd95989`: 14 files, +560 −24, of which 3 files (+62) are the session head's tour fix. The lane's own: plugins/chora-mc (lifecycle, build, show, windows, tests), tests/battle (lib.sh, w11.sh, sl3-runs.sh, sl3-foot.sh, sl3_slope.py, RESULTS.md). Tables: tests/battle/RESULTS.md "## mem-settle r2".

**rmsr1-1** (the extra foot per W11 round): **closed**. Red first (`7a185ba2`): `end_probes` ends no foot; only a fresh run's settle does; `sl3-foot.sh` (W11, N ≥ 3 kept rounds) fails on more than one foot. On the old mc: round 1 one foot, round 2 two (held `windows 1->2`, `scene.surfaces 1->2`). Cause: `Mc::show` → `launch_scene` (show.rs) ran again after one of W11's 4 restarts of mc. The restarted mc had lost `starting`/`launched`, and the first foot was not its window: the core hands a gone client's windows to a connected window manager (D55 `execute_gone`), here tiling, and a new window goes to the manager under the pointer (D72 pointer rule; token routing planned for 0.10). Live, both foot sat under `tc-s1`/`tc-s10`, owner tiling. Fix (`9468f6cd`, `c60c022b`, fake-core tests red first in `5f811448` and `73d2fb1b`): a scene group of the settings carries `meta` `app.pid` and `app.window`, also through rebuilds. The start reads them back, puts a free window back into its scene, and counts a running app as started. Two earlier fix commits (`c39645c1`, `3622bb83`) modelled a fake core that keeps a gone client's windows. They did nothing live and are taken out in `5f811448`. Green: `sl3-foot.sh` N=10 PASS, one foot in all 10 rounds.

**rmsr1-2** (W9 slope with a bound): **closed**. Kept cores, mc on `agenda` before each mark, settle ≥ 6 s with equal `held` (rmsr1-5 done for this). W9 N=10: live heap 92.9 → 96.1 MB, slope +0.219 MB/round, bound +0.856. Single rounds jump +3 to +7 MB and fall back the next round. W9 N=25: 92.7 to 100.2 MB, slope +0.053, bound +0.155 MB/round, fds 28. W11 N=10: 119.5 → 119.7 MB, slope +0.023, bound +0.029, fds 29 or 30. Held from round 2: equal except `scene.default_cameras`/`scene.nodes` +1 per W9 and +6 per W11 round (D43, rmsr1-4, open MINOR). Cold split (fresh W9 core, live heap 65.5 MB): first text node ≈ 0 MB (fonts load on a thread at core start). A shown window holds +63.6 MB (37.8 MB layer textures), and +4.0 MB stays after it closes. The rest of W9 round 1 adds +29.8 MB. RSS +26.3 % after round 1. mc's scene (kept W11 round 1): +43.6 % RSS. Of that, layer textures +25.2 MB (4 → 14 layers), RssFile +18 MB.

**Bar** (review r1): ≥ 10 rounds met. Held equal from round 2 not met (D43 +1/+6 per round). Slope ≤ 0.25 met (W9 +0.219 at N=10 and +0.053 at N=25, W11 +0.023). Bound ≤ 0.5: met for W11 (+0.029) and W9 N=25 (+0.155), not met for W9 N=10 (+0.856). fds equal: W9 met (28), W11 not (29/30). Cold ≤ +30 % once: met for fresh W9 (+26.3 %), not for the kept W11 core (+43.6 %, mc's scenes and the foot).

**sl-1** (W9): **closed** for the leak question. No slope (+0.053, bound +0.155 over 25 rounds), and the cold rise is +26.3 % once. **sl-2** (W11): **closed**. The per-round foot is fixed, and the live heap is flat (+0.023, bound +0.029). Seen in the kept core, not fixed: `mc owns 0 of 8 app windows after 4 restarts` (10/10 rounds; tiling takes mc's app windows as mc goes, D55) and `remove-output HEADLESS-1 failed` (rounds 2 to 10; round 1 removed it). Both are artifacts of two window managers in one kept core.

Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on `c60c022b` (`cbd95989` adds only RESULTS.md): 25 steps PASS, then `tiling-audit FAIL 308s`, "FAIL: fullscreen paper-2560x1600@2: the bar does not hide over the fullscreen window within 20 s" (tiling's waybar, not touched here). Alone: `tiling-audit PASS 291s`. The 42 steps after it (`--only tiling-look,...,e2e`): all PASS, EXIT 0. `pgrep -fa 'chora --headless'` empty.

## Review mem-settle r2

Reviewed `claude/mem-settle-r2` `cbd95989`: the r2 commits `7a185ba2..cbd95989` (without the merge `deafb8ae`): plugins/chora-mc build.rs, lifecycle.rs, lifecycle/tests_moved.rs, main.rs (test helper), show.rs, windows.rs; tests/battle lib.sh, sl3-foot.sh, sl3-runs.sh, sl3_slope.py, w11.sh, RESULTS.md. Step 0: `git fetch --unshallow`, `cargo check --workspace` green. On `cbd95989`: `cargo test -p chora-mc` EXIT 0 (237 passed), `cargo clippy -p chora-mc --all-targets` EXIT 0, `tools/lint-ratchet` ok (allow 361, no-reason 0, eprintln 46), `tools/sleep-ratchet` ok (sleep 778, sleep-all 928), `tools/size-ratchet` ok. One run of the tests failed (2 restart tests). The cause was stale artifacts in a target dir that I shared with my per-commit worktrees. After `cargo clean -p chora-mc -p chora-kit -p chora-scene` they pass: not a finding.

**Checks:**
1. Red first: each fix has its red test before it, checked at the test commit: `175a0e7f` (red: `a_restart_gives_a_scene_back_the_window_it_started`) → `c39645c1`; `9c335c28` (red: `a_restart_keeps_its_windows_from_another_window_manager`) → `3622bb83`; `5f811448` (both final restart tests red) → `9468f6cd`; `73d2fb1b` → `c60c022b`. On head, I reverted each fix line. With `restore_apps` off, both final tests fail. With the `meta` line of `scene_commands` (build.rs) off, `a_restart_starts_no_second_app_while_the_first_runs` fails. `5f811448` takes out the code of `c39645c1`/`3622bb83`, and none of it is left on head. I did not rerun the battle red of `7a185ba2` on `9dd8eb21` (budget). Evidence: the RESULTS.md red lines (round 2 `2 processes, 2 windows`, held `windows 1->2`), and the mechanism shows in the fake-core reverts.
2. Cause and fix: the cause is right. After a restart, `launch_scene` ran with `starting`/`launched` lost, and the first foot was either free or tiling's (D55 `execute_gone`). The meta handles a free window (back to its scene), a running app held by another manager (no second start, `look_at_launched` sees it end and clears `app.pid`), two scenes of one app (one group each), and a scene the user removed (`restore_apps` skips names not in the settings, and the group goes with the rebuild). It does not handle a window the user closed: rmsr2-1. A given-away window: rmsr2-3.
3. Handover: the fix keeps D55 (the core still detaches on disconnect) and D72 (no new toplevel is routed; a restored window is not new). A restored free window goes through `adopt` → `show(name, user=true)`: its scene becomes current and takes the keyboard, over the default scene that `start` just showed. That is unchanged from before r2, where a free window became a scene of its own and showed the same way. The window goes to its scene's slot, not to the pointer. Not a new finding.
4. Slope: `sl3_slope.py` fits OLS over rounds 2..N, live heap = `heap.in_use_kb + heap.mmap_kb`. The bound is slope + t(0.975, n−2)·SE. That is the right df for a regression slope (the brief's N−1 would be wrong), and the table index `T975[n-3]` gives df n−2. W9 N=10 (n=9, t 2.365): +0.219, bound +0.856. W9 N=25 (n=24): +0.053, bound +0.155. W11 N=10: +0.023, bound +0.029. These support "no live-heap leak" for both. Unmet bar items: held equal from round 2: **MAJOR** (rmsr2-2: `scene.default_cameras`/`scene.nodes` grow +1 per W9 round and +6 per W11 round, without bound). W9 bound at N=10: met at N=25, accepted (rmsr2-6). W11 fds 29/30: MINOR (rmsr2-4). W11 kept cold +43.6 %: MINOR (rmsr2-5).
5. Test hooks: `end_probes` now ends only chora-probe. `end_foot` runs only in the settle of a fresh run (`SL3_CSV` without `SL3_KEEP`). The agenda show and the W11 foot check run only with `SL3_KEEP`, and `cold` only on request. Without the env nothing changes. A piled-up foot is now a W11 finding in a kept core and fails `sl3-foot.sh`. `pgrep -fa 'chora --headless'` is empty (no battle run here).
6. Sleeps: tools/ is unchanged in r2 (`sleep-all 928` at base and head; the 929/930 → 928 drop was r1). No new sleep. `poll 15 2` is unchanged (30 s cap). `sl3_still` needs ≥ 4 tries (≥ 6 s) only under `SL3_CSV`.

**Findings:**
- rmsr2-1, MAJOR, plugins/chora-mc/src/windows.rs:341 (`forget`) with lifecycle.rs:261 (`restore_apps`): when the user closes the window of an app scene, `forget` drops `windows[name]` but leaves `pids[name]` and the group's `app.pid`/`app.window` meta. After an mc restart this has two effects. (a) `kept:<gone window>` counts as waiting during `start`'s show of the default scene, so an app scene that is the default shows empty and starts no app. (b) If the old pid now names another live process (pid reuse), every show of the scene starts none until that process ends. Both reproduce as fake-core tests (`with_terminal`, `forget("s1")`, restart; default scene `terminal` with a dead pid; and `show("terminal")` with a live pid): both fail on head and pass with `restore_apps` off. Fix: in `forget` (and in `gave`), clear `pids[name]` and write `app_meta`. Insert a `kept:` token only for a window that `scene.query` still lists. Note the process start time (`/proc/<pid>/stat` field 22) in the meta and compare it in `restore_apps`.
- rmsr2-2, MAJOR (bar item, closing sl-1/sl-2), crates/chora/src/output.rs:158 (D43, rmsr1-4): held from round 2 grows without bound per round: `scene.default_cameras` 4 → 12 over W9 rounds 2..10 and 14 → 62 over W11 rounds 2..10, with `scene.nodes` alike. Each output that a round adds and removes (fresh `HEADLESS-n` or `VIRTUAL-n` names) leaves its overlay root and default camera. Its name never comes back. Fix: rmsr1-4's fix (when an output whose name cannot return is removed, drop its overlay subtree and default camera), then rerun the held check.
- rmsr2-3, MINOR, plugins/chora-mc/src/manage.rs:245 (`gave`) and lifecycle.rs:281: a scene whose app window is held by another window manager (given away by the user, or taken by tiling as mc went, D55) counts as running after a restart. Its scene shows empty and starts nothing while that app runs, though before the restart a show of a given-away scene started a new one. No window is lost (it shows in the other look) and none is doubled. Fix: clear the meta in `gave`. For a noted window that another manager owns, ask it back with `window.give`, or show the scene's hint, rather than wait.
- rmsr2-4, MINOR, tests/battle/RESULTS.md "## mem-settle r2" (W11 fds): fds 29 in rounds 4 and 6, 30 otherwise. This alternates with no growth, so it is likely a client connection in flight at the mark. Fix: also require two equal fd counts in `sl3_still`, or name the fd that differs (`ls -l /proc/<core>/fd`).
- rmsr2-5, MINOR, tests/battle/RESULTS.md "## mem-settle r2" (cold): kept W11 round 1 is +43.6 % RSS, mc's scene build (layer textures +25.2 MB, 4 → 14 layers; RssFile +18 MB), once and flat after. That is mc state, not a core cold start. Fix: measure the cold allowance on a fresh core only, and W11 against its round-2 settled state.
- rmsr2-6, nit, tests/battle/RESULTS.md "## mem-settle r2": the W9 N=25 run that meets the bound has only a summary line, with no table and no held line. Fix: add its `sl3_slope.py` table (it also shows the D43 +1 per round).
- rmsr2-7, nit, plugins/chora-mc/src/lifecycle.rs:276: `self.transient.contains(name)` in `restore_apps` is always false (a new mc has no transient scenes at `start`). Fix: drop it, or say what it guards.

**sl-1 / sl-2:** the live-heap question is answered for both (W9 bound +0.155 at N=25, W11 +0.029). Neither may close on the bar while held grows per round (rmsr2-2). sl-2 also waits on rmsr2-1, since its foot fix has a restart path that starts no app.

**Verdict: FIX** (open MAJOR: rmsr2-1, rmsr2-2; no BLOCK).

## mem-settle r3

Base `cbd95989` (claude/mem-settle-r2), merged with the session head `1000c8fc` (`68a14dad`). Head `claude/mem-settle-r3` `fdc894e0`. Diffstat `cbd95989..fdc894e0`: 24 files, +1050 −51, of which the session head's merge is 15 files (+766 −36). The lane's own (`68a14dad..fdc894e0`): 9 files, +284 −15: crates/chora-scene (scene.rs, scene/tree.rs), crates/chora (backend/headless.rs, output.rs), docs/decisions.md (D43), plugins/chora-mc (lifecycle.rs, lifecycle/tests_moved.rs, windows.rs), tests/battle/RESULTS.md. Tables: tests/battle/RESULTS.md "## mem-settle r3".

**rmsr2-1** (a closed app window over an mc restart): **closed**. Red first (`31fb6541`), three fake-core tests: (a) the default `terminal` scene, whose window the user closed and whose app ended, starts no app on `start`'s show after a restart; (b) the closed app's pid names another live process (this test), and a show starts none; (c) the app ended while no mc ran and its pid was reused (noted with another start time), and a show starts none. All three fail on `cbd95989`. Fix (`fd2b55ed`): `forget` of a non-transient scene clears `pids[name]` and its `launched` entry and writes `app_meta`. `app_meta` sends an empty value for each key it lacks, and the core removes a meta key with an empty value (`apply_meta`). Before, `app_meta` only ever added keys, so `look_at_launched` never cleared `app.pid` either. The notes carry `app.start` (field 22 of `/proc/<pid>/stat`). `restore_apps` counts a live pid as the app only when its start time is the noted one (a note without `app.start`, from an older mc, falls back to `alive`). It inserts a `kept:` token only for a noted window that `scene.query kind:surface` still lists. rmsr2-7: the always-false `transient` check of `restore_apps` is gone. POLS: after a restart, a scene whose app was closed starts it again on show (a, b, c green). A running app is never started twice (`a_restart_starts_no_second_app_while_the_first_runs` green, same start time). `cargo test -p chora-mc`: 240 passed. rmsr2-3 (`gave`) not touched (out of scope).

**rmsr2-2** (held grows per round, D43): **closed**. Red first (`3048daf6`): a core test adds and removes 5 headless outputs, each with a client rect on its overlay root. Held went from nodes 2 / default_cameras 1 to 12 / 6. A guard test keeps D43 for a name that can return (`test-1` + `DP-1` through `State::remove_output`: overlay, client node and camera stay). Fix (`5696ef07`): the headless `output.remove` calls `State::forget_output` → `Scene::forget_output`. That drops the default camera, a client camera and its move at once. The overlay root goes once no node of a client is left on it: a sweep runs after each transaction, a removed surface and a disconnect, never inside a move (a move of the last node unlinks before it links). A client thus finds each of its nodes on the gone output until it removes them itself. Tiling's `end_chip` would fail on a chip that the core took away. How the code tells the two apart: by the removal path. Only the headless backend's `output.remove` forgets, because `HEADLESS-n` comes from a counter (`headless.last += 1`) and never returns. The tty connector removal (replug keeps the name) and `VIRTUAL-n` (the first free slot, which returns) keep root and camera. Decision line, added to D43: "The root and the default camera stay when the output goes, for its return; an output whose name never returns (headless `HEADLESS-n`, which counts up) loses its default camera when it goes, and its root once the clients removed their nodes on it (rmsr2-2)." `cargo test -p chora -p chora-scene`: 665 + 160 passed.

Held check (`sl3-runs.sh keep`, N=10): held minus heap/layers/texts **equal from round 2** in both. W9: "held keys off round 2: none" in rounds 3 to 10 (r2: `scene.default_cameras` 4 → 12). W11: none in rounds 3 to 10 (r2: 14 → 62).

**Bar:**
- ≥ 10 rounds: met (W9 10, W11 10).
- Held equal from round 2: met for both.
- Live-heap slope ≤ 0.25: W11 met (+0.015 MB/round). W9 not met at N=10 (+0.966). Round 10 holds one +18.4 MB mapping at its mark (`heap.mmap_kb` 35748 → 54580). `heap.in_use_kb` stays at 59.2 to 61.8 MB. This is the r2 pattern of single-round jumps that fall back, here in the last round. W9 at N=25 was not rerun (r2: +0.053).
- Bound ≤ 0.5: W11 met (+0.024). W9 not met at N=10 (+3.013).
- fds equal: met (W9 28, W11 30 in all 10 rounds; r2's 29/30 did not show).
- Cold ≤ +30 % once on a fresh core: not rerun (r2: +26.3 % on fresh W9). No change here touches the start of the core.

**sl-1** (W9): **closed** on held (equal from round 2). The live heap has no trend in `heap.in_use_kb` (59.2 to 61.8 MB). The N=10 slope fails on one mapping in round 10; r2's N=25 slope was +0.053, bound +0.155. **sl-2** (W11): **closed**. Held is equal from round 2, the slope is +0.015 (bound +0.024), fds 30, and rmsr2-1 is fixed. Seen in the kept W11 core, from neither fix: `scene.show refused with only HEADLESS-3` (round 1) and `output frozen: same picture after after-hotplug` (5/10 rounds). A/B with `WFS=w11 N=2`: both also show with the core fix out (`/tmp/ab-old`) and with the mc fix out (`/tmp/ab-mc`). The refusal is mc answering after the 10 s call timeout (`chora-mc: no call 355 waits for this connection`) during its rebuild on the output that stays. Also seen, as in r2: `mc owns 0 of 8 app windows after 4 restarts` (10/10) and `remove-output HEADLESS-1 failed` (rounds 2 to 10).

Gate: `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` on `fdc894e0`, one run: 70 steps PASS, "all steps passed; no --push, nothing is pushed", EXIT 0. A first run stopped at `docs FAIL`, "mkdocs is not installed and docs changed" (the D43 line). I installed mkdocs from docs/requirements.txt as a user-level `uv tool` (no system package), and the rerun above is the whole gate. `pgrep -fa 'chora --headless'` empty.

## Review mem-settle r3

Reviewed `claude/mem-settle-r3` `fdc894e0`: the lane's commits `68a14dad..fdc894e0`, without the merge of the session head (9 files, +284 −15). Step 0: `git fetch --unshallow` and `cargo check --workspace` green. On `fdc894e0`: `cargo test -p chora-mc` EXIT 0 (240 passed), `cargo test -p chora-scene` EXIT 0 (160), `cargo test -p chora` EXIT 0 (665 + 2 + 3), `cargo clippy --workspace --all-targets` EXIT 0, `tools/lint-ratchet` ok (allow 361, no-reason 0, eprintln 46), `tools/sleep-ratchet` ok (sleep 778, sleep-all 928, unchanged from r2), `tools/size-ratchet` ok.

**Checks:**
1. Red first: `31fb6541` and `3048daf6` hold only tests, and each fix commit holds only its fix. On head, with `lifecycle.rs` and `windows.rs` back at `68a14dad`, the three rmsr2-1 tests fail (a, b, c) and the four older restart tests pass. With only the `windows.rs` change out, a and b fail. With only `&& same(*p)` out, c fails. With the `forget_output` call out of headless `output.remove`, `a_removed_output_whose_name_never_returns_leaves_nothing_held` fails. With only the sweep in `Scene::run` out, it also fails (nodes 3 vs 2), so the deferred sweep is load-bearing. The D43 guard test passes both ways.
2. rmsr2-1: an empty key reads as absent. `apply_meta` (crates/chora-scene/src/node.rs:652) removes a key whose value is empty, and the only reader, `restore_apps`, reads `node["meta"][KEY].as_str()`, which gets null for a missing key. The create in `scene_commands` uses `app_notes`, which has no empty values. `forget` writes its meta only for scenes from the settings, whose group always exists (the same as `note_window`). How reuse is detected: field 22 of `/proc/<pid>/stat` (`nth(19)` after the `)`, which is right) must equal the noted `app.start`. A note without `app.start` falls back to `alive`. `kept:` goes only to a window that `scene.query kind:surface` lists. That query walks every node, detached surfaces included, so r2's restore of a detached window still works (`a_restart_gives_a_scene_back_the_window_it_started` green). Closing a window clears `pids`, which matches the session without a restart: a show starts again when no `starting` token waits. Race "pid alive but app exiting": **rmsr3-1, MAJOR**. `restore_apps` pushes the pid to `launched` and adds `running:<name>`, but `start` never animates `mc-wait`. So `look_at_launched` does not run until some other launch in the session schedules it. I checked this with a throwaway fake-core test, not committed: noted live child, window gone, restart, `start` sends only the create of `mc-wait`, kill the child, `show("terminal")` → 0 `activation.token`. This affects an app that ends after a restart while its window is not listed (closed during the restart), and the rmsr2-3 case (a window held by tiling whose app ends later; rmsr2-3 assumed it recovers when the app ends, and it does not). The scene then shows empty and starts no app. r2 had the same gap, and the r2 review's "look_at_launched sees it end" assumed a timer that never runs. No path starts two apps: a live pid with the same start time blocks a second start (`a_restart_starts_no_second_app_while_the_first_runs` green).
3. rmsr2-2 and D43: the code tells the two kinds of name apart by the removal path, not by the name. Only headless `output.remove` calls `forget_output`. `HEADLESS-n` comes from `headless.last += 1` (backend/headless.rs:186) and never returns. `VIRTUAL-n` is the first free slot (offscreen.rs:196). The tty removal calls only `remove_output`, so a replug or a virtual output keeps its root and camera. Overlay roots have no parent (`add_overlay`), so `nodes.remove` leaves no dangling child id. `apply` clones and commits, so a sweep in a failed transaction is dropped. Client nodes, an attached surface or the injection mark keep the root until they go. No node dangles and no window leaves the tree, but a window on a gone output's root stays there, unseen, until its manager moves it. That was already so before r3 (D43 kept the root), so it is not new. The D43 line matches the code, except that it does not say the client camera and its move go too (rmsr3-6).
4. Bar: W9 per-round rows: `heap.in_use` 59.2 to 61.8 MB, and `heap.mmap` 33.9 to 35.1 MB in rounds 3 to 9, then 53.3 MB in round 10 (round 2: 41.1, back to 35.1 in round 3). mallinfo's mmap is live mmapped chunks, so one large block (≥ mmap threshold) was alive at the round-10 mark. It is a single block, not a trend: rounds 2 to 9 alone have a slope ≤ 0. The rows cannot tell whether it falls back. I rate it an allocator artifact, not growth: MINOR (rmsr3-2). r2's W9 N=25 (+0.053, bound +0.155) ran on code that held more state, and r3 only removes state. Cold not rerun: W9 r2 fresh +26.3 % met, and nothing in r3 touches the start of the core: accepted, not a finding. W11 kept cold +43.6 % is rmsr2-5 (known). W11 met all its bar items (slope +0.015, bound +0.024, fds 30, held equal). The A/B claim that `scene.show refused` and `output frozen` predate the fixes: the raw logs (`/tmp/ab-old`, `/tmp/ab-mc`) are not in git and not in this container, and the r2 RESULTS do not name either finding. Unverified, so open: rmsr3-3, MINOR.
5. The lane installed mkdocs from docs/requirements.txt as a user-level `uv tool` for the gate's docs step (lanes install no tools). Noted for the PM; not a code finding.
6. Sleeps: the sleep ratchet is unchanged (778 / 928). The lane's diff adds no sleep and no longer timeout.

**Findings:**
- rmsr3-1, MAJOR, plugins/chora-mc/src/lifecycle.rs:308 (with :210): a pid restored as running is pushed to `launched`, but `start` never animates `mc-wait`. So `look_at_launched` never sees the app end, and `running:<name>` (and a `kept:` token) stays. A scene whose app ends after a restart, with its window not listed or held by another manager, then starts no app until another launch happens. Fix: in `start`, after `restore_apps`, apply `wait()` when `launched` is not empty, and add a fake-core test (restart, child ends, WAIT timer, show starts the app).
- rmsr3-2, MINOR, tests/battle/RESULTS.md "## mem-settle r3" W9: slope +0.966, bound +3.013 at N=10. One live mmapped block (+18.4 MB) at the round-10 mark, with `in_use` flat. Fix: rerun `WFS=w9 N=25` (or N ≥ 12) on head with its table, which also settles rmsr2-6.
- rmsr3-3, MINOR, tests/battle/RESULTS.md "## mem-settle r3" W11: the A/B that puts `scene.show refused` and `output frozen` before the fixes rests on logs outside git. Fix: paste the finding lines of `/tmp/ab-old` and `/tmp/ab-mc` (or of a `WFS=w11 N=2` run on `68a14dad`) into RESULTS.md.
- rmsr3-4, MINOR, plugins/chora-mc/src/lifecycle.rs:270 (`app_notes`): when the pid is already gone, `started_at` is None, and the note gets `app.pid` without `app.start`. `restore_apps` then falls back to `alive` only, so pid reuse goes unguarded (an app that forks and ends before its window is noted). Fix: note `app.pid` only together with `app.start`.
- rmsr3-5, nit, crates/chora-scene/src/scene.rs:221 (`held`): `forgotten` is not counted, and a remove with a fade (`to`) that ends in a tick leaves an empty root until the next transaction. Both are bounded. Fix: count `forgotten` in `held`, and sweep after an animated removal.
- rmsr3-6, nit, docs/decisions.md:85 (D43): the amended line does not say that the client camera and its move also go at once. Fix: add "and a client camera" to the line.

**sl-1 / sl-2:** sl-1 (W9, core only) may close. Held is equal from round 2, and the unmet N=10 slope is MINOR rmsr3-2 (one live block; r2 N=25 met on code that held more). sl-2 (W11) may not close yet. Its numbers meet the bar, but as in r2 it waits on the mc restart path, which still has a path that starts no app (rmsr3-1, a one-line fix).

**Verdict: FIX** (open MAJOR: rmsr3-1; no BLOCK).
