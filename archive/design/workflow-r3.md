# Workflow r3: judgment of merge strategy r2, landing on dev, the PM loop and the lanes

Judge: Fable, 12-08 14:40 to 15:30 UTC (owner 14:36). Read: decisions-now, rules, procedures, routines, conventions, state, todo,
design/merge-strategy.md, friction.md (all), selfchecks 12-04 to 12-08, week-2 and week-3 reports, briefs, usage/ledger.jsonl;
code on trunk dc6834319: tests/merge-gate.sh, tests/cells-for.sh, tests/gate-lib.sh; session-log tools start_lane.sh, check_log.py,
lanes.py. claude/land-r1 had no commit yet at 14:45, so the tool list rests on its brief.

## Verdict

1. r2 removes the right causes (batches, the PM-box runner, train step 0), but as written it keeps the double gate for 24 of the last 39 landings, hides whole gate steps behind known-red, and finds one red per 2 to 3 h run because the gate stops at the first red.
2. The train was not the token sink. 27.2 of the 34.9 % counted this week went to demo fix rounds; none of that is on trunk. The stack is 320 commits and 259 files ahead and red in 15 cells. r2 does not say how it lands. That is the first landing and the largest risk.
3. The demo loop ran 5 generations because briefs named outcomes ("beats 3, 4 PASS"), not one reproduced red with a cause. One read-only lane (beat3-cause, 0.9 %) found that the take and the cell drive the pull differently; no product fix could have turned that green.
4. The PM loop grew one guard per friction and closed frictions on paper: about 20 of 121 "resolved" lines say manual or by hand, and the same classes came back (a gate run lost to the PM box or its tool limit 9 times, a lane stopped by context at least 12 times, red-first broken 5 times, under pace 4 times).
5. Adopt r2 with the changes below, land on dev, give a red check two fix rounds and then a cause lane, and delete every PM step that no tool checks.

## Ranked changes

| # | Change | Friction, evidence | File | Cost | Risk |
|---|---|---|---|---|---|
| 1 | Land the demo stack before any new demo fix round: a triage lane on its 14 red cells, small fix lanes, then one landing. Details in "First landing". | 12-08 13:00 (no merge 64 h); r2 cause 5; reports/demo-fix3.md "demo-int" | state.md Queue 0; merge-strategy.md | ~1.5 to 2 % | One large landing. The stack is made of --no-ff lane merges, so a later red still bisects by first parent. |
| 2 | Two rounds, then cause: a check red after two fix rounds gets a read-only cause lane; a third brief on one check id needs a `Cause:` file. One red check and one command per brief. | 12-08 13:00; 11-26 12:51 (ti-57: 4 opus rounds, 3 reviews); 51, 52 (security class, 4 rounds); 12-06 overruns | rules 5; start_lane.sh; briefs/README.md | 0.1 % (about 15 lines, 3 tests) | A cause lane where a third fix was trivial wastes ~0.5 %. fix3 to fix5 alone cost 6.7 %. |
| 3 | A landing is one --no-ff merge commit on trunk (first parent = old trunk head). | r2 item 3 needs a bisect and a revert per landing; week reports count first-parent merges | tools/land.sh | in land-r2 | None seen. The brief of land-r1 says "merge trunk into the lane, push fast-forward"; that makes a landing a tangle that `git revert` cannot undo in one step. |
| 4 | Known-red at check level, strict, capped: at most 3 entries, none older than 48 h; over that only landings that remove an entry. Before landing only for checks new in that landing; a check green on trunk never becomes known-red to let a lane land. | 12-07 13:00 (lane weakened dm-1 checks to pass); 11-15 47 (a skipped step hid a flaw for days); 11-26 12:51 (RC 3 "met" while trains went red) | tests/gate-lib.sh `fail`; merge-gate.sh:410; land.sh | in land-r2 | A check after a known-red one may depend on it and go red; then the step is known-red as a whole and counts against the cap. |
| 5 | `--keep-going` for the full run; trunk-watch reruns each red alone, bisects with `--only <red steps>`, reverts. Every run is a line in reports/gate-runs.tsv keyed by tree sha. | 12-07 20:55 (t184 met four stale checks in a row); demo-int listed its 15 reds by 92 single runs; 12-05 12:50 (flakes held the demo) | merge-gate.sh; tools/trunk-watch.sh | in land-r2 | A red early in a step still hides the rest of that step (`fail` exits). Accepted. |
| 6 | One area map: tests/cells-for.sh exists on trunk with a selftest and already sends crates/chora, chora-kit, chora-scene and root Cargo files to every cell. No second map tests/areas.toml. | KISS; merge-gate header conflicts at every train that adds a step (11-16) | land.sh; delete areas.toml if built | saves work | None. |
| 7 | End the double gate: a full green before landing on the same tree counts as that head's full run. | r2 cause 2. Since 11-28: 14 of 39 landings touch core paths, 10 the gate harness; r2 sends both to the full gate before landing and again after. | land.sh, trunk-watch.sh (gate-runs.tsv) | in land-r2 | None when the tree sha matches. |
| 8 | `Base:` of a brief must be an ancestor of trunk. | r2 cause 5; 11-19 14:24 (a lane carried an unmerged branch); demo-fix5 was based on demo-int | start_lane.sh | 5 lines, 1 test | The stack fix lanes of change 1 are the one exception; it ends at their landing. |
| 9 | Trunk = dev: one merge, one file for the trunk name, conventions override 1. Details in "Branches". | owner 14:33, 14:36 | conventions.md; tests/trunk; 12 name refs in 5 test files; lanes.py, takeover.sh | 0.2 % | CI and the public dev docs run on every landing. See "Branches". |
| 10 | Delete from the PM loop: the Train procedure, lanes.py rules 8 and 9, check_merge_has_status, seven start_lane greps, the 2 h watchdog and the send_later pulse chain (one hourly cron), "every open friction resolved" each day. Details in "PM loop". | 11-26 13:20 (commit cap blocked a lane start 50 min); 11-28 12:55 (rule 9 noise); 12-04 14:24 (runner message unread 70 min) | rules, procedures, routines (texts in design/workflow-r3/); lanes.py; check_log.py; start_lane.sh; tools/triggers.md | 0.2 % | A dropped paper guard was catching something. Each one is listed below with the tool check that covers it. |
| 11 | Lane context: one report file per lane, a reading list of at most 5 files with line ranges, land.sh prints one line per step. Split demo/playbook.py (101 KB) per beat. | 12-05 23:12 to 12-08 (at least 12 context stops); 12-06 "lanes reach 165-178 k within 20 min" | briefs/README.md; land.sh; backlog (playbook split) | 0.3 % for the split | None. |
| 12 | rc 3 under landing: freeze landings on the candidate; three full runs with no red, no rerun, no known-red. A cell with two flake rows in 7 days gets a fix lane before any MINOR lane. | todo.md Inbox holds 6 flake notes not yet in a ledger; week-3 "the series r12 green did not survive --jobs 4" | rules 8; procedures "Trunk red" | none | rc 3 gets stricter than "green after a rerun". That is the owner's bar (rc 3: "no flake"). |

## 1. Does r2 remove the causes in friction?

| Cause (friction) | r2 | Still open | Fix |
|---|---|---|---|
| Batches: one red sinks every sha (11-21 12:06, 12-04, 12-07 13:00 and 17:30) | removed | none | none |
| Double gate | removed for 15 of 39 landings only | core and harness landings run the full gate before and after | change 7 |
| Train step 0 stops all landing on a base red (12-07) | replaced by known-red | `known-red-STEP` drops the whole step from full runs (merge-gate.sh:410); `fail` exits at the first failed check (gate-lib.sh:91), so every check behind it is blind. r2 item 4 also says the list "may only shrink" and that a new red joins it "at once": both cannot hold. | change 4 |
| A gate run dies with the PM box or its tool limit (t62 11-19, t108 11-22, t114 three times 11-23, t173b and t173c 12-04, t184 twice 12-08) | a standing cloud runner | "detached, log per head" in the land-r1 brief is the setsid pattern that died on 11-23, 12-04 and 12-08: an idle session's container is reclaimed. A full run at --jobs 1 passes the 2 h tool cap (12-08 13:18). | The runner is woken by an hourly cron and polls a tracked background task in the same turn; --jobs 3 or 4 (measured floor 2626 s at --jobs 4, todo.md) with the rerun-alone rule. |
| Integration branches far from trunk | named, no guard | the present stack; nothing stops the next one | changes 1 and 8 |
| Box drift (fuzzel 1.9.2; 11-16 54, 11-23 13:07, 12-08 12:55) | version check at gate start | stale binaries: settings-dark-paths fails 3 of 3 after `cargo check` alone (todo.md) | land.sh and trunk-watch refuse a SKIP and run the build step before any cell. |

What r2 makes worse, and the answer to each:
- Trunk is red for hours between a landing and its full run. A take or rc candidate is cut only from a head with a full-green line in gate-runs.tsv (rules 8).
- "Revert within 12 h" lets 12 h of landings pile onto a red trunk. Revert as soon as the bisect names the landing; fix forward only when the fix lands before the next full run; 12 h is the outer limit.
- Two lanes green alone and red together (11-21 t95) now meet on trunk. When trunk moved, land.sh reruns the fast tier and the cells that both the lane diff and the trunk delta pick.
- "Green alone = not a block" makes flakes cheap to ignore. Change 12 gives the ledger a limit.
- Any lane can push dev around the tool. trunk-watch reports a dev head without a gate-runs line.

## 2. Branches

Facts: merge base of dev and trunk is 29e2cd774. dev has two commits of its own: 8cf2a1392 (merge for rc.4) and 7e2a287b3 (bump rc.3 to rc.4: CHANGELOG +747 lines, Cargo.toml, Cargo.lock). main is dev plus d060dc03b. Trunk is 2,491 commits ahead of dev. A trial merge of dc6834319 into dev in a scratch worktree (not pushed, removed) gave one conflict, CHANGELOG.md; Cargo.lock merges by itself; `cargo metadata --locked` exits 0; the version becomes 0.9.0-rc.4.

The CHANGELOG conflict: dev's side is the `## v0.9.0-rc.4` section; trunk's side is a hand-written `## Unreleased` block of 72 lines. Its commits (bbb105ba, f4e03e75, 0a615ccc, 72920499, dc6a266d; 11-19 to 11-22) are on trunk and not in dev. Keep both: the Unreleased block first, then the rc.4 section. Taking dev's side alone would drop real entries.

The one merge, by the PM, after t184 and land-r1 have landed on the session branch and with no lane landing meanwhile:
1. `git worktree add --detach <wt> origin/dev`; `git merge --no-ff origin/claude/autonomous-dev-session-3w-i33pg7 -m "Merge branch 'claude/autonomous-dev-session-3w-i33pg7' into dev"` with the owner identity; resolve CHANGELOG.md as above.
2. Gate with `--base origin/claude/autonomous-dev-session-3w-i33pg7`: fast tier plus package-deps and package-lists (they read the version). With `--base origin/dev` the identity and red-first steps would walk 2,491 commits. The tree is the gated trunk plus the version bump; the first trunk-watch run covers the rest.
3. `git push origin HEAD:dev`. Then push the same sha to the old session branch once (a fast-forward), so a running lane that merges "origin trunk" by the old name gets the new tools; after that nothing is pushed there. Its deletion is the owner's (Needs owner; the proxy refuses deletes).
4. First landing on dev, through land.sh: the trunk name moves to one file `tests/trunk` read by merge-gate.sh:147, cells-for.sh:22, red-first.sh:88 and merge-gate-selftest.sh:590, 759, 761; cells-all.txt regenerated. It also proves that a lane box may push dev (so far only the PM box has, 11-17).
5. Session log: lanes.py, takeover.sh, HANDOFF.md, procedures.md and conventions.md name the old branch.

conventions.md override 1, new text:
> 1. Branches (owner 12-08 14:33, 14:36): `dev` is the trunk. Lanes branch from it and land on it only through tools/land.sh, one merge commit per lane. `main` changes only at a stable release: rc 3 on the frozen candidate, `cz bump` on dev, CI PR dev to main, merge, tag, by the PM once design/rc.md holds. Session files only on `claude/session-log` (11-09 04:24). `claude/autonomous-dev-session-3w-i33pg7` is frozen at the dev merge.

rules.md 8 becomes rules 6 and 7 of design/workflow-r3/rules.md. procedures.md loses "Train" and gains "Land" and "Trunk red".

What the owner should know (the repo is public, dev is not protected):
- ci.yaml and pre-commit.yaml run on every push to dev; docs.yaml too, so the public dev docs change with every landing. packages.yaml runs on pull requests to dev only.
- The CI run on each dev head is a second box for free. trunk-watch reads it (`gh api repos/MArpogaus/chora/commits/<sha>/check-runs`); a CI-only red counts as a red.
- `cz bump` needs the tag v0.9.0-rc.4 on origin (it is local on d060dc03, Needs owner); without it the next bump writes the changelog again from rc.3.

## 3. The PM loop: what costs more than it saves

Numbers: 363 commits on claude/session-log since 12-05 04:00, 238 of them "pm:" (about 2.7 an hour). rules.md is 3,000 bytes, procedures.md 2,992, routines.md 2,996: all three sit on the 3,000-byte cap, so new text was squeezed in ("(t128)", "(t99b)") rather than old text deleted. The PM's own token use is not in my view: tokens.py counts the PM only in its own container (not verified).

Delete:
- procedures.md "Train" (steps 0 to 4); routines.md train lines, "--jobs 1 until flakes-l merges" (stale since 11-20), "a harness branch gets its own train"; rules 8 "MERGE-OK within 12 h"; lanes.py rule 8. No MERGE-OK state exists when lanes land themselves.
- lanes.py rule 9 (at most 3 log commits an hour). It blocked a lane start for 50 minutes (11-26 13:20), was noise twice a day (11-28 12:55), contradicts the stop hook (11-19 12:24) and does not bind: 2.7 an hour this week.
- check_log.py check_merge_has_status ("a trunk move needs a status/ change"). With about ten landings a day it would force ten status edits. The pulse rebuilds the status rows from state.md with tools/status_rows.py.
- start_lane.sh greps for text every brief repeats: same turn, identity hook, Step 0, tokens dump, `--only` with ci-check, Gate `--only`. Put that text once in lane-rules.md (design/workflow-r3/lane-rules.md), which start_lane.sh prints after the brief. The last two die with land.sh: cells-for.sh picks the cells, not the brief. Drop the `Checked:` grep: it tests 20 characters, not meaning. Keep: committed and in Lanes, Model with a reason, Red on head. Add: Base on trunk, Cause from the third brief. Each brief loses its Rules line (about 600 of 3,500 bytes).
- The 2 h watchdog trigger and the hourly send_later chain become one hourly cron pulse. The runner's message sat unread for 70 minutes (12-04 14:24) because the pulse was a chain the PM had to keep alive. Keep the heartbeat: it is the only check that outlives a dead PM (friction 44, 6.5 h).
- "Every open friction resolved" at each daily close. It produced resolutions such as "guarded by hand" and "manual until built", and the class came back. friction.md (70 KB) becomes one line per class with a count; states are open, tool: <check>, deleted: <step>. The daily close takes the class with the highest count this week and builds its check or deletes the step. Entries before 12-04 go to archive/.
- todo.md Inbox clerk work ("to flakes ledger | PM", 6 lines waiting): the lane and trunk-watch write findings and flake rows themselves at handback.

Keep: the daily critic. It was right against the PM on 12-08 (point 1) and found the loosened guards on 12-07. The sonnet critic of 12-05 found the main point too, so: sonnet each day, opus on Friday with the week report (about 0.3 % a day less). Keep decisions-now with verbatim owner sentences (friction 36), the compact hook, the heartbeat, the start check.

Owner-sourced routines kept in the new text: refactor proposals ranked in backlog (11-17), architecture records in the week report (charter), budget per Queue line (11-17), workday close (11-15).

## 4. Lanes

- Brief size is not the problem: 3.1 to 3.8 KB. The reading is. demo/playbook.py is 101 KB, findings/demo.md 30 KB, reports/demo-fix3.md 30 KB (every lane appends a section, the next lane reads them all), CONTRIBUTING.md 27 KB, tests/gate-construct-pull.sh 39 KB. A construct demo lane reads about 250 KB before its first edit, which matches "165-178 k within 20 min" (friction 12-06).
- Context stops: 7 overruns by 12-06 01:07, then demo-merge-r4, fix2 b, c, e past the stop on 12-07, 3 of 5 fix3 lanes PARTIAL, fix5 stopped with no gate and no sheet. The stop line moved five times (250, 220, 200, 150, 250, 230 k). The number was tuned, not the load.
- Restarts: of 898 briefs, 458 are round 2 or later and 157 round 3 or later, up to round 12.
- Scope: demo-fix5-construct had four items of four kinds (beats 3 and 4 green, the owner's pull order with every cell that asserts the old one, the cylinder cell's scene, beats 5 and 6) plus the full gate and a sheet.
- The loop: demo-fix (a to c, r1 to r3), polish r1 to r4, merge r1 to r5, fix2 (4 lanes), fix3 (5), fix4 (2), fix5, cyl-turn r1 to final: 27.2 % of the week. Each generation took a new lane name, so a round count per name never saw it. The fix5 report already said "the same gesture is green in the cell, so look at the take". beat3-cause then showed it in one lane: the take sends Super in its own inject call (demo/playbook.py:1177) and the core releases it before the button press; the cell sends both in one call (tests/gate-construct-pull.sh:281-287).

The one rule: a check that is still red after two fix rounds gets no third fix brief. The next lane is read-only (no product code; opus or Fable allowed "because two rounds failed"), reproduces the red with one command and names the one difference to the nearest green check. Guard: start_lane.sh takes the check id from `Red on head: <id> ...`, counts earlier briefs with the same id, and from the third on refuses a brief without `Cause: <file on claude/session-log>`. The count is by check id, not by lane name. Applied on 12-07 morning it would have stopped the loop before fix3 (5.2 %), fix4 (0.7 %) and fix5 (0.8 %).

## 5. Budget

`tokens.py week` at 14:4x UTC (ledger; 3.29 Mtok per percent, fitted to 5 owner readings; this judge's container left out): 114.8 Mtok, 34.9 %.

| Group | Mtok | % of week | Share |
|---|---|---|---|
| Demo build and fix rounds (fix3 5.2, polish 4.7, cyl-turn 3.8, fix2 3.4, fix a to c 2.1, merge 1.8, scene 1.4, beat3-cause 0.9, fix5 0.8, hang 0.7, fix4 0.7, dm1-hint 0.7, int 0.5, rest 0.5) | 89.3 | 27.2 | 78 % |
| Judges, qc, swarm | 9.7 | 2.9 | 8 % |
| rc finding lanes that landed (co-89, co-93, co-majors-r2, ti-majors r2 and r3, xp-61, mc-chat) | 6.9 | 2.1 | 6 % |
| Design, architecture, style guide | 5.0 | 1.5 | 4 % |
| Train runners and flake lanes | 3.8 | 1.2 | 3 % |

Against the rc: trunk moved 14 times on 12-05 (04:28 to 19:46: t177, t178, qc-r6, t182) and not since. What moved the rc is the 2.1 % of rc lanes plus part of the qc and flake work. The 27.2 % of demo work has beats 1 and 2 passing on a branch; RC 11 and F7 are open. Trains cost 1.2 % in tokens; their cost was wall time and blocked landings. So the budget lever is change 2 (stop rework early) and change 1 (bring the 27 % home), not the merge tool. One lane cost 2.4 % alone (demo-polish-r2) against briefs that name about 0.6 %; one check per brief bounds that.

## First landing: the demo stack

claude/demo-fix5-construct 0cb17d0d9 is 320 commits, 259 files and 23 core files ahead of trunk. The full gate on demo-int was 77 of 92: six reds brought by its lanes (ratchets with selftests, ci-check, xp-helper, doors-a, cylinder, playbook) and eight that were red on its base 1ff1f5fe4 (pixels, mc-sofa, xp-run, effects, settings-dark, settings-dark-paths, e2e-2, tiling-windows); trunk was green in t182. Under r2 as written the stack either never lands (core paths need a full green) or lands with about 14 whole steps taken out of the gate.

1. Triage lane (sonnet medium, no product code): after `cargo build --workspace`, run the eight base reds alone on trunk and on the stack head; name each as box, flake, stale check or regression, with the first bad lane merge (`git bisect --first-parent`, `--only <step>`).
2. One small fix lane per real red, based on the stack head.
3. One landing with the full gate green. Known-red only for the playbook beats 3 and 4 checks, which are new in this landing and never were green on trunk; findings ids dj2-20, dj2-21.
4. From then on demo lanes branch from dev and land one by one (pull A, placement B, proof C of design/beat3-cause.md).

## Files of this proposal

- design/workflow-r3/rules.md, procedures.md, routines.md: ready to apply, each under 3,000 bytes, every item with a Guard. Tested: `tools/check_log.py` passes with them in place of the live files.
- design/workflow-r3/lane-rules.md: the text start_lane.sh adds to every brief.
- design/workflow-r3/land-r2.md: the changes land-r1's tools need, for a land-r2 brief.
