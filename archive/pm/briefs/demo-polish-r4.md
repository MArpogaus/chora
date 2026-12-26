# demo-polish-r4: tiling rice showcase, dark crossfade, burn ending, pacing (owner spec 12-05 20:31-20:34; RC 11, F7)

Model: sonnet, effort high (choreography, config reload, crossfade; r3 on sonnet high cost $5.8 and closed the BLOCK)
Checked: reports/demo-polish.md "## r3" (head cb62d4456; left: 4 static stretches of 4.1-4.5 s at 25.3, 79.2, 84.3, 139.2 s; judge, gate, 3x not run; mixed commit f62dceb48); findings/demo.md dm-10, dm-12, dm-17; design/demo-playbook.md "Owner spec 12-05"; vision card: tiling "Hyprland-class motion and looks, plain-text hackable config".
Red on head: dm-10 (tiling beat is one full-screen window), dm-12 (dark mode turns construct black in one frame), r3 freezedetect reds at the 4 stretches.
Lane: cloud, claude/demo-polish-r4 at cb62d4456925233bd51f251af79c7795c90014ce (demo-polish-r3 head). Stop at 220 k context; on stop push and report what is left. Cost about 2 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "<lane> BLOCKED: <line>" and stop.
Read on claude/session-log: design/demo-playbook.md (Owner spec), reports/demo-polish.md "## r2 judge" and "## r3", findings/demo.md.
Scope, in this order, each with a red check first:
1. The 4 static stretches: shave the stage waits; freezedetect check green.
2. dm-10, beat 4 rice showcase: three windows (terminal, editor, a third app) tile in one by one with motion and gaps; then a live config edit (plain-text tiling config saved) changes gaps and border colors visibly; assert the new values.
3. dm-12, beat 6: one dark setting; construct, tiling, mc and shared parts crossfade to dark (>= 0.5 s); xp keeps Luna (owner).
4. Beat 9 ending: the burn runs to 100 % in construct over all panes, ashes settle, closing caption "That was a morning with chora.", fade to black; no restore after the burn.
5. Beats 1-2: seeded agenda and mails from a local file, spoken lines as captions, no audio; check they are present; fix only if missing.
6. Only stages of beats 1-6 and 9 in demo/playbook.yaml; beats 7-8 belong to demo-scene-r1 (runs in parallel; keep your diff away from those stages).
7. Record a take; check your beats with 4 fps contact sheets (no judge subagent; the PM runs one opus judge on the merged head).
8. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --only), EXIT 0 or only named flakes; playbook 1x PASS.
9. Copy the take to media/demo-polish-r4/ on claude/session-log; reports/demo-polish.md "## r4": fixes with red and fix commits, gate line, head sha; rows closed with sha; send_message the PM (at most 5 lines).
Done when: the 4 stretches, dm-10, dm-12, beat 9 ending closed with passing checks; full gate green; playbook 1x PASS; take on session-log.
Rules: push your lane branch and claude/session-log only (fetch and merge on reject, no force push on any branch; on claude/session-log change only your report, findings/demo.md and your media/ dir); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify (scratch worktrees included); no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
