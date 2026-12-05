# demo-scene-r1: beats 7-8, cube morphs into a true curved cylinder with fact panes (owner spec 12-05 20:31; RC 11, F7)

Model: opus, effort high, because a morph from cube to a curved cylinder (new geometry, curved pane mapping, blur pass) is complex rendering work that sonnet lanes have not attempted; subagents: sonnet for edits, haiku for test runs.
Checked: reports/demo-polish.md "## r3" (head cb62d4456; dm-18, 2/9, 6, 7 fixed; r3 left 4 static stretches, judge, gate); findings/demo.md dm-13, dm-14, dm-15, dm-16; design/demo-playbook.md "Owner spec 12-05"; vision card: construct "Glass, calm, minimal HUD. Not VR, not physics".
Red on head: dm-13 (cube snaps to an 8-face ring in one frame), dm-14 (flat screens with black gaps), dm-15 (10 s static), dm-16 (facts reached by a whip turn): judge r1 frames media/demo-polish-r2/judge1/.
Lane: cloud, claude/demo-scene-r1 at cb62d4456925233bd51f251af79c7795c90014ce (demo-polish-r3 head). Stop at 220 k context; on stop push and report what is left. Cost about 4 %.
Step 0 (no setup script; rely on the environment setup): `git fetch --unshallow`, `cargo check --workspace`, then `cargo build --workspace`. A failure: send_message the PM "<lane> BLOCKED: <line>" and stop.
Read on claude/session-log: design/demo-playbook.md (beats 7-8 and Owner spec), reports/demo-polish.md "## r2 judge" and "## r3", findings/demo.md.
Scope, in this order, each with a red check first (gate cell or playbook assertion on the take):
1. dm-13: the cube morphs into the cylinder over >= 1.2 s, eased, faces bend continuously; no frame jump.
2. dm-14: a true curved cylinder: panes are mapped on the curved surface (no flat facets, no black gaps), the wallpaper behind is blurred.
3. dm-15, dm-16: fact panes about chora slide slowly along the cylinder (steady, readable, no whip turn); no static stretch over 4 s.
4. Only beats 7-8 stages of demo/playbook.yaml and construct/effects code; other beats belong to demo-polish-r4 (runs in parallel; keep the diff in playbook.yaml to your stages).
5. Record a take; check your beats with 4 fps contact sheets and 30 fps strips at the morph (no judge subagent; the PM runs one opus judge on the merged demo head).
6. Full gate `CARGO_BUILD_JOBS=2 tests/merge-gate.sh --jobs 2` (no --only), EXIT 0 or only named flakes; playbook 1x PASS.
7. Copy the take and sheets to media/demo-scene-r1/ on claude/session-log; reports/demo-scene.md "## r1": fixes with red and fix commits, gate line, head sha; rows closed with sha in findings/demo.md; send_message the PM (at most 5 lines).
Done when: dm-13..16 closed with a passing check; full gate green; playbook 1x PASS; take on session-log.
Rules: push your lane branch and claude/session-log only (fetch and merge on reject, no force push on any branch; on claude/session-log change only your report, findings/demo.md and your media/ dir); author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify (scratch worktrees included); no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Before ending: `pgrep -fa 'chora --headless'` empty.
