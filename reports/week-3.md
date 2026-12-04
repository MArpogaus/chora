# Week 3 report (Sat 11-28 00:00 to Fri 12-04 ~22:30 UTC)

Written Fri 12-04 ~22:30 UTC by a sub-agent of the PM from the session log (head 3ad0cf64) and git (product head 6a92bd45a, fetched
FETCH_HEAD). All times UTC. A sha, file or report name follows each claim; "not verified" marks what I did not check. Still
running at 22:18 (state.md): train t175 (head 9be27cade, 9 shas, gate running since 22:02), lanes flake-load-r1, ti-minors-r2,
mc-remote-r2, co-majors-r1, screencast-r4, qc (opus), train-runner. xp-minors-r2 finished 22:13 (MERGE-OK d9475eef7, queued for
t176). Nothing after ~22:20 is in this report.

## 1. In short

- Code: 24 merges (first parent) and 209 commits on the session branch since 11-28 00:00; against a5f648af (last first-parent
  commit before that, 11-26 23:18): 141 files, +9,564 and -350 lines (`git diff --shortstat`). Test attributes (`#[test]`,
  `#[tokio::test]`) went 3,081 to 3,165 (git grep; counts tests written, not run). 19 of the merges are on 11-28 and 11-29 (before
  the stop), 5 on 12-04 (be282e51 co-drop, 670e79d0 mem-settle, 98a4edb0 screencast-r1, 043384c6 voice-look, 6a92bd45 sh56). Nine
  more MERGE-OK shas wait for t175 and t176 (state.md Queue 1); they are not in the numbers.
- Trains: greens went 103 (state.md 11-27 00:12) to 115 (t174b, 6a92bd45a, 21:21): twelve greens. By the log, t160 to t172 are 13
  train ids with 11 greens (t164 and t165 never went green on their own); t173, t173b, t173c, t174 and t174b are 12-04, only
  t174b is green. Gate steps 69 PASS at t171 (flake-series r12) and 72 PASS at t174b.
- Product: no rc tag beyond the local rc.4 (v0.9.0-rc.4, d060dc03). Work stopped 11-29 11:16 (owner: out of tokens) and resumed
  12-04 ~08:38 (owner: weekly limit at 52 %). In between, nothing ran: 5 days 21 h with no work. On 12-04 the lanes went to the
  demo playbook beats (design/demo-playbook.md), 12-04 reports below.
- Not reached: F5 (flake half) and F7; RC 1 (co-83, co-84 MAJOR open), 2, 3, 9 and 11 are open; no 1.0 date (owner 11-17 12:56).
  Nothing was run on real hardware (not verified: no report says otherwise).
- Budget: owner readings 52 % (08:38), 58 % (12:04), 61 % (13:33), 65 % (15:33); 72 % at 20:16 is the PM's estimate, not an owner
  reading. Week resets 12-05 04:00. About 28 % for 7.7 h at 20:16 (3.6 %/h needed against 2.0 %/h used since 13:33).
- Process: the PM was under pace a fourth time and the owner said so; trains were treated as a fixed cost until the owner asked
  (12-04 12:59); two local trains died with the PM container; t174 and t175 each went red repeatedly. Details in section 6.

## 2. Goals against results

F = design/foundation.md (owner 11-17 10:56, "no partial credit" 10:59). I did not re-audit: the last independent verdicts are
reports/audit-f.md r4 (11-20 14:23, head d81c8293). State at 22:18: state.md "F1-4, F6, F8 met; F5 open; F7 open". Whether F1-F4,
F6 and F8 still hold on 6a92bd45a is not verified (the qc lane checks ratchets only, see below).

| Goal | Evidence | Verdict |
|---|---|---|
| F1 Plan | reports/arch-plan-fable.md, audit-f r4 | met (as of 11-20) |
| F2 Shared core | tools/copies.toml, cut-check; cylinder-r1 added a ratchet row for `Cube` outside geometry (reports/cylinder-r1.md) | met (as of 11-20) |
| F3 WM core | kit `wm/`; WM4 desks and WM6 seams cut to later | met (desks cut) |
| F4 Size | qc r1 on 670e79d0: 0 files over 1,500 lines, allow 361, eprintln 46, clippy clean (reports/qc.md); ratchets, not a re-audit | met (as of 11-20; ratchets ok 12-04) |
| F5 Tests | flake-series r12: five full gates green on 56ee05d5, 69 PASS each (11-29 17:01, reports/flake-series.md); since then new flakes sh-57 to sh-62 under load (findings/shared.md); t174 had 7 red gates, each green alone | partly (counts open) |
| F6 Gates | trains run through merge-gate; no bypass on t174 gate 5 (notes 17:55) | met |
| F7 No regression, tour v9 | tour-v9 take r7 on 56ee05d5 (11-29 10:18): check and record green on tiling, v8 replay breaks in four chapters; owner 11-29: the script is design/demo-playbook.md, not tour-v9 | not met |
| F8 Docs | no new check this week; docs step ran in the gates | met (as of 11-20) |

RC (design/rc.md, state.md RC table at 22:18).

| # | Criterion | Verdict |
|---|---|---|
| 1, 1b | no BLOCK/MAJOR; owner sees v9 | not met: co-83, co-84 MAJOR open (swarm-7 r3), fixes in co-majors-r1 (4668322e7), full gate running; mc-66 MAJOR not reproduced (mc-remote-r1, 21:49); xp and tiling met |
| 2 | persona round 4 | partly: xp, mc meet; co r17 rco17-1 MAJOR, fixes co-click r1 and co-drop r1 merged (t171, t172) |
| 3 | three greens in a row | open: r12 5/5 green on 56ee05d5 (11-29); needs 3 greens on the final candidate plus opt-in gates once; sh-52, sh-53 listed open in state.md |
| 4, 5 | CI on a PR; packaging | at release (state.md); not run this week |
| 6 | code review per area | r1 MERGE-OK; per-lane reviews postponed to an end loop (owner 12-04 09:03) |
| 7 | deny, machete | GUARD-3 (t118); not re-run (not verified) |
| 8 | docs, CHANGELOG, known issues | DOCS-RC r2 37730187 (state.md) |
| 9 | flakes, window loss | MEM-SETTLE r4 merged t172 (670e79d0); end loop confirms |
| 11 | tour v9 | open = F7 |

## 3. Burn-down

Moved this week (merge dates from `git log --first-parent`; reports for detail):
- 11-28 and 11-29: 19 merges: tour-rows r5 to r9, tiling-minor r1 to r3, mc-minor r6 and r7, co-minor r3, co-reach r11, flake-launcher
  r1, flake-gate r1, flake-xp r2, flake-chat r1 (sh-50, f0c322cb), flake-busy r2 (sh-51), gate-cells r1, co-click r1 (56ee05d5, t171 green
  11-29 08:47). flake-series r11 (4/5, run 2 red on a new layout miss, sh-52) and r12 (5/5).
- 11-29 11:16 stop; HANDOFF.md lists co-drop, mem-settle, tour-baseline and flake-series r12 as lane state at the stop.
- 12-04 on the branch: co-drop-r1 (CO-CLICK/co-drop), mem-settle-r4 (t172 670e79d0), screencast-r1 (feature: door, task card, notice,
  gate cell `screencast`, 71 PASS in the lane gate, reports/screencast-r1.md), voice-look-r1 (043384c6), sh56-r1 (0a761f90c, gate cell
  race co-81a, in t174b).
- 12-04 MERGE-OK, waiting in t175 or t176 (state.md Queue, notes): gate-shard-r1 320a5500e (gate -13.9 % at --jobs 4, not the 30 % asked,
  reports/gate-shard.md), ti-minors-r1 0176a9ccf (ti-59, 60, 63, 64), flake-hunt-r1 47be96c9e (sh-52, 53, 55 fixed), qc-r1 22edcc6a,
  tiling-close-r1 c03d433f3, xp-drop-r1 e7aa02287, tidy-s1-r1 0f22d147, swarm-7-r2 harness 0e7a2dcb1, settings-dark-r2, burn-effect-r2
  f8141461, cylinder-r1/r2 (607cb090; beats 7 and 8), xp-minors-r1 4b8204268 (xp-51 to xp-53), xp-minors-r2 d9475eef7 (xp-54, xp-55).
  Which of these are in the 9 shas of t175: not verified (no list in the log).
- Rebase set for t176 on the t175 head: beats24 d7d1627f (playbook beats 2 and 4), settings-dark-r4 fcf6ae034 (beat 6), burn-effect-r3
  da7a8730 (beat 9), morning-r1b e0acb981 (beat 1). screencast-r4 carries call-deadline (e365974ec, ar-1 MAJOR) after t175 dropped it.
- Playbook beats (design/demo-playbook.md; demo-playbook-r1 11:13: beats 3 and 5 green): beats 1, 2, 4, 6, 9 are code on lane branches, not
  yet on the session branch. No beat recording is made; recording waits for the playbook green 3x (state.md Queue 2).
- Swarm tests (reports/swarm-7.md): three rounds on 670e79d0 with haiku personas, stop rule reached at r3 wave 4. New findings: xp-51 to
  xp-55, mc-64 to mc-71, ti-59 to ti-64, co-82 to co-84 (by the rows in findings/*.md); mc-66 and co-83, co-84 are MAJOR. Performance
  not re-measured in persona runs; quiet numbers (tiling p99 147 ms, construct RSS flat 198 to 202 MB) in swarm-7 "r2 harness".
- QC (reports/qc.md): r1 on 670e79d0 (sr-8 and parts of sr-9, sr-15 fixed, gate green), r3 MERGE-OK 6a92bd45 (qc3-1 MINOR concurrency in
  screencast.rs, qc3-2 COSMETIC); r4 after t175.
Open at 22:18:
- F5 flakes: sh-57 to sh-62 (load: doors mc header, tiling-windows 394 ms, paths.rs:546, construct-extra, :end chord, doors 1 of 10).
  flake-load-r1 owns sh-57 to 61. The ledger disagrees with itself: findings/shared.md has sh-52, 53, 55, 56 fixed, state.md still
  lists sh-54 and sh-56 to 62 and the RC table lists sh-52 and 53. sh-54 is not reproduced (0 of 30 before, 0 of 10 after).
  gate-shard reds sh-63 to sh-66 are in todo.md Inbox, not yet in the ledger.
- RC 1: co-83, co-84 (co-majors-r1), mc-66 (mc-remote-r2, door-only keyboard hold, round 2 sent 21:52), ti-65, 61, 62 (ti-minors-r2).
- t175 gate; then t176; then swarm-7 round 4 brief (23:45 in todo.md, new harness: 1 s settle, 2 personas), then the end review loop and
  rc 3.

## 4. Budget

Owner readings (decisions-now.md, answers.md): 11-29 11:16 "not enough tokens left", stop (no percent given); 12-04 08:38 52 %
("48 %" left in answers.md class line); 12-04 12:04 58 % (selfcheck 12-04); 13:33 61 %; 15:33 65 %. Estimate (not an owner reading):
72 % at 20:16 (state.md). Reset Sat 12-05 04:00 UTC.

Pace: 11-28 week use was unmeasured (selfcheck 11-28: "tokens.py counts only the PM"); the 11-27 stop came about 28 h early by the same
note. 12-04: 1.75 %/h (08:38 to 12:04) against 2.6 %/h needed; 2.0 %/h (13:33 to 15:33) against 2.8 %/h; at 20:16 28 % over 7.7 h needs
3.6 %/h. Under pace all day; the owner corrected it four times (12:10 "more tokens than expected", 15:33 "full pace?"). Responses: tidy-s1 and
more lanes at cap 8 (12:10), a standing opus QC lane (15:33, about 1 %/h), swarm waves. PM share by tokens.py: 2.8 % today (21:26);
lanes and swarm not summed, so how the 28 % splits is not verified. Whether the spend by 04:00 reaches the 5 % reserve line: not
verified; at 3.6 %/h the last hours depend on t175 and t176 and gate time (about 58 to 100 min per train).

## 5. Decisions

PM decisions (state.md, todo.md, friction.md; owner may reverse):
- 11-28 about 13:00 no more mc or tiling minor round that week; co-minor r3 merges only after persona r16 (selfcheck 11-28).
- 12-04 about 09:05 reviews postponed to one end loop (owner order 09:03, PM confirmed); lanes merge on green gate plus Done-when.
- 12-04 about 13:05 train runner as its own cloud session, pipelined trains, --jobs 4 (owner order 13:01; PM wrote it as autonomous).
- 12-04 about 13:30 trains only in the runner after t173b and t173c died with the PM container; t174 carries t173.
- 12-04 about 15:00 t174 reduced to screencast-r2 only after co-81a red; others went to t175; 17:55 no bypass on red gate 5.
- 12-04 about 15:35 QC lane on opus high (owner 12:10); swarm-7 stops at wave 4 by its rule (17:07).
- 12-04 21:35 and 21:54 t175 rebuilt twice without screencast-r2 and call-deadline (ci-check red on mc/screencast.rs:75).
- 12-04 22:14 xp-minors-r2 MERGE-OK to t176; one rebase lane after t175 for four stacked shas.

Owner decisions (decisions-now.md, answers.md, UTC):
- 11-29 10:53 and 11:00 deadline correction ("the goal was to be done yesterday"); 11:09 script is design/demo-playbook.md; 11:16 stop.
- 12-04 08:38 resume, 52 %, reset 04:00 UTC; "full pace towards demo"; 08:47 chat and status in UTC and CET; 08:49 plan question.
- 12-04 09:03 postpone reviews, end loop (agent_skills dev 2dc0ab3); 09:09 fast forward; 09:10 opus architecture review plus style review
  (reports/arch-review-r1.md, style-review-r1.md).
- 12-04 12:07 rolling tidy worker; 12:10 more backlog lanes and a QC lane; 12:12 haiku persona tests; 12:13 sonnet coordinator for swarm
  (swarm-7), PM keeps backlog and status page; status page gets a session and test overview.
- 12-04 12:57 ETA question (answered in chat); 12:59 and 13:01 faster trains: runner session, pipelined trains, --jobs 4, sharding later,
  "decide such process changes alone"; 13:07 GTD list todo.md; 13:33 chat in English; 13:40 xp scheme question (only Luna blue built,
  Olive Green and Silver in backlog xp-schemes); 15:33 and 15:38 pace and speed questions.

## 6. Missed and weaknesses

- Stop and resume: 5 days 21 h without work after 11-29 11:16; the owner's deadline was 11-28 (answers.md 11-29 11:00). The 12-04 work
  restarted from the HANDOFF.md list.
- Demo script lost (friction 11-29 11:08): design/demo-playbook.md dropped out at the 11-17 14:24 re-plan, the plan brief did not list it, its
  decisions-now line was pruned; the PM called tour-v9 "the script" twice. A standing-line guard was added; whether the playbook is now
  fully covered by lanes: not verified (beats 7 and 8 on cylinder r2, beats 1, 2, 4, 6, 9 still unmerged).
- Trains: t164 red (sh-49), t164b lost to a restart, t164c red (mc-sofa), t165 red by sh-50 three times; t173 red (sh-54 wm-pane), t173b lost
  12:27, t173c died 13:21; t174 red on three gates (cube co-81a 3 of 3 on head, 4 more gates red on flakes, each green alone), t174b green
  only after sh56-r1 fixed the cell race; t175 red at ci-check twice (screencast-r2, call-deadline), rebuilt. Every train held 58 to 100 min.
- Flake handling: sh-57 to 62 are "open; alone green" (load-sensitive); the series r12 green (11-29) did not survive the --jobs 4 pipeline;
  flake-load-r1 is the lane for it. Nothing is closed by a rerun (rule kept).
- FIX or not: no per-lane review this half (owner 09:03); the one QC review (qc r1 to r3) found MINOR and COSMETIC only. Quality evidence for
  the 12-04 lanes is the lane gate and the Done-when cell, no independent look yet (not verified beyond the reports).
- Lane work wasted or redone: take r1 to r4 recordings lost (friction 11-28 15:00: media stayed in worker scratchpads), changed to Artifact
  assets; call-deadline gate fail twice at ci-check; one-cube-r1 dropped from t174 on conflict; gate-shard missed its 30 % target (13.9 %);
  mc-remote-r1 mc-66 not reproduced, round 2 started.
- Process breaks (friction.md): rule 6 on co (11-28), lint-ratchet breach from a MERGE-OK review (11-28 13:15), lane containers lacked
  mkdocs and Pillow (11-29 10:20, fixed in setup.sh), under pace four times (12-04 12:53), trains as a fixed cost until the owner asked
  (13:05), a local train died twice with the PM container (13:30), the runner's conflict message went unanswered 70 min (14:24).
- Identity: claude/morning-r1 carries commits authored with a quoted name (reports/morning.md); the owner is asked to delete it (state.md
  Needs owner). Merge commit of the log branch at 21:49 is the normal fetch merge (not checked for identity).
- Still not done: rc.4 not pushed (owner: local); claude/release-rc4 and claude/morning-r1 not deleted (owner); 537 stale claude/*
  branches only listed in reports/stale-branches.md (the proxy refuses deletes); F5 and F7 open; no real-hardware run; this report was
  written by a sub-agent, the PM has not read it at 22:30.

## 7. Architecture records and docs

Not re-counted this week. docs/decisions.md: last count in week-2 was D78 to D118; whether new records were added after 11-20 (for the
cylinder geometry trait ar-6, the settings service, the screencast door): not verified.

## 8. Next (state.md Queue, todo.md)

1. t175 green (9be27cade), then 116 greens, tell lanes, "qc go"; t176: xp-minors-r2, rebase lane (beats24, morn-r1b, sdark-r4, burn-r3),
   screencast-r4 (carries call-deadline).
2. RC 1: co-83, co-84 (co-majors-r1), mc-66, ti-61, 62, 65; one lane per look.
3. F5: flake-load-r1 (sh-57 to 61), sh-63 to 66 into the ledger, --jobs 5 trial.
4. 23:45 swarm-7 round 4 on the t175 head; QC r4; playbook beats green 3x, then record.
5. End review loop, then RC 3 (3 greens on the candidate plus opt-in gates once); hardware checks and branch deletes are the owner's.
6. Budget: the week resets 12-05 04:00; keep the 5 % reserve; PM selfcheck 12-05 12:50.
