# arch review r1: architecture of the whole project (owner 12-04 09:10)

Base: claude/autonomous-dev-session-3w-i33pg7 at 56ee05d5 (v0.9.0-rc.3). Read-only, one pass.
Read: vision-card.md, design/rc.md, design/demo-playbook.md, backlog.md, reports/architecture-rc.md (session-log);
README, Cargo workspace, docs/decisions.md, docs/api.md (window managers), crates/, plugins/, services/voice, flavors/.
Note: docs/decisions.md has no A-records; it holds 120 D-records, and question 6 is answered against them.

Step 0: `git fetch --unshallow` ok; `cargo metadata --no-deps` ok, 14 packages. Graph: chora and choractl -> chora-scene;
chora-kit -> chora-scene; chora-draw -> kit, scene; looks, notify, assistant, voice, chat -> scene, kit (draw for xp, notify,
assistant, chat). No plugin depends on another plugin or on the core crate. `tools/cut-check`: ok (16 known breaches);
`tools/size-ratchet`: ok (0 files); `tools/lint-ratchet`: ok (allow 361, eprintln 46); `tools/copies.toml`: 43 rows, all at max 0.

## What holds (no finding)
- The escape hatch: `press_action` (crates/chora/src/input.rs:466) runs the D23 keys before any grab; injected keys skip them, so
  no agent can quit or reset; `ipc_grab` refuses safety chords (ipc/grabs.rs:38); order `Lock` is taken by no client (scene node.rs:53);
  the reset (safety.rs:481) revokes grants, removes client sockets and virtual outputs; the hang watchdog aborts a stuck loop (D64).
- The live API is the only path between looks: no look opens another's socket, D-Bus name or config file; flavor scripts use `choractl`.
- The core keeps windows: `hand_over` (state.rs:726) gives a free surface to the giver, then the routing rule, then any manager,
  else `place_free` shows it; `Book::claim` (kit wm/book.rs:249) adopts free surfaces at start. Core IPC is bounded
  (MAX_LINE 1 MiB, MAX_OUTPUT 8 MiB, READ_PER_WAKEUP 64 KiB, MAX_CONNECTIONS 128) and non-blocking.
- unsafe stays in the core (gl, shm, signal handlers, two glibc calls, EGL init) plus one `pre_exec` in construct; each has a reason.

## Findings (ranked)

| id | sev | area | where | evidence | fix (one sentence) | cost |
|---|---|---|---|---|---|---|
| ar-1 | MAJOR | concurrency, handover | crates/chora-kit/src/cube.rs:179,190; construct camera.rs:484; mc rooms.rs:171, agent.rs:412,424, mic.rs:86; assistant voice.rs:1078, chat/host.rs:158; voice chat opener.rs:44,69 | 11 cross-plugin `conn.call("methods.call", ..)` without deadline on a single-threaded look loop; the core waits `TIMEOUT` 10 s (methods.rs:29) but a handover reservation lasts `RESERVATION` 5 s (state.rs:169), so a look blocked on another look (xp on construct's `cube.turn`, construct mid-flight on mc's `pane.focus`) freezes frames and keys and can miss the attach, and the window rehomes | Give `Conn` one `call_method(client, method, params)` with a default deadline of at most 1 s, use it everywhere, and add a copies.toml row at 0 for plain `call("methods.call"` | S |
| ar-2 | MAJOR | input policy across looks | crates/chora-kit/src/swallow.rs; D118, D117, D119 | key grabs are global and first-grab-wins, so "no stray keys" is built as each look grabbing 570 Super chords plus a joiner protocol (`NAME.swallow`, re-grab on `input.ungrabbed`, `give::KEYS`); stray-super r1 to r3 and sh-23/24 are races of this protocol at join, leave and handover | Add one core mechanism, grabs scoped to the claim that holds the keyboard (or a per-connection `swallow: Super` the core applies while the focus is in that client's claim), and delete the joiner protocol | M |
| ar-3 | MAJOR | policy in core | crates/chora/src/state.rs:936-1000 (`first_manager`, `chosen_manager`, `choose_manager`), chora-scene scene.rs:451 (`manager_of_new`), input/place.rs:85-112 | five-step new-window routing, click-chooses-manager, press-takes-keyboard and held-back keys of virtual-output managers live in the core and grow per bug id (ti-38, sh-23, sh-24, co-30); the vision says the core has no policy | Gather the arbitration in one core module with a rule table and its own tests now, and after the tag move further rules into a role (D71, `session.*`) that the core asks, keeping today's table as the fallback | M |
| ar-4 | MAJOR | config, demo beat 6 | crates/chora-kit/src/settings.rs:46-48; assistant main.rs:95-101 | `settings::Common` holds only `test_accept_injected_keys` and `bindings`, while D93 promises shared style, effects, programs and clock; the theme is a per-look key (tiling `look.theme` via look.sh, mc `theme`, construct `theme`, none in xp) and the assistant follows five event names, so "dark mode, one setting, all looks" has no path | Put `style.theme` (light, dark, system) in `Common`, emit only `look.theme`, and add a session-wide `settings.set` fan-out (backlog N2) | M |
| ar-5 | MAJOR | demo readiness, beats 1, 2, 4 | demo/; crates/chora/src/record.rs:12-14 | `demo/playbook.yaml` does not exist; no mail or calendar source (C0); no screencast door in any plugin or voice (`grep -rlE 'screencast|wf-recorder'` is empty) and `record.*` works only on the admin socket and the headless backend, while the playbook wants a real-hardware take; voice look switch is not wired | Build the playbook runner over choractl and fake-voice first, then a confirmed screencast door through kit::launch on the existing screencopy path (crates/chora/src/screencopy.rs) | M |
| ar-6 | MAJOR | demo beats 7, 8 | crates/chora-kit/src/geometry.rs:1; construct cube.rs, cube/*.rs | the only geometry is the concrete `Cube`; 9 construct files use it directly (about 1,000 mentions of cube), so a cylinder (A14, D76) means a second copy of the face, turn and facing logic | Introduce a `Geometry` trait in kit::geometry (slots, slot transform, turn, facing) with `Cube` as its first implementation before the cylinder | M |
| ar-7 | MINOR | demo beat 9, effects | D58; D70 | D58 lets a client change how another client's node looks only through its owner, so an effects plugin cannot burn the windows of four looks without each look's help; a portal or capture of a real output into an overlay is not shown to work (unverified) | Write the design of a captured snapshot as a texture source under a capability before S3 starts | S |
| ar-8 | MINOR | decision drift | docs/decisions.md D72; chora-scene scene.rs:451; handlers.rs:193 | D72 says "The focus does not decide" and the starter's token chooses; the code and docs/api.md route by parent, chosen click, focus, pointer, first, and the token is only passed in `surface.created`; a program the voice starts lands where the focus is, not in the look named | Mark D72 amended by the api.md order and record when token routing comes | S |
| ar-9 | MINOR | handover, stability | plugins/chora-construct/src/wm.rs:38-50 | nested managers in panes are `sh -c` children with `PR_SET_PDEATHSIG`; a construct crash or restart ends xp, tiling and mc in panes, and their windows rehome through `hand_over` (kept, but scattered); no act covers it | Add an act for a construct restart with manager panes and restore the panes from the state file | S |
| ar-10 | MINOR | D42 | plugins/chora-tiling/src/theme.rs:553-600 | tiling starts waybar and the wallpaper itself (`process_group(0)`, pid files, a detached waiter thread) beside the units in flavors/tiling (`chora-tiling-waybar.service`, `-swaybg`); two supervisors and a pid-file race | Start the units with `systemctl --user`, as overlay.rs:53 already does, and keep the spawn only as the no-user-manager fallback in kit::launch | S |
| ar-11 | MINOR | D110 | flavors/shared/power.sh:29, screenshot.sh:26, flavors/tiling/give.sh, look.sh | the flavor scripts post notices with `notify-send` and translate in shell; the copies.toml row "tiling: notify-send" scans only plugins/chora-tiling | Add `choractl notice` (kit::notice) for scripts and widen the row's paths to flavors/ | S |
| ar-12 | MINOR | D3 | assistant main.rs:97-101; construct config.rs:309, 335 | compatibility code before 1.0: legacy `construct.theme`, `mc.theme`, `tiling.theme`, `xp.theme` beside `look.theme`; `voice_hud: own` read with a warning; `keys` renamed to `bindings` | Delete the legacy names and readers | S |
| ar-13 | MINOR | security | crates/choractl/src/mcp.rs:710 | `run_program` runs on the grant `activation.token` alone; the charter-11 rule "every run_program confirmed" is enforced only in the voice tool layer, so another MCP host with the grant runs programs unconfirmed | State in docs/api.md that the grant means unconfirmed starts, or ask through kit::ask on the live API inside `choractl mcp` | S |
| ar-14 | MINOR | cut | crates/chora/src/render/marble.rs:22 | a core test module reads `../../plugins/chora-construct` shaders; cut-check scans only plugins and services | Move the test to construct or copy the shaders as fixtures, and let cut-check scan crates/ | S |
| ar-15 | MINOR | cut | services/voice/src/chat.rs:55-60 | `include_str!` of README.md, docs/glossary.md and docs/api.md from the repo root (cut-known max 3); xp includes flavors/xp fuzzel.ini | Read the docs from the installed doc directory at run time | S |
| ar-16 | MINOR | duplication | crates/chora/src/ipc.rs:155; crates/chora-kit/src/runtime.rs:34 | `MEDIA_KEYS` is listed by hand in the core and in the kit | Export the list from chora-scene binding.rs and use it in both | S |
| ar-17 | MINOR | D120 | crates/chora-kit/src/give.rs:262 | `eprintln!("chora-{me}: key give ...")` after `log::init`; lint-ratchet still counts 46 | Use `tracing::info!` and lower the ratchet | S |
| ar-18 | MINOR | unsafe | crates/chora/src/gl.rs:8, shm.rs:6 | file-wide `#![allow(unsafe_code)]`; gl.rs has 28 `unsafe` and 14 `SAFETY` comments, while other modules allow per item with a reason | Allow per function with a reason and give every block a SAFETY comment | S |
| ar-19 | MINOR | one helper | services/voice/src/mc.rs:1-9 | the voice service draws its own indicator dot on `screen:OUTPUT` beside the assistant's helper state; the module is named mc.rs but reports to any HUD | Rename it (hud_report.rs) and let the assistant draw the indicator | S |
| ar-20 | MINOR | crate boundary | crates/chora-scene | one crate is wire types, the client, the authoritative scene model and routing policy (`manager_of_new`, `claimant_at`); every plugin links the core's state machine | After the tag split the protocol and client from the model, with the model behind a feature for FakeCore | M |
| ar-21 | COSMETIC | naming | crates/chora/src/words.rs | the core's "last words" (signal handlers) shares the name of kit::words (localization) | Rename it last_words.rs | S |
| ar-22 | COSMETIC | tests layout | 9 files named tests_moved.rs (xp wm, tiling, mc, construct) | tests split out to pass the size ratchet carry no topic | Name each file by its topic | S |
| ar-23 | COSMETIC | lints | crates/choractl/src/main.rs:4 | crate-wide `allow(clippy::unwrap_used, clippy::expect_used)` "cleaned in the follow-up"; production has 3 `expect` left (mcp.rs:129, 411, 637) | Remove the crate allow and allow the three with a reason | S |

Counts: BLOCK 0, MAJOR 6 (ar-1 to ar-6), MINOR 14, COSMETIC 3.

Answers in short:
1. Vision: no look bypasses the API; the escape hatch holds. Policy leaked into the core as multi-look arbitration (ar-3) and, forced by global grabs, into an inter-look key protocol (ar-2).
2. Crates: direction is clean (scene <- kit <- draw <- plugins; core and choractl on scene only). Kit extraction is far along (43 copy rows at 0); what is left: theme and style (ar-4), MEDIA_KEYS (ar-16), scripts (ar-11), the voice indicator (ar-19).
3. Handovers: the core never drops a window; the risks are timing (ar-1 against the 5 s reservation), construct's nested managers (ar-9) and key routing at join and leave (ar-2).
4. Hot spots: synchronous cross-look calls (ar-1); the core IPC and unsafe are sound (ar-18 is hygiene).
5. Demo: beats 1, 2, 4 lack code (ar-5); 6 lacks a shared theme (ar-4); 7, 8 lack a geometry abstraction (ar-6); 9 lacks a design (ar-7); 3 and 5 exist, at risk from ar-1 and ar-9.
6. Decisions the code contradicts: D72 (ar-8), D93 (ar-4), D42 (ar-10), D110 (ar-11), D3 (ar-12), D120 (ar-17).

## Top 5 refactors by value per cost
1. ar-1: one `call_method` with a deadline and a copies row (S). Removes a freeze and a handover race in every look, before the demo beats.
2. ar-4 with ar-12: the shared theme in `Common`, only `look.theme`, legacy names deleted (S to M). Unblocks beat 6 and deletes code.
3. ar-6: the `Geometry` trait before the cylinder (M). The cylinder then costs one implementation, not a copy of the cube.
4. ar-2: claim-scoped grabs or a core swallow flag (M). Deletes about 570 grabs per look and the joiner protocol, the source of the stray-key rounds.
5. ar-3: one arbitration module now, a role after the tag (M). Stops core growth per bug and states the policy in one place.
