# chora scope (owner decisions of 2026-12-08)

Sources: design/scope-questions.md (Q1..Q15, all ANSWERED), answers.md 12-08 08:00 to 08:10Z (scope interview r1..r4), vision-card.md, chora docs/roadmap.md (read only).
Each line cites its question. Dnn = chora docs/decisions.md. "Default" means the owner accepted the PM default.

## Milestones
- rc (v0.9.0-rc.N) claims a usable proof of concept; tagged only when every user-reachable path meets the demo bar, nothing waived (vision card; 12-08 07:43, 07:48, scope-questions "Scope as understood" rc 1).
- The daily driver is the tag v0.9.0, reached after its gate; rc.N stays the poc (Q2, default).
- The daily driver covers all four looks: xp, tiling, mc, construct (Q1). This supersedes D51 (tiling only) and D39 (xp "not a daily driver").
- Daily-driver gate: the owner works 10 working days in chora (Q3, yes).
- 1.0 gate: 30 days of daily use (Q3, yes; scope-questions 1.0 item 2).
- All gates run only on the HP ZBook Ultra G1a (Q4, yes).
- Persona round 5 (voice-only en/de, two screens, hours) gates the daily driver, not 1.0 (Q8).
- Config changes ship release notes only, no migration, until 1.0 (Q7; D3).
- Tiling keeps the external waybar, fuzzel, mako and swaylock until 1.0; its own panel comes after 1.0 (Q6).

## Monitors
- Outputs are virtual views (cameras) on one scene (D69, design/3d.md): a view mirrors or extends the scene (Q5).
- Any look per output is allowed: for example xp on one screen while the other shows the construct viewing the cube from outside (Q5).
- This replaces the proposed "tiling per output, other looks on the primary only" default (Q5).

## Performance gate
- Every look holds 60 fps at p99 and idles below 5 % CPU on the reference laptop (Q9, yes).
- The old 0.10 renderer milestone is not required before 1.0; it is replaced by a gate-driven subset (Q14).
- Subset: damage-only redraw, output textures plus virtual outputs (D69), frame clock, open render bugs (Q14).
- Render thread, scanout and a private protocol are built only if the performance gate fails; measure the gate first (Q14, answers 12-08 08:10Z).

## Plugins
- A third-party plugin ships a manifest: name, protocol version, capabilities asked and why (Q12; D73).
- Nothing is granted until the user approves the plugin into clients.yaml (Q12; D33, D40).
- The main socket stays first-party only (Q12).
- Each third-party plugin runs in a process sandbox with no home access unless granted (Q12).
- Asset packs (HUD, themes, costumes) need no grant; a trusted host draws them, with loader limits (Q12b; D73).
- Agents stay confined by grants as before (Q12).

## Voice
- Voice ships local models only (Q10, yes).
- Cloud endpoints are an explicit user opt-in and are never preset (Q10, yes).

## Art
- Public demo and website media use the fallback xp art only (Q11).
- No imported Microsoft art appears in public media (Q11; vision card: Microsoft assets come only through the optional user-run import and never ship).

## Accessibility at 1.0
- Keyboard-only paths, large size and reduced motion are required (Q13, default).
- Screen reader support is not required (Q13, option (a) chosen over (b)).

## Packaging until 1.0
- Fedora COPR, an Arch release package and a distrobox image, plus the secureblue image (Q15, yes; answers 12-08 08:10Z).
- Nix and other distros come after 1.0 (Q15).

## Out of scope until 1.0
- Config migration code; notes only (Q7).
- Tiling's own panel (Q6).
- Screen reader support (Q13).
- Nix flake and native packages for other distros (Q15).
- The full renderer milestone: render thread, scanout, private plugin protocol unless the gate fails (Q14).
- Per Q1 the other looks are no longer showcase-only; they are in the daily driver.
- Not asked in the 15 questions, listed in scope-questions "After 1.0" as understood: more looks via a widget API, org chora-desktop and repo split, crates.io for chora-scene and chora-kit, shared launcher plugin, NVIDIA, wlcs conformance, forums.

## Roadmap diff
Changes docs/roadmap.md in the chora repo needs to match this (not applied here):
- 0.9 "Daily driver" goal and Gate 1: change "only in chora with chora-tiling" to all four looks (Q1); tag stays v0.9.0 after the gate (Q2); the 10 working days stay (Q3).
- 0.9: replace the rc.3 stage with rc.N meaning "usable poc, tagged when every user path meets the demo bar" (vision card; 12-08 07:43, 07:48); the daily driver follows the rc tag.
- 0.9 scope: drop "tiling flavor only" wording (D51 superseded, Q1); keep waybar, fuzzel, mako, swaylock for tiling (Q6).
- 0.9 gate: add persona round 5 as a check (Q8).
- 0.9 and all gates: state that checks run only on the HP ZBook Ultra G1a (Q4).
- 0.9 and 1.0: add the performance gate, 60 fps p99 and idle under 5 % CPU per look (Q9).
- 0.9 scope: add monitors as cameras on one scene, mirror or extend, any look per output (Q5; D69); today the roadmap says virtual outputs "follow later".
- Remove the 0.10 Renderer milestone and its table row; move the gate-driven subset (damage-only redraw, output textures, virtual outputs, frame clock, render bugs) under the performance gate (Q14).
- Estimates table: drop the 0.10 row and recompute the totals; the 0.10 "space" steps and gate 9 need a new home or an explicit cut (not decided in the sources; ask the owner).
- Construct track: the line "Gate 1 stays tiling only" and Gate 2 ("some days in the construct", "space counts as equal to 2D") conflict with Q1; align them.
- 0.9 scope: add "config changes ship notes, no migration until 1.0" (Q7).
- 1.0 scope: add the plugin manifest, grant and process sandbox, and asset packs drawn by a host (Q12, Q12b).
- 1.0 scope: add accessibility (keyboard-only, large size, reduced motion) (Q13).
- 1.0 scope: keep COPR + Packit + secureblue image; add the Arch release package and distrobox image (Q15); Nix and other distros stay in After 1.0.
- Track: voice pipeline: add local models only and opt-in cloud endpoints (Q10).
- Track: XP showroom: state that public media use fallback art only (Q11).
- After 1.0: add Tiling's own panel (Q6), Nix flake and other distros (Q15).

## Renderer amendment (12-08, opus judge, owner pre-accepted)
Q14's list is replaced by design/renderer-plan.md: perf gate harness first, event-driven redraw, one frame clock, multi-client atomic transactions, D22 queues,
no virtual-output GPU stall, mirror/extend as camera settings, render bugs. Monitors (Q5) = cameras on real outputs (D20).
