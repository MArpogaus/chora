# Scope questions (reader pass 2, owner 12-08 07:50Z)
Read: answers.md, decisions-now, vision-card, rc.md, foundation, product-briefs, split, voice-plan, grants, xp-reference, backlog M1, repo docs/decisions.md, roadmap.md, README. Times UTC; Dnn = docs/decisions.md; RM = docs/roadmap.md.

## Scope as understood
rc (v0.9.0-rc.N, pre-release)
1. Claims a usable proof of concept; tagged only when every user-reachable path meets the demo bar, nothing waived (12-08 07:43, 07:48).
2. Four looks, all equal; each has launcher, key list, helper, lock, power, volume, screenshot, clock, no stray keys, honest failure states (vision card; briefs 11-11; 12-07 07:47 r2).
3. No window lost in any handover; matrix green (11-09; briefs (e)).
4. Scene tools ship as agent tools; risky acts confirmed by click or key (12-07 r3; voice R4).
5. CI green, RPM + Arch package smoke, per-area code review, cargo-deny clean, docs + honest known issues, chora-report logging (rc.md 4-9a; 11-11 18:50).
6. No real-hardware gate for the rc (rc.md 10). PM releases when clean (11-11 17:20); owner pushes tags (12-08 07:50).
Daily driver ("next")
1. Starts after the rc tag (12-08 07:48).
2. Owner works only in chora for 10 working days on the HP ZBook Ultra G1a; no coredump, no unplanned reset (RM 0.9 gate 1, D11, D60).
3. Hotplug x10, suspend/resume x10, lid, VT switch, lock/unlock, screen share, X11 app pass on that machine (RM 0.9 gate 4).
4. Input settings (tap, repeat, acceleration) set through the API (RM 0.9, D35).
5. Installs from the RPM on secureblue, starts as uwsm session (RM 0.9 gate 8, D10).
6. Persona round 5: voice-only en/de, ricer, two screens, multi-hour leak run, battle; fixes before 1.0 (11-11 ~18:00 via rc.md).
7. Anonymised report script with paste + issue text (11-11 18:50, 19:00).
1.0
1. Daily driver with a stable, versioned API; until then no compatibility (D3; 11-17 12:56 "unstable until daily driving proves stability").
2. 30 days daily use, no coredump (RM 1.0 gate 1; answers 11-10).
3. Protocol 1 JSON schema, CI schema job, docs from schema; all plugins on protocol 1 (RM 1.0 gates 4-5).
4. COPR/Packit, subpackage per plugin, flavor meta packages; plugins pin the exact core version (D49, D95, 11-17 04:43).
5. secureblue image installs chora; rpm-ostree upgrade works (RM 1.0 gate 6).
6. Expensive effects (burn, explode, wobble, lamp) land, each under a frame-budget gate (11-17 11:54).
7. Polish toward perfection; last review round leaves no high/medium finding (11-12 04:16; D47; vision card).
After 1.0
1. More looks through the widget API; xp stacking/widgets become a general API (12-07 r3; vision card).
2. Org chora-desktop, one plugin repo, later split per look (D36, D95, split.md 6).
3. chora-scene, chora-kit on crates.io (split.md 3; M1 Q4 open).
4. Native packages for other distros; Nix flake, effects pack, windowed playground (answers 11-10).
5. Shared launcher plugin; NVIDIA; wlcs conformance (D51, D11, RM After 1.0).
6. Forums (HN, r/linux, Phoronix) after the 30-day gate (M1 Q12).

## Gaps
- Multi-monitor per look: only tiling hotplug is gated; what xp, mc and the cube do with two outputs is unspecified (12-08 Q3 names it).
- Hardware range: one laptop only; HiDPI/fractional scale, Intel, NVIDIA, refresh rates have no requirement.
- Suspend/resume, lid, VT: gated for tiling only; construct and voice state after resume unspecified.
- Input devices: touchpad gestures, touch, tablets, keyboard layouts/IME, the mc remote have no list or test.
- Accessibility: only xp "Large size" (briefs gap 1); no screen reader, contrast, reduced motion or keyboard-only construct requirement.
- Performance budgets: only effect frame budget and watchdog; no frame time per look, idle power, memory or startup target; a daily laptop needs them.
- Updates: no rule for updating a running session or plugins live; rpm-ostree reboot only.
- Config migration: per-plugin YAML (D62) with no version field; daily driving breaks on every change (D3 forbids compat code).
- Plugin API stability after 1.0: no deprecation window, no third-party plugin policy.
- Security of plugins: grants cover agents and confined sockets (D78); packaged or third-party plugins run fully trusted, unwritten.
- Voice models and privacy: no default model set, download size, cloud opt-in rule or retention beyond R9; Q-V1..3 open.
- XP import licensing: who may run it, which jurisdictions, and whether public media may show imported art is unstated.
- i18n: voice en/de, UI English only; no decision for UI language.
- Docs and support: user guide per look, support channel and triage owner for outside users missing.
- Session restore: windows and layouts after logout or crash are not required anywhere.

## Contradictions
- Version: RM 0.9 = "Daily driver" (rc.3, 10-day gate, then v0.9.0) vs 12-08 07:48 rc.N = usable poc, daily driver next. Which tag is the daily driver?
- Looks for daily use: D51 daily driver = chora-tiling + waybar/fuzzel/mako; D39 xp "not a daily driver" vs vision card and 12-07 07:47 "all equal", rc bar in every look.
- Order: D60 daily driver before renderer 0.10 vs D75 (space built now) and 11-17 11:54 effects before 1.0; RM order is stale.
- Stability gate: RM 0.9 10 working days vs rc.md 9 and answers 11-10 "30-day gate restarts from the rc" vs RM 1.0 30 days.
- Packaging: answers 11-10 Nix flake + distrobox before 1.0, then same day Nix cut to after 1.0; 11-10 "all major distros" vs native others after 1.0; D49 "no AUR" vs D14 Arch package (asset only?).
- Repos: D36 one repo per plugin vs D95 one plugin repo vs split.md four repos (item 1 says amend D36).
- XP art: xp-reference "every test run and capture uses imported assets" vs rc.md 1b tour on fallback art; demo is a public pitch.
- Reference hardware: D11 names the ZBook vs voice-plan Q-V3 "which machine?".
- Hardware: rc.md 10 owner runs tty smoke "before 1.0" vs RM 0.9 checklist at the daily driver.

## Open questions for the owner
Ranked by effect on rc and daily driver; [PM default].
1. Daily driver covers: (a) tiling only (D51), (b) tiling + mc, (c) all four looks? [a; others stay showcase until 1.0] ANSWERED 12-08: all four looks.
2. Daily driver tag: (a) v0.9.0 after its gate, rc.N stays poc, (b) rc becomes 0.9.0, daily driver 0.10? [a] ANSWERED: default.
3. Daily-driver gate: 10 working days (RM 0.9), 30 days kept for 1.0, yes/no? [yes] ANSWERED: yes.
4. Gates run only on the HP ZBook Ultra G1a, yes/no? [yes] ANSWERED: yes.
5. Two monitors at the daily driver: (a) tiling per output, other looks on the primary only, (b) every look on two outputs? [a] ANSWERED 12-08: outputs are cameras on one scene (D69): mirror or extend; any look per output, e.g. xp on one, construct viewing the cube on the other.
6. Tiling daily driver keeps external waybar, fuzzel, mako, swaylock (D51), yes/no? [yes; own panel after 1.0] ANSWERED: yes.
7. From the daily driver on, config changes ship a migration (not only a note), yes/no? [yes] ANSWERED: no, notes until 1.0.
8. Persona round 5 (voice-only en/de, two screens, hours) gates: (a) daily driver, (b) 1.0? [a] ANSWERED: daily driver.
9. Performance gate for daily use: every look holds 60 fps p99 and idles under 5 % CPU on the reference laptop, yes/no? [yes] ANSWERED: yes.
10. Voice ships local models only; cloud endpoints are user opt-in, never preset, yes/no? [yes] ANSWERED: yes.
11. Public demo and website: (a) fallback xp art only, (b) imported Microsoft art allowed? [a] ANSWERED: fallback only.
12. Third-party plugins at 1.0: (a) trusted like any installed program, (b) confined by grants like agents? [a; agents stay confined] ANSWERED: manifest + grant + process sandbox; asset packs no grant (host draws).
13. Accessibility at 1.0: (a) keyboard-only paths, large size, reduced motion, (b) plus screen reader support? [a] ANSWERED: default.
14. Renderer milestone (0.10) still required before 1.0, yes/no? [no; replaced by the performance gate of Q9] ANSWERED: gate-driven subset (damage-only redraw, output textures, virtual outputs, frame clock, render bugs).
15. Packaging until 1.0: Fedora COPR + Arch release package + distrobox image; Nix and other distros after 1.0, yes/no? [yes] ANSWERED: yes.
