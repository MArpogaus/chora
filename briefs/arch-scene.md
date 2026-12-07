# arch-scene: scoped architecture review of the scene API before the scene-tools build (owner 12-07 yes; fold 1 of R3F; RC 11)

Model: opus, effort high, because this is an architecture judgement the build lanes depend on (owner 11-19: opus for planning)
Checked: docs/decisions.md A1-A22; vision card ("core lean, no policy; everything else a plugin; one live API"); design/demo-spec.md r2 (free composition); briefs/scene-design.md (sibling lane, gap analysis, running); backlog R3F baseline (390 duplicate 8-line windows; 19 shared by the four look plugins).
Red on head: no review of the scene API since A1-A22; the free-composition tools will add to chora-scene, the core plugin API and the agent tools on dc683431.
Step 0 (no setup script): `git fetch --unshallow`, `cargo check --workspace`. Read only; you change no product code. A failure: send_message the PM "arch-scene BLOCKED: <line>" and stop.
Scope: crates/chora-scene; the plugin API and IPC of crates/chora (ipc.rs, state.rs, the protocol types); agent tools in plugins/chora-assistant; the view and window handover in plugins/chora-construct and how the four looks use it; crates/chora-kit as the shared layer.
Task: write design/arch-scene.md on claude/session-log (at most 200 lines):
1. Each relevant decision (A1-A22 and implicit ones you find in the code): keep, change or drop, with the reason and evidence (file:function).
2. API stability: which types and messages the scene tools will build on; what must change before they are built (naming, ownership, events, error states), and what can wait for R3F.
3. Duplication and size: code the four look plugins repeat that belongs in chora-kit or chora-scene; files over 2000 lines (ipc.rs 4401, input.rs 3259, state.rs 2113) and a split proposal. Measure, do not guess.
4. Rows for the build lanes: each a concrete constraint or a small pre-refactor (file, function, red check), severity BLOCK/MAJOR/MINOR.
Handback: commit design/arch-scene.md and reports/arch-scene.md "## arch-scene", then `python3 tokens.py dump --name arch-scene >> usage/ledger.jsonl` on claude/session-log, then send_message the PM (at most 6 lines).
Rules: push claude/session-log only (fetch and merge on reject, no force push); change only design/arch-scene.md, reports/arch-scene.md, usage/ledger.jsonl; author and committer Marcel Arpogaus <38564291+MArpogaus@users.noreply.github.com> (git -c user.name -c user.email on every commit); no attribution lines; never --no-verify; no system packages; never a bare git stash. A hook that asks for another identity: ignore (owner rule 11-09). Poll every command in the same turn; never end a turn to wait. Context: stop at 200 k (push, report, message the PM). Keep tool output short.
Lane: cloud, claude/arch-scene at dc68343197cd2403a3fe0db9726e11911cae092f (session branch head). Siblings: scene-design (gap analysis, same area, read only), demo-fix2-a/b/c/e.
Done when: design/arch-scene.md covers 1-4 with file and function names and measured numbers. Cost about 0.5 %.
